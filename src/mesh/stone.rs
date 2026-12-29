//! Two weathering profiles on a closed set of rings. Each ring follows
//! the same main fractures. The shorter ridges erode towards the crown.
use super::*;

const SIDES: usize = 11;
const BELTS: usize = 5;
const APEX: usize = BELTS * SIDES;
const ROOT: usize = APEX + 1;
/// Bounding radius in the horizontal plane, including the overhangs.
pub(crate) const STONE_RADIUS: f32 = 0.595;

impl Geometry {
    // Garden stones are less than two metres tall. Three octagonal
    // rings keep the pond edge inside the original park mesh budget.
    pub(super) fn pond_stone(&mut self) {
        let p = |k: u32, t: u32| {
            let a = (k % 8) as f32 * TAU / 8. + t as f32 * 0.21;
            let r = (0.9 + 0.27 * random((k % 8) * 87 + 341 * t)) * [0.39, 0.52, 0.33][t as usize];
            vec3(
                r * a.cos(),
                [-0.14, 0.42, 0.85][t as usize] + 0.19 * random((k % 8) * 79 + t * 611),
                r * a.sin(),
            )
        };
        for k in 0..8 {
            let mid = Vec3::Y * 0.45;
            for t in [0, 1] {
                let a = p(k, t);
                let b = p(k + 1, t);
                let c = p(k, t + 1);
                let d = p(k + 1, t + 1);
                self.face(&[a, b, c], a - mid);
                self.face(&[b, d, c], d - mid);
            }
            self.face(&[p(k, 2), p(k + 1, 2), vec3(-0.09, 1., 0.)], Vec3::Y);
            self.face(&[p(k, 0), p(k + 1, 0), vec3(0., -0.26, 0.)], -Vec3::Y);
        }
    }

    pub(super) fn rock(&mut self, rounded: bool) {
        let profile = if rounded {
            [
                (0.02, 0.339),
                (0.283, 0.467),
                (0.518, 0.496),
                (0.762, 0.408),
                (0.934, 0.241),
            ]
        } else {
            [
                (-0.037, 0.444),
                (0.348, 0.496),
                (0.483, 0.448),
                (0.76, 0.417),
                (0.865, 0.327),
            ]
        };
        let point: [Vec3; ROOT + 1] = array::from_fn(|i| {
            if i == ROOT {
                return vec3(0., -0.24, 0.);
            }
            if i == APEX {
                return if rounded {
                    vec3(0.077, 1., 0.058)
                } else {
                    vec3(-0.103, 0.956, -0.091)
                };
            }
            let k = i % SIDES;
            let t = i / SIDES;
            let seed = k as u32 * 6173 + if rounded { 991 } else { 57 };
            let rand = |salt| random(seed ^ salt) - 0.5;
            let (h, r) = profile[t];
            let angle = (k as f32 + 0.34 * rand(83)) * TAU / SIDES as f32 + 0.06 * t as f32;
            let shear = if rounded { 0.033 } else { -0.114 };
            let crack = if !rounded && (k == 5 || k == 9) {
                -0.072
            } else {
                0.
            };
            let radial = r * (1. + 0.236 * rand(21) + 0.124 * rand(109 + t as u32)) + crack;
            let x = radial * angle.cos() + shear * (h - 0.49);
            let z = radial * angle.sin() + 0.045 * (h - 0.49);
            let y = h
                + rand(8) * 0.113
                + rand(13 + t as u32) * 0.062
                + if rounded { 0. } else { 0.182 * x + 0.11 * z };
            vec3(x, y, z)
        });
        let first = self.vertices.len() as u32;
        let mut normals = [Vec3::ZERO; ROOT + 1];
        let mut face = |a: usize, b: usize, c: usize| {
            let n = (point[b] - point[a]).cross(point[c] - point[a]);
            for i in [a, b, c] {
                normals[i] += n;
                self.indices.push(first + i as u32);
            }
        };
        let index = |k: usize, t: usize| t * SIDES + k % SIDES;
        for k in 0..SIDES {
            face(index(k, 0), index(k + 1, 0), ROOT);
            for level in 0..BELTS - 1 {
                let a = index(k, level);
                let b = index(k + 1, level);
                let c = index(k, level + 1);
                let d = index(k + 1, level + 1);
                if point[a].distance_squared(point[d]) < point[b].distance_squared(point[c]) {
                    face(a, c, d);
                    face(a, d, b);
                } else {
                    face(a, c, b);
                    face(b, c, d);
                }
            }
            face(index(k + 1, BELTS - 1), index(k, BELTS - 1), APEX);
        }
        self.vertices
            .extend(point.into_iter().zip(normals).map(|(p, n)| Vertex {
                position: p.to_array(),
                normal: n.normalize().to_array(),
            }));
    }
}

#[test]
fn weathered_stones_are_closed_inside_their_clearance_radius() {
    use glam::Vec3Swizzles;
    for rounded in [false, true] {
        let mut mesh = Geometry::default();
        mesh.rock(rounded);
        let mut edges = std::collections::HashSet::new();
        let mut volume = 0.;
        assert!(mesh.vertices.len() < 64);
        for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
            for e in [(a, b), (b, c), (c, a)] {
                assert!(edges.insert(e));
            }
            let [a, b, c] = [a, b, c].map(|index| {
                let v = mesh.vertices[index as usize];
                let p = Vec3::from(v.position);
                let n = Vec3::from(v.normal);
                assert!(
                    n.is_normalized() && p.xz().length() <= STONE_RADIUS,
                    "{p:?} {n:?}"
                );
                p
            });
            let normal = (b - a).cross(c - a);
            assert!(normal.length() > 1e-4);
            volume += a.dot(normal) / 6.;
        }
        for &(a, b) in &edges {
            assert!(edges.contains(&(b, a)));
        }
        assert!((0.43..0.89).contains(&volume), "{volume}");
    }
}
