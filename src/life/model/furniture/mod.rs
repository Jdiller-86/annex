//! Small joinery recipes. Every dimension is in metres; the use direction
//! is local +Z. A design is its form, its style, which picks timbers and
//! fittings, and the cuts which give it a shape of its own.
//!
//! Every paint remembers which part of the design it belongs to, so a piece
//! can be restyled afterwards. Glass, bulbs, dials and leaves have no part
//! and stay as they are.
use super::*;
use crate::life::{
    catalogue::Cut,
    style::{Coat, Look, Stuff},
};
mod beds;
mod cases;
mod decor;
mod games;
mod garden;
mod kitchen;
mod lights;
mod plants;
mod seats;
mod study;
mod tables;

#[derive(Clone, Copy)]
struct Kit {
    f: Form,
    s: Style,
    w: f32,
    d: f32,
    /// The chosen finish, unpolished. The others are timber, fittings,
    /// upholstery and a pale second colour.
    body: Paint,
    timber: Paint,
    trim: Paint,
    cloth: Paint,
    pale: Paint,
    classic: bool,
    loft: bool,
    on: bool,
    cuts: &'static [Cut],
    sleepers: Sleepers,
    seed: u32,
}
impl Kit {
    fn new(product: Product, tint: u8, on: bool) -> Self {
        let spec = product.spec();
        let s = spec.style;
        let classic = matches!(s, Style::Classic | Style::Deluxe);
        let loft = matches!(s, Style::Loft | Style::Studio);
        let timber = match s {
            Style::Oak => OAK,
            Style::Classic => WALNUT,
            Style::Loft => Paint(0x633d2f, 1),
            Style::Reed => Paint(0xd3ab71, 1),
            Style::Deluxe => Paint(0x593321, 1),
            _ => Paint(0xbd8f5a, 1),
        };
        let trim = if classic {
            BRASS
        } else if loft {
            INK
        } else {
            timber
        };
        let a = finish(tint).part(0);
        Self {
            f: spec.form,
            s,
            w: (spec.size[0] as f32 * 0.5 - 0.09).max(0.38),
            d: (spec.size[1] as f32 * 0.5 - 0.09).max(0.38),
            body: a,
            timber: timber.part(1),
            trim: trim.part(2),
            cloth: a.kind(2),
            pale: Paint(0xede6d6, 2).part(3),
            classic,
            loft,
            on,
            cuts: spec.cuts,
            sleepers: [None; 2],
            seed: product as u32,
        }
    }
    fn has(&self, c: Cut) -> bool {
        self.cuts.contains(&c)
    }
    /// The first of these cuts the design has, or else a fallback.
    fn pick(&self, from: &[Cut], other: Cut) -> Cut {
        let chosen = self.cuts.iter().find(|c| from.contains(c));
        chosen.copied().unwrap_or(other)
    }
    /// Which of many: the letter among its cuts.
    fn letter(&self) -> Option<usize> {
        let c = self.cuts.iter().find(|&&c| c as usize >= Cut::A as usize)?;
        Some(*c as usize - Cut::A as usize)
    }
    fn chance(&self, n: u32) -> f32 {
        let mut x = self.seed.wrapping_mul(0x9e37_79b9) ^ n.wrapping_mul(0x85eb_ca6b);
        x = (x ^ x >> 15).wrapping_mul(0x2c1b_3c6d);
        (x ^ x >> 13) as f32 / u32::MAX as f32
    }
    /// Which stone: marble, terrazzo, concrete or granite.
    fn stone(&self) -> f32 {
        match self.s {
            Style::Studio => 1.,
            Style::Loft => 2.,
            Style::Oak | Style::Reed => 3.,
            _ => 0.,
        }
    }
    /// Handles, taps and hinges.
    fn metal(&self) -> Paint {
        let c = if self.classic {
            BRASS
        } else if self.s == Style::Loft {
            INK
        } else {
            CHROME
        };
        c.part(2)
    }
    /// The cloth the design was drawn in.
    fn stuff(&self) -> Stuff {
        use Cut as C;
        let named = self.cuts.iter().find_map(|c| {
            Some(match c {
                C::Linen => Stuff::Linen,
                C::Velvet => Stuff::Velvet,
                C::Boucle => Stuff::Boucle,
                C::Corduroy => Stuff::Corduroy,
                C::Knit => Stuff::Knit,
                C::Quilted => Stuff::Quilted,
                C::Leather => Stuff::Leather,
                C::Herringbone => Stuff::Herringbone,
                C::Houndstooth => Stuff::Houndstooth,
                C::Ticking => Stuff::Ticking,
                C::Stripe => Stuff::Stripe,
                C::Check => Stuff::Check,
                C::Gingham => Stuff::Gingham,
                C::Tartan => Stuff::Tartan,
                C::Dots => Stuff::Dots,
                C::Stars => Stuff::Stars,
                C::Floral => Stuff::Floral,
                C::Leaves => Stuff::Leaves,
                C::Damask => Stuff::Damask,
                C::Chevron => Stuff::Chevron,
                C::Tiles => Stuff::Tiles,
                C::Ikat => Stuff::Ikat,
                C::Leopard => Stuff::Leopard,
                _ => return None,
            })
        });
        named.unwrap_or(match self.s {
            Style::Loft => Stuff::Leather,
            Style::Deluxe | Style::Arc => Stuff::Velvet,
            Style::Classic if self.seed.is_multiple_of(2) => Stuff::Herringbone,
            _ => Stuff::Linen,
        })
    }
}
/// The colours of loose cushions, throws and flowers. They sit well beside
/// one another and beside most finishes.
const ACCENTS: [u32; 8] = [
    0xd5a15e, 0x447672, 0xb5614a, 0xe8dcc2, 0x5b6f95, 0x8c9a6b, 0xa65a6b, 0x3d4a58,
];
impl Kit {
    fn accent(&self, n: u32) -> Paint {
        let own = self.body.color();
        let start = (self.chance(77) * 8.) as usize + n as usize * 3;
        // Never the colour it lies on.
        let mut i = start % 8;
        while Paint(ACCENTS[i], 2).color().distance(own) < 0.25 {
            i = (i + 1) % 8;
        }
        Paint(ACCENTS[i], 2).part(3)
    }
}

impl Model {
    /// Four legs to the corners of a rectangle, up to `h`.
    fn feet(&mut self, k: &Kit, x: f32, z: f32, h: f32) {
        use Cut::*;
        let style = k.pick(
            &[
                Turned, Tapered, Block, Hairpin, Sled, Bun, Cabriole, Skirted, Plinth, Castors,
                Crossed, Spool, Metal,
            ],
            match k.s {
                Style::Loft => Metal,
                Style::Studio => Block,
                Style::Classic => Turned,
                Style::Deluxe => Cabriole,
                _ => Tapered,
            },
        );
        self.legs(k, style, x, z, h);
    }
    fn legs(&mut self, k: &Kit, style: Cut, x: f32, z: f32, h: f32) {
        use Cut::*;
        let t = k.timber;
        let tall = h > 0.3;
        match style {
            Skirted => {
                self.block(
                    [0., h * 0.5 + 0.008, 0.],
                    [2. * x + 0.17, h, 2. * z + 0.15],
                    k.cloth.shade(0.95),
                );
                for a in [-1., 1.] {
                    let at = a * (x + 0.02);
                    self.block(
                        [at, h * 0.5, z + 0.076],
                        [0.007, h, 0.004],
                        k.cloth.shade(0.55),
                    );
                }
                self.block(
                    [0., h, 0.],
                    [2. * x + 0.178, 0.012, 2. * z + 0.158],
                    k.cloth.shade(0.8),
                );
                return;
            }
            Plinth => {
                self.block(
                    [0., h * 0.5, 0.],
                    [2. * x + 0.06, h, 2. * z + 0.04],
                    k.timber.shade(0.55),
                );
                return;
            }
            Sled => {
                let c = if k.trim.1 == 1 { k.timber } else { k.trim };
                let r = if tall { 0.034 } else { 0.028 };
                for a in [-1., 1.] {
                    self.block([a * x, r * 0.5, 0.], [r, r, 2. * z + r], c);
                    self.block([a * x, h - r * 0.5, 0.], [r, r, 2. * z + r], c);
                    for b in [-1., 1.] {
                        self.block([a * x, h * 0.5, b * z], [r, h, r], c);
                    }
                }
                return;
            }
            Crossed => {
                let r = if tall { 0.042 } else { 0.034 };
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        self.beam([a * x, 0.01, b * z], [a * x, h - 0.01, -b * z], r, t);
                    }
                    self.tube([a * x, h * 0.5, 0.], [0.03, r * 1.5, 0.03], k.metal())
                        .tilt(QUARTER);
                }
                self.rod([-x, h * 0.5, 0.], [x, h * 0.5, 0.], r * 0.6, t);
                return;
            }
            _ => {}
        }
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                let (x, z) = (a * x, b * z);
                let top = [x, h, z];
                match style {
                    Turned => {
                        let r = (0.055 + h * 0.05).min(0.092);
                        self.part(Solid::Turned, [x, h * 0.5, z], [r, h, r], t);
                    }
                    Spool => {
                        let r = (0.045 + h * 0.02).min(0.062);
                        self.part(Solid::Bobbin, [x, h * 0.5, z], [r, h, r], t);
                    }
                    Tapered => {
                        let r = (0.042 + h * 0.03).min(0.066);
                        let out = (h * 0.13).min(0.05);
                        let foot = [x + a * out, 0., z + b * out];
                        self.span(Solid::Peg, foot, top, r, r, t);
                        if k.s == Style::Arc || k.s == Style::Deluxe {
                            // A brass sabot keeps the point off the floor.
                            let up = 0.16f32.min(h * 0.4) / h;
                            let tip = [foot[0] - a * out * up, h * up, foot[2] - b * out * up];
                            self.span(Solid::Taper, foot, tip, r * 0.86, r * 0.86, k.metal());
                        }
                    }
                    Block => {
                        let r = (0.05 + h * 0.03).min(0.075);
                        let c = if k.loft { k.timber } else { t };
                        self.round([x, h * 0.5, z], [r, h, r], c);
                    }
                    Hairpin => {
                        for (dx, dz) in [(0.055, 0.), (0., 0.055)] {
                            let from = [x - a * dx, h, z - b * dz];
                            self.rod(from, [x + a * 0.02, 0.008, z + b * 0.02], 0.013, k.trim);
                        }
                        self.orb(
                            [x + a * 0.02, 0.01, z + b * 0.02],
                            [0.022, 0.02, 0.022],
                            k.trim,
                        );
                    }
                    Bun => {
                        let r = (h * 1.1).clamp(0.07, 0.12);
                        self.orb([x, h * 0.45, z], [r, h * 0.92, r], t);
                        self.tube([x, h * 0.93, z], [r * 0.7, h * 0.15, r * 0.7], t);
                    }
                    Cabriole => {
                        // Knees near the top however tall the leg.
                        let r = (0.045 + h * 0.05).min(0.07);
                        let bend = (h * 0.62).min(0.19);
                        let knee = [x + a * 0.018, h - bend * 0.48, z + b * 0.018];
                        let shin = [x + a * 0.004, h * 0.45, z + b * 0.004];
                        let ankle = [x - a * 0.006, h * 0.07, z - b * 0.006];
                        self.orb(knee, [r * 1.2, bend, r * 1.2], t);
                        if tall {
                            self.block([x, h - 0.03, z], [r * 0.9, 0.06, r * 0.9], t);
                            self.span(Solid::Peg, shin, knee, r * 1.05, r * 1.05, t);
                            self.span(Solid::Peg, ankle, shin, r * 0.80, r * 0.80, t);
                        } else {
                            self.span(Solid::Peg, ankle, knee, r * 0.95, r * 0.95, t);
                        }
                        self.orb(
                            [x + a * 0.01, h * 0.08, z + b * 0.01],
                            [r * 0.92, (h * 0.17).min(0.06), r * 0.92],
                            t,
                        );
                    }
                    Castors => {
                        let r = 0.05;
                        let up = 0.055f32.min(h * 0.45);
                        self.span(Solid::Peg, [x, up, z], top, r, r, t);
                        self.part(
                            Solid::Donut,
                            [x, 0.022, z],
                            [0.044, 0.018, 0.044],
                            k.metal(),
                        )
                        .pitch(QUARTER);
                        self.tube([x, up, z], [0.03, 0.024, 0.03], k.metal());
                    }
                    _ => {
                        let r = (0.022 + h * 0.018).min(0.036);
                        self.block([x, h * 0.5, z], [r, h, r], k.trim);
                        self.block(
                            [x, 0.008, z],
                            [r + 0.012, 0.016, r + 0.012],
                            k.trim.shade(0.7),
                        );
                    }
                }
            }
        }
    }
    /// A column on a foot, for round tables, stools and lamps.
    fn pedestal(&mut self, k: &Kit, r: f32, h: f32, c: Paint) {
        use Cut::*;
        match k.pick(
            &[Turned, Crossed, Drumbase, Cabriole, Stone, Reeded, Metal],
            Pedestal,
        ) {
            Turned | Cabriole => {
                self.part(
                    Solid::Urn,
                    [0., h * 0.40, 0.],
                    [r * 0.52, h * 0.52, r * 0.52],
                    c,
                );
                self.part(
                    Solid::Turned,
                    [0., h * 0.80, 0.],
                    [r * 0.30, h * 0.40, r * 0.30],
                    c,
                );
                for i in 0..4 {
                    let t = TAU * (i as f32 + 0.5) / 4.;
                    let foot = [r * 0.92 * t.cos(), 0.035, r * 0.92 * t.sin()];
                    let hip = [r * 0.12 * t.cos(), h * 0.27, r * 0.12 * t.sin()];
                    self.span(Solid::Limb, foot, hip, 0.062, 0.062, c);
                    self.orb([foot[0], 0.022, foot[2]], [0.075, 0.044, 0.075], c);
                }
            }
            Crossed => {
                for i in 0..4 {
                    let t = TAU * (i as f32 + 0.5) / 4.;
                    let (x, z) = (r * t.cos(), r * t.sin());
                    self.beam([x, 0., z], [-x * 0.8, h, -z * 0.8], 0.045, c);
                }
                self.ring([0., h * 0.55, 0.], [0.13, 0.03, 0.13], k.metal());
            }
            Drumbase | Reeded => {
                self.part(Solid::Fluted, [0., h * 0.5, 0.], [r * 1.35, h, r * 1.35], c);
                self.tube([0., 0.02, 0.], [r * 1.42, 0.04, r * 1.42], c.shade(0.8));
            }
            Stone => {
                self.part(Solid::Taper, [0., h * 0.5, 0.], [r * 1.1, h, r * 1.1], c)
                    .pitch(PI);
            }
            Metal => {
                self.tube([0., 0.012, 0.], [r * 1.35, 0.024, r * 1.35], k.trim);
                self.tube([0., h * 0.5, 0.], [0.058, h, 0.058], k.trim);
                self.tube([0., h - 0.02, 0.], [r * 0.6, 0.02, r * 0.6], k.trim);
            }
            _ => {
                // A tulip: one stem which spreads at both ends.
                self.part(Solid::Dome, [0., 0.028, 0.], [r * 1.35, 0.056, r * 1.35], c);
                self.part(
                    Solid::Cone,
                    [0., h * 0.24, 0.],
                    [r * 0.52, h * 0.42, r * 0.52],
                    c,
                );
                self.tube([0., h * 0.45, 0.], [r * 0.15, h * 0.5, r * 0.15], c);
                self.part(
                    Solid::Cone,
                    [0., h * 0.80, 0.],
                    [r * 0.60, h * 0.40, r * 0.60],
                    c,
                )
                .pitch(PI);
            }
        }
    }
    /// A scatter cushion, plumped up and leaning back.
    fn cushion(&mut self, at: [f32; 3], size: f32, c: Paint, lean: f32, roll: f32) {
        self.part(Solid::Pillow, at, [size, size * 0.94, size * 0.36], c)
            .tilt(roll)
            .pitch(-lean);
    }
    /// A pillow for a bed, lying down.
    fn pillow(&mut self, at: [f32; 3], size: [f32; 3], c: Paint, lean: f32) {
        self.part(Solid::Pillow, at, [size[0], size[2], size[1]], c)
            .pitch(-QUARTER + lean);
    }
    /// Diamond tufting between two corners of an upright panel, buttons and
    /// all. The panel leans back by `lean`.
    fn tufts(&mut self, at: [f32; 3], w: f32, h: f32, lean: f32, c: Paint) {
        let pitch = if w < 0.55 { 0.115 } else { 0.17 };
        let deep = pitch * 0.44;
        let across = (w / pitch).round().max(2.);
        let down = (h / pitch).round().max(2.);
        let (a, b) = (w / across, h / down);
        let from = self.parts.len();
        for j in 0..=(2 * down as i32) {
            for i in 0..=(across as i32) {
                let odd = j % 2 == 1;
                let x = (i as f32 + if odd { 0.5 } else { 0. } - across * 0.5) * a;
                let y = (j as f32 * 0.5 - down * 0.5) * b;
                if x.abs() > w * 0.5 + 0.001 {
                    continue;
                }
                let inside = x.abs() < w * 0.5 - 0.01 && y.abs() < h * 0.5 - 0.01;
                if odd == (j % 4 == 1) || !odd {
                    if inside && odd {
                        // Each diamond is a small pinched pad.
                        let s = a.min(b) * std::f32::consts::FRAC_1_SQRT_2 * 1.42;
                        self.part(Solid::Pillow, [x, y, 0.], [s, s, deep], c)
                            .tilt(PI / 4.);
                    } else if inside {
                        let s = a.min(b) * std::f32::consts::FRAC_1_SQRT_2 * 1.42;
                        self.part(Solid::Pillow, [x, y, 0.], [s, s, deep], c)
                            .tilt(PI / 4.);
                    }
                } else if inside {
                    let s = a.min(b) * std::f32::consts::FRAC_1_SQRT_2 * 1.42;
                    self.part(Solid::Pillow, [x, y, 0.], [s, s, deep], c)
                        .tilt(PI / 4.);
                }
            }
        }
        for j in 0..=(2 * down as i32) {
            for i in 0..=(across as i32) {
                let odd = j % 2 == 0;
                let x = (i as f32 + if odd { 0.5 } else { 0. } - across * 0.5) * a;
                let y = (j as f32 * 0.5 - down * 0.5) * b;
                if x.abs() < w * 0.5 - 0.02 && y.abs() < h * 0.5 - 0.02 {
                    self.orb(
                        [x, y, 0.012],
                        [pitch * 0.13, pitch * 0.13, 0.014],
                        c.shade(0.72),
                    );
                }
            }
        }
        self.transform(
            from,
            Vec3::ZERO,
            Quat::from_rotation_x(-lean),
            Vec3::from(at),
        );
    }
    /// Upright channels side by side, as on a shell-backed sofa.
    fn channels(&mut self, at: [f32; 3], size: [f32; 3], lean: f32, c: Paint) {
        let n = (size[0] / 0.105).round().max(2.) as i32;
        let pitch = size[0] / n as f32;
        for i in 0..n {
            let x = at[0] + (i as f32 + 0.5) * pitch - size[0] * 0.5;
            self.pad([x, at[1], at[2]], [pitch - 0.002, size[1], size[2]], c)
                .pitch(-lean);
        }
    }
    /// Brass nails along an edge.
    fn nails(&mut self, a: [f32; 3], b: [f32; 3], c: Paint) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let n = (a.distance(b) / 0.036) as i32;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n.max(1) as f32);
            self.orb(p.to_array(), [0.014, 0.014, 0.011], c);
        }
    }
    /// A tongue of fire: a round belly drawn up to a point.
    fn flame(&mut self, at: [f32; 3], w: f32, h: f32, c: Paint) {
        let [x, y, z] = at;
        self.orb([x, y + h * 0.30, z], [w, h * 0.60, w * 0.8], c);
        self.part(
            Solid::Cone,
            [x, y + h * 0.66, z],
            [w * 0.93, h * 0.70, w * 0.74],
            c,
        );
    }
    /// Use the same print selection as the final framed artwork. The
    /// fractional channel supplies wet paint coverage to the room shader.
    pub(in crate::life) fn on_easel(&self, painting: Product, amount: f32) -> Self {
        let mut wet = self.clone();
        let kit = Kit::new(painting, 0, true);
        let layer = 18 + kit.letter().unwrap_or(kit.seed as usize % 20);
        for panel in &mut wet.parts {
            if panel.paint.1 == 13 {
                panel.paint = kit.body.kind(13);
                panel.extra = 200. + layer as f32 + amount.clamp(0., 1.) * 0.75;
            }
        }
        wet
    }

    pub(super) fn make(
        &mut self,
        product: Product,
        swatch: u8,
        look: &Look,
        on: bool,
        growth: u8,
        sleepers: Sleepers,
    ) {
        let mut k = Kit::new(product, swatch, on);
        k.sleepers = sleepers;
        use Form::*;
        match k.f {
            Sofa | Armchair => self.sofa(k),
            Bench | Ottoman | Stool | Chair | Deckchair => self.seat(k),
            Bed | Bunk | Daybed => self.bed(k),
            Table | RoundTable | Console | Desk | CoffeeTable | SideTable | Drawing => {
                self.table(k)
            }
            Dresser | Wardrobe | Vanity | Bookshelf | Shelf | Cabinet | Chest | CoatStand
            | Basket | Screen => self.storage(k),
            Fridge | Cooker | Counter | Island | Sink | Washer | Dishwasher | Bar | Grill => {
                self.kitchen(k)
            }
            Toilet | Shower | Tub | Basin | Mirror | Rail => self.bath(k),
            Kettle | Microwave | Toaster | Coffee | Radio | Phone | Laptop | Speaker
            | Turntable | Record | ConsoleGame | Fan => self.appliance(k),
            Computer | Television | Projector | Fireplace | Camera | Telescope => self.equipment(k),
            Easel | Piano | Guitar | Drum | Violin | Machine | Workbench => self.maker(k),
            Blocks | Dollhouse | Teddy | Train | Horse | Slide | Swing => self.kids(k),
            Bike | Treadmill | Weights | Punchbag | Hoop => self.sport(k),
            Chess | Arcade | Foosball | Pool | Darts | Pinball | Cards => self.games(k),
            Planter | Flower | Tree | Pot | Greenhouse => self.plant(k, growth),
            Watering | Fountain | Birdhouse | Parasol => self.garden(k),
            FloorLamp | Lamp | Sconce | Pendant | Lantern | Neon | Candle => self.lighting(k),
            Rug | Carpet | Playmat | Doormat | Yoga | Art | Print | Frame | Board | Blinds
            | Clock | Vase | Bowl | Books | Globe | Sculpture | Aquarium => self.decor(k),
        }
        // The cloth the design is known for, and a livelier one for its
        // loose cushions and covers.
        let (kind, print) = k.stuff().paint();
        let spare = [3, 2, 5, 4, 18, 13, 10, 1][(k.chance(5) * 7.99) as usize];
        for p in &mut self.parts {
            if p.paint.1 == 2 && p.extra == 0. {
                match p.paint.owner() {
                    Some(0) => {
                        p.paint.1 = kind;
                        p.extra = print as f32;
                    }
                    Some(3) if p.kind == Solid::Pillow => p.extra = spare as f32,
                    _ => {}
                }
            }
        }
        if !look.plain() {
            self.restyle(&k, look);
        }
    }
    pub fn finishes(product: Product, finish: u8) -> [crate::life::style::Part; 4] {
        use crate::life::style::{Group, Part};
        let k = Kit::new(product, finish, true);
        let mut info = [k.body, k.timber, k.trim, k.pale].map(|p| {
            let [_, r, g, b] = p.0.to_be_bytes();
            Part {
                rgb: [r, g, b],
                ..Default::default()
            }
        });
        let mut area = [0.; 4];
        for p in Self::furniture(product, finish, true, 100).parts {
            let Some(index) = p.paint.owner() else {
                continue;
            };
            let part = &mut info[index];
            part.seen = true;
            let [x, y, z] = p.size.to_array();
            let a = x * y + y * z + z * x;
            if p.paint.can_recoat() {
                part.recoat = true;
                if a > area[index] {
                    part.group = Some(match p.paint.1 {
                        2 if matches!(p.extra as u8, 1 | 3 | 5 | 8..=14 | 18 | 20) => {
                            Group::Pattern
                        }
                        2 | 20 => Group::Cloth,
                        _ => Group::Solid,
                    });
                    area[index] = a;
                }
            }
        }
        info
    }
    /// Give each part of a finished piece the coat the player chose. Shades
    /// of a colour stay shades of the new one.
    fn restyle(&mut self, k: &Kit, look: &Look) {
        let level = |c: Vec3| c.dot(vec3(0.3, 0.55, 0.15)).max(0.02);
        let from = [k.body, k.timber, k.trim, k.pale].map(|p| level(p.color()));
        for p in &mut self.parts {
            let Some(n) = p.paint.owner() else { continue };
            let Some(Coat { rgb, stuff }) = look.0[n] else {
                continue;
            };
            let k = if n == 3 {
                1.
            } else {
                (level(p.paint.color()) / from[n]).clamp(0.4, 1.5)
            };
            let c = rgb.map(|v| (v as f32 / 255. * k).min(1.));
            p.paint = p.paint.with(c);
            // Light still shines through a shade, and glass stays glass.
            if stuff != Stuff::AsMade && p.paint.can_recoat() {
                let (kind, print) = stuff.paint();
                p.paint.1 = kind;
                p.extra = print as f32;
            }
        }
    }
}
