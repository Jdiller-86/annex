//! Economic quantities are monthly model units. Only cash is transferred
//! to the treasury. Rates and coverage are floating point fractions.
use super::transport::Network;
use crate::city::{City, Lot, Zone};
use crate::council::{Act, SECTORS, sector};
use crate::district::{Census, LIMIT};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ledger {
    pub receipts: [i64; SECTORS],
    pub policies: i64,
    pub debt: i64,
    pub tourism: i64,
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
        self.taxes() + self.trade.sales + self.tourism
    }
    pub fn costs(self) -> i64 {
        self.roads
            + self.facilities
            + self.operations
            + self.programs
            + self.policies
            + self.debt
            + self.trade.costs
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
    fn generate(&mut self, units: [u32; 3]) {
        for (output, n) in self.capacity.iter_mut().zip(units) {
            *output += n as f32;
        }
    }
    // Apply ordinances once per connected network, before import contracts.
    fn conserve(&mut self, savings: [i64; 3]) {
        self.add_load(std::array::from_fn(|i| {
            -(self.hundredths[i] * savings[i] + 50).div_euclid(100)
        }));
    }
    /// Return the saving possible with water reuse, in hundredths.
    pub fn serve(&mut self, lot: &Lot, reuse: bool) -> i64 {
        let rates = match lot.zone {
            Zone::Housing => [100, 100, 100],
            Zone::Commerce => [136, 66, 130],
            Zone::Office => [151, 52, 68],
            Zone::Industry => [250, 145, 196],
            Zone::Farm => [170, 980, 81],
        };
        let connection = if lot.stage == 0 { 20 } else { 100 };
        let mut load = rates.map(|rate| rate * i64::from(lot.occupied) + connection);
        #[cfg(feature = "households")]
        for (service, delta) in load.iter_mut().zip(lot.household_load) {
            *service += i64::from(delta);
        }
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
    pub occupied: [u32; 5],
    pub market: Market,
    pub residents_by_class: [u32; 3],
    pub assessed: [[i64; 3]; SECTORS],
    pub departmental: [i64; 8],
    pub visitors: u32,
    pub skill: f32,
    pub approval: f32,
    pub crime: f32,
    pub health: f32,
    pub noise: f32,
    pub educated: u32,
    pub at_risk: u32,
    pub low_reach: [u32; crate::city::CHANNELS],
    pub poor_health: u32,
    pub value: f32,
    pub transit_share: f32,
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
        self.occupied[1..].iter().sum()
    }

    pub(super) fn collect(
        city: &City,
        net: &mut Network,
        region: &mut crate::region::Region,
        lot_cache: &[super::LotCache],
    ) -> (Self, Vec<Supply>) {
        let mut s = Self::default();
        let mut areas = vec![Supply::default(); net.components];
        let mut attainment = 0u64;
        let council = &city.council;
        let conserve = [
            if council.runs(Act::EnergySaving) {
                12
            } else {
                0
            },
            if council.runs(Act::WaterMeters) {
                12
            } else {
                0
            },
            if council.runs(Act::Recycling) { 20 } else { 0 },
        ];
        s.ledger.roads = net.road_bill;
        s.ledger.facilities = net.lines.cost();
        for (site, access) in city.sites.iter().zip(&net.sites) {
            let cost = council.upkeep(site.kind);
            s.ledger.facilities += cost;
            if let Some(total) = s.departmental.get_mut(site.kind.family().index()) {
                *total += cost;
            }
            if let Some(link) = access {
                if site.kind.utility().is_some() {
                    let units = council.yield_for(site.kind);
                    areas[link.component].generate(units);
                    s.supply.generate(units);
                }
                s.visitors += council.visitors(site.kind);
                if site.kind.smoke().is_some()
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
            let class = lot.wealth as usize - 1;
            let weight = [14, 28, 23, 22, 33][i] + class as i64 * 5;
            s.assessed[sector(lot.zone)][class] += lot.occupied as i64 * weight;
            if i == 0 {
                s.residents_by_class[class] += lot.occupied;
                attainment += u64::from(lot.skill) * u64::from(lot.occupied);
                if lot.skill >= 45 {
                    s.educated += lot.occupied;
                }
            }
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
        s.supply.conserve(conserve);
        for area in &mut areas {
            area.conserve(conserve);
            s.supply.add_load(area.hundredths);
        }
        region.exchange(city, net, &mut areas, &mut s);
        s.ledger.receipts = std::array::from_fn(|i| s.tax_yield(city, i, 0));
        s.ledger.debt = council.repayments();
        s.ledger.policies = council.acts.iter().map(|a| a.cost(&s)).sum();
        // Visitors need shops to spend in. Empty monuments still cost upkeep.
        s.ledger.tourism = i64::from(s.visitors.min(s.occupied[1].saturating_mul(2))) * 2;
        s.skill = attainment as f32 / (s.population().max(1) as f32 * 100.);
        s.market = Market::new(&s, city);
        s.rci = s.market.headline();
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

    /// Exact tax receipt at today's occupied floor area, preserving rate caps.
    pub fn tax_yield(&self, city: &City, sector: usize, shift: i8) -> i64 {
        let base = city
            .base_rate(sector)
            .saturating_add_signed(shift)
            .min(crate::council::TOP_RATE);
        let cents: i64 = self.assessed[sector]
            .iter()
            .enumerate()
            .map(|(c, value)| {
                let rate = city.rate_at(sector, c, base);
                value * i64::from(rate)
            })
            .sum();
        (cents + 50) / 100
    }
}

/// Demand is a bid for a new building, separate from the limits of a
/// particular address. The same bids drive construction and the budget desk.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Market {
    pub bids: [[f32; 3]; SECTORS],
    pub jobs_gap: i32,
    pub goods: u32,
    pub orders: u32,
    pub professionals: u32,
    pub available_skilled: u32,
}

impl Market {
    pub fn new(s: &Stats, city: &City) -> Self {
        Self::price(s, city, city.rates())
    }

    /// Reprice the same households and employers before committing a change.
    /// Run the demand model before its clamp, even for a saturated sector.
    pub fn after_rate(s: &Stats, city: &City, sector: usize, base: u8) -> Self {
        let mut rates = city.rates();
        rates[sector] = std::array::from_fn(|i| f32::from(city.rate_at(sector, i, base)));
        Self::price(s, city, rates)
    }

    fn price(s: &Stats, city: &City, rates: [[f32; 3]; SECTORS]) -> Self {
        let [p, c, i, a, o] = s.occupied.map(|v| v as f32);
        let jobs = c + i + a + o;
        let skilled = (p * 0.33 * s.skill + s.educated as f32 * 0.09).round();
        // A shop needs locals to serve, stock to sell, and a little extra for
        // visitors. External suppliers keep a small town viable at a premium.
        let orders = (c * 0.72 + s.visitors as f32 * 0.06).round();
        let goods = (i + a * 2.5).round();
        let trade = ((goods - orders) / orders.max(80.)).clamp(-1., 1.);
        let programme = |act: Act, effect| if city.council.runs(act) { effect } else { 0. };
        let promotion = programme(Act::BusinessSupport, 0.13);
        let customers = p + s.visitors as f32 * 0.54;
        let balance = [
            (1.92 * jobs + 175. - p) / p.max(440.),
            (customers * 0.285 + 19. - c) / (0.37 * customers + 64.),
            (p * 0.23 + 32. - i - a) / (0.34 * p + 88.),
            (skilled * 0.74 - o) / (skilled * 0.8 + 64.),
        ];
        let shift = [
            0.,
            trade * 0.058 + promotion - programme(Act::QuietHours, 0.08),
            -trade * 0.052 - programme(Act::CleanIndustry, 0.11),
            -0.53 + (s.skill * 1.15).min(0.52) + promotion,
        ];
        // More specialised firms need a training pipeline. An abundance of
        // modest jobs and first homes keeps the settlement stage accessible.
        let skill = (s.skill - 0.31).clamp(-0.26, 0.44);
        let mix = (s.residents_by_class[2] as f32 / p.max(1.) - 0.22).clamp(-0.22, 0.6);
        let tilts = [skill * 0.13, mix * 0.22, skill * 0.38, skill * 0.64];
        let bids = std::array::from_fn(|k| {
            let base = 0.44 + balance[k].clamp(-1., 1.) * 0.91 + shift[k];
            std::array::from_fn(|c| {
                let elasticity = [0.075, 0.068, 0.062][c];
                (base + tilts[k] * (c as f32 - 1.) - (rates[k][c] - 9.) * elasticity).clamp(-1., 1.)
            })
        });
        Self {
            bids,
            goods: goods as u32,
            orders: orders as u32,
            professionals: skilled as u32,
            available_skilled: (skilled as u32).saturating_sub(s.occupied[4]),
            jobs_gap: (p / 1.92 - jobs).round() as i32,
        }
    }

    pub fn pressure(&self, zone: Zone) -> f32 {
        let [low, mid, high] = self.bids[sector(zone)];
        low * 0.25 + mid * 0.5 + high * 0.25
    }
    pub fn headline(&self) -> [f32; 3] {
        [Zone::Housing, Zone::Commerce, Zone::Industry].map(|z| self.pressure(z))
    }
    pub fn bid(&self, lot: &Lot) -> f32 {
        self.bids[sector(lot.zone)][lot.wealth as usize - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::Service;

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
                supply.generate(Service::Power.output());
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
        let demand = |[p, c, i, a]: [u32; 4], taxes| {
            let mut city = City::empty(1);
            city.taxes = taxes;
            let stats = Stats {
                occupied: [p, c, i, a, 0],
                ..Default::default()
            };
            Market::new(&stats, &city).headline()
        };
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
