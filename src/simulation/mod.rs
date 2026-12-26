//! Deterministic 10 Hz city clock. Land development and aggregate traffic
//! refresh once per ten ticks, independently of frame rate or animation time.
mod economy;
pub mod fields;
#[cfg(test)]
mod tests;
mod transport;

use crate::{
    city::{City, Lot, Zone},
    land::{COUNT, Land, chunk_index, random},
};
use economy::Stats;
use fields::{Fields, index};
use transport::Network;

pub const STEP: f64 = 0.1;
pub const MONTH: u64 = 100;

#[derive(Clone, Copy, Debug, Default)]
pub struct Conditions {
    pub supply: [f32; 3],
    pub value: f32,
    pub civic: f32,
    pub pollution: f32,
    pub traffic: f32,
    pub transit: f32,
    pub access: bool,
}

pub struct Simulation {
    pub network: Network,
    pub fields: Fields,
    pub stats: Stats,
    pub conditions: Vec<Conditions>,
    pub areas: Vec<[f32; 3]>,
    pub revision: u64,
    pub dirty: [bool; COUNT * COUNT],
}

impl Simulation {
    pub fn new(city: &City, land: &Land) -> Self {
        let network = Network::new(city);
        let fields = Fields::new(city, &network, land);
        let mut sim = Self {
            network,
            fields,
            stats: Stats::default(),
            conditions: Vec::new(),
            areas: Vec::new(),
            revision: 0,
            dirty: [false; COUNT * COUNT],
        };
        sim.refresh(city);
        sim
    }

    pub fn refresh(&mut self, city: &City) {
        self.network.assign(city);
        let (mut stats, areas) = Stats::collect(city, &self.network);
        self.areas.clear();
        self.areas
            .extend(areas.into_iter().map(|area| area.ratios()));
        self.conditions.clear();
        for (i, lot) in city.lots.iter().enumerate() {
            let cell = self.fields.cells[index(lot.parcel.pos)];
            let access = self.network.lots[i];
            let supply = access.map_or([0.; 3], |a| self.areas[a.component]);
            let traffic = access.map_or(0., |a| self.network.load[a.edge]);
            let value = cell.value(supply, traffic, self.fields.waterfront[i]);
            self.conditions.push(Conditions {
                supply,
                value,
                civic: cell.civic(),
                pollution: cell.pollution,
                traffic,
                transit: self.network.transit[i],
                access: access.is_some(),
            });
            for (unmet, s) in stats.unmet.iter_mut().zip(supply) {
                if s < 0.97 {
                    *unmet += 1;
                }
            }
            if lot.zone == Zone::Housing && lot.stage > 0 {
                if cell.pollution > 0.32 {
                    stats.polluted_homes += 1;
                }
                if cell.civic() < 0.22 {
                    stats.underserved += 1;
                }
            }
        }
        self.stats = stats;
        self.revision += 1;
    }

    pub fn step(&mut self, city: &mut City) {
        city.tick += 1;
        if !city.tick.is_multiple_of(10) {
            return;
        }
        let mut emissions_changed = false;
        let growth = Growth {
            month_step: (city.tick / 10) as u32,
            population: self.stats.population(),
            rci: self.stats.rci,
            taxes: city.taxes,
        };
        for (lot, &conditions) in city.lots.iter_mut().zip(&self.conditions) {
            let before = (lot.stage, lot.wealth);
            growth.advance(lot, conditions);
            if before != (lot.stage, lot.wealth) {
                self.dirty[chunk_index(lot.parcel.pos)] = true;
                if matches!(lot.zone, Zone::Industry | Zone::Farm) {
                    emissions_changed = true;
                }
            }
        }
        if emissions_changed {
            self.fields.pollution(city);
        }
        self.refresh(city);
        if city.tick.is_multiple_of(MONTH) {
            city.cash += self.stats.ledger.net();
        }
    }
}

struct Growth {
    month_step: u32,
    population: u32,
    rci: [f32; 3],
    taxes: [u8; 3],
}
impl Growth {
    fn advance(&self, lot: &mut Lot, c: Conditions) {
        let [power, water, waste] = c.supply;
        let essential = power.min(water);
        let market = lot.zone.index().min(2);
        let demand = self.rci[market];
        let tax = self.taxes[market] as f32;
        let industry = matches!(lot.zone, Zone::Industry | Zone::Farm);
        let draw = |salt| random(lot.seed ^ self.month_step.wrapping_mul(0x9e3779b1) ^ salt);
        if lot.stage == 0 {
            let rate = if lot.zone == Zone::Farm {
                demand.max(0.19)
            } else {
                demand
            };
            if !c.access || essential < 0.73 || rate <= 0.035 || draw(1) > rate * 0.48 {
                return;
            }
            lot.stage = 1;
            lot.age = 0;
        }
        lot.age = lot.age.saturating_add(1);
        // Wealth follows neighbourhood investment. Separate enter and exit
        // thresholds prevent flickering when demand is near equilibrium.
        if lot.age >= 8 && draw(2) < 0.24 {
            let score = if industry {
                (0.39 + 0.39 * c.civic + 0.13 * waste - 0.08 * c.traffic).max(c.value)
            } else {
                c.value
            };
            lot.wealth = match lot.wealth {
                1 if score > 0.535 => 2,
                2 if score > 0.735 => 3,
                3 if score < 0.655 => 2,
                2 if score < 0.45 => 1,
                n => n,
            };
        }
        let threshold = if lot.stage == 1 { 400 } else { 9500 };
        let services = if lot.stage == 1 {
            c.value > 0.34 || industry
        } else {
            (c.value > 0.56 && c.civic > 0.16) || (industry && c.civic > 0.09)
        };
        if lot.stage < lot.density
            && self.population >= threshold
            && services
            && lot.age >= 12 + lot.seed % 20
            && essential > 0.92
            && waste > 0.72
            && demand > 0.04
            && c.traffic < 1.65
            && draw(3) < 0.22
        {
            lot.stage += 1;
            lot.age = 0;
        }
        let value = if industry {
            1.
        } else {
            (0.69 + 0.56 * c.value).min(1.)
        };
        let taxes = (1. - (tax - 9.).max(0.) * 0.054).max(0.38);
        let traffic = (1. - (c.traffic - 0.73).max(0.) * 0.11).max(0.65);
        let demand_factor = (0.94 + 0.38 * demand).clamp(0.34, 1.);
        let occupancy = essential * (0.78 + 0.22 * waste) * value * taxes * traffic * demand_factor;
        let capacity = lot.capacity();
        let target = (capacity as f32 * occupancy).round() as u32;
        // Ease occupied space toward the target so a shared utility shortage
        // cannot evict and readmit a district in alternating updates. Small
        // lots progress independently even when the gap is just one person.
        let gap = target.abs_diff(lot.occupied);
        let cap = (capacity / 9).max(1);
        let change = if target == 0 || lot.age < 5 {
            cap
        } else {
            cap.min((0.31 * gap as f32 + draw(4)) as u32)
        };
        if target > lot.occupied {
            lot.occupied = (lot.occupied + change).min(target);
        } else {
            lot.occupied = lot.occupied.saturating_sub(change).max(target);
        }
        lot.occupied = lot.occupied.min(capacity);
        if lot.occupied == 0 && lot.age > 28 && essential < 0.1 {
            lot.stage = 0;
            lot.wealth = 1;
            lot.age = 0;
        }
    }
}
