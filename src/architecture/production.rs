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
        self.tube(p, w, h, STONE, METAL, DISTRICT);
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
                METAL,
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
            self.block(q, vec3(6.06, 2.45, 2.4), tint, SEAM, BLOCK);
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
        let count = ((e.x * 2. - 3.) / 2.2) as usize;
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
