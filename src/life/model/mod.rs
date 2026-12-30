//! A single procedural model feeds the world stream, the catalogue
//! thumbnails and picking. All coordinates are physical metres.
mod citizen;
pub mod figure;
mod preview;
pub mod prints;
pub use preview::{Feature, ImageStore, Sample, StudioView};
mod furniture;
pub(in crate::life) use citizen::brush::Canvas;
pub(in crate::life) use citizen::pair::Pair;
pub(in crate::life) use citizen::strings::{Instrument, Performance, Rack};
pub use citizen::{Pose, Support, body, dressed, stature};

use super::{
    catalogue::{FINISHES, Form, Product, Style},
    people::Rgb,
    style::Look,
};
use crate::mesh::{Batches, Instance, home::Solid};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{FRAC_PI_2 as QUARTER, PI, TAU};

#[derive(Copy, Clone)]
pub struct Paint(pub u32, pub u8);
impl Paint {
    pub fn from_rgb(c: Rgb, k: u8) -> Self {
        Self(u32::from_be_bytes([0, c[0], c[1], c[2]]), k)
    }
    pub fn color(self) -> Vec3 {
        let [_, r, g, b] = self.0.to_be_bytes();
        vec3(r as f32, g as f32, b as f32) / 255.
    }
    pub fn shade(self, brightness: f32) -> Self {
        self.with((self.color() * brightness).to_array())
    }
    /// Another colour on the same part of a design.
    fn with(self, rgb: [f32; 3]) -> Self {
        let mut c = Self::from_rgb(rgb.map(|v| (v * 255.) as u8), self.1);
        c.0 |= self.0 & 0xff00_0000;
        c
    }
    pub fn glass(self) -> bool {
        self.1 == GLASS.1 || self.1 == PANE.1
    }
    /// Which part of a design this belongs to, for restyling. See `style`.
    pub const fn part(self, n: u32) -> Self {
        Self(self.0 & 0xff_ffff | (n + 1) << 24, self.1)
    }
    pub fn owner(self) -> Option<usize> {
        (self.0 >> 24).checked_sub(1).map(|n| n as usize)
    }
    pub fn can_recoat(self) -> bool {
        matches!(self.1, 0..=4 | 6 | 10 | 16 | 19 | 20)
    }
    pub fn kind(self, k: u8) -> Self {
        Self(self.0, k)
    }
}
pub const WHITE: Paint = Paint(0xf5f0e4, 0);
pub const DARK: Paint = Paint(0x25272b, 0);
pub const INK: Paint = Paint(0x202730, 3);
pub const BLACK: Paint = Paint(0x16181d, 0);
pub const CHROME: Paint = Paint(0xbec6c4, 10);
pub const BRASS: Paint = Paint(0xcc9954, 3);
pub const OAK: Paint = Paint(0xab7143, 1);
pub const WALNUT: Paint = Paint(0x69402a, 1);
pub const CHINA: Paint = Paint(0xedece6, 4);
pub const GLASS: Paint = Paint(0x638a91, 5);
/// Transparent openings, distinct from mirrors, frosted screens and tableware.
pub const PANE: Paint = Paint(0xa7cadd, 37);
pub const BULB: Paint = Paint(0xffdf9d, 7);
pub const LEAF: Paint = Paint(0x437a44, 0);

pub fn finish(i: u8) -> Paint {
    Paint(FINISHES[i as usize % FINISHES.len()].1, 0)
}
pub fn yaw(angle: f32) -> Quat {
    Quat::from_rotation_y(-angle)
}

#[derive(Clone, Copy)]
pub struct Part {
    pub kind: Solid,
    pub at: Vec3,
    pub size: Vec3,
    pub rot: Quat,
    pub paint: Paint,
    pub extra: f32,
}
impl Part {
    pub fn pitch(&mut self, v: f32) -> &mut Self {
        self.rot = Quat::from_rotation_x(v) * self.rot;
        self
    }
    pub fn tilt(&mut self, v: f32) -> &mut Self {
        self.rot = Quat::from_rotation_z(v) * self.rot;
        self
    }
    pub fn turn(&mut self, v: f32) -> &mut Self {
        self.rot = yaw(v) * self.rot;
        self
    }
    fn instance(self, parent: Quat, origin: Vec3, scale: Vec3, accent: Option<Vec3>) -> Instance {
        let center = origin + parent * (self.at * scale);
        let mut orientation = parent * self.rot;
        if orientation.w < 0. {
            orientation = -orientation;
        }
        let color = self.paint.color();
        let mut data = Instance::new(
            center,
            self.size * scale,
            orientation.x,
            self.paint.1 as f32 + 32.,
            accent.map_or(color, |tint| color.lerp(tint, 0.49)),
            orientation.y,
        );
        data.tag = orientation.z.to_bits();
        data.lod_end = self.extra;
        data
    }
}
/// Measured along a mattress in centimetres. The cover and pillow follow
/// the occupant, even when the bed has been turned sideways on a narrow site.
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub struct Sleeper {
    pub pillow: i16,
    pub chest: i16,
    pub foot: i16,
    pub height: u8,
}
pub type Sleepers = [Option<Sleeper>; 2];

#[derive(Clone, Default)]
pub struct Model {
    pub parts: Vec<Part>,
    pub lights: Vec<(Vec3, f32)>,
    /// A person. Everything else is made of parts.
    pub figure: Option<figure::Figure>,
    /// Keep the stand separate from any parts a resident can pick up.
    rack: Option<Rack>,
    /// Needle and stool offsets on a sewing station.
    sewing: Option<(usize, std::ops::Range<usize>)>,
}

impl Model {
    pub fn part(
        &mut self,
        kind: Solid,
        p: impl Into<Vec3>,
        d: impl Into<Vec3>,
        paint: Paint,
    ) -> &mut Part {
        let at = p.into();
        let size = d.into();
        debug_assert!(
            at.is_finite() && size.is_finite() && size.min_element() > 0.,
            "{at} {size}"
        );
        self.parts.push(Part {
            kind,
            at,
            size: size.max(Vec3::splat(0.0001)),
            rot: Quat::IDENTITY,
            paint,
            extra: 0.,
        });
        self.parts.last_mut().unwrap()
    }
    pub fn block(&mut self, p: [f32; 3], d: [f32; 3], ink: Paint) -> &mut Part {
        self.part(Solid::Box, p, d, ink)
    }
    pub fn round(&mut self, p: [f32; 3], d: [f32; 3], ink: Paint) -> &mut Part {
        self.part(Solid::Bevel, p, d, ink)
    }
    pub fn pad(&mut self, p: [f32; 3], d: [f32; 3], ink: Paint) -> &mut Part {
        self.part(Solid::Pad, p, d, ink)
    }
    pub fn orb(&mut self, p: [f32; 3], d: [f32; 3], ink: Paint) -> &mut Part {
        self.part(Solid::Orb, p, d, ink)
    }
    pub fn tube(&mut self, p: [f32; 3], d: [f32; 3], ink: Paint) -> &mut Part {
        self.part(Solid::Drum, p, d, ink)
    }
    pub fn ring(&mut self, p: [f32; 3], d: [f32; 3], ink: Paint) -> &mut Part {
        self.part(Solid::Loop, p, d, ink)
    }
    pub fn span(
        &mut self,
        kind: Solid,
        a: impl Into<Vec3>,
        b: impl Into<Vec3>,
        width: f32,
        depth: f32,
        paint: Paint,
    ) -> &mut Part {
        let (a, b) = (a.into(), b.into());
        let line = b - a;
        let size = vec3(width, line.length().max(0.0001), depth);
        let p = self.part(kind, (a + b) * 0.5, size, paint);
        p.rot = Quat::from_rotation_arc(Vec3::Y, line.normalize_or(Vec3::Y));
        p
    }
    pub fn rod(&mut self, a: [f32; 3], b: [f32; 3], r: f32, c: Paint) -> &mut Part {
        self.span(Solid::Drum, a, b, r, r, c)
    }
    pub fn beam(&mut self, a: [f32; 3], b: [f32; 3], r: f32, c: Paint) -> &mut Part {
        self.span(Solid::Box, a, b, r, r, c)
    }
    pub fn lamp(&mut self, p: [f32; 3], strength: f32) {
        self.lights.push((Vec3::from(p), strength));
    }
    pub fn transform(&mut self, from: usize, around: Vec3, turn: Quat, shift: Vec3) {
        for part in &mut self.parts[from..] {
            part.at = turn * (part.at - around) + around + shift;
            part.rot = turn * part.rot;
        }
    }
    pub fn height(&self) -> f32 {
        let crown = self.figure.as_ref().map_or(0., |f| {
            let j = f.joints[figure::rig::HEAD];
            let head = Vec3::from_slice(&f.tone.head);
            (j.at(head + Vec3::Y * 0.124 / f.tone.head[3]) * f.scale).y
        });
        self.parts
            .iter()
            .map(|p| p.at.y + glam::Mat3::from_quat(p.rot).row(1).abs().dot(p.size) * 0.5)
            .fold(crown, f32::max)
    }
    pub fn furniture(product: Product, swatch: u8, on: bool, growth: u8) -> Self {
        Self::styled(product, swatch, &Look::default(), on, growth)
    }
    pub fn styled(product: Product, swatch: u8, look: &Look, on: bool, growth: u8) -> Self {
        Self::in_use(product, swatch, look, on, growth, [None; 2])
    }
    pub fn in_use(
        product: Product,
        swatch: u8,
        look: &Look,
        on: bool,
        growth: u8,
        sleepers: Sleepers,
    ) -> Self {
        let mut model = Self::default();
        model.make(product, swatch, look, on, growth, sleepers);
        model
    }
    pub fn emit(&self, batch: &mut Batches, rot: Quat, at: Vec3, scale: Vec3, tint: Option<Vec3>) {
        // The resident shader lights the silhouette. Leave accessories
        // and held objects alone when a pointer crosses a person.
        let paint = if self.figure.is_some() { None } else { tint };
        for part in &self.parts {
            let group = if part.paint.1 == PANE.1 {
                debug_assert_eq!(part.kind, Solid::Box);
                crate::mesh::Shape::HomePane
            } else {
                part.kind.shape()
            };
            batch.add(group, part.instance(rot, at, scale, paint));
        }
        if let Some(f) = &self.figure {
            batch.figures.push((f.clone(), rot, at, tint));
        }
        self.illuminate(batch, rot, at, scale);
    }
    pub fn illuminate(&self, batch: &mut Batches, rot: Quat, at: Vec3, scale: Vec3) {
        for &(source, strength) in &self.lights {
            batch.lamps.push((at + rot * (source * scale), strength));
        }
    }
    /// Leave a shadow without being seen.
    pub fn cast(&self, batch: &mut Batches, rot: Quat, at: Vec3) {
        self.cast_scaled(batch, rot, at, Vec3::ONE);
    }
    pub fn cast_scaled(&self, batch: &mut Batches, rot: Quat, at: Vec3, scale: Vec3) {
        for part in self.parts.iter().filter(|p| !p.paint.glass()) {
            batch.unseen(part.kind.shape(), part.instance(rot, at, scale, None));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_two_products_have_the_same_model_and_materials() {
        // Compare actual geometry with the same finish, without counting the
        // name, price, catalogue id or swatch handles as design differences.
        let mut seen = std::collections::HashMap::new();
        let mut duplicates = 0;
        for &product in crate::life::catalogue::SHOP {
            let mut shape = Vec::<u32>::new();
            for on in [false, true] {
                let m = Model::furniture(product, 12, on, if on { 100 } else { 0 });
                shape.push(m.parts.len() as u32);
                for p in m.parts {
                    shape.extend([
                        p.kind as u32,
                        p.paint.0 & 0xffffff,
                        p.paint.1 as u32,
                        p.extra.to_bits(),
                    ]);
                    shape.extend(
                        p.at.to_array()
                            .into_iter()
                            .chain(p.size.to_array())
                            .chain(p.rot.to_array())
                            .map(f32::to_bits),
                    );
                }
            }
            if let Some(other) = seen.insert(shape, product) {
                eprintln!("Identical models {other:?} {product:?}");
                duplicates += 1;
            }
        }
        assert_eq!(duplicates, 0);
    }
    #[test]
    fn every_item_has_valid_geometry_that_fits_its_grid() {
        let mut oversized = 0;
        for &product in crate::life::catalogue::SHOP {
            for state in [false, true] {
                let model = Model::furniture(product, 12, state, if state { 100 } else { 0 });
                assert!(!model.parts.is_empty(), "{product:?}");
                let [w, d] = product.spec().size;
                let mut bounds = Vec3::ZERO;
                let mut bottom = f32::MAX;
                for part in model.parts {
                    assert!(
                        part.at.is_finite()
                            && part.size.is_finite()
                            && part.size.min_element() > 0.00011
                            && part.rot.is_normalized(),
                        "{product:?} {:?} {:?} {:?}",
                        part.at,
                        part.size,
                        part.rot
                    );
                    let half = glam::Mat3::from_quat(part.rot).abs() * part.size * 0.5;
                    bounds = bounds.max(part.at.abs() + half);
                    bottom = bottom.min(part.at.y - half.y);
                }
                if bounds.x > w as f32 * 0.25 + 0.066
                    || bounds.z > d as f32 * 0.25 + 0.066
                    || bounds.y > 2.852
                    || bottom < -0.046
                {
                    oversized += 1;
                    eprintln!("{product:?} {state} {w}x{d} {bounds:0.3} bottom {bottom:0.3}");
                }
            }
        }
        assert_eq!(oversized, 0);
    }
}
