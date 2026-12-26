use super::*;

impl Kit<'_> {
    pub(super) fn farm(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let (w, d) = (p.width, p.depth);
        let x = -e.x + w * 0.5 + 3.;
        let z = -e.y + d * 0.5 + 4.8;
        let first = self.parts.len();
        let field = color(
            [0x9da24e, 0xb8a453, 0xb99051, 0x718d42, 0x826640, 0x87a353]
                [(self.r(20) * 6.) as usize],
        );
        self.pad(
            field,
            if matches!(lot.variant(), 0 | 4) {
                9.1
            } else {
                FIELD
            },
        );
        self.apron(x + 2.5, w + 10., 0.13);
        self.block(
            vec3(x + 2.9, 0., z - 1.3),
            vec3(w + 11., 0.13, d + 5.8),
            color(0xb9a580),
            PAVEMENT,
            BLOCK,
        );
        self.farmyard(x, z, p, lot);
        // Rectilinear crop rows, a windbreak and occasionally polytunnels.
        let start = z + d * 0.5 + 3.8;
        let length = (e.y - start - 1.3).max(0.6);
        let width = e.x * 2. - 4.;
        match lot.variant() {
            1 => {
                // A fruit orchard, leaving room for vehicles between tree rows.
                for i in 0..(width / 6.) as usize {
                    let cx = -e.x + 4.1 + i as f32 * 6.;
                    self.block(
                        vec3(cx, 0., start + length * 0.5),
                        vec3(3.7, 0.13, length),
                        color(0x638441),
                        FIELD,
                        BLOCK,
                    );
                    for j in 0..(length / 6.) as usize {
                        let salt = 510 + i as u32 * 41 + j as u32;
                        let z = start + 3. + j as f32 * 6.;
                        let h = 3.6 + self.r(salt) * 1.5;
                        self.piece(
                            Shape::Crown,
                            vec3(cx, 0., z),
                            vec3(4.3, h, 4.3),
                            color(0x73933e) * (0.82 + self.r(salt + 11) * 0.21),
                            1.,
                            BLOCK,
                        );
                    }
                }
            }
            2 => {
                let count = (length / 3.5) as usize;
                for i in 0..count {
                    let z = start + 1.6 + i as f32 * 3.5;
                    self.block(
                        vec3(0., 0.32, z),
                        vec3(width, 1.31, 1.22),
                        color(0x4b7635) * (0.88 + self.r(134 + i as u32) * 0.22),
                        VINES,
                        BLOCK,
                    );
                    for j in 0..=(width / 8.) as usize {
                        self.block(
                            vec3(-width * 0.5 + j as f32 * 8., 0., z),
                            vec3(0.12, 1.9, 0.13),
                            color(0x735836),
                            PLASTER,
                            CLOSE,
                        );
                    }
                }
            }
            3 => {
                let straw = color(0xd6b373);
                self.block(
                    vec3(0., 0., start + length * 0.5),
                    vec3(width, 0.13, length),
                    color(0xb69d58),
                    FIELD,
                    BLOCK,
                );
                // Stagger bales inside separate strips so adjacent cylinders
                // never merge, even on a short field after a road upgrade.
                for i in 0..12 {
                    let cx = (i % 4) as f32 + 0.12 + 0.76 * self.r(i * 17 + 640);
                    let cz = (i / 4) as f32 + 0.12 + 0.76 * self.r(769 + i * 83);
                    let pos = vec3(
                        (cx / 4. - 0.5) * (width - 3.),
                        0.13,
                        start + cz * length / 3.,
                    );
                    self.tube(pos, 1.65, 1.4, straw, HAY, BLOCK);
                    self.tube(
                        pos + Vec3::Y * 0.62,
                        1.67,
                        0.083,
                        color(0x846743),
                        PLASTER,
                        CLOSE,
                    );
                }
            }
            _ => {
                let count = (width / 2.2) as usize;
                for i in 0..count {
                    let cx = -e.x + 2. + i as f32 * 2.2;
                    let h = 0.046 + self.r(95) * 0.026;
                    let row = vec3(cx, 0., start + length * 0.5);
                    let tint = field * (0.83 + 0.24 * self.r(113 + i as u32));
                    self.block(row, vec3(1.37, h, length), tint, 9.1, STREET);
                    self.piece(
                        Shape::CropRow,
                        row + Vec3::Y * h,
                        vec3(1.55, 0.60 + 0.34 * self.r(95), length),
                        tint,
                        1.6,
                        119.,
                    );
                }
            }
        }
        let tunnels = if lot.variant() == 4 {
            lot.stage as usize + 1
        } else if lot.variant() == 1 && lot.stage > 1 {
            2
        } else {
            0
        };
        for j in 0..tunnels {
            let cx = e.x - 6.2 - j as f32 * 5.5;
            if cx < x + 0.5 * w + 10. {
                break;
            }
            let floor = vec3(cx, 0.06, z - 0.51);
            self.block(
                floor,
                vec3(4.92, 0.68, d + 2.),
                color(0x928969),
                PAVEMENT,
                BLOCK,
            );
            self.piece(
                Shape::Tunnel,
                floor + Vec3::Y * 0.66,
                vec3(5.05, 2.64, d + 2.3),
                color(0xbdd8d2),
                15.8,
                DISTRICT,
            );
            self.block(
                floor + vec3(0., 0.21, -d * 0.5 - 1.155),
                vec3(1.41, 2.48, 0.09),
                STEEL,
                ROLLER,
                STREET,
            );
        }
        if matches!(lot.variant(), 0 | 3) && lot.stage > 1 {
            let target = vec3(e.x - 10.7, 0.03, z);
            self.block(
                target,
                vec3(12.65, 0.11, d + 2.),
                color(0x9e865a),
                PAVEMENT,
                BLOCK,
            );
            self.block(
                target + Vec3::Y * 0.1,
                vec3(10.4, 3.55, d - 0.81),
                p.wall,
                SHED,
                DISTRICT,
            );
            self.piece(
                Shape::Gable,
                target + Vec3::Y * 3.63,
                vec3(10.9, 1.77, d - 0.18),
                p.tile,
                SEAM,
                DISTRICT,
            );
            self.block(
                target + vec3(0., 0.16, -d * 0.5 + 0.38),
                vec3(6.74, 3.28, 0.14),
                CHARCOAL,
                ROLLER,
                BLOCK,
            );
        }
        for j in 0..7 {
            self.tree(
                e.x - 1.95,
                -e.y + 4.1 + j as f32 * (e.y * 2. - 8.2) / 6.,
                7. + 2.6 * self.r(250 + j),
                224 + j,
            );
        }
        self.block(
            vec3(0., 0., e.y - 0.27),
            vec3(e.x * 2., 1.24, 0.23),
            color(0x6e674d),
            PLASTER,
            STREET,
        );
        // Flip the whole group, including its driveway, across the plot.
        if self.r(1535) < 0.5 {
            let axis = self.parcel.along();
            for part in &mut self.parts[first..] {
                let p = glam::vec2(part.data.origin[0], part.data.origin[2]);
                let reflected = p - 2. * axis * (p - self.parcel.pos).dot(axis);
                part.data.origin[0] = reflected.x;
                part.data.origin[2] = reflected.y;
            }
        }
    }

    fn farmyard(&mut self, x: f32, z: f32, p: Plan, lot: &Lot) {
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32;
        let stage = lot.stage as f32;
        let front = z - 0.5 * d;
        let kind = lot.variant();
        let pos = vec3(x, 0.12, z);
        let ridge = if kind == 3 {
            Shape::Gambrel
        } else if kind == 2 {
            Shape::Hip
        } else {
            Shape::Gable
        };
        let wall = if kind == 2 { color(0xe5cb9c) } else { p.wall };
        if kind == 1 || kind == 4 {
            // Produce sheds have joined bays with a shaded sorting platform.
            let bays = if kind == 1 { 2 } else { 3 };
            let bay_width = w / bays as f32;
            let roof = h * 0.73 + 1.2;
            self.block(pos, vec3(w, roof, d), wall, SHED, FAR);
            for i in 0..bays {
                let cx = x - 0.5 * w + (i as f32 + 0.5) * bay_width;
                self.front_gable(
                    vec3(cx, roof + 0.11, z),
                    vec3(bay_width + 0.046, 1.7 + 0.07 * bay_width, d + 0.84),
                    p.tile,
                    SEAM,
                    FAR,
                );
                self.block(
                    vec3(cx, 0.12, front),
                    vec3(0.67 * bay_width, 3.47, 0.22),
                    STEEL,
                    ROLLER,
                    BLOCK,
                );
            }
            let stall = vec3(x + w * 0.5 + 3.66, 0.13, front + 1.7);
            let slope = 0.072;
            self.block(
                stall + Vec3::Y * 2.68,
                vec3(5.56, 0.22, 5.42),
                p.accent,
                CANVAS,
                BLOCK,
            );
            // Canvas uses tint.w for slope. The per-lot material seed would
            // otherwise tilt the awning through its posts and the produce.
            self.parts.last_mut().unwrap().data.color[3] = slope;
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    self.block(
                        stall + vec3(2.55 * i, 0., 2.44 * j),
                        vec3(0.15, 2.74 + 2.44 * j * slope, 0.15),
                        color(0x73543a),
                        TIMBER,
                        BLOCK,
                    );
                }
            }
            for j in 0..4 {
                let q = stall + vec3((j as f32 - 1.5) * 1.01, 0., -1.32);
                self.block(q, vec3(0.95, 0.81, 1.38), color(0xb38d54), TIMBER, STREET);
                self.block(
                    q + Vec3::Y * 0.8,
                    vec3(0.89, 0.17, 1.26),
                    color([0xc69945, 0x8ca153, 0xb24425, 0xcf8328][j]),
                    VINES,
                    CLOSE,
                );
            }
            if kind == 1 {
                self.car(vec3(x + 0.5 * w + 3.75, 0.13, z + 3.19), 993);
            } else {
                self.tank(x + 0.5 * w + 3.6, z + 3.61, 4.66, 4. + stage);
            }
            return;
        }
        self.block(
            pos,
            vec3(w, h, d),
            wall,
            if kind == 2 { BRICK } else { BARN },
            FAR,
        );
        let rise = if kind == 3 { 5.2 } else { 2.21 + 0.072 * d };
        self.piece(
            ridge,
            pos + Vec3::Y * (h - 0.01),
            vec3(w + 0.94, rise, d + 0.83),
            if kind == 2 { color(0xb06a4b) } else { p.tile },
            SEAM,
            FAR,
        );
        for side in [-1., 1.] {
            self.block(
                vec3(x + side * 0.49 * w, 0.12, front),
                vec3(0.26, h, 0.27),
                WHITE,
                PLASTER,
                STREET,
            );
        }
        self.block(
            vec3(x, 0.14, front),
            vec3(4.7, 4., 0.28),
            WHITE,
            PLASTER,
            BLOCK,
        );
        self.block(
            vec3(x, 0.17, front - 0.11),
            vec3(4.3, 3.77, 0.25),
            COPPER,
            SEAM,
            BLOCK,
        );
        match kind {
            0 => {
                // Grain storage and elevator height increase as the field develops.
                let sx = x + 0.5 * w + 3.55;
                for i in 0..lot.stage {
                    let sz = z - 4.8 + 4.97 * i as f32;
                    self.tank(sx, sz, 4.56, 8.7 + stage + 2.1 * self.r(78 + i as u32));
                }
                if lot.stage >= 2 {
                    self.block(
                        vec3(sx - 2.64, 0., z),
                        vec3(1.27, 13. + stage, 2.55),
                        wall,
                        SHED,
                        FAR,
                    );
                    self.block(
                        vec3(sx - 1.18, 12.06 + stage, z),
                        vec3(3.95, 0.87, 11.52),
                        STEEL,
                        METAL,
                        DISTRICT,
                    );
                }
            }
            2 => {
                // Pitched winery, square tower and a small barrel court.
                let tower = pos + vec3(-w * 0.24, 0., -d * 0.225);
                self.block(tower, vec3(4.72, h + 4.29, 4.58), wall, PUBLIC, FAR);
                self.piece(
                    Shape::Hip,
                    tower + Vec3::Y * (h + 4.29),
                    vec3(5., 2.03, 4.91),
                    color(0xad5340),
                    SHINGLE,
                    FAR,
                );
                for i in 0..3 {
                    self.tank(
                        x + 0.5 * w + 3.84,
                        z + 4.4 * (i as f32 - 1.),
                        3.72,
                        4.9 + stage * 0.6,
                    );
                }
                for j in 0..5 {
                    let a = vec3(x - 0.5 * w + 1.92 + j as f32 * 1.48, 0.12, front - 1.55);
                    self.tube(a, 1.21, 1.32, color(0x925831), TIMBER, STREET);
                    self.tube(a + Vec3::Y * 0.61, 1.24, 0.12, CHARCOAL, METAL, CLOSE);
                }
            }
            _ => {
                // Open hayloft with a cupola and an adjoining feed shelter.
                let end = pos + vec3(0.5 * w + 0.49, h, 0.);
                self.piece(
                    Shape::Gambrel,
                    end,
                    vec3(0.09, rise * 0.9, d - 0.29),
                    wall * 1.09,
                    TIMBER,
                    STREET,
                );
                self.block(
                    end + vec3(0.065, 1.35, 0.),
                    vec3(0.12, 2.34, 2.66),
                    WHITE,
                    PLASTER,
                    STREET,
                );
                self.block(
                    end + vec3(0.13, 1.44, 0.),
                    vec3(0.14, 2.14, 2.37),
                    wall * 0.64,
                    TIMBER,
                    STREET,
                );
                self.block(
                    end + vec3(0.32, 3.52, 0.),
                    vec3(0.99, 0.17, 3.17),
                    p.tile,
                    METAL,
                    STREET,
                );
                let loft = pos + Vec3::Y * (h + rise - 0.86);
                self.block(loft, vec3(2.2, 2.32, 2.05), WHITE, SHED, BLOCK);
                self.piece(
                    Shape::Hip,
                    loft + Vec3::Y * 2.29,
                    vec3(2.66, 1.26, 2.59),
                    p.tile,
                    SEAM,
                    BLOCK,
                );
                let lean = vec3(x + w * 0.5 + 3.48, 0.13, z);
                self.piece(
                    Shape::Gable,
                    lean + Vec3::Y * 3.5,
                    vec3(6.69, 1.55, d + 0.16),
                    p.tile,
                    SEAM,
                    DISTRICT,
                );
                for i in [-1., 1.] {
                    for j in [-1., 1.] {
                        self.block(
                            lean + vec3(i * 3.01, 0., j * (d * 0.5 - 0.27)),
                            vec3(0.22, 3.53, 0.23),
                            STEEL,
                            METAL,
                            BLOCK,
                        );
                    }
                }
                for i in 0..3 {
                    self.block(
                        lean + vec3(0., 0., (i as f32 - 1.) * 2.38),
                        vec3(5.3, 1.6 + 0.34 * (i as f32), 2.02),
                        color(0xd1ae67),
                        HAY,
                        BLOCK,
                    );
                }
            }
        }
    }
}
