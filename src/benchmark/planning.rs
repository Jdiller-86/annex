//! A repeatable management session. Commands enter through the same game
//! methods as the UI, including the cost of recalculating the city. Keep
//! the frame counters independent of the GPU's throughput.
use crate::{
    camera::Camera,
    climate::{Season, Settings, Weather},
    district::Style,
    game::Game,
    overlay::Layer,
    region::Side,
    transit::Level,
};
use serde::Serialize;
use winit::keyboard::KeyCode::*;

#[derive(Serialize)]
pub(super) struct Features {
    districts: usize,
    district_programs: usize,
    interchanges: usize,
    regional_gates: usize,
    regional_peak_trips: u32,
    transit_lines: usize,
    transit_riders: u32,
}

impl Features {
    pub(super) fn inspect(g: &Game) -> Self {
        let areas = || g.city.districts.areas.iter().flatten();
        let borders = &g.simulation.region.borders;
        let interchanges: std::collections::BTreeSet<_> = g
            .city
            .roads
            .edges
            .iter()
            .filter_map(|e| e.junction.map(|j| j.anchor))
            .collect();
        Self {
            districts: areas().count(),
            district_programs: areas()
                .map(|d| {
                    let p = d.rules;
                    [p.clean_air, p.grants, p.low_rise, p.reuse]
                        .into_iter()
                        .filter(|b| *b)
                        .count()
                })
                .sum(),
            interchanges: interchanges.len(),
            regional_gates: borders.iter().map(|b| b.gates.len()).sum(),
            regional_peak_trips: borders.iter().map(|b| b.report.trips).sum(),
            transit_lines: g.city.transit_lines.len(),
            transit_riders: g
                .simulation
                .network
                .lines
                .runs
                .iter()
                .map(|r| r.riders)
                .sum::<f32>()
                .round() as u32,
        }
    }
}

pub(super) const STAGES: usize = 24;

pub(super) fn action(frame: usize, frames: usize) -> Option<usize> {
    let stage = frame * STAGES / frames;
    (frame == 0 || stage != (frame - 1) * STAGES / frames).then_some(stage)
}

pub(super) fn perform(g: &mut Game, stage: usize, preset: crate::play::Start) {
    match stage {
        0 => {
            g.key(Escape);
            g.key(Digit3);
            g.key(KeyP);
        }
        1 => {
            let id = g
                .tools
                .planner
                .selected
                .expect("planning benchmark needs a district");
            assert!(g.district_change(|plan| {
                let style = &mut plan.areas[id].as_mut().unwrap().style;
                *style = if *style == Style::Heritage {
                    Style::Garden
                } else {
                    Style::Heritage
                };
            }));
            g.tools.planner.natural = true;
        }
        3 => {
            let id = g.tools.planner.selected.unwrap();
            assert!(g.district_change(|plan| {
                let rule = &mut plan.areas[id].as_mut().unwrap().rules.reuse;
                *rule = !*rule;
            }));
        }
        4 | 5 => g.undo(),
        6 => {
            g.key(Escape);
            g.key(KeyT);
            g.overlay = Layer::Transit;
        }
        7 if !g.city.transit_lines.is_empty() => {
            let mut line = g.city.transit_lines[0].clone();
            line.level = if line.level == Level::Frequent {
                Level::Regular
            } else {
                Level::Frequent
            };
            g.save_line(Some(0), line)
                .expect("retime the first service");
        }
        8 if !g.city.transit_lines.is_empty() => g.undo(),
        9 => g.overlay = Layer::Traffic,
        10 => {
            g.key(Escape);
            g.key(KeyJ);
            g.tools.region.side = Side::ALL
                .into_iter()
                .max_by_key(|&s| g.simulation.region.borders[s as usize].report.trips)
                .unwrap();
            g.region_map();
        }
        12 => g.visit_border(),
        14 => {
            g.key(Escape);
            g.key(KeyK);
            let settings = Settings {
                season: Some(Season::Winter),
                weather: Some(Weather::Snow),
            };
            g.climate.select(settings, g.city.seed, g.calendar());
            g.goal = Camera::map();
        }
        16 => {
            g.key(Escape);
            g.key(KeyN);
            g.goal = preset.street();
        }
        20 => g.key(KeyF),
        21 => g.key(KeyY),
        22 => {
            g.key(Escape);
            g.key(KeyN);
            g.goal = Camera::default();
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Options, play::Start};

    #[test]
    fn every_stage_runs_once_and_restores_the_original_city() {
        for frames in [STAGES, 25, 218, 2400, 5401] {
            assert!((0..frames).filter_map(|i| action(i, frames)).eq(0..STAGES));
        }
        let mut g = Game::new(&Options {
            preset: Start::Alder,
            ..Options::parse()
        });
        let initial = g.city.clone();
        let mut edits = 0;
        for i in 0..STAGES {
            let len = g.tools.history.len();
            perform(&mut g, i, Start::Alder);
            edits += usize::from(len != g.tools.history.len());
            assert_eq!(g.speed, 8);
        }
        assert!(g.city == initial);
        assert_eq!(edits, 4);
        assert!(g.tools.history.is_empty());
        assert_eq!(g.climate.settings.weather, Some(Weather::Snow));
    }
}
