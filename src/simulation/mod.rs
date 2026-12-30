//! Deterministic 10 Hz city clock. Land development and aggregate traffic
//! refresh once per ten ticks, independently of frame rate or animation time.
mod civic;
mod planning;
pub(crate) use planning::{Outlook, Plan, Remedy, Saving};
mod economy;
pub mod fields;
pub mod monthly;
#[cfg(test)]
mod tests;
mod transport;
mod work;

use crate::city::{CHANNELS, Parcel, Service};
use crate::council::{SECTORS, sector};
use crate::{
    city::{City, Lot, Zone},
    land::{Land, random},
};
pub(crate) use economy::{Market, Stats, Supply};
use fields::{Fields, index};
pub(crate) use transport::{Access, Commutes, Network, Route};

pub const STEP: f64 = 0.1;
pub const MONTH: u64 = 100;
pub const ADEQUATE: f32 = 0.97;
/// At this load congestion prevents adjacent plots from upgrading.
pub const GRIDLOCK: f32 = 1.65;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Potential {
    Ready,
    Building,
    AtLimit,
    Blocked,
}

const TOO_NEW: &str = "This building is still new";

#[derive(Clone, Copy, Debug, Default)]
pub struct Conditions {
    pub supply: [f32; 3],
    pub value: f32,
    pub civic: f32,
    pub coverage: [f32; CHANNELS],
    pub noise: f32,
    pub safety: f32,
    pub health: f32,
    pub crime: f32,
    pub training: f32,
    pub approval: f32,
    pub pollution: f32,
    pub traffic: f32,
    pub transit: f32,
    pub access: bool,
    pub work: work::Work,
    pub policies: crate::district::Policies,
}

// A parcel's location, dimensions, zone and seed stay fixed until the next
// edit. Growth can change its stage and wealth before occupancy is computed.
#[derive(Default)]
struct LotCache {
    cell: usize,
    stage: u8,
    wealth: u8,
    capacity: u32,
    assigned_occupancy: u32,
}

impl LotCache {
    fn new(lot: &Lot) -> Self {
        Self {
            cell: index(lot.parcel.pos),
            ..Self::default()
        }
    }

    fn current(&self, lot: &Lot) -> bool {
        (self.stage, self.wealth) == (lot.stage, lot.wealth)
    }

    fn capacity(&mut self, lot: &Lot) -> u32 {
        if !self.current(lot) {
            self.capacity = lot.capacity();
            self.stage = lot.stage;
            self.wealth = lot.wealth;
        }
        self.capacity
    }
}

pub struct Simulation {
    pub network: Network,
    pub region: crate::region::Region,
    pub fields: Fields,
    pub civic: civic::Catchments,
    // A stationary placement cursor reuses its estimate until the city changes.
    forecast: Option<(crate::city::Site, Option<usize>, civic::Change)>,
    pub stats: Stats,
    /// Closed books for the latest settlement in this session. A tax edit
    /// changes the live estimate immediately, never this historical value.
    pub settled: Option<economy::Ledger>,
    pub conditions: Vec<Conditions>,
    lot_cache: Vec<LotCache>,
    local_load: Vec<f32>,
    areas: Vec<(economy::Supply, [f32; 3])>,
    pub revision: u64,
    /// Accumulate changes across all fixed steps in the current frame.
    pub redeveloped: Vec<bool>,
}

impl Simulation {
    pub fn new(city: &City, land: &Land) -> Self {
        let network = Network::new(city);
        let fields = Fields::new(city, &network, land);
        let mut sim = Self {
            civic: civic::Catchments::new(city, &network),
            forecast: None,
            region: crate::region::Region::new(city, &network),
            network,
            fields,
            stats: Stats::default(),
            settled: None,
            conditions: Vec::new(),
            lot_cache: city.lots.iter().map(LotCache::new).collect(),
            local_load: Vec::new(),
            areas: Vec::new(),
            revision: 0,
            redeveloped: vec![false; city.lots.len()],
        };
        sim.refresh(city);
        sim
    }

    pub fn edit(&mut self, city: &City, old: &City, land: &Land) {
        let network = self.network.after_edit(city, old);
        self.fields.edit(city, &network, old, &self.network, land);
        if !network.shares_streets(&self.network) {
            self.region = crate::region::Region::new(city, &network);
        }
        self.civic.edit(city, &network, old, &self.network);
        self.network = network;
        self.lot_cache.clear();
        self.lot_cache.extend(city.lots.iter().map(LotCache::new));
        self.redeveloped.clear();
        self.redeveloped.resize(city.lots.len(), false);
        self.refresh(city);
    }

    pub fn change_lines(&mut self, city: &City, old: &[crate::transit::Line]) {
        let lines = &city.transit_lines;
        let same_stops = old.len() == lines.len()
            && old
                .iter()
                .zip(lines)
                .all(|(a, b)| a.mode == b.mode && a.stops == b.stops);
        if same_stops && old.iter().zip(lines).all(|(a, b)| a.level == b.level) {
            // A new name or livery still marks the saved city as changed.
            self.revision += 1;
            return;
        }
        if same_stops
            && old
                .iter()
                .zip(lines)
                .all(|(a, b)| (a.level.departures() == 0) == (b.level.departures() == 0))
        {
            self.network.lines.retime(old, lines);
        } else {
            self.network.change_lines(city, old);
            self.fields.coverage(city, &self.network, true);
        }
        self.refresh(city);
    }

    /// Funding and ordinances can change capacity, reach and emissions even on pause.
    pub fn council_changed(&mut self, city: &City) {
        self.fields.coverage(city, &self.network, false);
        self.fields.pollution(city);
        self.refresh(city);
    }
    pub fn refresh(&mut self, city: &City) {
        self.update(city, true);
    }

    fn update(&mut self, city: &City, reassign: bool) {
        self.forecast = None;
        if reassign {
            self.network.assign(city);
            self.local_load.clone_from(&self.network.load);
        } else {
            // No trips changed. Start with the exact local load again before
            // regional trade adds its share, without a lossy subtraction.
            self.network.load.copy_from_slice(&self.local_load);
        }
        let (mut stats, areas) =
            Stats::collect(city, &mut self.network, &mut self.region, &self.lot_cache);
        self.areas.clear();
        self.areas
            .extend(areas.into_iter().map(|area| (area, area.ratios())));
        self.civic.assign(city);
        let quality = civic::Quality::new(city, &stats);
        self.conditions.clear();
        for (i, lot) in city.lots.iter().enumerate() {
            self.lot_cache[i].assigned_occupancy = lot.occupied;
            let location = self.lot_cache[i].cell;
            let mut cell = self.fields.cells[location];
            cell.transit = self.network.transit_value(i, cell.transit);
            cell.coverage = self.civic.coverage(i);
            let access = self.network.lots[i];
            let supply = access.map_or([0.; 3], |a| self.areas[a.component].1);
            let traffic = access.map_or(0., |a| self.network.load[a.edge]);
            let value = cell.value(supply, traffic, self.fields.waterfront[i]);
            let district = city.districts.at_cell(location);
            let mut condition = Conditions {
                coverage: cell.coverage,
                policies: city.districts.rules(district),
                supply,
                value,
                civic: cell.civic(),
                pollution: cell.pollution,
                traffic,
                transit: self.network.transit[i],
                access: access.is_some(),
                work: access
                    .map(|a| self.network.work.reach(a, lot.zone))
                    .unwrap_or_default(),
                ..Default::default()
            };
            quality.score(lot, &mut condition, cell.noise);
            if let Some(id) = district {
                let totals = &mut stats.districts[id];
                totals.value += condition.value;
                totals.pollution += cell.pollution;
                totals.peak = totals.peak.max(traffic);
            }
            self.conditions.push(condition);
            for (unmet, s) in stats.unmet.iter_mut().zip(supply) {
                if s < ADEQUATE {
                    *unmet += 1;
                }
            }
            if lot.zone == Zone::Housing && lot.stage > 0 {
                stats.survey(condition, lot.occupied);
                if cell.pollution > 0.32 {
                    stats.polluted_homes += 1;
                }
                if lot.occupied > 0 && condition.service_gap(city).is_some() {
                    stats.underserved += 1;
                }
            }
        }
        stats.finish_survey();
        self.stats = stats;
        self.revision += 1;
    }

    /// Occupied share of the planned homes or jobs at this address.
    /// A load or edit may precede its first economic step.
    pub(crate) fn occupancy(&self, id: usize, lot: &Lot) -> f32 {
        let plan = &self.lot_cache[id];
        let capacity = if plan.current(lot) {
            plan.capacity
        } else {
            lot.capacity()
        };
        if capacity == 0 {
            0.
        } else {
            (lot.occupied as f32 / capacity as f32).min(1.)
        }
    }

    /// Supply belongs to a road component. The region-wide total can hide a
    /// shortage when a plant is connected to the wrong town.
    pub fn network_usage(&self, lot: usize, utility: usize) -> Option<(u32, u32)> {
        let component = self.network.lots.get(lot)?.as_ref()?.component;
        let area = &self.areas[component].0;
        let capacity = *area.capacity.get(utility)?;
        Some((area.demand_units(utility), capacity as u32))
    }

    /// What a facility would change if it were built on this parcel.
    pub fn placement_effect(
        &mut self,
        city: &City,
        site: Parcel,
        kind: Service,
        moving: Option<usize>,
    ) -> Option<String> {
        use crate::hud::number;
        if let Some(k) = kind.utility() {
            let units = city.council.yield_for(kind)[k];
            let component = self.network.component_at(&city.roads, site.front)?;
            let area = &self.areas.get(component)?.0;
            let need = area.demand_units(k);
            let have = area.capacity[k] as u32;
            if let Some(id) = moving
                && self.network.sites[id].is_some_and(|a| a.component == component)
            {
                return Some("Stays on the same network".into());
            }
            let after = have + units;
            return Some(if need > after {
                format!("Covers {after} of {need} needed here")
            } else if need > have {
                format!("Ends the shortage   ·   {need} of {after} used")
            } else {
                format!("{need} of {after} used   ·   {} spare already", have - need)
            });
        }
        let change = self.forecast(city, crate::city::Site { parcel: site, kind }, moving)?;
        let mut lines = vec![];
        if change.loss > 0 {
            lines.push(format!("Lose cover   {} residents", number(change.loss)));
        }
        if change.gain > 0 {
            lines.push(format!("Gain cover   {} residents", number(change.gain)));
        }
        if change.served == 0 {
            lines.push("No residents in reach yet".into());
        } else if let Some(cap) = city.council.seats(kind) {
            lines.push(format!(
                "Local load   {} / {}",
                number(change.served),
                number(cap)
            ));
        } else {
            lines.push(format!("Serves about {} residents", number(change.served)));
        }
        Some(lines.join("   ·   "))
    }

    pub fn development_hint(&self, city: &City, i: usize) -> &'static str {
        self.development(city, i).1
    }

    /// The map and inspector show exactly the same eligibility test.
    /// A ready plot still waits for its owner to start construction.
    pub fn development(&self, city: &City, i: usize) -> (Potential, &'static str) {
        use Potential::*;
        let lot = &city.lots[i];
        let c = self.conditions[i];
        let demand = c.policies.demand(lot.zone, self.stats.market.bid(lot));
        if !c.access {
            return (Blocked, "Reconnect this plot to a street");
        }
        if c.supply[0] < 0.73 {
            return (Blocked, "Add power on this road network");
        }
        if c.supply[1] < 0.73 {
            return (Blocked, "Add water on this road network");
        }
        if lot.zone == Zone::Office && self.stats.skill < 0.12 {
            return (Blocked, "Reach 12% skills with local schools");
        }
        if lot.stage == 0 {
            return if lot.zone != Zone::Farm && demand <= 0.035 {
                (Blocked, "Waiting for demand")
            } else {
                (Ready, "Ready for construction")
            };
        }
        if lot.age < lot.build_steps() {
            return (Building, "Upper floors under construction");
        }
        if lot.stage == lot.density {
            return (
                AtLimit,
                if lot.stage < 3 {
                    "Raise the zoning limit to grow"
                } else {
                    "Highest development stage"
                },
            );
        }
        match upgrade_blocker(lot, c, self.stats.population(), demand, self.stats.skill) {
            Some(TOO_NEW) => (Building, TOO_NEW),
            Some(reason) => (Blocked, reason),
            None => (Ready, "Eligible for redevelopment"),
        }
    }

    /// Whether the owner of a lot would rebuild it on a larger scale now.
    pub(crate) fn wants_to_grow(&self, city: &City, i: usize) -> bool {
        let lot = &city.lots[i];
        let c = self.conditions[i];
        let demand = c.policies.demand(lot.zone, self.stats.market.bid(lot));
        upgrade_blocker(lot, c, self.stats.population(), demand, self.stats.skill).is_none()
    }

    /// Keep the same address changes in live play and in council forecasts.
    pub(crate) fn combine(&self, city: &mut City) -> Option<City> {
        let old = city.clone();
        (city.join_plots(|i| self.wants_to_grow(&old, i)) > 0).then_some(old)
    }

    pub fn step(&mut self, city: &mut City) {
        city.tick += 1;
        if !city.tick.is_multiple_of(10) {
            return;
        }
        let mut emissions = fields::Emissions::default();
        let mut trips_changed = false;
        let growth = Growth {
            month_step: (city.tick / 10) as u32,
            population: self.stats.population(),
            market: self.stats.market,
            skill: self.stats.skill,
            taxes: city.rates(),
            pace: city.progress.map_or(1., |_| crate::career::GROWTH),
        };
        for (id, (lot, &conditions)) in city.lots.iter_mut().zip(&self.conditions).enumerate() {
            let before = (lot.stage, lot.wealth);
            let rising = lot.age < lot.build_steps();
            let cached = &mut self.lot_cache[id];
            growth.advance(lot, conditions, cached);
            trips_changed |= cached.assigned_occupancy != lot.occupied;
            if rising || before != (lot.stage, lot.wealth) {
                self.redeveloped[id] = true;
                if lot.stage != before.0 {
                    emissions.changed(lot, before.0);
                }
            }
        }
        self.fields.update_pollution(city, emissions);
        // Between edits, occupancy is the only input to road and line assignment
        // that growth can change. A move can leave city totals unchanged.
        self.update(city, trips_changed);
        if city.tick.is_multiple_of(MONTH) {
            city.close_month(self);
            self.settled = Some(self.stats.ledger);
            city.count_down_loans();
            self.stats.ledger.debt = city.council.repayments();
        }
    }
}

impl City {
    pub(crate) fn joins_due(&self) -> bool {
        self.tick > MONTH && self.tick % MONTH == 1
    }
}

// The inspector reports the first unmet condition from this same gate.
fn upgrade_blocker(
    lot: &Lot,
    c: Conditions,
    population: u32,
    demand: f32,
    skill: f32,
) -> Option<&'static str> {
    if lot.tenants() != 0 {
        return Some("Move the household before redevelopment");
    }
    let industry = matches!(lot.zone, Zone::Industry | Zone::Farm);
    if lot.stage >= lot.density {
        return Some("At the current zoning limit");
    }
    if c.policies.low_rise && !industry {
        return Some("District protects existing heights");
    }
    if !c.access {
        return Some("Reconnect this plot to a street");
    }
    if c.supply[0] <= 0.92 {
        return Some("Add local power capacity");
    }
    if c.supply[1] <= 0.92 {
        return Some("Add local water capacity");
    }
    if c.supply[2] <= 0.72 {
        return Some("Add a recycling center");
    }
    if c.work.held_back() {
        return Some(if lot.zone == Zone::Housing {
            "Link these homes to workplaces"
        } else {
            "Link this workplace to housing"
        });
    }
    if lot.zone == Zone::Office {
        if lot.stage == 1 && skill < 0.30 {
            return Some("Offices need 30% workforce skills");
        }
        if lot.stage == 2 && skill < 0.58 {
            return Some("Towers need 58% workforce skills");
        }
    }
    if lot.stage == 1 {
        if population < 400 {
            return Some("Growth starts at 400 residents");
        }
        if c.value <= 0.34 && !industry {
            return Some("Improve land value with a park");
        }
    } else {
        if population < 9500 {
            return Some("Needs 9,500 city residents");
        }
        if c.civic <= if industry { 0.09 } else { 0.16 } {
            return Some("Extend civic service coverage");
        }
        if c.value <= 0.56 && !industry {
            return Some("Improve local land value");
        }
    }
    if c.traffic >= GRIDLOCK {
        return Some("Ease congestion on this road");
    }
    if demand <= 0.04 {
        return Some("Waiting for demand");
    }
    if lot.age < 12 + lot.seed % 20 {
        return Some(TOO_NEW);
    }
    None
}
struct Growth {
    month_step: u32,
    population: u32,
    market: economy::Market,
    skill: f32,
    taxes: [[f32; 3]; SECTORS],
    /// How readily owners build and redevelop. Careers grow more slowly.
    pace: f32,
}
impl Growth {
    fn advance(&self, lot: &mut Lot, c: Conditions, cache: &mut LotCache) {
        let [power, water, waste] = c.supply;
        let essential = power.min(water);
        let market = sector(lot.zone);
        let demand = c.policies.demand(lot.zone, self.market.bid(lot));
        let relief = if c.policies.grants && lot.zone == Zone::Housing {
            3.
        } else {
            0.
        };
        let tax = self.taxes[market][lot.wealth as usize - 1] - relief;
        let industry = matches!(lot.zone, Zone::Industry | Zone::Farm);
        // Each draw is keyed independently. Test whether wealth or occupancy
        // can change before hashing, without affecting any other draw.
        let draw = |salt| random(lot.seed ^ self.month_step.wrapping_mul(0x9e3779b1) ^ salt);
        if lot.stage == 0 {
            if lot.zone == Zone::Office && self.skill < 0.12 {
                return;
            }
            let rate = if lot.zone == Zone::Farm {
                demand.max(0.19)
            } else {
                demand
            };
            if !c.access || essential < 0.73 || rate <= 0.035 || draw(1) > rate * 0.48 * self.pace {
                return;
            }
            lot.stage = 1;
            lot.age = 0;
        }
        lot.age = lot.age.saturating_add(1);
        if lot.zone == Zone::Housing
            && lot.occupied > 0
            && self.month_step.is_multiple_of((MONTH / 10) as u32)
        {
            let target = (100. * c.training * (0.72 + c.health * 0.28)).round() as u8;
            // Skills take months to gain and are lost gradually to turnover.
            lot.skill = target.clamp(lot.skill.saturating_sub(2), lot.skill.saturating_add(5));
        }
        // Wealth follows neighbourhood investment. Separate enter and exit
        // thresholds prevent flickering when demand is near equilibrium.
        if lot.age >= 8 && lot.tenants() == 0 {
            let score = if industry {
                (0.39 + 0.39 * c.civic + 0.13 * waste - 0.08 * c.traffic).max(c.value)
            } else {
                c.value
            };
            // Parks and civic coverage can still score highly during a
            // blackout. A building losing all its tenants cannot attract
            // wealthier ones until its essential services return.
            let can_invest = essential > 0.;
            let score = score
                + if lot.zone == Zone::Industry {
                    self.skill * 0.09
                } else if lot.zone == Zone::Housing {
                    (c.approval - 0.58).min(0.) * 0.12
                } else {
                    0.
                };
            let next = match lot.wealth {
                1 if can_invest && score > 0.535 => 2,
                2 if can_invest && score > 0.735 => 3,
                3 if score < 0.655 => 2,
                2 if score < 0.45 => 1,
                n => n,
            };
            // A punitive levy on the next tier can stall investment.
            let willing = next <= lot.wealth || self.market.bids[market][next as usize - 1] > -0.32;
            if willing && next != lot.wealth && draw(2) < 0.24 {
                lot.wealth = next;
            }
        }
        if upgrade_blocker(lot, c, self.population, demand, self.skill).is_none()
            && draw(3) < 0.22 * self.pace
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
        let fit = match lot.zone {
            Zone::Office => (0.28 + self.skill * 1.7).min(1.),
            Zone::Housing => 1. - (0.47 - c.approval).max(0.) * 0.48,
            _ => 1.,
        };
        // Separate towns can start independently, but a housing estate
        // cut off from actual vacancies loses tenants. Nearby jobs and
        // transit soften the cost of commuting across a connected city.
        let work = 1. - 0.38 * c.work.separated - 0.08 * c.work.distance * (1. - c.transit);
        let occupancy = essential
            * (0.78 + 0.22 * waste)
            * value
            * taxes
            * traffic
            * demand_factor
            * fit
            * work;
        let capacity = cache.capacity(lot);
        // Members of a played household make their own moving decisions.
        let target = ((capacity as f32 * occupancy).round() as u32).max(lot.tenants());
        // Ease occupied space toward the target so a shared utility shortage
        // cannot evict and readmit a district in alternating updates. Small
        // lots progress independently even when the gap is just one person.
        if target != lot.occupied {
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
        }
        lot.occupied = lot.occupied.min(capacity);
        if lot.occupied == 0 && lot.age > 28 && essential < 0.1 {
            lot.stage = 0;
            lot.skill = 0;
            lot.wealth = 1;
            lot.age = 0;
        }
    }
}
