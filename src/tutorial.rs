//! A guided first city. Each lesson has a reason and a few things to do, and
//! watches the real city for them, so any way of getting there counts. The
//! map shows a place for every step, but the player is free to pick another.
use crate::{
    camera::Camera,
    city::{City, Parcel, SERVICES, Service, ZONES, Zone, plots::Plot},
    construction::rgb,
    game::Game,
    hud::dock::Spot,
    land::{Land, inside},
    overlay::Layer,
    road::{self, Block, Edge, RoadKind, Stroke},
    scene::Scene,
    tools::{Look, Pane, Sweep, Tool},
};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct Step {
    pub text: &'static str,
    pub how: &'static str,
}
pub struct Lesson {
    pub title: &'static str,
    pub why: &'static str,
    pub steps: &'static [Step],
}
const fn step(text: &'static str, how: &'static str) -> Step {
    Step { text, how }
}

pub const LESSONS: [Lesson; 10] = [
    Lesson {
        title: "Look around",
        why: "This is your land. You can look at it from any side and any height.",
        steps: &[
            step(
                "Move the map",
                "Press W A S D or the arrow keys, or hold the middle mouse button and drag.",
            ),
            step(
                "Turn and tilt the view",
                "Hold the right mouse button and drag.",
            ),
            step(
                "Zoom in and out",
                "Turn the mouse wheel. The view moves toward the cursor.",
            ),
        ],
    },
    Lesson {
        title: "Lay out the streets",
        why: "Everything stands beside a street. A block is sized so that buildings fill both of its sides.",
        steps: &[
            step(
                "Open Roads",
                "It is in the bar at the bottom of the screen.",
            ),
            step(
                "Pick the Blocks shape",
                "It builds whole blocks at once. Medium suits most of a city.",
            ),
            step(
                "Build six blocks or more",
                "Press on the first marker on the map, drag to the second and let go.",
            ),
        ],
    },
    Lesson {
        title: "Zone homes",
        why: "You decide what may grow where. People then build there by themselves.",
        steps: &[
            step(
                "Open Zones",
                "Each square on the ground is a plot for one building.",
            ),
            step(
                "Fill four blocks with homes",
                "Click a marked block. Every click fills the whole block.",
            ),
        ],
    },
    Lesson {
        title: "Make room for work",
        why: "Residents need jobs and shops. Industry is noisy and dirty, so keep it away from homes.",
        steps: &[
            step(
                "Zone a block of shops",
                "Pick Shops, then click a block next to the homes.",
            ),
            step(
                "Zone a block of industry",
                "Pick Industry, then click a block far from the homes.",
            ),
        ],
    },
    Lesson {
        title: "Power, water, recycling",
        why: "One of each serves every street connected to it. Power and recycling pollute the air around them.",
        steps: &[
            step(
                "Build a power plant",
                "Open Utilities and place it beside a street, near the industry.",
            ),
            step(
                "Build a water tower",
                "It is clean, so it can stand anywhere on the same streets.",
            ),
            step(
                "Build a recycling centre",
                "Keep it with the power plant, away from homes.",
            ),
        ],
    },
    Lesson {
        title: "Start the clock",
        why: "Time stood still while you planned. Buildings go up as soon as it runs.",
        steps: &[
            step("Start time", "Press Space, or 1× in the corner below."),
            step(
                "Welcome 50 residents",
                "This takes a moment. 3× and 8× make time pass faster.",
            ),
        ],
    },
    Lesson {
        title: "Follow the demand",
        why: "Three bars show what people ask for. Zone more of what is high and wait with the rest.",
        steps: &[
            step(
                "Point at a demand bar",
                "They are in the middle of the bottom edge. Clicking one picks its zone.",
            ),
            step(
                "Zone six more plots",
                "Choose what has the highest demand. Add streets if you need room.",
            ),
            step(
                "Grow to 200 residents",
                "Keep time running, and answer demand as it rises.",
            ),
        ],
    },
    Lesson {
        title: "Find out what is wrong",
        why: "Markers over the city show problems where they happen. Info views colour the map to show why.",
        steps: &[
            step(
                "Open Info views",
                "The first button on the right of the bar.",
            ),
            step(
                "Show a view, such as Power",
                "Green plots have enough. Red ones run short.",
            ),
            step(
                "Click any building",
                "Its card shows who lives or works there and what it lacks.",
            ),
        ],
    },
    Lesson {
        title: "Look after people",
        why: "Schools, clinics and parks help the homes around them. Better homes pay more tax.",
        steps: &[
            step("Open Services", "More of them open as the city grows."),
            step(
                "Build a school, clinic or park",
                "Place it among the homes. The ring shows how far it reaches.",
            ),
        ],
    },
    Lesson {
        title: "Mind the money",
        why: "Taxes come in and running costs go out every month. The city can grow while the balance is green.",
        steps: &[
            step(
                "Open the budget",
                "Taxes are at the top, running costs below. Both can change.",
            ),
            step(
                "Save your city",
                "Press F5, or open Menu and choose Save city.",
            ),
        ],
    },
];

/// What the lessons need to know about the player's hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Moved,
    Turned,
    Zoomed,
    ReadDemand,
    Saved,
}

/// Kept with the city, so that a lesson survives a break.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tutorial {
    on: bool,
    lesson: usize,
    /// Steps already done, one bit each. They stay done.
    done: u8,
    /// Zoned plots when the lesson began.
    before: usize,
    #[serde(skip)]
    acts: u8,
    #[serde(skip)]
    moved: f32,
    #[serde(skip)]
    advice: Option<(Key, Option<Advice>)>,
    /// Seconds on the clock when the last step was ticked off.
    #[serde(skip)]
    pub ticked: f32,
}
type Key = (usize, usize, [usize; 4]);

/// A place on the map for the current step.
#[derive(Clone, Debug)]
pub enum Advice {
    Drag { from: Vec2, to: Vec2 },
    Zone { zone: Zone, plots: Vec<Parcel> },
    Site { kind: Service, parcel: Parcel },
}
impl Advice {
    pub fn centre(&self) -> Vec2 {
        match self {
            Self::Drag { from, to } => (*from + *to) * 0.5,
            Self::Zone { plots, .. } => {
                plots.iter().map(|p| p.pos).sum::<Vec2>() / plots.len().max(1) as f32
            }
            Self::Site { parcel, .. } => parcel.pos,
        }
    }
}

impl Tutorial {
    pub fn active(&self) -> bool {
        self.on
    }
    pub fn idle(&self) -> bool {
        !self.on
    }
    pub fn valid(&self) -> bool {
        self.lesson < LESSONS.len()
    }
    pub fn start(&mut self) {
        *self = Self {
            on: true,
            ..Default::default()
        };
    }
    pub fn stop(&mut self) {
        *self = Self::default();
    }
    pub fn number(&self) -> usize {
        self.lesson
    }
    pub fn lesson(&self) -> &'static Lesson {
        &LESSONS[self.lesson]
    }
    pub fn did(&self, step: usize) -> bool {
        self.done & (1 << step) != 0
    }
    /// The first step still to do, or none when the lesson is complete.
    pub fn current(&self) -> Option<usize> {
        (0..self.lesson().steps.len()).find(|&i| !self.did(i))
    }
    pub fn note(&mut self, act: Act) {
        self.acts |= 1 << act as u8;
    }
    /// Moving counts after a real change of view, not after one key tap.
    pub fn travelled(&mut self, share: f32) {
        self.moved += share;
        if self.moved > 0.3 {
            self.note(Act::Moved);
        }
    }
    fn noted(&self, act: Act) -> bool {
        self.acts & (1 << act as u8) != 0
    }
    fn turn_to(&mut self, lesson: usize, before: usize) {
        self.lesson = lesson.min(LESSONS.len() - 1);
        self.done = 0;
        self.before = before;
        self.acts = 0;
        self.moved = 0.;
        self.advice = None;
    }
}

/// Areas closed in by streets, from Euler's formula for a flat network.
fn enclosed(edges: &[Edge]) -> usize {
    let mut group: HashMap<usize, usize> = HashMap::new();
    let root = |group: &mut HashMap<usize, usize>, n: usize| {
        let mut top = n;
        while let Some(&up) = group.get(&top).filter(|&&up| up != top) {
            top = up;
        }
        group.insert(n, top);
        top
    };
    let mut loops = 0;
    for e in edges {
        let (a, b) = (root(&mut group, e.a), root(&mut group, e.b));
        if a == b {
            loops += 1;
        } else {
            group.insert(b, a);
        }
    }
    loops
}

const COLUMNS: f32 = 4.;
const ROWS: f32 = 3.;

/// Level, open ground for the first blocks, as close to the camera as possible.
fn first_blocks(land: &Land, scene: &Scene, near: Vec2) -> Option<[Vec2; 2]> {
    let size = Block::Medium.size(RoadKind::Street);
    let span = size * vec2(COLUMNS, ROWS);
    let empty = City::empty(land.seed);
    let mut best: Option<(f32, [Vec2; 2])> = None;
    let mut spots: Vec<Vec2> = (-14..=14)
        .flat_map(|i| (-14..=14).map(move |j| vec2(i as f32, j as f32) * 96.))
        .collect();
    spots.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    let woods: Vec<Vec2> = scene
        .chunks
        .iter()
        .flat_map(|c| &c.trees)
        .map(|t| t.at())
        .filter(|t| (*t - near).abs().max_element() < 1700.)
        .collect();
    let mut tried = 0;
    for d in spots {
        let a = ((near + d - span * 0.5) / road::GRID).round() * road::GRID;
        let b = a + span;
        if !inside(a - 80.) || !inside(b + 80.) {
            continue;
        }
        let lines = road::blocks(a, b, Vec2::X, size).0;
        if empty.road_plan(land, &lines, RoadKind::Street).is_err() {
            continue;
        }
        let mut trial = empty.clone();
        trial.roads.build(&lines, RoadKind::Street);
        let plots = trial.plots(land, a, b, false).len() as f32;
        let trees = woods
            .iter()
            .filter(|t| t.cmpge(a).all() && t.cmple(b).all())
            .count() as f32;
        let score = plots - trees * 0.06 - d.length() * 0.01;
        if best.is_none_or(|(n, _)| score > n) {
            best = Some((score, [a, b]));
        }
        tried += 1;
        // Every inner plot usable, or good enough after a fair search.
        if (plots >= COLUMNS * ROWS * 8. && trees < 60.) || tried > 60 {
            break;
        }
    }
    best.map(|(_, ends)| ends)
}

impl Game {
    fn zoned(&self, zone: Zone) -> usize {
        self.city.lots.iter().filter(|l| l.zone == zone).count()
    }
    fn built(&self, kind: Service) -> bool {
        self.city.sites.iter().any(|s| s.kind == kind)
    }

    /// Progress of a step as an amount and its goal.
    pub(crate) fn lesson_count(&self, lesson: usize, step: usize) -> Option<[usize; 2]> {
        let people = self.simulation.stats.population() as usize;
        Some(match (lesson, step) {
            (1, 2) => [enclosed(&self.city.roads.edges), 6],
            (2, 1) => [self.zoned(Zone::Housing), 24],
            (3, 0) => [self.zoned(Zone::Commerce), 6],
            (3, 1) => [self.zoned(Zone::Industry), 6],
            (5, 1) => [people, 50],
            (6, 1) => [self.city.lots.len().saturating_sub(self.tutorial.before), 6],
            (6, 2) => [people, 200],
            _ => return None,
        })
    }

    fn step_met(&self, lesson: usize, step: usize) -> bool {
        if let Some([have, goal]) = self.lesson_count(lesson, step) {
            return have >= goal;
        }
        let t = &self.tutorial;
        let tool = self.tools.current;
        match (lesson, step) {
            (0, 0) => t.noted(Act::Moved),
            (0, 1) => t.noted(Act::Turned),
            (0, 2) => t.noted(Act::Zoomed),
            (1, 0) => matches!(tool, Tool::Road(_)),
            (1, 1) => matches!(tool, Tool::Road(_)) && self.tools.stroke == Stroke::Blocks,
            (2, 0) => matches!(tool, Tool::Zone(_)),
            (4, i) => self.built(SERVICES[i]),
            (5, 0) => self.speed > 0,
            (6, 0) => t.noted(Act::ReadDemand),
            (7, 0) => self.tools.pane == Pane::Data || self.overlay != Layer::None,
            (7, 1) => self.overlay != Layer::None,
            (7, 2) => self
                .tools
                .selected
                .is_some_and(|p| self.city.lots.iter().any(|l| l.parcel.contains(p, 0.65))),
            (8, 0) => matches!(tool, Tool::Place(k) if (3..8).contains(&k.index())),
            (8, 1) => SERVICES[3..8].iter().any(|&k| self.built(k)),
            (9, 0) => self.tools.pane == Pane::Budget,
            (9, 1) => t.noted(Act::Saved),
            _ => false,
        }
    }

    /// Tick off whatever the player has done since the last frame.
    pub(crate) fn follow_tutorial(&mut self) {
        if !self.tutorial.on || self.slots.modal() {
            return;
        }
        let lesson = self.tutorial.lesson;
        for i in 0..self.tutorial.lesson().steps.len() {
            if !self.tutorial.did(i) && self.step_met(lesson, i) {
                self.tutorial.done |= 1 << i;
                self.tutorial.ticked = self.seconds;
                let cue = if self.tutorial.current().is_none() {
                    crate::sound::Cue::Milestone
                } else {
                    crate::sound::Cue::Zone
                };
                self.sound.play(cue);
            }
        }
    }

    /// Begin the lessons with nothing in the player's hands and time paused.
    pub(crate) fn begin_tutorial(&mut self) {
        self.tutorial.start();
        self.tools.choose(Tool::Inspect);
        self.tools.pane = Pane::None;
        self.overlay = Layer::None;
        if self.city.lots.is_empty() {
            self.set_speed(0);
        }
    }

    /// Turn to the next lesson, or finish after the last one.
    pub(crate) fn next_lesson(&mut self) {
        let next = self.tutorial.lesson + 1;
        if next >= LESSONS.len() {
            self.end_tutorial();
            self.banner = Some(crate::career::Banner {
                title: "The city is yours".into(),
                lines: [
                    "Follow the demand and watch for markers over the map.".into(),
                    "Help in the bar lists every control.".into(),
                ],
                since: self.seconds,
            });
            return;
        }
        self.tutorial.turn_to(next, self.city.lots.len());
        // Bring the suggested place into view, but only if it is far off.
        if let Some(at) = self.lesson_place().map(|a| a.centre())
            && at.distance(self.goal.focus) > self.goal.distance * 0.32
        {
            self.goal.focus = at;
        }
    }
    pub(crate) fn previous_lesson(&mut self) {
        let lesson = self.tutorial.lesson.saturating_sub(1);
        self.tutorial.turn_to(lesson, self.city.lots.len());
    }
    /// Leave the lessons, and do not offer them to every new city.
    pub(crate) fn end_tutorial(&mut self) {
        self.tutorial.stop();
        if self.settings.tutorial {
            self.settings.tutorial = false;
            self.store_settings();
        }
    }

    /// The control which the current step needs next.
    pub(crate) fn lesson_spot(&self) -> Option<Spot> {
        let t = &self.tutorial;
        if !t.on {
            return None;
        }
        let Some(step) = t.current() else {
            return Some(Spot::Next);
        };
        let tool = self.tools.current;
        let zone = |zone: Zone| match tool {
            Tool::Zone(z) if z == zone => None,
            Tool::Zone(_) | Tool::Unzone => Some(Spot::Card(zone.index())),
            _ => Some(Spot::Tool("Zones")),
        };
        match (t.lesson, step) {
            (1, 0) => Some(Spot::Tool("Roads")),
            (1, _) => match tool {
                Tool::Road(_) if self.tools.stroke == Stroke::Blocks => None,
                Tool::Road(_) => Some(Spot::Shape(Stroke::Blocks as usize)),
                _ => Some(Spot::Tool("Roads")),
            },
            (2, _) => zone(Zone::Housing),
            (3, 0) => zone(Zone::Commerce),
            (3, _) => zone(Zone::Industry),
            (4, i) => match tool {
                Tool::Place(k) if k == SERVICES[i] => None,
                Tool::Place(k) if k.index() < 3 => Some(Spot::Card(i)),
                _ => Some(Spot::Tool("Utilities")),
            },
            (5, 0) => Some(Spot::Speed(1)),
            (5, _) if self.speed == 0 => Some(Spot::Speed(1)),
            (6, 0) => Some(Spot::Demand),
            (6, 2) if self.speed == 0 => Some(Spot::Speed(1)),
            (7, 0) => Some(Spot::Tool("Info views")),
            (7, 1) if self.tools.pane != Pane::Data => Some(Spot::Tool("Info views")),
            (7, 2) if tool != Tool::Inspect => Some(Spot::Tool("Select")),
            (8, _) => match tool {
                Tool::Place(k) if (3..8).contains(&k.index()) => None,
                _ => Some(Spot::Tool("Services")),
            },
            (9, 0) => Some(Spot::Tool("Budget")),
            (9, _) => Some(Spot::Menu),
            _ => None,
        }
    }

    /// The place on the map for the current step. Worked out once for every
    /// change of the city.
    pub(crate) fn lesson_place(&mut self) -> Option<Advice> {
        let t = &self.tutorial;
        if !t.on {
            return None;
        }
        let step = t.current()?;
        let key = (
            t.lesson,
            step,
            [
                self.city.roads.edges.len(),
                self.city.lots.len(),
                self.city.sites.len(),
                usize::from(self.room_to_grow()),
            ],
        );
        if let Some((_, advice)) = t.advice.as_ref().filter(|(k, _)| *k == key) {
            return advice.clone();
        }
        let advice = self.find_advice(t.lesson, step);
        self.tutorial.advice = Some((key, advice.clone()));
        advice
    }

    fn find_advice(&self, lesson: usize, step: usize) -> Option<Advice> {
        let zone = match (lesson, step) {
            (1, _) => {
                return self
                    .city
                    .roads
                    .edges
                    .is_empty()
                    .then(|| first_blocks(&self.land, &self.scene, self.goal.focus))
                    .flatten()
                    .map(|[from, to]| Advice::Drag { from, to });
            }
            (2, _) => Zone::Housing,
            (3, 0) => Zone::Commerce,
            (3, _) => Zone::Industry,
            (4, i) => return self.advise_site(SERVICES[i]),
            (6, 2) if self.room_to_grow() => return None,
            (6, _) if step > 0 => self.most_wanted(),
            (8, _) => {
                let kind = if self.city.tool_lock(Tool::Place(Service::School)).is_none() {
                    Service::School
                } else {
                    Service::Park
                };
                return self.advise_site(kind);
            }
            _ => return None,
        };
        self.advise_zone(zone)
    }

    /// The zone which people ask for most.
    fn most_wanted(&self) -> Zone {
        let rci = self.simulation.stats.rci;
        let i = (0..3).max_by(|&a, &b| rci[a].total_cmp(&rci[b]));
        ZONES[i.unwrap_or(0)]
    }

    /// Plots of that zone still wait for their first building.
    fn room_to_grow(&self) -> bool {
        let zone = self.most_wanted();
        let empty = |l: &&crate::city::Lot| l.zone == zone && l.stage == 0;
        self.city.lots.iter().filter(empty).count() > 2
    }

    fn open_plots(&self) -> Vec<Plot> {
        let mut low = Vec2::splat(f32::INFINITY);
        let mut high = -low;
        for edge in &self.city.roads.edges {
            for p in self.city.roads.ends(*edge) {
                low = low.min(p);
                high = high.max(p);
            }
        }
        if low.x > high.x || (high - low).max_element() > 4000. {
            return Vec::new();
        }
        self.city.plots(&self.land, low - 50., high + 50., false)
    }

    /// Middle of the lots of these zones.
    fn heart(&self, wanted: impl Fn(Zone) -> bool) -> Option<Vec2> {
        let spots: Vec<_> = self
            .city
            .lots
            .iter()
            .filter(|l| wanted(l.zone))
            .map(|l| l.parcel.pos)
            .collect();
        (!spots.is_empty()).then(|| spots.iter().sum::<Vec2>() / spots.len() as f32)
    }

    /// Blocks for a zone: homes and shops together, industry at the far end.
    fn advise_zone(&self, zone: Zone) -> Option<Advice> {
        let mut blocks: HashMap<u32, Vec<Parcel>> = HashMap::new();
        for plot in self.open_plots() {
            blocks.entry(plot.block).or_default().push(plot.parcel);
        }
        let mut blocks: Vec<_> = blocks
            .into_values()
            .filter(|b| (4..=20).contains(&b.len()))
            .map(|b| (b.iter().map(|p| p.pos).sum::<Vec2>() / b.len() as f32, b))
            .collect();
        if blocks.is_empty() {
            return None;
        }
        let homes = self.heart(|z| z == Zone::Housing);
        let works = self.heart(|z| z == Zone::Industry);
        // Before anything is zoned homes take the western end.
        let west = blocks
            .iter()
            .map(|(p, _)| *p)
            .min_by(|a, b| a.x.total_cmp(&b.x))?;
        let from_homes = |p: Vec2| p.distance(homes.unwrap_or(west));
        let from_works = |p: Vec2| works.map_or(0., |w| p.distance(w));
        let score = |p: Vec2| match zone {
            Zone::Industry | Zone::Farm => from_works(p) * 0.5 - from_homes(p),
            _ => from_homes(p) - from_works(p) * 0.5,
        };
        blocks.sort_by(|(a, _), (b, _)| {
            (score(*a).total_cmp(&score(*b)))
                .then(a.x.total_cmp(&b.x))
                .then(a.y.total_cmp(&b.y))
        });
        let count = match zone {
            _ if self.tutorial.lesson == 6 => 1,
            Zone::Housing => 4,
            _ => 1,
        };
        let plots = blocks
            .into_iter()
            .take(count)
            .flat_map(|(_, b)| b)
            .collect();
        Some(Advice::Zone { zone, plots })
    }

    fn advise_site(&self, kind: Service) -> Option<Advice> {
        let homes = self.heart(|z| z == Zone::Housing);
        let works = self.heart(|z| z == Zone::Industry);
        let dirty = matches!(kind, Service::Power | Service::Waste);
        let mut best: Option<(f32, Parcel)> = None;
        for plot in self.open_plots() {
            let p = plot.parcel;
            let homes = homes.map_or(0., |h| h.distance(p.pos));
            let works = works.map_or(0., |w| w.distance(p.pos));
            let score = if dirty {
                works - homes
            } else if kind == Service::Water {
                homes * 0.5 - works * 0.2
            } else {
                homes
            };
            if best.is_some_and(|(s, _)| s <= score) {
                continue;
            }
            let cursor = self.city.settle(p.front, kind).unwrap_or(p.front);
            // Leave zoned plots alone while there is open ground.
            if let Ok(plan) = self.city.site_at(&self.land, cursor, kind)
                && plan.vacant.is_empty()
            {
                best = Some((score, plan.parcel));
            }
        }
        // A finished town has no open plots left, but parks fit in gaps.
        best.map(|(_, parcel)| Advice::Site { kind, parcel })
    }

    /// Put the right tool in the player's hands and fly to the place.
    pub(crate) fn show_me(&mut self) {
        let Some(step) = self.tutorial.current() else {
            return self.next_lesson();
        };
        let lesson = self.tutorial.lesson;
        self.tools.pane = Pane::None;
        let zone = |game: &mut Self, zone: Zone| {
            game.pick_tool(Tool::Zone(zone));
            game.tools.density = 1;
            game.tools.sweep = Sweep::Fill;
        };
        match (lesson, step) {
            (0, 0) => self.goal.pan(Vec2::splat(self.goal.distance * 0.25)),
            (0, 1) => self.goal.yaw += 0.7,
            (0, 2) => self.goal.distance *= 0.6,
            (1, _) => {
                self.pick_tool(Tool::Road(RoadKind::Street));
                self.tools.stroke = Stroke::Blocks;
                self.tools.block = Block::Medium;
                self.tools.turned = false;
            }
            (2, _) => zone(self, Zone::Housing),
            (3, 0) => zone(self, Zone::Commerce),
            (3, _) => zone(self, Zone::Industry),
            (4, i) => self.pick_tool(Tool::Place(SERVICES[i])),
            (5, _) => self.set_speed(if step == 0 { 1 } else { 3 }),
            (6, 0) => self.tutorial.note(Act::ReadDemand),
            (6, _) => {
                if let Some(Advice::Zone { zone: z, .. }) = self.lesson_place() {
                    zone(self, z);
                } else {
                    self.set_speed(3);
                }
            }
            (7, 0) => self.tools.pane = Pane::Data,
            (7, 1) => {
                self.tools.pane = Pane::Data;
                self.overlay = Layer::Power;
            }
            (7, _) => {
                self.tools.choose(Tool::Inspect);
                let lot = self.city.lots.iter().find(|l| l.stage > 0);
                self.tools.selected = lot.map(|l| l.parcel.pos);
                if let Some(p) = self.tools.selected {
                    self.goal.focus = p;
                }
            }
            (8, _) => {
                let kind = match self.lesson_place() {
                    Some(Advice::Site { kind, .. }) => kind,
                    _ => Service::Park,
                };
                self.pick_tool(Tool::Place(kind));
            }
            (9, 0) => self.tools.pane = Pane::Budget,
            (9, _) => self.save(),
            _ => {}
        }
        if let Some(advice) = self.lesson_place() {
            self.goal = Camera {
                focus: advice.centre(),
                distance: match advice {
                    Advice::Drag { .. } => 820.,
                    _ => self.goal.distance.clamp(380., 700.),
                },
                pitch: self.goal.pitch.clamp(0.75, 1.2),
                ..self.goal
            };
        }
        self.goal.clamp();
    }

    /// Mark the suggested place on the ground.
    pub(crate) fn show_advice(&mut self) {
        // The player's own preview takes over while drawing.
        if self.tools.drag.is_some() || self.tools.pane != Pane::None {
            return;
        }
        let Some(advice) = self.lesson_place() else {
            return;
        };
        let pulse = 0.72 + 0.28 * (self.seconds * 3.2).sin();
        match advice {
            Advice::Drag { from, to } => {
                let size = Block::Medium.size(RoadKind::Street);
                let gold = glam::vec3(1., 0.78, 0.3) * pulse;
                let count = ((to - from) / size).round();
                for i in 0..count.x as usize {
                    for j in 0..count.y as usize {
                        let pos = from + size * vec2(i as f32 + 0.5, j as f32 + 0.5);
                        let block = Parcel {
                            pos,
                            front: pos,
                            size: size - 12.,
                            yaw: 0.,
                        };
                        self.add_sheet(block, Look::Advice, gold);
                    }
                }
            }
            Advice::Zone { zone, plots } => {
                for p in plots {
                    self.add_sheet(p, Look::Advice, rgb(zone.color()) * pulse);
                }
            }
            Advice::Site { parcel, .. } => {
                let gold = glam::vec3(1., 0.78, 0.3) * pulse;
                self.add_sheet(parcel, Look::Advice, gold);
            }
        }
    }

    /// One plain sentence when the city needs help during the lessons.
    pub(crate) fn lesson_warning(&self) -> Option<&'static str> {
        let s = &self.simulation.stats;
        if self.tutorial.lesson < 5 {
            return None;
        }
        let short = |i: usize| s.unmet[i] > s.disconnected && s.supply.capacity[i] > 0.;
        if self.city.cash < 0 {
            Some("The city is in debt. Wait for taxes before you build more.")
        } else if s.disconnected > 0 {
            Some("Some plots lost their street. Undo, or build it again.")
        } else if short(0) {
            Some("Power runs short. Build another power plant.")
        } else if short(1) {
            Some("Water runs short. Build another water tower.")
        } else if short(2) {
            Some("Waste piles up. Build another recycling centre.")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Options;

    fn begin(name: &str) -> Game {
        let mut options = Options::parse();
        // The last lesson saves the city. Never use the player's own slots.
        let folder = format!("annex-lessons-{name}-{}", std::process::id());
        options.save_path = Some(std::env::temp_dir().join(folder).join("city.annex"));
        let mut game = Game::new(&options);
        game.city.progress = Some(Default::default());
        game.city.cash = crate::career::FUNDS;
        game.begin_tutorial();
        game
    }

    /// Do what the current step asks, at the place which the map suggests.
    fn obey(game: &mut Game) {
        let (lesson, step) = (game.tutorial.number(), game.tutorial.current().unwrap());
        game.show_me();
        match game.lesson_place() {
            Some(Advice::Drag { from, to }) => game.apply_tool(from, to),
            Some(Advice::Zone { plots, .. }) => {
                game.preview([1366, 768]);
                game.apply_tool(plots[0].pos, plots[0].pos);
            }
            Some(Advice::Site { parcel, .. }) => game.apply_tool(parcel.front, parcel.front),
            None => {}
        }
        match (lesson, step) {
            (0, 0) => game.tutorial.note(Act::Moved),
            (0, 1) => game.tutorial.note(Act::Turned),
            (0, 2) => game.tutorial.note(Act::Zoomed),
            _ => {}
        }
    }

    #[test]
    fn following_every_suggestion_builds_a_town_which_works() {
        let mut game = begin("town");
        assert_eq!(game.speed, 0, "planning costs nothing");
        let mut finished = false;
        for _ in 0..40_000 {
            game.tick(0.05);
            if game.slots.award.is_some() {
                game.key(winit::keyboard::KeyCode::Enter);
            }
            if !game.tutorial.active() {
                finished = true;
                break;
            }
            if game.tutorial.current().is_none() {
                game.next_lesson();
            } else if game
                .lesson_count(game.tutorial.number(), game.tutorial.current().unwrap())
                .is_none_or(|_| {
                    let place = game.lesson_place().is_some();
                    place || game.speed != 3
                })
            {
                let before = (game.tutorial.number(), game.tutorial.current());
                let n = game.city.lots.len() + game.city.roads.edges.len() + game.city.sites.len();
                obey(&mut game);
                let now =
                    game.city.lots.len() + game.city.roads.edges.len() + game.city.sites.len();
                game.follow_tutorial();
                assert!(
                    now != n
                        || (game.tutorial.number(), game.tutorial.current()) != before
                        || game.speed > 0,
                    "stuck at {before:?}: {}",
                    game.tools.message
                );
            }
            assert!(
                game.city.cash > 20_000,
                "lesson {} with {} people after month {}",
                game.tutorial.number() + 1,
                game.simulation.stats.population(),
                game.city.tick / crate::simulation::MONTH
            );
        }
        let s = &game.simulation.stats;
        assert!(
            finished,
            "stuck in lesson {} step {:?}: {} people, {} jobs, demand {:?}, {} plots, month {}",
            game.tutorial.number() + 1,
            game.tutorial.current(),
            s.population(),
            s.jobs(),
            s.rci,
            game.city.lots.len(),
            game.city.tick / crate::simulation::MONTH
        );
        println!(
            "{:.0} s, {} people, {} plots, ${} left",
            game.seconds,
            s.population(),
            game.city.lots.len(),
            game.city.cash
        );
        assert!(!game.settings.tutorial, "it is offered once");
        let s = &game.simulation.stats;
        assert!(s.population() >= 200);
        assert_eq!(s.unmet, [0; 3]);
        assert!(s.polluted_homes * 5 < s.population() as usize);
        assert!(game.city.progress.unwrap().level >= 1);
        let path = game.slots.path();
        assert!(path.starts_with(std::env::temp_dir()) && path.is_file());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn enclosed_blocks_are_counted_whatever_their_shape() {
        let mut city = City::empty(1);
        let size = Block::Short.size(RoadKind::Street);
        assert_eq!(enclosed(&city.roads.edges), 0);
        let (lines, _) = road::blocks(Vec2::ZERO, size * vec2(3., 2.), Vec2::X, size);
        city.roads.build(&lines, RoadKind::Street);
        assert_eq!(enclosed(&city.roads.edges), 6);
        let far = Vec2::splat(1000.);
        let (lines, _) = road::blocks(far, far + size, Vec2::X, size);
        city.roads.build(&lines, RoadKind::Street);
        assert_eq!(enclosed(&city.roads.edges), 7);
        city.roads
            .build(&[[vec2(-200., 0.), Vec2::ZERO]], RoadKind::Street);
        assert_eq!(enclosed(&city.roads.edges), 7, "a dead end closes nothing");
    }

    #[test]
    fn lessons_notice_the_player_and_keep_their_place_in_a_save() {
        let mut game = begin("notice");
        assert_eq!(game.tutorial.current(), Some(0));
        game.tutorial.note(Act::Zoomed);
        game.follow_tutorial();
        assert!(game.tutorial.did(2) && game.tutorial.current() == Some(0));
        game.next_lesson();
        assert_eq!(game.lesson_spot(), Some(Spot::Tool("Roads")));
        game.tools.choose(Tool::Road(RoadKind::Street));
        game.follow_tutorial();
        assert_eq!(game.lesson_spot(), Some(Spot::Shape(2)));
        game.tools.choose(Tool::Inspect);
        assert!(game.tutorial.did(0), "a finished step stays finished");
        let text = serde_json::to_string(&game.tutorial).unwrap();
        let copy: Tutorial = serde_json::from_str(&text).unwrap();
        assert_eq!((copy.number(), copy.current()), (1, Some(1)));
        game.previous_lesson();
        assert_eq!(game.tutorial.number(), 0);
        for _ in 0..LESSONS.len() {
            game.next_lesson();
        }
        assert!(!game.tutorial.active() && game.banner.is_some());
    }

    #[test]
    fn every_card_fits_beside_the_tools_in_small_windows() {
        let mut game = begin("cards");
        let ctx = egui::Context::default();
        for size in [[900, 600], [1366, 768], [2560, 1440]] {
            game.begin_tutorial();
            for lesson in &LESSONS {
                for selected in [None, Some(Vec2::ZERO)] {
                    game.tools.selected = selected;
                    let labels = crate::hud::tests::frame(&mut game, &ctx, size, vec![]);
                    assert!(labels.iter().any(|l| l == lesson.title), "{size:?}");
                    assert!(labels.iter().any(|l| l == "Show me"));
                }
                game.next_lesson();
            }
            game.banner = None;
        }
    }
}
