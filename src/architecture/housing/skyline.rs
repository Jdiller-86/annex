use super::*;

impl Kit<'_> {
    /// Pull a related wall, roof and metal finish from the local style.
    /// Adjacent towers can share a quarry or glassworks without sharing
    /// their glazing tint, stone bands or roof assembly.
    pub(super) fn tower_palette(&self, p: &mut Plan, material: f32, form: usize) {
        let pairs = match self.family {
            Family::Heritage => [
                (0x803d2f, 0x393a41, 0xd2b37c), // red brick, slate, brass
                (0x573536, 0x322f2e, 0x957c5d),
                (0xf1e5cd, 0x767774, 0x9a7851),
                (0xa9855a, 0x3b675f, 0xb1966d),
                (0x3e3940, 0x333939, 0xb29255),
                (0x9e5839, 0x4d4238, 0x927453),
                (0x69655e, 0x2b3134, 0xc6b897),
                (0xdcbfa0, 0x53867b, 0xa27d51),
                (0xb8b0a1, 0x383e46, 0x73928a),
                (0xb16e55, 0x4b4441, 0xc2a681),
            ],
            Family::Contemporary => [
                (0x233038, 0x45413f, 0x9f977e), // smoked and bronze glass
                (0x6388a0, 0x4e5259, 0xbcbfc1),
                (0x96958e, 0x858b8d, 0xd0c1a2),
                (0x316d6a, 0x365255, 0x99b2ab),
                (0xb5683d, 0x484140, 0xe2c996),
                (0x293545, 0x232d32, 0x9d9da1),
                (0x4879ae, 0x374256, 0xb3c3ce),
                (0x9fcaca, 0x52716f, 0xc9dcd3),
                (0x5d4542, 0x393438, 0xc4885a),
                (0xe0ddd2, 0x6d7478, 0x5f737d),
            ],
            Family::Garden => [
                (0xd1a880, 0x605645, 0xc2a466),
                (0x976450, 0x424644, 0x974633),
                (0xefece0, 0x4d665e, 0x64806d),
                (0x617268, 0x475752, 0x4b6263),
                (0xa85636, 0x623c32, 0xaa6845),
                (0xc1cbc4, 0x888376, 0xc6ac86),
                (0x756459, 0x374348, 0x6a5238),
                (0xd0b98b, 0x554332, 0x9f7749),
                (0xe6d7c2, 0x597473, 0xc49557),
                (0x93432f, 0x593e35, 0x70634e),
            ],
        };
        let address = hash(self.seed ^ 0x1ce5_6170);
        let street = hash(self.parcel.street() ^ 0x8043);
        let index = if address.is_multiple_of(4) {
            street as usize + form % 3
        } else {
            address as usize + form
        };
        let (wall, tile, highlight) = pairs[index % pairs.len()];
        p.wall = p
            .wall
            .lerp(color(wall), if material == CURTAIN { 0.84 } else { 0.91 });
        p.tile = p.tile.lerp(color(tile), 0.91);
        p.accent = p.accent.lerp(color(highlight), 0.78);
    }

    /// Keep the street apron and the exposed retaining wall in the same
    /// stone. A low planted edge leaves the side passages open for service.
    pub(super) fn tower_base(&mut self, b: Building) {
        let stone = match b.family {
            Family::Heritage => color(0x94816e),
            Family::Contemporary => color(0x747b80),
            Family::Garden => color(0x938d77),
        }
        .lerp(b.p.wall, 0.16);
        let pad = self.parts.len();
        self.pad(stone, PAVEMENT);
        // Mark only the tower pad for retaining stone. The next piece is
        // the graded apron, whose fourth component must remain its slope.
        self.parts[pad].data.color[3] = -1.;
        self.parts[pad + 1].data.color[..3].copy_from_slice(&stone.to_array());
        let planted = if b.commerce {
            b.form.is_multiple_of(3)
        } else {
            self.r(126) > 0.24
        };
        if planted {
            let edge = self.parcel.size.y * 0.5;
            let width = self.parcel.size.x * (0.62 + 0.22 * self.r(126));
            self.block(
                vec3(0., 0., edge - 0.58),
                vec3(width, 0.61 + 0.38 * self.r(125), 0.84),
                color(0x485a3b).lerp(color(0x6f7846), self.r(622)),
                HEDGE,
                STREET,
            );
        }
    }

    /// Keep the address variation in the fractional part of the existing
    /// material parameter. Only tower walls carry a family and a floor grid.
    /// The sign selects residential storeys even behind curtain glass.
    pub(super) fn tower_finish(&mut self, b: Building, first: usize) {
        let family = match b.family {
            Family::Heritage => 1.,
            Family::Contemporary => 2.,
            Family::Garden => 3.,
        };
        // Leave room for interpolation error at the ends of each interval.
        let finish = family + self.r(301).clamp(0.000_01, 0.999_99);
        for part in &mut self.parts[first..] {
            let [w, h, d, m] = part.data.scale;
            let screen = m == METAL && part.shape == Shape::Box && h > 1.7 && w.max(d) > 1.75;
            if (BRICK..METAL).contains(&m) || screen {
                part.data.color[3] = if b.commerce { finish } else { -finish };
            }
        }
    }

    /// On an inset tower, use the broader side of the step. Keep a walk
    /// along the windows and plant towards the parapet, away from the
    /// upper wall. The outer corners remain free for the service shaft.
    pub(super) fn planted_step(
        &mut self,
        b: Building,
        roof: Vec3,
        slab: glam::Vec2,
        inset: glam::Vec2,
        shift: glam::Vec2,
    ) {
        let gap = (slab - inset) * 0.5 + shift.abs();
        let (out, along, width, length, depth) = if gap.x > gap.y {
            (-Vec3::X * shift.x.signum(), Vec3::Z, slab.x, slab.y, gap.x)
        } else {
            (-Vec3::Z * shift.y.signum(), Vec3::X, slab.y, slab.x, gap.y)
        };
        let run = length - 2.6;
        if depth < 3.76 || run < 7.6 {
            return;
        }
        let deck = roof + out * (width - depth) * 0.5;
        let size = |l: f32, h: f32, d: f32| along * l + Vec3::Y * h + out.abs() * d;
        self.block(
            deck,
            size(run, 0.19, depth - 0.46),
            color(0xad8665).lerp(STONE, self.r(826) * 0.55),
            TIMBER,
            DISTRICT,
        );
        let edge = deck + Vec3::Y * 0.18 + out * (depth * 0.5 - 1.48);
        self.block(
            edge + out * 0.99,
            size(run, 1.06, 0.23),
            b.trim(),
            PLASTER,
            DISTRICT,
        );
        let leaf = color(0x465331).lerp(color(0x809356), self.r(827));
        self.block(edge, size(run - 0.38, 1.14, 1.56), leaf, HEDGE, DISTRICT);
        let trees = (run / 4.2).floor().clamp(2., 5.) as u32;
        for j in 0..trees {
            let t = (j as f32 + 0.5) / trees as f32 - 0.5;
            let at = edge + along * (t * run) + Vec3::Y * 1.1;
            self.tree_at(at, 2.67 + self.r(832 + j) * 1.14, 841 + j);
        }
    }

    /// Shoulders follow whole floor lines, including the construction
    /// cut on an unfinished tower. A centred lantern, an offset winter
    /// garden and a screened plant floor each need a different top tier.
    pub(super) fn stepped_tower(&mut self, b: Building, top: Vec3, podium: u32) {
        let p = b.p;
        let glass = self.family == Family::Contemporary;
        let metal = match (glass, self.r(218) < 0.5) {
            (false, true) => color(0x42736e),
            (false, false) => color(0x704e32),
            (true, true) => color(0x385164),
            (true, false) => color(0x26333a),
        };
        let wall = p.wall.lerp(metal, if glass { 0.55 } else { 0.27 });
        let trim = b.trim().lerp(color(0xce9956), self.r(219) * 0.54);
        let levels = p.floors - podium;
        let shift = b.form as f32 / 8.;
        let shoulder = if glass { 0.53 } else { 0.40 };
        let a = (levels as f32 * (shoulder + shift * 0.134)).round() as u32;
        let c = 3 + u32::from(b.form >= 5) + u32::from(levels > 24);
        let second = levels - a - c;
        let mut base = top;
        let mut width = p.width;
        let mut depth = p.depth;
        let tall = self.r(216) < if glass { 0.31 } else { 0.54 };
        let offset = match (!tall && glass, self.r(221) < 0.5) {
            (true, true) => -0.36,
            (true, false) => 0.36,
            _ => 0.,
        };
        for (level, floors) in [a, second, c].into_iter().enumerate() {
            let h = floors as f32 * p.floor_height;
            let wall_mat = if glass { CURTAIN } else { b.material };
            self.block(base, vec3(width, h, depth), wall, wall_mat, FAR);
            // Pairs of stone or metal blades climb the principal facade.
            // End them inside the coping and continue on the next tier.
            let pier = (width * if glass { 0.054 } else { 0.099 }).clamp(0.42, 1.51);
            for sign in [-1., 1.] {
                let x = sign * (width * (0.32 + 0.09 * shift) - 0.25 * pier);
                self.block(
                    base + vec3(x, 0., -depth * 0.5),
                    vec3(pier, h, 0.73),
                    if glass { metal.lerp(trim, 0.39) } else { trim },
                    if glass { METAL } else { PLASTER },
                    DISTRICT,
                );
            }
            base += Vec3::Y * h;
            self.block(
                base - Vec3::Y * 0.68,
                vec3(width + 0.63, 0.70, depth + 0.87),
                trim,
                PLASTER,
                DISTRICT,
            );
            let old = width;
            width *= if level == 0 {
                0.85 - 0.14 * shift
            } else {
                0.71
            };
            depth *= if level == 0 {
                0.76 + 0.11 * shift
            } else {
                0.68
            };
            base.x += offset * (old - width);
        }

        if glass && !tall {
            // Facing blades frame the glazed hall. A recessed roof runs
            // between them and leaves a deep shadow over the window band.
            let rise = 4.3 + self.r(224) * 5.71;
            self.block(base, vec3(width, rise, depth), wall, ROOF_LIGHT, DISTRICT);
            self.block(
                base + Vec3::Y * rise,
                vec3(width + 0.43, 0.44, depth + 1.48),
                trim,
                METAL,
                DISTRICT,
            );
            for side in [-1., 1.] {
                let h = rise + if side * offset > 0. { 5.53 } else { 2.18 };
                self.block(
                    base + Vec3::X * side * width * 0.5,
                    vec3(0.71, h, depth + 1.18),
                    metal.lerp(trim, 0.36),
                    METAL,
                    DISTRICT,
                );
            }
            return;
        }
        let height = if glass {
            6.24
        } else if tall {
            7.13
        } else {
            4.78
        };
        self.block(base, vec3(width, height, depth), metal, METAL, DISTRICT);
        self.block(
            base + Vec3::Y * (height * 0.43),
            vec3(width + 0.54, height * 0.49, depth + 0.54),
            trim,
            ROOF_LIGHT,
            DISTRICT,
        );
        let lantern = base + Vec3::Y * height;
        let rise = if tall {
            12.34 + self.r(217) * 9.62
        } else {
            7.5
        };
        self.piece(
            if tall { Shape::Spire } else { Shape::Mansard },
            lantern,
            vec3(width + 0.82, rise, depth + 0.82),
            metal,
            SEAM,
            DISTRICT,
        );
        if tall {
            let rod = lantern + Vec3::Y * (rise - 0.09);
            self.block(rod, vec3(0.43, 6.81, 0.43), trim, METAL, DISTRICT);
            self.block(
                rod + Vec3::Y * 6.77,
                vec3(0.57, 0.74, 0.57),
                color(0xf55534),
                LIGHT,
                BLOCK,
            );
        }
    }

    /// Two exposed faces share a solid lift enclosure. Put the daylight
    /// strips over the stair landings, below the blind machinery overrun.
    /// The third blade wraps the outside corner and ties into the coping.
    pub(super) fn corner_stair(&mut self, b: Building, core: Vec3, side: f32, h: f32, rise: f32) {
        let w = b.p.width * 0.37;
        let d = b.p.depth * 0.555;
        let trim = b.trim();
        let metal = b.p.tile.lerp(CHARCOAL, 0.24);
        let glass = DARK_GLASS.lerp(b.p.accent, 0.23);
        let t = self.r(301);
        let (offset, span) = if t < 0.36 {
            (-0.16, 0.36)
        } else if t < 0.72 {
            (0.16, 0.29)
        } else {
            (0., 0.46)
        };
        self.block(core, vec3(w, rise, d), metal, METAL, FAR);
        self.block(
            core + vec3(side * w * offset, 0., d * 0.5),
            vec3(w * span, h, 0.39),
            glass,
            CURTAIN,
            DISTRICT,
        );
        self.block(
            core + vec3(side * w * 0.5, 0., -d * offset),
            vec3(0.41, h, d * (0.61 - span)),
            glass,
            CURTAIN,
            DISTRICT,
        );
        self.block(
            core + vec3(side * (w * 0.5 - 0.11), 0., d * 0.5 - 0.13),
            vec3(0.54, rise + 0.06, 0.59),
            if t < 0.36 { b.p.accent } else { trim },
            METAL,
            DISTRICT,
        );
        self.block(
            core + Vec3::Y * rise,
            vec3(w + 0.58, 0.35, d + 0.59),
            trim,
            PLASTER,
            DISTRICT,
        );
    }

    /// A projecting brick tower climbs past a lower, tiled main hall.
    /// Both wings rise from the same podium. Windows, courses and balconies
    /// share the floor grid even where the two roofs meet.
    pub(super) fn masonry(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let stories = p.floors - (top.y / p.floor_height).round() as u32;
        let height = stories as f32 * p.floor_height;
        let trim = b.trim();
        let (w, d) = (p.width * 0.973, p.depth * 0.857);
        let hand = if self.r(259) < 0.5 { -1. } else { 1. };
        let span = w * (0.32 + 0.046 * b.form as f32);
        let offset = match b.form % 3 {
            0 => 0.,
            1 => 0.43,
            _ => 0.29,
        } * (w - span)
            * hand;
        let tower = top + vec3(offset, 0., -p.depth * 0.085);
        let depth = p.depth * 0.82;
        let face = tower - Vec3::Z * depth * 0.5;
        let lower = top + Vec3::Z * p.depth * 0.068;
        let drop = if b.high {
            (stories as f32 * (0.17 + 0.18 * self.r(260))).round()
        } else {
            1. + f32::from(stories > 4 && b.form.is_multiple_of(2))
        };
        let shoulders = height - drop * p.floor_height;
        let eave = lower + Vec3::Y * shoulders;
        let roof = tower + Vec3::Y * height;
        // With only one storey over the podium the hip sits directly on
        // the shopfront. There is no intervening wall or pair of piers.
        if shoulders > 0. {
            self.block(lower, vec3(w, shoulders, d), p.wall, b.material, FAR);
        }
        self.block(
            tower,
            vec3(span, height, depth),
            p.wall.lerp(trim, 0.15),
            b.material,
            FAR,
        );
        let reveal = trim.lerp(p.wall, 0.25);
        if b.high && shoulders > 0. {
            // The rear stair is a masonry bay under the main hip. Carry
            // the two limestone jambs up to the eave of the lower wing.
            let stair = lower + vec3(offset * 0.73, 0., d * 0.5);
            let width = (w * 0.21).min(4.2);
            self.block(
                stair,
                vec3(width, shoulders, 0.56),
                p.wall.lerp(COPPER, 0.53),
                BRICK,
                DISTRICT,
            );
            for side in [-1., 1.] {
                self.block(
                    stair + vec3(side * width * 0.48, 0., 0.24),
                    vec3(0.33, shoulders, 0.20),
                    reveal,
                    PLASTER,
                    STREET,
                );
            }
        }
        for side in [-1., 1.] {
            if !b.high && shoulders > 0. {
                let pier = lower + vec3(side * (0.5 * w - 0.23), 0., -d * 0.5);
                self.block(pier, vec3(0.47, shoulders, 0.43), reveal, PLASTER, BLOCK);
            }
            let edge = face + Vec3::X * (side * (0.5 * span - 0.17));
            self.block(edge, vec3(0.39, height, 0.56), trim, PLASTER, BLOCK);
            if !b.high {
                self.block(edge, vec3(0.52, 0.77, 0.67), reveal, PLASTER, CLOSE);
            }
        }
        self.block(
            eave - Vec3::Y * 0.34,
            vec3(w + 0.69, 0.35, d + 0.69),
            trim,
            PLASTER,
            BLOCK,
        );
        let cap = self.r(262);
        let patina = color(0x36706c).lerp(color(0x70998a), self.r(263));
        let tile = if b.high && cap < 0.29 { patina } else { p.tile };
        let mansard = b.high && matches!(b.form, 0 | 3 | 4 | 7);
        let pitch = if mansard {
            (d * 0.28).min(5.32)
        } else {
            (d * 0.19).min(2.85)
        };
        self.piece(
            if mansard { Shape::Mansard } else { Shape::Hip },
            eave,
            vec3(w + 0.74, pitch, d + 0.72),
            tile,
            SHINGLE,
            DISTRICT,
        );
        let rise = (span * 0.42).min(5.48);
        let crown = vec3(
            span + 0.61,
            if b.high {
                rise * (0.96 + cap * 0.66)
            } else {
                rise
            },
            depth + 0.66,
        );
        self.block(
            roof - Vec3::Y * 0.43,
            vec3(span + 0.57, 0.44, depth + 0.61),
            trim,
            PLASTER,
            DISTRICT,
        );
        if !b.high && b.form.is_multiple_of(2) {
            self.front_gable(roof, crown, p.tile, SHINGLE, FAR);
            let front = roof - Vec3::Z * (crown.z * 0.5 + 0.03);
            self.front_gable(
                front,
                vec3(span - 0.18, crown.y * 0.91, 0.08),
                reveal,
                PLASTER,
                STREET,
            );
            self.block(
                front + vec3(0., 0.37, -0.05),
                vec3(span * 0.26, crown.y * 0.35, 0.12),
                DARK_GLASS,
                GLASS,
                STREET,
            );
        } else if b.high && b.form == 6 {
            // A broad copper screen and recessed lantern replace the
            // pitched cap and high finial on the wider masonry tower.
            let copper = COPPER.lerp(p.tile, 0.48);
            let tier = roof + Vec3::Y * 3.37;
            self.block(
                roof,
                vec3(span * 0.81, 3.37, depth * 0.73),
                copper,
                METAL,
                FAR,
            );
            self.block(
                tier - Vec3::Y * 0.34,
                vec3(span * 0.81 + 0.83, 0.37, depth * 0.73 + 0.83),
                trim,
                PLASTER,
                BLOCK,
            );
            self.block(
                tier,
                vec3(span * 0.58, 3.64, depth * 0.48),
                trim,
                OFFICE,
                DISTRICT,
            );
            self.piece(
                Shape::Hip,
                tier + Vec3::Y * 3.64,
                vec3(span * 0.58 + 0.84, 2.68, depth * 0.48 + 0.84),
                copper,
                SEAM,
                DISTRICT,
            );
        } else {
            let profile = if b.high && (mansard || cap > 0.78) {
                Shape::Mansard
            } else {
                Shape::Hip
            };
            self.piece(profile, roof, crown, tile, SEAM, FAR);
            if b.high && b.form % 3 != 1 {
                let bell = roof + Vec3::Y * (crown.y - 1.44);
                let spire = b.form.is_multiple_of(3) || cap < 0.29;
                let rise = if spire { 5.32 } else { 3.45 };
                self.block(
                    bell,
                    vec3(span * 0.43, rise, depth * 0.27),
                    trim,
                    OFFICE,
                    DISTRICT,
                );
                let peak = rise
                    * if spire {
                        1.61 + 0.89 * self.r(264)
                    } else {
                        0.91
                    };
                self.piece(
                    if spire { Shape::Spire } else { Shape::Hip },
                    bell + Vec3::Y * rise,
                    vec3(span * 0.43 + 0.76, peak, depth * 0.27 + 0.72),
                    tile,
                    SEAM,
                    DISTRICT,
                );
                if b.form.is_multiple_of(3) {
                    let mast = bell + Vec3::Y * (rise + peak - 0.08);
                    self.block(mast, vec3(0.27, 4.62, 0.27), COPPER, METAL, BLOCK);
                    self.block(
                        mast + Vec3::Y * 4.61,
                        vec3(0.43, 0.53, 0.43),
                        color(0xffad42),
                        LIGHT,
                        BLOCK,
                    );
                }
            }
        }
        let stride = match (b.high, b.commerce) {
            (true, true) => 4,
            (true, false) => 3,
            _ => 2,
        };
        for floor in (1..stories).step_by(stride) {
            let at = face + Vec3::Y * (floor as f32 * p.floor_height);
            if b.commerce {
                self.block(
                    at - Vec3::Y * 0.16,
                    vec3(span + 0.23, 0.29, 0.92),
                    trim,
                    PLASTER,
                    STREET,
                );
            } else {
                self.balcony(b, at, span * (0.52 + 0.096 * b.wealth as f32));
            }
        }
    }

    /// Each successive wing withdraws from the street by a full planting
    /// bed. The opposite flank steps in or out according to the address.
    pub(super) fn garden_steps(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let levels = p.floors - (top.y / p.floor_height).round() as u32;
        let requested = if b.high {
            3 + (b.form % 2) as u32
        } else {
            2 + u32::from(levels >= 5 && b.form.is_multiple_of(2))
        };
        // A shallow two-storey office only has one floor above its
        // podium. Give each terrace a real floor, even in that case.
        let count = requested.min(levels);
        let steps = count.saturating_sub(1).max(1) as f32;
        let lean = [-0.44, 0.22, 0., 0.44, -0.22, 0.33, -0.37, 0.1, -0.1][b.form];
        let trim = b.trim();
        let wood = color(0x7f573a).lerp(color(0xa98058), self.r(621));
        let leaf = color(0x485c39).lerp(color(0x717c45), self.r(622));
        let inset = p.width * (0.19 + 0.035 * b.form as f32);
        let retreat = p.depth * (0.33 + 0.036 * (b.form % 4) as f32);
        if b.high {
            // The back walls line up through every setback. One timber
            // screen carries the service riser down from the last garden.
            self.block(
                top + vec3(inset * lean, 0., p.depth * 0.48),
                vec3(
                    1.46 + b.wealth as f32 * 0.29,
                    levels as f32 * p.floor_height,
                    0.52,
                ),
                wood,
                TIMBER,
                BLOCK,
            );
        }
        let mut start = 0;
        for i in 0..count {
            let f = i as f32 / steps;
            let end = ((i + 1) * levels).div_ceil(count);
            let h = (end - start) as f32 * p.floor_height;
            let w = p.width * 0.96 - inset * f;
            let d = p.depth * 0.96 - retreat * f;
            let base = top
                + vec3(
                    inset * f * lean,
                    start as f32 * p.floor_height,
                    retreat * f * 0.5,
                );
            let face = base - Vec3::Z * d * 0.5;
            let roof = base + Vec3::Y * h;
            let parapet = roof - Vec3::Y * 0.24;
            let last = i + 1 == count;
            let paint = p.wall.lerp(trim, 0.37 * f);
            self.block(base, vec3(w, h, d), paint, b.material, FAR);
            self.block(
                parapet,
                vec3(w + 0.84, 0.39, d + 0.83),
                trim,
                PLASTER,
                DISTRICT,
            );
            let edge = face + Vec3::Y * (h + 0.14);
            let step = retreat / steps;
            let bed = (step * 0.59).min(1.58);
            let planting = bed * 0.5 - 0.19;
            self.block(
                edge + Vec3::Z * planting,
                vec3(w - 0.48, 0.62 + f * 0.35, bed),
                leaf,
                HEDGE,
                BLOCK,
            );
            let hand = if lean < 0. { 1. } else { -1. };
            if last || (i == 0 && b.high) {
                // Keep the crown outside the next setback, even on a shallow
                // avenue plot. The root is buried in the raised trough.
                let q = edge + vec3(hand * w * 0.27, 0.42 + f * 0.35, planting);
                let clearance = if last {
                    // Front edge of the pavilion eave.
                    0.40 * d - 0.755
                } else {
                    // On narrow ledges grow below the next projecting balcony.
                    step - 0.55
                } - planting;
                let mut h = (3.01 + self.r(676 + i) * 1.62).min(clearance / 0.38);
                if !last && h * 0.38 > step - planting - 1.21 {
                    h = h.min(p.floor_height - 0.89);
                }
                self.tree_at(q, h, 684 + i);
            }
            let screen = face + Vec3::X * (hand * (0.5 * w - 0.67));
            if !(last && b.high && b.commerce) {
                self.block(screen, vec3(1.29, h, 0.51), wood, TIMBER, STREET);
            }
            if !b.high && !b.commerce {
                self.block(
                    screen - Vec3::Z * 0.26,
                    vec3(0.18, h, 0.38),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
            if last {
                let q = roof + vec3(-0.12 * w * hand, 0.14, 0.13 * d);
                let span = w * (0.46 + 0.11 * self.r(651));
                let range = if b.high { DISTRICT } else { BLOCK };
                let winter_garden = b.high && b.form.is_multiple_of(2);
                let rise = if b.high {
                    1.84 + 3.28 * self.r(652)
                } else {
                    1.46
                };
                self.block(q, vec3(span, 1.76, 0.46 * d), wood, TIMBER, range);
                self.piece(
                    if winter_garden {
                        Shape::ShedRoof
                    } else if b.form.is_multiple_of(3) {
                        Shape::Gable
                    } else {
                        Shape::Hip
                    },
                    q + Vec3::Y * 1.76,
                    vec3(span + 1.59, rise, 0.46 * d + 1.51),
                    if winter_garden {
                        color(0x578675)
                    } else {
                        p.tile
                    },
                    if winter_garden { ROOF_LIGHT } else { SEAM },
                    range,
                );
                self.block(
                    q - Vec3::Z * (0.23 * d),
                    vec3(span * 0.68, 1.56, 0.18),
                    DARK_GLASS,
                    GLASS,
                    STREET,
                );
            }
            // One balcony front in three is planted. The others are slatted
            // timber or render, matched to the wood and the trim.
            let (rail, finish) = match (self.r(633) * 3.) as u32 {
                0 => (leaf * 0.87, HEDGE),
                1 => (wood, TIMBER),
                _ => (trim * 0.93, PLASTER),
            };
            let stride = if b.commerce && b.high {
                4
            } else if b.commerce {
                3
            } else {
                2
            };
            for floor in (1..end - start).step_by(stride) {
                let beam = face + vec3(-hand * 0.078 * w, floor as f32 * p.floor_height, -0.49);
                let span = w * (0.40 + 0.116 * b.wealth as f32);
                self.block(beam, vec3(span, 0.19, 1.38), trim, PLASTER, STREET);
                if !b.commerce {
                    self.block(
                        beam + vec3(0., 0.18, -0.47),
                        vec3(span, 0.86, 0.43),
                        rail,
                        finish,
                        STREET,
                    );
                }
            }
            start = end;
        }
    }
}
