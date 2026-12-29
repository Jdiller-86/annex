//! Optional household simulation. The city owns land, jobs and population.
//! Only addresses the player visits allocate individual people or interiors.
mod catalogue;
mod clock;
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
struct Household {
    id: Id,
    address: Address,
    members: Vec<Id>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct World {
    format: u16,
    clock: Clock,
    next: Id,
    families: Vec<Household>,
}

impl World {
    fn new(cal: Calendar, hour: f64) -> Self {
        Self {
            format: 1,
            clock: Clock::start(cal, hour),
            next: 1,
            families: Vec::new(),
        }
    }
    pub(crate) fn validate(&self, city: &City, hour: f64) -> Result<(), String> {
        if self.format != 1
            || !self.clock.valid(city.tick, hour)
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
            used[slot] += f.members.len() as u32;
            if used[slot] > city.lots[slot].occupied {
                return Err("More household members than residents".into());
            }
        }
        Ok(())
    }

    pub(crate) fn reserve(&self, city: &mut City) {
        for l in &mut city.lots {
            l.residents = 0;
        }
        for f in &self.families {
            if let Some(i) = f.address.find(city) {
                city.lots[i].residents += f.members.len() as u32;
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct Life {
    pub world: Option<World>,
    pub revision: u64,
}

impl Life {
    pub(crate) fn install(&mut self, world: Option<World>, city: &mut City) {
        *self = Self::default();
        if let Some(w) = &world {
            w.reserve(city);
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

impl Game {
    pub(crate) fn advance_life(&mut self, mut seconds: f64) {
        while seconds > 1e-12 {
            let w = self.life.world.as_mut().unwrap();
            let (_minutes, due) =
                w.clock
                    .slice(self.city.tick, &mut self.accumulator, &mut seconds);
            self.hour = w.clock.hour();
            if due {
                self.city_step();
            }
        }
    }
}
