//! Economic quantities are monthly model units. Only cash is transferred
//! to the treasury. Rates and coverage are floating point fractions.
use super::transport::Network;
use crate::city::{City, Lot, Service, Zone};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ledger {
    pub receipts: [i64; 3],
    pub roads: i64,
    pub facilities: i64,
    pub operations: i64,
}
impl Ledger {
    pub fn revenue(self) -> i64 {
        self.receipts.iter().sum()
    }
    pub fn costs(self) -> i64 {
        self.roads + self.facilities + self.operations
    }
    pub fn net(self) -> i64 {
        self.revenue() - self.costs()
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Supply {
    pub capacity: [f32; 3],
    pub demand: [f32; 3],
}
impl Supply {
    pub fn add(&mut self, k: Service) {
        match k {
            Service::Power => self.capacity[0] += 7200.,
            Service::Water => self.capacity[1] += 9400.,
            Service::Waste => self.capacity[2] += 11900.,
            _ => {}
        }
    }
    pub fn serve(&mut self, lot: &Lot) {
        let people = lot.occupied as f32;
        let load = match lot.zone {
            Zone::Housing => [people, people, people],
            Zone::Commerce => [1.36 * people, 0.66 * people, 1.3 * people],
            Zone::Industry => [2.5 * people, 1.45 * people, 1.96 * people],
            Zone::Farm => [1.7 * people, 9.8 * people, 0.81 * people],
        };
        for (k, v) in load.iter().enumerate() {
            self.demand[k] += v + if lot.stage == 0 { 0.2 } else { 1. };
        }
    }
    pub fn ratios(self) -> [f32; 3] {
        std::array::from_fn(|i| (self.capacity[i] / self.demand[i].max(0.1)).min(1.))
    }
}

#[derive(Default, Clone, Debug)]
pub struct Stats {
    pub occupied: [u32; 4],
    pub developed: usize,
    pub disconnected: usize,
    pub unmet: [usize; 3],
    pub ledger: Ledger,
    pub supply: Supply,
    pub rci: [f32; 3],
    pub average_traffic: f32,
    pub peak_traffic: f32,
    pub polluted_homes: usize,
    pub underserved: usize,
}

impl Stats {
    pub fn population(&self) -> u32 {
        self.occupied[0]
    }
    pub fn jobs(&self) -> u32 {
        self.occupied[1] + self.occupied[2] + self.occupied[3]
    }

    pub fn collect(city: &City, net: &Network) -> (Self, Vec<Supply>) {
        let mut s = Self::default();
        let mut areas = vec![Supply::default(); net.components];
        let mut assessed = [0i64; 3];
        s.ledger.roads = net.road_bill;
        for (site, access) in city.sites.iter().zip(&net.sites) {
            s.ledger.facilities += site.kind.upkeep();
            if let Some(link) = access {
                areas[link.component].add(site.kind);
                s.supply.add(site.kind);
            }
        }
        for (lot, access) in city.lots.iter().zip(&net.lots) {
            let i = lot.zone.index();
            s.occupied[i] += lot.occupied;
            if lot.stage > 0 {
                s.developed += 1;
            }
            let weight = [14, 28, 23, 22][i] + (lot.wealth as i64 - 1) * 5;
            assessed[i.min(2)] += lot.occupied as i64 * weight;
            s.supply.serve(lot);
            if let Some(link) = access {
                areas[link.component].serve(lot);
            } else {
                s.disconnected += 1;
            }
        }
        s.ledger.receipts =
            std::array::from_fn(|i| (assessed[i] * city.taxes[i] as i64 + 50) / 100);
        s.rci = demand(s.occupied, city.taxes);
        s.peak_traffic = net.peak();
        s.average_traffic = net.average(&city.roads);
        // Staff, daily operations and resource handling grow with the city.
        let [power, water, waste] = s.supply.demand;
        s.ledger.operations = (s.population() as f32 * (1.35 + 0.32 * s.average_traffic)
            + s.jobs() as f32 * 0.82
            + power * 0.22
            + water * 0.16
            + waste * 0.11)
            .round() as i64;
        (s, areas)
    }
}

pub fn demand(occupied: [u32; 4], tax: [u8; 3]) -> [f32; 3] {
    let [p, c, i, a] = occupied.map(|x| x as f32);
    // Initial demand allows a small rural economy to start before a job centre.
    // Firms seek a local labour pool and customers. Households seek vacancies.
    let balance = [
        (1.92 * (c + i + a) + 175. - p) / p.max(440.),
        (p * 0.285 + 19. - c) / (0.37 * p + 64.),
        (p * 0.23 + 32. - i - a) / (0.34 * p + 88.),
    ];
    std::array::from_fn(|n| {
        let pressure = balance[n].clamp(-1., 1.);
        (0.44 + pressure * 0.91 - (tax[n] as f32 - 9.) * 0.068).clamp(-1., 1.)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demand_reacts_to_unemployment_customers_and_taxation() {
        let taxes = [9; 3];
        assert!(demand([0; 4], taxes).iter().all(|v| *v > 0.));
        let jobs = demand([2000, 900, 900, 0], taxes);
        let shortage = demand([2000, 42, 18, 0], taxes);
        assert!(
            jobs[0] > shortage[0]
                && shortage[0] < 0.
                && shortage[1] > jobs[1]
                && shortage[2] > jobs[2]
        );
        let base = demand([5000, 1450, 1020, 120], taxes);
        for i in 0..3 {
            let mut hike = taxes;
            hike[i] = 17;
            let r = demand([5000, 1450, 1020, 120], hike);
            assert!(r[i] < base[i]);
            assert_eq!(r[(i + 1) % 3], base[(i + 1) % 3]);
        }
    }
}
