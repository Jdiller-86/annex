//! Career play. A growing population earns grants and opens new tools.
//! Samples, sandboxes and earlier saves carry no progress and lock nothing.
use crate::{
    city::{City, Service},
    game::Game,
    road::RoadKind,
    tools::Tool,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub level: u8,
    /// The council steps in once if the treasury runs dry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bailed_out: bool,
}
impl Progress {
    pub fn valid(self) -> bool {
        (self.level as usize) < MILESTONES.len()
    }
}

pub struct Milestone {
    pub name: &'static str,
    pub residents: u32,
    pub grant: i64,
    pub unlocks: &'static str,
}
const fn milestone(
    name: &'static str,
    residents: u32,
    grant: i64,
    unlocks: &'static str,
) -> Milestone {
    Milestone {
        name,
        residents,
        grant,
        unlocks,
    }
}
pub const MILESTONES: [Milestone; 9] = [
    milestone(
        "Settlement",
        0,
        0,
        "Streets, utilities, parks and low density",
    ),
    milestone(
        "Hamlet",
        200,
        10_000,
        "School, clinic, plaza, medium density",
    ),
    milestone(
        "Village",
        600,
        20_000,
        "Fire, police, solar, library, avenues",
    ),
    milestone(
        "Town",
        1_500,
        35_000,
        "Buses, offices, high school, town hall",
    ),
    milestone(
        "Large town",
        4_000,
        60_000,
        "Highways, interchanges, emergency HQs",
    ),
    milestone(
        "City",
        9_500,
        120_000,
        "High density, college, metro, hospital",
    ),
    milestone(
        "Large city",
        25_000,
        220_000,
        "Museum, gardens and tourism office",
    ),
    milestone("Metropolis", 60_000, 450_000, "Nuclear power and stadium"),
    milestone("Megacity", 150_000, 1_000_000, "Observation tower"),
];
const LOCKS: [&str; 9] = [
    "",
    "Opens at Hamlet   ·   200 residents",
    "Opens at Village   ·   600 residents",
    "Opens at Town   ·   1,500 residents",
    "Opens at Large town   ·   4,000 residents",
    "Opens at City   ·   9,500 residents",
    "Opens at Large city   ·   25,000 residents",
    "Opens at Metropolis   ·   60,000 residents",
    "Opens at Megacity   ·   150,000 residents",
];
const BAILOUT: i64 = 40_000;
/// Share of the sandbox building rate.
pub const GROWTH: f32 = 0.1;
/// Enough for a first neighbourhood with its utilities, not a whole city.
pub const FUNDS: i64 = 120_000;

pub(crate) fn level_for(tool: Tool) -> u8 {
    use Service::*;
    match tool {
        Tool::Place(School | Health | Plaza) => 1,
        Tool::Place(Fire | Police | Library | Solar) | Tool::Road(RoadKind::Avenue) => 2,
        Tool::Place(Bus | HighSchool | Sports | TownHall)
        | Tool::Zone(crate::city::Zone::Office) => 3,
        Tool::Place(Incinerator | FireHq | PoliceHq)
        | Tool::Road(RoadKind::Highway)
        | Tool::Junction(_) => 4,
        Tool::Place(Metro | College | Hospital) => 5,
        Tool::Place(Garden | Museum) => 6,
        Tool::Place(Reactor | Stadium) => 7,
        Tool::Place(Tower) => 8,
        _ => 0,
    }
}

impl City {
    pub(crate) fn lock(&self, level: u8) -> Option<&'static str> {
        self.progress
            .filter(|p| p.level < level)
            .map(|_| LOCKS[level as usize])
    }
    /// Why a tool is not available yet.
    pub fn tool_lock(&self, tool: Tool) -> Option<&'static str> {
        self.lock(level_for(tool))
    }
    pub fn density_lock(&self, density: u8) -> Option<&'static str> {
        self.lock([0, 0, 1, 5][density.min(3) as usize])
    }
    /// The current rank and the next one, for cities with a career.
    pub fn rank(&self) -> Option<(&'static Milestone, Option<&'static Milestone>)> {
        let level = self.progress?.level as usize;
        Some((&MILESTONES[level], MILESTONES.get(level + 1)))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub title: String,
    pub lines: [String; 2],
    pub since: f32,
}

impl City {
    /// Both the advisor and the live game credit each one-time receipt once.
    /// Presentation of promotions and warnings belongs to the running city.
    pub(crate) fn credit_progress(&mut self, residents: u32) -> (Option<u8>, bool) {
        let Some(mut progress) = self.progress else {
            return (None, false);
        };
        let old = progress.level;
        while let Some(next) = MILESTONES.get(progress.level as usize + 1)
            && residents >= next.residents
        {
            progress.level += 1;
            self.cash += next.grant;
        }
        let relief = self.cash < 0 && !progress.bailed_out;
        if relief {
            progress.bailed_out = true;
            self.cash += BAILOUT;
        }
        self.progress = Some(progress);
        ((old < progress.level).then_some(old + 1), relief)
    }
}

impl Game {
    /// A large redevelopment can cross several thresholds at once. Each
    /// rank gets its own page. Money has already been credited exactly once.
    pub(crate) fn dismiss_award(&mut self) {
        self.slots.award = self.slots.award.and_then(|page| {
            self.city
                .progress
                .filter(|p| page < p.level)
                .map(|_| page + 1)
        });
        self.keys.clear();
    }
    /// Award every milestone reached since the last simulation update.
    pub(crate) fn advance_career(&mut self) {
        let (promotion, relief) = self
            .city
            .credit_progress(self.simulation.stats.population());
        if let Some(first) = promotion {
            #[cfg(feature = "households")]
            let deferred = self.life.defer_award(first);
            #[cfg(not(feature = "households"))]
            let deferred = false;
            if !deferred {
                self.slots.award.get_or_insert(first);
                self.keys.clear();
                self.sound.play(crate::sound::Cue::Milestone);
            }
        }
        if relief {
            self.banner = Some(Banner {
                title: "The council steps in".into(),
                lines: [
                    format!("{} emergency grant", crate::hud::money(BAILOUT)),
                    "This happens once. Balance the budget before it runs out.".into(),
                ],
                since: self.seconds,
            });
            self.sound.play(crate::sound::Cue::Warning);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Options;

    #[test]
    fn milestones_rise_and_every_locked_tool_says_when_it_opens() {
        for pair in MILESTONES.windows(2) {
            assert!(pair[0].residents < pair[1].residents && pair[0].grant < pair[1].grant);
        }
        let mut city = City::empty(1);
        let metro = Tool::Place(Service::Metro);
        assert!(city.tool_lock(metro).is_none(), "sandboxes lock nothing");
        city.progress = Some(Progress::default());
        assert!(city.tool_lock(metro).unwrap().contains("9,500"));
        assert!(city.tool_lock(Tool::Place(Service::Power)).is_none());
        assert!(city.density_lock(1).is_none());
        for level in 1..9u8 {
            let m = &MILESTONES[level as usize];
            assert!(LOCKS[level as usize].contains(m.name));
            let digits: String = LOCKS[level as usize]
                .chars()
                .filter(char::is_ascii_digit)
                .collect();
            assert_eq!(digits, m.residents.to_string());
        }
        // Each growth gate opens with the density that needs it.
        assert!(MILESTONES[1].residents <= 400);
        assert_eq!(MILESTONES[5].residents, 9_500);
    }

    #[test]
    fn a_growing_town_earns_each_grant_once_and_undo_keeps_it() {
        let mut game = Game::new(&Options::parse());
        game.city = crate::play::starter(&game.land).unwrap();
        game.rebuild();
        let cash = game.city.cash;
        game.advance_career();
        assert_eq!(game.city.cash, cash, "samples have no career");
        game.city.progress = Some(Progress::default());
        let old = game.city.clone();
        game.advance_career();
        assert_eq!(game.city.progress.unwrap().level, 2);
        assert_eq!(game.city.cash, cash + 30_000);
        assert_eq!(game.slots.award, Some(1));
        let before = game.city.tick;
        game.tick(1.);
        assert_eq!(game.city.tick, before);
        use winit::keyboard::KeyCode;
        game.key(KeyCode::Enter);
        assert_eq!(game.slots.award, Some(2));
        game.key(KeyCode::Escape);
        assert!(!game.slots.modal());
        game.advance_career();
        assert_eq!(game.city.cash, cash + 30_000);
        // Undoing construction from before the award must not repeat it.
        game.finish_edit(old, Ok("Test".into()));
        game.undo();
        assert_eq!(game.city.progress.unwrap().level, 2);
        game.city.cash = -5;
        game.advance_career();
        assert_eq!(game.city.cash, BAILOUT - 5);
        game.city.cash = -5;
        game.advance_career();
        assert_eq!(game.city.cash, -5);
    }

    #[test]
    fn locked_tools_never_build_and_do_not_charge() {
        let mut game = Game::new(&Options::parse());
        game.city.progress = Some(Progress::default());
        let before = game.city.clone();
        game.tools.choose(Tool::Road(RoadKind::Highway));
        game.apply_tool(glam::vec2(-300., -300.), glam::vec2(100., -300.));
        assert!(game.city == before);
        assert!(game.tools.message.contains("Large town"));
        game.tools.choose(Tool::Road(RoadKind::Street));
        game.apply_tool(glam::vec2(-300., -300.), glam::vec2(100., -300.));
        assert!(game.city.cash < before.cash);
    }

    /// A careful mayor who lays the same districts as the replay, but only
    /// with open tools, the density on offer and money already in hand.
    #[test]
    fn a_career_is_winnable_from_an_empty_map_with_only_open_tools() {
        use crate::{
            city::Brush,
            play::{Action, DISTRICTS, draft},
            simulation::MONTH,
        };
        let mut game = Game::new(&Options::parse());
        game.city.progress = Some(Progress::default());
        game.city.cash = FUNDS;
        let mut waiting: Vec<Action> = Vec::new();
        let mut districts = 0;
        let mut reached = [None; 9];
        reached[0] = Some(0);
        for month in 0..60 {
            if game.city.cash > 110_000 && districts < DISTRICTS.len() {
                let (x, z) = DISTRICTS[districts];
                let corner = glam::vec2((x * 640) as f32, (z * 576) as f32);
                waiting.extend(draft(corner, districts));
                districts += 1;
            }
            // Anything still locked stays on the list for a later month.
            for action in std::mem::take(&mut waiting) {
                let city = &mut game.city;
                let done = match action {
                    Action::Road(a, b, kind, stroke) => {
                        // Streets first; widen them when avenues open.
                        let open = city.tool_lock(Tool::Road(kind)).is_none();
                        let kind = if open { kind } else { RoadKind::Street };
                        let _ =
                            city.road(&game.land, &crate::road::paths(a, b, stroke, None), kind);
                        open
                    }
                    Action::Place(p, kind) => {
                        let open = city.tool_lock(Tool::Place(kind)).is_none()
                            && city.cash > kind.price() + 15_000;
                        if open {
                            let _ = city.place(&game.land, p, kind);
                        }
                        open
                    }
                    Action::Zone(a, b, zone, density) => {
                        let open = (1..=density)
                            .rev()
                            .find(|&d| city.density_lock(d).is_none())
                            .unwrap();
                        let _ = city.zone(&game.land, Brush { a, b }, zone, open);
                        open == density
                    }
                };
                if !done {
                    waiting.push(action);
                }
            }
            game.rebuild();
            for _ in 0..MONTH {
                game.simulation.step(&mut game.city);
            }
            game.advance_career();
            let progress = game.city.progress.unwrap();
            for first in &mut reached[..=progress.level as usize] {
                first.get_or_insert(month + 1);
            }
            assert!(!progress.bailed_out, "a careful mayor needs no rescue");
        }
        let at = |level: usize| reached[level].unwrap_or(999);
        // Months last a minute. The first reward comes quickly, then
        // each rank takes longer than a glance but never stalls.
        assert!(at(1) <= 2, "{reached:?}");
        assert!((3..=8).contains(&at(3)), "{reached:?}");
        assert!((12..=24).contains(&at(5)), "{reached:?}");
        assert!((36..=60).contains(&at(8)), "{reached:?}");
    }
}
