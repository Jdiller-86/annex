//! Visual continuation of a regional road. Keep the real lane seeds,
//! signal phases and moving queues on both sides of the green sign. Nothing
//! beyond the survey boundary grants access, changes a quote or gets saved.
use super::{Bend, Block, Line, Segment};
use crate::{
    camera::View,
    construction::{CONCRETE, deck_level},
    land::{HALF, Land, Watershed, hash, horizon::Ground, random, world},
    mesh::{Batches, Instance, Shape},
    road::{RoadKind, Roads},
    scene::Tree,
};
use glam::{Vec2, Vec3, vec3};

const STEP: f32 = 16.;
const SECTIONS: usize = 116;
const LENGTH: f32 = STEP * SECTIONS as f32;

pub(super) struct Road {
    origin: Vec2,
    direction: Vec2,
    width: f32,
    profile: Vec<[f32; 2]>,
    bases: Vec<f32>,
    trees: Vec<Tree>,
}

impl Road {
    pub(super) fn matches(&self, roads: &Roads, node: usize, id: usize) -> bool {
        let edge = roads.edges[id];
        let p = roads.nodes[node];
        let inner = roads.nodes[if edge.a == node { edge.b } else { edge.a }];
        self.origin == p
            && self.direction == (p - inner).normalize()
            && self.width == edge.kind.width()
    }

    pub(super) fn new(land: &Land, roads: &Roads, node: usize, id: usize) -> Self {
        let edge = roads.edges[id];
        let width = edge.kind.width();
        let origin = roads.nodes[node];
        let inside = roads.nodes[if edge.a == node { edge.b } else { edge.a }];
        let direction = (origin - inside).normalize();
        let shoulder = direction.perp() * (width * 0.5);
        let mut surface = Ground::new(land);
        // The two verges, centre and intervening crests bound a shallow
        // embankment. Never put an approach below the open water surface.
        let mut bases = Vec::with_capacity(SECTIONS + 1);
        let mut levels = Vec::with_capacity(SECTIONS + 1);
        for j in 0..=SECTIONS {
            let p = origin + direction * (j as f32 * STEP);
            let h = [
                surface.height(p - shoulder),
                surface.height(p),
                surface.height(p + shoulder),
            ];
            bases.push(h[0].min(h[1]).min(h[2]));
            levels.push((h[0].max(h[1]).max(h[2]) + 0.28).max(3.6));
        }
        for j in 0..SECTIONS {
            let p = origin + direction * ((j as f32 + 0.5) * STEP);
            let crest = surface
                .height(p)
                .max(surface.height(p - shoulder))
                .max(surface.height(p + shoulder));
            let raise = (crest + 0.16 - 0.5 * (levels[j] + levels[j + 1])).max(0.);
            levels[j] += raise;
            levels[j + 1] += raise;
            bases[j] = bases[j].min(surface.height(p));
        }
        // Ease short changes of grade without shaving through the hillside.
        for _ in 0..3 {
            for j in 1..SECTIONS {
                levels[j] = levels[j].max((levels[j - 1] + 2. * levels[j] + levels[j + 1]) * 0.25);
            }
        }
        levels[0] = deck_level(land, origin, shoulder);
        let profile = levels
            .windows(2)
            .map(|p| [(p[0] + p[1]) * 0.5, (p[1] - p[0]) / STEP])
            .collect();
        // Continue the valley's woodland on either side of the approach.
        // Skip the playable square, whose scene chunks already own their trees.
        let terrain = Watershed::new(land.seed, land.terrain);
        let mut trees = Vec::new();
        let key = land.seed ^ hash(origin.x.to_bits()) ^ origin.y.to_bits();
        for k in 0..640u32 {
            let id = hash(key ^ (k * 1777));
            let r = |j| random(id ^ j);
            let along = (k / 16) as f32 * 22. + r(1) * 15. + 5.;
            let across = width * 0.5 + 10. + (k % 8) as f32 * 16. + r(2) * 10.;
            let side = if k % 16 < 8 { 1. } else { -1. };
            let p = origin + direction * along + direction.perp() * across * side;
            if p.abs().max_element() < HALF + 7. {
                continue;
            }
            let wet = terrain.sample(p)[3];
            if r(3) > 0.032 + ((land.thicket(p, wet) - 0.49) * 4.).clamp(0., 0.92) {
                continue;
            }
            let height = surface.height(p);
            if (1.5..410.).contains(&height) {
                trees.push(Tree::plant(p, height, wet, id));
            }
        }
        Self {
            trees,
            origin,
            direction,
            width,
            profile,
            bases,
        }
    }

    pub(super) fn join(&self, line: &mut Line, node: usize, edge: usize, entry: bool) {
        let mut section = Segment {
            outside: true,
            node,
            edge,
            band: Block::default(),
            base: line.length,
            a: self.origin,
            u: self.direction,
            length: LENGTH,
            bends: [Bend::default(); 2],
            deck: self.profile.clone(),
            bridge: false,
            walk: None,
        };
        if entry {
            section.base = 0.;
            section.a += section.u * LENGTH;
            section.u = -section.u;
            section.deck.reverse();
            for p in &mut section.deck {
                p[1] = -p[1];
            }
            for s in &mut line.segments {
                s.base += LENGTH;
            }
            line.segments.insert(0, section);
        } else {
            line.segments.push(section);
        }
        line.length += LENGTH;
    }

    pub(super) fn draw(&self, v: &View, out: &mut Batches) {
        let gate = world(self.origin, self.profile[0][0]);
        if v.lens.distance_squared(gate) > (LENGTH + 1800.).powi(2) {
            return;
        }
        let yaw = self.direction.to_angle();
        let highway = self.width == RoadKind::Highway.width();
        if v.lens.distance_squared(gate) < 2100. * 2100. {
            for t in &self.trees {
                if !t.cleared {
                    t.draw(out, v.lens, 1160.);
                }
            }
        }
        let across = self.direction.perp();
        for (i, &[h, slope]) in self.profile.iter().enumerate() {
            let d = (i as f32 + 0.5) * STEP;
            let p = self.origin + self.direction * d;
            let mid = world(p, h);
            if v.lens.distance_squared(mid) > 1725. * 1725. || !v.visible(mid, 30.) {
                continue;
            }
            let depth = h - self.bases[i].min(self.bases[i + 1]) + slope.abs() * STEP * 0.5;
            let bridge = depth > 7. || self.bases[i] < 1.5;
            let thick = if bridge {
                0.86
            } else {
                (depth + 0.45).max(1.3)
            };
            let mut surface = Instance::new(
                world(p, h - thick),
                vec3(STEP + 0.04, thick, self.width),
                yaw,
                7.,
                vec3(-d, -(LENGTH - d), 0.),
                slope,
            );
            surface.lod_end = 1700.;
            out.add(Shape::Box, surface);
            if bridge && i % 2 == 0 {
                let mut pier = Instance::new(
                    world(p, h - depth - 1.),
                    vec3(2.3, depth + 0.2, self.width * 0.66),
                    yaw,
                    0.,
                    CONCRETE,
                    0.,
                );
                pier.lod_end = 1650.;
                out.add(Shape::Box, pier);
            }
            if highway {
                let mut barrier = Instance::new(
                    world(p, h - 0.09),
                    vec3(STEP + 0.03, 0.87, 0.46),
                    yaw,
                    7.1,
                    CONCRETE,
                    slope,
                );
                barrier.lod_end = 650.;
                out.add(Shape::Box, barrier);
            }
            if bridge {
                for side in [-1., 1.] {
                    let mut rail = Instance::new(
                        world(p + across * side * (self.width * 0.5 - 0.13), h - 0.07),
                        vec3(STEP + 0.03, 0.94, 0.28),
                        yaw,
                        7.1,
                        CONCRETE,
                        slope,
                    );
                    rail.lod_end = 1300.;
                    out.add(Shape::Box, rail);
                }
            } else if d < 440. && i % 2 == 0 {
                for side in [-1., 1.] {
                    let at = p + across * side * (self.width * 0.5 - 0.32);
                    let mut post = Instance::new(
                        world(at, h - 0.06),
                        vec3(0.14, 0.82, 0.14),
                        yaw,
                        0.,
                        Vec3::splat(0.86),
                        0.,
                    );
                    post.lod_end = 400.;
                    out.add(Shape::Box, post);
                    post.origin[1] = h + 0.58;
                    post.scale[1] = 0.21;
                    post.scale[3] = 12.;
                    post.color = [0.99, 0.59, 0.17, 0.];
                    out.add(Shape::Box, post);
                }
            }
        }
    }
}

// Where two gateways are close, do not let one road's scenery encroach
// on its neighbour. Keep the original seed when the neighbour is removed.
pub(super) fn clear_verges(roads: &mut std::collections::BTreeMap<usize, Road>) {
    if roads.is_empty() {
        return;
    }
    let axes: Vec<_> = roads
        .iter()
        .map(|(n, r)| {
            (
                *n,
                r.origin,
                r.origin + r.direction * LENGTH,
                r.width * 0.5 + 10.,
            )
        })
        .collect();
    for (n, r) in roads {
        for tree in &mut r.trees {
            tree.cleared = axes.iter().any(|&(m, a, b, half)| {
                *n != m && crate::road::distance(tree.point(), a, b) < half
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{land::DEFAULT_SEED, region::Side, traffic::Traffic};
    use glam::vec2;

    #[test]
    fn through_lanes_meet_the_real_deck_in_both_directions_and_release_on_removal() {
        let land = Land::generate(DEFAULT_SEED);
        let mut roads = Roads::default();
        let mut traffic = Traffic::default();
        for (i, side) in Side::ALL.into_iter().enumerate() {
            let n = side.normal();
            let gate = n * HALF + n.perp() * 128.;
            let inland = gate - 450. * n + 256. * n.perp();
            let original = roads.clone();
            let kind = [
                RoadKind::Street,
                RoadKind::Highway,
                RoadKind::Avenue,
                RoadKind::Street,
            ][i];
            let direction = if i % 2 == 0 {
                [gate, inland]
            } else {
                [inland, gate]
            };
            roads.build(&[direction], kind);
            traffic.edit_roads(&roads, &original, &land);
            assert_eq!(traffic.exits.len(), i + 1);
            for line in &traffic.lines {
                assert_eq!(line.segments.len(), 2);
                let a = &line.segments[0];
                let b = &line.segments[1];
                assert_ne!(a.outside, b.outside);
                let (h, _) = a.elevation(a.length);
                assert!((h - b.elevation(0.).0).abs() < 0.002);
                assert_eq!(a.edge, b.edge);
                for lane in &line.lanes {
                    let (end, u) = a.lane(a.length, lane.offset);
                    let (start, v) = b.lane(0., lane.offset);
                    assert!(end.distance(start) < 0.002 && u.dot(v) > 0.999);
                }
                assert_eq!(b.base, a.length);
            }
        }
        let mut fresh = Traffic::default();
        fresh.edit_roads(&roads, &Roads::default(), &land);
        assert_eq!(fresh.lines, traffic.lines);
        traffic.animate(2.75);
        let original = roads.clone();
        roads.build(&[[vec2(96., 0.), vec2(124., 0.)]], RoadKind::Avenue);
        traffic.edit_roads(&roads, &original, &land);
        fresh.animate(2.75);
        for line in &fresh.lines {
            let edited = traffic.lines.iter().find(|l| l.key == line.key).unwrap();
            assert_eq!(
                line, edited,
                "unrelated construction displaced traffic at an exit"
            );
        }
        let mut parallel = Roads::default();
        parallel.build(&[[vec2(HALF, 160.), vec2(HALF, 292.)]], RoadKind::Street);
        traffic.edit_roads(&parallel, &roads, &land);
        assert!(traffic.exits.is_empty());
        assert_eq!(traffic.lines[0].segments.len(), 1);
    }
}
