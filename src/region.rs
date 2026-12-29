//! Four neighboring markets. Only the player's agreements are saved. A
//! crossing is an actual road junction on the boundary with an inland arm.
use crate::{
    city::{City, Service, Zone},
    land::{HALF, hash},
    road::JOIN,
    simulation::{Network, Route, Stats, Supply},
};
use glam::Vec2;
use serde::{Deserialize, Serialize};

mod controls;
mod signs;
mod survey;
pub use controls::Desk;
pub use survey::Proposal;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Agreement {
    #[default]
    Closed,
    Export,
    Import,
    Both,
}

pub fn closed(deals: &[Agreement; 4]) -> bool {
    *deals == [Agreement::Closed; 4]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    North,
    East,
    South,
    West,
}

impl Side {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub fn name(self) -> &'static str {
        ["North", "East", "South", "West"][self as usize]
    }

    pub fn normal(self) -> Vec2 {
        [-Vec2::Y, Vec2::X, Vec2::Y, -Vec2::X][self as usize]
    }

    /// Only an approach from the interior can carry cross-border traffic.
    /// A road running along the boundary has no onward direction.
    pub fn accepts(self, approach: Vec2) -> bool {
        approach.dot(self.normal()) < HALF - JOIN
    }
    pub fn at(p: Vec2) -> Option<Self> {
        // Use the road builder's junction tolerance. A corner belongs to
        // only one market, even when approached along the diagonal.
        if p.abs().max_element() < HALF - JOIN {
            None
        } else if p.x.abs() > p.y.abs() {
            Some(if p.x > 0. { Self::East } else { Self::West })
        } else {
            Some(if p.y > 0. { Self::South } else { Self::North })
        }
    }
}

/// Each market buys a different local product. Bids are city receipts per
/// completed order. The other direction buys only missing utility capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Market {
    pub name: &'static str,
    pub buyer: Zone,
    pub quota: u32,
    pub bid: u32,
    pub utility: Service,
    pub limit: u32,
    pub per_hundred: u32,
}

pub const FEE: u32 = 65;

impl Market {
    fn roll(seed: u32) -> [Self; 4] {
        const NAMES: [[&str; 8]; 4] = [
            [
                "Alto Vale",
                "Calder",
                "Tarnwick",
                "Northmere",
                "Greyfell",
                "Alder Pass",
                "Wrenhill",
                "Juniper",
            ],
            [
                "Bellmarsh",
                "Eston",
                "Cedar Run",
                "Daybreak",
                "Easthaven",
                "Foxbridge",
                "Glassford",
                "Merrow",
            ],
            [
                "South Quay",
                "Pelham",
                "Bluewater",
                "Driftwood",
                "Cove Point",
                "Sundale",
                "Harrow",
                "Larkspur",
            ],
            [
                "Westfold",
                "Orchard",
                "Goldbank",
                "Stonepine",
                "Red Bluff",
                "Rainier",
                "Ash Vale",
                "Birchwell",
            ],
        ];
        let mut buyers = [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Farm];
        let mut offers = [
            Service::Power,
            Service::Water,
            Service::Waste,
            Service::Power,
        ];
        offers[3] = offers[hash(seed ^ 0x4781) as usize % 3];
        for i in (1..4).rev() {
            buyers.swap(i, hash(seed ^ (0x51a0 + i as u32)) as usize % (i + 1));
            offers.swap(i, hash(seed ^ (0xb405 + i as u32)) as usize % (i + 1));
        }
        std::array::from_fn(|i| {
            let roll = |salt| hash(seed ^ (i as u32 * 31 + salt));
            Self {
                name: NAMES[i][roll(201) as usize % 8],
                buyer: buyers[i],
                quota: 280 + 20 * (roll(202) % 13),
                bid: 6 + roll(203) % 5,
                utility: offers[i],
                limit: 3_000 + 250 * (roll(204) % 13),
                per_hundred: 13 + roll(205) % 10,
            }
        })
    }

    pub fn per_order(self) -> u32 {
        // Residents commuting out, shops serving visitors, factory jobs
        // making goods, and farm jobs producing food.
        [12, 5, 4, 1, 5][self.buyer.index()]
    }

    pub fn sale(self, orders: u32) -> i64 {
        i64::from(orders * self.bid)
    }

    pub fn purchase(self, units: u32) -> i64 {
        i64::from((units * self.per_hundred).div_ceil(100))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Balance {
    pub sales: i64,
    pub costs: i64,
}

impl Balance {
    pub fn net(self) -> i64 {
        self.sales - self.costs
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub node: usize,
    pub edge: usize,
    component: usize,
}

impl Gate {
    fn outward(self, city: &City) -> Vec2 {
        let edge = city.roads.edges[self.edge];
        let other = if self.node == edge.a { edge.b } else { edge.a };
        (city.roads.nodes[self.node] - city.roads.nodes[other]).normalize()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub plots: usize,
    pub workers: u32,
    /// Available volumes at today's occupancy, including for closed links.
    pub orders: u32,
    pub units: u32,
    pub bill: Balance,
    pub trips: u32,
    pub busiest: Option<usize>,
}

impl Report {
    /// A survey and an operating crossing use the same quotas, fees and
    /// trip rates. Retain potential volumes even with a direction disabled.
    fn quote(&mut self, market: Market, shortfall: u64, deal: Agreement) -> (u32, u32) {
        self.orders = market.quota.min(self.workers / market.per_order());
        self.units = shortfall.min(u64::from(market.limit)) as u32;
        if deal == Agreement::Closed || self.plots == 0 {
            return (0, 0);
        }
        let sales = if deal == Agreement::Import {
            0
        } else {
            self.orders
        };
        let import = if deal == Agreement::Export {
            0
        } else {
            self.units
        };
        self.bill = Balance {
            sales: market.sale(sales),
            costs: i64::from(FEE) + market.purchase(import),
        };
        let outbound = sales * 2;
        self.trips = outbound + import.div_ceil(16);
        (import, outbound)
    }
}

pub struct Border {
    pub market: Market,
    pub gates: Vec<Gate>,
    pub report: Report,
    route: Option<Route>,
}

#[derive(Default, Clone, Copy)]
struct District {
    reached: [bool; 4],
    plots: usize,
    occupied: [u32; 5],
    imports: u32,
}

pub struct Region {
    pub borders: [Border; 4],
    /// Extra share of each road's two-way peak capacity, for the inspector.
    pub load: Vec<f32>,
    districts: Vec<District>,
}

impl Region {
    /// Give the map a stable representative crossing. A detached spur
    /// should never hide the working customs gate of a larger settlement.
    pub fn main_gate(&self, side: Side) -> Option<Gate> {
        self.borders[side as usize]
            .gates
            .iter()
            .copied()
            .max_by_key(|gate| {
                (
                    self.districts[gate.component].plots,
                    std::cmp::Reverse(gate.node),
                )
            })
    }

    pub fn new(city: &City, net: &Network) -> Self {
        let mut borders = Market::roll(city.seed).map(|market| Border {
            market,
            gates: vec![],
            report: Report::default(),
            route: None,
        });
        let mut districts = Vec::new();
        for (node, &p) in city.roads.nodes.iter().enumerate() {
            let Some(side) = Side::at(p) else { continue };
            let Some(component) = net.component(node) else {
                continue;
            };
            let Some(edge) = net
                .approaches(node)
                .filter(|&(to, _)| side.accepts(city.roads.nodes[to]))
                .map(|(_, edge)| edge)
                .max_by_key(|&e| city.roads.edges[e].kind as u8)
            else {
                continue;
            };
            if districts.is_empty() {
                districts.resize(net.components, District::default());
            }
            districts[component].reached[side as usize] = true;
            borders[side as usize].gates.push(Gate {
                node,
                edge,
                component,
            });
        }
        Self {
            borders,
            load: vec![],
            districts,
        }
    }

    pub fn exchange(
        &mut self,
        city: &City,
        net: &mut Network,
        areas: &mut [Supply],
        stats: &mut Stats,
    ) {
        if self.districts.is_empty() {
            return;
        }
        self.load.clear();
        for d in &mut self.districts {
            d.plots = 0;
            d.occupied = [0; 5];
        }
        for (lot, link) in city.lots.iter().zip(&net.lots) {
            if let Some(a) = link {
                let d = &mut self.districts[a.component];
                d.plots += 1;
                d.occupied[lot.zone.index()] += lot.occupied;
            }
        }
        // Cheaper suppliers fill shortages first. All crossings with the
        // same neighbor share one quota and only one monthly desk fee.
        let mut order = [0, 1, 2, 3];
        order.sort_unstable_by_key(|&i| (self.borders[i].market.per_hundred, i));
        for i in order {
            let border = &mut self.borders[i];
            if border.gates.is_empty() {
                continue;
            }
            let market = border.market;
            let k = market.utility.index();
            let mut report = Report::default();
            let mut short = 0u64;
            for (area, d) in areas.iter().zip(&mut self.districts) {
                if d.reached[i] {
                    report.plots += d.plots;
                    report.workers += d.occupied[market.buyer.index()];
                    d.imports = area.demand_units(k).saturating_sub(area.capacity[k] as u32);
                    short += u64::from(d.imports);
                }
            }
            let (import, outbound) = report.quote(market, short, city.trade[i]);
            stats.ledger.trade.sales += report.bill.sales;
            stats.ledger.trade.costs += report.bill.costs;

            // Apportion whole units by cumulative shortfall so the last
            // delivery exactly matches the invoice, even across tiny towns.
            let mut need = 0u64;
            let mut sent = 0;
            if import > 0 {
                for (area, d) in areas.iter_mut().zip(&mut self.districts) {
                    if d.reached[i] {
                        need += u64::from(d.imports);
                        let target = (need * u64::from(import) / short) as u32;
                        d.imports = target - sent;
                        area.capacity[k] += d.imports as f32;
                        sent = target;
                    }
                }
                stats.supply.capacity[k] += import as f32;
            }

            if report.trips > 0 {
                let inbound = report.trips - outbound;
                let route = border.route.get_or_insert_with(|| {
                    net.border_route(border.gates.iter().map(|g| g.node).collect())
                });
                self.load.resize(city.roads.edges.len(), 0.);
                let per_worker = outbound as f32 / report.workers.max(1) as f32;
                let per_unit = inbound as f32 / import.max(1) as f32;
                report.busiest = net.freight(
                    city,
                    route,
                    |lot, id| {
                        let d = &self.districts[id];
                        if !d.reached[i] {
                            return 0.;
                        }
                        let mut flow = if lot.zone == market.buyer {
                            lot.occupied as f32 * per_worker
                        } else {
                            0.
                        };
                        if inbound > 0 {
                            let users = d.plots as u32 + d.occupied.iter().sum::<u32>();
                            flow += d.imports as f32 * per_unit * (1 + lot.occupied) as f32
                                / users as f32;
                        }
                        flow
                    },
                    &mut self.load,
                );
            }
            border.report = report;
        }
        for (total, freight) in net.load.iter_mut().zip(&self.load) {
            *total += freight;
        }
    }
}
