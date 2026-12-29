//! Shared solid library for room instances and catalogue renders.
//! Centred pivots and full rotations let the same kit articulate a folding
//! chair, a musician's hand and a pendant over the kitchen table.
use super::*;
use std::sync::OnceLock;
#[derive(Clone, Copy)]
pub struct Triangle {
    pub points: [Vec3; 3],
    pub normals: [Vec3; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Solid {
    Box,
    Bevel,
    Pad,
    Orb,
    Drum,
    Taper,
    Limb,
    Loop,
    Face,
    Body,
    Boot,
    Shade,
}
impl Solid {
    const ALL: [Self; 12] = [
        Self::Box,
        Self::Bevel,
        Self::Pad,
        Self::Orb,
        Self::Drum,
        Self::Taper,
        Self::Limb,
        Self::Loop,
        Self::Face,
        Self::Body,
        Self::Boot,
        Self::Shade,
    ];
    pub fn shape(self) -> Shape {
        ORDER[Shape::HomeBox as usize + self as usize]
    }
    pub fn triangles(self) -> &'static [Triangle] {
        static LIB: OnceLock<[Vec<Triangle>; 12]> = OnceLock::new();
        &LIB.get_or_init(|| Self::ALL.map(build))[self as usize]
    }
}
impl Geometry {
    pub(super) fn household_solid(&mut self, shape: Shape) {
        let solid = Solid::ALL[shape as usize - Shape::HomeBox as usize];
        for t in solid.triangles() {
            self.tri(t.points, t.normals);
        }
    }
}

fn triangle(out: &mut Vec<Triangle>, mut points: [Vec3; 3], mut normals: [Vec3; 3]) {
    let cross = (points[1] - points[0]).cross(points[2] - points[0]);
    if cross.length_squared() < 1e-14 {
        return;
    }
    if cross.dot(normals[0] + normals[1] + normals[2]) < 0. {
        points.swap(1, 2);
        normals.swap(1, 2);
    }
    out.push(Triangle { points, normals });
}
fn quad(out: &mut Vec<Triangle>, points: [Vec3; 4], normals: [Vec3; 4]) {
    for face in [[0, 1, 2], [0, 2, 3]] {
        triangle(out, face.map(|i| points[i]), face.map(|i| normals[i]));
    }
}
fn chamfered(out: &mut Vec<Triangle>, radius: f32) {
    // Sample the six faces of a box expanded by a rounded edge. At the
    // seams adjacent faces agree on the same corner and normal.
    let core = 0.5 - radius;
    let cuts = if radius == 0. {
        &[-0.5, 0.5][..]
    } else {
        &[-0.5, -core, core, 0.5]
    };
    for dim in 0..3 {
        for sign in [-1., 1.] {
            let vertex = |u: f32, v: f32| {
                let mut p = Vec3::ZERO;
                p[dim] = sign * 0.5;
                p[(dim + 1) % 3] = u;
                p[(dim + 2) % 3] = v;
                let closest = p.clamp(Vec3::splat(-core), Vec3::splat(core));
                let mut normal = (p - closest).normalize_or_zero();
                if radius == 0. {
                    normal[dim] = sign;
                }
                (closest + normal * radius, normal)
            };
            for u in cuts.windows(2) {
                for v in cuts.windows(2) {
                    let q = [
                        vertex(u[0], v[0]),
                        vertex(u[0], v[1]),
                        vertex(u[1], v[1]),
                        vertex(u[1], v[0]),
                    ];
                    quad(out, q.map(|p| p.0), q.map(|p| p.1));
                }
            }
        }
    }
}

type Ring = (f32, f32, f32, f32); // height, radii and fore-aft shift
fn profile(out: &mut Vec<Triangle>, rings: &[Ring], sides: usize) {
    let point = |t: f32, j: usize| {
        let (y, x, z, push) = rings[j];
        vec3(x * t.sin(), y, z * t.cos() + push)
    };
    let vertex = |i: usize, j: usize| {
        let angle = TAU * (i % sides) as f32 / sides as f32;
        let pos = point(angle, j);
        let aligned =
            point(angle, (j + 1).min(rings.len() - 1)) - point(angle, j.saturating_sub(1));
        let mut n = vec3(angle.cos(), 0., -angle.sin())
            .cross(aligned)
            .normalize_or_zero();
        if j == 0 {
            n = -Vec3::Y;
        } else if j == rings.len() - 1 {
            n = Vec3::Y;
        }
        (pos, n)
    };
    for j in 1..rings.len() {
        for i in 0..sides {
            let q = [
                vertex(i, j - 1),
                vertex(i + 1, j - 1),
                vertex(i + 1, j),
                vertex(i, j),
            ];
            quad(out, q.map(|p| p.0), q.map(|p| p.1));
        }
    }
}

fn build(s: Solid) -> Vec<Triangle> {
    let mut out = Vec::new();
    match s {
        Solid::Box => chamfered(&mut out, 0.),
        Solid::Bevel => chamfered(&mut out, 0.055),
        Solid::Pad => chamfered(&mut out, 0.18),
        Solid::Orb => {
            let rings: Vec<_> = (0..=12)
                .map(|i| {
                    let t = PI * (i as f32 / 12. - 0.5);
                    let r = t.cos() * 0.5;
                    (t.sin() * 0.5, r, r, 0.)
                })
                .collect();
            profile(&mut out, &rings, 20);
        }
        Solid::Drum | Solid::Taper | Solid::Shade => {
            let (a, b) = match s {
                Solid::Taper => (0.38, 0.50),
                Solid::Shade => (0.5, 0.28),
                _ => (0.5, 0.5),
            };
            profile(
                &mut out,
                &[
                    (-0.5, 0., 0., 0.),
                    (-0.5, a, a, 0.),
                    (-0.499, a, a, 0.),
                    (0.499, b, b, 0.),
                    (0.5, b, b, 0.),
                    (0.5, 0., 0., 0.),
                ],
                20,
            );
        }
        Solid::Loop => {
            let coord = |i: usize, j: usize| {
                let t = TAU * (i % 28) as f32 / 28.;
                let a = TAU * (j % 8) as f32 / 8.;
                let u = vec3(t.cos(), 0., t.sin());
                (
                    u * (0.453 + 0.047 * a.cos()) + Vec3::Y * 0.5 * a.sin(),
                    (u * a.cos() + Vec3::Y * 0.094 * a.sin()).normalize(),
                )
            };
            for i in 0..28 {
                for j in 0..8 {
                    let ring = [
                        coord(i, j),
                        coord(i + 1, j),
                        coord(i + 1, j + 1),
                        coord(i, j + 1),
                    ];
                    quad(&mut out, ring.map(|p| p.0), ring.map(|p| p.1));
                }
            }
        }
        Solid::Limb => profile(
            &mut out,
            &[
                (-0.50, 0., 0., 0.),
                (-0.47, 0.28, 0.28, 0.),
                (-0.385, 0.37, 0.37, 0.),
                (-0.08, 0.413, 0.417, 0.),
                (0.275, 0.50, 0.50, 0.),
                (0.397, 0.459, 0.459, 0.),
                (0.47, 0.29, 0.29, 0.),
                (0.50, 0., 0., 0.),
            ],
            12,
        ),
        Solid::Face => profile(
            &mut out,
            &[
                (-0.50, 0., 0., 0.205),
                (-0.464, 0.21, 0.213, 0.20),
                (-0.35, 0.344, 0.326, 0.116),
                (-0.21, 0.426, 0.412, 0.052),
                (-0.115, 0.458, 0.454, 0.021),
                (0.007, 0.465, 0.467, -0.016),
                (0.113, 0.485, 0.494, -0.003),
                (0.25, 0.482, 0.472, -0.021),
                (0.36, 0.397, 0.392, -0.027),
                (0.457, 0.25, 0.259, -0.026),
                (0.5, 0., 0., -0.03),
            ],
            28,
        ),
        Solid::Body => profile(
            &mut out,
            &[
                (-0.5, 0., 0., 0.),
                (-0.49, 0.448, 0.46, 0.),
                (-0.42, 0.45, 0.45, 0.),
                (-0.15, 0.402, 0.418, 0.),
                (0., 0.421, 0.453, 0.012),
                (0.24, 0.484, 0.495, 0.),
                (0.35, 0.50, 0.461, -0.022),
                (0.414, 0.41, 0.379, -0.037),
                (0.49, 0.19, 0.284, -0.017),
                (0.5, 0., 0., 0.),
            ],
            20,
        ),
        Solid::Boot => profile(
            &mut out,
            &[
                (-0.5, 0., 0., 0.),
                (-0.493, 0.46, 0.472, 0.),
                (-0.36, 0.5, 0.50, 0.),
                (-0.04, 0.481, 0.47, 0.01),
                (0.12, 0.45, 0.419, -0.054),
                (0.31, 0.42, 0.28, -0.172),
                (0.485, 0.379, 0.23, -0.23),
                (0.50, 0., 0., -0.22),
            ],
            16,
        ),
    }
    out
}
