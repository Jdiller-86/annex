use super::*;

impl Kit<'_> {
    /// A machine hall lit by a bank of high windows. Turn the *whole*
    /// pitch towards the cooler side of the sky, even on a reversed lot.
    fn north_lights(&mut self, roof: Vec3, width: f32, depth: f32, tint: Vec3) {
        let reverse = self.parcel.yaw.cos() < 0.;
        let side = if reverse { 1. } else { -1. };
        let spans = (depth / 5.15).round().clamp(2., 5.) as u32;
        let step = depth / spans as f32;
        let rise = (step * (0.38 + self.r(731) * 0.16)).clamp(1.64, 3.22);
        let tile = tint.lerp(WHITE, 0.081 + self.r(733) * 0.24);
        let glass = DARK_GLASS.lerp(color(0x619199), self.r(732));
        for i in 0..spans {
            let base = roof + Vec3::Z * ((i as f32 + 0.5) * step - depth * 0.5);
            self.piece(
                Shape::ShedRoof,
                base,
                vec3(width, rise, step),
                tile,
                SEAM,
                FAR,
            );
            if reverse {
                self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::PI;
            }
            let high = base + Vec3::Z * (side * step * 0.5);
            self.block(
                high + Vec3::Y * (rise * 0.19),
                vec3(width - 0.92, rise * 0.71, 0.17),
                glass,
                ROOF_LIGHT,
                DISTRICT,
            );
            self.block(
                high + Vec3::Y * (rise - 0.19),
                vec3(width + 0.12, 0.25, 0.47),
                CHARCOAL,
                METAL,
                BLOCK,
            );
        }
    }

    /// Transverse spans over a machine hall. The insulated central lantern
    /// on a modern hall replaces the individual ridges of an older works.
    pub(super) fn docks(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let side = self.service_side();
        let (w, d) = (p.width, p.depth);
        let x = side * (w * 0.5 + 1.24 - e.x);
        let z = e.y - 1.62 - d * 0.5;
        let h = p.floor_height * p.floors as f32 + 0.94;
        let face = vec3(x, 0., z - 0.5 * d);
        let metal = p.tile.lerp(STEEL, 0.41);
        self.block(vec3(x, 0., z), vec3(w, h, d), p.wall, LOADING, FAR);
        let paint = p.accent.lerp(STEEL, 0.21);
        self.staff_entry(face, -side * (w * 0.5 - 2.06), paint);
        // Return the plinth along the sides, behind the recessed sill.
        self.block(
            vec3(x, 0., z + 0.21),
            vec3(w + 0.18, 0.78, d - 0.14),
            CHARCOAL,
            PLASTER,
            STREET,
        );
        if self.family == Family::Heritage && self.r(730) < 0.61 {
            self.north_lights(vec3(x, h, z), w + 0.45, d + 0.35, metal);
        } else if self.family != Family::Heritage {
            let garden = self.family == Family::Garden;
            let (base, rise) = if garden {
                (Shape::Hip, 1.87)
            } else {
                (Shape::Box, 0.42)
            };
            self.piece(
                base,
                vec3(x, h, z),
                vec3(w + 0.5, rise, d + 0.5),
                metal,
                SEAM,
                FAR,
            );
            let lantern = vec3(x, h + rise * 0.44, z);
            let span = if garden { w * 0.69 } else { w * 0.89 };
            self.block(
                lantern,
                vec3(span, 2.36, d * 0.43),
                DARK_GLASS,
                GLASS,
                DISTRICT,
            );
            self.piece(
                if garden { Shape::Hip } else { Shape::Box },
                lantern + Vec3::Y * 2.33,
                vec3(
                    span + 0.63,
                    if garden { 1.93 } else { 0.29 },
                    d * 0.43 + 0.65,
                ),
                if garden { p.tile } else { p.accent },
                SEAM,
                DISTRICT,
            );
            for i in -2..=2 {
                self.block(
                    lantern + Vec3::X * (i as f32 * span * 0.20),
                    vec3(0.16, 2.38, d * 0.43 + 0.09),
                    if garden { COPPER } else { STEEL },
                    if garden { TIMBER } else { METAL },
                    STREET,
                );
            }
        } else {
            let spans = if lot.stage == 1 {
                1
            } else if d > 16. {
                3
            } else {
                2
            };
            let step = d / spans as f32;
            for i in 0..spans {
                let base = vec3(x, h, face.z + (i as f32 + 0.5) * step);
                let rise = 1.45 + 0.55 * self.r(62);
                self.piece(
                    Shape::Gable,
                    base,
                    vec3(w + 0.45, rise, step + 0.18),
                    metal,
                    SEAM,
                    FAR,
                );
                self.monitor(base + Vec3::Y * rise, w * 0.83, step * 0.22);
            }
        }

        // Keep the first 3.45 m for pedestrian access and visitor parking.
        let bank = face + Vec3::X * (side * 1.725);
        let span = w - 3.45;
        let bays = (span / 4.52).floor() as u32;
        let spacing = span / bays as f32;
        for i in 0..bays {
            let gate = bank + Vec3::X * ((i as f32 + 0.5) * spacing - 0.5 * span);
            self.loading_bay(gate, paint, lot.stage > 1);
            self.guide_lines(gate, 1.85);
        }
        self.dock_canopy(bank, span, paint);
        self.block(
            face + vec3(0., 4.55, -0.14),
            vec3(w + 0.12, 1.42, 0.4),
            p.wall * 0.65,
            METAL,
            BLOCK,
        );
        self.sign(
            bank + vec3(0., 4.69, -0.42),
            vec3(7.35, 1.12, 0.24),
            p.accent,
            28,
        );

        let spare = self.parcel.size.x - w - 1.24;
        let cx = side * (e.x - spare * 0.5);
        let diameter = (spare * 0.70).min(4.1);
        if lot.stage > 1 || self.r(24) > 0.52 {
            self.stack(cx, e.y - 2.86, h * (1.17 + self.r(27) * 0.86) + 6.);
            self.tank(cx, z - 0.13 * d, diameter, h * 0.87);
        } else {
            let diameter = diameter.min(0.37 * d - 0.33);
            self.tank(cx, z + 0.25 * d, diameter, h * 1.33);
            self.tank(cx, z - 0.12 * d, diameter, h * 1.27);
        }
        // A single ISO bay along the side of the hall. The doors and lock
        // rods face the street, leaving every dock lane unobstructed.
        let freight = [0x99442e, 0x456573, 0x4b6257, 0x9c835a];
        for i in 0..lot.stage.min(2) {
            let q = vec3(cx, 2.45 * i as f32, -e.y + 3.74);
            let tint = color(freight[(self.seed as usize + i as usize) % 4]);
            self.block(q, vec3(2.44, 2.45, 6.06), tint, CONTAINER, BLOCK);
            self.block(
                q + vec3(0., 0.13, -3.04),
                vec3(2.16, 2.19, 0.11),
                tint * 0.75,
                METAL,
                STREET,
            );
            for lock in [-0.59, 0.59] {
                self.block(
                    q + vec3(lock, 0.06, -3.12),
                    vec3(0.075, 2.32, 0.08),
                    STEEL,
                    METAL,
                    CLOSE,
                );
            }
        }
        if face.z + e.y > 7.15 && self.r(41) < 0.62 {
            self.car(vec3(side * (1.32 - e.x), 0., -e.y + 2.94), 256);
        }
    }

    /// Mechanical plant and solar arrays on the flat-roofed warehouse.
    fn depot_plant(&mut self, roof: Vec3, width: f32, d: f32, paint: Vec3, lot: &Lot) {
        self.flat_roof(roof, width, d);
        if lot.wealth == 3 {
            // Long banks of PV sit clear of the clerestory behind them.
            for row in [-0.30, -0.08, 0.14] {
                self.block(
                    roof + vec3(0., 0.34, d * row),
                    vec3(width * 0.83, 0.22, d * 0.18),
                    DARK_GLASS,
                    SOLAR,
                    BLOCK,
                );
            }
        } else {
            for x in [-0.23, 0.23] {
                let vent = roof + vec3(width * x, 0.34, -0.14 * d);
                self.block(vent, vec3(3.3, 0.83, 2.28), STEEL, METAL, BLOCK);
                for dx in [-0.83, 0.83] {
                    self.tube(
                        vent + vec3(dx, 0.83, 0.),
                        1.22,
                        0.1,
                        CHARCOAL,
                        METAL,
                        STREET,
                    );
                }
            }
        }
        if lot.stage > 1 {
            let clerestory = roof + vec3(0., 0.26, d * 0.34);
            self.block(
                clerestory,
                vec3(width * 0.82, 1.59, d * 0.15),
                STEEL,
                SHED,
                BLOCK,
            );
            self.block(
                clerestory + Vec3::Y * 1.58,
                vec3(width * 0.82 + 0.51, 0.22, d * 0.15 + 0.48),
                paint,
                SEAM,
                BLOCK,
            );
        }
    }

    /// Cross-dock warehouse. The dispatch office overlooks the apron. One
    /// lane always accepts a street van, the others serve raised truck docks.
    pub(super) fn depot(&mut self, p: Plan, lot: &Lot) {
        let edge = self.parcel.size * 0.5;
        let side = self.service_side();
        let width = self.parcel.size.x - 3.;
        let d = p.depth;
        let h = p.floors as f32 * p.floor_height * 0.75 + 1.65;
        let front = edge.y - d - 1.2;
        let hall = vec3(0., 0., front + 0.5 * d);
        let paint = p.accent.lerp(CHARCOAL, 0.21);
        self.block(hall, vec3(width, h, d), p.wall, DRIVE_THROUGH, FAR);
        self.block(
            hall,
            vec3(width + 0.24, 0.86, d + 0.24),
            STEEL * 0.74,
            PLASTER,
            BLOCK,
        );
        self.block(
            hall + Vec3::Y * (h - 0.79),
            vec3(width + 0.22, 0.77, d + 0.22),
            paint,
            METAL,
            BLOCK,
        );
        let roof = hall + Vec3::Y * h;
        match self.family {
            Family::Heritage => {
                // A pair of brick sheds share a valley between their gables.
                let rise = (width * 0.137).min(3.7);
                for sign in [-1., 1.] {
                    let axis = roof + Vec3::X * (sign * width * 0.25);
                    self.front_gable(axis, vec3(width * 0.5, rise, d + 0.62), p.tile, SEAM, FAR);
                    let fan = axis + vec3(0., 0.21, -d * 0.5 - 0.34);
                    self.front_gable(
                        fan,
                        vec3(width * 0.31, rise * 0.72, 0.17),
                        p.wall,
                        BRICK,
                        BLOCK,
                    );
                    self.front_gable(
                        fan + vec3(0., 0.08, -0.07),
                        vec3(width * 0.23, rise * 0.52, 0.15),
                        DARK_GLASS,
                        GLASS,
                        BLOCK,
                    );
                }
            }
            Family::Garden => {
                // Deep raised beds flank two glazed roof lights. They share
                // one planting layer, which also supports both vaults.
                self.block(
                    roof,
                    vec3(width + 0.48, 0.45, d + 0.48),
                    COPPER,
                    TIMBER,
                    DISTRICT,
                );
                self.block(
                    roof + Vec3::Y * 0.44,
                    vec3(width - 0.55, 0.41, d - 0.55),
                    color(0x758b45),
                    HEDGE,
                    DISTRICT,
                );
                for side in [-1., 1.] {
                    self.piece(
                        Shape::Tunnel,
                        roof + vec3(width * side * 0.19, 0.84, 0.),
                        vec3(width * 0.25, 2.25, d * 0.76),
                        color(0x6c9393),
                        GLASS,
                        BLOCK,
                    );
                }
            }
            Family::Contemporary if lot.wealth < 3 && self.r(730) < 0.57 => {
                self.north_lights(roof, width + 0.31, d + 0.43, p.tile);
            }
            Family::Contemporary => self.depot_plant(roof, width, d, paint, lot),
        }

        let office_w = (width * 0.30).min(8.2);
        let office_h = if lot.stage > 1 && lot.wealth > 1 {
            7.55
        } else {
            4.32
        };
        let office = vec3(side * (width - office_w) * 0.5, 0., front - 1.32);
        self.block(
            office,
            vec3(office_w, office_h, 3.33),
            p.wall.lerp(STEEL, 0.55),
            OFFICE,
            FAR,
        );
        let entry = office - Vec3::Z * 1.665;
        self.staff_entry(entry, 0., p.accent);
        self.block(
            office + Vec3::Y * office_h,
            vec3(office_w + 0.39, 0.32, 3.8),
            paint,
            METAL,
            BLOCK,
        );
        self.sign(
            entry + vec3(0., 3.08, -0.14),
            vec3(office_w * 0.85, 0.96, 0.32),
            p.accent,
            23,
        );

        let span = width - office_w - 0.48;
        let bank = vec3(-side * (office_w * 0.5 + 0.24), 0., front);
        let count = ((span / 4.51).floor() as u32).min(lot.stage as u32 + 1);
        let van_lane = (self.r(485) * count as f32) as u32;
        let apron = edge.y + front;
        self.dock_canopy(bank, span, p.accent);
        for i in 0..count {
            let gate = bank + Vec3::X * (span * ((i as f32 + 0.5) / count as f32 - 0.5));
            let van = i == van_lane;
            self.loading_bay(gate, if van { p.accent } else { WHITE }, !van);
            self.guide_lines(gate, 1.82);
            if van && apron > 6.44 && self.r(289) < 0.81 {
                self.piece(
                    Shape::Delivery,
                    gate - Vec3::Z * 3.34,
                    vec3(2.04, 2.46, 5.12),
                    WHITE.lerp(p.accent, self.r(329) * 0.5),
                    14.,
                    STREET,
                );
            }
        }
    }

    /// A masonry pattern shop flanks the taller assembly bays. Confine
    /// pallet storage to its blank end, away from doors and vehicle lanes.
    pub(super) fn workshops(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let width = self.parcel.size.x - 3.8;
        let side = self.service_side();
        let d = p.depth;
        let front = e.y - 1.55 - d;
        let h = p.floor_height * p.floors as f32;
        let office_w = (width * 0.29).clamp(6.3, 7.6);
        let office_h = 4.46 + (p.floors - 1) as f32 * 3.16;
        let office = vec3(side * (width - office_w) * 0.5, 0., front);
        let brick = p
            .wall
            .lerp(COPPER, if lot.wealth == 1 { 0.60 } else { 0.36 });
        self.block(
            office + Vec3::Z * d * 0.5,
            vec3(office_w, office_h, d),
            brick,
            BRICK,
            FAR,
        );
        self.staff_entry(office, -side * 1.47, p.accent);
        self.block(
            office + vec3(0., office_h, 0.5 * d),
            vec3(office_w + 0.33, 0.36, d + 0.48),
            p.tile,
            METAL,
            BLOCK,
        );
        self.sign(
            office + vec3(0., 3.21, -0.17),
            vec3(office_w * 0.85, 0.99, 0.38),
            p.accent,
            24,
        );
        let packages = if lot.stage > 1 || self.r(88) > 0.47 {
            2
        } else {
            1
        };
        for i in 0..packages {
            let q = office + vec3(side * 1.45, 0., -1.35 - 2.12 * i as f32);
            self.pallet(q, 1.15 + self.r(95 + i) * 0.74);
        }

        let run = width - office_w;
        let bays = if lot.stage == 1 && run < 16. { 1 } else { 2 };
        let bay = run / bays as f32;
        let arched = self.family == Family::Contemporary && (self.r(94) < 0.51 || lot.stage == 1);
        let paint = p.tile.lerp(STEEL, 0.36);
        for i in 0..bays {
            let x = side * ((i as f32 + 0.5) * bay - width * 0.5);
            let tall = h * (0.70 + 0.25 * self.r(62 + i)) + 1.84;
            // Reserve the entire dispatch alcove behind the pattern shop's
            // sign. Its raised shutter sits 2.1 m in front of the back wall.
            let packing = i == 0 && (lot.stage > 1 || self.r(912) > 0.53);
            let recess = if packing { 2.81 } else { 1.12 };
            let gate = vec3(x, 0., front + recess + self.r(84 + i) * 0.88);
            let length = e.y - 1.55 - gate.z;
            let center = gate + Vec3::Z * length * 0.5;
            let eave = center + Vec3::Y * tall;
            self.block(center, vec3(bay - 0.05, tall, length), p.wall, LOADING, FAR);
            let rise = (bay * 0.26).clamp(1.85, 3.2);
            let cap = vec3(bay, rise, length + 0.52);
            if arched {
                self.piece(Shape::Tunnel, eave, cap, paint, SEAM, FAR);
                self.block(
                    gate + vec3(0., tall + 0.19, -0.28),
                    vec3(bay * 0.57, rise * 0.48, 0.16),
                    DARK_GLASS,
                    GLASS,
                    BLOCK,
                );
                for dx in [-0.14, 0., 0.14] {
                    self.block(
                        gate + vec3(bay * dx, tall + 0.16, -0.38),
                        vec3(0.115, rise * 0.48 + 0.06, 0.10),
                        STEEL,
                        METAL,
                        STREET,
                    );
                }
            } else if self.family == Family::Heritage {
                self.front_gable(eave, cap, paint, SEAM, FAR);
                self.front_gable(
                    gate + vec3(0., tall + 0.23, -0.27),
                    vec3(bay * 0.57, rise * 0.59, 0.14),
                    DARK_GLASS,
                    GLASS,
                    BLOCK,
                );
            } else {
                // Translucent raised ridge on the flat-roofed machine shops,
                // timber lintel and deeper eaves on the garden workshops.
                let garden = self.family == Family::Garden;
                let hat = if garden { Shape::Hip } else { Shape::Box };
                self.piece(
                    hat,
                    eave,
                    vec3(bay, if garden { rise * 0.74 } else { 0.42 }, length + 0.81),
                    p.tile,
                    SEAM,
                    FAR,
                );
                if garden {
                    self.block(
                        gate + vec3(0., tall - 0.62, -0.28),
                        vec3(bay * 0.91, 0.62, 0.29),
                        COPPER,
                        TIMBER,
                        BLOCK,
                    );
                } else {
                    let roof = eave + Vec3::Y * 0.42;
                    self.block(
                        roof,
                        vec3(bay * 0.55, 1.52, length * 0.85),
                        DARK_GLASS,
                        GLASS,
                        DISTRICT,
                    );
                    self.block(
                        roof + Vec3::Y * 1.52,
                        vec3(bay * 0.55 + 0.78, 0.24, length * 0.85 + 0.92),
                        p.accent,
                        METAL,
                        DISTRICT,
                    );
                }
            }
            for end in [-1., 1.] {
                self.block(
                    gate + vec3(end * (bay * 0.5 - 0.24), 0., -0.09),
                    vec3(0.42, tall, 0.51),
                    p.wall * 0.68,
                    PLASTER,
                    BLOCK,
                );
            }
            self.block(
                gate + vec3(0., tall - 0.21, -0.09),
                vec3(bay, 0.3, 0.62),
                STEEL,
                METAL,
                BLOCK,
            );
            if packing {
                self.packing_bay(gate, p.accent);
            } else {
                self.loading_bay(gate, p.accent, false);
            }
            self.dock_canopy(gate, (bay - 0.97).min(6.4), paint);
            if lot.wealth > 1 {
                let lip = if packing { 1.72 } else { 0. };
                self.guide_lines(gate - Vec3::Z * lip, 1.9);
            }
        }
        if lot.stage == 3 {
            self.stack(-side * (e.x - 0.94), e.y - 2.68, h + 6.85);
        }
    }

    /// Shallow, covered dispatch bay. The open shutter and cargo are on
    /// opposite sides of the threshold, leaving a clear approach outside.
    fn packing_bay(&mut self, face: Vec3, shutter: Vec3) {
        let back = face - Vec3::Z * 0.06;
        self.block(
            back,
            vec3(4.09, 4.17, 0.18),
            CHARCOAL * 0.31,
            PLASTER,
            BLOCK,
        );
        for side in [-1., 1.] {
            let jamb = face + vec3(side * 1.95, 0., -1.13);
            self.block(jamb, vec3(0.31, 4.17, 2.27), CHARCOAL, METAL, BLOCK);
            self.block(
                jamb - Vec3::Z * 1.12,
                vec3(0.33, 1.07, 0.13),
                SAFETY,
                METAL,
                CLOSE,
            );
        }
        self.block(
            face + vec3(0., 2.52, -2.1),
            vec3(3.64, 1.63, 0.18),
            shutter,
            ROLLER,
            BLOCK,
        );
        self.pallet(face + vec3(0.51, 0., -1.15), 1.39);
    }

    fn pallet(&mut self, q: Vec3, height: f32) {
        self.block(q, vec3(2.24, 0.17, 1.92), COPPER, TIMBER, STREET);
        self.block(
            q + Vec3::Y * 0.17,
            vec3(2.08, height, 1.79),
            color(0xb59363),
            TIMBER,
            STREET,
        );
        for dx in [-0.69, 0.69] {
            self.block(
                q + vec3(dx, 0.14, 0.),
                vec3(0.072, height + 0.06, 1.83),
                CHARCOAL,
                METAL,
                CLOSE,
            );
        }
    }
}
