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
    Blip, DotMatrix, HexMap, Oscilloscope, RadarScope, Rhythm, Spectrum, Theme, jitter,
};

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
}

const RHYTHMS: [(Rhythm, &str); 4] = [
    (Rhythm::Sinus, "sinus"),
    (Rhythm::AFib, "AFib"),
    (Rhythm::VFib, "VFib"),
    (Rhythm::Asystole, "asystole"),
];

const PAGES: [&str; 5] = [
    "Oscilloscope",
    "Spectrum",
    "DotMatrix",
    "RadarScope",
    "HexMap",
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
                _ => f.render_widget(
                    HexMap::new(7, s.heat.clone())
                        .phase(s.t * 0.3)
                        .theme(s.theme.clone())
                        .block(block),
                    main,
                ),
            }
            if s.page == 0 {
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
        |s| s.t += 0.06,
    )
}
