//! Instrument panels: Oscilloscope, Spectrum, DotMatrix, RadarScope, HexMap.
//! Keys: Tab/→ next page · ← previous · t/T theme · q quit
//! ECG page: r rhythm · +/- bpm · s sweep · n noise

#[path = "common/mod.rs"]
mod common;

use common::{Rng, help, run};
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Layout},
    widgets::Block,
};
use std::time::Duration;
use tui_chart::{
    Blip, DotMatrix, HexMap, Oscilloscope, RadarScope, Rhythm, Spectrum, SweepBuffer, Theme, Vital,
    VitalsPanel, heart_rate, jitter, r_peaks,
};

/// Sample rate of the live monitor page.
const HZ: f64 = 250.0;

/// A live bedside monitor: ECG and pleth samples arrive one chunk per tick.
struct Monitor {
    ecg_src: Vec<f64>,
    pleth_src: Vec<f64>,
    idx: usize,
    ecg: SweepBuffer,
    pleth: SweepBuffer,
}

impl Monitor {
    fn new(rhythm: Rhythm, bpm: f64) -> Self {
        let n = (HZ * 12.0) as usize;
        Self {
            ecg_src: Oscilloscope::rhythm(rhythm, bpm, 12.0, n)
                .samples()
                .to_vec(),
            pleth_src: Oscilloscope::pleth(bpm, 12.0, n).samples().to_vec(),
            idx: 0,
            ecg: SweepBuffer::new((HZ * 6.0) as usize),
            pleth: SweepBuffer::new((HZ * 6.0) as usize),
        }
    }

    /// Feed `n` new samples, as if they came from a sensor.
    fn tick(&mut self, n: usize, flat: bool) {
        for _ in 0..n {
            let i = self.idx % self.ecg_src.len();
            self.ecg.push(self.ecg_src[i]);
            self.pleth.push(if flat { 0.0 } else { self.pleth_src[i] });
            self.idx += 1;
        }
    }

    /// Heart rate measured from the last 6 s of the ECG signal.
    fn measured_hr(&self) -> Option<f64> {
        let end = self.idx % self.ecg_src.len();
        let start = end.saturating_sub((HZ * 6.0) as usize);
        heart_rate(
            &r_peaks(&self.ecg_src[start..end], 0.7, (HZ * 0.25) as usize),
            HZ,
        )
    }
}

struct State {
    theme: Theme,
    page: usize,
    t: f64,
    blips: Vec<Blip>,
    heat: Vec<f64>,
    rhythm: usize,
    bpm: f64,
    sweep: bool,
    noise: bool,
    mon: Monitor,
    mon_key: (usize, i64),
}

const RHYTHMS: [(Rhythm, &str); 4] = [
    (Rhythm::Sinus, "sinus"),
    (Rhythm::AFib, "AFib"),
    (Rhythm::VFib, "VFib"),
    (Rhythm::Asystole, "asystole"),
];

const PAGES: [&str; 6] = [
    "Oscilloscope",
    "Spectrum",
    "DotMatrix",
    "RadarScope",
    "HexMap",
    "Monitor",
];

fn main() -> anyhow::Result<()> {
    let mut rng = Rng::new(7);
    let blips = (0..7)
        .map(|_| Blip::new(rng.f64(), 0.2 + 0.75 * rng.f64()))
        .collect();
    let heat = (0..42).map(|_| rng.f64()).collect();
    run(
        State {
            theme: Theme::default(),
            page: 0,
            t: 0.0,
            blips,
            heat,
            rhythm: 0,
            bpm: 72.0,
            sweep: true,
            noise: true,
            mon: Monitor::new(Rhythm::Sinus, 72.0),
            mon_key: (0, 72),
        },
        Duration::from_millis(60),
        |f, s| {
            let [main, bar] =
                Layout::vertical([Constraint::Min(5), Constraint::Length(2)]).areas(f.area());
            let block = Block::bordered().title(format!(" {} ", PAGES[s.page]));
            match s.page {
                0 => {
                    let (rhythm, name) = RHYTHMS[s.rhythm];
                    let readout = match rhythm {
                        Rhythm::Sinus | Rhythm::AFib => format!("{name} {:.0} bpm", s.bpm),
                        _ => format!("{name} -- bpm"),
                    };
                    let phase = if s.sweep { s.t * 0.12 } else { s.t * 0.05 };
                    f.render_widget(
                        Oscilloscope::rhythm(rhythm, s.bpm, 6.0, 480)
                            .sweep(s.sweep)
                            .noise(if s.noise { 0.5 } else { 0.0 })
                            .label("II  25 mm/s")
                            .readout(readout)
                            .phase(phase)
                            .theme(s.theme.clone())
                            .block(block),
                        main,
                    );
                }
                1 => {
                    let v: Vec<f64> = (0..24)
                        .map(|i| jitter(0.55 + 0.4 * ((i as f64) * 0.5).sin().abs(), i, s.t * 3.0))
                        .collect();
                    let peaks: Vec<f64> =
                        (0..24).map(|i| jitter(0.9, i, s.t * 3.0 - 0.4)).collect();
                    f.render_widget(
                        Spectrum::new(v)
                            .peaks(peaks)
                            .theme(s.theme.clone())
                            .block(block),
                        main,
                    );
                }
                2 => {
                    let v: Vec<f64> = (0..40).map(|i| jitter(0.9, i, s.t * 2.0)).collect();
                    f.render_widget(DotMatrix::new(v).theme(s.theme.clone()).block(block), main);
                }
                3 => f.render_widget(
                    RadarScope::new(s.blips.clone())
                        .phase(s.t * 0.25)
                        .theme(s.theme.clone())
                        .block(block),
                    main,
                ),
                5 => {
                    let (rhythm, name) = RHYTHMS[s.rhythm];
                    let hr = s.mon.measured_hr();
                    let dead = matches!(rhythm, Rhythm::VFib | Rhythm::Asystole);
                    let spo2 = if dead {
                        84.0
                    } else {
                        97.0 - (s.t * 0.3).sin().abs() * 2.0
                    };
                    let inner = block.inner(main);
                    f.render_widget(block, main);
                    let [vit, ecg, pleth] = Layout::vertical([
                        Constraint::Length(7),
                        Constraint::Min(8),
                        Constraint::Length(6),
                    ])
                    .areas(inner);
                    f.render_widget(
                        VitalsPanel::new([
                            Vital::new("HR", hr.unwrap_or(f64::NAN))
                                .unit("bpm")
                                .range(50.0, 110.0),
                            Vital::new("SpO2", spo2).unit("%").range(94.0, 100.0),
                            Vital::text("NIBP", "118/76").unit("mmHg"),
                            Vital::new("TEMP", 36.8).decimals(1).unit("°C"),
                        ])
                        .phase(s.t * 0.5)
                        .theme(s.theme.clone()),
                        vit,
                    );
                    f.render_widget(
                        s.mon
                            .ecg
                            .scope()
                            .paper(6.0)
                            .calibration(true)
                            .label(format!("II · {name}"))
                            .readout("25 mm/s  10 mm/mV")
                            .theme(s.theme.clone()),
                        ecg,
                    );
                    f.render_widget(
                        s.mon
                            .pleth
                            .scope()
                            .label("PLETH")
                            .color(ratatui::style::Color::Cyan)
                            .theme(s.theme.clone())
                            .grid(false),
                        pleth,
                    );
                }
                _ => f.render_widget(
                    HexMap::new(7, s.heat.clone())
                        .phase(s.t * 0.3)
                        .theme(s.theme.clone())
                        .block(block),
                    main,
                ),
            }
            if s.page == 0 || s.page == 5 {
                help(
                    f,
                    bar,
                    " r rhythm · +/- bpm · s sweep · n noise · Tab next · t/T theme · q quit",
                );
            } else {
                help(f, bar, " Tab next · ← prev · t/T theme · q quit");
            }
        },
        |s, key| {
            match key {
                KeyCode::Tab | KeyCode::Right => s.page = (s.page + 1) % PAGES.len(),
                KeyCode::Left => s.page = (s.page + PAGES.len() - 1) % PAGES.len(),
                KeyCode::Char('r') => s.rhythm = (s.rhythm + 1) % RHYTHMS.len(),
                KeyCode::Char('+' | '=') => s.bpm = (s.bpm + 8.0).min(220.0),
                KeyCode::Char('-') => s.bpm = (s.bpm - 8.0).max(30.0),
                KeyCode::Char('s') => s.sweep = !s.sweep,
                KeyCode::Char('n') => s.noise = !s.noise,
                KeyCode::Char('t') => s.theme = s.theme.next(),
                KeyCode::Char('T') => s.theme = s.theme.prev(),
                KeyCode::Char('q') | KeyCode::Esc => return true,
                _ => {}
            }
            false
        },
        |s| {
            s.t += 0.06;
            // rebuild the live source when rhythm or bpm changed
            let key = (s.rhythm, s.bpm as i64);
            if key != s.mon_key {
                s.mon = Monitor::new(RHYTHMS[s.rhythm].0, s.bpm);
                s.mon_key = key;
            }
            let flat = matches!(RHYTHMS[s.rhythm].0, Rhythm::Asystole);
            s.mon.tick((HZ * 0.06) as usize, flat);
        },
    )
}
