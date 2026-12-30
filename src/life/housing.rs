//! Structural changes belong to the street. A departing household keeps
//! its possessions, and subsequent tenants see the remodelled floor plan
//! with fresh fittings at their second-hand value. Redevelopment, unlike a
//! move, retires the old building.
use super::*;
use house::{House, Routes};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Property {
    pub address: Address,
    stage: u8,
    pub house: House,
}
impl Property {
    pub fn matches(&self, lot: &Lot) -> bool {
        self.address.matches(lot) && self.stage == lot.stage
    }
    pub fn valid(&self) -> bool {
        if !self.address.at.is_finite()
            || !(1..=3).contains(&self.stage)
            || !self.house.altered
            || self
                .house
                .items
                .iter()
                .any(|i| i.owner.is_some() || i.at.is_none())
            || self.house.check().is_err()
        {
            return false;
        }
        let nav = Routes::new(&self.house);
        nav.inspect(&self.house).is_ok() && nav.essentials(&self.house).is_ok()
    }
}

impl World {
    pub fn property(&self, addr: Address, lot: &Lot) -> Option<&House> {
        self.properties
            .iter()
            .find(|s| s.address == addr && s.matches(lot))
            .map(|s| &s.house)
    }
    pub fn release(&mut self, addr: Address, stage: u8, mut house: House) {
        if !house.altered {
            return;
        }
        house.items.retain(|v| v.at.is_some());
        // Assign new IDs and clear personal ties. The owner's actual bed,
        // its condition and its serial number travel with the moving boxes.
        for (k, i) in house.items.iter_mut().enumerate() {
            i.owner = None;
            i.id = (k + 1) as u32;
            i.on = false;
            i.dirt = 0;
            i.condition = 100;
            i.growth = 0;
        }
        house.next = house.items.len() as u32 + 1;
        self.properties.retain(|s| s.address != addr);
        self.properties.push(Property {
            address: addr,
            stage,
            house,
        });
    }
    pub fn retire(&mut self, city: &City) {
        self.properties.retain(|s| {
            s.address
                .find(city)
                .is_some_and(|i| s.matches(&city.lots[i]))
        });
    }
}
impl Game {
    pub(super) fn residence(
        &self,
        i: usize,
        a: Address,
        count: usize,
    ) -> Result<House, &'static str> {
        let lot = &self.city.lots[i];
        if let Some(h) = self.life.world.as_ref().and_then(|w| w.property(a, lot)) {
            return Ok(h.clone());
        }
        House::generate(lot, a, &self.land, a.pieces(&self.scene, i), count)
    }
}
