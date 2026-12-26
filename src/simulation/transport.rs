//! Peak-hour flow runs down a travel-time gradient for each employment
//! district. Equal journeys can use parallel streets and there are no agents.
use crate::{
    city::{City, Service, Zone},
    land::HALF,
    road::{RoadKind, Roads},
};
use glam::Vec2;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

#[derive(Clone, Copy, Debug)]
pub struct Access {
    pub node: usize,
    pub edge: usize,
    pub component: usize,
}

struct Turn {
    from: usize,
    to: usize,
    edge: usize,
    share: f32,
}

struct Route {
    centers: Vec<usize>,
    employers: Vec<usize>,
    cost: Vec<u32>,
    turns: Vec<Turn>,
    order: Vec<usize>,
}

pub struct Network {
    pub lots: Vec<Option<Access>>,
    pub sites: Vec<Option<Access>>,
    pub load: Vec<f32>,
    pub transit: Vec<f32>,
    pub components: usize,
    pub road_bill: i64,
    routes: Vec<Route>,
}

fn travel(kind: RoadKind) -> (f32, f32) {
    // Effective speeds include slowing down for junctions. Capacity is a
    // two-way peak-hour planning value, not a vehicle count on screen.
    match kind {
        RoadKind::Street => (8.4, 425.),
        RoadKind::Avenue => (13.9, 1450.),
        RoadKind::Highway => (25., 4200.),
    }
}

type Adjacency = Vec<Vec<(usize, usize, u32)>>;

impl Route {
    fn to(centers: Vec<usize>, employers: Vec<usize>, graph: &Adjacency) -> Self {
        let mut order = Vec::new();
        let mut cost = vec![u32::MAX; graph.len()];
        let mut heap = BinaryHeap::new();
        for &center in &centers {
            if cost[center] > 0 {
                heap.push(Reverse((0u32, center)));
                cost[center] = 0;
            }
        }
        while let Some(Reverse((time, i))) = heap.pop() {
            if time > cost[i] {
                continue;
            }
            order.push(i);
            for &(other, _, seconds) in &graph[i] {
                let next = time.saturating_add(seconds);
                if next < cost[other] {
                    cost[other] = next;
                    heap.push(Reverse((next, other)));
                }
            }
        }
        // Only move to lower travel times. This makes assignment acyclic
        // and conserves trips across every split, including equal-cost grids.
        // A ten-second detour carries a quarter of the fastest path's weight.
        let mut turns = Vec::with_capacity(order.len() * 2);
        for &from in order.iter().rev() {
            let start = turns.len();
            let mut total = 0.;
            for &(to, edge, time) in &graph[from] {
                if cost[to] >= cost[from] {
                    continue;
                }
                let extra = cost[to] + time - cost[from];
                let share = 1. / (1. + extra as f32 * 0.001).powi(2);
                turns.push(Turn {
                    from,
                    to,
                    edge,
                    share,
                });
                total += share;
            }
            for turn in &mut turns[start..] {
                turn.share /= total;
            }
        }
        Self {
            centers,
            employers,
            cost,
            turns,
            order,
        }
    }
    fn weight(&self, i: usize, jobs: f32) -> f32 {
        let minutes = self.cost[i] as f32 / 6000.;
        jobs / (1. + minutes * minutes * 0.55)
    }
}

impl Network {
    pub fn new(city: &City) -> Self {
        Self::plan(city, Vec::new())
    }
    /// Road indices, junctions, costs and connectivity must all match for a
    /// saved gradient to remain valid. Parcel indices can change on bulldoze,
    /// so the employer list is always replaced, even for a cache hit.
    pub fn after_edit(&mut self, city: &City, old: &City) -> Self {
        let previous = if city.roads == old.roads {
            std::mem::take(&mut self.routes)
        } else {
            Vec::new()
        };
        Self::plan(city, previous)
    }

    fn plan(city: &City, mut previous: Vec<Route>) -> Self {
        let roads = &city.roads;
        let mut graph = vec![Vec::new(); roads.nodes.len()];
        let mut road_bill = 0.;
        for (k, &e) in roads.edges.iter().enumerate() {
            let distance = roads.nodes[e.a].distance(roads.nodes[e.b]);
            let (speed, _) = travel(e.kind);
            let time = (distance / speed * 100.).round().max(1.) as u32;
            graph[e.a].push((e.b, k, time));
            graph[e.b].push((e.a, k, time));
            road_bill += distance * e.kind.cost() * 0.0036;
        }
        let mut components = 0;
        let mut component = vec![usize::MAX; roads.nodes.len()];
        for seed in 0..graph.len() {
            if component[seed] != usize::MAX || graph[seed].is_empty() {
                continue;
            }
            let mut stack = vec![seed];
            component[seed] = components;
            while let Some(i) = stack.pop() {
                for &(other, _, _) in &graph[i] {
                    if component[other] == usize::MAX {
                        component[other] = components;
                        stack.push(other);
                    }
                }
            }
            components += 1;
        }
        let index = roads.index(1.01);
        let access = |front: Vec2| {
            let (edge, p) = roads.closest_in(front, 1., index.at(front).iter().copied())?;
            let e = roads.edges[edge];
            let node =
                if p.distance_squared(roads.nodes[e.a]) < p.distance_squared(roads.nodes[e.b]) {
                    e.a
                } else {
                    e.b
                };
            Some(Access {
                node,
                edge,
                component: component[node],
            })
        };
        let lots: Vec<_> = city.lots.iter().map(|l| access(l.parcel.front)).collect();
        let sites: Vec<_> = city.sites.iter().map(|s| access(s.parcel.front)).collect();

        let mut groups = BTreeMap::new();
        for (k, lot) in city.lots.iter().enumerate() {
            if lot.zone == Zone::Housing {
                continue;
            }
            let Some(link) = lots[k] else {
                continue;
            };
            let district = ((lot.parcel.pos + HALF) / 640.).as_ivec2();
            groups
                .entry((link.component, district.x, district.y))
                .or_insert_with(Vec::new)
                .push(k);
        }
        let mut destinations = Vec::with_capacity(groups.len());
        for ((_, x, y), ids) in groups {
            // Four destinations on one shared cost surface keep every
            // commuter from ending the journey on the same block.
            let corner = Vec2::new(x as f32, y as f32) * 640. - HALF;
            let mut hubs: [Option<(usize, f32)>; 4] = [None; 4];
            for &i in &ids {
                let q = (city.lots[i].parcel.pos - corner) / 320.;
                let j = usize::from(q.x >= 1.) + 2 * usize::from(q.y >= 1.);
                let d = q.fract().distance_squared(Vec2::splat(0.5));
                if hubs[j].is_none_or(|(_, score)| d < score) {
                    hubs[j] = Some((lots[i].unwrap().node, d));
                }
            }
            let centers: Vec<_> = hubs.into_iter().flatten().map(|h| h.0).collect();
            destinations.push((centers, ids));
        }
        let routes = if previous.is_empty() && graph.len() * destinations.len() > 18_000 {
            // Recalculate independent district gradients concurrently on a
            // large topology change. Merge in district order for exact sums.
            let solve = |batch: &mut [(Vec<usize>, Vec<usize>)]| {
                batch
                    .iter_mut()
                    .map(|pair| {
                        let (centers, ids) = std::mem::take(pair);
                        Route::to(centers, ids, &graph)
                    })
                    .collect::<Vec<_>>()
            };
            let third = destinations.len().div_ceil(3);
            let (a, rest) = destinations.split_at_mut(third);
            let (b, c) = rest.split_at_mut(third.min(rest.len()));
            std::thread::scope(|scope| {
                let b = scope.spawn(|| solve(b));
                let c = scope.spawn(|| solve(c));
                let mut routes = solve(a);
                routes.extend(b.join().unwrap());
                routes.extend(c.join().unwrap());
                routes
            })
        } else {
            destinations
                .into_iter()
                .map(|(centers, ids)| {
                    if let Some(i) = previous.iter().position(|r| r.centers == centers) {
                        let mut route = previous.swap_remove(i);
                        route.employers = ids;
                        route
                    } else {
                        Route::to(centers, ids, &graph)
                    }
                })
                .collect()
        };

        let mut transit = vec![0.; lots.len()];
        for transport in [Service::Bus, Service::Metro] {
            let mut stops = vec![Vec::new(); components];
            for (site, link) in city.sites.iter().zip(&sites) {
                if site.kind == transport
                    && let Some(link) = link
                {
                    stops[link.component].push(site.parcel.pos);
                }
            }
            for (k, link) in lots.iter().enumerate() {
                let Some(link) = link else {
                    continue;
                };
                let line = &stops[link.component];
                if line.len() < 2 {
                    continue;
                }
                let p = city.lots[k].parcel.pos;
                let nearest = line
                    .iter()
                    .map(|q| p.distance_squared(*q))
                    .fold(f32::MAX, f32::min)
                    .sqrt();
                let coverage = (1. - nearest / transport.radius()).clamp(0., 1.);
                let share = if transport == Service::Bus {
                    0.34
                } else {
                    0.57
                };
                transit[k] = 1. - (1. - transit[k]) * (1. - coverage * share);
            }
        }
        Self {
            lots,
            sites,
            components,
            transit,
            routes,
            load: vec![0.; roads.edges.len()],
            road_bill: road_bill.round() as i64,
        }
    }

    pub fn assign(&mut self, city: &City) {
        self.load.fill(0.);
        let mut origins = vec![0.; city.roads.nodes.len()];
        for (i, lot) in city.lots.iter().enumerate() {
            let Some(link) = self.lots[i] else {
                continue;
            };
            let trips = lot.occupied as f32;
            if lot.zone == Zone::Housing {
                origins[link.node] += trips * 0.36 * (1. - self.transit[i]);
                self.load[link.edge] += trips * 0.12 * (1. - self.transit[i]);
            } else {
                self.load[link.edge] += trips
                    * if lot.zone == Zone::Industry {
                        0.56
                    } else {
                        0.23
                    };
            }
        }

        let jobs: Vec<f32> = self
            .routes
            .iter()
            .map(|route| {
                route
                    .employers
                    .iter()
                    .map(|&i| city.lots[i].occupied as f32)
                    .sum()
            })
            .collect();
        let mut normal = vec![0f32; origins.len()];
        for (route, &activity) in self.routes.iter().zip(&jobs) {
            for &i in &route.order {
                normal[i] += route.weight(i, activity);
            }
        }
        let mut flow = vec![0.; origins.len()];
        for (route, &activity) in self.routes.iter().zip(&jobs) {
            if activity <= 0. {
                continue;
            }
            for &i in &route.order {
                flow[i] = origins[i] * route.weight(i, activity) / normal[i].max(0.001);
            }
            for turn in &route.turns {
                let trips = flow[turn.from] * turn.share;
                flow[turn.to] += trips;
                self.load[turn.edge] += trips;
            }
        }
        for (load, edge) in self.load.iter_mut().zip(&city.roads.edges) {
            *load /= travel(edge.kind).1;
        }
    }

    pub fn busiest(&self) -> Option<usize> {
        self.load
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
    }

    pub fn peak(&self) -> f32 {
        self.load.iter().copied().fold(0., f32::max)
    }

    pub fn average(&self, roads: &Roads) -> f32 {
        let mut weighted = 0.;
        let mut total = 0.;
        for (e, &load) in roads.edges.iter().zip(&self.load) {
            let len = roads.nodes[e.a].distance(roads.nodes[e.b]);
            weighted += load.min(2.) * len;
            total += len;
        }
        weighted / total.max(1.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_splits_equally_across_parallel_streets_and_conserves_trips() {
        // A diamond with two equally fast paths, a slower bypass, a pair of
        // employment hubs, and one isolated node.
        let mut graph = vec![vec![]; 7];
        for (i, (a, b, t)) in [
            (0, 1, 1000),
            (0, 2, 1000),
            (1, 3, 1000),
            (2, 3, 1000),
            (0, 4, 3000),
            (4, 5, 1000),
        ]
        .into_iter()
        .enumerate()
        {
            graph[a].push((b, i, t));
            graph[b].push((a, i, t));
        }
        let route = Route::to(vec![3, 5], vec![], &graph);
        let mut flow = [100., 0., 0., 0., 0., 0., 0.];
        let mut load = [0.; 6];
        for t in &route.turns {
            assert!(route.cost[t.from] > route.cost[t.to]);
            let n = flow[t.from] * t.share;
            load[t.edge] += n;
            flow[t.to] += n;
        }
        assert!((flow[3] + flow[5] - 100.).abs() < 0.0001);
        assert_eq!(load[0], load[1]);
        assert_eq!(load[0], load[2]);
        assert!(load[4] > 0. && load[4] < load[1]);
        assert_eq!(load[4], load[5]);
        assert!(!route.order.contains(&6));
    }
}
