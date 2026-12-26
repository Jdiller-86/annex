use super::*;

impl Kit<'_> {
    pub(super) fn water(&mut self) {
        let blue = color(0x2d779f);
        // A central riser supports the reservoir even beyond the trestle
        // detail range. Individual shoes replace the extra circular slab.
        self.tube(Vec3::ZERO, 2.18, 15.23, STEEL, METAL, FAR);
        for side in [-1., 1.] {
            for z in [-3.56, 3.56] {
                let p = vec3(side * 3.56, 0., z);
                self.tube(p, 0.52, 15.23, STEEL, METAL, DISTRICT);
                self.block(p, vec3(1.02, 0.48, 1.02), STONE, PLASTER, STREET);
            }
            for y in [6.79, 13.84] {
                self.block(
                    vec3(0., y, side * 3.56),
                    vec3(7.1, 0.34, 0.25),
                    SLATE,
                    METAL,
                    STREET,
                );
                self.block(
                    vec3(side * 3.56, y, 0.),
                    vec3(0.25, 0.34, 7.1),
                    SLATE,
                    METAL,
                    STREET,
                );
            }
        }
        self.tube(Vec3::Y * 15.21, 12., 6.68, color(0xc3d6da), TANK, FAR);
        self.tube(Vec3::Y * 16.16, 12.16, 1.78, blue, PLASTER, FAR);
        self.tube(Vec3::Y * 21.89, 12.41, 0.42, blue, METAL, FAR);
        self.tube(Vec3::Y * 22.31, 8.42, 0.34, WHITE, METAL, BLOCK);
        self.tube(Vec3::Y * 15.06, 12.22, 0.27, SLATE, METAL, BLOCK);
        let pump = vec3(-5.96, 0., 0.);
        self.block(pump, vec3(3.35, 3.37, 4.16), blue, FACTORY, BLOCK);
        self.piece(
            Shape::Gable,
            pump + Vec3::Y * 3.37,
            vec3(3.79, 0.72, 4.57),
            SLATE,
            SEAM,
            BLOCK,
        );
        self.shutter(pump - Vec3::Z * 2.14, 2.29, 2.52, STONE);
        self.walk(pump.x, 3.41, -2.08);
        self.block(
            vec3(-2.38, 1.28, 0.),
            vec3(4.03, 0.51, 0.51),
            blue,
            METAL,
            STREET,
        );
        self.block(
            vec3(-2.38, 0., 0.),
            vec3(0.36, 1.28, 0.48),
            STONE,
            PLASTER,
            STREET,
        );
    }

    pub(super) fn power(&mut self) {
        // Three rooftop fan housings distinguish the turbine hall from the
        // workshops nearby. The grilles disappear at street distance.
        let wall = color(0x98644d).lerp(color(0xb48162), self.r(105));
        self.block(vec3(-3., 0., 1.), vec3(17., 9.3, 21.), wall, FACTORY, FAR);
        self.block(
            vec3(-3., 9.3, 1.),
            vec3(17.53, 0.45, 21.53),
            SLATE,
            METAL,
            DISTRICT,
        );
        for z in [-5.74, 1., 7.74] {
            let p = vec3(-3., 9.75, z);
            self.tube(p, 5.94, 0.79, STEEL, METAL, BLOCK);
            self.tube(
                p + Vec3::Y * 0.79,
                5.33,
                0.09,
                CHARCOAL * 0.51,
                METAL,
                STREET,
            );
            for i in 0..3 {
                self.block(
                    p + Vec3::Y * 0.88,
                    vec3(5.28, 0.06, 0.12),
                    STEEL,
                    METAL,
                    STREET,
                );
                self.parts.last_mut().unwrap().data.origin[3] +=
                    i as f32 * std::f32::consts::FRAC_PI_3;
            }
            self.tube(p + Vec3::Y * 0.88, 1.24, 0.28, STEEL, METAL, STREET);
        }
        for (x, z, h) in [(9., 9.81, 32.), (13., 6.1, 29.)] {
            self.stack(x, z, h);
            self.tube(vec3(x, 0., z), 2.85, 4.5, SLATE, TANK, BLOCK);
            self.block(
                vec3((x + 5.5) * 0.5, 2.74, z),
                vec3(x - 5.38, 1.38, 1.69),
                GOLD,
                METAL,
                BLOCK,
            );
        }
        for j in 0..3 {
            let z = -9. + 5. * j as f32;
            self.tank(10., z, 4.1, 6.9);
            self.block(
                vec3(6.99, 4.05, z),
                vec3(3.11, 0.49, 0.53),
                STEEL,
                METAL,
                STREET,
            );
        }
        for j in 0..4 {
            let z = -7.65 + 4.93 * j as f32;
            self.block(
                vec3(-13.62, 0., z),
                vec3(2.31, 3.58, 3.49),
                STEEL,
                SEAM,
                BLOCK,
            );
            for x in [-14.17, -13.07] {
                self.block(
                    vec3(x, 3.58, z),
                    vec3(0.28, 0.84, 0.29),
                    CHARCOAL,
                    METAL,
                    CLOSE,
                );
            }
        }
        self.block(
            vec3(-3., 4.43, -9.65),
            vec3(17.13, 0.91, 0.44),
            GOLD,
            METAL,
            BLOCK,
        );
        self.sign(vec3(-3., 4.34, -9.92), vec3(8.05, 1.15, 0.2), SLATE, 26);
        self.shutter(vec3(-3., 0., -9.56), 5.3, 4.01, STEEL);
        self.block(
            vec3(-8.75, 0., -9.53),
            vec3(1.48, 2.59, 0.21),
            NAVY,
            DOOR,
            STREET,
        );
    }

    pub(super) fn recycling(&mut self) {
        // Paired roof spans and colour-sorted roll-off skips. Leave a
        // truck-length apron in front of the receiving doors.
        let green = color(0x367767);
        self.block(
            vec3(-4.46, 0., 3.78),
            vec3(18.56, 7.34, 16.42),
            green,
            FACTORY,
            FAR,
        );
        for x in [-9.1, 0.18] {
            self.front_gable(
                vec3(x, 7.34, 3.78),
                vec3(9.28, 1.96, 17.08),
                color(0x80a79a),
                SEAM,
                BLOCK,
            );
            self.shutter(vec3(x, 0., -4.5), 5.36, 4.61, STONE);
            for side in [-1., 1.] {
                let edge = x + 3.23 * side;
                self.block(
                    vec3(edge, 0., -8.91),
                    vec3(0.13, 0.015, 7.13),
                    GOLD,
                    PLASTER,
                    STREET,
                );
                self.block(
                    vec3(edge, 0., -5.04),
                    vec3(0.24, 0.93, 0.24),
                    GOLD,
                    METAL,
                    STREET,
                );
            }
        }
        self.block(
            vec3(-4.46, 5.02, -5.34),
            vec3(18.9, 0.39, 2.04),
            WHITE,
            METAL,
            BLOCK,
        );
        self.sign(vec3(-4.46, 4.95, -6.43), vec3(8.52, 1.07, 0.23), green, 27);
        for (j, paint) in [NAVY, GOLD, green, color(0x96604b)].into_iter().enumerate() {
            let at = vec3(10.22, 0., -8.51 + j as f32 * 6.09);
            self.block(at, vec3(7.03, 1.64, 3.19), paint, CONTAINER, BLOCK);
            let rim = at + Vec3::Y * 1.64;
            self.block(
                rim,
                vec3(6.82, 0.05, 2.96),
                CHARCOAL * 0.73,
                PLASTER,
                STREET,
            );
            for side in [-1., 1.] {
                self.block(
                    rim + Vec3::Z * (1.56 * side),
                    vec3(7.16, 0.48, 0.16),
                    paint,
                    METAL,
                    CLOSE,
                );
                self.block(
                    rim + Vec3::X * (3.49 * side),
                    vec3(0.18, 0.48, 2.96),
                    paint,
                    METAL,
                    CLOSE,
                );
            }
            for i in 0..3 {
                let h = self.r(43 + j as u32 * 3 + i);
                if h > 0.31 {
                    self.block(
                        rim + vec3(-2.03 + i as f32 * 2.03, 0.05, 0.),
                        vec3(1.84, 0.23 + 0.73 * h, 2.51),
                        STONE.lerp(color(0xb48c5d), h),
                        TIMBER,
                        CLOSE,
                    );
                }
            }
        }
    }
}
