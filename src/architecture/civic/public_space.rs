use super::*;

impl Kit<'_> {
    pub(super) fn transit(&mut self, kind: Service) {
        // A stop is saved at its boarding point. Both modern and legacy
        // parcels have the same 1.6 m strip behind the public footway.
        self.parcel.pos += self.parcel.along().perp() * (2.56 - self.parcel.size.y * 0.5);
        self.elevation = (self.curb + 0.09).max(self.elevation);
        let bus = kind == Service::Bus;
        let w = if bus { 4.26 } else { 7.56 };
        let paint = if bus { TEAL } else { NAVY };
        let top = 2.38;
        self.block(
            vec3(0., -1.2, 0.),
            vec3(w, 1.2, 1.48),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        self.block(
            vec3(0., -0.24, 0.64),
            vec3(w, top + 0.24, 0.12),
            color(0x476275),
            GLASS,
            DISTRICT,
        );
        self.piece(
            if bus { Shape::Box } else { Shape::Gable },
            vec3(0., top, 0.),
            vec3(w + 0.22, if bus { 0.21 } else { 0.46 }, 1.58),
            paint,
            METAL,
            DISTRICT,
        );
        self.block(
            vec3(0., top - 0.11, -0.69),
            vec3(w + 0.12, 0.11, 0.14),
            WHITE,
            METAL,
            STREET,
        );
        self.block(
            vec3(0., top - 0.07, -0.39),
            vec3(w * 0.71, 0.07, 0.16),
            WHITE,
            LIGHT,
            STREET,
        );
        let sign = if bus { 2.83 } else { 3.07 };
        for side in [-1., 1.] {
            let x = side * (w * 0.5 - 0.069);
            self.block(
                vec3(x, 0., 0.11),
                vec3(0.10, top, 1.14),
                DARK_GLASS,
                GLASS,
                BLOCK,
            );
            let post = if side < 0. { sign + 0.12 } else { top };
            self.block(
                vec3(x, 0., -0.46),
                vec3(0.125, post, 0.118),
                SLATE,
                METAL,
                BLOCK,
            );
        }
        if bus {
            self.sign(vec3(-1.49, sign, -0.49), vec3(1.74, 0.78, 0.16), paint, 20);
            self.bench(vec3(0.41, 0., 0.19), 2.79);
            // Timetable case with a route stripe and horizontal departure rows.
            self.block(
                vec3(-1.47, 0.83, 0.54),
                vec3(0.81, 1.13, 0.095),
                STONE,
                METAL,
                STREET,
            );
            self.block(
                vec3(-1.47, 1.75, 0.47),
                vec3(0.77, 0.17, 0.067),
                paint,
                METAL,
                CLOSE,
            );
            for i in 0..4 {
                self.block(
                    vec3(-1.47, 1.03 + 0.17 * i as f32, 0.48),
                    vec3(0.58, 0.038, 0.051),
                    NAVY,
                    PLASTER,
                    CLOSE,
                );
            }
        } else {
            self.sign(vec3(-3.18, sign, -0.49), vec3(1.28, 1.09, 0.16), paint, 21);
            // The landing opens on the right, with solid guards around the
            // stair shaft. Keep its opening clear of the front handrail.
            self.block(
                vec3(-0.85, 0., -0.025),
                vec3(5.36, 0.064, 1.19),
                CHARCOAL,
                PLASTER,
                BLOCK,
            );
            self.block(
                vec3(-1.75, 0., -0.62),
                vec3(3.6, 0.86, 0.16),
                paint,
                METAL,
                BLOCK,
            );
            for x in [-3.38, -1.85, -0.32] {
                self.block(
                    vec3(x, 0.86, -0.62),
                    vec3(0.09, 0.27, 0.09),
                    STEEL,
                    METAL,
                    STREET,
                );
            }
            self.block(
                vec3(1.21, 0., -0.62),
                vec3(0.09, 1.13, 0.09),
                STEEL,
                METAL,
                STREET,
            );
            self.block(
                vec3(-1.12, 1.13, -0.62),
                vec3(4.86, 0.095, 0.1),
                STEEL,
                METAL,
                STREET,
            );
            for i in 0..4 {
                self.block(
                    vec3(0.06 + 0.36 * i as f32, 0.064, -0.012),
                    vec3(0.36, 0.073 * (1 + i) as f32, 1.09),
                    STONE,
                    PAVEMENT,
                    STREET,
                );
            }
            self.block(
                vec3(2.16, 0., -0.012),
                vec3(1.68, 0.356, 1.09),
                STONE,
                PAVEMENT,
                STREET,
            );
            self.block(
                vec3(2.16, 0., -0.63),
                vec3(1.68, 0.177, 0.2),
                STONE,
                PAVEMENT,
                STREET,
            );
            // A line diagram, kept behind the rail and clear of the stair.
            let map = vec3(-1.26, 1.28, 0.55);
            self.block(map, vec3(3.93, 0.67, 0.11), WHITE, METAL, STREET);
            for (h, color) in [(0.21, TEAL), (0.46, GOLD)] {
                self.block(
                    map + vec3(0., h, -0.063),
                    vec3(3.47, 0.073, 0.032),
                    color,
                    PLASTER,
                    CLOSE,
                );
            }
            for i in -2..=2 {
                self.block(
                    map + vec3(i as f32 * 0.81, 0.16, -0.086),
                    vec3(0.072, 0.38, 0.034),
                    NAVY,
                    PLASTER,
                    CLOSE,
                );
            }
        }
    }
}
