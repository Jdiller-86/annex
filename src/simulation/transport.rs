//! Peak-hour flow assignment. One shortest-path tree per employment
//! district replaces individual commuters, itineraries and vehicle agents.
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

struct Route {
    center: usize,
    employers: Vec<usize>,
    cost: Vec<u32>,
    parent: Vec<(usize, usize)>,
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
    fn to(center: usize, employers: Vec<usize>, graph: &Adjacency) -> Self {
        let mut order = Vec::new();
        let mut cost = vec![u32::MAX; graph.len()];
        let mut parent = vec![(0, 0); graph.len()];
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0u32, center)));
        cost[center] = 0;
        while let Some(Reverse((time, i))) = heap.pop() {
            if time > cost[i] {
                continue;
            }
            order.push(i);
            for &(other, e, seconds) in &graph[i] {
                let next = time.saturating_add(seconds);
                if next < cost[other] {
                    cost[other] = next;
                    parent[other] = (i, e);
                    heap.push(Reverse((next, other)));
                }
            }
        }
        Self {
            center,
            employers,
            cost,
            parent,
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
        let mut routes = Vec::new();
        for (_, ids) in groups {
            let centroid =
                ids.iter().map(|&i| city.lots[i].parcel.front).sum::<Vec2>() / ids.len() as f32;
            let center = ids
                .iter()
                .map(|&i| lots[i].unwrap().node)
                .min_by_key(|&i| roads.nodes[i].distance_squared(centroid) as u32)
                .unwrap();
            routes.push(Route::to(center, ids, &graph));
        }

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
            for &i in route.order.iter().rev() {
                if i == route.center {
                    continue;
                }
                let (j, e) = route.parent[i];
                flow[j] += flow[i];
                self.load[e] += flow[i];
            }
        }
        for (load, edge) in self.load.iter_mut().zip(&city.roads.edges) {
            *load /= travel(edge.kind).1;
        }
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
