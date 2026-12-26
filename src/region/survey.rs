//! On-demand road survey. Search only when the player requests a quote.
//! The 64 m lattice guides the alignment, never construction or payment.
use super::{Agreement, Report, Side};
use crate::{
    city::{City, Parcel},
    land::{HALF, Land, SIZE},
    road::{JOIN, RoadKind, quote, span_cost},
    simulation::{Network, Simulation},
    spatial::Buckets,
};
use glam::{Vec2, vec2};
use std::{cmp::Reverse, collections::BinaryHeap};

const CELL: f32 = 64.;
const N: usize = (SIZE / CELL) as usize + 1;
const NO_ROUTE: &str = "No clear route. Extend a road toward the border and try again.";

pub struct Proposal {
    pub lines: Vec<[Vec2; 2]>,
    pub kind: RoadKind,
    pub cost: i64,
    pub estimate: Report,
}

impl Proposal {
    pub fn export_load(&self) -> f32 {
        self.estimate.trips as f32 / Network::peak_capacity(self.kind)
    }

    pub fn metres(&self) -> f32 {
        self.lines.iter().map(|[a, b]| a.distance(*b)).sum()
    }

    pub fn survey(
        city: &City,
        land: &Land,
        simulation: &Simulation,
        side: Side,
        kind: RoadKind,
    ) -> Result<Self, &'static str> {
        // Start on the network serving the most plots. An isolated border
        // stub must not win just because it happens to be near the target.
        let net = &simulation.network;
        let mut plots = vec![0; net.components];
        for a in net.lots.iter().flatten() {
            plots[a.component] += 1;
        }
        let most = plots
            .into_iter()
            .enumerate()
            .max_by_key(|&(_, n)| n)
            .ok_or("Lay a town road before surveying a link.")?
            .0;
        let normal = side.normal();
        let mut starts: Vec<_> = city
            .roads
            .nodes
            .iter()
            .enumerate()
            .filter(|&(n, p)| net.component(n) == Some(most) && p.dot(normal) < HALF - JOIN)
            .map(|(_, &p)| p)
            .collect();
        starts.sort_by(|a, b| b.dot(normal).total_cmp(&a.dot(normal)));
        starts.truncate(48);

        let mut obstacles = Buckets::new();
        for parcel in city
            .lots
            .iter()
            .map(|l| &l.parcel)
            .chain(city.sites.iter().map(|s| &s.parcel))
        {
            // Cover a half-step on either side of each broad-phase sample.
            let radius = parcel.size.length() * 0.5 + kind.width() * 0.5 + CELL;
            obstacles.insert(parcel.pos - radius, parcel.pos + radius, parcel);
        }
        let cost = |a: Vec2, b: Vec2| {
            let price = span_cost(land, [a, b], kind).ok()?;
            let length = a.distance(b);
            let strip = Parcel {
                pos: (a + b) * 0.5,
                front: a,
                size: vec2(length, kind.width()),
                yaw: (b - a).to_angle(),
            };
            let steps = (length / (2. * CELL)).ceil() as usize;
            for j in 0..steps {
                let p = a.lerp(b, (j as f32 + 0.5) / steps as f32);
                if obstacles.at(p).iter().any(|&&site| strip.overlaps(site)) {
                    return None;
                }
            }
            Some(price.round() as u32)
        };
        // In this local frame positive X always points toward the market.
        let point = |key: usize| {
            normal * ((key % N) as f32 * CELL - HALF)
                + normal.perp() * ((key / N) as f32 * CELL - HALF)
        };
        let estimate = |key: usize| ((N - 1 - key % N) as f32 * CELL * kind.cost()) as u32;
        let mut queue = BinaryHeap::new();
        let mut prices = vec![u32::MAX; N * N];
        let mut previous = vec![usize::MAX; N * N];
        for (id, &p) in starts.iter().enumerate() {
            let along = p.dot(normal) + HALF;
            let x = (((along + 0.5 * CELL) / CELL).floor() as usize + 1).min(N - 1);
            let y = ((p.dot(normal.perp()) + HALF) / CELL).round() as usize;
            for row in y.saturating_sub(1).max(1)..=(y + 1).min(N - 2) {
                let key = x + row * N;
                if let Some(price) = cost(p, point(key))
                    && price < prices[key]
                {
                    prices[key] = price;
                    previous[key] = N * N + id;
                    queue.push(Reverse((price + estimate(key), key)));
                }
            }
        }
        let mut path = Vec::new();
        while let Some(Reverse((expected, key))) = queue.pop() {
            if prices[key] + estimate(key) != expected {
                continue;
            }
            let (x, y) = (key % N, key / N);
            if x == N - 1 {
                let mut k = key;
                while k < N * N {
                    path.push(point(k));
                    k = previous[k];
                }
                path.push(starts[k - N * N]);
                path.reverse();
                break;
            }
            for row in (y - 1).max(1)..=(y + 1).min(N - 2) {
                for col in x.saturating_sub(1).max(1)..=x + 1 {
                    let next = row * N + col;
                    if prices[next] <= prices[key] {
                        continue;
                    }
                    let Some(span) = cost(point(key), point(next)) else {
                        continue;
                    };
                    let candidate = prices[key] + span;
                    if candidate < prices[next] {
                        prices[next] = candidate;
                        previous[next] = key;
                        queue.push(Reverse((candidate + estimate(next), next)));
                    }
                }
            }
        }
        if path.is_empty() {
            return Err(NO_ROUTE);
        }

        // Straighten stair steps where the direct grade is safe and the
        // shortcut doesn't replace a coast road with an expensive bridge.
        let mut prefix = vec![0];
        for pair in path.windows(2) {
            prefix.push(prefix.last().unwrap() + cost(pair[0], pair[1]).ok_or(NO_ROUTE)?);
        }
        let mut lines = Vec::new();
        let mut i = 0;
        while i + 1 < path.len() {
            let end = (i + 24).min(path.len() - 1);
            let j = (i + 2..=end)
                .rev()
                .find(|&j| cost(path[i], path[j]).is_some_and(|v| v <= prefix[j] - prefix[i] + 1))
                .unwrap_or(i + 1);
            lines.push([path[i], path[j]]);
            i = j;
        }
        let cost = quote(land, &city.roads, &lines, kind)?;
        let plan = city.road_impacts(land, &lines, kind, cost)?;
        if !plan.stops.is_empty() || !plan.setbacks.is_empty() {
            return Err(NO_ROUTE);
        }
        // At quote time only, forecast what the starting network could
        // ship on this road. A route can later join additional networks.
        let market = simulation.region.borders[side as usize].market;
        let mut estimate = Report::default();
        let mut shortfall = 0;
        for (i, link) in net.lots.iter().enumerate() {
            if link.is_some_and(|a| a.component == most) {
                if estimate.plots == 0 {
                    let (need, supplied) =
                        simulation.network_usage(i, market.utility.index()).unwrap();
                    shortfall = need.saturating_sub(supplied);
                }
                estimate.plots += 1;
                if city.lots[i].zone == market.buyer {
                    estimate.workers += city.lots[i].occupied;
                }
            }
        }
        estimate.quote(market, u64::from(shortfall), Agreement::Export);
        Ok(Self {
            lines,
            kind,
            cost,
            estimate,
        })
    }
}
