//! Visual traffic is sampled from continuous streams on connected roads.
//! No simulated residents, vehicle entities, or per-frame route searches.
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
use std::f32::consts::FRAC_PI_2;

#[derive(Default)]
pub struct Traffic {
    lines: Vec<Line>,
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

struct Segment {
    edge: usize,
    base: f32,
    a: Vec2,
    u: Vec2,
    length: f32,
    deck: Vec<[f32; 2]>,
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
                while !seen[id] {
                    seen[id] = true;
                    let e = roads.edges[id];
                    let to = if e.a == from { e.b } else { e.a };
                    let (a, b) = (roads.nodes[from], roads.nodes[to]);
                    let length = a.distance(b);
                    let u = (b - a) / length;
                    let mut deck = Vec::new();
                    sections(land, a, b, e.kind.width(), |p, _, _| {
                        deck.push([p.origin[1] + p.scale[1], p.color[3]]);
                    });
                    if !deck.is_empty() {
                        line.segments.push(Segment {
                            edge: id,
                            base: line.length,
                            a,
                            u,
                            length,
                            deck,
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
                if line.length > 21. {
                    lines.push(line);
                }
            }
        }
        let mut traffic = Self { lines };
        traffic.refresh(sim);
        traffic
    }
    pub fn refresh(&mut self, sim: &Simulation) {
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
            if l.flow == 0. {
                continue;
            }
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
                for lane in 0..lanes * 2 {
                    let sign = if lane % 2 == 0 { 1. } else { -1. };
                    let offset = sign * (0.5 + (lane / 2) as f32) * lane_width;
                    let seed = hash(l.key ^ ((lane + 1) * 3137));
                    let shift = l.advance * sign + random(seed) * 67.;
                    let start = ((s.base - shift) / 12.).ceil() as i32;
                    let finish = ((s.base + s.length - shift) / 12.).ceil() as i32;
                    for index in start..finish {
                        let key = hash(seed ^ (index as u32 & 16383));
                        let coach = l.bus && lane / 2 == lanes - 1 && index.rem_euclid(28) == 0;
                        if !coach && random(key) > l.flow * 0.73 {
                            continue;
                        }
                        let at = index as f32 * 12. + shift;
                        let local = (at - s.base).clamp(0., s.length);
                        let step = s.length / s.deck.len() as f32;
                        let section = ((local / step) as usize).min(s.deck.len() - 1);
                        let [y, slope] = s.deck[section];
                        let height = y + slope * (local - (section as f32 + 0.5) * step);
                        let pos = world(s.a + s.u * local + s.u.perp() * offset, height + 0.052);
                        if !v.visible(pos, 7.) || v.eye.distance_squared(pos) > 1550. * 1550. {
                            continue;
                        }
                        let yaw = s.u.to_angle() + FRAC_PI_2 * sign;
                        let mut vehicle = if coach {
                            Instance::new(
                                pos,
                                vec3(2.47, 3.14, 10.4),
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
                            let height = 1.4 + random(key ^ 11) * 0.40;
                            Instance::new(
                                pos,
                                vec3(1.82, height, 4.02 + random(key ^ 9) * 0.83),
                                yaw,
                                14.05,
                                rgb(PAINT[key as usize % PAINT.len()]),
                                -sign * slope,
                            )
                        };
                        vehicle.lod_end = 1550.;
                        out.add(if coach { Shape::Box } else { Shape::Sedan }, vehicle);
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
            b.groups[Shape::Sedan as usize]
                .iter()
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
