//! Original unit meshes. Instances use metres, a bottom pivot and yaw in the XZ plane.
mod tree;
use crate::land::{random, world};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, vec3};
use std::{
    array,
    f32::consts::{PI, TAU},
    ops::Range,
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
}

#[repr(C)]
#[derive(Default, Clone, Copy, Pod, Zeroable, Debug)]
pub struct Instance {
    pub origin: [f32; 4],
    pub scale: [f32; 4],
    pub color: [f32; 4],
    pub lod_end: f32,
    pub tag: u32,
}

impl Instance {
    pub fn new(p: Vec3, extent: Vec3, yaw: f32, kind: f32, rgb: Vec3, seed: f32) -> Self {
        Self {
            origin: p.extend(yaw).to_array(),
            scale: extent.extend(kind).to_array(),
            color: rgb.extend(seed).to_array(),
            lod_end: 100_000.,
            tag: 0,
        }
    }
    pub fn patch(p: Vec2) -> Self {
        // Only intermediate levels opt in by recording a transition range.
        Self::new(world(p, 0.), Vec3::ONE, 0., 0., Vec3::ZERO, 0.)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Shape {
    Patch0,
    Patch1,
    Patch2,
    Patch3,
    Box,
    Gable,
    Hip,
    Tube,
    Crown,
    Pine,
    Grove,
    Sedan,
    OakDetail,
    FirDetail,
    Outcrop,
    Scrub,
    Grass,
    Water,
}
pub const SHAPES: usize = Shape::Water as usize + 1;
pub const PATCHES: [Shape; 4] = [Shape::Patch0, Shape::Patch1, Shape::Patch2, Shape::Patch3];

#[derive(Clone, Copy)]
pub struct Piece {
    pub shape: Shape,
    pub data: Instance,
    pub max_distance: f32,
}

pub struct Batches {
    pub groups: [Vec<Instance>; SHAPES],
    pub chunks: usize,
}
impl Default for Batches {
    fn default() -> Self {
        Self {
            groups: array::from_fn(|_| Vec::new()),
            chunks: 0,
        }
    }
}
impl Batches {
    pub fn clear(&mut self) {
        self.groups.iter_mut().for_each(Vec::clear);
        self.chunks = 0;
    }
    pub fn add(&mut self, shape: Shape, data: Instance) {
        self.groups[shape as usize].push(data);
    }
    pub fn tree(&mut self, shape: Shape, mut data: Instance, eye: Vec3) {
        let delta = Vec3::from_slice(&data.origin[..3]) - eye;
        let limit = (data.scale[1] * 23.).clamp(40., 380.) * (0.91 + 0.18 * data.color[3]);
        // Render both representations only inside the shader's complementary
        // fade band. Pad for the camera-motion cache and crown radius.
        let d = delta.length_squared();
        if d > (0.69 * limit - 5.).powi(2) {
            self.add(shape, data);
        }
        if d < (1.13 * limit + 5.).powi(2) {
            let pine = shape == Shape::Pine;
            data.scale[3] = if pine { 1.4 } else { 1.3 };
            self.add(
                if pine {
                    Shape::FirDetail
                } else {
                    Shape::OakDetail
                },
                data,
            );
        }
    }
    pub fn extend(&mut self, pieces: &[Piece], distance: f32, eye: Vec3) {
        for piece in pieces {
            if distance < piece.max_distance {
                let data = Instance {
                    lod_end: piece.max_distance,
                    ..piece.data
                };
                if matches!(piece.shape, Shape::Crown | Shape::Pine) {
                    self.tree(piece.shape, data, eye)
                } else {
                    self.add(piece.shape, data)
                }
            }
        }
    }
}

#[derive(Default)]
struct Geometry {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

pub struct Meshes {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub spans: [Range<u32>; SHAPES],
}

impl Geometry {
    fn tri(&mut self, points: [Vec3; 3], normals: [Vec3; 3]) {
        let i = self.vertices.len() as u32;
        let [a, b, c] = points;
        let front = (b - a)
            .cross(c - a)
            .dot(normals[0] + normals[1] + normals[2])
            >= 0.;
        self.indices.extend(if front {
            [i, i + 1, i + 2]
        } else {
            [i, i + 2, i + 1]
        });
        for (p, n) in points.into_iter().zip(normals) {
            self.vertices.push(Vertex {
                position: p.to_array(),
                normal: n.to_array(),
            });
        }
    }
    fn face(&mut self, points: &[Vec3], outside: Vec3) {
        let mut normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        if normal.dot(outside) < 0. {
            normal = -normal;
        }
        for i in 1..points.len() - 1 {
            self.tri([points[0], points[i], points[i + 1]], [normal; 3]);
        }
    }

    // Even the coarsest patch retains all 33 samples per edge. Only boundary cells
    // need a fan, which keeps every transition watertight without vertical skirts.
    fn patch(&mut self, stride: usize) {
        let base = self.vertices.len() as u32;
        let mut ids = [u32::MAX; 33 * 33];
        let mut vertex = |x: usize, z: usize| {
            let id = &mut ids[z * 33 + x];
            if *id == u32::MAX {
                *id = self.vertices.len() as u32;
                self.vertices.push(Vertex {
                    position: [x as f32, 0., z as f32],
                    normal: [0., 1., 0.],
                });
            }
            *id
        };
        for z in (0..32).step_by(stride) {
            for x in (0..32).step_by(stride) {
                let x2 = x + stride;
                let z2 = z + stride;
                if stride == 1 || (x > 0 && x2 < 32 && z > 0 && z2 < 32) {
                    let [a, b, c, d] = [vertex(x, z), vertex(x2, z), vertex(x, z2), vertex(x2, z2)];
                    self.indices.extend([a, c, b, b, c, d]);
                } else {
                    let mid = vertex(x + stride / 2, z + stride / 2);
                    let mut prev = vertex(x, z);
                    for (fine, side) in [(x == 0, 0), (z2 == 32, 1), (x2 == 32, 2), (z == 0, 3)] {
                        let step = if fine { 1 } else { stride };
                        for i in (step..=stride).step_by(step) {
                            let next = match side {
                                0 => vertex(x, z + i),
                                1 => vertex(x + i, z2),
                                2 => vertex(x2, z2 - i),
                                _ => vertex(x2 - i, z),
                            };
                            self.indices.extend([mid, prev, next]);
                            prev = next;
                        }
                    }
                }
            }
        }
        debug_assert!(self.vertices.len() as u32 > base);
    }

    fn block(&mut self, roof: Option<f32>) {
        let [a, b, c, d] = [
            vec3(-0.5, 0., -0.5),
            vec3(0.5, 0., -0.5),
            vec3(0.5, 0., 0.5),
            vec3(-0.5, 0., 0.5),
        ];
        self.face(&[a, b, c, d], -Vec3::Y);
        if let Some(span) = roof {
            let l = vec3(-span, 1., 0.);
            let r = vec3(span, 1., 0.);
            self.face(&[a, b, r, l], -Vec3::Z);
            self.face(&[c, d, l, r], Vec3::Z);
            self.face(&[b, c, r], Vec3::X);
            self.face(&[d, a, l], -Vec3::X);
        } else {
            let up = Vec3::Y;
            self.face(&[a + up, b + up, c + up, d + up], up);
            for (l, r) in [(a, b), (b, c), (c, d), (d, a)] {
                self.face(&[l, r, r + up, l + up], l + r);
            }
        }
    }

    fn sedan(&mut self) {
        // Longitudinal stations describe bumpers, hood, windshield, roof and trunk.
        let stations = [
            (-0.50, 0.43, 0.41, 0.16),
            (-0.46, 0.51, 0.48, 0.12),
            (-0.24, 0.55, 0.49, 0.12),
            (-0.088, 0.94, 0.409, 0.12),
            (0.145, 0.96, 0.40, 0.12),
            (0.31, 0.59, 0.47, 0.12),
            (0.46, 0.56, 0.48, 0.12),
            (0.5, 0.47, 0.43, 0.17),
        ];
        let ring = |(z, h, w, b): (f32, f32, f32, f32)| {
            let belt = h.min(0.54) - 0.03;
            let side = if z.abs() > 0.49 { 0.435 } else { 0.49 };
            [
                vec3(-side, b, z),
                vec3(-side, belt, z),
                vec3(-w, h, z),
                vec3(w, h, z),
                vec3(side, belt, z),
                vec3(side, b, z),
            ]
        };
        for pair in stations.windows(2) {
            let (a, b) = (ring(pair[0]), ring(pair[1]));
            for i in 0..6 {
                let j = (i + 1) % 6;
                let normal = match i {
                    0 | 1 => -Vec3::X,
                    2 => Vec3::Y,
                    3 | 4 => Vec3::X,
                    _ => -Vec3::Y,
                };
                self.face(&[a[i], a[j], b[j], b[i]], normal);
            }
        }
        self.face(&ring(stations[0]), -Vec3::Z);
        self.face(&ring(stations[7]), Vec3::Z);
        for side in [-1., 1.] {
            for axle in [-0.309, 0.317] {
                let hub = vec3(side * 0.505, 0.211, axle);
                for j in 0..10 {
                    let spoke = |idx| {
                        let a = TAU * idx as f32 / 10.;
                        vec3(0., a.sin() * 0.211, a.cos() * 0.071)
                    };
                    let a = hub + spoke(j);
                    let b = hub + spoke(j + 1);
                    let offset = Vec3::X * side * 0.115;
                    self.face(&[a, b, b - offset, a - offset], (a + b) * 0.5 - hub);
                    self.face(&[hub, a, b], Vec3::X * side);
                }
            }
        }
    }

    fn cylinder(&mut self) {
        for i in 0..16 {
            let normal = |k| {
                let a = k as f32 * TAU / 16.;
                vec3(a.cos(), 0., a.sin())
            };
            let (n, m) = (normal(i), normal(i + 1));
            let (a, b, up) = (n * 0.5, m * 0.5, Vec3::Y);
            self.tri([a, b, a + up], [n, m, n]);
            self.tri([a + up, b, b + up], [n, m, m]);
            self.tri([up, a + up, b + up], [up; 3]);
            self.tri([Vec3::ZERO, a, b], [-up; 3]);
        }
    }

    fn crown(&mut self, center: Vec3, r: Vec3, rings: usize, sides: usize, salt: u32) {
        let point = |i: usize, j: usize| {
            let a = (i % sides) as f32 * TAU / sides as f32 + j as f32 * 0.39;
            let b = j as f32 * PI / rings as f32;
            let n = vec3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
            let fuzz = if j == 0 || j == rings {
                1.
            } else {
                0.84 + 0.31 * random(salt + (i % sides + 17 * j) as u32)
            };
            (center + n * r * fuzz, n)
        };
        for i in 0..sides {
            for j in 0..rings {
                let (a, an) = point(i, j);
                let (b, bn) = point(i + 1, j);
                let (c, cn) = point(i, j + 1);
                let (d, dn) = point(i + 1, j + 1);
                if j > 0 {
                    self.tri([a, b, c], [an, bn, cn]);
                }
                if j + 1 < rings {
                    self.tri([b, d, c], [bn, dn, cn]);
                }
            }
        }
    }

    fn canopy(&mut self) {
        // A single, view-aligned projection beyond the branch detail threshold.
        let start = self.vertices.len() as u32;
        for (s, t) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            self.vertices.push(Vertex {
                position: [s - 0.5, t, 0.],
                normal: [s, t, 0.],
            });
        }
        self.indices
            .extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }
}

/// Store the position and barycentric weight of the three coarser samples in
/// the otherwise unused terrain normal. All strides are powers of two. The
/// packed integers are exact f32 values and the weights are multiples of 1/8.
fn parent_samples(g: &mut Geometry, spans: &[Range<u32>]) {
    use glam::Vec3Swizzles;
    let point = |g: &Geometry, id: u32| Vec3::from(g.vertices[id as usize].position).xz();
    for level in 0..3 {
        let start = spans[level].start as usize;
        let end = spans[level].end as usize;
        let first = *g.indices[start..end].iter().min().unwrap();
        let last = *g.indices[start..end].iter().max().unwrap();
        let coarser = &spans[level + 1];
        let triangles = &g.indices[coarser.start as usize..coarser.end as usize];
        for id in first..=last {
            let p = point(g, id);
            let packed = triangles
                .as_chunks::<3>()
                .0
                .iter()
                .find_map(|tri| {
                    let corners = [0, 1, 2].map(|i| point(g, tri[i]));
                    let [o, a, b] = corners;
                    let den = (a - o).perp_dot(b - o);
                    let x = (p - o).perp_dot(b - o) / den;
                    let y = (a - o).perp_dot(p - o) / den;
                    let weights = [1. - x - y, x, y];
                    if weights.iter().any(|&v| v < -0.00001) {
                        return None;
                    }
                    Some(std::array::from_fn(|i| {
                        let at = corners[i];
                        let w = weights[i] * 8.;
                        debug_assert!((w.round() - w).abs() < 0.00001);
                        16. * (at.y * 33. + at.x) + w.round()
                    }))
                })
                .expect("every terrain vertex lies within its parent patch");
            g.vertices[id as usize].normal = packed;
        }
    }
}

impl Meshes {
    pub fn make() -> Self {
        let mut g = Geometry::default();
        let spans = array::from_fn(|i| {
            let start = g.indices.len() as u32;
            match i {
                0..=3 => g.patch(1 << i),
                4 => g.block(None),
                5 => g.block(Some(0.5)),
                6 => g.block(Some(0.19)),
                7 => g.cylinder(),
                8 | 9 => g.canopy(),
                10 => g.crown(vec3(0., 0.54, 0.), vec3(0.49, 0.48, 0.49), 3, 5, 54),
                11 => g.sedan(),
                12 | 13 => g.tree(i == 13),
                14 => g.outcrop(),
                15 => g.scrub(),
                16 => g.grass(),
                _ => g.face(
                    &[
                        vec3(-0.5, 0., -0.5),
                        vec3(0.5, 0., -0.5),
                        vec3(0.5, 0., 0.5),
                        vec3(-0.5, 0., 0.5),
                    ],
                    Vec3::Y,
                ),
            }
            start..g.indices.len() as u32
        });
        parent_samples(&mut g, &spans);
        Self {
            vertices: g.vertices,
            indices: g.indices,
            spans,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn morph_weights_preserve_the_lattice_and_leave_borders_fixed() {
        let mesh = Meshes::make();
        assert_eq!(Instance::patch(Vec2::ZERO).color[0], 0.);
        for span in &mesh.spans[..3] {
            for &index in &mesh.indices[span.start as usize..span.end as usize] {
                let vertex = mesh.vertices[index as usize];
                let [x, _, z] = vertex.position;
                let mut sum = 0;
                let mut position = Vec2::ZERO;
                for code in vertex.normal {
                    let sample = code as u32 / 16;
                    let weight = code as u32 % 16;
                    assert!(sample < 33 * 33 && weight <= 8);
                    let corner = Vec2::new((sample % 33) as f32, (sample / 33) as f32);
                    sum += weight;
                    position += corner * (weight as f32 / 8.);
                    if weight > 0 && (x == 0. || z == 0. || x == 32. || z == 32.) {
                        assert_eq!(corner, Vec2::new(x, z));
                        assert_eq!(weight, 8);
                    }
                }
                assert_eq!(sum, 8);
                assert_eq!(position, Vec2::new(x, z));
            }
        }
    }
    #[test]
    fn patch_boundaries_are_identical_and_triangles_have_area() {
        let mesh = Meshes::make();
        for span in &mesh.spans[..4] {
            let mut outline = std::collections::BTreeSet::new();
            let mut area = 0.;
            for tri in mesh.indices[span.start as usize..span.end as usize]
                .as_chunks::<3>()
                .0
            {
                let [a, b, c] =
                    [0, 1, 2].map(|j| Vec3::from(mesh.vertices[tri[j] as usize].position));
                for v in [a, b, c] {
                    if v.x == 0. || v.x == 32. || v.z == 0. || v.z == 32. {
                        outline.insert((v.x as i32, v.z as i32));
                    }
                }
                let ar = (b - a).cross(c - a).y * 0.5;
                assert!(ar > 0.);
                area += ar;
            }
            assert_eq!(outline.len(), 128);
            assert_eq!(area, 1024.);
        }
    }
}
