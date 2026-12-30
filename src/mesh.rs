//! Original unit meshes. Instances use metres, a bottom pivot and yaw in the XZ plane.
mod attic;
mod crane;
mod garden;
#[cfg(feature = "households")]
pub(crate) mod home;
mod pedestrian;
mod stone;
pub(crate) mod street;
pub(crate) use stone::STONE_RADIUS;
mod tree;
mod vehicle;
use crate::camera::Lens;
use crate::foliage::Species;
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

macro_rules! shapes {
    ($($(#[$gate:meta])* $name:ident),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        // Keep the instance, visibility range and fitting hints in one
        // 64-byte Piece. Shape IDs are internal indices, never serialized.
        #[repr(u8)]
        pub enum Shape { $($(#[$gate])* $name),+ }
        pub const SHAPES: usize = Shape::Water as usize + 1;
        const ORDER: [Shape;SHAPES]=[$($(#[$gate])* Shape::$name),+];
    };
}

// Vertex spans, batches and draw submission share this order. Cutout
// foliage occupies one range from Crown through Scrub. Short meadow
// grass, markings and water follow the shadow casters. Terrain comes first.
shapes! {
    Patch0,Patch1,Patch2,Patch3,Wall,Shell,Entrances,Portals,Lobby,
    Slab,Metal,Pavement,Street,Box,Gable,Hip,Gambrel,Saltbox,Dutch,Jerkinhead,ShedRoof,Mansard,Spire,Lantern,Tunnel,RoofBay,
    Bay,Turret,Belfry,ChimneyCap,Parasol,Bistro,GardenSeat,Vegetables,Hedge,Vine,Balustrade,Spindles,Tube,
    StreetLamp,FarStreetLamp,Signal,FarSignal,Crown,Pine,OakDetail,BirchDetail,FirDetail,PineDetail,Scrub,
    Sedan,Outcrop,Boulder,PondStone,
    Grass, Estate, Delivery, Coach, FarSedan, FarEstate, FarDelivery, FarCoach, Pedestrian, CropRow, Crane, Ground, Meadow,
    #[cfg(feature="households")] HomeBox,
    #[cfg(feature="households")] HomeBevel,
    #[cfg(feature="households")] HomePad,
    #[cfg(feature="households")] HomeOrb,
    #[cfg(feature="households")] HomeDrum,
    #[cfg(feature="households")] HomeTaper,
    #[cfg(feature="households")] HomeLimb,
    #[cfg(feature="households")] HomeLoop,
    #[cfg(feature="households")] HomeTurned,
    #[cfg(feature="households")] HomePeg,
    #[cfg(feature="households")] HomeShade,
    #[cfg(feature="households")] HomeDome,
    #[cfg(feature="households")] HomeCone,
    #[cfg(feature="households")] HomeGourd,
    #[cfg(feature="households")] HomeUrn,
    #[cfg(feature="households")] HomeBasin,
    #[cfg(feature="households")] HomeBobbin,
    #[cfg(feature="households")] HomeFluted,
    #[cfg(feature="households")] HomePleated,
    #[cfg(feature="households")] HomeDonut,
    #[cfg(feature="households")] HomeBarrel,
    #[cfg(feature="households")] HomeBow,
    #[cfg(feature="households")] HomeArch,
    #[cfg(feature="households")] HomeWedge,
    #[cfg(feature="households")] HomePillow,
    #[cfg(feature="households")] HomeCover,
    #[cfg(feature="households")] HomeShell,
    #[cfg(feature="households")] HomeDrape,
    #[cfg(feature="households")] HomeTuft,
    #[cfg(feature="households")] HomeFrond,
    #[cfg(feature="households")] HomeBroad,
    #[cfg(feature="households")] HomeBlades,
    #[cfg(feature="households")] HomeGuitar,
    #[cfg(feature="households")] HomeViolin,
    #[cfg(feature="households")] HomeBloom,
    // Draw architectural glazing once the city and sky are complete.
    #[cfg(feature="households")] HomePane,
    MapPlot, Markings, Water,
}
/// Number of subdivisions per side of the terrain-following cover mesh.
pub const COVER_CELLS: usize = 8;
pub const PATCHES: [Shape; 4] = [Shape::Patch0, Shape::Patch1, Shape::Patch2, Shape::Patch3];

impl Shape {
    /// Keep silhouettes, signal phases and lamp sources at a distance.
    pub(crate) fn at_distance(self, squared: f32) -> Self {
        // A car covers barely thirty pixels here.
        if squared < 235. * 235. {
            return self;
        }
        match self {
            Self::Signal => Self::FarSignal,
            Self::StreetLamp => Self::FarStreetLamp,
            Self::Sedan => Self::FarSedan,
            Self::Estate => Self::FarEstate,
            Self::Delivery => Self::FarDelivery,
            Self::Coach if squared > 420. * 420. => Self::FarCoach,
            _ => self,
        }
    }
}

/// Assembly hints for the terrain fit. They stay on the CPU, in the
/// alignment space beside the shape and the drape flag.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mount {
    Auto,
    /// Floor plan, reflection and level flags for the facade only.
    Drawing(u8),
    /// The actual volume, sill or footing of a projecting front room.
    Projection,
    /// A works entrance, in 256ths of the front wall's width from the left.
    Staff(u8),
    /// The address footprint is for picking and data colours only.
    /// In the normal world the terrain itself owns the entire surface.
    Plot,
    /// A feathered finish on the terrain with no depth or shadow of its own.
    Paint,
    Level,
    /// A porch with a horizontal finish and a skirt extending to grade.
    Porch,
    /// A level turning space between a door and its first step.
    Landing,
    /// The first kit treads mark the centreline of the walk. Refit at grade.
    Tread,
    /// Only a walking route can turn into a stair where it meets the road.
    Walk,
    /// A driveway can spread the rise across its parking bay.
    Drive,
    /// A garden terrace draped below the back door.
    Terrace,
    /// An overhanging fitting that follows the nearest wall's floor.
    Wall,
    /// Offset back to an already fitted canopy or lintel in this kit.
    Support(u8),
}

#[derive(Clone, Copy)]
pub struct Piece {
    pub shape: Shape,
    pub data: Instance,
    pub max_distance: f32,
    pub mount: Mount,
    // Keep the frequently traversed piece within one 64-byte cache line.
    flags: u8,
}
impl Piece {
    const DRAPED: u8 = 1;
    #[cfg(feature = "households")]
    const PORCH: u8 = 2;
    /// Follow the ground at every corner instead of at the pivot alone.
    pub fn draped(&self) -> bool {
        self.flags & Self::DRAPED != 0
    }
    pub fn set_draped(&mut self, yes: bool) {
        self.flags = (self.flags & !Self::DRAPED) | u8::from(yes);
    }
    /// The fittings follow their own landing even after a wall is rebuilt.
    #[cfg(feature = "households")]
    pub fn porch_fitting(&self) -> bool {
        self.flags & Self::PORCH != 0
    }
    #[cfg(feature = "households")]
    pub fn mark_porch(&mut self) {
        self.flags |= Self::PORCH;
    }

    pub fn new(shape: Shape, data: Instance, max_distance: f32) -> Self {
        Self {
            shape,
            data,
            max_distance,
            flags: 0,
            mount: Mount::Auto,
        }
    }
    pub fn staff_offset(&self) -> Option<f32> {
        match self.mount {
            Mount::Staff(at) => Some(self.data.scale[0] * (f32::from(at) / 256. - 0.5)),
            _ => None,
        }
    }

    /// At close range the ground storey includes recessed doors. The
    /// surrounding floors and construction cutaways keep their closed box.
    pub fn near_wall(&self) -> Option<Shape> {
        match (self.shape, self.mount) {
            (Shape::Shell, Mount::Drawing(_)) => Some(Shape::Entrances),
            // Even the short school wing stays opaque throughout the
            // 670 m entrance band. It can fade as a box beyond it.
            (Shape::Box, _)
                if self.max_distance >= crate::architecture::BLOCK
                    && matches!(
                        self.data.scale[3],
                        crate::architecture::LOBBY
                            | crate::architecture::SCHOOL_EXIT
                            | crate::architecture::GLAZED_LOBBY
                    ) =>
            {
                Some(Shape::Lobby)
            }
            (Shape::Box, Mount::Staff(_)) if self.max_distance >= crate::architecture::BLOCK => {
                Some(Shape::Lobby)
            }
            (Shape::Box, Mount::Drawing(0..=127))
                if self.max_distance >= crate::construction::FAR =>
            {
                Some(Shape::Portals)
            }
            _ => None,
        }
    }

    /// The instance as drawn. A draped part carries a negative range.
    pub fn instance(&self, range: f32) -> Instance {
        let mut data = self.data;
        data.lod_end = if self.draped() { -range } else { range };
        if let Mount::Drawing(sheet) = self.mount {
            // Parcel IDs occupy the low 17 bits. Do not touch the source
            // tag used by picking or the high site ID used by services.
            debug_assert!(data.tag < crate::overlay::ROADS);
            // Bit 26 identifies a detached design. Its last drawing
            // flag reserves the closed front bays for the return wing.
            let class = if self.shape == Shape::Shell { 3 } else { 1 };
            data.tag |= (class << 25) | (u32::from(sheet) << 17);
        } else if let Mount::Staff(at) = self.mount {
            debug_assert!(data.tag < crate::overlay::ROADS);
            data.tag |= (2 << 25) | (u32::from(at) << 17);
        }
        data
    }
}

/// Leave out the trees which stand between the eye and an open room.
#[derive(Clone)]
pub struct Clearing {
    pub eye: Vec3,
    pub floor: std::sync::Arc<[Vec3]>,
}
impl Clearing {
    pub fn hides(&self, tree: &Instance) -> bool {
        let base = Vec3::from_slice(&tree.origin);
        let [w, h, d, _] = tree.scale;
        let reach = w.max(d) * 0.46;
        // Only the immediate surroundings can cover the room.
        let near = |p: &Vec3| (base.x - p.x).abs().max((base.z - p.z).abs()) < 60.;
        if !self.floor.first().is_some_and(near) {
            return false;
        }
        let to = base - self.eye;
        self.floor.iter().any(|&p| {
            let ray = p - self.eye;
            let flat = ray.x * ray.x + ray.z * ray.z;
            let t = (to.x * ray.x + to.z * ray.z) / flat.max(0.01);
            let gap = to - ray * t;
            t > 0. && t < 1. && gap.x * gap.x + gap.z * gap.z < reach * reach && gap.y + h > 0.
        })
    }
}

pub struct Batches {
    pub clearing: Option<Clearing>,
    pub groups: [Vec<Instance>; SHAPES],
    /// Shadow casters outside the view are uploaded after each visible range.
    casters: [Vec<Instance>; SHAPES],
    pub wakes: Vec<Instance>,
    /// People, with a turn, a place and a highlight.
    #[cfg(feature = "households")]
    pub figures: Vec<(crate::life::figure::Figure, glam::Quat, Vec3, Option<Vec3>)>,
    #[cfg(feature = "households")]
    pub lamps: Vec<(Vec3, f32)>,
    #[cfg(feature = "households")]
    pub indoors: Option<std::sync::Arc<crate::life::light::Indoors>>,
    /// Show the tiles of the floor while building.
    #[cfg(feature = "households")]
    pub grid: bool,
}
impl Default for Batches {
    fn default() -> Self {
        Self {
            clearing: None,
            groups: array::from_fn(|_| Vec::new()),
            casters: array::from_fn(|_| Vec::new()),
            wakes: Vec::new(),
            #[cfg(feature = "households")]
            figures: Vec::new(),
            #[cfg(feature = "households")]
            lamps: Vec::new(),
            #[cfg(feature = "households")]
            indoors: None,
            #[cfg(feature = "households")]
            grid: false,
        }
    }
}
impl Batches {
    pub fn clear(&mut self) {
        self.groups.iter_mut().for_each(Vec::clear);
        self.casters.iter_mut().for_each(Vec::clear);
        self.wakes.clear();
        #[cfg(feature = "households")]
        {
            self.figures.clear();
            self.lamps.clear();
            self.indoors = None;
        }
    }
    #[cfg(feature = "households")]
    pub fn unseen(&mut self, shape: Shape, part: Instance) {
        self.casters[shape as usize].push(part);
    }
    pub fn cast_only(&self, shape: usize) -> &[Instance] {
        &self.casters[shape]
    }
    pub fn separate_casters(&mut self, view: &crate::camera::View) {
        let range = view.range();
        if range > 550. {
            return;
        }
        // A portrait looks through a narrow angle, but may magnify half
        // a kilometre of streets. Only the light needs the rows behind us.
        // Include the entire motion-cache tolerance, a small orbit sweep
        // at distance, and the whole piece in any orientation. Keep grade
        // meshes and the road deck out of this pass: they follow the land.
        let pad = 9. + range * 0.055;
        let near = range <= 140.;
        let first = if near { Shape::Wall } else { Shape::OakDetail } as usize;
        let end = if near {
            Shape::Ground as usize
        } else {
            Shape::PineDetail as usize + 1
        };
        for (index, hidden) in self.casters.iter_mut().enumerate().take(end).skip(first) {
            if (Shape::Slab as usize..Shape::Box as usize).contains(&index) {
                continue;
            }
            let branches =
                (Shape::OakDetail as usize..=Shape::PineDetail as usize).contains(&index);
            self.groups[index].retain(|part| {
                let at = Vec3::from_slice(&part.origin);
                let [w, h, d, _] = part.scale;
                let (mid, radius) = if branches {
                    (at + Vec3::Y * (0.47 * h), 0.56 * h + 0.5 * w.max(d))
                } else {
                    (at, Vec3::new(w, h, d).length() + 2.)
                };
                let sweep = 0.057 * (mid - view.target).abs().max_element();
                let keep = view.visible(mid, pad + sweep + radius);
                if !keep {
                    hidden.push(*part);
                }
                keep
            });
        }
    }
    pub fn add(&mut self, shape: Shape, data: Instance) {
        self.groups[shape as usize].push(data);
    }
    pub fn tree(&mut self, shape: Shape, mut data: Instance, eye: Lens) {
        if self.clearing.as_ref().is_some_and(|c| c.hides(&data)) {
            return;
        }
        let limit = (data.scale[1] * 23.).clamp(40., 380.) * (0.91 + 0.18 * data.color[3]);
        // Render both representations only inside the shader's complementary
        // fade band. Pad for the camera-motion cache and crown radius.
        let d = eye.distance_squared(Vec3::from_slice(&data.origin[..3]));
        if d > (0.69 * limit - 5.).powi(2) {
            self.add(shape, data);
        }
        if d < (1.13 * limit + 5.).powi(2) {
            let species = Species::of(data.scale[3]);
            data.scale[3] = species.material() + 0.3;
            let branched = [
                Shape::OakDetail,
                Shape::BirchDetail,
                Shape::FirDetail,
                Shape::PineDetail,
            ];
            self.add(branched[species as usize], data);
        }
    }
    pub fn extend(&mut self, pieces: &[Piece], distance: f32, eye: Lens, plots: bool) {
        // A piece has faded out completely once it lies beyond its own range.
        // The view may move this much further before the batches are rebuilt.
        const PAD: f32 = 56.;
        // Framing distance already accounts for telephoto magnification.
        // All members of a roof assembly share one projected fade band.
        for piece in pieces {
            let end = eye.detail_end(piece.max_distance);
            if distance >= end || (!plots && piece.mount == Mount::Plot) {
                continue;
            }
            let [w, h, d, _] = piece.data.scale;
            let bound = end + PAD + w + h + d;
            let at = Vec3::from_slice(&piece.data.origin[..3]);
            let squared = eye.distance_squared(at);
            if squared <= bound * bound {
                if piece.shape == Shape::Water {
                    self.wakes.push(piece.data);
                } else if matches!(piece.shape, Shape::Crown | Shape::Pine) {
                    let mut tree = piece.data;
                    tree.lod_end = end;
                    self.tree(piece.shape, tree, eye);
                } else {
                    // Only fully opaque pieces may enter the pre-pass.
                    // Short wings fall back to the usual box before fading.
                    let shape = if piece.mount == Mount::Paint && !plots {
                        Shape::Markings
                    } else if piece.mount == Mount::Plot
                        && piece.shape == Shape::Ground
                        && piece.data.scale[3] != crate::construction::VACANT
                    {
                        Shape::MapPlot
                    } else if let Some(wall) = piece.near_wall()
                        && squared < eye.detail_end(670.).powi(2)
                    {
                        wall
                    } else if piece.shape == Shape::Hedge
                        && piece.mount == Mount::Wall
                        && squared < eye.detail_end(crate::architecture::JOINERY).powi(2)
                    {
                        Shape::Vine
                    } else if piece.shape == Shape::Box
                        && end >= crate::construction::FAR
                        && (3.0..4.0).contains(&piece.data.scale[3])
                    {
                        Shape::Wall
                    } else if piece.shape == Shape::Box {
                        // The most common finishes can skip the other material
                        // families altogether. Keep cutouts, lights and junctions
                        // in the general batch. Every finish keeps its own fade.
                        match piece.data.scale[3] {
                            0. => Shape::Slab,
                            4. => Shape::Metal,
                            11. => Shape::Pavement,
                            7. => Shape::Street,
                            _ => Shape::Box,
                        }
                    } else {
                        piece.shape.at_distance(squared)
                    };
                    let instance = piece.instance(end);
                    if shape == Shape::Mansard {
                        self.mansard_windows(instance, eye, squared);
                    }
                    self.add(shape, instance);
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

    /// A thin skin of square cells for ground which follows the land.
    fn sheet(&mut self, cells: usize) {
        let base = self.vertices.len() as u32;
        let row = cells as u32 + 1;
        for z in 0..=cells {
            for x in 0..=cells {
                self.vertices.push(Vertex {
                    position: [
                        x as f32 / cells as f32 - 0.5,
                        0.,
                        z as f32 / cells as f32 - 0.5,
                    ],
                    normal: [0., 1., 0.],
                });
            }
        }
        for z in 0..cells as u32 {
            for x in 0..cells as u32 {
                let a = base + z * row + x;
                self.indices
                    .extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
            }
        }
    }

    fn portals(&mut self, single: bool) {
        self.entrances(single);
        let a = vec3(-0.5, 0., -0.5);
        let b = vec3(0.5, 0., -0.5);
        let slab = [a, b, -a, -b];
        self.face(&slab, -Vec3::Y);
        self.face(&slab.map(|p| p + Vec3::Y), Vec3::Y);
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
            self.shell();
        }
    }

    // Finish ID in the normal length, as on the pedestrian rig.
    fn board(&mut self, finish: f32, centre: Vec3, width: f32, height: f32, depth: f32) {
        let begin = self.vertices.len();
        self.block(None);
        let size = vec3(width, height, depth);
        for v in &mut self.vertices[begin..] {
            v.position = (centre + size * (Vec3::from(v.position) - Vec3::Y * 0.5)).to_array();
            v.normal = (Vec3::from(v.normal) * finish).to_array();
        }
    }

    // Four exterior faces. Only used beneath a closed, permanent roof
    // with its own soffit and a continuous foundation at grade.
    fn shell(&mut self) {
        let a = vec3(-0.5, 0., -0.5);
        let b = vec3(0.5, 0., -0.5);
        for (l, r) in [(a, b), (b, -a), (-a, -b), (-b, a)] {
            self.face(&[l, r, r + Vec3::Y, l + Vec3::Y], l + r);
        }
    }

    /// Each wall is a single ring around the entry. Three quadrilaterals
    /// run from corners to jambs, so no T-junction crosses the lintel.
    /// The vertex shader moves the shared opening to its exact bay, then
    /// sets the door leaf 14 cm behind the outer face, also for shadows.
    fn entrances(&mut self, single: bool) {
        for side in [-1., 1.] {
            let normal = Vec3::Z * side;
            let arch = |w: f32, h: f32, z: f32| {
                [
                    vec3(-w, 0., side * z),
                    vec3(-w, h, side * z),
                    vec3(w, h, side * z),
                    vec3(w, 0., side * z),
                ]
            };
            let outside = arch(0.5, 1., 0.5);
            let left = vec3(side * 0.5, 0., -0.5);
            let right = vec3(side * 0.5, 0., 0.5);
            self.face(
                &[left, right, right + Vec3::Y, left + Vec3::Y],
                Vec3::X * side,
            );
            if side > 0. && single {
                self.face(&outside, normal);
                continue;
            }
            let jamb = arch(0.2, 0.7, 0.5);
            let door = arch(0.2, 0.7, 0.43);
            for k in 0..3 {
                let j = k + 1;
                self.face(&[outside[k], outside[j], jamb[j], jamb[k]], normal);
                let direction = [Vec3::X, -Vec3::Y, -Vec3::X][k];
                self.face(&[jamb[k], jamb[j], door[j], door[k]], direction);
            }
            self.face(&door, normal);
        }
    }

    /// The canopy, centre pole, cafÃƒÂ© table and its two stools share one
    /// instance. Each side of the fabric hangs lower between its ribs.
    fn parasol(&mut self) {
        let ring = |i: usize, y: f32, r: f32| {
            let a = i as f32 * TAU / 16.;
            vec3(r * a.cos(), y, r * a.sin())
        };
        let peak = Vec3::Y;
        for j in 0..16 {
            let lip = |i: usize| ring(i, if i.is_multiple_of(2) { 0.858 } else { 0.823 }, 0.50);
            let a = lip(j);
            let b = lip(j + 1);
            self.face(&[a, b, peak], peak);
            let drop = Vec3::Y * 0.043;
            self.face(&[a, a - drop, b - drop, b], a + b - 1.68 * peak);
        }
        let mut support = |x: f32, z: f32, height: f32, radius: f32, post: f32| {
            let centre = vec3(x, height, z);
            let seat: [_; 8] = std::array::from_fn(|j| centre + ring(2 * j, 0., radius));
            self.face(&seat, Vec3::Y);
            for j in 0..8 {
                let (a, b) = (seat[j], seat[(j + 1) % 8]);
                let drop = Vec3::Y * 0.024;
                self.face(&[a, a - drop, b - drop, b], a + b - 2. * centre);
            }
            let pole = |j: usize| vec3(x, 0., z) + ring(4 * j, 0., post);
            let top = Vec3::Y * if x == 0. { 0.99 } else { height - 0.011 };
            for j in 0..4 {
                let (a, b) = (pole(j), pole(j + 1));
                self.face(&[a, a + top, b + top, b], a + b - vec3(2. * x, 0., 2. * z));
            }
        };
        support(0., 0., 0.311, 0.211, 0.019);
        support(-0.156, 0.29, 0.188, 0.104, 0.053);
        support(0.156, -0.29, 0.188, 0.104, 0.053);
    }

    /// The top rail, bottom rail and end post share one 24-triangle
    /// frame. Ends are housed in the porch column and the newel.
    fn balustrade(&mut self) {
        for (y, top, d) in [(0.13, 0.221, 0.25), (0.874, 1., 0.5)] {
            let section = |x| {
                [
                    vec3(x, y, -d),
                    vec3(x, top, -d),
                    vec3(x, top, d),
                    vec3(x, y, d),
                ]
            };
            let a = section(-0.5);
            let b = section(if top == 1. { 0.5 } else { 0.47 });
            for (j, n) in [-Vec3::Z, Vec3::Y, Vec3::Z, -Vec3::Y]
                .into_iter()
                .enumerate()
            {
                let k = (j + 1) % 4;
                self.face(&[a[j], a[k], b[k], b[j]], n);
            }
        }
        let start = self.vertices.len();
        self.shell();
        for v in &mut self.vertices[start..] {
            v.position[0] = v.position[0] * 0.068 + 0.466;
            v.position[1] *= 0.88;
            v.position[2] *= 0.8;
        }
    }

    // Seven open-sided gaps per panel. Only the visible long faces
    // of the spindles are needed between the two horizontal rails.
    fn spindles(&mut self) {
        for i in 0..7 {
            let start = self.vertices.len();
            self.shell();
            for v in &mut self.vertices[start..] {
                v.position[0] = v.position[0] * 0.328 / 7. + (i as f32 - 3.) / 7.;
            }
        }
    }

    /// A curtain of leaves drapes over a pergola in uneven swags. Each
    /// section meets the previous one so the silhouette holds at a distance.
    fn vine(&mut self) {
        const N: usize = 15;
        let ring = |j: usize| {
            let x = j as f32 / N as f32 - 0.5;
            let furrow = 0.5 + 0.5 * (x * 31.86 + 0.35).cos();
            let low = 0.30 * furrow + 0.19 * random(9851 + j as u32);
            let lean = 0.086 * random(11 + j as u32);
            let top = 0.87 + 0.13 * random(432 + j as u32);
            [
                vec3(x, low, -0.32 - lean),
                vec3(x, 0.67, -0.5 + lean),
                vec3(x, top, -0.28 + lean),
                vec3(x, top - 0.057, 0.31),
                vec3(x, 0.62, 0.5 - lean),
                vec3(x, 0.45, 0.046),
            ]
        };
        for i in 0..N {
            let a = ring(i);
            let b = ring(i + 1);
            if i == 0 {
                self.face(&a, -Vec3::X);
            }
            if i + 1 == N {
                self.face(&b, Vec3::X);
            }
            for j in 0..a.len() {
                let k = (j + 1) % a.len();
                let side = (a[j] + a[k]) * 0.5 - vec3(a[j].x, 0.60, 0.);
                // The fall varies along each triangle, including under
                // the front lip. Let each facet keep its own normal.
                self.face(&[a[j], b[j], b[k]], side);
                self.face(&[a[j], b[k], a[k]], side);
            }
        }
    }

    /// Sheared boxwood has a narrow crest. Taper the shoulders towards
    /// the light and keep the full run next to the gate.
    fn hedge(&mut self) {
        let section = |side| {
            [
                vec3(side, 0., -0.414),
                vec3(side, 0., 0.414),
                vec3(side, 0.789, 0.5),
                vec3(0.977 * side, 1., 0.316),
                vec3(0.977 * side, 1., -0.307),
                vec3(side, 0.831, -0.5),
            ]
        };
        let a = section(-0.5);
        let b = section(0.5);
        self.face(&a, -Vec3::X);
        self.face(&b, Vec3::X);
        for j in 1..6 {
            let k = (j + 1) % 6;
            let out = (a[j] + b[k]) - Vec3::Y;
            self.face(&[a[j], a[k], b[k], b[j]], out);
        }
    }

    /// Small staggered heads in two rows. The underside meets the soil
    /// along the length of the planter. One mesh covers the entire bed.
    fn vegetables(&mut self) {
        for j in 0..12 {
            let x = if j % 2 == 0 { -0.24 } else { 0.24 };
            let z = (j / 2) as f32 / 6. - 0.438 + (j % 2) as f32 * 0.049;
            let head = vec3(x, 0., z);
            let top = head + Vec3::Y * (1. - 0.069 * (j * 3 % 4) as f32);
            let leaf = |i: usize| {
                let a = i as f32 * TAU / 6. + j as f32 * 1.731;
                head + vec3(a.cos() * 0.246, 0., a.sin() * 0.079)
            };
            for i in 0..6 {
                self.face(&[leaf(i), leaf(i + 1), top], Vec3::Y);
            }
        }
    }

    /// A common sandstone cap and two chimney pots form one silhouette.
    /// The pot tops share the texture-space lip with architecture/surfaces.
    fn chimney_cap(&mut self) {
        let stone = [
            vec3(-0.5, 0., -0.5),
            vec3(0.5, 0., -0.5),
            vec3(0.5, 0., 0.5),
            vec3(-0.5, 0., 0.5),
        ];
        self.face(&stone, -Vec3::Y);
        let rim = stone.map(|p| p + Vec3::Y * 0.28);
        self.face(&rim, Vec3::Y);
        for j in 0..4 {
            let b = (j + 1) % 4;
            self.face(&[stone[j], stone[b], rim[b], rim[j]], stone[j] + stone[b]);
        }
        for x in [-0.202, 0.202] {
            let top: [_; 6] = std::array::from_fn(|i| {
                let a = i as f32 * TAU / 6.;
                vec3(x + a.cos() * 0.137, 1., a.sin() * 0.182)
            });
            for i in 0..6 {
                let (a, b) = (top[i], top[(i + 1) % 6]);
                let up = Vec3::Y * 0.72;
                self.face(&[a - up, b - up, b, a], a + b - vec3(2. * x, 2., 0.));
            }
            self.face(&top, Vec3::Y);
        }
    }

    /// Sweep a convex outline along a (height, radius) profile. The entire
    /// roof casts one shadow, with a closed, level foot on the top storey.
    fn tiered_roof<const N: usize>(&mut self, outline: [Vec3; N], profile: &[(f32, f32)]) {
        let section = |(y, r): (f32, f32)| outline.map(|p| p * r + Vec3::Y * y);
        let mut base = section((0., 0.5));
        self.face(&base, -Vec3::Y);
        for &ring in profile {
            let upper = section(ring);
            for a in 0..N {
                let b = (a + 1) % N;
                let side = (base[a] + base[b]) * vec3(1., 0., 1.);
                self.face(&[base[a], base[b], upper[b], upper[a]], side);
            }
            base = upper;
        }
        self.face(&base, Vec3::Y);
    }

    /// Single pitch, high edge towards the street (local -Z).
    // Short pitch on the street. The long rear slope shelters the
    // kitchen side of the house. The wall and both slopes share the peak.
    fn saltbox(&mut self) {
        let rim = [
            vec3(-0.5, 0., -0.5),
            vec3(0.5, 0., -0.5),
            vec3(0.5, 0., 0.5),
            vec3(-0.5, 0., 0.5),
        ];
        let [a, b, c, d] = rim;
        let l = vec3(-0.5, 1., -0.161);
        let r = vec3(0.5, 1., -0.161);
        self.face(&rim, -Vec3::Y);
        self.face(&[a, b, r, l], -Vec3::Z);
        self.face(&[c, d, l, r], Vec3::Z);
        self.face(&[b, c, r], Vec3::X);
        self.face(&[d, a, l], -Vec3::X);
    }

    /// Two related hybrid roofs. A Dutch gable stands on a low hip,
    /// a jerkinhead clips the peak off a tall street-facing gable.
    fn half_hip(&mut self, clipped: bool) {
        let (break_y, shoulder, ridge) = if clipped {
            (0.629, 0.5, 0.342)
        } else {
            (0.462, 0.341, 0.341)
        };
        let rim = |x: f32, y: f32| {
            let z = 0.5 * (1. - y);
            [
                vec3(-x, y, -z),
                vec3(x, y, -z),
                vec3(x, y, z),
                vec3(-x, y, z),
            ]
        };
        let base = rim(0.5, 0.);
        let middle = rim(shoulder, break_y);
        let [a, b, c, d] = middle;
        let l = vec3(-ridge, 1., 0.);
        let r = vec3(ridge, 1., 0.);
        self.face(&base, -Vec3::Y);
        for k in 0..4 {
            let j = (k + 1) % 4;
            self.face(&[base[k], base[j], middle[j], middle[k]], base[k] + base[j]);
        }
        self.face(&[a, b, r, l], -Vec3::Z);
        self.face(&[c, d, l, r], Vec3::Z);
        self.face(&[b, c, r], Vec3::X);
        self.face(&[d, a, l], -Vec3::X);
    }

    fn shed_roof(&mut self) {
        let (a, b) = (vec3(-0.5, 0., -0.5), vec3(0.5, 0., -0.5));
        let (c, d) = (b + Vec3::Z, a + Vec3::Z);
        let (l, r) = (a + Vec3::Y, b + Vec3::Y);
        self.face(&[a, b, c, d], -Vec3::Y);
        self.face(&[a, b, r, l], -Vec3::Z);
        self.face(&[l, r, c, d], Vec3::Y);
        self.face(&[d, a, l], -Vec3::X);
        self.face(&[b, c, r], Vec3::X);
    }

    // Section extruded along X for a hayloft, along Z for a polytunnel.
    fn farm_roof(&mut self, tunnel: bool) {
        let cross = |i: usize| {
            let theta = PI * i as f32 / 10.;
            if tunnel {
                (-0.5 * theta.cos(), theta.sin().max(0.))
            } else {
                [(-0.5, 0.), (-0.34, 0.68), (0., 1.), (0.34, 0.68), (0.5, 0.)][i]
            }
        };
        let count = if tunnel { 10 } else { 4 };
        let point = |i, t| {
            let (a, b) = cross(i);
            if tunnel { vec3(a, b, t) } else { vec3(t, b, a) }
        };
        for i in 0..count {
            let a = point(i, -0.5);
            let b = point(i, 0.5);
            let c = point(i + 1, 0.5);
            let d = point(i + 1, -0.5);
            let up = Vec3::Y;
            if tunnel {
                let n = |p: Vec3| vec3(p.x * 2., p.y, 0.);
                self.tri([a, b, c], [n(a), n(b), n(c)]);
                self.tri([a, c, d], [n(a), n(c), n(d)]);
            } else {
                self.face(&[a, b, c, d], up);
            }
        }
        for side in [-0.5, 0.5] {
            let edge = (0..=count).map(|i| point(i, side)).collect::<Vec<_>>();
            self.face(
                &edge,
                if tunnel {
                    Vec3::Z * side
                } else {
                    Vec3::X * side
                },
            );
        }
        self.face(
            &[
                point(0, -0.5),
                point(count, -0.5),
                point(count, 0.5),
                point(0, 0.5),
            ],
            -Vec3::Y,
        );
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
        let square = [
            vec3(-1., 0., -1.),
            vec3(1., 0., -1.),
            vec3(1., 0., 1.),
            vec3(-1., 0., 1.),
        ];
        // The flats of the octagon bear against the main house. Keep
        // the cap and its supports in exactly the same orientation.
        let k = std::f32::consts::SQRT_2 - 1.;
        let bay = [
            (-1., -k),
            (-k, -1.),
            (k, -1.),
            (1., -k),
            (1., k),
            (k, 1.),
            (-k, 1.),
            (-1., k),
        ]
        .map(|(x, z)| vec3(x, 0., z));
        let mut g = Geometry::default();
        let spans = array::from_fn(|i| {
            let start = g.indices.len() as u32;
            match ORDER[i] {
                Shape::Patch0 | Shape::Patch1 | Shape::Patch2 | Shape::Patch3 => g.patch(1 << i),
                Shape::Box
                | Shape::Slab
                | Shape::Metal
                | Shape::Pavement
                | Shape::Street
                | Shape::Wall => g.block(None),
                Shape::StreetLamp | Shape::FarStreetLamp => {
                    g.lamppost(ORDER[i] == Shape::StreetLamp)
                }
                Shape::Signal | Shape::FarSignal => g.traffic_signal(ORDER[i] == Shape::Signal),
                Shape::Shell => g.shell(),
                Shape::Entrances => g.entrances(false),
                Shape::Portals => g.portals(false),
                Shape::Lobby => g.portals(true),
                Shape::Gable => g.block(Some(0.5)),
                Shape::Hip => g.block(Some(0.19)),
                Shape::Gambrel => g.farm_roof(false),
                Shape::Saltbox => g.saltbox(),
                Shape::Dutch => g.half_hip(false),
                Shape::Jerkinhead => g.half_hip(true),
                Shape::ShedRoof => g.shed_roof(),
                Shape::RoofBay => g.roof_bay(),
                Shape::Mansard => g.tiered_roof(square, &[(0.68, 0.389), (1., 0.245)]),
                Shape::Spire => g.tiered_roof(square, &[(0.17, 0.32), (0.54, 0.294), (1., 0.047)]),
                Shape::Lantern => {
                    let rim: [_; 16] = std::array::from_fn(|i| {
                        let angle = i as f32 * TAU / 16.;
                        vec3(angle.cos(), 0., angle.sin())
                    });
                    g.tiered_roof(
                        rim,
                        &[(0.31, 0.49), (0.72, 0.389), (0.94, 0.206), (1., 0.091)],
                    );
                }
                Shape::Tunnel => g.farm_roof(true),
                Shape::Bay => g.tiered_roof(bay, &[(1., 0.5)]),
                Shape::Turret => g.tiered_roof(bay, &[(0.116, 0.401), (0.87, 0.048), (1., 0.016)]),
                Shape::Belfry => g.tiered_roof(
                    bay,
                    &[
                        (0.161, 0.5),
                        (0.20, 0.413),
                        (0.401, 0.413),
                        (0.432, 0.445),
                        (0.473, 0.386),
                        (0.648, 0.354),
                        (0.706, 0.265),
                        (0.851, 0.172),
                        (1., 0.056),
                    ],
                ),
                Shape::ChimneyCap => g.chimney_cap(),
                Shape::Parasol => g.parasol(),
                Shape::Bistro => g.bistro(),
                Shape::GardenSeat => g.garden_seat(),
                Shape::Vegetables => g.vegetables(),
                Shape::Hedge => g.hedge(),
                Shape::Vine => g.vine(),
                Shape::Balustrade => g.balustrade(),
                Shape::Spindles => g.spindles(),
                Shape::Tube => g.cylinder(),
                Shape::Crown | Shape::Pine => g.canopy(),
                Shape::Sedan | Shape::Estate | Shape::Delivery | Shape::Coach => {
                    g.vehicle(ORDER[i], false)
                }
                Shape::FarSedan => g.vehicle(Shape::Sedan, true),
                Shape::FarEstate => g.vehicle(Shape::Estate, true),
                Shape::FarDelivery => g.vehicle(Shape::Delivery, true),
                Shape::FarCoach => g.vehicle(Shape::Coach, true),
                Shape::OakDetail => g.tree(Species::Oak),
                Shape::BirchDetail => g.tree(Species::Birch),
                Shape::FirDetail => g.tree(Species::Fir),
                Shape::PineDetail => g.tree(Species::Pine),
                Shape::Outcrop => g.rock(false),
                Shape::Boulder => g.rock(true),
                Shape::PondStone => g.pond_stone(),
                Shape::Scrub => g.scrub(),
                Shape::Grass => g.grass(),
                #[cfg(feature = "households")]
                shape @ (Shape::HomeBox
                | Shape::HomeBevel
                | Shape::HomePad
                | Shape::HomeOrb
                | Shape::HomeDrum
                | Shape::HomeTaper
                | Shape::HomeLimb
                | Shape::HomeLoop
                | Shape::HomeTurned
                | Shape::HomePeg
                | Shape::HomeShade
                | Shape::HomeDome
                | Shape::HomeCone
                | Shape::HomeGourd
                | Shape::HomeUrn
                | Shape::HomeBasin
                | Shape::HomeBobbin
                | Shape::HomeFluted
                | Shape::HomePleated
                | Shape::HomeDonut
                | Shape::HomeBarrel
                | Shape::HomeBow
                | Shape::HomeArch
                | Shape::HomeWedge
                | Shape::HomePillow
                | Shape::HomeCover
                | Shape::HomeShell
                | Shape::HomeDrape
                | Shape::HomeTuft
                | Shape::HomeFrond
                | Shape::HomeBroad
                | Shape::HomeBlades
                | Shape::HomeGuitar
                | Shape::HomeViolin
                | Shape::HomeBloom) => g.household_solid(shape),
                #[cfg(feature = "households")]
                Shape::HomePane => g.household_solid(Shape::HomeBox),
                Shape::Meadow => g.meadow(),
                Shape::Pedestrian => g.pedestrian(),
                Shape::CropRow => g.crop_row(),
                Shape::Crane => g.crane(),
                Shape::Ground | Shape::MapPlot | Shape::Markings => g.sheet(COVER_CELLS),
                Shape::Water => g.face(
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
    fn close_views_keep_the_light_casters_and_cull_only_colour() {
        let land = crate::land::Land::generate(crate::land::DEFAULT_SEED);
        let view = crate::camera::Camera {
            distance: 18.,
            pitch: 0.25,
            yaw: 0.,
            ..Default::default()
        }
        .view(&land, [1600, 900]);
        let mut batch = Batches::default();
        let kinds = [
            Shape::Box,
            Shape::Wall,
            Shape::Sedan,
            Shape::OakDetail,
            Shape::Tube,
        ];
        for kind in kinds {
            for offset in [Vec3::ZERO, Vec3::Z * 255., Vec3::X * (-1.)] {
                let at = if offset.z > 0. {
                    view.eye + offset
                } else {
                    view.target + offset
                };
                batch.add(kind, Instance::new(at, Vec3::ONE, 0., 0., Vec3::ONE, 0.));
            }
        }
        batch.separate_casters(&view);
        for kind in kinds {
            let index = kind as usize;
            assert_eq!(batch.groups[index].len(), 2, "{kind:?}");
            assert_eq!(
                Vec3::from_slice(&batch.groups[index][0].origin),
                view.target
            );
            assert_eq!(batch.cast_only(index).len(), 1);
            assert_eq!(
                Vec3::from_slice(&batch.cast_only(index)[0].origin),
                view.eye + Vec3::Z * 255.
            );
        }
        batch.clear();
        assert!((0..SHAPES).all(|s| batch.cast_only(s).is_empty()));
    }
    #[test]
    fn entrances_recess_both_leaves_without_a_wall_behind_them() {
        let mesh = Meshes::make();
        let span = &mesh.spans[Shape::Entrances as usize];
        let mut leaves = [0.; 2];
        let mut walls = [0.; 2];
        let mut reveals = [0.; 2];
        for tri in mesh.indices[span.start as usize..span.end as usize]
            .as_chunks::<3>()
            .0
        {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.vertices[tri[k] as usize].position));
            let normal = (b - a).cross(c - a);
            let area = normal.length() * 0.5;
            assert!(area > 0.);
            if a.x.abs() == 0.5 && b.x.abs() == 0.5 && c.x.abs() == 0.5 {
                continue;
            }
            let face = usize::from(a.z > 0.);
            if normal.z == 0. {
                reveals[face] += area;
            } else if a.z.abs() == 0.5 {
                walls[face] += area;
            } else {
                assert!([a, b, c].iter().all(|p| p.z.abs() == 0.43));
                leaves[face] += area;
            }
        }
        for i in 0..2 {
            // The two jambs and a single lintel connect a panel sunk
            // behind the opening. The wall area excludes that panel.
            assert!((leaves[i] - 0.4 * 0.7).abs() < 0.00001);
            assert!((walls[i] + leaves[i] - 1.).abs() < 0.00001);
            assert!((reveals[i] - 0.07 * (0.7 + 0.4 + 0.7)).abs() < 0.00001);
        }
    }

    #[test]
    fn tiered_roofs_are_closed_with_outward_faces_and_a_level_foot() {
        let mesh = Meshes::make();
        for shape in [
            Shape::Mansard,
            Shape::Spire,
            Shape::Lantern,
            Shape::Bay,
            Shape::Turret,
            Shape::Belfry,
            Shape::Saltbox,
            Shape::Dutch,
            Shape::Jerkinhead,
        ] {
            let span = &mesh.spans[shape as usize];
            let mut volume = 0.;
            let mut normals = Vec3::ZERO;
            for t in mesh.indices[span.start as usize..span.end as usize]
                .as_chunks::<3>()
                .0
            {
                let [a, b, c] =
                    [0, 1, 2].map(|i| Vec3::from(mesh.vertices[t[i] as usize].position));
                let n = (b - a).cross(c - a);
                assert!(n.length() > 1e-5);
                for v in [a, b, c] {
                    assert!(v.x.abs() <= 0.5 && v.z.abs() <= 0.5 && (0. ..=1.).contains(&v.y));
                }
                let normal = Vec3::from(mesh.vertices[t[0] as usize].normal);
                assert!(n.normalize().dot(normal) > 0.999);
                if a.y == b.y && b.y == c.y {
                    assert!((a.y == 0. && n.y < 0.) || (a.y == 1. && n.y > 0.));
                } else {
                    assert!(n.x * a.x + n.z * a.z > 0.);
                }
                volume += n.dot(a) / 6.;
                normals += n;
            }
            assert!(normals.length() < 1e-5 && (0.15..0.95).contains(&volume));
        }
    }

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
