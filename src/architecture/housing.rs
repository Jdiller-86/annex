use super::*;

mod detached;
mod patterns;
mod skyline;
mod storefront;
mod towers;
use towers::Profile;
#[cfg(test)]
mod tests;

/// The rendering choices for one address. Dimensions, occupancy, and the
/// floor levels used during construction still come directly from Lot::plan.
#[derive(Clone, Copy)]
struct Building {
    p: Plan,
    family: Family,
    material: f32,
    commerce: bool,
    high: bool,
    wealth: u8,
    form: usize,
    label: usize,
}

impl Building {
    fn trim(self) -> Vec3 {
        let ashlar = match self.family {
            Family::Heritage => color(0xdfcaa6),
            Family::Contemporary => color(0xced2cf),
            Family::Garden => color(0xe4d2b4),
        };
        let ashlar = if self.high {
            match self.form {
                0 | 7 => ashlar.lerp(self.p.accent, 0.67),
                2 | 5 => ashlar.lerp(self.p.wall, 0.57),
                3 | 6 => ashlar.lerp(color(0xfff8ea), 0.63),
                _ => ashlar,
            }
        } else {
            ashlar
        };
        match self.wealth {
            1 => ashlar.lerp(self.p.wall, 0.32),
            2 => ashlar.lerp(STONE, 0.19),
            _ => ashlar,
        }
    }

    fn balustrade(self) -> (Vec3, f32) {
        if self.family == Family::Garden {
            return (color(0x66743f), HEDGE);
        }
        match self.wealth {
            1 => (self.p.accent.lerp(CHARCOAL, 0.42), METAL),
            2 if self.material == BRICK => (self.trim(), PLASTER),
            _ => (DARK_GLASS.lerp(self.p.accent, 0.14), GLASS),
        }
    }
}

impl Kit<'_> {
    // Neighbours are one or two address increments apart. A two-step
    // phase change between blocks keeps both increments distinct.
    fn street_form(&self) -> usize {
        let (number, side) = self.parcel.frontage();
        let shift = (hash((number / 13) as u32) & 2) as usize;
        (number * 3 + side * 2 + shift) % 7
    }

    fn building(&self, mut p: Plan, lot: &Lot) -> Building {
        let commerce = matches!(lot.zone, Zone::Commerce | Zone::Office);
        let high = lot.stage == 3;
        let wealth = lot.wealth.clamp(1, 3);
        let (address, side) = self.parcel.frontage();
        let form = if commerce {
            (address * 5 + side * 3) % 9
        } else {
            self.street_form()
        };
        let label = if high {
            // Retain the two sides' separate hotel and bank frontages
            // when a tower rises across from a smaller storefront.
            [30, 31, if side == 0 { 3 } else { 14 }][address % 3]
        } else {
            [6, 5, 0, 1, 4, 7, 2, 3, 11, 9, 13, 8, 15, 10, 14, 12][side * 8 + address % 8]
        };
        if commerce && p.floors <= 4 {
            p.accent = storefront::paint(label, p.accent);
        }
        let material = match self.family {
            Family::Heritage if commerce => OFFICE,
            Family::Heritage => BRICK,
            Family::Contemporary if commerce || self.r(6) < 0.24 + wealth as f32 * 0.14 => {
                // Select the glass independently of the silhouette. A row
                // of bank towers should not all have the same blue coating.
                let finishes = [
                    0x346c74, 0x879ea7, 0x99694b, 0x446488, 0x5c9080, 0x394150, 0xabc4c5, 0x51625e,
                    0x877e76,
                ];
                let tint = finishes[(hash(lot.seed ^ 0x162a) as usize + form) % finishes.len()];
                p.wall = p.wall.lerp(color(tint), if high { 0.87 } else { 0.72 });
                CURTAIN
            }
            Family::Garden if commerce => OFFICE,
            _ => APARTMENT,
        };
        if high {
            self.tower_palette(&mut p, material, form);
        }
        Building {
            p,
            family: self.family,
            material,
            commerce,
            high,
            wealth,
            form,
            label,
        }
    }

    pub(super) fn urban(&mut self, p: Plan, lot: &Lot, site: plans::Site) {
        let b = self.building(p, lot);
        let Building {
            p,
            commerce,
            high,
            form,
            ..
        } = b;
        let retail = lot.zone == Zone::Commerce && p.floors <= 4;
        let approach = streetscape::Approach::new(lot, p);
        let setback = approach.depth;
        let front = setback - self.parcel.size.y * 0.5;
        let base = vec3(0., 0., front + p.depth * 0.5);
        let design = site.block(lot, p);
        let podium = if high { design.build.base.max(2) } else { 1 };
        let top = base + Vec3::Y * (podium as f32 * p.floor_height);
        let base_color = match self.family {
            Family::Heritage => p.wall.lerp(COPPER, 0.28),
            Family::Contemporary => p.wall.lerp(CHARCOAL, 0.52),
            Family::Garden => p.wall.lerp(color(0xc38952), 0.38),
        };
        if high {
            self.tower_base(b);
        } else {
            self.pad(
                if commerce {
                    color(0xa2a09b)
                } else {
                    color(0xb3aea0)
                },
                PAVEMENT,
            );
        }
        let first_wall = self.parts.len();
        self.block(
            base,
            vec3(p.width, top.y, p.depth),
            base_color,
            if lot.zone == Zone::Commerce && !high {
                window_display(b.label)
            } else if commerce {
                SHOP
            } else {
                BRICK
            },
            FAR,
        );
        // One-storey showrooms and garden markets already have a continuous
        // projecting roof on this line. Don't stack a second fascia under it.
        if p.floors > 1 || self.family == Family::Heritage {
            self.block(
                top - Vec3::Y * 0.25,
                vec3(p.width + 0.62, 0.38, p.depth + 0.62),
                if retail { p.accent } else { b.trim() },
                PLASTER,
                DISTRICT,
            );
        }

        match self.profile(b) {
            Some(Profile::Arcade) => self.arcade(b, top, podium, design.build.step),
            Some(Profile::Lantern) => self.lantern_tower(b, top, podium),
            Some(Profile::Gallery) => self.gallery_tower(b, top, podium, design.build.step),
            Some(Profile::Prism) => self.prism_tower(b, top, podium),
            None if self.patterned(b, site.corner) => {
                self.planned_block(b, top, design, site.corner > 0.)
            }
            None => match self.family {
                _ if retail => self.shop_block(b, top),
                Family::Heritage | Family::Contemporary
                    if high
                        && p.floors >= 21
                        && matches!(form, 0 | 3 | 5 | 8)
                        && self.r(0x1d65) < 0.41 =>
                {
                    self.stepped_tower(b, top, podium)
                }
                Family::Heritage if !commerce && !high && form <= 1 => self.walk_up(b, top),
                Family::Heritage
                    if high && matches!((commerce, form), (true, 0) | (false, 1 | 6)) =>
                {
                    self.terraces(b, top)
                }
                Family::Heritage => self.masonry(b, top),
                Family::Garden if p.floors > 4 && matches!(form, 2 | 6) => self.wings(b, top),
                Family::Garden => self.garden_steps(b, top),
                Family::Contemporary
                    if commerce && (form == 1 || (form == 7 && self.r(401) < 0.52)) =>
                {
                    self.rotunda(b, top)
                }
                Family::Contemporary if (commerce && form == 2) || (!commerce && form == 4) => {
                    self.corner_block(b, top)
                }
                Family::Contemporary if p.floors > 4 && matches!(form, 3 | 5) => self.wings(b, top),
                Family::Contemporary => self.slab_block(b, top, podium),
            },
        }
        if high {
            self.tower_finish(b, first_wall);
        }
        let mirrored = site.corner > 0.;
        for part in &mut self.parts[first_wall..] {
            let [w, h, d, mat] = part.data.scale;
            if (3.0..4.0).contains(&mat) && part.shape == Shape::Box && w.min(d) > 3.5 && h > 2.5 {
                part.mount = design.mount(mirrored, part.data.origin[1] > self.elevation + 0.6);
            }
        }
        if lot.zone == Zone::Office {
            // A recessed lobby, metal canopy and twin columns in place of shop signs.
            let door = vec3(0., 0., front);
            let canopy = self.parts.len();
            self.block(
                door + vec3(0., 3.25, -0.86),
                vec3(5.7, 0.22, 1.86),
                b.trim(),
                METAL,
                BLOCK,
            );
            for sign in [-1., 1.] {
                self.block(
                    door + vec3(sign * 2.5, 0., -1.55),
                    vec3(0.23, 3.25, 0.23),
                    b.trim(),
                    METAL,
                    STREET,
                );
                self.carries(canopy);
            }
        } else if commerce {
            self.shop_entry(b, front, setback);
            if site.corner != 0. {
                self.shop_return(b, front, site.corner);
            }
        } else {
            self.apartment_entry(b, front);
        }
        for side in [-1., 1.] {
            let salt = if side < 0. { 18 } else { 97 };
            let empty = 0.42 + 0.05 * b.wealth as f32;
            let stall = !commerce && approach.parking && self.r(salt + 800) > empty;
            if stall {
                self.car(
                    vec3(side * p.width * 0.29, 0., -self.parcel.size.y * 0.5 + 2.8),
                    salt,
                );
            }
            // Preserve both possible directions of a returning flight.
            if site.front_steps() >= setback {
                continue;
            }
            if commerce {
                self.shop_planter(side, setback, salt);
            } else {
                self.apartment_garden(b, side, setback, stall, salt);
            }
        }
    }

    /// Cylindrical office with a square lift shaft and one or two concentric
    /// roof drums. The shaft stands on the podium, beyond the curved glazing.
    fn rotunda(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let d = p.depth;
        let w = if b.high && b.form == 7 {
            p.width * 0.83
        } else {
            p.width
        };
        let height = p.floors as f32 * p.floor_height - top.y;
        let roof = top + Vec3::Y * height;
        self.piece(Shape::Tube, top, vec3(w, height, d), p.wall, 3.9, FAR);
        self.piece(
            Shape::Tube,
            roof - Vec3::Y * 0.31,
            vec3(w + 0.36, 0.63, d + 0.36),
            b.trim(),
            METAL,
            DISTRICT,
        );
        let shaft = top
            + vec3(
                if self.r(317) > 0.5 {
                    0.34 * w
                } else {
                    -0.34 * w
                },
                0.,
                0.26 * d,
            );
        self.block(
            shaft,
            vec3(w * 0.284, height, d * 0.41),
            b.trim(),
            OFFICE,
            FAR,
        );
        let roof_plan = self.r(324);
        let gallery = roof_plan < if b.high { 0.42 } else { 0.18 };
        let levels = if b.high && !gallery && self.r(319) < 0.6 {
            2
        } else {
            1
        };
        for i in 0..levels {
            let fraction = if gallery {
                0.81
            } else {
                0.71 - 0.22 * i as f32
            };
            let base = roof + Vec3::Y * (i as f32 * 1.9);
            self.piece(
                Shape::Tube,
                base,
                vec3(w * fraction, 1.91, d * fraction),
                if i == 0 { CHARCOAL } else { p.accent },
                METAL,
                FAR,
            );
            self.piece(
                Shape::Tube,
                base + Vec3::Y * 1.67,
                vec3(w * fraction + 0.48, 0.29, d * fraction + 0.48),
                b.trim(),
                DRUM,
                DISTRICT,
            );
            // The serviced decks carry solid paving below their equipment.
            if roof_plan < 0.72 {
                self.parts.last_mut().unwrap().data.color[3] += 1.;
            }
        }
        let deck = roof + Vec3::Y * (levels as f32 * 1.9 + 0.06);
        if gallery {
            // The elliptical lantern stands on a single broad drum. Leave
            // a maintenance walk outside the glazing all the way round.
            let tint = if self.r(448) < 0.5 {
                color(0x1d4953)
            } else {
                color(0x30415b)
            };
            let rise = (w.min(d) * (0.24 + self.r(449) * 0.25)).clamp(2.36, 8.2);
            self.piece(
                Shape::Lantern,
                deck,
                vec3(w * 0.68, rise, d * 0.68),
                tint,
                LANTERN,
                DISTRICT,
            );
        } else if roof_plan < 0.72 {
            // Leave a clear path round the louvred chiller bank.
            let span = if levels == 1 { 0.71 } else { 0.49 };
            let size = vec3(w * span * 0.47, 1.12, d * span * 0.23);
            for side in [-1., 1.] {
                self.block(
                    deck + Vec3::Z * side * size.z * 0.66,
                    size,
                    STEEL,
                    CHILLER,
                    DISTRICT,
                );
            }
        }
        self.block(
            shaft + Vec3::Y * (height - 0.28),
            vec3(w * 0.292, 0.59, d * 0.421),
            b.trim(),
            METAL,
            BLOCK,
        );
    }

    /// Place every floor course, stair riser and projecting balcony against
    /// its actual wall before computing the inset upper floors.
    fn slab_block(&mut self, b: Building, top: Vec3, podium: u32) {
        let Building {
            p,
            commerce,
            high,
            wealth,
            form,
            material,
            ..
        } = b;
        let side = if self.r(27) < 0.5 { -1. } else { 1. };
        let inset = if self.r(19) > 0.38 {
            0.83 + 0.14 * self.r(22)
        } else {
            1.
        };
        let mut w = p.width * inset;
        let mut d = p.depth * inset;
        let mut base = top + vec3(-side * (p.width - w) * 0.35, 0., (p.depth - d) * 0.31);
        let upper = if high && (self.r(24) > 0.31 || commerce && form == 6) {
            ((p.floors - podium) as f32 * (0.16 + 0.16 * self.r(25))).round() as u32
        } else if !high
            && p.floors >= 4
            && (form == 6 || !commerce && wealth == 3 && self.r(26) < 0.56)
        {
            1
        } else {
            0
        };
        let levels = p.floors - podium - upper;
        let height = levels as f32 * p.floor_height;
        self.block(base, vec3(w, height, d), p.wall, material, FAR);
        let trim = b.trim();
        let band = if commerce {
            trim
        } else {
            p.wall.lerp(p.accent, 0.38)
        };
        // Exposed stair bays alternate with opaque service risers. Keep
        // both inside the same edge projection and below the first setback.
        let (offset, run, finish) = if high {
            match form {
                0 | 4 => (-0.19, 0.24, METAL),
                1 | 7 => (0.12, 0.35, CURTAIN),
                2 | 8 => (0.24, 0.21, METAL),
                _ => (0., 0.30, OFFICE),
            }
        } else {
            (0.083, 0.38, if commerce { OFFICE } else { BRICK })
        };
        self.block(
            base + vec3(side * (w * 0.46 + 0.14), 0., d * offset),
            vec3(w * 0.15, height, d * run),
            if high { p.tile.lerp(band, 0.31) } else { band },
            finish,
            DISTRICT,
        );
        let face = base - Vec3::Z * d * 0.5;
        if commerce {
            if form == 6 || form == 4 {
                for x in [-0.46, -0.18, 0.18, 0.46] {
                    self.block(
                        face + Vec3::X * (x * w),
                        vec3(0.48, height, 0.64),
                        trim.lerp(p.wall, 0.2),
                        PLASTER,
                        BLOCK,
                    );
                }
            } else {
                let stride = match (high, form) {
                    (true, 7) => 5,
                    (true, _) => 4,
                    _ => 2,
                };
                for level in (1..levels).step_by(stride) {
                    self.block(
                        base + Vec3::Y * (level as f32 * p.floor_height - 0.14),
                        vec3(w + 0.76, 0.32, d + 0.76),
                        if wealth == 1 { p.accent } else { trim },
                        METAL,
                        BLOCK,
                    );
                }
            }
        } else {
            for sign in [-1., 1.] {
                self.block(
                    face + Vec3::X * (sign * (w * 0.5 - 0.25)),
                    vec3(0.46, height, 0.43),
                    trim.lerp(p.wall, 0.2),
                    PLASTER,
                    BLOCK,
                );
            }
            let alternating = self.r(67) > 0.52;
            // Leave a full unprojected storey between balcony groups.
            for row in (1..levels).filter(|row| row % 3 != 0) {
                let direction = if alternating && row % 3 == 2 {
                    -side
                } else {
                    side
                };
                let offset = if wealth == 3 {
                    0.
                } else {
                    0.21 * w * direction
                };
                let span = w * match wealth {
                    1 => 0.31,
                    2 => 0.45,
                    _ => 0.71,
                };
                let at = face + vec3(offset, row as f32 * p.floor_height, 0.);
                self.balcony(b, at, span);
            }
        }
        let mut roof = base + Vec3::Y * height;
        if upper > 0 {
            self.block(
                roof - Vec3::Y * 0.23,
                vec3(w + 0.47, 0.39, d + 0.47),
                trim,
                PLASTER,
                DISTRICT,
            );
            let (width, depth, shift, retreat) = match (high, form) {
                (true, 0 | 8) => (0.84, 0.66, -0.05, 0.08),
                (true, 1 | 4) => (0.64, 0.87, 0.14, 0.035),
                _ => (if commerce { 0.71 } else { 0.78 }, 0.79, 0.072, 0.08),
            };
            let offset = vec3(side * w * shift, 0., d * retreat);
            let slab = glam::vec2(w, d);
            base = roof + offset;
            w *= width;
            d *= depth;
            if high && self.r(825) < 0.16 + 0.17 * wealth as f32 {
                self.planted_step(
                    b,
                    roof + Vec3::Y * 0.15,
                    slab,
                    glam::vec2(w, d),
                    offset.xz(),
                );
            }
            let cap = upper as f32 * p.floor_height;
            self.block(
                base,
                vec3(w, cap, d),
                p.wall.lerp(trim, 0.33),
                if commerce { CURTAIN } else { material },
                FAR,
            );
            roof = base + Vec3::Y * cap;
        }
        if form == 6 || (!high && p.floors < 7 && self.r(91) > 0.55) {
            // A cantilevered glass lantern, shadow gap and long white blade.
            let rise = if high { 4.47 } else { 1.61 };
            let crown = roof + vec3(-0.11 * side * w, 0., 0.09 * d);
            self.block(
                crown,
                vec3(w * 0.71, rise, d * 0.69),
                p.wall,
                CURTAIN,
                DISTRICT,
            );
            let angled = high && self.r(110) < 0.62;
            self.piece(
                if angled { Shape::ShedRoof } else { Shape::Box },
                crown + Vec3::Y * rise,
                vec3(
                    w * 0.71 + 1.73,
                    if angled {
                        5.46 + self.r(111) * 6.3
                    } else {
                        0.33
                    },
                    d * 0.69 + 1.54,
                ),
                if angled {
                    p.accent.lerp(DARK_GLASS, 0.55)
                } else {
                    trim
                },
                if angled { ROOF_LIGHT } else { PLASTER },
                DISTRICT,
            );
            self.block(
                roof - Vec3::Y * 0.21,
                vec3(w + 0.84, 0.38, d + 0.74),
                CHARCOAL,
                METAL,
                BLOCK,
            );
        } else if high || (!commerce && wealth == 3) {
            self.flat_roof(roof, w, d);
            // A narrow lift head, a long plant screen or a centred penthouse.
            // Keep the front half of the roof clear for the garden.
            let (span, run, shift, height) = match (high, form) {
                (true, 1 | 4 | 7) => (0.34, 0.48, 0.19, 4.48 + self.r(104) * 2.23),
                (true, 0 | 8) => (0.68, 0.29, -0.09, 2.59 + self.r(104) * 1.34),
                (true, _) => (0.48, 0.38, 0., 2.14 + self.r(104) * 2.39),
                _ => (0.48, 0.38, 0., 1.92),
            };
            // On the taller office heads a pair of fins carries the
            // setback's mullions up past the roof to frame the louvres.
            let fins = high && commerce && matches!(form, 4 | 7);
            let z = if fins { 0.5 - run * 0.5 } else { 0.153 };
            let mechanical = roof + vec3(side * w * shift, 0., d * z);
            if fins {
                for edge in [-1., 1.] {
                    self.block(
                        base + vec3(
                            side * w * shift + edge * (w * span * 0.5 - 0.19),
                            0.,
                            d * 0.5,
                        ),
                        vec3(0.49, roof.y - base.y + height, 0.87),
                        trim,
                        PLASTER,
                        DISTRICT,
                    );
                }
            }
            self.block(
                mechanical,
                vec3(w * span, height, d * run),
                if high { p.tile.lerp(band, 0.34) } else { band },
                if high { METAL } else { SHED },
                if high { FAR } else { DISTRICT },
            );
            self.block(
                mechanical + Vec3::Y * (height - 0.08),
                vec3(
                    w * span + 0.56,
                    0.23,
                    d * run + if fins { 1.05 } else { 0.62 },
                ),
                if fins { trim } else { p.tile },
                METAL,
                DISTRICT,
            );
            if !commerce && wealth == 3 {
                self.roof_garden(roof + vec3(0., 0.32, -0.25 * d), w * 0.79, d * 0.22);
            } else if commerce && self.r(109) > 0.47 {
                let spire = mechanical + Vec3::Y * height;
                self.block(spire, vec3(0.34, 6.4, 0.34), STEEL, METAL, DISTRICT);
                self.block(
                    spire + Vec3::Y * 6.4,
                    vec3(0.39, 0.36, 0.39),
                    color(0xf34d32),
                    LIGHT,
                    BLOCK,
                );
            }
        } else {
            self.rooftop(roof.x, roof.y, roof.z, w, d);
        }
    }

    fn balcony(&mut self, b: Building, face: Vec3, span: f32) {
        let (rail, material) = b.balustrade();
        let depth = 1.31 + 0.078 * (b.wealth - 1) as f32;
        let slab = face - Vec3::Z * (depth * 0.5 - 0.12);
        self.block(slab, vec3(span, 0.19, depth), b.trim(), PLASTER, STREET);
        self.block(
            slab + vec3(0., 0.19, -depth * 0.5 + 0.075),
            vec3(span, 0.95, 0.12),
            rail,
            material,
            STREET,
        );
        for side in [-1., 1.] {
            self.block(
                slab + vec3(side * (0.5 * span - 0.055), 0.19, -0.017),
                vec3(0.11, 0.95, depth - 0.19),
                rail,
                material,
                CLOSE,
            );
        }
    }

    /// Stair flats pair a recessed glazed landing with either two ridges
    /// or a flat parapet. Exposed end walls get their own material.
    fn walk_up(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let (w, d) = (p.width, p.depth);
        let height = (p.floors - 1) as f32 * p.floor_height;
        let stair = top + Vec3::Z * d * 0.035;
        let trim = b.trim();
        self.block(
            stair,
            vec3(w * 0.24, height + 0.75, d * 0.895),
            p.wall * 0.69,
            BRICK,
            FAR,
        );
        self.block(
            stair - Vec3::Z * (d * 0.45),
            vec3(w * 0.16, height + 0.69, 0.36),
            STEEL,
            CURTAIN,
            DISTRICT,
        );
        self.block(
            stair + Vec3::Y * (height + 0.73),
            vec3(w * 0.25, 0.24, d * 0.91),
            p.tile,
            METAL,
            BLOCK,
        );
        let span = w * 0.405;
        for side in [-1., 1.] {
            let paint = if side < 0. {
                p.wall
            } else {
                p.wall.lerp(p.accent, 0.23)
            };
            let base = top + Vec3::X * (side * w * 0.293);
            self.block(base, vec3(span, height, d * 0.976), paint, b.material, FAR);
            let eave = base + Vec3::Y * height;
            self.block(
                eave - Vec3::Y * 0.27,
                vec3(span + 0.55, 0.29, d + 0.23),
                trim,
                PLASTER,
                BLOCK,
            );
            let size = vec3(span + 0.62, span * (0.26 + 0.062 * self.r(312)), d + 0.36);
            if b.form == 0 {
                self.front_gable(eave, size, p.tile, SHINGLE, FAR);
                self.front_gable(
                    eave - Vec3::Z * (size.z * 0.5 + 0.02),
                    vec3(span, size.y * 0.89, 0.073),
                    paint,
                    PLASTER,
                    STREET,
                );
            } else if b.wealth == 3 || p.floors > 5 {
                self.block(
                    eave,
                    vec3(span + 0.21, 0.32, d + 0.05),
                    CHARCOAL,
                    METAL,
                    DISTRICT,
                );
                let at = eave + vec3(0., 0.31, d * 0.13);
                if b.wealth == 3 {
                    self.roof_garden(at, span * 0.75, d * 0.50);
                } else {
                    self.block(
                        at,
                        vec3(span * 0.63, 0.18, d * 0.41),
                        DARK_GLASS,
                        SOLAR,
                        BLOCK,
                    );
                }
            } else {
                self.piece(Shape::Hip, eave, size, p.tile, SEAM, FAR);
            }
            let face = base - Vec3::Z * (0.488 * d);
            for sign in [-1., 1.] {
                self.block(
                    face + Vec3::X * (sign * (0.5 * span - 0.16)),
                    vec3(0.32, height, 0.39),
                    trim,
                    PLASTER,
                    BLOCK,
                );
            }
            let shift = u32::from(side < 0. && b.wealth == 2 && p.floors > 3);
            for floor in (1 + shift..p.floors - 1).step_by(2) {
                self.balcony(
                    b,
                    face + Vec3::Y * (floor as f32 * p.floor_height),
                    span * (0.49 + 0.107 * b.wealth as f32),
                );
            }
        }
    }

    fn apartment_entry(&mut self, b: Building, front: f32) {
        let t = self.r(301);
        let pitch = if t < 0.48 { 2.59 } else { 2.9 + t * 0.78 };
        let bays = (b.p.width / pitch).round() as u32;
        // On an even grid both central windows fall behind the portal.
        let span = if bays.is_multiple_of(2) {
            1.81 * b.p.width / bays as f32
        } else {
            4.06
        };
        let stone = b.trim();
        let (surround, finish) = match self.family {
            Family::Heritage => (stone, PLASTER),
            Family::Contemporary => (b.p.accent, METAL),
            Family::Garden => (color(0xaa6d3e), TIMBER),
        };
        let width = match b.wealth {
            1 => 4.12,
            2 => span.max(4.58) + 0.58,
            _ => b.p.width * 0.47,
        };
        let depth = 1.04 + 0.37 * b.wealth as f32;
        let canopy = self.parts.len();
        let cap = vec3(0., 2.95, front - depth * 0.5 + 0.06);
        self.block(
            cap,
            vec3(width, 0.24, depth),
            if b.wealth == 3 { CHARCOAL } else { b.p.accent },
            METAL,
            BLOCK,
        );
        match self.family {
            Family::Heritage => self.front_gable(
                cap + Vec3::Y * 0.22,
                vec3(width + 0.14, (width * 0.145).min(1.18), depth + 0.19),
                stone,
                PLASTER,
                STREET,
            ),
            Family::Garden => {
                self.block(
                    cap + vec3(0., 0.22, -depth * 0.5 + 0.18),
                    vec3(width - 0.09, 0.55, 0.68),
                    color(0x668347),
                    HEDGE,
                    STREET,
                );
                self.parts.last_mut().unwrap().mount = Mount::Wall;
            }
            Family::Contemporary => {}
        }
        if b.wealth > 1 || self.family == Family::Garden {
            for side in [-1., 1.] {
                self.block(
                    vec3(side * 1.92, 0., front - depth + 0.36),
                    if self.family == Family::Contemporary {
                        vec3(0.14, 2.98, 0.68)
                    } else {
                        vec3(0.27, 2.98, 0.27)
                    },
                    surround,
                    finish,
                    CLOSE,
                );
                self.carries(canopy);
            }
        }
        self.block(
            cap - Vec3::Y * 0.078,
            vec3(2.74, 0.08, 0.41),
            color(0xffde9c),
            LIGHT,
            CLOSE,
        );
        self.parts.last_mut().unwrap().mount = Mount::Wall;
    }

    fn apartment_garden(&mut self, b: Building, side: f32, setback: f32, stall: bool, salt: u32) {
        let edge = self.parcel.size * 0.5;
        let inner = if stall {
            0.29 * b.p.width + 1.43
        } else if b.wealth == 3 {
            b.p.width * 0.235 + 0.26
        } else {
            2.79 + 0.42 * self.r(salt + 840)
        };
        let width = edge.x - inner - 0.39;
        let depth = setback - 0.89;
        let bed = vec3(
            side * (inner + 0.5 * width),
            0.,
            -edge.y + 0.35 + depth * 0.5,
        );
        let manicured = b.wealth == 3 || (b.wealth == 2 && self.r(salt + 26) > 0.36);
        let lawn = color(0x68744a).lerp(color(0x77854f), self.r(salt + 126));
        // Towers stand in a paved forecourt with raised beds. Lower blocks on
        // quieter streets keep a strip of grass behind the kerb.
        let raised = if b.high || self.r(salt + 31) < 0.3 {
            self.block(
                bed,
                vec3(width, 0.44, depth),
                b.trim() * 0.86,
                PLASTER,
                STREET,
            );
            self.block(
                bed + Vec3::Y * 0.4,
                vec3(width - 0.34, 0.16, depth - 0.34),
                lawn * 0.82,
                HEDGE,
                STREET,
            );
            0.44
        } else {
            self.block(bed, vec3(width, 0.11, depth), lawn, LAWN, STREET);
            0.
        };
        if self.r(salt + 122) > 0.36 {
            let radius = 0.46 * width.min(depth);
            let height = (5.3 + 2.7 * self.r(salt + 123)).min(radius / 0.37);
            self.tree_at(bed + Vec3::Y * raised, height, salt + 155);
        }
        if self.r(salt + 23) > 0.43 {
            let length = self.parcel.size.y - setback - 0.8;
            let border = vec3(side * (edge.x - 0.59), 0., edge.y - 0.41 - length * 0.5);
            self.block(
                border,
                vec3(0.76, 0.62 + 0.53 * self.r(salt + 25), length),
                color(0x536a39),
                HEDGE,
                STREET,
            );
        } else if b.high && self.elevation - self.curb > 0.75 {
            // Protect the exposed end of a raised forecourt where the
            // hedge stops. Keep the full width of the graded approach.
            self.block(
                vec3(side * (edge.x - 0.2), 0., 0.),
                vec3(0.24, 0.93, self.parcel.size.y - 0.35),
                b.trim().lerp(b.p.tile, 0.41),
                PLASTER,
                STREET,
            );
        }
        if width > 3.6 && depth > 2.2 && manicured {
            self.block(
                bed - Vec3::Z * (depth * 0.5 - 0.24),
                vec3(width - 0.27, 0.68, 0.43),
                color(0x537443),
                HEDGE,
                CLOSE,
            );
        }
    }

    /// Keep a usable terrace beside a planted strip. Narrow ledges only
    /// have room for the planter itself.
    fn roof_garden(&mut self, at: Vec3, w: f32, d: f32) {
        let leaf = color(0x44543a).lerp(color(0x6d7a48), self.r(820));
        let terrace = w.min(d) > 2.2;
        let run = if terrace {
            (d * 0.31).clamp(0.96, 1.45)
        } else {
            d - 0.21
        };
        let (paint, material) = if terrace {
            (color(0xac805c), TIMBER)
        } else {
            (STONE, PLASTER)
        };
        self.block(at, vec3(w, 0.25, d), paint, material, STREET);
        self.block(
            at + vec3(0., 0.24, (run - d) * 0.5 + 0.105),
            vec3(w - 0.24, 0.49 + 0.32 * self.r(821), run),
            leaf,
            HEDGE,
            STREET,
        );
        if terrace && d > 3.4 {
            self.block(
                at + vec3(w * 0.25, 0.24, run * 0.5),
                vec3(w * 0.41, 0.67, d - run - 0.39),
                leaf * 0.87,
                HEDGE,
                STREET,
            );
        }
    }

    /// L-shaped plan with a tall service core at one end, a shorter street
    /// wall, and a roof terrace behind a low parapet.
    fn corner_block(&mut self, b: Building, top: Vec3) {
        let Building {
            p,
            commerce,
            material,
            ..
        } = b;
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32 - top.y;
        let podium = ((h / p.floor_height) * (0.41 + self.r(311) * 0.32))
            .round()
            .max(1.)
            * p.floor_height;
        let side = if self.r(312) < 0.5 { -1. } else { 1. };
        let stone = b.trim();
        let head = top + vec3(side * w * 0.172, 0., d * 0.075);
        let lower = top + vec3(-side * w * 0.042, 0., -d * 0.217);
        let core = top + vec3(side * w * 0.32, 0., d * 0.214);
        let core_height = h + 1.25 + 1.35 * self.r(317);
        self.block(head, vec3(w * 0.636, h, d * 0.814), p.wall, material, FAR);
        self.block(
            lower,
            vec3(w * 0.89, podium, d * 0.542),
            p.wall.lerp(p.accent, 0.36),
            material,
            FAR,
        );
        if b.high {
            self.corner_stair(b, core, side, h, core_height + 0.72);
        } else {
            self.block(
                core,
                vec3(w * 0.37, core_height, d * 0.555),
                if commerce {
                    STEEL
                } else {
                    p.tile.lerp(CHARCOAL, 0.35)
                },
                if commerce { CURTAIN } else { METAL },
                FAR,
            );
            for z in [0.015, 0.221, 0.429] {
                self.block(
                    top + vec3(side * w * 0.506, 0., d * z),
                    vec3(0.29, core_height + 0.22, 0.27),
                    stone,
                    PLASTER,
                    DISTRICT,
                );
            }
            self.block(
                core + Vec3::Y * core_height,
                vec3(w * 0.38, 0.44, d * 0.56),
                stone,
                PLASTER,
                DISTRICT,
            );
        }
        self.block(
            head + Vec3::Y * (h - 0.19),
            vec3(w * 0.633 + 0.85, 0.58, d * 0.814 + 0.85),
            stone,
            PLASTER,
            DISTRICT,
        );
        let roof = head + vec3(0., h + 0.38, -d * 0.253);
        self.block(
            roof,
            vec3(w * 0.512, 0.17, d * 0.211),
            CHARCOAL,
            PAVEMENT,
            BLOCK,
        );
        self.block(
            roof + vec3(-w * 0.10, 0.16, 0.),
            vec3(w * 0.278, 0.21, d * 0.2),
            DARK_GLASS,
            SOLAR,
            BLOCK,
        );
        let vent = roof + vec3(w * 0.148, 0.16, 0.);
        self.block(vent, vec3(w * 0.18, 1.12, d * 0.17), STEEL, CHILLER, BLOCK);
        let deck = lower + Vec3::Y * podium;
        self.block(
            deck - Vec3::Y * 0.18,
            vec3(w * 0.899 + 0.42, 0.36, d * 0.557 + 0.26),
            stone,
            PLASTER,
            DISTRICT,
        );
        self.block(
            deck + vec3(0., 0.17, -d * 0.268),
            vec3(w * 0.888, 0.94, 0.15),
            CHARCOAL,
            METAL,
            BLOCK,
        );
        self.block(
            deck + vec3(-side * w * 0.44, 0.17, 0.),
            vec3(0.15, 0.94, d * 0.536),
            CHARCOAL,
            METAL,
            BLOCK,
        );
        self.roof_garden(deck + vec3(-side * w * 0.31, 0.17, 0.), w * 0.143, d * 0.42);
        if b.wealth > 1 {
            self.roof_garden(
                deck + vec3(-side * w * 0.155, 0.17, -d * 0.176),
                w * 0.135,
                d * 0.092,
            );
        }
        let stride = if commerce { 3 } else { 2 };
        for floor in ((stride - 1)..(h / p.floor_height).round() as usize).step_by(stride) {
            let level = floor as f32 * p.floor_height;
            if (level - podium).abs() < 0.1 {
                continue;
            }
            let (base, width, depth) = if level > podium {
                (head, w * 0.636, d * 0.814)
            } else {
                (lower, w * 0.89, d * 0.542)
            };
            let face = base + vec3(0., level, -depth * 0.5);
            if commerce {
                self.block(face, vec3(width, 0.24, 0.75), stone, PLASTER, BLOCK);
            } else {
                let span = width * (0.51 + 0.138 * b.wealth as f32);
                let offset = side * (width - span) * 0.42;
                let slab = face + vec3(offset, 0., -0.53);
                let (rail, material) = b.balustrade();
                self.block(slab, vec3(span, 0.2, 1.34), stone, PLASTER, BLOCK);
                self.block(
                    slab + vec3(0., 0.2, -0.58),
                    vec3(span, 0.94, 0.12),
                    rail,
                    material,
                    STREET,
                );
            }
        }
    }

    /// Recessed penthouses with limestone piers, or a quieter horizontal
    /// profile with projecting cornices and a planted setback.
    fn terraces(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let stories = p.floors - (top.y / p.floor_height).round() as u32;
        let cap = (stories / 6).max(1);
        let mid = (stories / 4).max(2);
        let trim = b.trim();
        let vertical = b.commerce || b.form == 6;
        let sign = if self.r(380) > 0.5 { -1. } else { 1. };
        let mut roof = top;
        for (i, levels) in [stories - cap - mid, mid, cap].into_iter().enumerate() {
            let w = p.width * (0.98 - 0.17 * i as f32);
            let d = p.depth * (0.98 - 0.18 * i as f32);
            let h = p.floor_height * levels as f32;
            let q = roof;
            let paint = p.wall.lerp(trim, 0.10 + i as f32 * 0.11);
            self.block(q, vec3(w, h, d), paint, b.material, FAR);
            for side in [-1., 1.] {
                if vertical {
                    for t in [-0.464, -0.176, 0.176, 0.464] {
                        self.block(
                            q + vec3(t * w, 0., side * d * 0.5),
                            vec3(0.051 * w, h + 0.34, 0.58),
                            trim,
                            PLASTER,
                            DISTRICT,
                        );
                    }
                } else {
                    let panel = q + vec3(0., 0., side * d * 0.5);
                    self.block(panel, vec3(w * 0.275, h, 0.41), p.accent, CURTAIN, BLOCK);
                    for floor in (1..levels).step_by(3) {
                        self.block(
                            panel + Vec3::Y * (floor as f32 * p.floor_height),
                            vec3(w, 0.24, 0.94),
                            trim,
                            PLASTER,
                            BLOCK,
                        );
                    }
                }
                let shaft = q + Vec3::X * (side * w * 0.5);
                self.block(
                    shaft,
                    vec3(0.61, h + 0.43, d * 0.285),
                    trim,
                    PLASTER,
                    DISTRICT,
                );
                self.block(
                    shaft,
                    vec3(0.82, h, d * 0.16),
                    p.accent.lerp(DARK_GLASS, 0.47),
                    OFFICE,
                    BLOCK,
                );
            }
            let lip = q + Vec3::Y * h;
            self.block(
                lip - Vec3::Y * 0.38,
                vec3(w + 0.75, 0.51, d + 0.75),
                trim,
                PLASTER,
                DISTRICT,
            );
            self.block(
                lip - Vec3::Y * 0.63,
                vec3(w + 0.36, 0.26, d + 0.36),
                CHARCOAL,
                METAL,
                BLOCK,
            );
            roof = lip;
            if i < 2 {
                if !vertical || (!b.commerce && b.wealth == 3) {
                    self.roof_garden(lip + vec3(0., 0.12, -d * 0.5 + 0.76), w * 0.69, 1.04);
                }
                roof += vec3(sign * p.width * 0.042, 0., p.depth * 0.041);
            }
        }
        self.block(
            roof,
            vec3(p.width * 0.415, 3.39, p.depth * 0.39),
            trim,
            if b.commerce { OFFICE } else { APARTMENT },
            FAR,
        );
        let crown = roof + Vec3::Y * 3.38;
        if vertical {
            self.block(
                crown,
                vec3(p.width * 0.45, 0.64, p.depth * 0.43),
                p.tile,
                METAL,
                DISTRICT,
            );
            let spire = 2.2 + self.r(38) * 5.4;
            self.tube(crown + Vec3::Y * 0.61, 0.93, spire, STEEL, METAL, DISTRICT);
            self.tube(
                crown + Vec3::Y * (0.52 + spire),
                0.21,
                3.62,
                STEEL,
                METAL,
                BLOCK,
            );
        } else {
            let needle = self.r(40) < 0.44;
            self.piece(
                if needle { Shape::Spire } else { Shape::Mansard },
                crown,
                vec3(
                    p.width * 0.465,
                    if needle {
                        10.81 + 6.3 * self.r(39)
                    } else {
                        5.27
                    },
                    p.depth * 0.43,
                ),
                if needle {
                    color(0x48726d).lerp(p.tile, 0.34)
                } else {
                    p.tile
                },
                SEAM,
                FAR,
            );
        }
    }

    /// Staggered, unequal wings sharing a glazed stair. Their two crowns
    /// differ in height, use and material, including in a rear view.
    fn wings(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let h = p.floors as f32 * p.floor_height - top.y;
        let left = self.r(198) < 0.5;
        let w = p.width * 0.475;
        let d = p.depth * 0.84;
        let short = (h / p.floor_height * (0.55 + 0.285 * self.r(199)))
            .round()
            .max(1.)
            * p.floor_height;
        let core = top + Vec3::Z * (0.04 * p.depth);
        self.block(
            core,
            vec3(p.width * 0.24, short, p.depth * 0.69),
            STEEL,
            CURTAIN,
            FAR,
        );
        for side in [-1., 1.] {
            let tall = (side < 0.) == left;
            let height = if tall { h } else { short };
            let base = top + vec3(side * w * 0.54, 0., side * p.depth * 0.079);
            let paint = if tall {
                p.wall
            } else {
                p.wall.lerp(p.accent, 0.43)
            };
            let material = if !tall && b.commerce && b.material == CURTAIN {
                OFFICE
            } else if !tall && b.high && b.family == Family::Contemporary && b.form == 5 {
                if b.material == CURTAIN {
                    APARTMENT
                } else {
                    CURTAIN
                }
            } else {
                b.material
            };
            self.block(base, vec3(w, height, d), paint, material, FAR);
            let roof = base + Vec3::Y * height;
            self.block(
                roof - Vec3::Y * 0.22,
                vec3(w + 0.52, 0.46, d + 0.46),
                if tall { p.tile } else { b.trim() },
                METAL,
                DISTRICT,
            );
            if b.family == Family::Garden {
                let deck = roof + Vec3::Y * 0.23;
                if tall && b.high && b.form == 6 {
                    self.piece(
                        Shape::Hip,
                        deck,
                        vec3(w + 0.68, w * 0.36, d + 0.63),
                        p.tile,
                        SEAM,
                        DISTRICT,
                    );
                } else if tall {
                    self.front_gable(
                        deck,
                        vec3(w + 0.63, w * 0.26, d + 0.58),
                        p.tile,
                        SEAM,
                        DISTRICT,
                    );
                } else {
                    self.block(
                        deck,
                        vec3(w - 0.43, 0.53, d - 0.49),
                        color(0x798e45),
                        HEDGE,
                        BLOCK,
                    );
                    for (j, z) in [-0.23, 0.18].into_iter().enumerate() {
                        self.tree_at(
                            deck + vec3(side * w * 0.09, 0.5, d * z),
                            3.42 + j as f32 * 0.82,
                            722 + j as u32,
                        );
                    }
                }
            } else if tall {
                if b.form == 5 {
                    let blade = roof + vec3(side * w * 0.29, 0.23, d * 0.08);
                    self.block(
                        blade,
                        vec3(w * 0.29, w * 0.49, d * 0.67),
                        p.accent,
                        CURTAIN,
                        DISTRICT,
                    );
                    self.piece(
                        if b.high { Shape::ShedRoof } else { Shape::Box },
                        blade + Vec3::Y * (w * 0.49),
                        vec3(
                            w * 0.29 + 0.65,
                            if b.high { d * 0.45 } else { 0.27 },
                            d * 0.67 + 0.83,
                        ),
                        if b.high { color(0x435d70) } else { b.trim() },
                        if b.high { ROOF_LIGHT } else { METAL },
                        if b.high { DISTRICT } else { BLOCK },
                    );
                } else {
                    self.block(
                        roof + vec3(0., 0.23, d * 0.12),
                        vec3(w * 0.66, 1.75, d * 0.51),
                        p.accent,
                        SHED,
                        DISTRICT,
                    );
                }
            } else if !b.commerce && b.wealth > 1 {
                self.roof_garden(roof + vec3(side * w * 0.09, 0.23, 0.), w * 0.54, d * 0.62);
            } else {
                self.block(
                    roof + Vec3::Y * 0.23,
                    vec3(w * 0.68, 0.20, d * 0.54),
                    DARK_GLASS,
                    SOLAR,
                    BLOCK,
                );
            }
            let face = base - Vec3::Z * 0.5 * d;
            for strip in [-0.454, 0.454] {
                self.block(
                    face + Vec3::X * (w * strip),
                    vec3(0.46, height + 0.2, 0.41),
                    b.trim().lerp(b.p.wall, 0.25),
                    PLASTER,
                    BLOCK,
                );
            }
            let timber = b.family == Family::Garden;
            let (shaft, size) = if b.high && (tall || timber) {
                let run = if timber { 0.21 } else { 0.14 };
                (
                    base + vec3(side * w * (0.5 - run * 0.5), 0., d * 0.5),
                    vec3(w * run, height - 0.18, 0.48),
                )
            } else {
                (
                    base + vec3(side * w * 0.487, 0., d * 0.24),
                    vec3(0.47, height - 0.18, d * 0.253),
                )
            };
            self.block(
                shaft,
                size,
                p.accent,
                if timber { TIMBER } else { METAL },
                DISTRICT,
            );
            let stride = if b.commerce && b.high { 3 } else { 2 };
            for level in (1..(height / p.floor_height).round() as usize).step_by(stride) {
                let anchor = face + Vec3::Y * (level as f32 * p.floor_height);
                if b.commerce {
                    self.block(anchor, vec3(w + 0.06, 0.21, 0.94), b.trim(), METAL, STREET);
                } else {
                    let (rail, material) = b.balustrade();
                    let span = w * (0.45 + 0.108 * b.wealth as f32);
                    self.block(
                        anchor - Vec3::Z * 0.47,
                        vec3(span, 0.18, 1.37),
                        b.trim(),
                        PLASTER,
                        STREET,
                    );
                    self.block(
                        anchor + vec3(0., 0.18, -1.06),
                        vec3(span, 0.94, 0.13),
                        rail,
                        material,
                        STREET,
                    );
                }
            }
        }
    }
}
