//! Instrument-style charts: [`Oscilloscope`], [`Spectrum`], [`DotMatrix`],
//! [`RadarScope`] and [`HexMap`].
//!
//! The widgets are stateless: animated ones take a `phase` (`0..1`, wrapping)
//! that the caller advances every frame.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines
)]

use crate::braille::{Braille, polar};
use crate::theme::{self, Theme};
use crate::util::{darken, mix};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Block,
};
use std::f64::consts::TAU;

// ───────────────────────────── pure helpers ─────────────────────────────

/// One heartbeat-shaped period (`-1..=1`) for `x` in `0..1`: P wave, QRS spike, T wave.
pub fn ecg_beat(x: f64) -> f64 {
    ecg_beat_p(x, 0.18)
}

/// [`ecg_beat`] with an adjustable P-wave amplitude (`0` = no atrial activity).
fn ecg_beat_p(x: f64, p_amp: f64) -> f64 {
    let g = |c: f64, w: f64, a: f64| a * (-((x - c) / w).powi(2)).exp();
    g(0.18, 0.04, p_amp)
        + g(0.36, 0.012, -0.22)
        + g(0.39, 0.012, 1.0)
        + g(0.42, 0.012, -0.35)
        + g(0.62, 0.06, 0.28)
}

/// Deterministic hash to `0..1`.
fn hash01(i: u64) -> f64 {
    let mut z = i.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Cardiac rhythm of [`Oscilloscope::rhythm`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Rhythm {
    /// Regular sinus rhythm: P, QRS, T at a steady rate.
    #[default]
    Sinus,
    /// Atrial fibrillation: irregular R-R intervals, no P waves, a fibrillating baseline.
    AFib,
    /// Ventricular fibrillation: chaotic, no recognisable complexes.
    VFib,
    /// Asystole: flat line with faint drift.
    Asystole,
}

/// ECG value at time `t` (seconds) for `rhythm` at `bpm`.
fn rhythm_sample(rhythm: Rhythm, bpm: f64, t: f64) -> f64 {
    let rr = 60.0 / bpm;
    match rhythm {
        Rhythm::Sinus => ecg_beat((t / rr).rem_euclid(1.0)),
        Rhythm::AFib => {
            // Beats at irregular, reproducible onsets (R-R 0.55..1.45 x nominal).
            let k = (t / rr).floor() as i64;
            let mut v = 0.04 * (t * 37.0).sin() + 0.03 * (t * 53.0 + 1.0).sin();
            for b in (k - 2)..=(k + 1) {
                let onset = b as f64 * rr + (hash01(b as u64) - 0.5) * 0.9 * rr;
                let x = (t - onset) / (0.8 * rr);
                if (0.0..1.0).contains(&x) {
                    v += ecg_beat_p(x, 0.0);
                }
            }
            v
        }
        Rhythm::VFib => {
            let amp = 0.55 + 0.35 * (t * 1.3).sin();
            amp * (t * TAU * 4.3 + 2.0 * (t * 1.7).sin()).sin() * 0.7
                + 0.3 * (t * TAU * 6.1).sin() * (t * 0.9).cos()
        }
        Rhythm::Asystole => 0.02 * (t * 0.7).sin(),
    }
}

/// Indices of R peaks: local maxima above `threshold`, at least `refractory`
/// samples apart (the larger peak wins inside that window).
pub fn r_peaks(samples: &[f64], threshold: f64, refractory: usize) -> Vec<usize> {
    let mut peaks: Vec<usize> = Vec::new();
    for i in 0..samples.len() {
        let v = samples[i];
        let fin = |x: f64| if x.is_finite() { x } else { f64::NEG_INFINITY };
        let prev = if i > 0 {
            fin(samples[i - 1])
        } else {
            f64::NEG_INFINITY
        };
        let next = samples.get(i + 1).copied().map_or(f64::NEG_INFINITY, fin);
        if !(v.is_finite() && v > threshold && v >= prev && v > next) {
            continue;
        }
        match peaks.last_mut() {
            Some(last) if i - *last < refractory.max(1) => {
                if v > samples[*last] {
                    *last = i;
                }
            }
            _ => peaks.push(i),
        }
    }
    peaks
}

/// Heart rate in beats per minute from R-peak indices and the sample rate in
/// Hz; `None` with fewer than two peaks or a bad rate.
pub fn heart_rate(peaks: &[usize], sample_rate_hz: f64) -> Option<f64> {
    if peaks.len() < 2 || !sample_rate_hz.is_finite() || sample_rate_hz <= 0.0 {
        return None;
    }
    let span = (peaks[peaks.len() - 1] - peaks[0]) as f64;
    (span > 0.0).then(|| 60.0 * sample_rate_hz * (peaks.len() - 1) as f64 / span)
}

/// Live monitor buffer: each pushed sample overwrites the oldest slot at a
/// moving cursor, like a bedside monitor. [`scope`](Self::scope) renders it
/// with the sweep head at the cursor.
#[derive(Debug, Clone, PartialEq)]
pub struct SweepBuffer {
    data: Vec<f64>,
    pos: usize,
}

impl SweepBuffer {
    /// A buffer of `len` samples (minimum 2), all zero.
    pub fn new(len: usize) -> Self {
        Self {
            data: vec![0.0; len.max(2)],
            pos: 0,
        }
    }

    /// Write one sample (`-1..=1`) at the cursor and advance it.
    pub fn push(&mut self, v: f64) {
        self.data[self.pos] = v;
        self.pos = (self.pos + 1) % self.data.len();
    }

    /// Cursor position (the next slot to be written).
    pub fn cursor(&self) -> usize {
        self.pos
    }

    /// Number of slots.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Always false: a buffer has at least two slots.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The samples in slot order (not time order).
    pub fn samples(&self) -> &[f64] {
        &self.data
    }

    /// An [`Oscilloscope`] in sweep mode with the head at the cursor.
    pub fn scope(&self) -> Oscilloscope {
        Oscilloscope::new(self.data.iter().copied())
            .sweep(true)
            .phase(self.pos as f64 / (self.data.len() - 1) as f64)
    }
}

/// Brightness `0..=1` of a radar blip at turn-fraction `blip` while the sweep is at
/// `sweep`: full as the beam passes, fading over one revolution.
pub fn blip_alpha(sweep: f64, blip: f64) -> f64 {
    let since = (sweep - blip).rem_euclid(1.0);
    (1.0 - since).powi(2)
}

/// Centre of hex `(row, col)` for a pointy-top grid with circumradius `s`.
pub fn hex_center(row: usize, col: usize, s: f64) -> (f64, f64) {
    let w = 3f64.sqrt() * s;
    let off = if row % 2 == 1 { w / 2.0 } else { 0.0 };
    (w / 2.0 + col as f64 * w + off, s + row as f64 * 1.5 * s)
}

/// Grid size `(width, height)` of `rows × cols` hexes of circumradius `s`.
pub fn hex_extent(rows: usize, cols: usize, s: f64) -> (f64, f64) {
    let w = 3f64.sqrt() * s;
    (w * (cols as f64 + 0.5), s * (1.5 * rows as f64 + 0.5))
}

/// Whether `(dx, dy)` (relative to the center) lies inside a pointy-top hex of circumradius `r`.
fn in_hex(dx: f64, dy: f64, r: f64) -> bool {
    let (dx, dy) = (dx.abs(), dy.abs());
    dx <= 3f64.sqrt() / 2.0 * r && dy <= r - dx / 3f64.sqrt()
}

/// Animated bar value: `v` modulated by a per-bar sine at time `t`.
pub fn jitter(v: f64, i: usize, t: f64) -> f64 {
    let f = 1.7 + i as f64 * 0.37;
    (v * (0.65 + 0.35 * (t * f + i as f64).sin())).clamp(0.0, 1.0)
}

fn unit(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Colors shared by the instruments.
struct Pal {
    primary: Color,
    danger: Color,
    ok: Color,
    warn: Color,
    grid: Color,
    fg: Color,
}

fn pal(theme: &Option<Theme>, color: Option<Color>) -> Pal {
    match theme {
        Some(t) => Pal {
            primary: color.unwrap_or(t.accent),
            danger: t.bear,
            ok: t.bull,
            warn: t.neutral,
            grid: t.grid,
            fg: t.foreground,
        },
        None => Pal {
            primary: color.unwrap_or(Color::Cyan),
            danger: Color::Red,
            ok: Color::Green,
            warn: Color::Yellow,
            grid: Color::DarkGray,
            fg: Color::White,
        },
    }
}

fn put(buf: &mut Buffer, x: u16, y: u16, ch: char, style: Style) {
    if let Some(c) = buf.cell_mut((x, y)) {
        c.set_char(ch).set_style(style);
    }
}

/// Declares the shared `theme` / `base_style` / `block` builders and trait impls.
macro_rules! instrument_common {
    ($t:ty) => {
        impl $t {
            theme_setter!(
                /// Apply a [`Theme`]; an explicit `.color(..)` wins.
                theme
            );
            base_style_setter!(base);
            block_setter!(block, 'static);
        }
        widget_impls!($t);
        #[cfg(feature = "theme")]
        impl tui_nuances::Themed for $t {
            fn apply_theme(self, theme: &tui_nuances::Theme) -> Self {
                self.theme(theme)
            }
        }
    };
}

// ────────────────────────────── Oscilloscope ──────────────────────────────

/// Phosphor-style trace over a divided graticule. Samples are `-1..=1`.
///
/// # Example
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use tui_chart::Oscilloscope;
///
/// let scope = Oscilloscope::ecg(3, 240).phase(0.25);
/// let area = Rect::new(0, 0, 60, 16);
/// let mut buf = Buffer::empty(area);
/// scope.render(area, &mut buf);
/// ```
#[derive(Debug, Clone, Default)]
pub struct Oscilloscope {
    samples: Vec<f64>,
    phase: f64,
    grid: bool,
    sweep: bool,
    noise: f64,
    paper: Option<f64>,
    mv_per_unit: f64,
    calibration: bool,
    label: Option<String>,
    readout: Option<String>,
    color: Option<Color>,
    theme: Option<Theme>,
    base: Option<Style>,
    block: Option<Block<'static>>,
}

impl Oscilloscope {
    /// A trace through `samples` (`-1..=1`; other values are clamped).
    pub fn new(samples: impl IntoIterator<Item = f64>) -> Self {
        Self {
            samples: samples.into_iter().collect(),
            phase: 0.0,
            grid: true,
            ..Self::default()
        }
    }

    /// A heartbeat: `beats` periods over `n` samples.
    pub fn ecg(beats: usize, n: usize) -> Self {
        let (beats, n) = (beats.max(1) as f64, n.max(2));
        Self::new((0..n).map(|i| ecg_beat((i as f64 / n as f64 * beats).fract())))
    }

    /// A heartbeat at `bpm` beats per minute over a window of `seconds`,
    /// sampled at `n` points (so the screen shows `bpm / 60 * seconds` beats).
    pub fn ecg_bpm(bpm: f64, seconds: f64, n: usize) -> Self {
        Self::rhythm(Rhythm::Sinus, bpm, seconds, n)
    }

    /// A `rhythm` at `bpm` over `seconds`, sampled at `n` points.
    /// `bpm` is clamped to `20..=300`, `seconds` to `0.5..=60`.
    pub fn rhythm(rhythm: Rhythm, bpm: f64, seconds: f64, n: usize) -> Self {
        let bpm = if bpm.is_finite() {
            bpm.clamp(20.0, 300.0)
        } else {
            60.0
        };
        let secs = if seconds.is_finite() {
            seconds.clamp(0.5, 60.0)
        } else {
            6.0
        };
        let n = n.max(2);
        Self::new((0..n).map(|i| rhythm_sample(rhythm, bpm, secs * i as f64 / n as f64)))
    }

    /// The raw samples (`-1..=1`).
    pub fn samples(&self) -> &[f64] {
        &self.samples
    }

    /// A pulse-oximeter (SpO2 plethysmograph) wave: a sharp systolic upstroke,
    /// a decay and a dicrotic notch, at `bpm` over `seconds`, sampled at `n` points.
    pub fn pleth(bpm: f64, seconds: f64, n: usize) -> Self {
        let bpm = if bpm.is_finite() {
            bpm.clamp(20.0, 300.0)
        } else {
            60.0
        };
        let secs = if seconds.is_finite() {
            seconds.clamp(0.5, 60.0)
        } else {
            6.0
        };
        let n = n.max(2);
        Self::new((0..n).map(|i| {
            let x = (secs * i as f64 / n as f64 * bpm / 60.0).rem_euclid(1.0);
            let g = |c: f64, w: f64, a: f64| a * (-((x - c) / w).powi(2)).exp();
            (g(0.2, 0.08, 1.0) + g(0.5, 0.07, 0.3)) * 1.3 - 0.55
        }))
    }

    /// A trace from a live [`Stream`](crate::Stream) window; samples are
    /// divided by `full_scale` (the stream value that reaches the top).
    pub fn from_stream(stream: &crate::Stream, full_scale: f64) -> Self {
        let fs = if full_scale.is_finite() && full_scale != 0.0 {
            full_scale.abs()
        } else {
            1.0
        };
        Self::new(stream.iter().map(|v| v / fs))
    }

    /// A sum of sines: `(frequency, amplitude)` partials over `n` samples.
    pub fn wave(partials: &[(f64, f64)], n: usize) -> Self {
        let n = n.max(2);
        let norm = partials.iter().map(|p| p.1.abs()).sum::<f64>().max(1e-3);
        Self::new((0..n).map(|i| {
            let x = i as f64 / n as f64;
            partials
                .iter()
                .map(|&(f, a)| a * (x * f * TAU).sin())
                .sum::<f64>()
                / norm
        }))
    }

    setter!(
        /// Scroll position `0..1` (wraps): the trace is shifted by this fraction.
        phase: f64
    );
    setter!(
        /// Show the graticule (default on).
        grid: bool
    );
    setter!(
        /// Bedside-monitor sweep: the trace stays put and a bright head moves
        /// along it (position = `phase`), erasing a gap ahead and fading the
        /// older trace behind. Default off (the trace scrolls instead).
        sweep: bool
    );

    /// Draw ECG paper instead of the graticule: small boxes every 0.04 s /
    /// 0.1 mV, large boxes every 0.2 s / 0.5 mV (25 mm/s, 10 mm/mV).
    /// `window_seconds` is the time the full width represents.
    pub fn paper(mut self, window_seconds: f64) -> Self {
        self.paper = (window_seconds.is_finite() && window_seconds > 0.0).then_some(window_seconds);
        self
    }

    /// Millivolts a sample of `1.0` stands for on the paper (default `1.5`).
    pub fn mv_per_unit(mut self, mv: f64) -> Self {
        self.mv_per_unit = if mv.is_finite() && mv > 0.0 { mv } else { 0.0 };
        self
    }

    setter!(
        /// Draw the standard 1 mV / 0.2 s calibration pulse at the left edge
        /// (needs [`paper`](Self::paper)).
        calibration: bool
    );
    setter!(
        /// Add reproducible electrical noise and baseline wander, `0..=1`
        /// (default `0`, clean).
        noise: f64
    );

    /// Small label in the top-left corner, e.g. the lead name (`"II"`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Right-aligned readout in the top-right corner, e.g. `"72 bpm"`.
    pub fn readout(mut self, readout: impl Into<String>) -> Self {
        self.readout = Some(readout.into());
        self
    }
    opt_setter!(
        /// Trace color.
        color: Color
    );

    fn render_into(&self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let inner = theme::begin(&self.block, &self.theme, self.base, area, buf);
        if inner.is_empty() {
            return;
        }
        let p = pal(&self.theme, self.color);
        let mut g = Braille::new(inner.width, inner.height);
        let (w, h) = (g.dots_w(), g.dots_h());
        let mv_unit = if self.mv_per_unit > 0.0 {
            self.mv_per_unit
        } else {
            1.5
        };
        let dots_per_mv = (h - 1.0) * 0.45 / mv_unit;
        if let Some(secs) = self.paper {
            let dots_per_s = (w - 1.0) / secs;
            let small = darken(p.danger, 0.82);
            let large = darken(p.danger, 0.55);
            let mid = (h - 1.0) / 2.0;
            // (spacing in dots, color, dot step) – small boxes only when legible
            let sets = [(0.04, 0.1, small, 4.0), (0.2, 0.5, large, 2.0)];
            for (ts, mvs, col, step) in sets {
                let sx = ts * dots_per_s;
                if sx >= 3.0 {
                    let mut x = 0.0;
                    while x < w {
                        let mut y = 0.0;
                        while y < h {
                            g.plot(x.round(), y, col, 0);
                            y += step;
                        }
                        x += sx;
                    }
                }
                let sy = mvs * dots_per_mv;
                if sy >= 3.0 {
                    let mut k = 0.0;
                    while mid + k < h || mid - k >= 0.0 {
                        for y in [mid + k, mid - k] {
                            if (0.0..h).contains(&y) {
                                let mut x = 0.0;
                                while x < w {
                                    g.plot(x, y.round(), col, 0);
                                    x += step;
                                }
                            }
                        }
                        k += sy;
                    }
                }
            }
            if self.calibration {
                // clamp: absurd scales must not make the line walk millions of dots
                let (x0, x1) = (2.0, (2.0 + 0.2 * dots_per_s).clamp(2.0, w));
                let (yb, yt) = (mid, (mid - dots_per_mv).clamp(0.0, h - 1.0));
                for (a, b) in [
                    ((0.0, yb), (x0, yb)),
                    ((x0, yb), (x0, yt)),
                    ((x0, yt), (x1, yt)),
                    ((x1, yt), (x1, yb)),
                    ((x1, yb), (x1 + 2.0, yb)),
                ] {
                    g.line(a, b, p.fg, 2);
                }
            }
        } else if self.grid {
            let major = mix(p.grid, p.fg, 0.4);
            for i in 0..=10 {
                let x = ((w - 1.0) * f64::from(i) / 10.0).round();
                let (col, step) = if i == 5 {
                    (major, 1)
                } else {
                    (darken(p.grid, 0.4), 8)
                };
                let mut y = 0.0;
                while y < h {
                    g.plot(x, y, col, 0);
                    y += f64::from(step);
                }
            }
            for i in 0..=8 {
                let y = ((h - 1.0) * f64::from(i) / 8.0).round();
                let (col, step) = if i == 4 {
                    (major, 1)
                } else {
                    (darken(p.grid, 0.4), 8)
                };
                let mut x = 0.0;
                while x < w {
                    g.plot(x, y, col, 0);
                    x += f64::from(step);
                }
            }
        }
        let n = self.samples.len();
        if n >= 2 {
            let phase = self.phase.rem_euclid(1.0);
            let shift = if self.sweep {
                0
            } else {
                (phase * n as f64) as usize
            };
            let value = |src: usize| {
                let s = self.samples[src % n];
                let s = if s.is_finite() { s } else { 0.0 };
                let noise = if self.noise > 0.0 {
                    let wander = 0.12 * (src as f64 * 0.045).sin();
                    (wander + (hash01(src as u64) - 0.5) * 0.25) * self.noise.clamp(0.0, 1.0)
                } else {
                    0.0
                };
                (s + noise).clamp(-1.0, 1.0)
            };
            let pts: Vec<(f64, f64)> = (0..n)
                .map(|i| {
                    (
                        (w - 1.0) * i as f64 / (n - 1) as f64,
                        (h - 1.0) / 2.0 - value(i + shift) * (h - 1.0) * 0.45,
                    )
                })
                .collect();
            if crate::interact::recording() {
                for cx in 0..inner.width {
                    let i = ((f64::from(cx) + 0.5) / f64::from(inner.width) * (n - 1) as f64)
                        .round() as usize;
                    let i = i.min(n - 1);
                    let cy = (pts[i].1 / 4.0).max(0.0) as u16;
                    let rect = Rect::new(inner.x + cx, inner.y + cy, 1, 1).intersection(inner);
                    crate::interact::record_point(rect, 0, i, || {
                        (
                            format!("sample {i}"),
                            vec![format!("{:.2}", value(i + shift))],
                        )
                    });
                }
            }
            let head = phase * (n - 1) as f64;
            for (i, pair) in pts.windows(2).enumerate() {
                // Sweep: `age` 0 at the head, rising to 1 just ahead of it.
                let (color, halo) = if self.sweep {
                    let age = (head - i as f64).rem_euclid(n as f64) / n as f64;
                    if age > 0.96 {
                        continue; // erase bar ahead of the head
                    }
                    (
                        darken(p.primary, 0.55 * age),
                        darken(p.primary, 0.6 + 0.3 * age),
                    )
                } else {
                    (p.primary, darken(p.primary, 0.6))
                };
                for dy in [-1.0, 1.0] {
                    g.line(
                        (pair[0].0, pair[0].1 + dy),
                        (pair[1].0, pair[1].1 + dy),
                        halo,
                        1,
                    );
                }
                g.line(pair[0], pair[1], color, 2);
            }
            if self.sweep {
                let hi = (head.round() as usize).min(n - 1);
                let (hx, hy) = pts[hi];
                for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    g.plot(hx + dx, hy + dy, p.fg, 3);
                }
            }
        }
        g.blit(inner, buf);
        let w = usize::from(inner.width);
        if let Some(l) = &self.label {
            buf.set_stringn(
                inner.x + 1,
                inner.y,
                l,
                w.saturating_sub(1),
                Style::default().fg(p.fg),
            );
        }
        if let Some(r) = &self.readout {
            let len = r.chars().count().min(w.saturating_sub(1));
            buf.set_stringn(
                inner.right().saturating_sub(len as u16 + 1).max(inner.x),
                inner.y,
                r,
                len,
                Style::default()
                    .fg(p.primary)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            );
        }
    }
}

instrument_common!(Oscilloscope);

// ──────────────────────────────── Spectrum ────────────────────────────────

const V_EIGHTHS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Equalizer bars (`0..=1`) built from segments with zone colors and peak caps.
///
/// # Example
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use tui_chart::Spectrum;
///
/// let s = Spectrum::new([0.2, 0.8, 0.5, 0.95, 0.4]).peaks([0.3, 0.9, 0.6, 1.0, 0.5]);
/// let area = Rect::new(0, 0, 30, 10);
/// let mut buf = Buffer::empty(area);
/// s.render(area, &mut buf);
/// ```
#[derive(Debug, Clone, Default)]
pub struct Spectrum {
    values: Vec<f64>,
    peaks: Vec<f64>,
    zones: bool,
    color: Option<Color>,
    theme: Option<Theme>,
    base: Option<Style>,
    block: Option<Block<'static>>,
}

impl Spectrum {
    /// Bars with `values` in `0..=1`.
    pub fn new(values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            values: values.into_iter().collect(),
            zones: true,
            ..Self::default()
        }
    }

    /// Peak-hold caps (`0..=1`), one per bar.
    pub fn peaks(mut self, peaks: impl IntoIterator<Item = f64>) -> Self {
        self.peaks = peaks.into_iter().collect();
        self
    }

    setter!(
        /// Color the upper segments green / yellow / red (default on).
        zones: bool
    );
    opt_setter!(
        /// Bar color when zones are off.
        color: Color
    );

    fn render_into(&self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let inner = theme::begin(&self.block, &self.theme, self.base, area, buf);
        let n = self.values.len();
        if inner.is_empty() || n == 0 {
            return;
        }
        let p = pal(&self.theme, self.color);
        let width = usize::from(inner.width);
        let (mut bw, mut gap) = (((width + 1) / n).saturating_sub(1).max(1), 1);
        if n * bw + (n - 1) * gap > width {
            bw = 1;
            gap = usize::from(n * 2 - 1 <= width);
        }
        let shown = n.min((width + gap) / (bw + gap));
        let used = shown * bw + shown.saturating_sub(1) * gap;
        let x0 = inner.x + ((width - used) / 2) as u16;
        let rows = usize::from(inner.height);
        let zone_color = |frac: f64| {
            if !self.zones {
                p.primary
            } else if frac < 0.6 {
                p.ok
            } else if frac < 0.85 {
                p.warn
            } else {
                p.danger
            }
        };
        for (i, v) in self.values.iter().take(shown).enumerate() {
            let eighths = (unit(*v) * rows as f64 * 8.0).round() as i64;
            let peak_row = self
                .peaks
                .get(i)
                .map(|p| ((unit(*p) * rows as f64).ceil() as usize).clamp(1, rows) - 1);
            let bx = x0 + (i * (bw + gap)) as u16;
            crate::interact::record_point(
                Rect::new(bx, inner.y, bw as u16, inner.height),
                0,
                i,
                || {
                    let mut lines = vec![format!("{:.0}%", unit(*v) * 100.0)];
                    if let Some(pk) = self.peaks.get(i) {
                        lines.push(format!("peak {:.0}%", unit(*pk) * 100.0));
                    }
                    (format!("#{i}"), lines)
                },
            );
            for r in 0..rows {
                let frac = (r as f64 + 0.5) / rows as f64;
                let col = zone_color(frac);
                let rem = eighths - r as i64 * 8;
                let y = inner.bottom() - 1 - r as u16;
                let (ch, style) = if rem >= 8 {
                    ('█', Style::default().fg(col))
                } else if rem > 0 {
                    (V_EIGHTHS[rem as usize], Style::default().fg(col))
                } else if peak_row == Some(r) && unit(self.peaks[i]) > 0.0 {
                    ('▀', Style::default().fg(col))
                } else {
                    ('░', Style::default().fg(darken(col, 0.75)))
                };
                for dx in 0..bw {
                    put(buf, bx + dx as u16, y, ch, style);
                }
            }
        }
    }
}

instrument_common!(Spectrum);

// ─────────────────────────────── DotMatrix ────────────────────────────────

/// LED dot matrix: one column of dots per value (`0..=1`), lit from the bottom.
///
/// # Example
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use tui_chart::DotMatrix;
///
/// let m = DotMatrix::new([0.1, 0.4, 0.9, 0.6]).rows(8);
/// let area = Rect::new(0, 0, 20, 8);
/// let mut buf = Buffer::empty(area);
/// m.render(area, &mut buf);
/// ```
#[derive(Debug, Clone, Default)]
pub struct DotMatrix {
    values: Vec<f64>,
    rows: Option<usize>,
    color: Option<Color>,
    theme: Option<Theme>,
    base: Option<Style>,
    block: Option<Block<'static>>,
}

impl DotMatrix {
    /// Columns with `values` in `0..=1`.
    pub fn new(values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            values: values.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Number of dot rows (default: the area height; at most the area height).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = Some(rows.max(2));
        self
    }

    opt_setter!(
        /// Dot color.
        color: Color
    );

    fn render_into(&self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let inner = theme::begin(&self.block, &self.theme, self.base, area, buf);
        let n = self.values.len();
        if inner.is_empty() || n == 0 {
            return;
        }
        let p = pal(&self.theme, self.color);
        let width = usize::from(inner.width);
        let pitch = if n * 2 - 1 <= width { 2 } else { 1 };
        let shown = n.min(width.div_ceil(pitch));
        let used = (shown - 1) * pitch + 1;
        let x0 = inner.x + ((width - used) / 2) as u16;
        let rows = self
            .rows
            .unwrap_or(usize::MAX)
            .min(usize::from(inner.height));
        let dim = Style::default().fg(darken(p.grid, 0.2));
        let on = Style::default().fg(p.primary);
        let soft = Style::default().fg(mix(p.grid, p.primary, 0.55));
        for (i, v) in self.values.iter().take(shown).enumerate() {
            let f = unit(*v);
            crate::interact::record_point(
                Rect::new(x0 + (i * pitch) as u16, inner.y, 1, inner.height),
                0,
                i,
                || (format!("#{i}"), vec![format!("{:.0}%", f * 100.0)]),
            );
            for k in 0..rows {
                let cov = (f * rows as f64 - k as f64).clamp(0.0, 1.0);
                let (ch, st) = if cov >= 0.99 {
                    ('●', on)
                } else if cov > 0.0 {
                    ('•', soft)
                } else {
                    ('·', dim)
                };
                put(
                    buf,
                    x0 + (i * pitch) as u16,
                    inner.bottom() - 1 - k as u16,
                    ch,
                    st,
                );
            }
        }
    }
}

instrument_common!(DotMatrix);

// ─────────────────────────────── RadarScope ───────────────────────────────

/// A contact on a [`RadarScope`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Blip {
    /// Bearing in turns: `0` = up, clockwise, wraps.
    pub bearing: f64,
    /// Distance from the center, `0..=1` of the radius.
    pub range: f64,
}

impl Blip {
    /// A blip at `bearing` (turns) and `range` (`0..=1`).
    pub fn new(bearing: f64, range: f64) -> Self {
        Self { bearing, range }
    }
}

/// Radar screen: range rings, a rotating beam with a fading wedge and blips
/// that light up as the beam passes.
///
/// # Example
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use tui_chart::{Blip, RadarScope};
///
/// let scope = RadarScope::new([Blip::new(0.1, 0.6), Blip::new(0.7, 0.3)]).phase(0.2);
/// let area = Rect::new(0, 0, 40, 20);
/// let mut buf = Buffer::empty(area);
/// scope.render(area, &mut buf);
/// ```
#[derive(Debug, Clone, Default)]
pub struct RadarScope {
    blips: Vec<Blip>,
    phase: f64,
    fade: bool,
    color: Option<Color>,
    theme: Option<Theme>,
    base: Option<Style>,
    block: Option<Block<'static>>,
}

impl RadarScope {
    /// A scope showing `blips`.
    pub fn new(blips: impl IntoIterator<Item = Blip>) -> Self {
        Self {
            blips: blips.into_iter().collect(),
            phase: 0.12,
            fade: true,
            ..Self::default()
        }
    }

    setter!(
        /// Beam position in turns (`0` = up, clockwise, wraps).
        phase: f64
    );
    setter!(
        /// Fade blips with the beam (default on); off keeps them fully lit.
        fade: bool
    );
    opt_setter!(
        /// Beam and ring color.
        color: Color
    );

    fn render_into(&self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let inner = theme::begin(&self.block, &self.theme, self.base, area, buf);
        if inner.is_empty() {
            return;
        }
        let p = pal(&self.theme, self.color);
        let mut g = Braille::new(inner.width, inner.height);
        let (w, h) = (g.dots_w(), g.dots_h());
        let c = (w / 2.0, h / 2.0);
        let r = w.min(h) / 2.0 - 1.0;
        if r < 4.0 {
            return;
        }
        for i in 1..=4 {
            let ro = r * f64::from(i) / 4.0;
            g.ring(c, (ro - 0.6, ro), (0.0, 1.0), |_| Some((p.grid, 0)));
        }
        for q in 0..4 {
            g.line(c, polar(c.0, c.1, r, f64::from(q) / 4.0), p.grid, 0);
        }
        let tick = darken(p.primary, 0.45);
        for i in 0..36 {
            let a = f64::from(i) / 36.0;
            let len = if i % 3 == 0 { 5.0 } else { 2.5 };
            g.line(polar(c.0, c.1, r, a), polar(c.0, c.1, r - len, a), tick, 1);
        }
        let sweep = self.phase.rem_euclid(1.0);
        let steps = 56;
        for k in 0..steps {
            let a = sweep - 0.22 * f64::from(k) / f64::from(steps);
            let t = 1.0 - f64::from(k) / f64::from(steps);
            g.line(
                c,
                polar(c.0, c.1, r, a),
                darken(p.primary, 1.0 - 0.5 * t * t),
                2,
            );
        }
        g.line(c, polar(c.0, c.1, r, sweep), p.primary, 3);
        for (ri, b) in self.blips.iter().enumerate() {
            let a = if self.fade {
                blip_alpha(sweep, b.bearing.rem_euclid(1.0))
            } else {
                1.0
            };
            if a < 0.04 {
                continue;
            }
            let (x, y) = polar(c.0, c.1, r * unit(b.range), b.bearing);
            let (bi, rect) = (
                ri,
                Rect::new(
                    inner.x + (x.max(0.0) / 2.0) as u16,
                    inner.y + (y.max(0.0) / 4.0) as u16,
                    1,
                    1,
                )
                .intersection(inner),
            );
            crate::interact::record_point(rect, 0, bi, || {
                (
                    format!("contact #{bi}"),
                    vec![
                        format!("bearing {:.0}°", b.bearing.rem_euclid(1.0) * 360.0),
                        format!("range {:.0}%", unit(b.range) * 100.0),
                    ],
                )
            });
            let col = darken(p.danger, 1.0 - a);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    g.plot(x + f64::from(dx), y + f64::from(dy), col, 4);
                }
            }
        }
        g.plot(c.0, c.1, p.primary, 5);
        g.blit(inner, buf);
    }
}

instrument_common!(RadarScope);

// ─────────────────────────────────── HexMap ───────────────────────────────

/// Honeycomb heat map: `cols` hexes per row, each colored by its value (`0..=1`).
///
/// # Example
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use tui_chart::HexMap;
///
/// let m = HexMap::new(6, (0..24).map(|i| f64::from(i) / 23.0));
/// let area = Rect::new(0, 0, 40, 16);
/// let mut buf = Buffer::empty(area);
/// m.render(area, &mut buf);
/// ```
#[derive(Debug, Clone, Default)]
pub struct HexMap {
    values: Vec<f64>,
    cols: usize,
    phase: Option<f64>,
    color: Option<Color>,
    theme: Option<Theme>,
    base: Option<Style>,
    block: Option<Block<'static>>,
}

impl HexMap {
    /// A honeycomb with `cols` hexes per row, filled row by row from `values`.
    pub fn new(cols: usize, values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            values: values.into_iter().collect(),
            cols: cols.max(1),
            ..Self::default()
        }
    }

    /// Pulse the cells with a phase (`0..1`, wraps); `None` is static.
    pub fn phase(mut self, phase: f64) -> Self {
        self.phase = Some(phase);
        self
    }

    opt_setter!(
        /// Color of hot cells.
        color: Color
    );

    fn render_into(&self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let inner = theme::begin(&self.block, &self.theme, self.base, area, buf);
        if inner.is_empty() || self.values.is_empty() {
            return;
        }
        let p = pal(&self.theme, self.color);
        let mut g = Braille::new(inner.width, inner.height);
        let (w, h) = (g.dots_w(), g.dots_h());
        let rows = self.values.len().div_ceil(self.cols);
        let s = (w / (3f64.sqrt() * (self.cols as f64 + 0.5))).min(h / (1.5 * rows as f64 + 0.5));
        if s < 2.0 {
            return;
        }
        let (gw, gh) = hex_extent(rows, self.cols, s);
        let (ox, oy) = ((w - gw) / 2.0, (h - gh) / 2.0);
        let base = mix(Color::Black, p.grid, 0.5);
        for (i, v) in self.values.iter().enumerate() {
            let (row, col) = (i / self.cols, i % self.cols);
            let mut v = unit(*v);
            if let Some(ph) = self.phase {
                v = (v * (0.75 + 0.25 * (ph * TAU + i as f64 * 0.9).sin())).clamp(0.0, 1.0);
            }
            let color = if v > 0.8 {
                mix(p.primary, p.danger, (v - 0.8) / 0.2)
            } else {
                mix(base, p.primary, v / 0.8)
            };
            let (cx, cy) = hex_center(row, col, s);
            let (cx, cy) = (cx + ox, cy + oy);
            let r = s * 0.9;
            let hw = ((3f64.sqrt() * s / 4.0).round() as u16).max(1);
            let rect = Rect::new(
                (inner.x + (cx / 2.0).max(0.0) as u16).saturating_sub(hw / 2),
                inner.y + (cy / 4.0).max(0.0) as u16,
                hw,
                1,
            )
            .intersection(inner);
            crate::interact::record_point(rect, 0, i, || {
                (
                    format!("hex ({row}, {col})"),
                    vec![format!("{:.0}%", v * 100.0)],
                )
            });
            for py in (cy - r).floor() as i64..=(cy + r).ceil() as i64 {
                for px in (cx - r).floor() as i64..=(cx + r).ceil() as i64 {
                    if in_hex(px as f64 + 0.5 - cx, py as f64 + 0.5 - cy, r) {
                        g.plot(px as f64, py as f64, color, 1);
                    }
                }
            }
        }
        g.blit(inner, buf);
    }
}

instrument_common!(HexMap);

// ──────────────────────────────── Vitals ────────────────────────────────

/// Alarm state of a [`Vital`] against its range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VitalStatus {
    /// Inside the range (or no range set).
    Normal,
    /// Below the lower limit.
    Low,
    /// Above the upper limit.
    High,
}

/// One tile of a [`VitalsPanel`]: label, value, unit and alarm limits.
#[derive(Debug, Clone, PartialEq)]
pub struct Vital {
    label: String,
    text: String,
    value: Option<f64>,
    unit: String,
    range: Option<(f64, f64)>,
    color: Option<Color>,
}

impl Vital {
    /// A numeric vital shown with no decimals.
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self {
            label: label.into(),
            text: if value.is_finite() {
                format!("{value:.0}")
            } else {
                "--".into()
            },
            value: value.is_finite().then_some(value),
            unit: String::new(),
            range: None,
            color: None,
        }
    }

    /// A text vital with no alarm, e.g. blood pressure `"120/80"`.
    pub fn text(label: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            text: text.into(),
            value: None,
            unit: String::new(),
            range: None,
            color: None,
        }
    }

    /// Decimals of a numeric value (e.g. `1` for a temperature of `36.8`).
    pub fn decimals(mut self, d: usize) -> Self {
        if let Some(v) = self.value {
            self.text = format!("{v:.d$}");
        }
        self
    }

    /// Unit shown under the value.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Normal range `lo..=hi`; outside it the tile alarms.
    pub fn range(mut self, lo: f64, hi: f64) -> Self {
        self.range = (lo.is_finite() && hi.is_finite() && lo <= hi).then_some((lo, hi));
        self
    }

    /// Color of the tile when normal.
    pub fn color(mut self, c: Color) -> Self {
        self.color = Some(c);
        self
    }

    /// Current alarm state.
    pub fn status(&self) -> VitalStatus {
        match (self.value, self.range) {
            (Some(v), Some((lo, _))) if v < lo => VitalStatus::Low,
            (Some(v), Some((_, hi))) if v > hi => VitalStatus::High,
            _ => VitalStatus::Normal,
        }
    }
}

/// 3-row glyph of the big-number font; `None` for unsupported characters.
fn big_glyph(c: char) -> Option<[&'static str; 3]> {
    Some(match c {
        '0' => ["┌─┐", "│ │", "└─┘"],
        '1' => [" ╷ ", " │ ", " ╵ "],
        '2' => ["╶─┐", "┌─┘", "└─╴"],
        '3' => ["╶─┐", " ─┤", "╶─┘"],
        '4' => ["╷ ╷", "└─┤", "  ╵"],
        '5' => ["┌─╴", "└─┐", "╶─┘"],
        '6' => ["┌─╴", "├─┐", "└─┘"],
        '7' => ["╶─┐", "  │", "  ╵"],
        '8' => ["┌─┐", "├─┤", "└─┘"],
        '9' => ["┌─┐", "└─┤", "╶─┘"],
        '.' => [" ", " ", "▪"],
        '-' => ["   ", "───", "   "],
        '/' => ["  ╱", " ╱ ", "╱  "],
        ' ' => [" ", " ", " "],
        _ => return None,
    })
}

/// A row of vital-sign tiles (HR, SpO2, BP, temperature, ...). Tiles with a
/// range alarm when the value leaves it: the border and value turn red, and
/// with [`phase`](Self::phase) they flash.
///
/// # Example
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
/// use tui_chart::{Vital, VitalsPanel};
///
/// let panel = VitalsPanel::new([
///     Vital::new("HR", 72.0).unit("bpm").range(50.0, 110.0),
///     Vital::new("SpO2", 91.0).unit("%").range(94.0, 100.0),
///     Vital::text("NIBP", "120/80").unit("mmHg"),
///     Vital::new("TEMP", 36.8).decimals(1).unit("°C"),
/// ]);
/// let area = Rect::new(0, 0, 60, 7);
/// let mut buf = Buffer::empty(area);
/// panel.render(area, &mut buf);
/// ```
#[derive(Debug, Clone, Default)]
pub struct VitalsPanel {
    vitals: Vec<Vital>,
    phase: Option<f64>,
    theme: Option<Theme>,
    base: Option<Style>,
    block: Option<Block<'static>>,
}

impl VitalsPanel {
    /// A panel with one tile per vital, left to right.
    pub fn new(vitals: impl IntoIterator<Item = Vital>) -> Self {
        Self {
            vitals: vitals.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Flash alarming tiles with a phase (`0..1`, wraps); `None` keeps them steady.
    pub fn phase(mut self, phase: f64) -> Self {
        self.phase = Some(phase);
        self
    }

    fn render_into(&self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let inner = theme::begin(&self.block, &self.theme, self.base, area, buf);
        if inner.is_empty() || self.vitals.is_empty() {
            return;
        }
        let p = pal(&self.theme, None);
        let n = self.vitals.len() as u16;
        let tile_w = inner.width / n;
        if tile_w == 0 {
            return;
        }
        let flash_on = self.phase.is_none_or(|ph| ph.rem_euclid(1.0) < 0.5);
        for (i, v) in self.vitals.iter().enumerate() {
            let x = inner.x + tile_w * i as u16;
            let w = if i as u16 == n - 1 {
                inner.right() - x
            } else {
                tile_w
            };
            let tile = Rect::new(x, inner.y, w, inner.height);
            let status = v.status();
            let alarm = status != VitalStatus::Normal;
            let base_col = v.color.unwrap_or(p.primary);
            let col = if alarm { p.danger } else { base_col };
            let value_style = if alarm && !flash_on {
                Style::default().fg(darken(col, 0.6))
            } else {
                Style::default()
                    .fg(col)
                    .add_modifier(ratatui::style::Modifier::BOLD)
            };
            let arrow = match status {
                VitalStatus::Low => "▼",
                VitalStatus::High => "▲",
                VitalStatus::Normal => "",
            };
            let unit = if v.unit.is_empty() && arrow.is_empty() {
                String::new()
            } else {
                format!(
                    " {}{}{} ",
                    arrow,
                    if arrow.is_empty() || v.unit.is_empty() {
                        ""
                    } else {
                        " "
                    },
                    v.unit
                )
            };
            let big: Option<Vec<[&str; 3]>> = v.text.chars().map(big_glyph).collect();
            let big_w = big.as_ref().map_or(0, |g| {
                g.iter()
                    .map(|c| c[0].chars().count() + 1)
                    .sum::<usize>()
                    .saturating_sub(1)
            });
            if tile.height >= 5 && tile.width >= 6 {
                // bordered tile with a big number
                let bs = Style::default().fg(if alarm { p.danger } else { p.grid });
                let bx = Block::bordered()
                    .border_style(bs)
                    .title(format!(" {} ", v.label))
                    .title_style(Style::default().fg(p.fg));
                let bx = if unit.is_empty() {
                    bx
                } else {
                    bx.title_bottom(unit.clone())
                };
                let body = bx.inner(tile);
                ratatui::widgets::Widget::render(bx, tile, buf);
                let fits = usize::from(body.width) >= big_w;
                if let Some(glyphs) = big.filter(|_| fits) {
                    let top = body.y + body.height.saturating_sub(3) / 2;
                    let mut cx = body.x + (body.width.saturating_sub(big_w as u16)) / 2;
                    for g in glyphs {
                        for (r, row) in g.iter().enumerate() {
                            for (k, ch) in row.chars().enumerate() {
                                if ch != ' ' {
                                    put(buf, cx + k as u16, top + r as u16, ch, value_style);
                                }
                            }
                        }
                        cx += g[0].chars().count() as u16 + 1;
                    }
                } else {
                    let len = v.text.chars().count().min(usize::from(body.width));
                    let x = body.x + (body.width - len as u16) / 2;
                    buf.set_stringn(x, body.y + body.height / 2, &v.text, len, value_style);
                }
            } else {
                // compact: "LABEL value unit" on the middle row
                let y = tile.y + tile.height / 2;
                let line = format!("{} {}{}", v.label, v.text, unit.trim_end());
                let max = usize::from(tile.width).saturating_sub(1);
                buf.set_stringn(tile.x, y, &line, max, value_style);
                if let Some(c) = buf.cell_mut((tile.x, y)) {
                    c.set_style(Style::default().fg(p.fg));
                }
            }
        }
    }

    theme_setter!(
        /// Apply a [`Theme`].
        theme
    );
    base_style_setter!(base);
    block_setter!(block, 'static);
}

widget_impls!(VitalsPanel);
#[cfg(feature = "theme")]
impl tui_nuances::Themed for VitalsPanel {
    fn apply_theme(self, theme: &tui_nuances::Theme) -> Self {
        self.theme(theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::widgets::Widget;

    fn draw(w: impl Widget, width: u16, height: u16) -> Buffer {
        let a = Rect::new(0, 0, width, height);
        let mut b = Buffer::empty(a);
        w.render(a, &mut b);
        b
    }

    fn painted(b: &Buffer) -> usize {
        b.content().iter().filter(|c| c.symbol() != " ").count()
    }

    #[test]
    fn ecg_peaks_at_the_qrs_spike() {
        assert!(ecg_beat(0.39) > 0.9);
        assert!(ecg_beat(0.9).abs() < 0.05);
    }

    #[test]
    fn blip_alpha_is_full_at_the_beam_and_fades() {
        assert!((blip_alpha(0.5, 0.5) - 1.0).abs() < 1e-12);
        assert!(blip_alpha(0.5, 0.4) > blip_alpha(0.5, 0.2));
        assert!(blip_alpha(0.1, 0.9) > 0.0);
    }

    #[test]
    fn hex_geometry() {
        let (x, y) = hex_center(0, 0, 10.0);
        assert!((x - 3f64.sqrt() * 5.0).abs() < 1e-9 && (y - 10.0).abs() < 1e-9);
        assert!(hex_center(1, 0, 10.0).0 > x);
        assert!(in_hex(0.0, 0.0, 5.0) && !in_hex(5.0, 0.0, 5.0) && !in_hex(0.0, 5.1, 5.0));
    }

    #[test]
    fn jitter_stays_in_unit_range() {
        for i in 0..8 {
            for t in [0.0, 1.0, 55.5] {
                assert!((0.0..=1.0).contains(&jitter(0.9, i, t)));
            }
        }
    }

    #[test]
    fn oscilloscope_draws_trace_and_grid_and_scrolls() {
        let a = draw(Oscilloscope::ecg(2, 200), 60, 16);
        assert!(painted(&a) > 100);
        let no_grid = draw(Oscilloscope::ecg(2, 200).grid(false), 60, 16);
        assert!(painted(&no_grid) < painted(&a));
        assert_ne!(a, draw(Oscilloscope::ecg(2, 200).phase(0.3), 60, 16));
        let w = Oscilloscope::wave(&[(2.0, 1.0), (5.0, 0.5)], 100);
        assert!(painted(&draw(w.color(Color::Magenta), 40, 10)) > 0);
    }

    #[test]
    fn spectrum_fills_bars_with_zone_colors() {
        let b = draw(Spectrum::new([0.2, 1.0, 0.6]), 12, 10);
        for c in [Color::Green, Color::Red] {
            assert!(
                b.content().iter().any(|x| x.fg == c && x.symbol() == "█"),
                "{c:?}"
            );
        }
        let off = draw(Spectrum::new([1.0]).zones(false).color(Color::Blue), 6, 5);
        assert!(off.content().iter().any(|x| x.fg == Color::Blue));
    }

    #[test]
    fn spectrum_peak_cap_sits_above_the_bar() {
        let b = draw(Spectrum::new([0.2]).peaks([0.9]), 3, 10);
        assert!(b.content().iter().any(|c| c.symbol() == "▀"));
    }

    #[test]
    fn dot_matrix_lights_from_the_bottom() {
        let b = draw(DotMatrix::new([1.0, 0.0]), 3, 4);
        assert_eq!(b[(0, 3)].symbol(), "●");
        assert_eq!(b[(0, 0)].symbol(), "●");
        assert_eq!(b[(2, 3)].symbol(), "·");
        let half = draw(DotMatrix::new([0.5]), 1, 4);
        assert_eq!(half[(0, 3)].symbol(), "●");
        assert_eq!(half[(0, 0)].symbol(), "·");
    }

    #[test]
    fn radar_scope_moves_with_phase_and_shows_blips() {
        let s = |ph: f64| RadarScope::new([Blip::new(0.25, 0.7)]).phase(ph);
        let (a, b) = (draw(s(0.26), 40, 20), draw(s(0.8), 40, 20));
        assert!(painted(&a) > 50);
        assert_ne!(a, b);
        assert!(
            a.content()
                .iter()
                .any(|c| c.fg != Color::Reset && c.symbol() != " ")
        );
        let steady = draw(s(0.8).fade(false), 40, 20);
        assert_ne!(steady, b);
    }

    #[test]
    fn hex_map_colors_follow_values() {
        let cold = draw(HexMap::new(4, [0.0; 12]), 30, 12);
        let hot = draw(HexMap::new(4, [1.0; 12]).color(Color::Cyan), 30, 12);
        assert_ne!(cold, hot);
        assert!(hot.content().iter().any(|c| matches!(c.fg, Color::Rgb(..))));
        let pulsing = draw(
            HexMap::new(4, [1.0; 12]).color(Color::Cyan).phase(0.4),
            30,
            12,
        );
        assert_ne!(pulsing, hot);
    }

    #[test]
    fn all_instruments_survive_odd_input_and_sizes() {
        let odd = [f64::NAN, f64::INFINITY, -3.0, 0.5, 1e300];
        for (w, h) in [(0, 0), (1, 1), (2, 2), (5, 3), (17, 9), (80, 30)] {
            for blk in [false, true] {
                let b = || blk.then(Block::bordered);
                let mut o = Oscilloscope::new(odd).phase(f64::NAN);
                let mut s = Spectrum::new(odd.iter().cycle().take(40).copied()).peaks(odd);
                let mut d = DotMatrix::new(odd).rows(99);
                let mut r = RadarScope::new([Blip::new(f64::NAN, f64::NAN), Blip::new(9.0, -1.0)])
                    .phase(f64::INFINITY);
                let mut m = HexMap::new(0, odd).phase(f64::NAN);
                if let Some(bl) = b() {
                    o = o.block(bl.clone());
                    s = s.block(bl.clone());
                    d = d.block(bl.clone());
                    r = r.block(bl.clone());
                    m = m.block(bl);
                }
                draw(o, w, h);
                draw(s, w, h);
                draw(d, w, h);
                draw(r, w, h);
                draw(m, w, h);
            }
            draw(Oscilloscope::new([]), w, h);
            draw(Spectrum::new([]), w, h);
            draw(DotMatrix::new([]), w, h);
            draw(RadarScope::new([]), w, h);
            draw(HexMap::new(3, []), w, h);
            draw(HexMap::new(1000, [1.0; 5]), w, h);
        }
    }

    fn count_peaks(o: Oscilloscope) -> usize {
        let v = o.samples;
        (1..v.len() - 1)
            .filter(|&i| v[i] > 0.8 && v[i] >= v[i - 1] && v[i] > v[i + 1])
            .count()
    }

    #[test]
    fn bpm_sets_the_beat_count_for_the_window() {
        // 60 bpm over 5 s = 5 beats, 120 bpm = 10 beats
        assert_eq!(count_peaks(Oscilloscope::ecg_bpm(60.0, 5.0, 1000)), 5);
        assert_eq!(count_peaks(Oscilloscope::ecg_bpm(120.0, 5.0, 1000)), 10);
        // garbage input is clamped, not a panic
        let _ = Oscilloscope::ecg_bpm(f64::NAN, f64::INFINITY, 0);
        let _ = Oscilloscope::ecg_bpm(-5.0, -1.0, 1);
    }

    #[test]
    fn afib_is_irregular_without_p_waves_and_asystole_is_flat() {
        let r = Oscilloscope::rhythm(Rhythm::AFib, 80.0, 10.0, 2000).samples;
        let peaks: Vec<usize> = (1..r.len() - 1)
            .filter(|&i| r[i] > 0.7 && r[i] >= r[i - 1] && r[i] > r[i + 1])
            .collect();
        assert!(peaks.len() >= 5, "{}", peaks.len());
        let gaps: Vec<usize> = peaks.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(
            gaps.iter().max() > gaps.iter().min(),
            "R-R must vary: {gaps:?}"
        );
        let flat = Oscilloscope::rhythm(Rhythm::Asystole, 60.0, 5.0, 200).samples;
        assert!(flat.iter().all(|v| v.abs() < 0.05));
        let vf = Oscilloscope::rhythm(Rhythm::VFib, 60.0, 5.0, 400).samples;
        assert!(vf.iter().any(|v| v.abs() > 0.3));
    }

    #[test]
    fn sweep_erases_ahead_of_the_head_and_label_readout_render() {
        let base = Oscilloscope::ecg(2, 200).grid(false).sweep(true);
        let a = draw(base.clone().phase(0.25), 60, 12);
        let b = draw(base.clone().phase(0.75), 60, 12);
        assert_ne!(a, b);
        assert!(painted(&a) > 0);
        // the erase bar ahead of the head leaves columns blank
        let full = draw(Oscilloscope::ecg(2, 200).grid(false), 60, 12);
        assert!(painted(&a) < painted(&full));
        let t = draw(base.label("II").readout("72 bpm"), 60, 12);
        let row: String = (0..60).map(|x| t[(x, 0)].symbol().to_string()).collect();
        assert!(
            row.contains("II") && row.trim_end().ends_with("72 bpm"),
            "{row:?}"
        );
    }

    #[test]
    fn noise_changes_the_trace_deterministically() {
        let clean = draw(Oscilloscope::ecg(2, 200), 60, 12);
        let noisy = || draw(Oscilloscope::ecg(2, 200).noise(1.0), 60, 12);
        assert_ne!(clean, noisy());
        assert_eq!(noisy(), noisy());
    }

    #[test]
    fn r_peaks_and_heart_rate_recover_the_bpm() {
        let o = Oscilloscope::ecg_bpm(90.0, 10.0, 2500); // 250 Hz
        let peaks = r_peaks(&o.samples, 0.7, 50);
        assert_eq!(peaks.len(), 15);
        let hr = heart_rate(&peaks, 250.0).unwrap();
        assert!((hr - 90.0).abs() < 2.0, "{hr}");
        assert_eq!(heart_rate(&[3], 250.0), None);
        assert_eq!(heart_rate(&peaks, 0.0), None);
        assert!(r_peaks(&[], 0.5, 3).is_empty());
        assert!(r_peaks(&[f64::NAN, 1.0, f64::NAN], 0.5, 3) == vec![1]);
    }

    #[test]
    fn pleth_has_one_pulse_per_beat_with_a_notch() {
        let v = Oscilloscope::pleth(60.0, 4.0, 800).samples;
        assert_eq!(v.len(), 800);
        let peaks = r_peaks(&v, 0.5, 100);
        assert_eq!(peaks.len(), 4);
        assert!(v.iter().all(|x| x.is_finite()));
    }

    #[test]
    fn sweep_buffer_overwrites_at_the_cursor_and_scopes() {
        let mut b = SweepBuffer::new(4);
        for v in [0.1, 0.2, 0.3, 0.4, 0.5] {
            b.push(v);
        }
        assert_eq!(b.samples(), &[0.5, 0.2, 0.3, 0.4]);
        assert_eq!(b.cursor(), 1);
        assert_eq!((b.len(), b.is_empty()), (4, false));
        assert!(painted(&draw(b.scope(), 30, 8)) > 0);
        assert_eq!(SweepBuffer::new(0).len(), 2);
    }

    #[test]
    fn from_stream_scales_the_window() {
        let mut st = crate::Stream::new(4);
        for v in [0.0, 5.0, 10.0, -10.0] {
            st.push(v);
        }
        let o = Oscilloscope::from_stream(&st, 10.0);
        assert_eq!(o.samples, vec![0.0, 0.5, 1.0, -1.0]);
        assert_eq!(Oscilloscope::from_stream(&st, 0.0).samples[1], 5.0);
    }

    #[test]
    fn paper_replaces_the_graticule_and_calibration_adds_a_pulse() {
        let plain = draw(Oscilloscope::new([0.0; 8]).grid(false), 80, 16);
        let paper = draw(Oscilloscope::new([0.0; 8]).grid(false).paper(4.0), 80, 16);
        assert!(painted(&paper) > painted(&plain) + 100);
        let cal = draw(
            Oscilloscope::new([0.0; 8])
                .grid(false)
                .paper(4.0)
                .calibration(true),
            80,
            16,
        );
        assert_ne!(paper, cal);
        // bad window / scale fall back, never panic
        let _ = draw(
            Oscilloscope::ecg(2, 100).paper(f64::NAN).mv_per_unit(-1.0),
            40,
            8,
        );
        let _ = draw(
            Oscilloscope::ecg(2, 100).paper(1e-9).calibration(true),
            40,
            8,
        );
        for (w, h) in [(1, 1), (3, 2), (200, 60)] {
            let _ = draw(Oscilloscope::ecg(2, 100).paper(6.0).calibration(true), w, h);
        }
    }

    fn row_text(b: &Buffer, y: u16) -> String {
        (0..b.area.width)
            .map(|x| b[(x, y)].symbol().to_string())
            .collect()
    }

    #[test]
    fn vital_status_follows_the_range() {
        let v = Vital::new("HR", 72.0).range(50.0, 110.0);
        assert_eq!(v.status(), VitalStatus::Normal);
        assert_eq!(
            Vital::new("HR", 30.0).range(50.0, 110.0).status(),
            VitalStatus::Low
        );
        assert_eq!(
            Vital::new("HR", 130.0).range(50.0, 110.0).status(),
            VitalStatus::High
        );
        assert_eq!(Vital::new("HR", 130.0).status(), VitalStatus::Normal);
        assert_eq!(
            Vital::new("HR", f64::NAN).range(1.0, 2.0).status(),
            VitalStatus::Normal
        );
        assert_eq!(
            Vital::new("HR", 3.0).range(5.0, 1.0).status(),
            VitalStatus::Normal
        );
        assert_eq!(Vital::text("BP", "120/80").status(), VitalStatus::Normal);
    }

    #[test]
    fn vitals_panel_draws_big_numbers_and_alarms_in_red() {
        let panel = VitalsPanel::new([
            Vital::new("HR", 72.0).unit("bpm").range(50.0, 110.0),
            Vital::new("SpO2", 88.0).unit("%").range(94.0, 100.0),
            Vital::text("NIBP", "120/80").unit("mmHg"),
            Vital::new("TEMP", 36.8).decimals(1).unit("C"),
        ]);
        let b = draw(panel.clone(), 120, 7);
        let all: String = (0..7).map(|y| row_text(&b, y)).collect();
        for want in ["HR", "SpO2", "NIBP", "TEMP", "bpm", "mmHg", "▼"] {
            assert!(all.contains(want), "{want}");
        }
        assert!(all.contains('┌') && all.contains('╱'), "big digits drawn");
        // the SpO2 value is red, the HR value is not
        let red = |x0: u16, x1: u16| {
            (0..7).any(|y| {
                (x0..x1).any(|x| {
                    b[(x, y)].fg == Color::Red && "┌│└─├┤╶╴╷╵".contains(b[(x, y)].symbol())
                })
            })
        };
        assert!(red(30, 60) && !red(1, 29));
        // flashing: off-phase differs from on-phase, steady panel equals on-phase
        let on = draw(panel.clone().phase(0.1), 120, 7);
        let off = draw(panel.clone().phase(0.7), 120, 7);
        assert_ne!(on, off);
        assert_eq!(on, draw(panel, 120, 7));
    }

    #[test]
    fn vitals_panel_compact_and_degenerate_sizes() {
        let panel = VitalsPanel::new([
            Vital::new("HR", 72.0).unit("bpm"),
            Vital::new("SpO2", 97.0).unit("%"),
        ]);
        let b = draw(panel.clone(), 40, 1);
        let t = row_text(&b, 0);
        assert!(t.contains("HR 72") && t.contains("SpO2 97"), "{t:?}");
        for (w, h) in [(0, 0), (1, 1), (3, 9), (5, 5), (200, 3)] {
            let _ = draw(panel.clone(), w, h);
        }
        let _ = draw(VitalsPanel::new([]), 20, 5);
        let _ = draw(
            VitalsPanel::new([
                Vital::text("X", "héllo ✓"),
                Vital::new("Y", 1e12).decimals(3),
            ]),
            30,
            6,
        );
    }
}
