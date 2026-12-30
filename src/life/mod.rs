//! Optional household simulation. The city owns land, jobs and population.
//! Only addresses the player visits allocate individual people or interiors.
mod action;
mod catalogue;
mod clock;
mod desk;
mod draw;
mod family;
mod housing;
mod model;
mod move_in;
pub(crate) use draw::Alterations;
pub(crate) use draw::light;
pub(crate) use model::{figure, prints};
mod neighborhood;
mod people;
mod play;
pub(crate) mod practice;
pub(crate) mod replay;
mod style;
mod visits;
use family::Household;
use house::Routes;
use neighborhood::District;
mod house;
use crate::{
    city::{City, Lot, Zone},
    climate::Calendar,
    game::Game,
};
use clock::Clock;
use glam::Vec2;
use serde::{Deserialize, Serialize};

type Id = u64;

/// Addresses survive lot reordering. Some apartment frontages begin with
/// several independent cottages, so a parcel alone is not a dwelling.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Address {
    lot: u32,
    at: Vec2,
    unit: u32,
}

impl Address {
    fn of(lot: &Lot, unit: u32) -> Self {
        Self {
            lot: lot.seed,
            at: lot.parcel.pos,
            unit,
        }
    }
    fn matches(self, lot: &Lot) -> bool {
        lot.seed == self.lot
            && lot.parcel.pos == self.at
            && lot.zone == Zone::Housing
            && lot.stage > 0
    }
    fn find(self, city: &City) -> Option<usize> {
        city.lots.iter().position(|l| self.matches(l))
    }
    fn title(self) -> String {
        const STREETS: [&str; 24] = [
            "Applewood",
            "Bridle",
            "Cherry",
            "Dover",
            "Elder",
            "Ferry",
            "Grove",
            "Hickory",
            "Iris",
            "Juniper",
            "Kingfisher",
            "Linden",
            "Mason",
            "North",
            "Orchard",
            "Pine",
            "Quarry",
            "River",
            "Spruce",
            "Turner",
            "Union",
            "Violet",
            "Willow",
            "York",
        ];
        let key = crate::land::hash((self.at.x / 190.).floor() as i32 as u32);
        let name = STREETS[key as usize % STREETS.len()];
        let number = self.lot % 880 + 12;
        let road = ["St", "Ave", "Way", "Rd", "Lane", "Place"][(key >> 7) as usize % 6];
        format!("{number} {name} {road}")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Session {
    family: Id,
    floor: u8,
    city_view: crate::camera::Camera,
    /// Snapshot only. No widget, held button or pending edit survives a load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    view: Option<HomeView>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct HomeView {
    follow: bool,
    walls: draw::Walls,
    /// Interior bookmark when looking at the outside of the home.
    inside: Option<crate::camera::Camera>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct World {
    format: u16,
    clock: Clock,
    next: Id,
    families: Vec<Household>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    properties: Vec<housing::Property>,
    /// Index into ongoing calls and trips. Rebuilt from the residents' saved plans.
    #[serde(skip)]
    links: Vec<visits::Link>,
    last: Id,
    active: Option<Session>,
    #[serde(default)]
    city_award: Option<u8>,
    #[serde(default)]
    city_pace: bool,
}

impl World {
    fn new(cal: Calendar, hour: f64) -> Self {
        Self {
            format: 1,
            clock: Clock::start(cal, hour),
            next: 1,
            families: Vec::new(),
            properties: Vec::new(),
            links: Vec::new(),
            last: 0,
            active: None,
            city_award: None,
            city_pace: false,
        }
    }
    pub(crate) fn validate(&self, city: &City, hour: f64) -> Result<(), String> {
        if self.format != 1
            || !self.clock.valid(city.tick, hour)
            || self.city_award.is_some_and(|rank| {
                self.active.is_none() || rank == 0 || city.progress.is_none_or(|p| p.level < rank)
            })
            || self.next > 1 << 60
            || self.families.len() > 512
        {
            return Err("Unsupported household register or invalid calendar".into());
        }
        let mut ids = std::collections::HashSet::new();
        let mut used = vec![0; city.lots.len()];
        let mut addresses = std::collections::HashSet::new();
        for f in &self.families {
            let slot = f.address.find(city).ok_or("Household address is missing")?;
            if !addresses.insert((slot, f.address.unit))
                || !(1..=8).contains(&f.members.len())
                || !ids.insert(f.id)
                || f.id == 0
                || f.id >= self.next
            {
                return Err("Invalid household or duplicate address".into());
            }
            f.validate(self.clock.now, self.next, &mut ids)?;
            used[slot] += f.members.len() as u32;
            if used[slot] > city.lots[slot].occupied {
                return Err("More household members than residents".into());
            }
        }
        if self.properties.len() > city.lots.len().saturating_mul(128).max(4096)
            || self.properties.iter().any(|s| {
                !s.valid()
                    || s.address
                        .find(city)
                        .is_some_and(|i| !addresses.insert((i, s.address.unit)))
            })
        {
            return Err("Invalid archived home".into());
        }
        self.validate_visits()?;
        if !self.families.iter().any(|f| f.id == self.last)
            || self.active.as_ref().is_some_and(|s| {
                !s.city_view.valid()
                    || s.view
                        .as_ref()
                        .is_some_and(|v| v.inside.is_some_and(|c| v.follow || !c.valid()))
                    || self.clock.planning
                    || !self
                        .families
                        .iter()
                        .any(|f| f.id == s.family && (s.floor as usize) < f.house.levels.len())
            })
        {
            return Err("Invalid household selection".into());
        }
        Ok(())
    }

    pub(crate) fn reserve(&self, city: &mut City) {
        for l in &mut city.lots {
            l.residents = 0;
            l.household_load = [0; 3];
            l.projects = [0; 3];
        }
        for f in &self.families {
            for v in &f.projects {
                if v.end > self.clock.now {
                    v.affect(city);
                }
            }
            if let Some(i) = f.address.find(city) {
                let lot = &mut city.lots[i];
                lot.residents += f.members.len() as u32;
                for (slot, n) in lot
                    .household_load
                    .iter_mut()
                    .zip(f.house.consumption(f.members.len() as u32))
                {
                    *slot += n;
                }
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct Life {
    pub world: Option<World>,
    pub revision: u64,
    // A meal, the selected resident and the undo history all have different
    // lifetimes. Only the cutaway and the building shell affect street meshes.
    envelope: u64,
    network_revision: Option<u64>,
    pub fast: bool,
    interrupted: Option<(u8, bool)>,
    view: draw::Sight,
    desk: desk::Desk,
    build: Option<house::Transaction>,
}

impl Life {
    pub(crate) fn snapshot(&self) -> Option<World> {
        let mut world = self.world.clone()?;
        if let Some(session) = &mut world.active
            && self.build.is_none()
        {
            let inside = if self.view.roof {
                self.desk.inside
            } else {
                None
            };
            session.view = Some(HomeView {
                follow: self.desk.follow && !self.view.roof,
                walls: self.view.walls,
                inside,
            });
        }
        Some(world)
    }
    pub(crate) fn install(&mut self, mut world: Option<World>, city: &mut City) {
        *self = Self {
            envelope: self.envelope.wrapping_add(1),
            ..Self::default()
        };
        if let Some(w) = &mut world {
            w.retire(city);
            w.reserve(city);
            for f in &mut w.families {
                f.nav = Routes::new(&f.house);
            }
            w.restore_visits();
            if let Some(v) = w.active.as_mut().and_then(|s| s.view.take()) {
                self.desk.follow = v.follow;
                self.view.walls = v.walls;
                self.view.roof = v.inside.is_some();
                self.desk.inside = v.inside;
            }
        }
        self.world = world;
    }
    pub(crate) fn permits(&self, before: &City, after: &City) -> bool {
        self.world.as_ref().is_none_or(|w| {
            w.families.iter().all(|f| {
                let Some(i) = f.address.find(before) else {
                    return false;
                };
                let Some(j) = f.address.find(after) else {
                    return false;
                };
                let (a, b) = (&before.lots[i], &after.lots[j]);
                b.stage == a.stage
                    && b.parcel == a.parcel
                    && b.residents == a.residents
                    && b.occupied >= a.residents
            })
        })
    }
    pub(crate) fn calendar(&self, tick: u64) -> Option<Calendar> {
        self.world.as_ref().map(|w| w.clock.calendar(tick))
    }
}

#[cfg(test)]
mod tests;
