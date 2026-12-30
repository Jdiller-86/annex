//! Shared solid library for room instances and catalogue renders.
//! Centred pivots and full rotations let the same kit articulate a folding
//! chair, a musician's hand and a pendant over the kitchen table.
use super::*;
use std::sync::OnceLock;
mod forms;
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
    /// A leg shaped on a lathe, and a plain one which narrows to the floor.
    Turned,
    Peg,
    Shade,
    /// See `forms`.
    Dome,
    Cone,
    Gourd,
    Urn,
    Basin,
    Bobbin,
    Fluted,
    Pleated,
    Donut,
    Barrel,
    Bow,
    Arch,
    Wedge,
    Pillow,
    Cover,
    Shell,
    Drape,
    Tuft,
    Frond,
    Broad,
    Blades,
    Guitar,
    Violin,
    Bloom,
}
impl Solid {
    pub const COUNT: usize = 35;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Box,
        Self::Bevel,
        Self::Pad,
        Self::Orb,
        Self::Drum,
        Self::Taper,
        Self::Limb,
        Self::Loop,
        Self::Turned,
        Self::Peg,
        Self::Shade,
        Self::Dome,
        Self::Cone,
        Self::Gourd,
        Self::Urn,
        Self::Basin,
        Self::Bobbin,
        Self::Fluted,
        Self::Pleated,
        Self::Donut,
        Self::Barrel,
        Self::Bow,
        Self::Arch,
        Self::Wedge,
        Self::Pillow,
        Self::Cover,
        Self::Shell,
        Self::Drape,
        Self::Tuft,
        Self::Frond,
        Self::Broad,
        Self::Blades,
        Self::Guitar,
        Self::Violin,
        Self::Bloom,
    ];
    pub fn shape(self) -> Shape {
        ORDER[Shape::HomeBox as usize + self as usize]
    }
    pub fn triangles(self) -> &'static [Triangle] {
        static LIB: OnceLock<[Vec<Triangle>; Solid::COUNT]> = OnceLock::new();
        &LIB.get_or_init(|| Self::ALL.map(build))[self as usize]
    }
    /// How this solid keeps its edges round at any size, if it does.
    fn edge(self) -> Option<Edge> {
        match self {
            Self::Box => Some(Edge::Crisp),
            Self::Bevel => Some(Edge::Soft),
            Self::Pad => Some(Edge::Puffed),
            _ => None,
        }
    }
    /// The solid at its real size in metres. `home_shape` in world.wgsl does
    /// the same on the graphics card.
    pub fn sized(self, size: Vec3, square: bool) -> impl Iterator<Item = Triangle> {
        let edge = self.edge();
        self.triangles().iter().map(move |t| match edge {
            None => Triangle {
                points: t.points.map(|p| p * size),
                normals: t.normals.map(|n| (n / size).normalize_or(Vec3::Z)),
            },
            Some(e) => {
                let v = [0, 1, 2].map(|i| e.shape(t.points[i], t.normals[i], size, square));
                Triangle {
                    points: v.map(|v| v.0),
                    normals: v.map(|v| v.1),
                }
            }
        })
    }
}
/// Share of the unit cube taken by the rounding before it is resized.
const ROUND: f32 = 0.1;
#[derive(Clone, Copy)]
enum Edge {
    Crisp,
    Soft,
    Puffed,
}
impl Edge {
    fn radius(self, size: Vec3, square: bool) -> f32 {
        let m = size.min_element();
        match self {
            _ if square => 0.,
            Self::Crisp => (0.24 * m).min(0.006),
            Self::Soft => (0.3 * m).min(0.021),
            Self::Puffed => (0.46 * m).min(0.08),
        }
    }
    fn shape(self, p: Vec3, n: Vec3, size: Vec3, square: bool) -> (Vec3, Vec3) {
        let r = self.radius(size, square);
        let half = size * 0.5;
        let along = (p - n * ROUND) / (0.5 - ROUND);
        let mut at = along * (half - r) + n * r;
        let mut normal = n;
        if matches!(self, Self::Puffed) {
            // A cushion rises towards its middle.
            let thin = if size.x < size.y.min(size.z) {
                Vec3::X
            } else if size.y <= size.z {
                Vec3::Y
            } else {
                Vec3::Z
            };
            let q = at / half * (Vec3::ONE - thin);
            let e = Vec3::ONE - q * q;
            let rise = (0.17 * size.dot(thin)).min(0.027);
            let up = at.dot(thin) / half.dot(thin);
            at += thin * up * rise * e.x * e.y * e.z;
            normal =
                (n + 2. * rise * q / half * e.x * e.y * e.z * n.dot(thin).abs()).normalize_or(n);
        }
        (at, normal)
    }
}
impl Geometry {
    pub(super) fn household_solid(&mut self, shape: Shape) {
        let solid = Solid::ALL[shape as usize - Shape::HomeBox as usize];
        for t in solid.triangles() {
            // The length of the normal tells the shader which edge to keep.
            let mark = solid.edge().map_or(1., |e| 2. + e as u8 as f32);
            self.tri(t.points, t.normals.map(|n| n * mark));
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
fn chamfered(out: &mut Vec<Triangle>, arc: &[f32], middle: &[f32]) {
    // Sample the six faces of a box expanded by a rounded edge. At the
    // seams adjacent faces agree on the same corner and normal.
    let radius = ROUND;
    let core = 0.5 - radius;
    let half: Vec<f32> = middle
        .iter()
        .map(|m| m * core)
        .chain([core])
        .chain(arc.iter().map(|a| core + a * radius))
        .chain([0.5])
        .collect();
    let mut cuts: Vec<f32> = half.iter().rev().map(|v| -v).collect();
    cuts.extend(half.iter().filter(|v| **v > 0.));
    for dim in 0..3 {
        for sign in [-1., 1.] {
            let vertex = |u: f32, v: f32| {
                let mut p = Vec3::ZERO;
                p[dim] = sign * 0.5;
                p[(dim + 1) % 3] = u;
                p[(dim + 2) % 3] = v;
                let closest = p.clamp(Vec3::splat(-core), Vec3::splat(core));
                let normal = (p - closest).normalize_or_zero();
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
        Solid::Box => chamfered(&mut out, &[], &[]),
        Solid::Bevel => chamfered(&mut out, &[0.414], &[]),
        Solid::Pad => chamfered(&mut out, &[0.268, 0.577], &[0., 0.55]),
        Solid::Orb => {
            let rings: Vec<_> = (0..=16)
                .map(|i| {
                    let t = PI * (i as f32 / 16. - 0.5);
                    let r = t.cos() * 0.5;
                    (t.sin() * 0.5, r, r, 0.)
                })
                .collect();
            profile(&mut out, &rings, 28);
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
                28,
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
        Solid::Turned => profile(
            &mut out,
            &[
                (-0.5, 0., 0., 0.),
                (-0.499, 0.27, 0.27, 0.),
                (-0.44, 0.34, 0.34, 0.),
                (-0.40, 0.24, 0.24, 0.),
                (-0.375, 0.33, 0.33, 0.),
                (-0.35, 0.25, 0.25, 0.),
                (-0.1, 0.36, 0.36, 0.),
                (0.10, 0.47, 0.47, 0.),
                (0.19, 0.43, 0.43, 0.),
                (0.235, 0.28, 0.28, 0.),
                (0.26, 0.42, 0.42, 0.),
                (0.285, 0.30, 0.30, 0.),
                (0.31, 0.5, 0.5, 0.),
                (0.499, 0.5, 0.5, 0.),
                (0.5, 0., 0., 0.),
            ],
            16,
        ),
        Solid::Peg => profile(
            &mut out,
            &[
                (-0.5, 0., 0., 0.),
                (-0.499, 0.27, 0.27, 0.),
                (-0.47, 0.31, 0.31, 0.),
                (0.3, 0.5, 0.5, 0.),
                (0.499, 0.5, 0.5, 0.),
                (0.5, 0., 0., 0.),
            ],
            16,
        ),
        other => forms::form(other, &mut out),
    }
    out
}
