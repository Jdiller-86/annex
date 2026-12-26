//! Peak-hour flow runs down a travel-time gradient for each employment
//! district. Equal journeys can use parallel streets and there are no agents.
use crate::{
    city::{City, Service, Zone},
    land::HALF,
    road::{RoadKind, Roads},
    spatial::Buckets,
};
use glam::Vec2;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
    sync::Arc,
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
    turns: Vec<Turn>,
    // Only reachable junctions need a travel-time denominator. Do not retain
    // a map-sized cost table per district on disconnected road networks.
    order: Vec<(usize, f32)>,
    jobs: f32,
}

#[derive(Clone, Copy, Default)]
struct Junction {
    origins: f32,
    weight: f32,
    flow: f32,
}

pub struct Network {
    pub lots: Vec<Option<Access>>,
    pub sites: Vec<Option<Access>>,
    pub load: Vec<f32>,
    pub transit: Vec<f32>,
    pub components: usize,
    pub road_bill: i64,
    streets: Arc<Streets>,
    routes: Vec<Route>,
    junctions: Vec<Junction>,
    active: Vec<bool>,
    local_transit: Vec<f32>,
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

// Reuse road-only analysis across zoning, bulldozing lots and placing
// facilities. The old and new network coexist while Fields compares them.
struct Streets {
    graph: Adjacency,
    component: Vec<usize>,
    components: usize,
    index: Buckets<usize>,
    road_bill: i64,
}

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
            let minutes = time as f32 / 6000.;
            order.push((i, 1. + minutes * minutes * 0.55));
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
        for &(from, _) in order.iter().rev() {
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
            turns,
            order,
            jobs: 0.,
        }
    }
}

impl Streets {
    fn new(roads: &Roads) -> Self {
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
        Self {
            graph,
            component,
            components,
            index: roads.index(1.01),
            road_bill: road_bill.round() as i64,
        }
    }

    fn access(&self, roads: &Roads, front: Vec2) -> Option<Access> {
        // A highway may meet a street at a lot's driveway. It carries
        // through traffic, but cannot provide direct frontage itself.
        let frontages = self
            .index
            .at(front)
            .iter()
            .copied()
            .filter(|&i| roads.edges[i].kind != RoadKind::Highway);
        let (edge, p) = roads.closest_in(front, 1., frontages)?;
        let e = roads.edges[edge];
        let node = if p.distance_squared(roads.nodes[e.a]) < p.distance_squared(roads.nodes[e.b]) {
            e.a
        } else {
            e.b
        };
        Some(Access {
            node,
            edge,
            component: self.component[node],
        })
    }
}

impl Network {
    pub fn new(city: &City) -> Self {
        Self::plan(city, None)
    }

    /// Road indices, junctions, costs and connectivity must all match for a
    /// saved gradient to remain valid. Parcel indices can change on bulldoze,
    /// so the employer list is always replaced, even for a cache hit.
    pub fn after_edit(&mut self, city: &City, old: &City) -> Self {
        Self::plan(city, (city.roads == old.roads).then_some((old, self)))
    }

    fn plan(city: &City, cache: Option<(&City, &mut Self)>) -> Self {
        let roads = &city.roads;
        let streets = cache.as_ref().map_or_else(
            || Arc::new(Streets::new(roads)),
            |(_, net)| Arc::clone(&net.streets),
        );
        let graph = &streets.graph;
        let components = streets.components;
        let lots: Vec<_> = city
            .lots
            .iter()
            .enumerate()
            .map(|(i, lot)| {
                let front = lot.parcel.front;
                if let Some((old, net)) = &cache
                    && old.lots.get(i).is_some_and(|l| l.parcel.front == front)
                {
                    return net.lots[i];
                }
                streets.access(roads, front)
            })
            .collect();
        let sites: Vec<_> = city
            .sites
            .iter()
            .map(|s| streets.access(roads, s.parcel.front))
            .collect();
        let mut previous = cache.map_or_else(Vec::new, |(_, net)| std::mem::take(&mut net.routes));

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
                        Route::to(centers, ids, graph)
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
                        Route::to(centers, ids, graph)
                    }
                })
                .collect()
        };

        let active = city
            .sites
            .iter()
            .zip(&sites)
            .map(|(s, link)| link.is_some() && !s.kind.transit())
            .collect();
        // On a single network the transit field is already correct for
        // every connected lot. Split networks need a component-local sample.
        let local_transit = if components > 1 {
            vec![0f32; lots.len()]
        } else {
            Vec::new()
        };
        let mut network = Self {
            transit: vec![0.; lots.len()],
            lots,
            sites,
            components,
            routes,
            junctions: vec![Junction::default(); graph.len()],
            active,
            local_transit,
            load: vec![0.; roads.edges.len()],
            road_bill: streets.road_bill,
            streets,
        };
        network.add_transit(city, Service::Bus, 0.34);
        network.add_transit(city, Service::Metro, 0.57);
        network
    }

    fn add_transit(&mut self, city: &City, transport: Service, share: f32) {
        let mut counts = vec![0; self.components];
        for (site, link) in city.sites.iter().zip(&self.sites) {
            if site.kind == transport
                && let Some(link) = link
            {
                counts[link.component] += 1;
            }
        }
        if counts.iter().all(|&n| n < 2) {
            return;
        }
        let mut stops = Buckets::new();
        let radius = transport.radius();
        for (i, (site, link)) in city.sites.iter().zip(&self.sites).enumerate() {
            if site.kind != transport {
                continue;
            }
            let Some(link) = link else { continue };
            if counts[link.component] >= 2 {
                self.active[i] = true;
                let p = site.parcel.pos;
                stops.insert(p - radius, p + radius, (link.component, p));
            }
        }
        let nearest = |p: Vec2, component| {
            stops
                .at(p)
                .iter()
                .filter(|&&(c, _)| c == component)
                .map(|&(_, q)| p.distance_squared(q))
                .fold(f32::INFINITY, f32::min)
        };
        for (k, link) in self.lots.iter().enumerate() {
            let Some(link) = link else {
                continue;
            };
            if counts[link.component] < 2 {
                continue;
            }
            let p = city.lots[k].parcel.pos;
            let coverage = (1. - nearest(p, link.component).sqrt() / radius).clamp(0., 1.);
            self.transit[k] = 1. - (1. - self.transit[k]) * (1. - coverage * share);
            if let Some(value) = self.local_transit.get_mut(k) {
                use super::fields::{center, index, strength};
                let d2 = nearest(center(index(p)), link.component);
                *value = value.max(strength(1. - d2 * (1. / (radius * radius))));
            }
        }
    }

    pub(super) fn active_sites<'a>(
        &'a self,
        city: &'a City,
    ) -> impl Iterator<Item = (Service, Vec2)> + 'a {
        city.sites
            .iter()
            .zip(&self.active)
            .filter_map(|(site, &active)| active.then_some((site.kind, site.parcel.pos)))
    }

    pub(super) fn transit_value(&self, i: usize, citywide: f32) -> f32 {
        if self.lots[i].is_none() {
            return 0.;
        }
        self.local_transit.get(i).copied().unwrap_or(citywide)
    }

    pub fn assign(&mut self, city: &City) {
        self.load.fill(0.);
        let junctions = &mut self.junctions;
        junctions.fill(Junction::default());
        for (i, lot) in city.lots.iter().enumerate() {
            let Some(link) = self.lots[i] else {
                continue;
            };
            let trips = lot.occupied as f32;
            if lot.zone == Zone::Housing {
                junctions[link.node].origins += trips * 0.36 * (1. - self.transit[i]);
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

        for route in &mut self.routes {
            route.jobs = route
                .employers
                .iter()
                .map(|&i| city.lots[i].occupied as f32)
                .sum();
            if route.jobs == 0. {
                continue;
            }
            for &(i, denominator) in &route.order {
                junctions[i].weight += route.jobs / denominator;
            }
        }
        for route in &self.routes {
            if route.jobs == 0. {
                continue;
            }
            for &(i, denominator) in &route.order {
                let node = &mut junctions[i];
                // This positive job count contributed to every reachable
                // junction above. A floor here loses trips on long journeys.
                node.flow = node.origins * (route.jobs / denominator) / node.weight;
            }
            for turn in &route.turns {
                let trips = junctions[turn.from].flow * turn.share;
                junctions[turn.to].flow += trips;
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
    fn same_hubs_reuse_gradients_but_a_speed_change_reroutes_trips() {
        use crate::city::{Lot, Parcel};
        use glam::vec2;
        let mut city = City::empty(1764);
        let [a, b, c, d] = [Vec2::ZERO, vec2(160., 0.), vec2(0., 160.), vec2(160., 160.)];
        city.roads
            .build(&[[a, b], [b, d], [a, c], [c, d]], RoadKind::Street);
        for (front, zone) in [(b, Zone::Housing), (a, Zone::Housing), (d, Zone::Commerce)] {
            let parcel = Parcel {
                front,
                pos: front + Vec2::Y * 20.,
                size: vec2(30., 28.),
                yaw: 0.,
            };
            let mut lot = Lot::new(parcel, zone, 3, city.seed);
            lot.stage = 3;
            lot.occupied = 60;
            city.lots.push(lot);
        }
        let mut net = Network::new(&city);
        let streets = Arc::clone(&net.streets);
        let gradient = net.routes[0].turns.as_ptr();
        let old = city.clone();
        city.lots.swap_remove(0);
        net = net.after_edit(&city, &old);
        assert!(Arc::ptr_eq(&streets, &net.streets));
        assert_eq!(net.routes[0].turns.as_ptr(), gradient);
        assert_eq!(net.routes[0].employers, [0]);
        net.assign(&city);
        assert_eq!(net.load[0], net.load[1]);

        // Change only a speed and capacity, keeping all edge and hub IDs.
        let old = city.clone();
        city.roads.edges[0].kind = RoadKind::Avenue;
        let mut faster = net.after_edit(&city, &old);
        assert!(!Arc::ptr_eq(&streets, &faster.streets));
        faster.assign(&city);
        let mut fresh = Network::new(&city);
        fresh.assign(&city);
        assert_eq!(faster.load, fresh.load);
        assert!(faster.load[1] > net.load[1]);
    }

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
        let mut rank = [usize::MAX; 7];
        for (n, &(node, _)) in route.order.iter().enumerate() {
            rank[node] = n;
        }
        for t in &route.turns {
            assert!(rank[t.from] > rank[t.to]);
            let n = flow[t.from] * t.share;
            load[t.edge] += n;
            flow[t.to] += n;
        }
        assert!((flow[3] + flow[5] - 100.).abs() < 0.0001);
        assert_eq!(load[0], load[1]);
        assert_eq!(load[0], load[2]);
        assert!(load[4] > 0. && load[4] < load[1]);
        assert_eq!(load[4], load[5]);
        assert_eq!(rank[6], usize::MAX);
    }
}
