pub(crate) mod fabric;
mod garden;
mod ground;
#[cfg(test)]
mod profile;
use crate::camera::{Lens, View};
use crate::foliage::Species;
use crate::land::{CHUNK, COUNT, Land, SIZE, chunk_center, hash, noise, random, world};
use crate::mesh::{Batches, Instance, PATCHES, Piece, Shape};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct Tree {
    data: Instance,
    pub cleared: bool,
    paved: bool,
}
impl Tree {
    pub fn at(&self) -> Vec2 {
        vec2(self.data.origin[0], self.data.origin[2])
    }
    pub(crate) fn plant(p: Vec2, h: f32, wet: f32, id: u32) -> Self {
        let r = |salt| random(id ^ salt);
        // Trees keep company with their own kind, in stands that merge.
        let stand = noise(p / 210., 6151) - 0.5;
        let grove = noise(p / 96., 7043);
        let conifer = r(4) < (h * 0.0021 + 0.60 - 0.62 * wet + 1.5 * stand).clamp(0.03, 0.97);
        let species = match (conifer, r(9)) {
            (true, v) if v < 0.10 + 1.1 * (grove - 0.52).max(0.) - h * 0.0012 => Species::Pine,
            (true, _) => Species::Fir,
            (false, v) if v < 0.14 + 2.2 * (grove - 0.50).max(0.) => Species::Birch,
            (false, _) => Species::Oak,
        };
        // Squaring the draw leaves a few veterans above an even canopy.
        let tall = r(5) * r(5) * 0.7 + r(5) * 0.3;
        let (height, girth) = match species {
            Species::Oak => (9.5 + 9. * tall, 0.74 + 0.30 * r(6)),
            Species::Birch => (11. + 9. * tall, 0.46 + 0.16 * r(6)),
            Species::Fir => (13. + 17. * tall, 0.31 + 0.19 * r(6)),
            Species::Pine => (13. + 11. * tall, 0.52 + 0.20 * r(6)),
        };
        let width = height * girth;
        let (dark, pale) = match species {
            Species::Oak => (vec3(0.215, 0.300, 0.150), vec3(0.360, 0.405, 0.185)),
            Species::Birch => (vec3(0.310, 0.395, 0.175), vec3(0.455, 0.500, 0.225)),
            Species::Fir => (vec3(0.150, 0.240, 0.175), vec3(0.235, 0.315, 0.205)),
            Species::Pine => (vec3(0.215, 0.295, 0.175), vec3(0.315, 0.365, 0.205)),
        };
        let color = dark.lerp(pale, r(7)) * (0.86 + 0.26 * r(8));
        let mut data = Instance::new(
            world(p, h - 0.6),
            vec3(width, height, width),
            r(11) * TAU,
            species.material(),
            color,
            r(12),
        );
        // The canopy thins with distance. Each tree's seed sets its fade range.
        let fraction = data.color[3];
        if fraction < 0.76 {
            data.lod_end = 2850. + fraction * 10_200.;
        }
        Self {
            data,
            cleared: false,
            paved: false,
        }
    }

    fn scale(&mut self, factor: f32) {
        for side in &mut self.data.scale[..3] {
            *side *= factor;
        }
    }

    pub(crate) fn draw(&self, out: &mut Batches, eye: Lens, range: f32) {
        let mut tree = self.data;
        tree.lod_end = range;
        out.tree(Shape::Crown, tree, eye);
    }

    pub fn point(&self) -> Vec2 {
        vec2(self.data.origin[0], self.data.origin[2])
    }
}

/// The zoning stage determines a parcel's ground use, independent of
/// whether its first visible part is lawn, scaffolding or a paved court.
#[derive(Debug, PartialEq, Clone)]
pub(crate) struct LotRun {
    pub id: usize,
    pub length: usize,
    pub ground: fabric::Ground,
}

#[derive(Default)]
pub struct Chunk {
    pub trees: Vec<Tree>,
    pub construction: [u16; 16],
    garden: garden::Garden,
    /// Built-up ground in 4 m cells. The renderer compares the allocation.
    pub(crate) paving: Option<fabric::Paving>,
    pub(crate) decks: Vec<crate::camera::Deck>,
    pub parts: Vec<Piece>,
    pub buildings: Vec<Piece>,
    /// Parcel IDs and their consecutive piece counts. Civic buildings follow the last parcel.
    pub(crate) lot_runs: Vec<LotRun>,
}

impl Chunk {
    pub(crate) fn reset_garden(&mut self) {
        self.garden = Default::default();
    }
    #[cfg(test)]
    pub(crate) fn same_garden(&self, other: &Self) -> bool {
        self.garden == other.garden
    }

    /// The traffic map keeps parcels and building footprints, but a tower must
    /// never occlude the road the player is trying to widen. Each group starts
    /// with a site pad, followed by architecture carrying the same lookup ID.
    fn footprints(&self, out: &mut Batches) {
        for site in self.buildings.chunk_by(|a, b| a.data.tag == b.data.tag) {
            let pad = site[0].data;
            out.add(Shape::Box, pad);
            if let Some(p) = site.iter().find(|p| {
                p.shape == Shape::Box
                    && (3.0..4.0).contains(&p.data.scale[3])
                    && p.data.scale[0] > 4.
            }) {
                let mut mass = p.data;
                mass.origin[1] = pad.origin[1] + pad.scale[1];
                mass.scale[1] = 2.5;
                mass.scale[3] = 0.;
                mass.color = [0.51, 0.50, 0.48, 1.];
                out.add(Shape::Box, mass);
            }
        }
    }
}

/// Reusable staging storage per chunk. Back buffers have no references
/// into the city and are published together before any ID-changing edit.
#[derive(Default)]
pub(crate) struct NewBuildings {
    pub pieces: Vec<Piece>,
    pub runs: Vec<LotRun>,
    pub paving: bool,
    pub ready: bool,
}

pub struct Scene {
    pub(crate) growth: Vec<NewBuildings>,
    pub(crate) growing: bool,
    pub chunks: Vec<Chunk>,
    pub revision: u64,
    pub(crate) style_queue: Vec<usize>,
    pub(crate) has_flyover: bool,
    pub(crate) reaches: Vec<fabric::Reach>,
}

// Broad phase includes the full patch diagonal radius and height, so
// per-part shader fades finish before the renderer retires a group.
pub const PART_MARGIN: f32 = 245.;
pub const LAND_RANGES: [f32; 3] = [920., 2050., 4500.];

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
                let density = land.woodland(p, wet);
                if r(3) > density {
                    continue;
                }
                let mut tree = Tree::plant(p, h, wet, id);
                // Saplings fill the margin of a wood. The old trees behind
                // them close the canopy, and lone trees spread out.
                let age = if density > 0.8 {
                    1. + 0.18 * r(15)
                } else if density > 0.05 {
                    0.52 + 0.44 * r(15) + 0.16 * density
                } else {
                    0.70 + 0.42 * r(15)
                };
                tree.scale(age);
                chunk.trees.push(tree);
            }
            chunks.push(chunk);
        }
        Self {
            chunks,
            growth: Vec::new(),
            growing: false,
            revision: 1,
            style_queue: Vec::new(),
            has_flyover: false,
            reaches: Vec::new(),
        }
    }

    pub fn build(&self, land: &Land, view: &View, out: &mut Batches, traffic: bool) {
        out.clear();
        for (k, chunk) in self.chunks.iter().enumerate() {
            let center = chunk_center(k);
            let bounds = land.bounds[k];
            let visible = view.chunk_visible(center, bounds);
            // Include nearby offscreen casters and tall buildings on the edge.
            let middle = world(center, (bounds[0] + bounds[1]) * 0.5);
            let d = view.lens.distance(middle);
            if !visible
                && view.eye.distance_squared(middle) > 580. * 580.
                && ((chunk.parts.is_empty() && chunk.buildings.is_empty())
                    || !view.visible(world(center, bounds[1] + 85.), 335.))
            {
                continue;
            }
            out.chunks += 1;
            // Keep engineered ground in lockstep with the exact surface used
            // by roads and foundations, even at an oblique long distance.
            let occupied = chunk.construction.iter().any(|&row| row != 0);
            let thresholds = LAND_RANGES;
            let level = if occupied {
                0
            } else {
                thresholds.partition_point(|&v| v <= d)
            };
            let mut patch = Instance::patch(center - CHUNK * 0.5);
            if !occupied && level < 3 {
                patch.color[0] = thresholds[level];
                patch.color[1] = 0.5 * (bounds[0] + bounds[1]);
            }
            out.add(PATCHES[level], patch);
            out.extend(&chunk.parts, (d - PART_MARGIN).max(0.), view.lens);
            if traffic {
                chunk.footprints(out);
                continue;
            }
            out.extend(&chunk.buildings, (d - PART_MARGIN).max(0.), view.lens);
            if occupied && d < 3000. {
                chunk.garden.draw(k, chunk, land, view.lens, out);
            }
            if d < 720. || (visible && d < 1000. && bounds[1] - bounds[0] > 220.) {
                chunk.ground_cover(k, land, view, out);
            }
            // Widen the remaining crowns as they approach a pixel in size.
            let scale = 1. + 0.48 * ((d - 2500.) / 8000.).clamp(0., 1.);
            for tree in &chunk.trees {
                if tree.cleared || tree.paved || d > tree.data.lod_end + 251. {
                    continue;
                }
                let mut inst = tree.data;
                inst.scale[0] *= scale;
                inst.scale[2] *= scale;
                out.tree(Shape::Crown, inst, view.lens);
            }
        }
        out.add(
            Shape::Water,
            Instance::new(Vec3::ZERO, vec3(SIZE, 1., SIZE), 0., 2., Vec3::ONE, 0.),
        );
    }
}

/// Intersect a ray with a centered box. Axes parallel to the slab are common
/// when the user faces straight down a street, including exactly on its edge.
fn slab(origin: Vec3, dir: Vec3, half: Vec3, limit: f32) -> Option<f32> {
    let mut start = 0f32;
    let mut end = limit;
    for axis in 0..3 {
        if dir[axis].abs() < 1e-7 {
            if origin[axis].abs() > half[axis] {
                return None;
            }
            continue;
        }
        let a = (-half[axis] - origin[axis]) / dir[axis];
        let b = (half[axis] - origin[axis]) / dir[axis];
        start = start.max(a.min(b));
        end = end.min(a.max(b));
        if end < start {
            return None;
        }
    }
    Some(start)
}

impl Scene {
    /// Pick the nearest raised deck or visible parcel. A terrain-only
    /// cast can select an unrelated street behind the elevated structure.
    pub fn pick_structure(
        &self,
        city: &crate::city::City,
        land: &Land,
        view: &View,
        ray: Vec3,
        mut limit: f32,
        deck_only: bool,
    ) -> Option<Vec2> {
        use crate::overlay::{LOTS, ROADS, SITES};
        let mut best = None;
        for (k, chunk) in self.chunks.iter().enumerate() {
            if (deck_only || chunk.buildings.is_empty())
                && (!self.has_flyover || chunk.parts.is_empty())
            {
                continue;
            }
            let [low, high] = land.bounds[k];
            let h = (high - low + 200.) * 0.5;
            let center = world(chunk_center(k), low + h - 8.);
            let side = CHUNK * 0.5 + 98.;
            if slab(view.eye - center, ray, vec3(side, h, side), limit).is_none() {
                continue;
            }
            if self.has_flyover {
                for p in &chunk.parts {
                    let [w, height, d, kind] = p.data.scale;
                    if kind != 7. {
                        continue;
                    }
                    let Some(id) = p.data.tag.checked_sub(ROADS) else {
                        continue;
                    };
                    let edge = city.roads.edges[id as usize];
                    if !edge.raised() {
                        continue;
                    }
                    // Undo the vertex shear before intersecting this deck.
                    // A terrain ray alone can select a distant lot behind it.
                    let [x, y, z, yaw] = p.data.origin;
                    let (s, c) = yaw.sin_cos();
                    let local = |v: Vec3| {
                        let along = c * v.x + s * v.z;
                        vec3(along, v.y - along * p.data.color[3], c * v.z - s * v.x)
                    };
                    let delta = view.eye - vec3(x, y + height * 0.5, z);
                    if let Some(t) = slab(local(delta), local(ray), vec3(w, height, d) * 0.5, limit)
                        && t >= view.near
                    {
                        let [a, b] = city.roads.ends(edge);
                        let hit = view.eye + ray * t;
                        best = Some(crate::road::project(vec2(hit.x, hit.z), a, b));
                        limit = t;
                    }
                }
            }
            if deck_only {
                continue;
            }
            for piece in &chunk.buildings {
                if matches!(piece.shape, Shape::Crown | Shape::Pine) {
                    continue;
                }
                let [x, y, z, angle] = piece.data.origin;
                let [w, height, d, _] = piece.data.scale;
                let pos = vec3(x, y + height * 0.5, z);
                let delta = view.eye - pos;
                let end = piece.max_distance / view.lens.scale;
                if delta.length_squared() > (end + w + d + height).powi(2) {
                    continue;
                }
                let (sin, cos) = angle.sin_cos();
                let rotate = |v: Vec3| vec3(cos * v.x + sin * v.z, v.y, -sin * v.x + cos * v.z);
                if let Some(t) = slab(rotate(delta), rotate(ray), vec3(w, height, d) * 0.5, limit) {
                    if t < view.near || t > end {
                        continue;
                    }
                    let id = piece.data.tag;
                    let spot = if id >= SITES {
                        city.sites.get((id - SITES) as usize).map(|s| s.parcel.pos)
                    } else if id >= LOTS {
                        city.lots.get((id - LOTS) as usize).map(|l| l.parcel.pos)
                    } else {
                        None
                    };
                    if spot.is_some() {
                        best = spot;
                        limit = t;
                    }
                }
            }
        }
        best
    }
}
