use super::*;

impl Kit<'_> {
    pub(super) fn stack(&mut self, x: f32, z: f32, h: f32) {
        let p = vec3(x, 0., z);
        self.tube(p, 1.48, h, STEEL, METAL, FAR);
        for y in [0.64, 0.77, 0.90] {
            self.tube(
                p + Vec3::Y * h * y,
                1.53,
                0.062 * h,
                color(0xb95d45),
                PLASTER,
                BLOCK,
            );
        }
        self.tube(p + Vec3::Y * h, 1.69, 0.32, CHARCOAL, METAL, BLOCK);
    }

    pub(super) fn tank(&mut self, x: f32, z: f32, w: f32, h: f32) {
        let p = vec3(x, 0., z);
        self.tube(p, w, h, STONE, TANK, FAR);
        for y in [0.12, 0.84, 1.] {
            self.tube(p + Vec3::Y * y * h, w + 0.09, 0.17, STEEL, METAL, STREET);
        }
        self.tube(p + Vec3::Y * h, w * 0.54, 0.32, CHARCOAL, METAL, BLOCK);
        self.block(
            p + Vec3::Z * (w * 0.5),
            vec3(0.19, h + 0.6, 0.17),
            CHARCOAL,
            METAL,
            CLOSE,
        );
    }

    pub(super) fn factory(&mut self, p: Plan, lot: &Lot) {
        let (w, d) = (p.width, p.depth);
        let e = self.parcel.size * 0.5;
        let h = p.floor_height * p.floors as f32 + 0.94;
        let x = -e.x + w * 0.5 + 1.35;
        let z = e.y - 1.7 - d * 0.5;
        let front = z - d * 0.5;
        self.pad(color(0x898883), PAVEMENT);
        if matches!(lot.variant(), 1..=3) {
            self.production_site(p, lot);
            return;
        }
        self.block(vec3(x, 0., z), vec3(w, h, d), p.wall, FACTORY, FAR);
        let strips = 1 + (self.r(80) * 3.) as u32;
        if self.r(43) > 0.26 {
            for j in 0..strips {
                let step = d / strips as f32;
                let center = front + step * (0.5 + j as f32);
                self.piece(
                    Shape::Gable,
                    vec3(x, h, center),
                    vec3(w + 0.41, 1.5 + 0.5 * self.r(62), step + 0.18),
                    p.tile.lerp(STEEL, 0.48),
                    SEAM,
                    FAR,
                );
                self.block(
                    vec3(x, h + 1.29, center),
                    vec3(w * 0.87, 0.88, step * 0.19),
                    DARK_GLASS,
                    GLASS,
                    BLOCK,
                );
            }
        } else {
            self.rooftop(x, h, z, w, d);
        }
        self.sign(
            vec3(x, 3.86, front - 0.29),
            vec3(w * 0.62, 0.93, 0.32),
            p.accent,
            22 + (self.r(901) * 4.) as usize,
        );
        let docks = (w / 4.9).floor() as usize;
        for j in 0..docks {
            let door = vec3(
                x - w * 0.5 + (j as f32 + 0.5) * w / docks as f32,
                0.12,
                front - 0.15,
            );
            self.block(door, vec3(3.92, 4.48, 0.31), CHARCOAL, PLASTER, BLOCK);
            self.block(
                door - Vec3::Z * 0.16,
                vec3(3.48, 4.02, 0.20),
                p.accent,
                ROLLER,
                STREET,
            );
            self.block(
                door + vec3(0., 4.36, -0.98),
                vec3(4., 0.16, 2.31),
                STEEL,
                METAL,
                STREET,
            );
            for dx in [-1.9, 1.9] {
                self.tube(
                    door + vec3(dx, 0., -0.74),
                    0.15,
                    1.1,
                    color(0xefae35),
                    PLASTER,
                    CLOSE,
                );
            }
        }
        let xx = e.x - 2.34;
        let size = ((e.x - x - w * 0.5) * 0.68).clamp(1.8, 4.0);
        if lot.stage > 1 || self.r(24) > 0.52 {
            self.stack(xx, e.y - 2.86, h * (1.17 + self.r(27) * 0.86) + 6.);
            self.tank(xx, z - 0.23 * d, size, h * 0.87);
        } else {
            self.tank(xx, z + 0.13 * d, size, h * 1.33);
            self.tank(xx, z - 0.22 * d, size, h * 1.27);
        }
        let steel_color = [0xa5422b, 0x456573, 0x4b6257, 0x9c835a];
        for i in 0..1 + (self.r(30) * 3.) as usize {
            let tint = color(steel_color[(self.seed as usize + i) % 4]);
            let q = vec3(
                e.x - 4.3,
                2.47 * (i % 2) as f32,
                -e.y + 2. + (i / 2) as f32 * 2.64,
            );
            self.block(q, vec3(6.06, 2.45, 2.4), tint, CONTAINER, BLOCK);
            self.block(
                q + vec3(2.98, 0.14, 0.),
                vec3(0.14, 2.2, 2.1),
                CHARCOAL,
                METAL,
                CLOSE,
            );
        }
        if self.r(41) < 0.7 {
            self.car(-e.x + 2.8, -e.y + 3.2, 256);
        }
    }

    pub(super) fn farm(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let (w, d) = (p.width, p.depth);
        let x = -e.x + w * 0.5 + 3.;
        let z = -e.y + d * 0.5 + 4.8;
        let h = p.floor_height * p.floors as f32;
        let field = color(
            [0x9da24e, 0xb8a453, 0xb99051, 0x718d42, 0x826640, 0x87a353]
                [(self.r(20) * 6.) as usize],
        );
        self.pad(field, FIELD);
        self.apron(x + 2.5, w + 10., 0.13);
        self.block(
            vec3(x + 2.9, 0., z - 1.3),
            vec3(w + 11., 0.13, d + 5.8),
            color(0xb9a580),
            PAVEMENT,
            BLOCK,
        );
        self.block(vec3(x, 0.12, z), vec3(w, h, d), p.wall, BARN, FAR);
        self.piece(
            Shape::Gable,
            vec3(x, h + 0.1, z),
            vec3(w + 0.94, 3.7, d + 0.83),
            p.tile,
            SEAM,
            FAR,
        );
        for side in [-1., 1.] {
            self.block(
                vec3(x + side * 0.49 * w, 0.12, z - d * 0.5),
                vec3(0.26, h, 0.27),
                WHITE,
                PLASTER,
                STREET,
            );
        }
        self.block(
            vec3(x, 0.14, z - d * 0.5),
            vec3(4.7, 4., 0.28),
            WHITE,
            PLASTER,
            BLOCK,
        );
        self.block(
            vec3(x, 0.17, z - d * 0.5 - 0.11),
            vec3(4.3, 3.77, 0.25),
            COPPER,
            SEAM,
            BLOCK,
        );
        self.tank(x + w * 0.5 + 3.55, z, 4.93, 9.5 + self.r(40) * 4.);
        if lot.stage > 1 {
            self.tank(x + w * 0.5 + 3.55, z + 6.1, 4.85, 11.6);
        }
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
                for i in 0..12 {
                    let pos = vec3(
                        (self.r(i * 17 + 640) - 0.5) * (width - 4.),
                        0.13,
                        start + 2. + self.r(769 + i * 83) * (length - 4.),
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
                    self.block(
                        vec3(cx, 0., start + length * 0.5),
                        vec3(1.37, 0.26 + self.r(95) * 0.54, length),
                        field * (0.83 + 0.24 * self.r(113 + i as u32)),
                        FIELD,
                        STREET,
                    );
                }
            }
        }
        if lot.stage == 3 {
            for i in 0..3 {
                let q = vec3(e.x - 4.6 - i as f32 * 6.3, 0., z);
                self.block(q, vec3(5.6, 2.5, d), color(0xabc7be), GLASS, BLOCK);
                self.piece(
                    Shape::Gable,
                    q + Vec3::Y * 2.5,
                    vec3(5.7, 1.6, d + 0.3),
                    color(0xb3d4ca),
                    GLASS,
                    DISTRICT,
                );
            }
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
    }
}

impl Kit<'_> {
    fn production_site(&mut self, p: Plan, lot: &Lot) {
        let edge = self.parcel.size * 0.5;
        let (w, d) = (p.width, p.depth);
        let h = p.floors as f32 * p.floor_height;
        let z = edge.y - d * 0.5 - 1.2;
        let front = z - d * 0.5;
        match lot.variant() {
            1 => {
                // Freight hall, receiving office, loading bays and rooftop photovoltaics.
                let width = self.parcel.size.x - 3.;
                let height = h * 0.75 + 1.65;
                self.block(vec3(0., 0., z), vec3(width, height, d), p.wall, SHED, FAR);
                self.rooftop(0., height, z, width, d);
                self.block(
                    vec3(0., height - 1.2, front),
                    vec3(width, 1.15, 0.19),
                    p.accent,
                    METAL,
                    DISTRICT,
                );
                self.block(
                    vec3(-width * 0.33, 0., front - 1.04),
                    vec3(0.34 * width, 4.3, 3.2),
                    STEEL,
                    OFFICE,
                    FAR,
                );
                self.block(
                    vec3(-width * 0.33, 4.3, front - 1.04),
                    vec3(0.34 * width + 0.2, 0.28, 3.5),
                    p.accent,
                    METAL,
                    BLOCK,
                );
                for i in 0..3 {
                    let x = width * (-0.036 + i as f32 * 0.21);
                    let pos = vec3(x, 0.35, front - 0.12);
                    self.block(pos, vec3(3.73, 3.84, 0.25), CHARCOAL, PLASTER, BLOCK);
                    self.block(
                        pos - Vec3::Z * 0.09,
                        vec3(3.15, 3.49, 0.22),
                        WHITE,
                        ROLLER,
                        STREET,
                    );
                    for sign in [-1., 1.] {
                        self.block(
                            vec3(x + sign * 1.87, 0.02, (front - edge.y) * 0.5),
                            vec3(0.09, 0.025, front + edge.y),
                            color(0xe4b546),
                            PLASTER,
                            STREET,
                        );
                    }
                }
                let trailer = vec3(width * 0.185, 0.74, front - 3.9);
                self.block(trailer, vec3(2.53, 2.58, 6.8), WHITE, CONTAINER, BLOCK);
                self.block(
                    trailer + vec3(0., -0.68, 0.),
                    vec3(2.24, 0.77, 6.1),
                    CHARCOAL,
                    PLASTER,
                    STREET,
                );
                self.car(-width * 0.38, -edge.y + 2.85, 682);
            }
            2 => {
                // Storage silos, overhead transfer gallery and a tall process core.
                let left = -edge.x + 4.5;
                let tower = vec3(left, 0., z + 2.1);
                let height = h + 6.5;
                self.block(tower, vec3(6.3, height, 8.6), p.wall, FACTORY, FAR);
                self.rooftop(left, height, tower.z, 6.3, 8.6);
                for i in 0..3 {
                    let dx = left + 5.4 + i as f32 * 0.41;
                    self.tube(
                        vec3(dx, 0., tower.z - 2.9),
                        0.33,
                        height - 0.7,
                        STEEL,
                        METAL,
                        STREET,
                    );
                }
                let radius = (edge.x - 0.5).min(11.3) * 0.45;
                for row in 0..2 {
                    for col in 0..2 {
                        let x = edge.x - 1.5 - radius * 0.5 - (radius + 0.61) * col as f32;
                        let z = edge.y - 1.4 - radius * 0.5 - (radius + 0.74) * row as f32;
                        let tank_h = h * (0.61 + 0.15 * col as f32) + 4.;
                        self.tank(x, z, radius, tank_h);
                        self.tube(
                            vec3(x, tank_h * 0.64, z),
                            radius + 0.08,
                            0.73,
                            p.accent,
                            METAL,
                            BLOCK,
                        );
                    }
                }
                self.block(
                    vec3(0., height * 0.76, z + 2.2),
                    vec3(edge.x * 1.52, 1.44, 1.52),
                    STEEL,
                    METAL,
                    FAR,
                );
                self.block(
                    vec3(0., height * 0.76 + 0.93, z + 2.2),
                    vec3(edge.x * 1.53, 0.18, 1.6),
                    color(0xc48b26),
                    PLASTER,
                    BLOCK,
                );
                let office = vec3(0., 0., -edge.y + 5.3);
                self.block(office, vec3(w, 4.6, 6.1), p.wall, OFFICE, FAR);
                self.rooftop(0., 4.6, office.z, w, 6.1);
            }
            _ => {
                // Narrow workshop sheds with sawtooth roof monitors and clerestories.
                let width = self.parcel.size.x - 3.8;
                let bays = 2 + (self.r(21) * 2.) as usize;
                let bay = width / bays as f32;
                for k in 0..bays {
                    let x = (k as f32 + 0.5) * bay - width * 0.5;
                    let tall = h * (0.62 + 0.35 * self.r(62 + k as u32)) + 1.5;
                    let z = z + (self.r(84 + k as u32) - 0.5) * 1.8;
                    self.block(
                        vec3(x, 0., z),
                        vec3(bay - 0.08, tall, d),
                        p.wall * (0.92 + 0.1 * k as f32),
                        if k == 0 { BRICK } else { FACTORY },
                        FAR,
                    );
                    self.piece(
                        Shape::Gable,
                        vec3(x, tall, z),
                        vec3(bay + 0.16, 1.86, d + 0.55),
                        p.tile,
                        SEAM,
                        FAR,
                    );
                    self.block(
                        vec3(x, tall + 1.54, z),
                        vec3(bay * 0.51, 1.42, d * 0.23),
                        STEEL,
                        GLASS,
                        BLOCK,
                    );
                    let gate = vec3(x, 0.05, z - d * 0.5 - 0.13);
                    self.block(gate, vec3(3.84, 3.97, 0.35), p.accent, ROLLER, BLOCK);
                    self.block(
                        gate + vec3(0., 3.98, -0.7),
                        vec3(4.47, 0.21, 1.64),
                        CHARCOAL,
                        METAL,
                        STREET,
                    );
                }
                if lot.stage >= 2 {
                    self.stack(-edge.x + 1.29, edge.y - 2.3, h + 4.7);
                }
                for i in 0..3 {
                    self.block(
                        vec3(-edge.x + 4.1 + i as f32 * 2.59, 0., -edge.y + 2.65),
                        vec3(2.3, 1.48, 2.7),
                        color(0x957554),
                        CONTAINER,
                        STREET,
                    );
                }
                self.car(edge.x - 4., -edge.y + 3., 417);
            }
        }
    }
}
