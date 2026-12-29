//! Peak-hour flow runs down a travel-time gradient for each employment
//! district. Equal journeys can use parallel streets and there are no agents.
use crate::{
    city::{City, Service, Zone},
    land::HALF,
    road::{RoadKind, Roads},
    spatial::Buckets,
    transit::{Line, Lines, Path},
};
use glam::Vec2;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Access {
    pub node: usize,
    pub edge: usize,
    pub component: usize,
}

// Road IDs are bounded by the city's node and edge limits. Keep the
// many turns per employment district to 16 bytes on 64-bit systems.
#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Turn {
    from: u32,
    to: u32,
    edge: u32,
    share: f32,
}

impl Turn {
    fn indices(self) -> (usize, usize, usize) {
        (self.from as usize, self.to as usize, self.edge as usize)
    }
}

#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Visit {
    node: usize,
    time: u32,
    denominator: f32,
}

#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub(crate) struct Route {
    centers: Vec<usize>,
    employers: Vec<usize>,
    turns: Vec<Turn>,
    // Only reachable junctions need a travel-time denominator.
    order: Vec<Visit>,
    // When every node is reachable the two weighting passes can traverse
    // contiguous slices. Turns still follow the exact gradient order.
    by_node: Vec<f32>,
    jobs: f32,
}

pub struct Network {
    pub lots: Vec<Option<Access>>,
    pub sites: Vec<Option<Access>>,
    pub load: Vec<f32>,
    pub transit: Vec<f32>,
    pub lines: Lines,
    pub work: super::work::Labour,
    pub components: usize,
    pub road_bill: i64,
    streets: Arc<Streets>,
    routes: Vec<Route>,
    origins: Vec<f32>,
    weight: Vec<f32>,
    flow: Vec<f32>,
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

// The two runs are already sorted. Insert from the end so each existing
// entry moves at most once and the route's allocation can be reused.
fn merge<T: Copy, K: Ord>(base: &mut Vec<T>, extra: Vec<T>, key: impl Fn(&T) -> K) {
    let mut end = base.len();
    base.extend_from_slice(&extra);
    for (n, item) in extra.into_iter().enumerate().rev() {
        let k = key(&item);
        let i = base[..end].partition_point(|v| key(v) <= k);
        base.copy_within(i..end, i + n + 1);
        base[i + n] = item;
        end = i;
    }
}

impl Route {
    fn batch_size(nodes: usize, districts: usize) -> usize {
        if nodes * districts > 18_000 {
            districts.div_ceil(crate::jobs::pool().current_num_threads())
        } else {
            districts
        }
    }

    // Every solved district reaches at least its own hubs. Split only
    // actual misses among workers, keeping the district order intact.
    fn solve_pending(routes: &mut [Self], graph: &Adjacency) {
        let mut pending: Vec<_> = routes.iter_mut().filter(|r| r.order.is_empty()).collect();
        let solve = |batch: &mut [&mut Route]| {
            for r in batch {
                r.solve(graph);
            }
        };
        let batch_size = Self::batch_size(graph.len(), pending.len());
        if batch_size < pending.len() {
            use rayon::prelude::*;
            crate::jobs::pool().install(|| pending.par_chunks_mut(batch_size).for_each(solve));
        } else {
            solve(&mut pending);
        }
    }

    fn solve(&mut self, graph: &Adjacency) {
        let mut cost = vec![u32::MAX; graph.len()];
        let mut heap = BinaryHeap::new();
        for &center in &self.centers {
            if cost[center] > 0 {
                heap.push(Reverse((0u32, center)));
                cost[center] = 0;
            }
        }
        (self.order, self.turns) = Self::gradient(graph, &mut cost, heap, 0)
            .expect("a fresh gradient has no retained junctions");
    }

    fn gradient(
        graph: &Adjacency,
        cost: &mut [u32],
        mut heap: BinaryHeap<Reverse<(u32, usize)>>,
        retained: usize,
    ) -> Option<(Vec<Visit>, Vec<Turn>)> {
        let mut order = Vec::new();
        while let Some(Reverse((time, i))) = heap.pop() {
            if time > cost[i] {
                continue;
            }
            let minutes = time as f32 / 6000.;
            order.push(Visit {
                node: i,
                time,
                denominator: 1. + minutes * minutes * 0.55,
            });
            for &(other, _, seconds) in &graph[i] {
                // Even a slower alternative changes the split if it descends
                // from a retained junction. Re-solve that district in full.
                if other < retained && time < cost[other] {
                    return None;
                }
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
        for visit in order.iter().rev() {
            let from = visit.node;
            let start = turns.len();
            let mut total = 0.;
            for &(to, edge, time) in &graph[from] {
                if cost[to] >= cost[from] {
                    continue;
                }
                let extra = cost[to] + time - cost[from];
                let share = 1. / (1. + extra as f32 * 0.001).powi(2);
                turns.push(Turn {
                    from: from as u32,
                    to: to as u32,
                    edge: edge as u32,
                    share,
                });
                total += share;
            }
            for turn in &mut turns[start..] {
                turn.share /= total;
            }
        }
        Some((order, turns))
    }

    // Seed an appended street network from its existing junctions. If no
    // retained junction can turn into it, all prior costs and splits stand.
    fn extend(&mut self, graph: &Adjacency, retained: usize) -> bool {
        let mut cost = vec![u32::MAX; graph.len()];
        for visit in &self.order {
            cost[visit.node] = visit.time;
        }
        let mut heap = BinaryHeap::new();
        for (i, links) in graph.iter().enumerate().skip(retained) {
            for &(other, _, time) in links {
                if other < retained {
                    cost[i] = cost[i].min(cost[other].saturating_add(time));
                }
            }
            if cost[i] != u32::MAX {
                heap.push(Reverse((cost[i], i)));
            }
        }
        if heap.is_empty() {
            return true;
        }
        let Some((order, turns)) = Self::gradient(graph, &mut cost, heap, retained) else {
            return false;
        };
        // Preserve Dijkstra's tie order, including equal-time contributions
        // to a junction on the boundary, for bit-identical assignment.
        merge(&mut self.order, order, |v| (v.time, v.node));
        merge(&mut self.turns, turns, |t| {
            Reverse((cost[t.from as usize], t.from))
        });
        true
    }

    fn trim(&mut self, retained: usize) -> bool {
        // Any shortest path or alternative leaving the retained network
        // must take a downhill turn across the cut.
        if self
            .turns
            .iter()
            .any(|t| t.from < retained as u32 && t.to >= retained as u32)
        {
            return false;
        }
        self.order.retain(|v| v.node < retained);
        self.turns.retain(|t| t.from < retained as u32);
        true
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
            road_bill += e.kind.upkeep(distance);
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
            .filter(|&i| roads.edges[i].frontage());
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

mod trace;
pub(crate) use trace::Commutes;

fn vehicle_share(city: &City) -> f32 {
    if city.council.runs(crate::council::Act::CarSharing) {
        0.92
    } else {
        1.
    }
}

fn departing(people: u32, transit: f32) -> f32 {
    people as f32 * 0.36 * (1. - transit)
}

impl Network {
    pub(super) fn shares_streets(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.streets, &other.streets)
    }

    pub(crate) fn peak_capacity(kind: RoadKind) -> f32 {
        travel(kind).1
    }

    pub(crate) fn component(&self, node: usize) -> Option<usize> {
        let id = self.streets.component[node];
        (id != usize::MAX).then_some(id)
    }

    pub(crate) fn approaches(&self, node: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.streets.graph[node]
            .iter()
            .map(|&(to, edge, _)| (to, edge))
    }

    pub(crate) fn border_route(&self, centers: Vec<usize>) -> Route {
        let mut route = Route {
            centers,
            ..Default::default()
        };
        route.solve(&self.streets.graph);
        route
    }

    /// Both directions of trade count toward two-way peak load. Route from
    /// the local end so the ordinary travel-time splits also serve imports.
    pub(crate) fn freight(
        &mut self,
        city: &City,
        route: &Route,
        trips: impl Fn(&crate::city::Lot, usize) -> f32,
        load: &mut [f32],
    ) -> Option<usize> {
        let mut peak = 0.;
        let mut busiest = None;
        let mut add = |edge: usize, flow: f32| {
            let fraction = flow / travel(city.roads.edges[edge].kind).1;
            load[edge] += fraction;
            if fraction > peak {
                peak = fraction;
                busiest = Some(edge);
            }
        };
        for visit in &route.order {
            self.flow[visit.node] = 0.;
        }
        // A plot on the last half of a border road is assigned to the
        // gate itself. Fold those trips into the same edge before choosing
        // the peak, including when both ends of the road are destinations.
        let mut frontage = BTreeMap::<usize, f32>::new();
        for (lot, access) in city.lots.iter().zip(&self.lots) {
            let Some(a) = access else { continue };
            let flow = trips(lot, a.component);
            if flow > 0. {
                if route.centers.binary_search(&a.node).is_ok() {
                    *frontage.entry(a.edge).or_default() += flow;
                } else {
                    self.flow[a.node] += flow;
                }
            }
        }
        for turn in &route.turns {
            let (from, to, edge) = turn.indices();
            let n = self.flow[from] * turn.share;
            if n > 0. {
                self.flow[to] += n;
                add(edge, n + frontage.remove(&edge).unwrap_or_default());
            }
        }
        for (edge, flow) in frontage {
            add(edge, flow);
        }
        busiest
    }

    pub fn new(city: &City) -> Self {
        Self::plan(city, Arc::new(Streets::new(&city.roads)), None)
    }

    pub fn line_path(&self, city: &City, line: &Line) -> Result<Path, &'static str> {
        Path::plan(line, city, &self.sites, &self.streets.graph)
    }

    pub fn site_active(&self, i: usize) -> bool {
        self.active[i]
    }

    /// A street extension and its undo preserve all earlier indices. A
    /// crossing, upgrade or removal that changes an earlier edge needs a
    /// fresh graph and gradients, as does a link between old junctions.
    pub fn after_edit(&mut self, city: &City, old: &City) -> Self {
        let roads = &city.roads;
        if *roads == old.roads {
            return Self::plan(city, Arc::clone(&self.streets), Some((old, self)));
        }
        let (base, larger) = if roads.nodes.len() > old.roads.nodes.len() {
            (&old.roads, roads)
        } else {
            (roads, &old.roads)
        };
        let n = base.nodes.len();
        if !larger.nodes.starts_with(&base.nodes) || !larger.edges.starts_with(&base.edges) {
            return Self::new(city);
        }
        let added = &larger.edges[base.edges.len()..];
        if added.iter().any(|e| e.a < n && e.b < n) {
            return Self::new(city);
        }
        let streets = Arc::new(Streets::new(roads));
        // Completely detached streets cannot affect any retained hub.
        if added.iter().any(|e| e.a < n || e.b < n) {
            let nodes = roads.nodes.len();
            let districts = self.routes.len();
            if nodes == n {
                self.routes.retain_mut(|r| r.trim(n));
            } else if (nodes - n) * districts > nodes * Route::batch_size(nodes, districts) {
                // For a large expansion the serial extension would visit
                // more junctions than one worker in a full parallel solve.
                self.routes.clear();
            } else {
                self.routes.retain_mut(|r| r.extend(&streets.graph, n));
            }
        }
        Self::plan(city, streets, Some((old, self)))
    }

    fn plan(city: &City, streets: Arc<Streets>, mut cache: Option<(&City, &mut Self)>) -> Self {
        let roads = &city.roads;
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
                    if Arc::ptr_eq(&streets, &net.streets) {
                        return net.lots[i];
                    }
                    // With identical edge prefixes, equal bucket lengths
                    // imply identical candidates in the same tie order.
                    if streets.index.at(front).len() == net.streets.index.at(front).len() {
                        return net.lots[i].map(|link| Access {
                            component: streets.component[link.node],
                            ..link
                        });
                    }
                }
                streets.access(roads, front)
            })
            .collect();
        let sites: Vec<_> = city
            .sites
            .iter()
            .map(|s| streets.access(roads, s.parcel.front))
            .collect();
        let mut previous = cache
            .as_mut()
            .map_or_else(Vec::new, |(_, net)| std::mem::take(&mut net.routes));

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
        let mut routes = Vec::with_capacity(groups.len());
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
            let mut route = if let Some(i) = previous.iter().position(|r| r.centers == centers) {
                previous.swap_remove(i)
            } else {
                Route {
                    centers,
                    ..Route::default()
                }
            };
            // Even unchanged hubs can have different employers after a
            // zoning change or a swap-remove by the bulldozer.
            route.employers = ids;
            route.jobs = 0.;
            routes.push(route);
        }
        Route::solve_pending(&mut routes, graph);
        // Never retain a map-sized table per district on disconnected roads.
        // Reused gradients retain the same denominators. Extending or
        // trimming a route changes the node count and rebuilds its index.
        for route in &mut routes {
            if route.order.len() != graph.len() {
                route.by_node = Vec::new();
            } else if route.by_node.len() != graph.len() {
                route.by_node.resize(graph.len(), 0.);
                for visit in &route.order {
                    route.by_node[visit.node] = visit.denominator;
                }
            }
        }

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
            lines: Lines::default(),
            work: Default::default(),
            lots,
            sites,
            components,
            routes,
            origins: vec![0.; graph.len()],
            weight: vec![0.; graph.len()],
            flow: vec![0.; graph.len()],
            active,
            local_transit,
            load: vec![0.; roads.edges.len()],
            road_bill: streets.road_bill,
            streets,
        };
        // Transit depends on stop and lot positions and which components
        // they serve. An extension need not change any of those inputs.
        if let Some((old, net)) = &mut cache
            && components == net.components
            && city.transit_lines == old.transit_lines
            && (city.transit_lines.is_empty() || Arc::ptr_eq(&network.streets, &net.streets))
            && city.sites == old.sites
            && network.sites == net.sites
            && network.lots == net.lots
            && city
                .lots
                .iter()
                .zip(&old.lots)
                .all(|(l, r)| l.parcel.pos == r.parcel.pos)
        {
            network.active.copy_from_slice(&net.active);
            network.transit.copy_from_slice(&net.transit);
            network.local_transit.copy_from_slice(&net.local_transit);
            network.lines = std::mem::take(&mut net.lines);
        } else {
            let previous = cache
                .filter(|(old, net)| {
                    Arc::ptr_eq(&network.streets, &net.streets) && old.sites == city.sites
                })
                .map(|(old, net)| (old.transit_lines.as_slice(), &net.lines));
            network.schedule(city, previous);
        }
        network
    }

    // A timetable edit cannot change access, road costs or job gradients.
    pub(super) fn change_lines(&mut self, city: &City, old: &[Line]) {
        let previous = std::mem::take(&mut self.lines);
        self.transit.fill(0.);
        self.local_transit.fill(0.);
        for (active, site) in self.active.iter_mut().zip(&city.sites) {
            if site.kind.transit() {
                *active = false;
            }
        }
        self.schedule(city, Some((old, &previous)));
    }

    fn schedule(&mut self, city: &City, previous: Option<(&[Line], &Lines)>) {
        if !city.transit_lines.is_empty() {
            self.lines = Lines::new(city, self, previous);
        }
        self.add_transit(city, Service::Bus, 0.34);
        self.add_transit(city, Service::Metro, 0.57);
        if !city.transit_lines.is_empty() {
            self.lines.cover(
                city,
                &self.lots,
                &self.sites,
                &mut self.active,
                &mut self.local_transit,
                &self.transit,
            );
        }
    }

    fn add_transit(&mut self, city: &City, transport: Service, share: f32) {
        let mut counts = vec![0; self.components];
        for (i, (site, link)) in city.sites.iter().zip(&self.sites).enumerate() {
            if site.kind == transport
                && !self.lines.claimed(i)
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
            if site.kind != transport || self.lines.claimed(i) {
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
        if !self.lines.runs.is_empty() {
            self.lines
                .assign(city, &self.lots, &mut self.transit, &mut self.load);
        }
        self.origins.fill(0.);
        self.weight.fill(0.);
        self.work.begin(self.components, self.origins.len());
        for (i, lot) in city.lots.iter().enumerate() {
            let Some(link) = self.lots[i] else {
                continue;
            };
            let trips = lot.occupied as f32;
            let area = &mut self.work.areas[link.component];
            if lot.zone == Zone::Housing {
                area.residents += lot.occupied;
                self.origins[link.node] += departing(lot.occupied, self.transit[i]);
                self.load[link.edge] += trips * 0.12 * (1. - self.transit[i]);
            } else {
                area.jobs += lot.occupied;
                self.load[link.edge] += trips
                    * if lot.zone == Zone::Industry {
                        0.56
                    } else {
                        0.23
                    };
            }
        }

        self.work.balance();
        for route in &mut self.routes {
            let jobs: u32 = route.employers.iter().map(|&i| city.lots[i].occupied).sum();
            route.jobs = jobs as f32;
            if jobs == 0 {
                continue;
            }
            // Visits are in ascending hundredths of a second, including
            // after incremental street extension. Never walk the far tail.
            for v in route.order.iter().take_while(|v| v.time <= 5 * 6000) {
                self.work.nearby[v.node] += jobs;
            }
            if route.by_node.is_empty() {
                for visit in &route.order {
                    self.weight[visit.node] += route.jobs / visit.denominator;
                }
            } else {
                for (sum, &denominator) in self.weight.iter_mut().zip(&route.by_node) {
                    *sum += route.jobs / denominator;
                }
            }
        }
        for route in &self.routes {
            if route.jobs == 0. {
                continue;
            }
            // This positive job count contributed to every reachable
            // junction above. A floor here loses trips on long journeys.
            if route.by_node.is_empty() {
                for visit in &route.order {
                    let n = visit.node;
                    self.flow[n] =
                        self.origins[n] * (route.jobs / visit.denominator) / self.weight[n];
                }
            } else {
                for (((flow, &trips), &denominator), &sum) in self
                    .flow
                    .iter_mut()
                    .zip(&self.origins)
                    .zip(&route.by_node)
                    .zip(&self.weight)
                {
                    *flow = trips * (route.jobs / denominator) / sum;
                }
            }
            for turn in &route.turns {
                let (from, to, edge) = turn.indices();
                let trips = self.flow[from] * turn.share;
                self.flow[to] += trips;
                self.load[edge] += trips;
            }
        }
        // Visitors arrive at the attraction's access road. Bus or metro
        // coverage absorbs part of the trips, as it does for commuters.
        for (site, access) in city.sites.iter().zip(&self.sites) {
            if site.kind.visitors() > 0
                && let Some(link) = access
            {
                let rail = city.sites.iter().enumerate().any(|(i, other)| {
                    other.kind.transit()
                        && self.active[i]
                        && self.sites[i].is_some_and(|a| a.component == link.component)
                        && other.parcel.pos.distance_squared(site.parcel.pos)
                            < other.kind.radius().powi(2)
                });
                self.load[link.edge] +=
                    city.council.visitors(site.kind) as f32 * if rail { 0.075 } else { 0.16 };
            }
        }
        let share = vehicle_share(city);
        for (load, edge) in self.load.iter_mut().zip(&city.roads.edges) {
            *load = *load * share / travel(edge.kind).1;
        }
    }

    /// The connected road network which a new frontage would join.
    pub fn component_at(&self, roads: &Roads, front: Vec2) -> Option<usize> {
        self.streets.access(roads, front).map(|a| a.component)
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
mod edit_tests;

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
        let mut route = Route {
            centers: vec![3, 5],
            ..Route::default()
        };
        route.solve(&graph);
        let mut flow = [100., 0., 0., 0., 0., 0., 0.];
        let mut load = [0.; 6];
        let mut rank = [usize::MAX; 7];
        for (n, visit) in route.order.iter().enumerate() {
            rank[visit.node] = n;
        }
        for t in &route.turns {
            let (from, to, edge) = t.indices();
            assert!(rank[from] > rank[to]);
            let n = flow[from] * t.share;
            load[edge] += n;
            flow[to] += n;
        }
        assert!((flow[3] + flow[5] - 100.).abs() < 0.0001);
        assert_eq!(load[0], load[1]);
        assert_eq!(load[0], load[2]);
        assert!(load[4] > 0. && load[4] < load[1]);
        assert_eq!(load[4], load[5]);
        assert_eq!(rank[6], usize::MAX);
    }
}
