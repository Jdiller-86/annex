//! Distant, non-buildable scenery. The inner ring reuses every 8 m sample
//! on the survey boundary. Outer rings thin out geometrically toward the
//! horizon. One static draw includes the continuation of the sea surface.
use crate::land::horizon::{RINGS, perimeter};
use crate::land::{GRID, HALF, Land, Watershed, world};
use bytemuck::{Pod, Zeroable};
#[cfg(test)]
use glam::vec2;
use glam::{Vec2, Vec3};
use wgpu::{
    Buffer, BufferUsages, Device, IndexFormat, RenderPass,
    util::{BufferInitDescriptor, DeviceExt},
};

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Point {
    position: Vec3,
    // X and Z components of a unit normal and terrain moisture. Negative
    // moisture marks the separate sea plane.
    surface: [f32; 3],
}

#[derive(Default)]
struct Mesh {
    vertices: Vec<Point>,
    indices: Vec<u32>,
    previous: Option<(u32, u32)>,
}

impl Mesh {
    fn ring(&mut self, r: f32, n: u32, mut sample: impl FnMut(Vec2) -> [f32; 4]) {
        let start = self.vertices.len() as u32;
        for side in 0..4 {
            for j in 0..n {
                let p = perimeter(r, side, j, n);
                let [h, nx, nz, wet] = sample(p);
                self.vertices.push(Point {
                    position: world(p, h),
                    surface: [nx, nz, wet],
                });
            }
        }
        if let Some((inner, count)) = self.previous {
            let ratio = count / n;
            debug_assert!(count == n || count == n * 2);
            for i in 0..4 * n {
                let a = inner + i * ratio;
                let b = start + i;
                let c = inner + (i + 1) % (4 * n) * ratio;
                let d = start + (i + 1) % (4 * n);
                if ratio == 2 {
                    self.indices.extend([a, a + 1, b, a + 1, d, b, a + 1, c, d]);
                } else {
                    self.indices.extend([a, c, b, c, d, b]);
                }
            }
        }
        self.previous = Some((start, n));
    }

    fn generate(land: &Land) -> Self {
        let mut mesh = Self::default();
        let watershed = Watershed::new(land.seed, land.terrain);
        let edge = GRID as u32 - 1;
        mesh.ring(HALF, edge, |p| land.sample(p));
        let mut radius = HALF;
        // Keep the tributaries continuous in the survey view. A full
        // 64 m ring still samples both sides of the smallest channel.
        for (n, steps, stride) in RINGS {
            for _ in 0..steps {
                radius += stride;
                mesh.ring(radius, n, |p| watershed.sample(p));
            }
        }
        let mut normals = vec![Vec3::ZERO; mesh.vertices.len()];
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|k| mesh.vertices[k as usize].position);
            let normal = (b - a).cross(c - a);
            for &k in tri {
                normals[k as usize] += normal;
            }
        }
        for (point, n) in mesh
            .vertices
            .iter_mut()
            .zip(normals)
            .skip((4 * edge) as usize)
        {
            let unit = n.normalize();
            point.surface[0] = unit.x;
            point.surface[1] = unit.z;
        }
        mesh.previous = None;
        for r in [HALF, radius] {
            mesh.ring(r, 1, |_| [0., 0., 0., -1.]);
        }
        mesh
    }
}

pub(super) struct Surround {
    vertices: Buffer,
    indices: Buffer,
    len: u32,
}

impl Surround {
    pub(super) fn new(device: &Device, land: &Land) -> Self {
        let mesh = Mesh::generate(land);
        let upload = |contents: &[u8], usage| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some("landscape beyond the city limits"),
                contents,
                usage,
            })
        };
        Self {
            vertices: upload(bytemuck::cast_slice(&mesh.vertices), BufferUsages::VERTEX),
            indices: upload(bytemuck::cast_slice(&mesh.indices), BufferUsages::INDEX),
            len: mesh.indices.len() as u32,
        }
    }
    pub(super) fn draw(&self, pass: &mut RenderPass<'_>, stats: &mut super::Counts) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.len, 0, 0..1);
        stats.draws += 1;
        stats.triangles += self.len as usize / 3;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rings_match_the_map_and_have_no_internal_boundary() {
        use std::collections::HashMap;
        let land = Land::generate(1764);
        let mesh = Mesh::generate(&land);
        let n = (GRID - 1) * 4;
        for p in &mesh.vertices[..n] {
            let pos = vec2(p.position.x, p.position.z);
            assert_eq!(pos.abs().max_element(), HALF);
            assert_eq!(land.height(pos), p.position.y);
        }
        // Both regular quads and the three-triangle joins between
        // resolutions must agree with the surface carrying regional roads.
        let mut heights = crate::land::horizon::Ground::new(&land);
        for tri in mesh.indices.as_chunks::<3>().0.iter().step_by(101) {
            let [a, b, c] = tri.map(|k| mesh.vertices[k as usize].position);
            let sample = (a + b + c) / 3.;
            if sample.x.abs().max(sample.z.abs()) <= HALF + 2350. {
                let p = vec2(sample.x, sample.z);
                let h = heights.height(p);
                assert!((sample.y - h).abs() < 0.01, "{p:?} {h} != {}", sample.y);
            }
        }
        let mut edges = HashMap::<(u32, u32), i32>::new();
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|k| mesh.vertices[k as usize].position);
            assert!((b - a).cross(c - a).y > 0.);
            for (s, t) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                *edges.entry((s.min(t), s.max(t))).or_default() += if s < t { 1 } else { -1 };
            }
        }
        // The only open edges belong to the map perimeter, the far
        // horizon, or the inner and outer boundaries of the water quad.
        let open = edges.values().filter(|v| **v != 0).count();
        assert_eq!(open, n + 4 * 80 + 8);
    }
}
