use super::*;

impl Kit<'_> {
    /// A grain elevator with a headhouse, an enclosed transfer bridge and
    /// two to four bins. The scale house and truck intake share the frontage.
    pub(super) fn mill(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let side = self.service_side();
        let h = p.floors as f32 * p.floor_height;
        let width = (0.45 * (e.x - 0.5)).min(5.22);
        let left = side * (4.62 - e.x);
        let right = side * (e.x - 1.54 - width * 0.5);
        let axis = e.y - 1.98 - width;
        let tower = vec3(left, 0., axis);
        let height = h + 6.15;
        let roof = p.tile.lerp(STEEL, 0.32);
        let paint = p.accent.lerp(CHARCOAL, 0.27);
        self.block(tower, vec3(6.29, height, 8.58), p.wall, FACTORY, FAR);
        self.block(
            tower + Vec3::Y * (height - 0.21),
            vec3(6.72, 0.36, 8.94),
            paint,
            METAL,
            BLOCK,
        );
        self.shed_roof(
            tower + Vec3::Y * height,
            vec3(6.94, 1.72, 9.22),
            roof,
            DISTRICT,
        );
        let transfer = h * 0.86 + 5.28;
        let trunk = tower + vec3(side * 3.61, 0., 0.);
        self.block(
            trunk,
            vec3(1.18, height * 0.94, 2.73),
            STEEL,
            CONTAINER,
            BLOCK,
        );
        for z in [-1.22, 1.22] {
            self.block(
                trunk + vec3(side * 0.64, 0., z),
                vec3(0.18, height * 0.94, 0.23),
                paint,
                METAL,
                STREET,
            );
        }
        let span = (right - left).abs() + 1.42;
        let gallery = vec3((left + right) * 0.5, transfer, axis);
        self.block(gallery, vec3(span, 1.48, 1.68), paint, SHED, FAR);
        self.block(
            gallery + Vec3::Y * 1.43,
            vec3(span + 0.33, 0.19, 2.07),
            roof,
            SEAM,
            BLOCK,
        );
        self.block(
            gallery - Vec3::Y * 0.21,
            vec3(span + 0.09, 0.29, 1.76),
            SAFETY,
            METAL,
            STREET,
        );

        for col in 0..2 {
            let x = right - side * (width + 0.66) * col as f32;
            let count = if lot.stage as i32 > col + 1 { 2 } else { 1 };
            let bin_h = h * (0.63 + 0.12 * col as f32) + 4.12;
            if count == 2 {
                self.block(
                    vec3(x, transfer, axis),
                    vec3(1.02, 0.77, width + 1.78),
                    STEEL,
                    METAL,
                    BLOCK,
                );
            }
            for row in 0..count {
                let z = axis + (width + 0.74) * (row as f32 - 0.5 * (count - 1) as f32);
                self.tank(x, z, width, bin_h);
                self.block(
                    vec3(x, bin_h + 0.25, z),
                    vec3(0.57, transfer - bin_h, 0.61),
                    STEEL,
                    METAL,
                    BLOCK,
                );
                self.tube(
                    vec3(x, bin_h * 0.72, z),
                    width + 0.10,
                    0.84,
                    paint,
                    METAL,
                    BLOCK,
                );
            }
        }

        // Leave the space in front of the bins open as a scale lane. Set
        // the depth from the nearest possible bin on a shortened avenue lot.
        let free = axis - width - 0.85 + e.y;
        let d = (free * 0.52).min(6.8);
        let office_w = p.width * 0.54;
        let office_h = if lot.stage == 3 { 7.32 } else { 4.54 };
        let office = vec3(
            side * (1.4 + office_w * 0.5 - e.x),
            0.,
            -e.y + free - d * 0.5,
        );
        let entry = office - Vec3::Z * 0.5 * d;
        self.block(
            office,
            vec3(office_w, office_h, d),
            p.wall.lerp(STONE, 0.28),
            OFFICE,
            FAR,
        );
        self.block(
            office + Vec3::Y * office_h,
            vec3(office_w + 0.53, 0.34, d + 0.53),
            roof,
            SEAM,
            BLOCK,
        );
        self.office_door(entry, office_w, office_h, side * 0.23, p.accent);
        self.sign(
            entry + vec3(0., 3.13, -0.14),
            vec3(office_w * 0.78, 1.08, 0.33),
            paint,
            22,
        );
        if lot.wealth == 3 {
            self.block(
                office + Vec3::Y * (office_h + 0.33),
                vec3(office_w * 0.77, 0.23, d * 0.74),
                DARK_GLASS,
                SOLAR,
                BLOCK,
            );
        }
        let lane = office + Vec3::X * side * (office_w * 0.5 + 3.32);
        let deck = vec3(lane.x, 0., -e.y + free * 0.5);
        self.block(deck, vec3(3.83, 0.09, free - 0.78), STEEL, METAL, STREET);
        self.guide_lines(lane + Vec3::Z * d * 0.5, 2.07);
        for dx in [-2.65, 2.65] {
            for dz in [-0.41, 0.41] {
                let leg = lane + vec3(dx, 0., dz * d);
                self.block(leg, vec3(0.31, 4.93, 0.32), CHARCOAL, METAL, BLOCK);
                self.block(leg, vec3(0.4, 1.11, 0.4), SAFETY, PLASTER, CLOSE);
            }
        }
        let hood = lane + Vec3::Y * 4.89;
        self.block(hood, vec3(6.21, 0.37, d + 0.25), paint, METAL, BLOCK);
        self.shed_roof(
            hood + Vec3::Y * 0.35,
            vec3(6.51, 1.48, d + 0.64),
            roof,
            BLOCK,
        );
        self.block(
            hood - Vec3::Y * 0.087,
            vec3(0.31, 0.094, d * 0.77),
            WHITE,
            LIGHT,
            CLOSE,
        );
    }

    /// Furnace hall and lower receiving apron. Put the scrubbers behind the
    /// control room, with a continuous duct from the hearth into the stack.
    pub(super) fn foundry(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let side = self.service_side();
        let h = p.floors as f32 * p.floor_height;
        let width = self.parcel.size.x * 0.55;
        let depth = self.parcel.size.y * 0.39;
        let rear = e.y - 1.47;
        let x = side * (width * 0.5 - e.x + 1.15);
        let hall = vec3(x, 0., rear - depth * 0.5);
        let tall = h * 0.79 + 2.84;
        let brick = match self.family {
            Family::Heritage => p.wall.lerp(COPPER, 0.47),
            Family::Contemporary => p.wall.lerp(STEEL, 0.37),
            Family::Garden => p.wall.lerp(p.tile, 0.23),
        };
        let steel = p.tile.lerp(CHARCOAL, 0.42);
        self.block(hall, vec3(width, tall, depth), brick, FACTORY, FAR);
        self.block(
            hall,
            vec3(width + 0.26, 0.91, depth + 0.29),
            brick * 0.69,
            PLASTER,
            BLOCK,
        );
        let eave = hall + Vec3::Y * tall;
        self.block(
            eave - Vec3::Y * 0.24,
            vec3(width + 0.54, 0.36, depth + 0.48),
            steel,
            METAL,
            BLOCK,
        );
        let (shape, rise, span) = match self.family {
            Family::Heritage => (Shape::Gable, 3.25, 0.75),
            Family::Contemporary => (Shape::Box, 0.57, 0.87),
            Family::Garden => (Shape::Hip, 2.53, 0.46),
        };
        self.piece(
            shape,
            eave,
            vec3(width + 0.65, rise, depth + 0.58),
            steel,
            SEAM,
            FAR,
        );
        self.monitor(eave + Vec3::Y * rise, width * span, 2.28);
        for dir in [-1., 1.] {
            for end in [-1., 1.] {
                let pier = hall + vec3(dir * (width * 0.5 - 0.18), 0., end * (depth * 0.5 - 0.14));
                self.block(pier, vec3(0.49, tall, 0.57), brick * 0.73, PLASTER, BLOCK);
            }
        }

        let face = vec3(
            x - side * 0.46,
            0.,
            -e.y + 5.21 + (self.parcel.size.y - 23.) * 0.28,
        );
        let span = width * 0.88;
        let d = rear - depth - face.z + 0.15;
        let shed = face + Vec3::Z * d * 0.5;
        self.block(shed, vec3(span, 5.86, d), p.wall, SHED, FAR);
        self.block(
            shed + Vec3::Y * 5.84,
            vec3(span + 0.5, 0.31, d + 0.53),
            steel,
            SEAM,
            BLOCK,
        );
        for i in [-1., 1.] {
            let gate = face + Vec3::X * (i * span * 0.25);
            self.loading_bay(gate, STONE, false);
            self.guide_lines(gate, 1.88);
            self.block(
                face + vec3(i * (span * 0.5 - 0.23), 0., -1.94),
                vec3(0.24, 4.16, 0.24),
                steel,
                METAL,
                BLOCK,
            );
        }
        self.dock_canopy(face, span + 0.29, p.accent);
        self.sign(
            face + vec3(0., 4.61, -0.14),
            vec3(8.95, 1.09, 0.33),
            p.accent,
            25,
        );

        let room_w = (self.parcel.size.x - width - 3.54).min(8.5);
        let cx = side * (e.x - 1.39 - room_w * 0.5);
        let office = vec3(cx, 0., e.y - 18.26);
        let office_h = if lot.wealth == 3 && lot.stage > 1 {
            7.46
        } else {
            4.16
        };
        self.block(
            office,
            vec3(room_w, office_h, 4.8),
            p.wall,
            OFFICE,
            DISTRICT,
        );
        self.block(
            office + Vec3::Y * office_h,
            vec3(room_w + 0.5, 0.34, 5.3),
            p.accent,
            METAL,
            BLOCK,
        );
        self.office_door(
            office - Vec3::Z * 2.4,
            room_w,
            office_h,
            -side * 2.5,
            p.accent,
        );
        if lot.wealth > 1 && self.parcel.size.y >= 26.55 {
            self.car(vec3(cx + side * room_w * 0.24, 0., -e.y + 2.79), 412);
        }

        let exhaust = h + 4.43 + self.r(191) * 3.75;
        let stack = vec3(cx, 0., e.y - 4.85);
        let tank = stack - Vec3::Z * 6.58;
        let diameter = (room_w * 0.68).min(5.31);
        let cooler = h * 0.46 + 3.7;
        self.tank(cx, tank.z, diameter, cooler);
        self.tube(
            tank + Vec3::Y * (cooler * 0.72),
            diameter + 0.13,
            0.55,
            p.accent,
            METAL,
            BLOCK,
        );

        // Broad service platforms, then a narrower discharge chimney.
        // Give high-capacity plants a second flue on the cooling vessel.
        let drum = diameter * 0.75;
        self.tube(stack, drum, exhaust, STONE, TANK, FAR);
        for y in [0.39, 0.85] {
            let walk = stack + Vec3::Y * (exhaust * y);
            self.tube(walk, drum + 0.89, 0.22, CHARCOAL, METAL, BLOCK);
            self.tube(
                walk + Vec3::Y * 0.2,
                drum + 0.12,
                0.45,
                SAFETY,
                PLASTER,
                STREET,
            );
        }
        self.flue(stack + Vec3::Y * exhaust, drum * 0.59, 2.75 + 0.29 * h);
        if lot.stage == 3 {
            self.flue(tank + Vec3::Y * cooler, 1.94, 0.54 * h);
        }

        let outlet = x + side * (width * 0.5 - 0.09);
        let run = (cx - outlet).abs();
        let inlet = (outlet + cx) * 0.5;
        // Enter through the opaque wall below the top row of glazing.
        let port = tall - 0.78 * tall / p.floors as f32;
        self.block(
            vec3(inlet, port, stack.z),
            vec3(run, 1.11, 1.65),
            steel,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(cx, cooler * 0.63, (tank.z + stack.z) * 0.5),
            vec3(1.13, 0.83, stack.z - tank.z),
            STEEL,
            METAL,
            BLOCK,
        );
        for (offset, tint) in [(-0.63, SAFETY), (0.63, STEEL)] {
            self.block(
                vec3(inlet, port + 1.12, stack.z + offset),
                vec3(run, 0.22, 0.24),
                tint,
                METAL,
                STREET,
            );
            self.block(
                stack + vec3(-side * drum * 0.49, 0., offset),
                vec3(0.23, exhaust + 0.11, 0.23),
                tint,
                METAL,
                STREET,
            );
        }
    }

    fn flue(&mut self, at: Vec3, diameter: f32, height: f32) {
        self.tube(at, diameter, height, STEEL, METAL, DISTRICT);
        self.tube(
            at + Vec3::Y * (height - 0.17),
            diameter + 0.27,
            0.24,
            CHARCOAL,
            METAL,
            BLOCK,
        );
    }
}
