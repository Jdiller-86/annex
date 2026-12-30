//! Each destination is an occupied address or open facility on the
//! household's actual road component. This cache is rebuilt on city edits,
//! not on each person's walking step.
use super::{
    Address,
    house::House,
    people::{Talent, Trade, options},
};
use crate::{
    city::{City, Service, Zone},
    simulation::{Access, Conditions, Simulation},
};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::{cmp::Reverse, collections::BinaryHeap};

options!(Place{
    Shop=>"Shops",Clinic=>"Clinic",School=>"School",High=>"High school",College=>"College",Library=>"Library",Park=>"Park",
    Garden=>"Gardens",Stadium=>"Sports",Museum=>"Arts",Office=>"Offices",Factory=>"Industry",Farm=>"Farm",Hall=>"City hall",Neighbour=>"Neighbour",Bus=>"Transit"
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Destination {
    pub kind: Place,
    pub at: Vec2,
    pub travel: u16,
    pub by_bus: bool,
    pub funded: u8,
}

#[derive(Clone, Debug, Default)]
pub struct District {
    pub live: Conditions,
    pub rate: u8,
    pub class: u8,
    pub rent: i64,
    pub places: [Option<Destination>; Place::ALL.len()],
}

impl House {
    /// Difference from the provision already made for an average resident.
    /// Utilities use the same hundredths as the city supply book.
    pub fn consumption(&self, members: u32) -> [i32; 3] {
        let mut electric = 0;
        let mut water = 0;
        let mut waste = 0;
        for item in &self.items {
            if item.at.is_none() {
                continue;
            }
            if item.form().powered() && item.on && item.condition > 0 {
                electric += if item.improved { 3 } else { 6 };
            }
            if item.form().plumbed() {
                water += if item.improved { 2 } else { 5 };
            }
            if item.form() == super::catalogue::Form::Planter {
                waste += 3;
            }
        }
        let n = members as i32;
        [
            (electric - 11 * n).clamp(-20 * n, 60 * n),
            (water - 5 * n).clamp(-10 * n, 30 * n),
            -waste.min(12 * n),
        ]
    }
}

impl District {
    pub fn at(&self, kind: Place) -> Option<Destination> {
        self.places[kind as usize]
    }
    pub fn power(&self) -> bool {
        self.live.supply[0] >= 0.46
    }
    pub fn water(&self) -> bool {
        self.live.supply[1] >= 0.46
    }
    pub fn refuse(&self) -> bool {
        self.live.supply[2] >= 0.53
    }
    pub fn tax(&self, n: usize) -> i64 {
        ((14 + 5 * i64::from(self.class)) * n as i64 * i64::from(self.rate) + 50) / 100
    }
    pub fn travel(&self, place: Place) -> Option<Destination> {
        use Place::*;
        self.at(place).or_else(|| match place {
            High => self.at(School),
            Library => self.at(College),
            Stadium => self.at(Park),
            Garden => self.at(Park),
            _ => None,
        })
    }
    pub fn read(city: &City, sim: &Simulation, address: Address) -> Self {
        let Some(i) = address.find(city) else {
            return Self::default();
        };
        let parcel = &city.lots[i];
        let live = sim.conditions[i];
        let class = parcel.wealth - 1;
        let rate = city.rate(0, class as usize);
        let rent =
            (104. + live.value * 175. + 68. * class as f32 + live.transit * 28.).round() as i64;
        let mut out = Self {
            live,
            class,
            rate,
            rent,
            ..Self::default()
        };
        let net = &sim.network;
        let Some(link) = net.lots[i] else {
            return out;
        };
        // One shortest-path pass for every destination in this catchment.
        // No citizen paths or cars are inserted into aggregate traffic.
        let start = Frontage::new(city, sim, link, address.at);
        let cost = distances(city, sim, start, None);
        let mut best = [u32::MAX; Place::ALL.len()];
        let mut consider = |kind: Place, at: Vec2, access: Access, funded: u8| {
            let id = kind as usize;
            // Even the fastest possible trip cannot improve on this destination.
            if best[id] != u32::MAX
                && address.at.distance_squared(at) > (best[id] as f32 * 25.).powi(2)
            {
                return;
            }
            let point = Frontage::new(city, sim, access, at);
            let (seconds, _) = point.arrive(start, &cost);
            if seconds == u32::MAX {
                return;
            }
            if seconds >= best[id] {
                return;
            }
            best[id] = seconds;
            let (travel, by_bus) = estimate(live, seconds);
            out.places[id] = Some(Destination {
                kind,
                at,
                travel,
                by_bus,
                funded,
            });
        };
        use Place::*;
        for (j, (lot, &access)) in city.lots.iter().zip(&net.lots).enumerate() {
            let Some(a) = access else {
                continue;
            };
            if j == i || a.component != link.component || lot.occupied == 0 || lot.stage == 0 {
                continue;
            }
            let kind = match lot.zone {
                Zone::Commerce => Shop,
                Zone::Industry => Factory,
                Zone::Farm => Farm,
                Zone::Office => Office,
                Zone::Housing => Neighbour,
            };
            consider(kind, lot.parcel.pos, a, 100);
        }
        for (j, (site, &access)) in city.sites.iter().zip(&net.sites).enumerate() {
            let Some(a) = access else {
                continue;
            };
            if a.component != link.component || !net.site_active(j) {
                continue;
            }
            let kind = match site.kind {
                Service::School => School,
                Service::HighSchool => High,
                Service::College => College,
                Service::Library => Library,
                Service::Health | Service::Hospital => Clinic,
                Service::Sports | Service::Stadium => Stadium,
                Service::Park | Service::Plaza => Park,
                Service::Garden => Garden,
                Service::Museum => Museum,
                Service::TownHall => Hall,
                Service::Bus | Service::Metro => Bus,
                _ => continue,
            };
            consider(
                kind,
                site.parcel.pos,
                a,
                city.council.funding_for(site.kind),
            );
        }
        out
    }
}

pub struct Shift {
    pub talent: Talent,
    pub start: u16,
    pub hours: u16,
    pub base: i64,
    pub place: Option<Place>,
    pub titles: [&'static str; 5],
}
impl Trade {
    pub fn shift(self) -> Option<Shift> {
        use Trade::*;
        let (talent, start, hours, base, site, titles) = match self {
            Student => (
                Talent::Logic,
                8,
                7,
                0,
                Place::School,
                [
                    "Pupil",
                    "Learner",
                    "Scholar",
                    "Honours student",
                    "Valedictorian",
                ],
            ),
            Care => (
                Talent::Care,
                14,
                8,
                137,
                Place::Clinic,
                [
                    "Clinic aide",
                    "Orderly",
                    "Care specialist",
                    "Unit supervisor",
                    "Clinic director",
                ],
            ),
            Teacher => (
                Talent::Logic,
                7,
                8,
                129,
                Place::School,
                [
                    "Teaching aide",
                    "Tutor",
                    "Teacher",
                    "Head of year",
                    "Principal",
                ],
            ),
            Chef => (
                Talent::Cooking,
                15,
                7,
                107,
                Place::Shop,
                [
                    "Prep cook",
                    "Line cook",
                    "Sous-chef",
                    "Head chef",
                    "Restaurateur",
                ],
            ),
            Retail => (
                Talent::Social,
                10,
                8,
                96,
                Place::Shop,
                [
                    "Shop assistant",
                    "Buyer",
                    "Floor lead",
                    "Manager",
                    "District manager",
                ],
            ),
            Office => (
                Talent::Tech,
                9,
                8,
                146,
                Place::Office,
                ["Trainee", "Analyst", "Project lead", "Director", "Partner"],
            ),
            Factory => (
                Talent::Craft,
                6,
                8,
                132,
                Place::Factory,
                [
                    "Apprentice",
                    "Machinist",
                    "Technician",
                    "Engineer",
                    "Chief engineer",
                ],
            ),
            Farm => (
                Talent::Garden,
                6,
                7,
                118,
                Place::Farm,
                [
                    "Field hand",
                    "Grower",
                    "Orchard keeper",
                    "Farm manager",
                    "Co-op director",
                ],
            ),
            Arts => (
                Talent::Art,
                11,
                7,
                123,
                Place::Museum,
                [
                    "Attendant",
                    "Guide",
                    "Conservator",
                    "Curator",
                    "Arts director",
                ],
            ),
            Sport => (
                Talent::Sport,
                10,
                7,
                124,
                Place::Stadium,
                [
                    "Assistant",
                    "Instructor",
                    "Team trainer",
                    "Coach",
                    "Head coach",
                ],
            ),
            Civil => (
                Talent::Social,
                9,
                7,
                121,
                Place::Hall,
                [
                    "Clerk",
                    "Coordinator",
                    "Planner",
                    "Counsellor",
                    "City director",
                ],
            ),
            Freelance => (
                Talent::Tech,
                10,
                5,
                70,
                Place::Office,
                [
                    "Contributor",
                    "Freelancer",
                    "Consultant",
                    "Editor",
                    "Studio owner",
                ],
            ),
            None | Retired => return Option::None,
        };
        Some(Shift {
            talent,
            start: start * 60,
            hours,
            base,
            place: (self != Freelance).then_some(site),
            titles,
        })
    }
    pub fn available(self, city: &District) -> bool {
        self.shift()
            .is_some_and(|s| s.place.is_none_or(|p| city.at(p).is_some()))
    }
    pub fn weekday(self, day: u64) -> bool {
        let week = day % 7;
        if matches!(self, Self::Chef | Self::Retail | Self::Sport | Self::Arts) {
            week >= 2
        } else {
            week < 5
        }
    }
}

impl Shift {
    pub fn pay(&self, level: u8) -> i64 {
        self.base * (100 + (level as i64 - 1) * 33) / 100
    }
    pub fn title(&self, level: u8) -> &'static str {
        self.titles[((level as usize - 1) / 2).min(4)]
    }
}

fn estimate(live: Conditions, seconds: u32) -> (u16, bool) {
    let by_bus = live.transit > 0.2 && seconds > 145;
    let delay = if by_bus { 1. - live.transit * 0.48 } else { 1. };
    let travel = (5. + seconds as f32 / 44. * delay + live.traffic.min(3.) * 3.)
        .ceil()
        .clamp(4., 120.) as u16;
    (travel, by_bus)
}

/// Connect the actual driveway to either end of its edge. The nearest
/// intersection often sends a visitor back past their own front door.
#[derive(Clone, Copy)]
struct Frontage {
    edge: usize,
    at: Vec2,
    walk: u32,
    seconds_per_metre: f32,
    ends: [(usize, u32); 2],
}
fn driving_time(city: &City, sim: &Simulation, index: usize) -> f32 {
    use crate::road::RoadKind;
    let speed = match city.roads.edges[index].kind {
        RoadKind::Street => 8.4,
        RoadKind::Avenue => 13.9,
        RoadKind::Highway => 25.,
    };
    (1. + 0.57 * sim.network.load[index].min(4.).powi(2)) / speed
}
impl Frontage {
    fn new(city: &City, sim: &Simulation, access: Access, door: Vec2) -> Self {
        let edge = access.edge;
        let e = city.roads.edges[edge];
        let nodes = &city.roads.nodes;
        let at = crate::road::project(door, nodes[e.a], nodes[e.b]);
        let walk = (at.distance(door) / 1.4).ceil() as u32;
        let seconds_per_metre = driving_time(city, sim, edge);
        let ends = [e.a, e.b].map(|n| {
            (
                n,
                walk + (at.distance(nodes[n]) * seconds_per_metre).ceil() as u32,
            )
        });
        Self {
            edge,
            at,
            walk,
            seconds_per_metre,
            ends,
        }
    }
    fn arrive(self, start: Self, cost: &[u32]) -> (u32, Option<usize>) {
        let mut best = if self.edge == start.edge {
            (
                self.walk
                    + start.walk
                    + (self.at.distance(start.at) * self.seconds_per_metre).ceil() as u32,
                None,
            )
        } else {
            (u32::MAX, None)
        };
        for (node, delay) in self.ends {
            let seconds = cost[node].saturating_add(delay + 3);
            if seconds < best.0 {
                best = (seconds, Some(node));
            }
        }
        best
    }
}

fn distances(
    city: &City,
    sim: &Simulation,
    depart: Frontage,
    mut previous: Option<&mut [usize]>,
) -> Vec<u32> {
    let net = &sim.network;
    let mut cost = vec![u32::MAX; city.roads.nodes.len()];
    let mut heap = BinaryHeap::new();
    for (node, secs) in depart.ends {
        cost[node] = secs;
        heap.push(Reverse((secs, node)));
    }
    while let Some(Reverse((seconds, node))) = heap.pop() {
        if seconds > cost[node] {
            continue;
        }
        for (to, edge) in net.approaches(node) {
            let length = city.roads.nodes[node].distance(city.roads.nodes[to]);
            let eta =
                seconds.saturating_add((length * driving_time(city, sim, edge)).ceil() as u32 + 3);
            if eta < cost[to] {
                cost[to] = eta;
                if let Some(parent) = previous.as_deref_mut() {
                    parent[to] = node;
                }
                heap.push(Reverse((eta, to)));
            }
        }
    }
    cost
}

/// A preview or a requested visit needs one actual itinerary. We only
/// store the time and endpoint for a trip once it is under way.
#[derive(Clone)]
pub struct Journey {
    pub minutes: u16,
    pub by_bus: bool,
    pub via: Vec<Vec2>,
}
impl Journey {
    pub fn plan(city: &City, sim: &Simulation, source: Address, end: Vec2) -> Option<Self> {
        let i = source.find(city)?;
        if source.at.distance_squared(end) < 0.01 {
            return Some(Self {
                minutes: 1,
                by_bus: false,
                via: vec![source.at, end],
            });
        }
        let net = &sim.network;
        let a = net.lots[i]?;
        let b = city
            .lots
            .iter()
            .position(|l| l.parcel.pos == end)
            .and_then(|j| net.lots[j])
            .or_else(|| {
                city.sites
                    .iter()
                    .position(|s| s.parcel.pos == end)
                    .and_then(|j| net.sites[j])
            })?;
        if a.component != b.component {
            return None;
        }
        let mut parent = vec![usize::MAX; city.roads.nodes.len()];
        let start = Frontage::new(city, sim, a, source.at);
        let finish = Frontage::new(city, sim, b, end);
        let cost = distances(city, sim, start, Some(&mut parent));
        let (seconds, mut node) = finish.arrive(start, &cost);
        if seconds == u32::MAX {
            return None;
        }
        let (minutes, by_bus) = estimate(sim.conditions[i], seconds);
        let mut via = vec![end, finish.at];
        while let Some(current) = node {
            via.push(city.roads.nodes[current]);
            node = (parent[current] != usize::MAX).then_some(parent[current]);
        }
        via.extend([start.at, source.at]);
        via.reverse();
        via.dedup();
        Some(Self {
            minutes,
            by_bus,
            via,
        })
    }
}
