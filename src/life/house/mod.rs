//! Editable architecture uses metre wall runs and half-metre furniture and
//! routing cells. North in a drawing means the street, regardless of yaw.
mod design;
mod edit;
mod flights;
mod rooms;
mod routing;
mod space;
use super::{
    Address, Id,
    catalogue::{FINISHES, Form, Place, Product},
};
use crate::city::Lot;
pub use edit::{Change, Tool, Transaction};
use glam::{Vec2, Vec3, vec2, vec3};
pub use routing::Routes;
use serde::{Deserialize, Serialize};
pub use space::Spaces;
use std::collections::HashSet;
pub type Why = Result<(), &'static str>;
pub const MAX_FLOORS: usize = 4;
/// The same vertical subdivision is used by the renderer and by foot placement.
pub const RISERS: usize = 17;
pub const CLIMB_MINUTES: u8 = 5;
pub const MAX_ITEMS: usize = 640;

pub const SURFACES: &[(&str, u32)] = &[
    ("Yard", 0x84a465),
    ("Honey oak", 0xb88756),
    ("White ash", 0xdab995),
    ("Chestnut", 0x885339),
    ("Black walnut", 0x624035),
    ("Herringbone", 0xb2774b),
    ("Porcelain", 0xe1e0d8),
    ("Ocean mosaic", 0x82b2b1),
    ("Terracotta", 0xcb8260),
    ("Slate", 0x525b63),
    ("Checker", 0xd7d1bc),
    ("Felt", 0x7b939d),
    ("Wool", 0xc3ae9b),
    ("Sisal", 0xd6bd86),
    ("Cork", 0xc69960),
    ("Ash concrete", 0xa6a6a2),
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Spot {
    pub x: i16,
    pub z: i16,
    pub level: u8,
}
impl Spot {
    pub fn new(x: i16, z: i16, level: u8) -> Self {
        Self { x, z, level }
    }
    pub fn plus(self, x: i16, z: i16) -> Self {
        Self {
            x: self.x + x,
            z: self.z + z,
            ..self
        }
    }
    pub fn point(self) -> Vec2 {
        vec2(self.x as f32 + 0.5, self.z as f32 + 0.5) * 0.5
    }
    pub fn tile(self) -> [i16; 2] {
        [self.x.div_euclid(2), self.z.div_euclid(2)]
    }
    pub fn distance(self, other: Self) -> i16 {
        (self.x - other.x).abs()
            + (self.z - other.z).abs()
            + self.level.abs_diff(other.level) as i16 * 10
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub origin: Vec2,
    pub yaw: f32,
    pub scale: Vec2,
    pub base: f32,
    pub rise: f32,
    pub flat: bool,
    pub storey: u32,
}
impl Frame {
    pub fn height(self, level: u8) -> f32 {
        self.base + self.rise * level as f32
    }
    pub fn locate(self, p: Vec2) -> Vec2 {
        self.origin + Vec2::from_angle(self.yaw).rotate(p * self.scale)
    }
    pub fn local(self, p: Vec2) -> Vec2 {
        Vec2::from_angle(-self.yaw).rotate(p - self.origin) / self.scale
    }
    pub fn position(self, p: Vec2, level: u8) -> Vec3 {
        let at = self.locate(p);
        vec3(at.x, self.height(level), at.y)
    }
}

/// An edge joins two metre marks, increasing X along a horizontal wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Edge {
    pub x: i16,
    pub z: i16,
    pub vertical: bool,
}
impl Edge {
    pub fn across(x: i16, z: i16) -> Self {
        Self {
            x,
            z,
            vertical: false,
        }
    }
    pub fn down(x: i16, z: i16) -> Self {
        Self {
            x,
            z,
            vertical: true,
        }
    }
    pub fn tiles(self) -> [[i16; 2]; 2] {
        if self.vertical {
            [[self.x - 1, self.z], [self.x, self.z]]
        } else {
            [[self.x, self.z - 1], [self.x, self.z]]
        }
    }
    pub fn middle(self) -> Vec2 {
        vec2(self.x as f32, self.z as f32) + if self.vertical { Vec2::Y } else { Vec2::X } * 0.5
    }
    pub fn openings(self, level: u8) -> [(Spot, Spot); 2] {
        let a = Spot::new(self.x * 2, self.z * 2, level);
        if self.vertical {
            [(a.plus(-1, 0), a), (a.plus(-1, 1), a.plus(0, 1))]
        } else {
            [(a.plus(0, -1), a), (a.plus(1, -1), a.plus(1, 0))]
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Face {
    Wall,
    Door,
    Arch,
    Window,
    GlassDoor,
    Low,
}
impl Face {
    pub fn walk(self) -> bool {
        matches!(self, Self::Door | Self::Arch | Self::GlassDoor)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Wall => "Wall",
            Self::Door => "Door",
            Self::Arch => "Arch",
            Self::Window => "Window",
            Self::GlassDoor => "French door",
            Self::Low => "Half wall",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wall {
    pub edge: Edge,
    pub face: Face,
    /// Colour of the wall in the first of edge.tiles(). On an exterior
    /// both directions address the only inside face. Siding is independent.
    pub color: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverse: Option<u8>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flight {
    pub x: i16,
    pub z: i16,
    pub turn: u8,
}

pub fn direction(turn: u8) -> [i16; 2] {
    [[0, 1], [-1, 0], [0, -1], [1, 0]][turn as usize % 4]
}

impl Flight {
    pub fn tile(self, step: i16) -> [i16; 2] {
        let [x, z] = direction(self.turn);
        [self.x + x * step, self.z + z * step]
    }
    pub fn landing(self, level: u8, end: bool) -> Spot {
        let [x, z] = self.tile(if end { 3 } else { -1 });
        let [u, v] = direction(self.turn);
        let sign = if end { -1 } else { 1 };
        Spot::new(
            x * 2 + i16::from(u * sign >= 0),
            z * 2 + i16::from(v * sign >= 0),
            level + u8::from(end),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub floor: Vec<u8>,
    pub walls: Vec<Wall>,
    pub stairs: Vec<Flight>,
}
impl Level {
    fn empty(count: usize) -> Self {
        Self {
            floor: vec![0; count],
            walls: Vec::new(),
            stairs: Vec::new(),
        }
    }
    pub fn face(&self, e: Edge) -> Option<Face> {
        self.walls.iter().find(|w| w.edge == e).map(|w| w.face)
    }
    fn set(&mut self, edge: Edge, face: Face, color: u8) {
        if let Some(wall) = self.walls.iter_mut().find(|w| w.edge == edge) {
            // Converting an existing wall into a door or window preserves
            // the paper on both sides of the opening.
            wall.face = face;
        } else {
            self.walls.push(Wall {
                edge,
                face,
                color,
                reverse: None,
            });
        }
    }
}

/// An original can be kept, moved, hung, restyled or sold later. Its
/// appraisal comes from the maker's skill, independent of shop price.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Original {
    pub maker: Id,
    pub made: u64,
    pub appraisal: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    pub product: Product,
    pub at: Option<Spot>,
    pub turn: u8,
    pub finish: u8,
    #[serde(default, skip_serializing_if = "super::style::Look::plain")]
    pub look: super::style::Look,
    pub condition: u8,
    pub dirt: u8,
    pub on: bool,
    pub improved: bool,
    pub owner: Option<Id>,
    pub growth: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<Original>,
}
impl Item {
    pub fn new(id: u32, product: Product, at: Spot, turn: u8, finish: u8) -> Self {
        Self {
            id,
            product,
            at: Some(at),
            turn,
            finish,
            look: Default::default(),
            condition: 100,
            dirt: 0,
            on: true,
            improved: false,
            owner: None,
            growth: 0,
            original: None,
        }
    }
    pub fn form(self) -> Form {
        self.product.spec().form
    }
    pub fn size(self) -> [i16; 2] {
        let [w, d] = self.product.spec().size;
        if self.turn % 2 == 1 { [d, w] } else { [w, d] }
    }
    pub fn sale(self) -> i64 {
        if let Some(work) = self.original {
            return i64::from(work.appraisal);
        }
        self.product.spec().price * (45 + self.condition as i64 / 3 + i64::from(self.improved) * 15)
            / 100
    }
    pub fn quality(self) -> u8 {
        (self.product.spec().quality + u8::from(self.improved)).min(6)
    }
    pub fn center(self) -> Vec2 {
        let a = self.at.unwrap_or_default();
        let [w, d] = self.size();
        vec2(a.x as f32 + w as f32 * 0.5, a.z as f32 + d as f32 * 0.5) * 0.5
    }
    pub fn cells(self) -> impl Iterator<Item = Spot> {
        let [w, d] = self.size();
        self.at
            .into_iter()
            .flat_map(move |a| (0..d).flat_map(move |z| (0..w).map(move |x| a.plus(x, z))))
    }
    pub fn covers(self, p: Spot) -> bool {
        let [w, d] = self.size();
        self.at.is_some_and(|a| {
            a.level == p.level && p.x >= a.x && p.z >= a.z && p.x < a.x + w && p.z < a.z + d
        })
    }
    pub fn wall(self) -> Edge {
        let a = self.at.unwrap_or_default();
        let [w, d] = self.size();
        match self.turn % 4 {
            0 => Edge::across(a.x / 2, a.z / 2),
            1 => Edge::down((a.x + w) / 2, a.z / 2),
            2 => Edge::across(a.x / 2, (a.z + d) / 2),
            _ => Edge::down(a.x / 2, a.z / 2),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Roof {
    Gable,
    Hip,
    Front,
    Flat,
    Gambrel,
    Shed,
}
impl Roof {
    pub const ALL: [Self; 6] = [
        Self::Gable,
        Self::Hip,
        Self::Front,
        Self::Flat,
        Self::Gambrel,
        Self::Shed,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Gable => "Gable",
            Self::Hip => "Hip",
            Self::Front => "Cross gable",
            Self::Flat => "Flat",
            Self::Gambrel => "Gambrel",
            Self::Shed => "Shed",
        }
    }
}

/// Which finishes override the procedural design. A structural remodel
/// owns its entire exterior. Older plans with no overrides retain that
/// behavior, including their previous custom geometry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cladding {
    pub roof: bool,
    pub walls: bool,
    pub tiles: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct House {
    pub frame: Frame,
    pub width: i16,
    pub depth: i16,
    pub entry: Edge,
    pub levels: Vec<Level>,
    pub roof: Roof,
    pub roof_finish: u8,
    pub siding: u8,
    pub altered: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finishes: Option<Cladding>,
    pub items: Vec<Item>,
    pub next: u32,
    pub design: String,
}

impl House {
    pub fn inside(&self, p: Spot) -> bool {
        p.x >= 0
            && p.z >= 0
            && p.x < self.width * 2
            && p.z < self.depth * 2
            && (p.level as usize) < self.levels.len()
    }
    pub fn index(&self, x: i16, z: i16) -> Option<usize> {
        (x >= 0 && z >= 0 && x < self.width && z < self.depth)
            .then(|| (z * self.width + x) as usize)
    }
    pub fn tile(&self, level: u8, [x, z]: [i16; 2]) -> u8 {
        self.index(x, z)
            .and_then(|i| self.levels.get(level as usize)?.floor.get(i))
            .copied()
            .unwrap_or(0)
    }
    pub fn outer(&self, level: u8, e: Edge) -> bool {
        let [a, b] = e.tiles().map(|t| self.tile(level, t) > 0);
        a != b
    }
    pub fn front(&self) -> Spot {
        self.entry.openings(0)[0].1
    }
    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
    pub fn spot_at(&self, p: Vec2, level: u8) -> Option<Spot> {
        let at = (self.frame.local(p) * 2.).floor();
        let tile = Spot::new(at.x as i16, at.y as i16, level);
        self.inside(tile).then_some(tile)
    }
    pub fn top(&self, item: &Item) -> Option<&Item> {
        if item.form().place() != Place::Top {
            return None;
        }
        let spot = item.at?;
        self.items
            .iter()
            .find(|other| other.form().surface().is_some() && other.covers(spot))
    }
    pub fn moving_cost(&self) -> i64 {
        245 + self.items.iter().map(|i| i.sale()).sum::<i64>()
    }
    pub fn area(&self) -> usize {
        self.levels
            .iter()
            .map(|l| l.floor.iter().filter(|&&x| x > 0).count())
            .sum()
    }
    pub fn extent(&self, level: u8) -> (Vec2, Vec2) {
        let mut min = vec2(self.width as f32, self.depth as f32);
        let mut max = Vec2::ZERO;
        for (i, &id) in self.levels[level as usize].floor.iter().enumerate() {
            if id != 0 {
                let at = vec2(
                    (i % self.width as usize) as f32,
                    (i / self.width as usize) as f32,
                );
                min = min.min(at);
                max = max.max(at + Vec2::ONE);
            }
        }
        (min, max.max(min))
    }
    pub fn bounds_edges(&self) -> impl Iterator<Item = Edge> + use<> {
        let (w, d) = (self.width, self.depth);
        (0..=d)
            .flat_map(move |z| (0..w).map(move |x| Edge::across(x, z)))
            .chain((0..=w).flat_map(move |x| (0..d).map(move |z| Edge::down(x, z))))
    }
    pub fn stair_at(&self, level: u8, tile: [i16; 2]) -> bool {
        self.levels[level as usize]
            .stairs
            .iter()
            .any(|s| (0..3).any(|n| s.tile(n) == tile))
    }
    pub fn stairwell(&self, level: u8, tile: [i16; 2]) -> bool {
        level > 0 && self.stair_at(level - 1, tile)
    }

    /// Low-level limits apply before any route or drawing allocations.
    pub fn valid_size(&self) -> bool {
        let f = self.frame;
        (4..=48).contains(&self.width)
            && (4..=48).contains(&self.depth)
            && (1..=MAX_FLOORS).contains(&self.levels.len())
            && self.design.len() < 100
            && f.origin.is_finite()
            && f.origin.abs().max_element() < 10000.
            && f.yaw.is_finite()
            && f.scale.is_finite()
            && f.scale.min_element() > 0.65
            && f.scale.max_element() < 1.5
            && f.base.is_finite()
            && f.base.abs() < 1500.
            && (2.4..=4.2).contains(&f.rise)
            && f.storey < 64
            && (!f.flat || self.levels.len() == 1)
            && self.finishes.is_none_or(|paint| {
                self.altered && !f.flat && (paint.walls || paint.roof || paint.tiles)
            })
            && (self.siding as usize) < FINISHES.len()
            && (self.roof_finish as usize) < FINISHES.len()
            && self.next > 0
            && self.next < 100_000_000
            && self.items.len() <= MAX_ITEMS
            && !self.entry.vertical
            && (0..self.width).contains(&self.entry.x)
            && (0..self.depth).contains(&self.entry.z)
            && self.levels.iter().all(|l| {
                l.floor.len() == (self.width * self.depth) as usize
                    && l.walls.len() <= l.floor.len() * 3
                    && l.stairs.len() <= 8
                    && l.floor.iter().all(|&i| (i as usize) < SURFACES.len())
                    && l.walls.iter().all(|w| {
                        let e = w.edge;
                        (0..=self.width).contains(&e.x)
                            && (0..=self.depth).contains(&e.z)
                            && (w.color as usize) < FINISHES.len()
                            && w.reverse.is_none_or(|c| (c as usize) < FINISHES.len())
                    })
                    && l.stairs.iter().all(|s| {
                        (0..self.width).contains(&s.x)
                            && (0..self.depth).contains(&s.z)
                            && s.turn < 4
                    })
            })
            && self.items.iter().all(|item| {
                item.id > 0
                    && item.id < self.next
                    && item.turn < 4
                    && (item.finish as usize) < FINISHES.len()
                    && item.dirt <= 100
                    && item.condition <= 100
                    && item.growth <= 100
                    && item.original.is_none_or(|art| {
                        (item.form() == Form::Art
                            || matches!(item.product, Product::Market | Product::Stripe))
                            && art.maker > 0
                            && (1..=1000).contains(&art.appraisal)
                    })
                    && item.at.is_none_or(|p| self.inside(p))
            })
    }

    fn stair_ok(&self, l: u8, s: Flight) -> Why {
        if l as usize + 1 >= self.levels.len() {
            return Err("Add a floor above these stairs first");
        }
        if self.tile(l, s.tile(-1)) == 0 || self.tile(l + 1, s.tile(3)) == 0 {
            return Err("Leave a clear landing at both ends");
        }
        for k in 0..3 {
            for j in [l, l + 1] {
                if self.tile(j, s.tile(k)) == 0 {
                    return Err("Build a floor under and above the whole flight");
                }
                if self.levels[j as usize].walls.iter().any(|w| {
                    let t = w.edge.tiles();
                    t.contains(&s.tile(k))
                        && ((k > 0 && t.contains(&s.tile(k - 1)))
                            || (k < 2 && t.contains(&s.tile(k + 1)))
                            || (j == l && k == 0 && t.contains(&s.tile(-1)))
                            || (j > l && k == 2 && t.contains(&s.tile(3))))
                }) {
                    return Err("A wall crosses this staircase");
                }
            }
        }
        Ok(())
    }

    pub fn check(&self) -> Why {
        if !self.valid_size() {
            return Err("Check the lot boundary, materials or floor count");
        }
        if !self.outer(0, self.entry)
            || self.tile(0, self.entry.tiles()[1]) == 0
            || !self.levels[0].face(self.entry).is_some_and(Face::walk)
        {
            return Err("Keep an entrance on the street side");
        }
        let mut occupied = HashSet::new();
        let mut stair = std::collections::HashMap::<_, (u8, Flight)>::new();
        let mut ids = HashSet::new();
        for (n, level) in self.levels.iter().enumerate() {
            let l = n as u8;
            let mut edges = HashSet::new();
            for wall in &level.walls {
                if !edges.insert(wall.edge)
                    || !wall.edge.tiles().into_iter().any(|t| self.tile(l, t) > 0)
                {
                    return Err("Place walls on the floor");
                }
                if l > 0 && wall.face.walk() && self.outer(l, wall.edge) {
                    return Err("A doorway needs a landing on both sides");
                }
            }
            for edge in self.bounds_edges() {
                if self.outer(l, edge) && !edges.contains(&edge) {
                    return Err("Every exterior needs a wall");
                }
            }
            for s in &level.stairs {
                self.stair_ok(l, *s)?;
                for j in [l, l + 1] {
                    for k in 0..3 {
                        // A straight stairwell can continue upwards. Only
                        // identical pitches one storey apart have headroom
                        // for the whole run. The routes still need a way
                        // from one landing to the next on the shared floor.
                        if let Some((below, other)) = stair.insert((j, s.tile(k)), (l, *s))
                            && (below == l || *s != other)
                        {
                            return Err(
                                "Stack flights in the same direction or leave a clear stairwell",
                            );
                        }
                    }
                }
            }
            if l > 0
                && level
                    .floor
                    .iter()
                    .enumerate()
                    .any(|(i, &f)| f != 0 && self.levels[n - 1].floor[i] == 0)
            {
                return Err("Support upper floors with a room below");
            }
        }
        for item in &self.items {
            if !ids.insert(item.id) {
                return Err("Duplicate furniture");
            }
            if item.at.is_none() {
                continue;
            }
            self.can_place(*item)?;
            let layer = match item.form().place() {
                Place::Flat => 1,
                Place::Wall => 2,
                Place::Ceiling => 3,
                Place::Top if self.top(item).is_some() => 4,
                _ => 0,
            };
            if item.cells().any(|p| !occupied.insert((p, layer))) {
                return Err("Another object occupies this space");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
