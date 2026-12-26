use crate::camera::View;
use crate::land::{CHUNK, COUNT, Land, SIZE, chunk_center, hash, noise, random, world};
use crate::mesh::{Batches, Instance, PATCHES, Piece, Shape};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct Tree {
    data: Instance,
    pine: bool,
    pub cleared: bool,
}
impl Tree {
    pub fn point(&self) -> Vec2 {
        vec2(self.data.origin[0], self.data.origin[2])
    }
}

#[derive(Default)]
pub struct Chunk {
    pub trees: Vec<Tree>,
    pub parts: Vec<Piece>,
    pub buildings: Vec<Piece>,
}

pub struct Scene {
    pub chunks: Vec<Chunk>,
    pub revision: u64,
}

impl Scene {
    pub fn grow(land: &Land) -> Self {
        let mut chunks = Vec::with_capacity(COUNT * COUNT);
        for k in 0..COUNT * COUNT {
            let mut chunk = Chunk::default();
            let corner = chunk_center(k) - CHUNK * 0.5;
            for i in 0..400 {
                let id = hash(land.seed ^ (k * 400 + i) as u32);
                let r = |salt| random(id ^ salt);
                let p = corner
                    + (vec2((i % 20) as f32, (i / 20) as f32) + vec2(r(1), r(2))) * CHUNK / 20.;
                let [h, nx, nz, wet] = land.sample(p);
                if !(1.25..410.).contains(&h) || nx * nx + nz * nz > 0.49 {
                    continue;
                }
                let thicket = 0.49 * noise(p / 245., land.seed ^ 140)
                    + 0.30 * noise(p / 71., land.seed ^ 29)
                    + 0.21 * wet;
                let density = 0.012 + ((thicket - 0.51) * 3.3).clamp(0., 0.93);
                if r(3) > density {
                    continue;
                }
                let pine = r(4) < (h * 0.002 + 0.76 - 0.9 * wet).clamp(0.05, 0.99);
                let height = if pine {
                    11. + r(5) * 15.
                } else {
                    6.5 + r(5) * 11.
                };
                let width = height * (if pine { 0.35 } else { 0.66 } + r(6) * 0.25);
                let color = if pine {
                    vec3(0.15, 0.28, 0.21).lerp(vec3(0.29, 0.38, 0.22), r(7))
                } else {
                    vec3(0.20, 0.34, 0.14).lerp(vec3(0.48, 0.56, 0.18), r(7))
                } * (0.83 + 0.34 * r(8));
                let data = Instance::new(
                    world(p, h - 0.6),
                    vec3(width, height, width),
                    r(11) * TAU,
                    if pine { 1.1 } else { 1. },
                    color,
                    r(12),
                );
                chunk.trees.push(Tree {
                    data,
                    pine,
                    cleared: false,
                });
            }
            chunks.push(chunk);
        }
        Self {
            chunks,
            revision: 1,
        }
    }

    pub fn build(&self, land: &Land, view: &View, out: &mut Batches) {
        out.clear();
        for (k, chunk) in self.chunks.iter().enumerate() {
            let center = chunk_center(k);
            let bounds = land.bounds[k];
            let visible = view.chunk_visible(center, bounds);
            // Include nearby offscreen casters and tall buildings on the edge.
            let d = view
                .eye
                .distance(world(center, (bounds[0] + bounds[1]) * 0.5));
            if !visible
                && d > 580.
                && ((chunk.parts.is_empty() && chunk.buildings.is_empty())
                    || !view.visible(world(center, bounds[1] + 85.), 335.))
            {
                continue;
            }
            out.chunks += 1;
            let level = if d < 920. {
                0
            } else if d < 2050. {
                1
            } else if d < 4500. {
                2
            } else {
                3
            };
            out.add(PATCHES[level], Instance::patch(center - CHUNK * 0.5));
            out.extend(&chunk.parts, (d - 245.).max(0.));
            out.extend(&chunk.buildings, (d - 245.).max(0.));
            for tree in &chunk.trees {
                if tree.cleared {
                    continue;
                }
                let inst = tree.data;
                let fraction = inst.color[3];
                if d > 2500. + fraction * 9600. && fraction < 0.76 {
                    continue;
                }
                if d < 550. && inst.scale[1] > 6. {
                    let [x, h, z, a] = inst.origin;
                    let [w, y, _, _] = inst.scale;
                    out.add(
                        Shape::Tube,
                        Instance::new(
                            vec3(x, h - 1., z),
                            vec3(0.052 * w, y * 0.64 + 1., 0.052 * w),
                            a,
                            0.,
                            vec3(0.29, 0.22, 0.17),
                            0.,
                        ),
                    );
                }
                if d < 1320. + fraction * 950. {
                    out.add(if tree.pine { Shape::Pine } else { Shape::Crown }, inst);
                } else {
                    let mut proxy = inst;
                    proxy.scale[3] = 1.5;
                    let scale = 1. + 0.52 * ((d - 2500.) / 8000.).clamp(0., 1.);
                    proxy.scale[0] *= scale;
                    proxy.scale[2] *= scale;
                    out.add(Shape::Grove, proxy);
                }
            }
        }
        out.add(
            Shape::Water,
            Instance::new(Vec3::ZERO, vec3(SIZE, 1., SIZE), 0., 2., Vec3::ONE, 0.),
        );
    }
}
