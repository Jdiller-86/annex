//! Visual traffic is sampled from continuous streams on connected roads.
//! No simulated residents, vehicle entities, or per-frame route searches.
mod sidewalk;
use crate::{
    camera::View,
    city::{City, Service},
    construction::{rgb, sections},
    land::{Land, hash, pair, random, world},
    mesh::{Batches, Instance, Shape},
    road::RoadKind,
    simulation::Simulation,
};
use glam::{Vec2, vec3};
use sidewalk::Sidewalk;
use std::f32::consts::FRAC_PI_2;

#[derive(Default)]
pub struct Traffic {
    lines: Vec<Line>,
    activity: Vec<f32>,
    pub clock: f32,
}
struct Line {
    kind: RoadKind,
    key: u32,
    bus: bool,
    segments: Vec<Segment>,
    length: f32,
    flow: f32,
    advance: f32,
}

// Each band between signals gets an analytic repeating platoon. Both the
// movement envelope and the visible lenses use the same 20-second cycle.
#[derive(Clone, Copy, Default)]
struct Block {
    start: f32,
    len: f32,
    ordinal: i32,
    vertical: bool,
    widths: [f32; 2],
}
impl Block {
    fn travel(&self, sign: f32, slot: i32, clock: f32, seed: u32) -> (f32, u32) {
        let phase = if self.vertical { 10. } else { 0. };
        let start = 1.88 + random(seed) * 0.38 + slot as f32 * 1.065;
        let t = clock + phase - start;
        let cycle = (t * 0.05).floor() as i32;
        let local = t.rem_euclid(20.);
        let speed = (self.len / 14.).clamp(12.6, 21.);
        let setback = self.widths[usize::from(sign > 0.)] * 0.5 + 10.55 + 8.94 * slot as f32;
        let stop = self.len - setback;
        let at = (local * speed)
            .min(stop)
            .max(self.len - (20. - local) * speed);
        let key = hash(seed ^ pair(slot, (cycle - self.ordinal * sign as i32).rem_euclid(64)));
        (self.start + if sign > 0. { at } else { self.len - at }, key)
    }
}
struct Segment {
    node: usize,
    band: Block,
    edge: usize,
    base: f32,
    a: Vec2,
    u: Vec2,
    length: f32,
    deck: Vec<[f32; 2]>,
    walk: Option<Sidewalk>,
}
impl Segment {
    fn elevation(&self, local: f32) -> (f32, f32) {
        let step = self.length / self.deck.len() as f32;
        let section = ((local / step) as usize).min(self.deck.len() - 1);
        let [y, slope] = self.deck[section];
        (y + slope * (local - (section as f32 + 0.5) * step), slope)
    }
}

impl Traffic {
    pub fn new(city: &City, land: &Land, sim: &Simulation) -> Self {
        let roads = &city.roads;
        let mut adjacency = vec![Vec::new(); roads.nodes.len()];
        for (i, e) in roads.edges.iter().enumerate() {
            adjacency[e.a].push((e.b, i));
            adjacency[e.b].push((e.a, i));
        }
        // Pair the straightest compatible approaches through each junction,
        // including bent streets made of short chords. Unmatched arms are ends.
        let mut links = vec![[None; 2]; roads.edges.len()];
        let end = |edge: usize, node: usize| usize::from(roads.edges[edge].b == node);
        for (node, adj) in adjacency.iter().enumerate() {
            let mut pairs = Vec::new();
            for (i, &(a, e)) in adj.iter().enumerate() {
                let u = (roads.nodes[node] - roads.nodes[a]).normalize();
                for &(b, f) in &adj[i + 1..] {
                    if roads.edges[e].kind != roads.edges[f].kind {
                        continue;
                    }
                    let dot = u.dot((roads.nodes[b] - roads.nodes[node]).normalize());
                    if dot > 0.7 {
                        pairs.push((dot, e, f));
                    }
                }
            }
            pairs.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
            for (_, a, b) in pairs {
                let (x, y) = (end(a, node), end(b, node));
                if links[a][x].is_none() && links[b][y].is_none() {
                    links[a][x] = Some(b);
                    links[b][y] = Some(a);
                }
            }
        }
        let widths: Vec<_> = adjacency
            .iter()
            .map(|entries| {
                entries
                    .iter()
                    .map(|&(_, e)| roads.edges[e].kind.width())
                    .fold(0., f32::max)
            })
            .collect();
        let mut stops = vec![0; sim.network.components];
        for (site, access) in city.sites.iter().zip(&sim.network.sites) {
            if site.kind == Service::Bus
                && let Some(link) = access
            {
                stops[link.component] += 1;
            }
        }
        let mut bus = vec![false; roads.edges.len()];
        for (site, access) in city.sites.iter().zip(&sim.network.sites) {
            if site.kind == Service::Bus
                && let Some(link) = access
                && stops[link.component] >= 2
            {
                bus[link.edge] = true;
            }
        }
        let mut seen = vec![false; roads.edges.len()];
        let mut lines = Vec::new();
        for cyclic in [false, true] {
            for (start, edge) in roads.edges.iter().enumerate() {
                if seen[start] || (!cyclic && links[start].iter().all(Option::is_some)) {
                    continue;
                }
                let mut from = if links[start][0].is_none() {
                    edge.a
                } else {
                    edge.b
                };
                let mut id = start;
                let origin = roads.nodes[from];
                let key =
                    hash(pair(origin.x.round() as i32, origin.y.round() as i32) ^ start as u32);
                let mut line = Line {
                    kind: edge.kind,
                    key,
                    bus: false,
                    segments: Vec::new(),
                    length: 0.,
                    flow: 0.,
                    advance: random(key) * 100.,
                };
                let mut start_of_block = 0;
                let mut ordinal = 0;
                let mut first = from;
                while !seen[id] {
                    seen[id] = true;
                    let e = roads.edges[id];
                    let to = if e.a == from { e.b } else { e.a };
                    let (a, b) = (roads.nodes[from], roads.nodes[to]);
                    let length = a.distance(b);
                    let u = (b - a) / length;
                    let mut deck = Vec::new();
                    let mut span = false;
                    sections(land, a, b, e.kind.width(), |p, bridge, _| {
                        span |= bridge;
                        deck.push([p.origin[1] + p.scale[1], p.color[3]]);
                    });
                    if !deck.is_empty() {
                        line.segments.push(Segment {
                            node: to,
                            band: Block::default(),
                            edge: id,
                            base: line.length,
                            a,
                            u,
                            length,
                            deck,
                            walk: if span {
                                None
                            } else {
                                Sidewalk::new(
                                    e.kind,
                                    [widths[from], widths[to]],
                                    length,
                                    hash(key ^ id as u32),
                                )
                            },
                        });
                        line.length += length;
                        line.bus |= bus[id];
                    }
                    if let Some(next) = links[id][end(id, to)] {
                        id = next;
                        from = to;
                    } else {
                        break;
                    }
                }
                for j in 0..line.segments.len() {
                    let last = &line.segments[j];
                    let to = last.node;
                    if adjacency[to].len() < 3 && j + 1 < line.segments.len() {
                        continue;
                    }
                    let start = line.segments[start_of_block].base;
                    let len = last.base + last.length - start;
                    if (adjacency[to].len() >= 3 || adjacency[first].len() >= 3)
                        && (41.0..=285.0).contains(&len)
                    {
                        let u = roads.nodes[to] - roads.nodes[first];
                        let band = Block {
                            start,
                            len,
                            ordinal,
                            vertical: u.y.abs() > u.x.abs(),
                            widths: [widths[first], widths[to]],
                        };
                        for s in &mut line.segments[start_of_block..=j] {
                            s.band = band;
                        }
                    }
                    first = to;
                    ordinal += 1;
                    start_of_block = j + 1;
                }
                if line.length > 21. {
                    lines.push(line);
                }
            }
        }
        let mut traffic = Self {
            lines,
            activity: vec![0.; roads.edges.len()],
            clock: 6. + (city.tick % 12800) as f32 * 0.1,
        };
        traffic.refresh(city, sim);
        traffic
    }
    pub fn refresh(&mut self, city: &City, sim: &Simulation) {
        self.activity.fill(0.);
        for (lot, link) in city.lots.iter().zip(&sim.network.lots) {
            if let Some(access) = link {
                let intensity = match lot.zone {
                    crate::city::Zone::Commerce => 1.0,
                    crate::city::Zone::Housing => 0.22,
                    _ => 0.1,
                };
                self.activity[access.edge] += lot.occupied as f32 * intensity;
            }
        }
        for l in &mut self.lines {
            let load = l
                .segments
                .iter()
                .map(|s| sim.network.load[s.edge].min(2.) * s.length)
                .sum::<f32>()
                / l.length;
            l.flow = if load > 0.001 {
                (load.sqrt() * 0.92 + 0.08).min(1.32)
            } else {
                0.
            };
        }
    }
    pub fn animate(&mut self, dt: f32) {
        self.clock = (self.clock + dt).rem_euclid(1280.);
        for l in &mut self.lines {
            let cruise = match l.kind {
                RoadKind::Street => 10.4,
                RoadKind::Avenue => 15.1,
                RoadKind::Highway => 26.,
            };
            let speed = cruise / (1. + 2.5 * l.flow.powi(4));
            l.advance = (l.advance + speed * dt).rem_euclid(12. * 16384.);
        }
    }
    pub fn draw(&self, v: &View, out: &mut Batches) {
        if v.eye.y > 1700. {
            return;
        }
        for l in &self.lines {
            let (lanes, lane_width) = match l.kind {
                RoadKind::Street => (1, 3.43),
                RoadKind::Avenue => (2, 3.7),
                RoadKind::Highway => (3, 3.94),
            };
            for s in &l.segments {
                let mid = world(s.a + s.u * (s.length * 0.5), s.deck[s.deck.len() / 2][0]);
                let radius = 18. + s.length * 0.52;
                if v.eye.distance_squared(mid) > (1570. + radius).powi(2) || !v.visible(mid, radius)
                {
                    continue;
                }
                if let Some(walk) = &s.walk
                    && v.eye.distance_squared(mid) < (225. + radius).powi(2)
                {
                    walk.draw(s, self.clock, self.activity[s.edge], v, out);
                }
                if l.flow == 0. {
                    continue;
                }
                for lane in 0..lanes * 2 {
                    let sign = if lane % 2 == 0 { 1. } else { -1. };
                    let offset = sign * (0.5 + (lane / 2) as f32) * lane_width;
                    let seed = hash(l.key ^ ((lane + 1) * 3137));
                    let shift = l.advance * sign + random(seed) * 67.;
                    let controlled = s.band.len > 0.;
                    let (start, finish) = if controlled {
                        let demand = (1. + l.flow * 4.9).round() as i32;
                        let room = ((s.band.len - 40.) / 8.94).floor() as i32 + 1;
                        (0, demand.min(room).min(6))
                    } else {
                        (
                            ((s.base - shift) / 12.).ceil() as i32,
                            ((s.base + s.length - shift) / 12.).ceil() as i32,
                        )
                    };
                    for index in start..finish {
                        let (at, key) = if controlled {
                            s.band.travel(sign, index, self.clock, seed)
                        } else {
                            (
                                index as f32 * 12. + shift,
                                hash(seed ^ (index as u32 & 16383)),
                            )
                        };
                        if at < s.base || at >= s.base + s.length {
                            continue;
                        }
                        let coach = l.bus
                            && lane / 2 == lanes - 1
                            && if controlled {
                                index == 0 && key.is_multiple_of(3)
                            } else {
                                index.rem_euclid(28) == 0
                            };
                        if !controlled && !coach && random(key) > l.flow * 0.73 {
                            continue;
                        }
                        let local = at - s.base;
                        let (height, slope) = s.elevation(local);
                        let pos = world(s.a + s.u * local + s.u.perp() * offset, height + 0.052);
                        if !v.visible(pos, 7.) || v.eye.distance_squared(pos) > 1550. * 1550. {
                            continue;
                        }
                        let yaw = s.u.to_angle() + FRAC_PI_2 * sign;
                        let (shape, extent) = if coach {
                            (Shape::Coach, vec3(2.47, 3.17, 10.4))
                        } else {
                            Shape::car(random(key ^ 0x99ef), random(key ^ 11))
                        };
                        let mut vehicle = if coach {
                            Instance::new(
                                pos,
                                extent,
                                yaw,
                                14.1,
                                rgb([48, 163, 146]),
                                -sign * slope,
                            )
                        } else {
                            const PAINT: [[u8; 3]; 12] = [
                                [231, 234, 235],
                                [181, 187, 196],
                                [44, 60, 79],
                                [180, 46, 30],
                                [59, 71, 85],
                                [238, 235, 224],
                                [148, 158, 173],
                                [44, 48, 47],
                                [32, 92, 112],
                                [215, 153, 66],
                                [137, 36, 40],
                                [69, 91, 84],
                            ];
                            Instance::new(
                                pos,
                                extent,
                                yaw,
                                14.05,
                                rgb(if shape == Shape::Delivery && key.is_multiple_of(2) {
                                    [222, 225, 219]
                                } else {
                                    PAINT[key as usize % PAINT.len()]
                                }),
                                -sign * slope,
                            )
                        };
                        vehicle.lod_end = 1550.;
                        out.add(shape, vehicle);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Camera;
    #[test]
    fn streams_follow_roads_and_pause_with_the_clock() {
        let land = Land::generate(1764);
        let city = crate::play::starter(&land).unwrap();
        let sim = Simulation::new(&city, &land);
        let mut traffic = Traffic::new(&city, &land, &sim);
        let view = Camera::default().view(&land, [1600, 900]);
        let mut b = Batches::default();
        assert!(traffic.lines.iter().any(|l| l.bus && l.length > 500.));
        let positions = |t: &Traffic, b: &mut Batches| {
            b.clear();
            t.draw(&view, b);
            Shape::VEHICLES
                .iter()
                .flat_map(|&s| &b.groups[s as usize])
                .map(|c| c.origin)
                .collect::<Vec<_>>()
        };
        let first = positions(&traffic, &mut b);
        assert!(first.len() > 10);
        traffic.animate(0.);
        assert_eq!(positions(&traffic, &mut b), first);
        traffic.animate(0.2);
        assert_ne!(positions(&traffic, &mut b), first);
        for p in first {
            let q = glam::vec2(p[0], p[2]);
            assert!(city.roads.closest(q, 12.).is_some());
            assert!((p[1] - crate::road::grade(&land, q)).abs() < 0.6);
        }
    }
}

#[cfg(test)]
mod signal_tests {
    use super::*;
    #[test]
    fn crossing_streams_have_clearance_for_an_entire_signal_cycle() {
        let u = Block {
            len: 128.,
            widths: [18.; 2],
            ..Block::default()
        };
        let v = Block {
            vertical: true,
            len: 96.,
            ..u
        };
        for step in 0..2000 {
            let clock = step as f32 * 0.01;
            let mut moving = [false; 2];
            for (axis, band) in [u, v].iter().enumerate() {
                for sign in [-1., 1.] {
                    for lane in 0..4 {
                        let mut locations = Vec::new();
                        for i in 0..6 {
                            let (pos, _) = band.travel(sign, i, clock, lane);
                            assert!((0.0..=band.len).contains(&pos));
                            if pos.min(band.len - pos) < 14.4 {
                                moving[axis] = true;
                            }
                            locations.push(pos);
                        }
                        locations.sort_by(f32::total_cmp);
                        assert!(locations.windows(2).all(|w| w[1] - w[0] > 8.1));
                    }
                }
            }
            assert!(!moving[0] || !moving[1], "conflict at {clock}");
        }
    }
}
