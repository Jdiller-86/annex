//! Open bleachers and the covered stand share one graded pitch.
use super::*;
use Service::Stadium;

impl Kit<'_> {
    fn grandstand(&mut self, side: f32) {
        self.block(
            vec3(0., 0., side * 26.),
            vec3(64., 12., 10.),
            STONE,
            if side < 0. { LOBBY } else { PUBLIC },
            FAR,
        );
        if side < 0. {
            self.walk(0., 5., -31.);
            self.block(
                vec3(0., 3.44, -31.88),
                vec3(10.42, 0.56, 2.06),
                NAVY,
                METAL,
                BLOCK,
            );
            self.nameplate(vec3(0., 3.77, -32.9), 9.6, NAVY, Stadium);
        }
        // Cantilever the rake of the roof towards the pitch. Keep the
        // lowest rows uncovered and frame the press box between the tiers.
        let roof = vec3(0., 12., side * 24.9);
        self.piece(
            Shape::ShedRoof,
            roof,
            vec3(65.6, 2.24, 13.6),
            color(0xdddacc),
            SEAM,
            DISTRICT,
        );
        if side < 0. {
            self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::PI;
        }
        self.block(
            vec3(0., 11.83, side * 31.34),
            vec3(65.5, 0.49, 0.94),
            NAVY,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(0., 12., side * 18.11),
            vec3(65.55, 0.39, 0.21),
            TEAL,
            METAL,
            BLOCK,
        );
        for n in -4..=4 {
            let x = n as f32 * 7.86;
            // Leave the arrival canopy and its sign free.
            let base = if n == 0 && side < 0. { 4.14 } else { 0. };
            self.block(
                vec3(x, base, side * 31.43),
                vec3(0.55, 12.38 - base, 0.92),
                TEAL,
                METAL,
                BLOCK,
            );
            self.block(
                vec3(x, 11.53, side * 24.9),
                vec3(0.32, 0.48, 13.66),
                STEEL,
                METAL,
                STREET,
            );
            self.block(
                vec3(x, 13.84, side * 18.11),
                vec3(0.43, 0.85, 0.47),
                WHITE,
                METAL,
                BLOCK,
            );
        }
        self.block(
            vec3(0., 14.55, side * 18.12),
            vec3(63.33, 0.26, 0.3),
            STEEL,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(0., 9.16, side * 20.98),
            vec3(48., 2.09, 0.42),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.block(
            vec3(0., 8.85, side * 20.84),
            vec3(49., 0.33, 0.69),
            TEAL,
            METAL,
            BLOCK,
        );

        // The end terraces carry scoreboards. The outer wings have a
        // lower cornice than the grandstands on the two long sides.
        self.block(
            vec3(side * 32., 0., 0.),
            vec3(9., 9., 41.),
            SLATE,
            PUBLIC,
            DISTRICT,
        );
        self.block(
            vec3(side * 32., 9., 0.),
            vec3(9.65, 0.54, 41.34),
            NAVY,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(side * 31., 9.53, 0.),
            vec3(1.46, 5.84, 13.),
            SLATE,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(side * 30.24, 10.34, 0.),
            vec3(0.19, 4.49, 12.27),
            DARK_GLASS,
            MATCH_CLOCK,
            BLOCK,
        );
        for n in -2..=2 {
            self.block(
                vec3(side * 36.69, 0., n as f32 * 9.64),
                vec3(0.48, 9.33, 0.61),
                TEAL,
                METAL,
                BLOCK,
            );
        }
        for row in 0..6 {
            let height = 0.81 + row as f32 * 0.88;
            let z = side * (16.51 + row as f32 * 0.81);
            self.block(
                vec3(0., 0., z),
                vec3(52., height, 0.83),
                if row % 3 == 0 { TEAL } else { NAVY },
                SEATS,
                BLOCK,
            );
        }
    }

    fn bleachers(&mut self, side: f32) {
        // A small open, stepped timber stand with handrails at the back.
        self.block(
            vec3(0., 0., side * 16.6),
            vec3(24., 0.55, 4.1),
            STONE,
            PLASTER,
            DISTRICT,
        );
        for n in 0..4 {
            let h = 0.37 + n as f32 * 0.47;
            let z = side * (15.14 + n as f32 * 0.94);
            self.block(vec3(0., 0.55, z), vec3(23.86, h, 0.934), NAVY, SEATS, BLOCK);
        }
        for x in [-11.76, -5.88, 0., 5.88, 11.76] {
            self.block(
                vec3(x, 0.55, side * 18.36),
                vec3(0.128, 2.72, 0.128),
                STEEL,
                METAL,
                STREET,
            );
        }
        self.block(
            vec3(0., 3.23, side * 18.36),
            vec3(23.7, 0.124, 0.14),
            WHITE,
            METAL,
            STREET,
        );
        for x in [-17.16, 17.16] {
            self.tree(x, side * 18.6, 7.55, if x < 0. { 272 } else { 416 });
        }
    }

    pub(super) fn arena(&mut self, stadium: bool) {
        let scale = if stadium { 1. } else { 0.83 };
        let w = 53. * scale;
        let d = 32. * scale;
        // Keep its markings on the draped turf even on a hillside.
        self.block(Vec3::ZERO, vec3(w, 0.12, d), color(0x4c883e), PITCH, FAR);
        for sign in [-1., 1.] {
            let x = sign * (w * 0.5 - 0.6);
            for z in [-3.4, 3.4] {
                self.block(vec3(x, 0., z), vec3(0.18, 2.45, 0.18), WHITE, METAL, BLOCK);
            }
            self.block(vec3(x, 2.44, 0.), vec3(0.18, 0.18, 7.), WHITE, METAL, BLOCK);
            if stadium {
                self.grandstand(sign);
            } else {
                self.bleachers(sign);
            }
            for sx in [-1., 1.] {
                let pos = vec3(sx * (w * 0.5 - 2.), 0., sign * (d * 0.5 + 2.));
                self.tube(pos, 0.48, 18., STEEL, METAL, BLOCK);
                self.block(
                    pos + Vec3::Y * 18.,
                    vec3(3., 1.7, 0.35),
                    SLATE,
                    FLOODLIGHTS,
                    BLOCK,
                );
                if sign > 0. {
                    self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::PI;
                }
            }
        }
    }
}
