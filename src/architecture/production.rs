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
        let yard = color(0x757572).lerp(color(0xa29c8e), self.r(73));
        self.pad(yard, PAVEMENT);
        if self.r(74) > 0.38 {
            self.block(
                vec3(0., 0., e.y - 0.16),
                vec3(2. * e.x - 0.56, 1.15, 0.21),
                yard * 0.86,
                PLASTER,
                STREET,
            );
        }
        if lot.variant() != 0 {
            self.production_site(p, lot);
            return;
        }
        self.block(vec3(x, 0., z), vec3(w, h, d), p.wall, FACTORY, FAR);
        self.block(
            vec3(x, 0., z),
            vec3(w + 0.19, 0.78, d + 0.18),
            CHARCOAL,
            PLASTER,
            STREET,
        );
        let strips = 1 + (self.r(80) * 3.) as u32;
        if self.r(43) > 0.26 {
            for j in 0..strips {
                let step = d / strips as f32;
                let center = front + step * (0.5 + j as f32);
                let rise = 1.5 + 0.5 * self.r(62);
                self.piece(
                    Shape::Gable,
                    vec3(x, h, center),
                    vec3(w + 0.41, rise, step + 0.18),
                    p.tile.lerp(STEEL, 0.48),
                    SEAM,
                    FAR,
                );
                self.monitor(vec3(x, h + rise, center), w * 0.83, step * 0.22);
            }
        } else {
            self.rooftop(x, h, z, w, d);
        }
        // Mount the lettering above the dock canopies. A projecting fascia
        // keeps the sign legible on the single-storey workshops too.
        self.block(
            vec3(x, 4.65, front - 0.16),
            vec3(w + 0.13, 1.18, 0.39),
            p.wall * 0.72,
            METAL,
            BLOCK,
        );
        self.sign(
            vec3(x, 4.73, front - 0.44),
            vec3(w * 0.62, 1.01, 0.22),
            p.accent,
            28,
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
                    door + vec3(dx, -0.12, -0.74),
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
            let size = size.min(0.35 * d - 0.33);
            self.tank(xx, z + 0.13 * d, size, h * 1.33);
            self.tank(xx, z - 0.22 * d, size, h * 1.27);
        }
        let steel_color = [0xa5422b, 0x456573, 0x4b6257, 0x9c835a];
        let apron = e.y + front;
        // Turn boxes lengthwise when the side yard cannot accommodate a
        // full container without blocking the outer loading door.
        let narrow = e.x - (x + w * 0.5) < 7.68;
        let stacks = if !narrow && apron >= 7.2 { 3. } else { 2. };
        for i in 0..1 + (self.r(30) * stacks) as usize {
            let tint = color(steel_color[(self.seed as usize + i) % 4]);
            let y = 2.45 * (i % 2) as f32;
            if narrow {
                let q = vec3(e.x - 2.34, y, -e.y + 3.72);
                self.block(q, vec3(2.4, 2.45, 6.06), tint, CONTAINER, BLOCK);
                self.block(
                    q + vec3(0., 0.14, -2.98),
                    vec3(2.1, 2.2, 0.14),
                    CHARCOAL,
                    METAL,
                    CLOSE,
                );
            } else {
                let q = vec3(e.x - 4.3, y, -e.y + 2. + (i / 2) as f32 * 2.64);
                self.block(q, vec3(6.06, 2.45, 2.4), tint, CONTAINER, BLOCK);
                self.block(
                    q + vec3(2.98, 0.14, 0.),
                    vec3(0.14, 2.2, 2.1),
                    CHARCOAL,
                    METAL,
                    CLOSE,
                );
            }
        }
        if apron > 6.82 && self.r(41) < 0.7 {
            self.car(vec3(-e.x + 2.8, 0., -e.y + 2.94), 256);
        }
    }
}

impl Kit<'_> {
    /// A glazed ridge light with a folded metal cap. Sink the glazing into
    /// the slopes so the monitor stays seated for different roof pitches.
    fn monitor(&mut self, ridge: Vec3, width: f32, depth: f32) {
        self.block(
            ridge - Vec3::Y * 0.72,
            vec3(width, 1.52, depth),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.block(
            ridge + Vec3::Y * 0.76,
            vec3(width + 0.34, 0.17, depth + 0.37),
            STEEL,
            SEAM,
            BLOCK,
        );
        for t in [-0.25, 0., 0.25] {
            self.block(
                ridge + vec3(t * width, -0.62, 0.),
                vec3(0.115, 1.44, depth + 0.07),
                STEEL,
                METAL,
                CLOSE,
            );
        }
    }

    /// A pair of process towers with connected pipe racks, a maintenance
    /// building and a lower, independently roofed receiving hall.
    fn process_plant(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let h = p.floors as f32 * p.floor_height;
        let width = e.x * 1.10;
        let x = width * 0.5 - e.x + 1.15;
        let z = e.y - 7.45;
        let tall = h * 0.73 + 2.42;
        let brick = p.wall.lerp(COPPER, 0.42);
        self.block(vec3(x, 0., z), vec3(width, tall, 12.), brick, FACTORY, FAR);
        self.piece(
            Shape::Gable,
            vec3(x, tall, z),
            vec3(width + 0.64, 2.72, 12.55),
            p.tile,
            SEAM,
            FAR,
        );
        self.monitor(vec3(x, tall + 2.72, z), width * 0.75, 2.32);
        // Masonry piers, concrete sill and a service door articulate the
        // yard facade opposite the receiving dock.
        self.block(
            vec3(x, 0., z),
            vec3(width + 0.26, 0.91, 12.29),
            brick * 0.69,
            PLASTER,
            BLOCK,
        );
        for dir in [-1., 1.] {
            for end in [-1., 1.] {
                let at = vec3(x + dir * (width * 0.5 - 0.18), 0., z + end * 5.89);
                self.block(
                    at,
                    vec3(0.49, tall + 0.12, 0.57),
                    brick * 0.78,
                    PLASTER,
                    BLOCK,
                );
            }
        }
        self.block(
            vec3(x, tall - 0.24, z),
            vec3(width + 0.45, 0.36, 12.44),
            STEEL,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(x, 0., z + 6.12),
            vec3(1.68, 2.69, 0.29),
            p.tile,
            ROLLER,
            STREET,
        );
        self.block(
            vec3(x, 2.65, z + 6.43),
            vec3(2.46, 0.18, 1.06),
            STEEL,
            METAL,
            STREET,
        );
        if lot.stage > 1 {
            self.block(
                vec3(x, tall * 0.5 - 0.19, z + 6.),
                vec3(width, 0.33, 0.38),
                STONE,
                PLASTER,
                STREET,
            );
        }
        let depth = (self.parcel.size.y - 16.).min(9.);
        let hall = vec3(x - 0.4, 0., z - 6.9 - depth * 0.5);
        let face = hall - Vec3::Z * (depth * 0.5);
        let hw = width * 0.87;
        self.block(hall, vec3(hw, 5.31, depth), p.wall, SHED, FAR);
        self.rooftop(hall.x, 5.31, hall.z, hw, depth);
        self.block(
            face + vec3(0., 4.63, -0.13),
            vec3(hw + 0.23, 0.60, 0.36),
            p.accent,
            METAL,
            DISTRICT,
        );
        self.sign(
            face + vec3(0., 4.36, -0.41),
            vec3(hw * 0.66, 0.90, 0.28),
            p.accent,
            25,
        );
        for side in [-1., 1.] {
            let door = face + vec3(side * hw * 0.24, 0.02, -0.04);
            self.block(door, vec3(3.84, 4.1, 0.28), CHARCOAL, PLASTER, BLOCK);
            self.block(
                door - Vec3::Z * 0.13,
                vec3(3.52, 3.86, 0.22),
                STONE,
                ROLLER,
                BLOCK,
            );
        }
        let width = (e.x - (x + width * 0.5) - 1.94).min(5.4);
        let cx = e.x - width * 0.5 - 1.42;
        let stripe = color(0xd4a13a);
        let height = h + 3.61 + self.r(191) * 3.7;
        for i in 0..2 {
            let z = e.y - 4.84 - 7. * i as f32;
            let cap = height * (1. - 0.33 * i as f32);
            let d = width * (0.67 + i as f32 * 0.29);
            self.tank(cx, z, d, cap);
            self.tube(vec3(cx, cap, z), d * 0.64, 1.25, STEEL, TANK, DISTRICT);
            for f in [0.33, 0.67, 0.96] {
                let pt = vec3(cx, f * cap, z);
                self.tube(pt, d + 0.73, 0.18, CHARCOAL, METAL, BLOCK);
                self.tube(pt + Vec3::Y * 0.17, d + 0.16, 0.43, stripe, PLASTER, BLOCK);
                for s in [-1., 1.] {
                    self.block(
                        pt + vec3(s * (d * 0.5 + 0.19), 0.13, 0.),
                        vec3(0.093, 0.92, 0.10),
                        CHARCOAL,
                        METAL,
                        STREET,
                    );
                }
            }
            self.tube(
                vec3(cx, cap + 1.24, z),
                d * 0.32,
                2.16,
                STEEL,
                METAL,
                DISTRICT,
            );
            self.tube(
                vec3(cx, cap + 3.39, z),
                d * 0.36,
                0.14,
                CHARCOAL,
                METAL,
                BLOCK,
            );
        }
        let line = e.x - width - 1.12;
        let pipe_height = height * 0.83;
        self.block(
            vec3(line, pipe_height, e.y - 4.84),
            vec3(2.48, 0.25, 2.14),
            CHARCOAL,
            METAL,
            BLOCK,
        );
        for j in 0..3 {
            let x = line - 0.50 + j as f32 * 0.50;
            let pt = vec3(x, 0., e.y - 4.84);
            let metal = if j == 1 { stripe } else { STEEL };
            self.tube(pt, 0.28, pipe_height + 0.46, metal, METAL, BLOCK);
            let beam = vec3(
                (cx + x) * 0.5,
                pipe_height + 0.28 + (j as f32 - 1.) * 0.26,
                pt.z,
            );
            self.block(
                beam,
                vec3((cx - x).abs() + 0.20, 0.28, 0.29),
                metal,
                METAL,
                STREET,
            );
        }
        let deck = vec3(cx, 0., e.y - 18.1);
        self.block(deck, vec3(width + 1., 4.16, 4.8), p.wall, OFFICE, DISTRICT);
        self.block(
            deck + Vec3::Y * 4.14,
            vec3(width + 1.44, 0.34, 5.3),
            p.accent,
            METAL,
            DISTRICT,
        );
        if lot.wealth > 1 && self.parcel.size.y >= 26.25 {
            self.car(vec3(cx, 0., -e.y + 2.79), 412);
        }
    }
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
                    vec3(0., 0., z),
                    vec3(width + 0.2, 0.82, d + 0.19),
                    STEEL * 0.74,
                    PLASTER,
                    BLOCK,
                );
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
                self.sign(
                    vec3(-width * 0.33, 3.63, front - 2.76),
                    vec3(width * 0.29, 0.85, 0.26),
                    p.accent,
                    23,
                );
                self.block(
                    vec3(-width * 0.33, 0., front - 2.65),
                    vec3(1.68, 2.75, 0.29),
                    p.accent,
                    DOOR,
                    STREET,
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
                    self.block(
                        pos + vec3(0., 3.83, -0.45),
                        vec3(4.04, 0.18, 1.32),
                        CHARCOAL,
                        METAL,
                        STREET,
                    );
                    self.block(
                        pos + vec3(0., 3.76, -0.87),
                        vec3(1.84, 0.075, 0.19),
                        WHITE,
                        LIGHT,
                        CLOSE,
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
                let apron = front + edge.y;
                let length = (apron - 0.96).min(6.8);
                let trailer = vec3(width * 0.174, 0.74, front - 0.49 - length * 0.5);
                self.block(trailer, vec3(2.53, 2.58, length), WHITE, CONTAINER, BLOCK);
                self.block(
                    trailer + vec3(0., -0.24, 0.),
                    vec3(2.24, 0.27, length - 0.32),
                    CHARCOAL,
                    PLASTER,
                    BLOCK,
                );
                for side in [-1., 1.] {
                    self.block(
                        trailer + vec3(0., -0.74, side * length * 0.32),
                        vec3(2.32, 0.64, 0.64),
                        CHARCOAL * 0.46,
                        PLASTER,
                        BLOCK,
                    );
                    self.block(
                        trailer + vec3(side * 0.82, 0.16, -0.5 * length),
                        vec3(0.44, 0.13, 0.075),
                        color(0xba4931),
                        METAL,
                        CLOSE,
                    );
                }
                if apron > 8.42 {
                    self.car(vec3(-width * 0.412, 0., -edge.y + 2.85), 682);
                }
            }
            2 => {
                // Storage silos, overhead transfer gallery and a tall process core.
                let left = -edge.x + 4.5;
                let diameter = (edge.x - 0.5).min(11.3) * 0.45;
                let right = edge.x - 1.5 - diameter * 0.5;
                let axis = edge.y - 1.77 - diameter;
                let tower = vec3(left, 0., axis);
                let height = h + 6.5;
                self.block(tower, vec3(6.3, height, 8.6), p.wall, FACTORY, FAR);
                self.rooftop(left, height, tower.z, 6.3, 8.6);
                for i in 0..3 {
                    let dx = left + 3.22 + i as f32 * 0.47;
                    self.tube(
                        vec3(dx, 0., tower.z),
                        0.33,
                        height * 0.83,
                        STEEL,
                        METAL,
                        STREET,
                    );
                }
                let transfer = height * 0.81;
                for col in 0..2 {
                    let x = right - (diameter + 0.61) * col as f32;
                    let tank_h = h * (0.61 + 0.15 * col as f32) + 4.;
                    self.block(
                        vec3(x, transfer, axis),
                        vec3(0.92, 0.66, diameter + 1.8),
                        STEEL,
                        METAL,
                        DISTRICT,
                    );
                    for row in [-0.5, 0.5] {
                        let z = axis + (diameter + 0.74) * row;
                        self.tank(x, z, diameter, tank_h);
                        self.tube(
                            vec3(x, tank_h, z),
                            0.61,
                            transfer - tank_h + 0.19,
                            STEEL,
                            METAL,
                            DISTRICT,
                        );
                        self.tube(
                            vec3(x, tank_h * 0.64, z),
                            diameter + 0.08,
                            0.73,
                            p.accent,
                            METAL,
                            BLOCK,
                        );
                    }
                }
                let gallery = vec3((left + right) * 0.5, transfer, axis);
                self.block(
                    gallery,
                    vec3(right - left + 1.21, 1.44, 1.52),
                    STEEL,
                    METAL,
                    FAR,
                );
                self.block(
                    gallery + Vec3::Y * 1.33,
                    vec3(right - left + 1.34, 0.18, 1.6),
                    color(0xc48b26),
                    PLASTER,
                    BLOCK,
                );
                let office = vec3(0., 0., -edge.y + 5.3);
                self.block(office, vec3(w, 4.6, 6.1), p.wall, OFFICE, FAR);
                self.rooftop(0., 4.6, office.z, w, 6.1);
                self.block(
                    office - Vec3::Z * 3.12,
                    vec3(3.45, 3.05, 0.36),
                    DARK_GLASS,
                    GLASS,
                    STREET,
                );
                self.sign(
                    office + vec3(0., 3.29, -3.19),
                    vec3(w * 0.52, 1.12, 0.29),
                    p.accent,
                    22,
                );
            }
            4 => self.process_plant(p, lot),
            _ => {
                // Street-facing gables, a raised glazed monitor and a loading
                // bay per shed. Alternate the cladding across the roofline.
                let width = self.parcel.size.x - 3.8;
                let bays = 2 + (self.r(21) * 2.) as usize;
                let bay = width / bays as f32;
                let mut apron = f32::MAX;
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
                    self.front_gable(
                        vec3(x, tall, z),
                        vec3(bay + 0.16, 1.86, d + 0.55),
                        p.tile,
                        SEAM,
                        FAR,
                    );
                    let ridge = vec3(x, tall + 1.37, z);
                    let glass = vec3(bay * 0.23, 1.49, d * 0.7);
                    self.block(ridge, glass, DARK_GLASS, GLASS, BLOCK);
                    self.block(
                        ridge + Vec3::Y * 1.44,
                        vec3(glass.x + 0.33, 0.19, glass.z + 0.34),
                        STEEL,
                        SEAM,
                        BLOCK,
                    );
                    let gate = vec3(x, 0.05, z - d * 0.5 - 0.13);
                    apron = apron.min(gate.z + edge.y);
                    for side in [-1., 1.] {
                        let pier = gate + Vec3::X * (side * (bay * 0.5 - 0.23));
                        self.block(pier, vec3(0.34, tall, 0.42), p.wall * 0.73, PLASTER, STREET);
                    }
                    self.block(
                        gate + Vec3::Y * (tall - 0.22),
                        vec3(bay, 0.28, 0.49),
                        STEEL,
                        METAL,
                        BLOCK,
                    );
                    self.block(gate, vec3(3.84, 3.97, 0.35), p.accent, ROLLER, BLOCK);
                    self.block(
                        gate + vec3(0., 3.98, -0.7),
                        vec3(4.47, 0.21, 1.64),
                        CHARCOAL,
                        METAL,
                        STREET,
                    );
                    if k == 0 {
                        self.sign(
                            gate + vec3(0., tall + 0.06, -0.23),
                            vec3(bay * 0.57, 0.76, 0.19),
                            p.accent,
                            24,
                        );
                    }
                }
                if lot.stage >= 2 {
                    self.stack(-edge.x + 0.93, edge.y - 2.3, h + 4.7);
                }
                let crates = 1 + (3. * self.r(88)) as u32;
                for i in 0..crates {
                    let q = vec3(-edge.x + 3.65 + i as f32 * 2.52, 0., -edge.y + 2.07);
                    self.block(
                        q,
                        vec3(2.18, 1.14 + self.r(95 + i), 2.38),
                        color(0x957554).lerp(color(0xc6ad7a), self.r(92 + i)),
                        TIMBER,
                        STREET,
                    );
                }
                if apron > 5.66 {
                    self.car(vec3(edge.x - 4., 0., -edge.y + 2.87), 417);
                }
            }
        }
    }
}
