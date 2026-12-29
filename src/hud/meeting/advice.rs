//! Advice ranks immediate service breaks and concrete savings before
//! longer-term opportunities. All figures are snapshots of this city.
use super::*;
use crate::simulation::{ADEQUATE, GRIDLOCK};

pub(super) struct Proposal {
    title: String,
    detail: String,
    action: Action,
    tint: Color,
}
#[derive(Copy, Clone)]
enum Action {
    Adopt(Remedy),
    Supply(Remedy, Layer, Option<glam::Vec2>),
    Show(Page),
    Map(Layer, Option<glam::Vec2>),
    Draw(Tool),
    Trace(usize),
}

impl Game {
    pub(super) fn proposals(&self) -> Vec<Proposal> {
        let sim = &self.simulation;
        let s = &sim.stats;
        let city = &self.city;
        let mut plans = Vec::new();
        let mut propose = |title: String, detail: String, action, tint| {
            plans.push(Proposal {
                title,
                detail,
                action,
                tint,
            })
        };
        let worst = |f: fn(&crate::simulation::Conditions) -> f32| {
            sim.conditions
                .iter()
                .enumerate()
                .filter(|(i, _)| city.lots[*i].zone == Zone::Housing && city.lots[*i].occupied > 0)
                .max_by(|(_, a), (_, b)| f(a).total_cmp(&f(b)))
                .map(|(i, _)| city.lots[i].parcel.pos)
        };
        if s.disconnected > 0 {
            let i = sim.conditions.iter().position(|c| !c.access);
            propose(format!("Reconnect {} before building more utilities",counted(s.disconnected,"plot")),
                "A street or avenue at the frontage restores access to jobs and utilities. Highways carry through traffic only.".into(),Action::Map(Layer::Traffic, i.map(|i| city.lots[i].parcel.pos)),RED);
        }
        for (k, layer) in [Layer::Power, Layer::Water, Layer::Waste]
            .into_iter()
            .enumerate()
        {
            let missing = s.unmet[k].saturating_sub(s.disconnected);
            if missing == 0 {
                continue;
            }
            let at = sim
                .conditions
                .iter()
                .enumerate()
                .filter(|(_, c)| c.access && c.supply[k] < ADEQUATE)
                .min_by(|(_, a), (_, b)| a.supply[k].total_cmp(&b.supply[k]))
                .map(|(i, _)| i);
            if let Some(fix) = sim.restore_supply(city, k) {
                let percent = fix.percent;
                propose(
                    format!(
                        "Restore {} to {}   ·   {} more per month",
                        layer.name().to_lowercase(),
                        counted(missing, "plot"),
                        money(fix.cost)
                    ),
                    format!(
                        "Raise {} funding from {}% to {percent}%. This meets current demand on every connected street.",
                        DEPARTMENTS[k].to_lowercase(),
                        city.council.funding[k]
                    ),
                    Action::Supply(
                        Remedy::Funding {
                            department: k,
                            percent,
                            capacity: fix.capacity,
                        },
                        layer,
                        at.map(|i| city.lots[i].parcel.pos),
                    ),
                    RED,
                );
                continue;
            }
            if let Some((used, available)) = at.and_then(|i| sim.network_usage(i, k)) {
                let gap = used.saturating_sub(available);
                let detail = if s.supply.capacity[k] >= s.supply.demand[k] {
                    format!(
                        "This network needs {} more units. Connect its roads to a neighbour with spare supply.",
                        number(gap)
                    )
                } else {
                    let add = city.council.yield_for(FAMILIES[k])[k];
                    format!(
                        "This network lacks {} units. Raise funding or add {} × {} on these roads.",
                        number(gap),
                        gap.div_ceil(add),
                        FAMILIES[k].name()
                    )
                };
                propose(
                    format!("{} shortage at {}", layer.name(), counted(missing, "plot")),
                    detail,
                    Action::Map(layer, at.map(|i| city.lots[i].parcel.pos)),
                    RED,
                );
            }
        }

        let cut_off = sim.network.work.separated;
        if cut_off > 0 {
            let affected = sim
                .conditions
                .iter()
                .enumerate()
                .filter(|(id, c)| c.work.separated > 0. && city.lots[*id].occupied > 0)
                .max_by(|(_, a), (_, b)| a.work.separated.total_cmp(&b.work.separated))
                .map(|(id, _)| city.lots[id].parcel.pos);
            propose(
                format!("Connect workers to {} on separate roads", counted(cut_off as usize, "job")),
                "Select homes and workplaces on the Job access map. Join their roads or add the missing use locally.".into(),
                Action::Map(Layer::Work, affected),
                AMBER,
            );
        }
        for Saving { monthly, change } in sim.savings(city) {
            let (title, detail) = match change {
                Remedy::Funding {
                    department: i,
                    percent: n,
                    capacity,
                } => (
                    format!("Set {} funding to {n}%", DEPARTMENTS[i].to_lowercase()),
                    format!(
                        "Usage would be {} of {} units. Each affected network keeps at least 10% above demand.",
                        number(s.supply.demand_units(i)),
                        number(capacity)
                    ),
                ),
                Remedy::Rate(i, n) => {
                    let zone = [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Office][i];
                    let future = crate::simulation::Market::after_rate(s, city, i, n);
                    (
                        format!(
                            "Raise {} tax from {}% to {n}%",
                            ["residential", "commercial", "industrial", "office"][i],
                            city.base_rate(i)
                        ),
                        format!(
                            "Demand moves from {:+.0}% to {:+.0}% at today's occupancy. Higher rates can drive tenants away.",
                            100. * s.market.pressure(zone),
                            100. * future.pressure(zone)
                        ),
                    )
                }
                Remedy::Retire(i) => (
                    format!("Clear the {} loan", OFFERS[i].name),
                    format!(
                        "Pay {} once. This leaves at least two months of operating costs in cash.",
                        money(city.council.loan(i).unwrap().settlement())
                    ),
                ),
                Remedy::Suspend(act) => (
                    format!("Suspend the {}", act.name().to_lowercase()),
                    "No attraction is receiving visitors yet. Restart promotion when one opens."
                        .into(),
                ),
            };
            propose(
                format!(
                    "{title}    ·    +{}/mo    ·    New balance {}/mo",
                    money(monthly),
                    money(s.ledger.net() + monthly)
                ),
                detail,
                Action::Adopt(change),
                GOOD,
            );
        }
        if s.ledger.net() < 0 {
            let detail = if s.population() == 0 && s.jobs() == 0 {
                "Occupied plots pay taxes. Zone homes and workplaces near each other and run the clock.".into()
            } else {
                format!(
                    "Roads cost {} and facilities cost {} each month. Delay extras until growth pays for them.",
                    money(s.ledger.roads),
                    money(s.ledger.facilities)
                )
            };
            propose(
                "Grow the tax base before borrowing".into(),
                detail,
                Action::Show(Demand),
                AMBER,
            );
        }
        if s.peak_traffic > 1.
            && let Some(peak) = sim.network.busiest()
        {
            let trade = sim.region.load.get(peak).copied().unwrap_or(0.);
            let trips = sim.network.trace(city, peak, trade);
            let (volume, source, help) = if trips.trade > trips.local.max(trips.commute) {
                (
                    trips.trade,
                    "regional trade",
                    "Give freight another road to a regional gate.",
                )
            } else if trips.local > trips.commute {
                (
                    trips.local,
                    "local traffic and buses",
                    "Spread busy frontages across more streets.",
                )
            } else {
                (
                    trips.commute,
                    "commutes",
                    "Serve the highlighted homes and job centres with transit or a parallel road.",
                )
            };
            propose(
                format!(
                    "Relieve the busiest road at {} load",
                    percent(s.peak_traffic)
                ),
                format!(
                    "{} of peak vehicles come from {source}. {help}",
                    percent(volume / (s.peak_traffic * trips.capacity))
                ),
                Action::Trace(peak),
                if s.peak_traffic >= GRIDLOCK {
                    RED
                } else {
                    AMBER
                },
            );
        }
        if s.polluted_homes > 0 {
            propose(format!("Protect {} from smoke",counted(s.polluted_homes,"home")),
                "Relocate polluting plants or waste sites away from homes. Clean industry can reduce factory emissions.".into(),
                Action::Map(Layer::Pollution,worst(|c|c.pollution)),AMBER);
        }
        if s.market.jobs_gap > 50 {
            let z = if s.market.pressure(Zone::Industry) > s.market.pressure(Zone::Commerce) {
                Zone::Industry
            } else {
                Zone::Commerce
            };
            propose(format!("Create roughly {} jobs",number(s.market.jobs_gap as u32)),
                if z==Zone::Industry {"Factories are hiring. Zone industry away from housing with good access to the road network."}else{"Local businesses want space. Put shops near residents, with a direct route to suppliers."}.into(),Action::Draw(Tool::Zone(z)),GOLD);
        } else if s.market.jobs_gap < -50 {
            propose(
                format!(
                    "Employers need about {} more workers",
                    number(s.market.jobs_gap.unsigned_abs())
                ),
                "Add homes near workplaces or raise the density limit on well-served streets."
                    .into(),
                Action::Draw(Tool::Zone(Zone::Housing)),
                GOLD,
            );
        }
        if let Some((i, load)) = sim
            .civic
            .loads
            .iter()
            .enumerate()
            .filter(|(_, l)| l.capacity > 0 && l.people > l.capacity as f32)
            .max_by(|(_, a), (_, b)| {
                (a.people / a.capacity as f32).total_cmp(&(b.people / b.capacity as f32))
            })
        {
            let kind = city.sites[i].kind;
            propose(
                format!("{} is serving {} people beyond capacity", kind.name(),
                    number((load.people - load.capacity as f32).ceil() as u32)),
                "Select the marked facility to check the load. Increase funding or add another facility on these streets.".into(),
                Action::Map(Layer::for_service(kind), Some(city.sites[i].parcel.pos)),
                AMBER,
            );
        }
        if s.population() > 0 {
            // A city's average skill can hide a neighbourhood missing the first
            // school or stall below the next threshold if a new tier is needed.
            // Lead with the first major gap in the actual chain of education.
            for service in [Service::School, Service::HighSchool, Service::College] {
                let channel = service.channel().unwrap();
                let count = s.low_reach[channel];
                if count <= s.population() / 5 || city.tool_lock(Tool::Place(service)).is_some() {
                    continue;
                }
                let place = sim
                    .conditions
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| {
                        city.lots[*i].zone == Zone::Housing && city.lots[*i].occupied > 0
                    })
                    .min_by(|(_, a), (_, b)| a.coverage[channel].total_cmp(&b.coverage[channel]))
                    .map(|(i, _)| city.lots[i].parcel.pos);
                let advice = match service {
                    Service::School => {
                        "Start with primary schools near homes. Early office jobs need 12% workforce skills."
                    }
                    Service::HighSchool => {
                        "Serve primary school graduates with a high school. Larger offices need 30% skills."
                    }
                    _ => {
                        "Place a college where high school graduates live. Office towers need 58% skills."
                    }
                };
                propose(
                    format!(
                        "{} residents have poor {} access",
                        number(count),
                        service.name().to_lowercase()
                    ),
                    format!(
                        "{advice} Skills are at {} and improve over time.",
                        percent(s.skill)
                    ),
                    Action::Map(Layer::for_service(service), place),
                    GOLD,
                );
                break;
            }
            if s.at_risk > s.population() / 3
                && city.tool_lock(Tool::Place(Service::Fire)).is_none()
            {
                propose(format!("Improve fire protection for {} residents",number(s.at_risk)),
                    "Move a fire station closer or fund smoke alarms to reduce risk between stations.".into(),Action::Map(Layer::Fire,worst(|c|1.-c.safety)),AMBER);
            }
            if s.poor_health > s.population() / 8 {
                propose(
                    format!("{} residents are in poor health", number(s.poor_health)),
                    "Check pollution, noise and utilities before paying for a new clinic.".into(),
                    Action::Map(Layer::Wellbeing, worst(|c| 1. - c.health)),
                    AMBER,
                );
            }
            if s.crime > 0.28 {
                propose(format!("Bring crime risk down from {}",percent(s.crime)),
                    "Police patrols and neighbourhood watch help. A shortage of jobs also increases crime.".into(),Action::Map(Layer::Crime,worst(|c|c.crime)),AMBER);
            }
            if s.noise > 0.28 {
                propose("Make residential streets quieter".into(),"Route traffic away from homes or try quiet hours. The policy costs shops some trade.".into(),Action::Map(Layer::Noise,worst(|c|c.noise)),AMBER);
            }
            if s.market.available_skilled > 100
                && s.market.pressure(Zone::Office) > 0.05
                && s.skill >= 0.12
                && city.tool_lock(Tool::Zone(Zone::Office)).is_none()
            {
                propose(format!("{} trained workers could staff new offices",number(s.market.available_skilled)),
                    "Office jobs produce no industrial smoke. Zone close to services and keep enough industry to stock shops.".into(),Action::Draw(Tool::Zone(Zone::Office)),GOLD);
            }
            if s.visitors > s.occupied[1] * 2 {
                propose(
                    "Visitors are passing through without spending".into(),
                    format!(
                        "Shops can serve two visitors per job. {} visits currently bring in no taxes.",
                        number(s.visitors - s.occupied[1] * 2)
                    ),
                    Action::Draw(Tool::Zone(Zone::Commerce)),
                    GOLD,
                );
            }
        }
        if city.roads.edges.is_empty() {
            propose("Lay out a small street grid".into(),"Start with connected blocks on level ground. Add utilities and zone both homes and jobs.".into(),Action::Draw(Tool::Road(RoadKind::Street)),GOLD);
        }
        if s.population() == 0 {
            propose("Start with a neighbourhood".into(),"Homes need water and electricity on connected roads. Zone nearby shops so people have jobs.".into(),Action::Draw(Tool::Zone(Zone::Housing)),GOLD);
        } else {
            propose("Check the balance of jobs and homes".into(),"Compare demand, local goods, shoppers and trained workers before you zone more land.".into(),Action::Show(Demand),GOLD);
        }
        // Gridlock stops upgrades. Keep this warning above discretionary
        // savings, behind broken streets, essential supplies and lost jobs.
        if s.peak_traffic >= GRIDLOCK {
            plans.sort_by_key(|p| match p.action {
                Action::Map(
                    Layer::Traffic | Layer::Power | Layer::Water | Layer::Waste | Layer::Work,
                    _,
                ) => 0,
                Action::Trace(_) => 1,
                _ => 2,
            });
        }
        plans
    }

    /// Return true if the recommendation takes the player back to the map.
    pub(super) fn advice_page(&mut self, ui: &mut Ui, m: &mut Meeting, x: f32, y: f32) -> bool {
        if let Some(review) = m.comparison.take() {
            self.compare_page(ui, m, review, x, y);
            return false;
        }
        let p = ui.painter().clone();
        let net = self.simulation.stats.ledger.net();
        let report = if net < 0 {
            format!(
                "Monthly deficit of {}    ·    {} full months of cash",
                money(-net),
                self.city.cash.max(0) / -net
            )
        } else {
            format!("{} after monthly expenses", money(net))
        };
        label(&p, x, y + 13., report, 19., sign(net));
        label(
            &p,
            x,
            y + 42.,
            "Each estimate uses today's occupancy. Applying a change recalculates the remaining options.",
            14.,
            SOFT,
        );
        if net < 0
            && m.plans.iter().any(|v| match v.action {
                Action::Adopt(Remedy::Rate(..)) => true,
                Action::Adopt(Remedy::Funding {
                    department,
                    percent,
                    ..
                }) => percent < self.city.council.funding[department],
                _ => false,
            })
            && button(
                ui,
                rect(x + 615., y, 183., 35.),
                "Compare plans",
                false,
                GOLD,
            )
        {
            m.comparison = comparison::Review::new(self);
            m.feedback.clear();
        }
        let count = m.plans.len();
        if count > 5
            && button(
                ui,
                rect(x + 810., y, 150., 35.),
                &format!("{} / {}   Next   ›", m.first / 5 + 1, count.div_ceil(5)),
                false,
                GOLD,
            )
        {
            m.first = if m.first + 5 < count { m.first + 5 } else { 0 };
        }
        for (i, v) in m.plans.iter().skip(m.first).take(5).enumerate() {
            let cy = y + 65. + i as f32 * 86.;
            let r = rect(x, cy, 960., 79.);
            well(&p, r);
            p.rect_filled(rect(x + 2., cy + 3., 4., 73.), 0, v.tint);
            label(&p, x + 20., cy + 22., &v.title, 16.5, v.tint);
            let body = p.layout(v.detail.clone(), FontId::proportional(14.), PAPER, 735.);
            p.galley(pos2(x + 20., cy + 37.), body, PAPER);
            let name = match v.action {
                Action::Adopt(Remedy::Retire(_)) => "Review loan",
                Action::Adopt(_) | Action::Supply(..) => "Apply change",
                Action::Map(_, _) => "Show on map",
                Action::Trace(_) => "Trace traffic",
                Action::Show(page) => page.label(),
                Action::Draw(Tool::Zone(z)) => z.name(),
                Action::Draw(_) => "Build roads",
            };
            let action = if let Action::Supply(_, layer, at) = v.action {
                let apply = button(ui, rect(x + 783., cy + 5., 158., 33.), name, false, GOLD);
                let locate = button(
                    ui,
                    rect(x + 783., cy + 41., 158., 33.),
                    "Show on map",
                    false,
                    GOLD,
                );
                if apply {
                    v.action
                } else if locate {
                    Action::Map(layer, at)
                } else {
                    continue;
                }
            } else if button(ui, rect(x + 783., cy + 21., 158., 37.), name, false, GOLD) {
                v.action
            } else {
                continue;
            };
            match action {
                Action::Adopt(Remedy::Retire(_)) => m.page = Loans,
                Action::Adopt(change) | Action::Supply(change, ..) => {
                    if self.city.adopt(change).is_ok() {
                        self.recalculate(m);
                    }
                }
                Action::Show(page) => m.page = page,
                Action::Trace(peak) => {
                    let [a, b] = self.city.roads.ends(self.city.roads.edges[peak]);
                    let at = (a + b) * 0.5;
                    self.pick_tool(Tool::Inspect);
                    self.tools.pane = Pane::None;
                    self.tools.selected = Some(at);
                    self.trace_trips(at, peak);
                    self.goal.focus = at;
                    self.goal.pitch = 1.24;
                    self.goal.distance = 600.;
                    return true;
                }
                Action::Map(layer, dest) => {
                    self.tools.pane = Pane::Data;
                    self.pick_tool(Tool::Inspect);
                    self.overlay = layer;
                    self.tools.guide = None;
                    if let Some(pos) = dest {
                        self.tools.selected = Some(pos);
                        self.goal.focus = pos;
                        self.goal.distance = 500.;
                        self.goal.pitch = 1.12;
                    } else {
                        self.locate_problem(layer, false);
                    }
                    return true;
                }
                Action::Draw(tool) => {
                    self.tools.pane = Pane::None;
                    self.pick_tool(tool);
                    if matches!(tool, Tool::Zone(_)) {
                        self.overlay = Layer::Zoning;
                    }
                    return true;
                }
            }
            break;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Options;

    #[test]
    fn school_advice_tracks_local_gaps_even_when_citywide_skills_lag_or_lead() {
        let mut g = Game::new(&Options::parse());
        g.city = crate::play::starter(&g.land).unwrap();
        g.rebuild();
        let pop = g.simulation.stats.population();
        assert!(pop > 0);
        let near = g
            .city
            .lots
            .iter()
            .position(|l| l.zone == Zone::Housing && l.occupied > 0)
            .unwrap();
        for (service, skill) in [
            (Service::School, 0.8),
            (Service::HighSchool, 0.19),
            (Service::College, 0.48),
        ] {
            let k = service.channel().unwrap();
            g.simulation.stats.skill = skill;
            g.simulation.stats.low_reach.fill(0);
            g.simulation.stats.low_reach[k] = pop / 2;
            for c in &mut g.simulation.conditions {
                c.coverage[k] = 0.75;
            }
            g.simulation.conditions[near].coverage[k] = 0.;
            assert!(
                g.proposals().iter().any(|p| matches!(
                    p.action, Action::Map(layer, Some(pos))
                    if layer == Layer::for_service(service) && pos == g.city.lots[near].parcel.pos
                )),
                "{service:?}"
            );
        }
        let id = g
            .city
            .sites
            .iter()
            .position(|s| s.kind == Service::School)
            .unwrap();
        g.simulation.civic.loads[id].capacity = 100;
        g.simulation.civic.loads[id].people = 3000.;
        let dest = g.city.sites[id].parcel.pos;
        assert!(
            g.proposals()
                .iter()
                .any(|p| matches!(p.action, Action::Map(Layer::School, Some(pos)) if pos == dest))
        );
    }
}
