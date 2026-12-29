use super::*;

// Reuse the sign atlas's tenant identities for the fabric and the roofline.
// Keep a local colour component so two cafés in town needn't be a chain.
pub(super) fn paint(label: usize, local: Vec3) -> Vec3 {
    let paint = match label {
        0 | 7 | 15 => 0x236453,  // grocer, florist, pharmacy
        1 | 12 => 0xbc6434,      // bakery, noodles
        2 | 11 | 14 => 0x355880, // studio, optician, bank
        3 | 8 | 9 => 0x8c3641,   // hotel, bookshop, cinema
        5 | 10 => 0x206879,      // coffee shop, diner
        _ => 0x674666,
    };
    color(paint).lerp(local, 0.22)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shop {
    MarketHall,
    Inn,
    Glasshouse,
    Corner,
    Marquee,
    Merchant,
}

impl Shop {
    fn at(label: usize) -> Self {
        match label {
            0 => Self::MarketHall,
            5 | 13 => Self::Inn,
            2 | 4 | 7 => Self::Glasshouse,
            3 | 14 => Self::Corner,
            6 | 9 | 10 => Self::Marquee,
            _ => Self::Merchant,
        }
    }
}

impl Kit<'_> {
    pub(super) fn shop_block(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let (w, d) = (p.width, p.depth);
        let roof = vec3(0., p.floors as f32 * p.floor_height, top.z);
        let front = roof - Vec3::Z * d * 0.5;
        let trim = b.trim();
        let shop = Shop::at(b.label);
        if p.floors > 1 {
            let material = match self.family {
                Family::Contemporary => CURTAIN,
                Family::Heritage if matches!(shop, Shop::Inn | Shop::Corner | Shop::Marquee) => {
                    BRICK
                }
                _ => OFFICE,
            };
            let wall = if material == BRICK {
                p.wall.lerp(color(0xa65034), 0.56)
            } else {
                p.wall
            };
            self.block(top, vec3(w, roof.y - top.y, d), wall, material, FAR);
        }
        match self.family {
            Family::Heritage => self.high_street(b, shop, roof, front),
            Family::Contemporary => self.showroom(b, roof),
            Family::Garden => self.market_garden(b, roof),
        }
        // Keep the central passage at pavement height. The heritage corner
        // shop has a stair in place of the end pilaster.
        for side in [-1., 1.] {
            let width = w * 0.5 - 1.77;
            self.block(
                vec3(side * (1.77 + width * 0.5), 0., front.z - 0.065),
                vec3(width, 0.32, 0.19),
                p.accent,
                PLASTER,
                STREET,
            );
            if self.family != Family::Heritage || shop != Shop::Corner {
                let (paint, finish, depth) = match self.family {
                    Family::Heritage => (trim, PLASTER, 0.34),
                    Family::Contemporary => (trim, METAL, 0.78),
                    Family::Garden => (color(0x965d38), TIMBER, 0.48),
                };
                self.block(
                    vec3(side * (w * 0.5 - 0.15), 0., front.z - 0.083),
                    vec3(0.31, roof.y, depth),
                    paint,
                    finish,
                    BLOCK,
                );
            }
        }
    }

    fn high_street(&mut self, b: Building, shop: Shop, roof: Vec3, front: Vec3) {
        let p = b.p;
        let (w, d) = (p.width, p.depth);
        let trim = b.trim();
        match shop {
            Shop::MarketHall => {
                // Independent full-depth ridges meet over the masonry bay
                // lines. The timber gable inserts sit inside the verges.
                let count = if w > 20.6 { 3 } else { 2 };
                let span = (w + 0.54) / count as f32;
                self.block(
                    roof - Vec3::Y * 0.22,
                    vec3(w + 0.46, 0.24, d + 0.54),
                    trim,
                    PLASTER,
                    BLOCK,
                );
                for i in 0..count {
                    let x = (i as f32 + 0.5 - count as f32 * 0.5) * span;
                    let at = roof + Vec3::X * x;
                    self.front_gable(
                        at,
                        vec3(span, span * 0.257, d + 0.72),
                        p.tile.lerp(p.accent, 0.42),
                        SEAM,
                        DISTRICT,
                    );
                    self.front_gable(
                        at - Vec3::Z * (d * 0.5 + 0.38),
                        vec3(span - 0.43, span * 0.219, 0.071),
                        color(0xb48655),
                        TIMBER,
                        STREET,
                    );
                    self.block(
                        at + vec3(0., 0.29, -d * 0.5 - 0.42),
                        vec3(span * 0.38, 0.58, 0.09),
                        DARK_GLASS,
                        GLASS,
                        CLOSE,
                    );
                }
            }
            Shop::Inn => {
                self.block(
                    roof - Vec3::Y * 0.27,
                    vec3(w + 0.64, 0.28, d + 0.75),
                    trim,
                    PLASTER,
                    BLOCK,
                );
                let rise = (d * 0.192).min(3.39);
                self.piece(
                    Shape::Hip,
                    roof,
                    vec3(w + 0.75, rise, d + 0.84),
                    p.tile,
                    SHINGLE,
                    FAR,
                );
                let chimney = roof + vec3(w * 0.29, -0.05, d * 0.11);
                self.block(
                    chimney,
                    vec3(1.16, rise + 0.53, 0.94),
                    COPPER,
                    PLASTER,
                    BLOCK,
                );
                self.block(
                    chimney + Vec3::Y * (rise + 0.51),
                    vec3(1.38, 0.17, 1.14),
                    trim,
                    PLASTER,
                    STREET,
                );
            }
            Shop::Glasshouse => {
                self.flat_roof(roof, w, d);
                let monitor = roof + Vec3::Y * 0.24;
                self.block(
                    monitor,
                    vec3(w * 0.55, 1.12, d * 0.73),
                    p.accent,
                    GLASS,
                    DISTRICT,
                );
                self.front_gable(
                    monitor + Vec3::Y * 1.1,
                    vec3(w * 0.56, w * 0.067, d * 0.75),
                    p.accent,
                    SEAM,
                    DISTRICT,
                );
                for side in [-1., 1.] {
                    self.block(
                        roof + vec3(side * w * 0.38, 0.33, 0.),
                        vec3(w * 0.138, 0.21, d * 0.62),
                        DARK_GLASS,
                        SOLAR,
                        BLOCK,
                    );
                }
            }
            Shop::Corner => {
                self.flat_roof(roof, w, d);
                let side = if self.r(847) < 0.5 { -1. } else { 1. };
                let height = roof.y + 1.6 + self.r(849) * 1.19;
                let stair = vec3(side * w * 0.385, 0., front.z + 0.89);
                self.block(
                    stair,
                    vec3(w * 0.207, height, 2.54),
                    p.wall.lerp(COPPER, 0.47),
                    BRICK,
                    FAR,
                );
                self.block(
                    stair + Vec3::Y * (height - 0.23),
                    vec3(w * 0.207 + 0.54, 0.38, 3.02),
                    trim,
                    PLASTER,
                    DISTRICT,
                );
                for x in [-1., 1.] {
                    self.block(
                        stair + vec3(x * w * 0.085, 0., -1.31),
                        vec3(0.22, height + 0.42, 0.21),
                        p.accent,
                        METAL,
                        BLOCK,
                    );
                }
            }
            Shop::Merchant | Shop::Marquee => {
                // Stepped brick shop parapets and broad cinema marquees
                // silhouette against the sky without extra habitable floors.
                self.flat_roof(roof, w, d);
                let fascia = front + vec3(0., -0.21, 0.09);
                let width = if shop == Shop::Marquee {
                    0.69 * w
                } else {
                    0.43 * w
                };
                self.block(
                    fascia,
                    vec3(w + 0.23, 0.98, 0.88),
                    p.wall,
                    PLASTER,
                    DISTRICT,
                );
                self.block(
                    fascia + Vec3::Y * 0.92,
                    vec3(width, 0.72, 0.86),
                    p.accent,
                    PLASTER,
                    BLOCK,
                );
                self.block(
                    fascia + Vec3::Y * 1.6,
                    vec3(width + 0.41, 0.18, 1.02),
                    trim,
                    PLASTER,
                    STREET,
                );
                self.block(
                    roof + vec3(0., 0.33, d * 0.21),
                    vec3(w * 0.29, 0.89, 2.06),
                    STEEL,
                    SHED,
                    BLOCK,
                );
            }
        }
    }

    /// Slender blade walls enclose an offset, top-lit showroom. A roof
    /// plane cantilevers out toward the entry along the long side.
    fn showroom(&mut self, b: Building, roof: Vec3) {
        let p = b.p;
        let (w, d) = (p.width, p.depth);
        let side = if b.form.is_multiple_of(2) { -1. } else { 1. };
        let span = w * (0.35 + 0.042 * b.form as f32);
        let height = 1.21 + 1.43 * self.r(49);
        let gallery = roof + vec3(side * (w - span) * 0.366, 0., -d * 0.109);
        self.block(
            roof,
            vec3(w + 0.9, 0.35, d + 1.1),
            CHARCOAL,
            METAL,
            DISTRICT,
        );
        match b.form % 3 {
            0 => {
                // A raised monitor with a south-facing blade and a separate
                // service strip behind the last row of photovoltaic cells.
                self.block(
                    gallery,
                    vec3(span, height, d * 0.623),
                    p.wall,
                    CURTAIN,
                    DISTRICT,
                );
                self.block(
                    gallery + vec3(-side * 0.35, height, -0.51),
                    vec3(span + 1.46, 0.32, d * 0.623 + 1.81),
                    b.trim(),
                    PLASTER,
                    DISTRICT,
                );
                let spine = gallery + Vec3::X * side * (span * 0.5 - 0.28);
                self.block(
                    spine,
                    vec3(0.64, height + 0.57, d * 0.79),
                    p.accent,
                    METAL,
                    BLOCK,
                );
                self.block(
                    roof + vec3(0., 0.34, d * 0.343),
                    vec3(w * 0.79, 0.19, d * 0.14),
                    DARK_GLASS,
                    SOLAR,
                    BLOCK,
                );
            }
            1 => {
                // Parallel, full-depth roof lights stop short of a tall
                // end wall. Each strip has its own overhanging metal shade.
                for x in [-0.29, 0.02, 0.33] {
                    let at = roof + Vec3::X * (w * x * side);
                    self.block(
                        at,
                        vec3(w * 0.2, height * 0.68, d * 0.82),
                        p.wall,
                        GLASS,
                        BLOCK,
                    );
                    self.block(
                        at + Vec3::Y * (height * 0.68),
                        vec3(w * 0.23, 0.19, d * 0.87),
                        b.trim(),
                        METAL,
                        BLOCK,
                    );
                }
                self.block(
                    roof - Vec3::X * (w * 0.46 * side),
                    vec3(0.72, height + 0.4, d + 0.91),
                    p.accent,
                    PLASTER,
                    DISTRICT,
                );
            }
            _ => {
                let end = roof + vec3(-side * w * 0.29, 0., 0.11 * d);
                self.block(
                    end,
                    vec3(w * 0.36, height + 1.19, d * 0.67),
                    p.wall,
                    CURTAIN,
                    DISTRICT,
                );
                self.block(
                    end + Vec3::Y * (height + 1.18),
                    vec3(w * 0.36 + 0.72, 0.29, d * 0.67 + 0.76),
                    p.accent,
                    METAL,
                    BLOCK,
                );
                for z in [-0.29, 0., 0.29] {
                    self.block(
                        roof + vec3(w * side * 0.21, 0.34, d * z),
                        vec3(w * 0.49, 0.23, d * 0.26),
                        DARK_GLASS,
                        SOLAR,
                        BLOCK,
                    );
                }
            }
        }
        // Exterior fins flank the display, outside the central sign bay.
        for j in 0..3 {
            let at = vec3(
                side * (w * 0.5 - 0.71 - 0.41 * j as f32),
                0.,
                roof.z - d * 0.5 - 0.25,
            );
            self.block(at, vec3(0.13, roof.y, 0.68), b.trim(), METAL, STREET);
        }
    }

    /// The planted deck runs unbroken from one corner post to the next.
    /// Keep a lower garden in front of the taller glazed ridge light.
    fn market_garden(&mut self, b: Building, roof: Vec3) {
        let p = b.p;
        let (w, d) = (p.width, p.depth);
        let leaf = color(0x557d3b).lerp(color(0x94aa59), self.r(670));
        self.block(
            roof,
            vec3(w + 0.74, 0.31, d + 0.75),
            color(0x955f38),
            TIMBER,
            DISTRICT,
        );
        self.block(
            roof + Vec3::Y * 0.3,
            vec3(w + 0.42, 0.39, d + 0.44),
            leaf,
            HEDGE,
            BLOCK,
        );
        let span = w * (0.33 + 0.038 * b.form as f32);
        let lantern = roof + vec3(0., 0.30, d * 0.06);
        if b.form.is_multiple_of(3) {
            // A winter garden sits between the beds under a barrel vault.
            self.piece(
                Shape::Tunnel,
                lantern,
                vec3(span, 3.21, d * 0.65),
                color(0x689891),
                GLASS,
                BLOCK,
            );
        } else {
            self.block(
                lantern,
                vec3(span, 1.72, d * 0.54),
                p.accent,
                GLASS,
                DISTRICT,
            );
            let shape = if b.form.is_multiple_of(2) {
                Shape::Gable
            } else {
                Shape::Hip
            };
            self.piece(
                shape,
                lantern + Vec3::Y * 1.71,
                vec3(span + 1.37, 1.18 + d * 0.052, d * 0.54 + 1.48),
                p.tile,
                SEAM,
                DISTRICT,
            );
        }
        for side in [-1., 1.] {
            let bed = roof + vec3(side * w * 0.256, 0.61, -d * 0.43);
            self.block(bed, vec3(w * 0.43, 0.79, 1.42), leaf * 0.81, HEDGE, BLOCK);
            let radius = (0.413 * w - span * 0.5 - 0.76).min(w * 0.087);
            let rise = if side < 0. { 2.89_f32 } else { 3.39 };
            self.tree_at(
                roof + vec3(side * w * 0.413, 0.58, d * 0.24),
                rise.min(radius / 0.37),
                if side < 0. { 701 } else { 702 },
            );
            self.block(
                lantern + Vec3::X * (0.34 * span * side),
                vec3(0.27, 1.74, d * 0.54 + 0.14),
                color(0xa8683c),
                TIMBER,
                CLOSE,
            );
        }
    }

    pub(super) fn shop_entry(&mut self, b: Building, front: f32, setback: f32) {
        let Building { p, label, .. } = b;
        let shop = Shop::at(label);
        let retail = p.floors <= 4;
        let marquee = retail
            && self.family == Family::Heritage
            && matches!(shop, Shop::Marquee | Shop::Corner);
        let cloth = retail
            && self.family != Family::Contemporary
            && matches!(label, 0 | 1 | 5 | 7 | 8 | 12 | 13 | 15);
        let width = if marquee {
            p.width * 0.72
        } else if cloth {
            4.05
        } else if retail {
            p.width * 0.91
        } else {
            p.width
                * match self.family {
                    Family::Heritage => 0.45,
                    Family::Contemporary => 0.81,
                    Family::Garden => 0.57,
                }
        };
        let depth = if marquee {
            2.36
        } else if cloth {
            1.33
        } else {
            1.91
        };
        let trim = b.trim();
        let cap = vec3(0., 3., front + 0.065 - depth * 0.5);
        let (paint, finish) = match self.family {
            Family::Heritage => (p.accent, METAL),
            Family::Contemporary => (trim, PLASTER),
            Family::Garden => (color(0x9d6336), TIMBER),
        };
        self.block(cap, vec3(width, 0.23, depth), paint, finish, BLOCK);
        let sign_width = (p.width * if retail { 0.45 } else { 0.39 }).clamp(5.2, 9.12);
        // Wide signs over split awnings are wall-mounted; short signs
        // sit on the front lip of a continuous entrance canopy.
        let at = if cloth {
            // Clear the podium course and the one-storey inn's deeper eave.
            front - 0.41
        } else {
            front - depth + 0.12
        };
        self.sign(
            vec3(0., if marquee { 3.30 } else { 3.21 }, at),
            vec3(sign_width, if marquee { 1.06 } else { 0.86 }, 0.28),
            p.accent,
            label,
        );
        if self.family == Family::Garden && !cloth {
            self.block(
                cap + vec3(0., 0.22, 0.1),
                vec3(width - 0.16, 0.53, depth - 0.74),
                color(0x658948),
                HEDGE,
                STREET,
            );
        }
        if marquee {
            self.block(
                cap + Vec3::Y * 0.19,
                vec3(width + 0.12, 0.12, depth + 0.11),
                trim,
                PLASTER,
                STREET,
            );
            self.block(
                cap + vec3(0., -0.10, 0.14 - depth * 0.5),
                vec3(width * 0.98, 0.105, 0.18),
                color(0xffdb88),
                LIGHT,
                STREET,
            );
        } else {
            self.block(
                cap - Vec3::Y * 0.083,
                vec3(
                    if self.family == Family::Contemporary {
                        width * 0.93
                    } else {
                        2.87
                    },
                    0.088,
                    0.41,
                ),
                color(0xffdd9a),
                LIGHT,
                CLOSE,
            );
        }
        self.parts.last_mut().unwrap().mount = Mount::Wall;
        for side in [-1., 1.] {
            self.block(
                vec3(side * 1.76, 0., front - 0.13),
                vec3(0.19, 3., 0.34),
                if retail { p.accent } else { trim },
                METAL,
                if retail { STREET } else { CLOSE },
            );
        }
        if retail && setback > 3.5 {
            self.shop_details(p, front, label, cloth);
        }
    }

    /// The window and awning turn down the side street. The trading
    /// name, colours and storey height stay the same on both elevations.
    pub(super) fn shop_return(&mut self, b: Building, front: f32, side: f32) {
        let p = b.p;
        let depth = ((self.parcel.size.x - p.width) * 0.5 - 0.25).min(1.81);
        if depth < 0.82 || p.depth < 5.1 {
            return;
        }
        let span = (p.depth - 1.34).min(9.8);
        let mid = front + 0.58 + span * 0.5;
        let edge = vec3(side * p.width * 0.5, 0., mid);
        let start = self.parts.len();
        self.block(
            edge + vec3(0.053 * side, 0.29, 0.),
            vec3(span - 0.28, 2.44, 0.18),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        let cap = edge + vec3(side * (depth * 0.5 - 0.065), 2.86, 0.);
        self.block(cap, vec3(span, 0.168, depth), p.accent, METAL, BLOCK);
        self.sign(
            edge + vec3(side * (depth - 0.164), 3.02, 0.),
            vec3((span * 0.82).min(6.2), 0.677, 0.241),
            p.accent,
            b.label,
        );
        if b.family != Family::Contemporary {
            for n in [-1., 1.] {
                let at = edge + vec3(0.132 * side, 0., n * (span * 0.5 - 0.083));
                self.block(at, vec3(0.27, 2.89, 0.28), b.trim(), PLASTER, STREET);
            }
        }
        for p in &mut self.parts[start..] {
            p.data.origin[3] += side * std::f32::consts::FRAC_PI_2;
            if p.data.origin[1] > self.elevation + 2.1 {
                p.mount = Mount::Wall;
            }
        }
    }

    pub(super) fn shop_planter(&mut self, side: f32, setback: f32, salt: u32) {
        if self.r(salt + 122) < 0.35 {
            return;
        }
        let edge = self.parcel.size * 0.5;
        let depth = (setback - 1.73).min(2.37);
        let at = vec3(side * (edge.x - 2.53), 0., -edge.y + 0.39 + 0.5 * depth);
        self.block(at, vec3(2.26, 0.29, depth), STONE, PLASTER, STREET);
        let h = (5.25 + self.r(salt + 123) * 1.5).min((setback - at.z - edge.y - 0.14) / 0.37);
        if h > 3.9 && self.r(salt + 125) > 0.22 {
            self.tree(at.x, at.z, h, salt + 155);
        } else {
            self.block(
                at + Vec3::Y * 0.28,
                vec3(1.93, 0.65, depth - 0.29),
                color(0x5e7847),
                HEDGE,
                STREET,
            );
        }
    }

    fn shop_details(&mut self, p: Plan, front: f32, label: usize, cloth: bool) {
        let seating = matches!(label, 1 | 5 | 10 | 12 | 13);
        for side in [-1., 1.] {
            if cloth {
                let span = p.width * 0.454 - 2.15;
                let depth = if seating { 2.15 } else { 1.53 };
                let fall = if seating { 0.53 } else { 0.41 };
                let canopy = vec3(
                    side * (2.08 + 0.5 * span),
                    2.95 - 0.5 * fall,
                    front - 0.5 * depth + 0.03,
                );
                self.block(canopy, vec3(span, 0.083, depth), p.accent, CANVAS, STREET);
                self.parts.last_mut().unwrap().data.color[3] = fall / depth;
                // The canvas shader shears the cloth about its midpoint.
                // Mount the straight valance on the resulting lower edge.
                let lip = canopy - vec3(0., 0.5 * fall, 0.5 * depth);
                self.block(
                    lip - Vec3::Y * 0.218,
                    vec3(span, 0.29, 0.086),
                    p.accent,
                    CANVAS,
                    STREET,
                );
                self.parts.last_mut().unwrap().data.color[3] = 0.;
                self.parts.last_mut().unwrap().mount = Mount::Wall;
                self.block(
                    lip + vec3(0., -0.03, 0.074),
                    vec3(span + 0.08, 0.085, 0.1),
                    STEEL,
                    METAL,
                    CLOSE,
                );
                self.parts.last_mut().unwrap().mount = Mount::Wall;
            }
            if seating || label == 7 {
                let pot = vec3(2.24 * side, 0., front - 1.24);
                self.tube(pot, 0.62, 0.66, COPPER, PLASTER, CLOSE);
                self.tube(
                    pot + Vec3::Y * 0.595,
                    0.69,
                    0.13,
                    COPPER * 1.12,
                    PLASTER,
                    CLOSE,
                );
                self.piece(
                    Shape::Scrub,
                    pot + Vec3::Y * 0.61,
                    vec3(0.89, 0.83, 0.79),
                    color(0x627c3e),
                    1.8,
                    CLOSE,
                );
            }
            let table = vec3(side * p.width * 0.31, 0., front - 1.19);
            if seating {
                let wood = color(0xa06938);
                self.tube(table + Vec3::Y * 0.75, 1.02, 0.097, wood, TIMBER, CLOSE);
                self.tube(table, 0.12, 0.76, CHARCOAL, METAL, CLOSE);
                self.tube(table, 0.48, 0.048, STEEL, METAL, CLOSE);
                for j in [-1., 1.] {
                    let seat = table + vec3(j * 0.86, 0., 0.);
                    self.block(seat, vec3(0.34, 0.44, 0.32), CHARCOAL, METAL, CLOSE);
                    self.block(
                        seat + Vec3::Y * 0.43,
                        vec3(0.52, 0.08, 0.49),
                        wood,
                        PLASTER,
                        CLOSE,
                    );
                    self.block(
                        seat + vec3(j * 0.21, 0.48, 0.),
                        vec3(0.083, 0.4, 0.49),
                        wood,
                        PLASTER,
                        CLOSE,
                    );
                }
            } else if side < 0. || label == 7 {
                self.block(table, vec3(2.38, 0.54, 0.71), STONE, PLASTER, STREET);
                self.block(
                    table + Vec3::Y * 0.54,
                    vec3(2.27, 0.44, 0.70),
                    color(0x607244),
                    HEDGE,
                    STREET,
                );
                for j in 0..7 {
                    let flower = table
                        + vec3(
                            (j as f32 - 3.) * 0.31,
                            0.947 + self.r(1091 + j) * 0.03,
                            self.r(1100 + j) * 0.34 - 0.17,
                        );
                    self.tube(
                        flower,
                        0.19,
                        0.088,
                        if j % 2 == 0 {
                            color(0xd9a44d)
                        } else {
                            color(0xc56975)
                        },
                        PLASTER,
                        CLOSE,
                    );
                }
            } else {
                let oak = color(0xb68157);
                for dx in [-0.67, 0.67] {
                    self.block(
                        table + Vec3::X * dx,
                        vec3(0.11, 0.47, 0.53),
                        CHARCOAL,
                        METAL,
                        CLOSE,
                    );
                }
                self.block(
                    table + Vec3::Y * 0.46,
                    vec3(1.93, 0.095, 0.58),
                    oak,
                    PLASTER,
                    CLOSE,
                );
                self.block(
                    table + vec3(0., 0.54, 0.24),
                    vec3(1.93, 0.42, 0.09),
                    oak,
                    PLASTER,
                    CLOSE,
                );
                self.tube(table + Vec3::X * 1.55, 0.55, 0.94, CHARCOAL, METAL, CLOSE);
                self.tube(
                    table + vec3(1.55, 0.94, 0.),
                    0.59,
                    0.08,
                    STEEL,
                    METAL,
                    CLOSE,
                );
            }
        }
    }
}
