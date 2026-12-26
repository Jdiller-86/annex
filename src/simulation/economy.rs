//! Economic quantities are monthly model units. Only cash is transferred
//! to the treasury. Rates and coverage are floating point fractions.
use super::transport::Network;
use crate::city::{City, Lot, Service, Zone};
use crate::district::{Census, LIMIT};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ledger {
    pub receipts: [i64; 3],
    pub roads: i64,
    pub facilities: i64,
    pub operations: i64,
    pub programs: i64,
    pub trade: crate::region::Balance,
}
impl Ledger {
    pub fn taxes(self) -> i64 {
        self.receipts.iter().sum()
    }
    pub fn revenue(self) -> i64 {
        self.taxes() + self.trade.sales
    }
    pub fn costs(self) -> i64 {
        self.roads + self.facilities + self.operations + self.programs + self.trade.costs
    }
    pub fn net(self) -> i64 {
        self.revenue() - self.costs()
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Supply {
    pub capacity: [f32; 3],
    pub demand: [f32; 3],
    // Keep the published ratios and meter units as floats, but accumulate
    // hundredths exactly. At city scale an f32 sum can flip a shortage alert
    // simply because the bulldozer swapped the order of two lots.
    hundredths: [i64; 3],
}
impl Supply {
    pub fn add(&mut self, k: Service) {
        if let Some(capacity) = k.capacity() {
            self.capacity[k.index()] += capacity as f32;
        }
    }
    /// Return the saving possible with water reuse, in hundredths.
    pub fn serve(&mut self, lot: &Lot, reuse: bool) -> i64 {
        let rates = match lot.zone {
            Zone::Housing => [100, 100, 100],
            Zone::Commerce => [136, 66, 130],
            Zone::Industry => [250, 145, 196],
            Zone::Farm => [170, 980, 81],
        };
        let connection = if lot.stage == 0 { 20 } else { 100 };
        let mut load = rates.map(|rate| rate * i64::from(lot.occupied) + connection);
        let saving = ((load[1] - connection) * 30 + 50) / 100;
        if reuse {
            load[1] -= saving;
        }
        self.add_load(load);
        saving
    }
    fn add_load(&mut self, load: [i64; 3]) {
        for (k, amount) in load.into_iter().enumerate() {
            self.hundredths[k] += amount;
            self.demand[k] = (self.hundredths[k] as f64 * 0.01) as f32;
        }
    }
    /// Whole units required by the inspector, advisor and regional meters.
    /// At city scale a fractional unit can disappear in the published float.
    pub(crate) fn demand_units(&self, utility: usize) -> u32 {
        (self.hundredths[utility] as u64).div_ceil(100) as u32
    }
    pub fn ratios(self) -> [f32; 3] {
        std::array::from_fn(|i| {
            let available = self.capacity[i] as i64 * 100;
            let needed = self.hundredths[i];
            if available == 0 {
                return 0.;
            }
            if available >= needed {
                return 1.;
            }
            // Growth, the inspector and the maps compare these fractions to
            // whole percentages. Keep the ordinary ratio, but don't let a
            // rounded demand or division move it across a gate (or onto it).
            let ratio = self.capacity[i] / self.demand[i];
            let percent = (ratio * 100.).round() as i64;
            let gate = percent as f32 / 100.;
            match (available * 100).cmp(&(needed * percent)) {
                std::cmp::Ordering::Less => ratio.min(gate.next_down()),
                std::cmp::Ordering::Greater => ratio.max(gate.next_up()),
                std::cmp::Ordering::Equal => gate,
            }
        })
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
    pub districts: [Census; LIMIT],
}

impl Stats {
    pub fn population(&self) -> u32 {
        self.occupied[0]
    }
    pub fn jobs(&self) -> u32 {
        self.occupied[1] + self.occupied[2] + self.occupied[3]
    }

    pub(super) fn collect(
        city: &City,
        net: &mut Network,
        region: &mut crate::region::Region,
        lot_cache: &[super::LotCache],
    ) -> (Self, Vec<Supply>) {
        let mut s = Self::default();
        let mut areas = vec![Supply::default(); net.components];
        let mut assessed = [0i64; 3];
        s.ledger.roads = net.road_bill;
        s.ledger.facilities = net.lines.cost();
        for (site, access) in city.sites.iter().zip(&net.sites) {
            s.ledger.facilities += site.kind.upkeep();
            if let Some(link) = access {
                areas[link.component].add(site.kind);
                s.supply.add(site.kind);
                if matches!(site.kind, Service::Power | Service::Waste)
                    && let Some(id) = city.districts.at(site.parcel.pos)
                {
                    s.districts[id].emitters += 1;
                }
            }
        }
        for ((lot, access), cached) in city.lots.iter().zip(&net.lots).zip(lot_cache) {
            let i = lot.zone.index();
            s.occupied[i] += lot.occupied;
            if lot.stage > 0 {
                s.developed += 1;
            }
            let weight = [14, 28, 23, 22][i] + (lot.wealth as i64 - 1) * 5;
            assessed[i.min(2)] += lot.occupied as i64 * weight;
            let supply = if let Some(link) = access {
                &mut areas[link.component]
            } else {
                s.disconnected += 1;
                &mut s.supply
            };
            if let Some(id) = city.districts.at_cell(cached.cell) {
                let totals = &mut s.districts[id];
                totals.survey(lot);
                totals.water_saved += supply.serve(lot, city.districts.rules(Some(id)).reuse);
            } else {
                supply.serve(lot, false);
            }
        }
        for (area, total) in city.districts.areas.iter().zip(s.districts) {
            if let Some(area) = area {
                s.ledger.programs += total.monthly(area.rules);
            }
        }
        for area in &areas {
            s.supply.add_load(area.hundredths);
        }
        region.exchange(city, net, &mut areas, &mut s);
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
    fn utility_alerts_and_growth_gates_respect_the_last_hundredth() {
        // These networks span the starter town through multi-district cities.
        // Test on both sides of each gate, including exact equality when possible.
        for (utility, size) in [7200, 9400, 11900].into_iter().enumerate() {
            for count in [1, 3, 8, 19, 33, 72, 97] {
                let capacity = count * size;
                for percent in [97, 92, 73, 72] {
                    let floor = capacity * 10_000 / percent;
                    for load in [floor - 1, floor, floor + 1] {
                        let mut supply = Supply::default();
                        supply.capacity[utility] = capacity as f32;
                        supply.add_load([load; 3]);
                        let ratio = supply.ratios()[utility];
                        assert_eq!(
                            ratio.total_cmp(&(percent as f32 / 100.)),
                            (capacity * 10_000).cmp(&(load * percent)),
                            "{capacity} units for {load} hundredths at {percent}%"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn large_meters_round_fractional_demand_up_only_once() {
        let mut supply = Supply::default();
        // Metropolis after clearing a factory with 35 jobs. Water demand
        // falls from 446,373.76 to 446,322.01, which f32 rounds to 446,322.
        supply.add_load([53_616_026, 44_632_201, 52_499_864]);
        assert_eq!(
            [0, 1, 2].map(|i| supply.demand_units(i)),
            [536_161, 446_323, 524_999]
        );
        supply.add_load([74, 99, 36]);
        assert_eq!(
            [0, 1, 2].map(|i| supply.demand_units(i)),
            [536_161, 446_323, 524_999]
        );
    }

    #[test]
    fn a_large_district_keeps_the_same_supply_warning_in_any_lot_order() {
        use crate::city::Parcel;
        use glam::{Vec2, vec2};
        let parcel = Parcel {
            pos: vec2(0., 20.),
            front: Vec2::ZERO,
            size: vec2(30., 28.),
            yaw: 0.,
        };
        let measure = |uses: [(Zone, u32); 2]| {
            let mut supply = Supply::default();
            for _ in 0..30 {
                supply.add(Service::Power);
            }
            for (zone, occupied) in uses {
                let mut lot = Lot::new(parcel, zone, 3, 42);
                lot.stage = 3;
                lot.occupied = occupied;
                for _ in 0..1000 {
                    supply.serve(&lot, false);
                }
            }
            supply
        };
        let homes = (Zone::Housing, 135);
        let jobs = (Zone::Commerce, 63);
        let first = measure([homes, jobs]);
        let second = measure([jobs, homes]);
        // 135,000 residents, 63,000 jobs, and 2,000 connections are just
        // inside the 97% threshold for 216,000 units of installed power.
        assert_eq!(first.demand, second.demand);
        assert_eq!(first.demand, [222_680., 178_580., 218_900.]);
        assert!(first.ratios()[0] >= crate::simulation::ADEQUATE);
    }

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
