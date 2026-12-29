use super::*;

impl Kit<'_> {
    fn roof_vent(&mut self, at: Vec3) {
        self.block(at, vec3(1.81, 0.75, 2.49), STEEL, METAL, BLOCK);
        self.tube(at + Vec3::Y * 0.75, 1.35, 0.08, CHARCOAL, METAL, STREET);
    }

    // The glass material supplies automatic doors, transom and handles at
    // this width. Anchor the name to the outer fascia of the canopy.
    fn lobby(&mut self, x: f32, front: f32, span: f32, depth: f32, paint: Vec3, label: usize) {
        self.block(
            vec3(x, 0., front),
            vec3(3.38, 3., 0.28),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.block(
            vec3(x, 3., front - depth * 0.5),
            vec3(span, 0.54, depth + 0.14),
            paint,
            METAL,
            BLOCK,
        );
        let lip = front - depth;
        self.sign(
            vec3(x, 2.84, lip - 0.11),
            vec3(span.min(6.6), 0.86, 0.16),
            paint,
            label,
        );
        for side in [-1., 1.] {
            self.block(
                vec3(x + side * (span * 0.5 - 0.37), 0., lip + 0.32),
                vec3(0.26, 3., 0.26),
                WHITE,
                PLASTER,
                BLOCK,
            );
        }
        self.block(
            vec3(x, 2.93, lip + 0.57),
            vec3(2.56, 0.08, 0.21),
            WHITE,
            LIGHT,
            CLOSE,
        );
    }

    pub(super) fn fire(&mut self) {
        // Single-storey engine hall, lower crew quarters and a taller hose
        // drying tower. The three approach lanes remain unobstructed.
        let brick = color(0x9f4835).lerp(color(0xb55b40), self.r(105));
        self.block(
            vec3(-2.65, 0., 2.1),
            vec3(15.3, 5.54, 15.2),
            brick,
            FACTORY,
            FAR,
        );
        self.piece(
            Shape::Gable,
            vec3(-2.65, 5.54, 2.1),
            vec3(15.78, 1.46, 15.82),
            color(0xa8402f),
            SEAM,
            DISTRICT,
        );
        for x in [-6.47, 0.97] {
            self.block(
                vec3(x, 6.84, 2.1),
                vec3(3.56, 0.46, 1.31),
                SLATE,
                METAL,
                STREET,
            );
            self.block(
                vec3(x, 7.3, 2.1),
                vec3(3.72, 0.14, 1.53),
                STEEL,
                METAL,
                STREET,
            );
        }
        self.block(
            vec3(7.53, 0., 4.85),
            vec3(5.06, 3.75, 9.4),
            WHITE,
            PUBLIC,
            DISTRICT,
        );
        self.block(
            vec3(7.53, 0., -3.05),
            vec3(5.06, 8.69, 6.4),
            brick,
            PLASTER,
            FAR,
        );
        self.block(
            vec3(7.53, 8.69, -3.05),
            vec3(5.56, 0.31, 6.9),
            SLATE,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(7.53, 6.42, -3.05),
            vec3(5.19, 1.58, 6.53),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        for y in [6.32, 7.98] {
            self.block(
                vec3(7.53, y, -3.05),
                vec3(5.34, 0.17, 6.68),
                WHITE,
                PLASTER,
                STREET,
            );
        }
        for x in [7.53 - 1.25, 7.53, 7.53 + 1.25] {
            self.block(
                vec3(x, 6.47, -6.32),
                vec3(0.14, 1.51, 0.16),
                brick,
                PLASTER,
                STREET,
            );
        }
        self.block(
            vec3(7.53, 0., -6.29),
            vec3(1.6, 2.65, 0.19),
            SLATE,
            DOOR,
            BLOCK,
        );
        self.block(
            vec3(7.53, 2.69, -6.87),
            vec3(2.44, 0.19, 1.42),
            WHITE,
            METAL,
            STREET,
        );
        self.block(
            vec3(7.53, 3.78, -3.05),
            vec3(5.15, 1.07, 3.76),
            DARK_GLASS,
            GLASS,
            STREET,
        );
        self.block(
            vec3(-2.65, 4.56, -5.78),
            vec3(15.46, 0.88, 0.76),
            WHITE,
            PLASTER,
            BLOCK,
        );
        self.sign(vec3(-2.65, 4.51, -6.21), vec3(6.58, 0.99, 0.18), RED, 18);
        for x in [-7.65, -2.65, 2.35] {
            self.shutter(vec3(x, 0., -5.56), 4.11, 4.16, RED);
        }
        for x in [-10.15, -5.15, -0.15, 4.85] {
            self.block(
                vec3(x, 0., -5.67),
                vec3(0.46, 4.56, 0.37),
                WHITE,
                PLASTER,
                STREET,
            );
            self.block(
                vec3(x, 0., -8.96),
                vec3(0.12, 0.019, 5.94),
                GOLD,
                PLASTER,
                STREET,
            );
            self.block(
                vec3(x, 3.87, -5.9),
                vec3(0.21, 0.33, 0.14),
                RED,
                LIGHT,
                CLOSE,
            );
        }
        self.planter(9.62, -9.52, 1.72, 4.06);
    }

    pub(super) fn school(&mut self) {
        let brick = COPPER.lerp(color(0xb86347), 0.28 + self.r(105) * 0.6);
        // Broad classroom roof with a narrow, street-facing entrance gable.
        self.block(
            vec3(0., 0., 4.37),
            vec3(19.9, 6.54, 11.74),
            brick,
            BRICK,
            FAR,
        );
        self.piece(
            Shape::Hip,
            vec3(0., 6.54, 4.37),
            vec3(20.68, 2.24, 12.56),
            SLATE,
            SHINGLE,
            FAR,
        );
        self.block(
            vec3(0., 0., -2.4),
            vec3(6.42, 7., 3.7),
            color(0xe6cab0),
            PUBLIC,
            DISTRICT,
        );
        self.front_gable(
            vec3(0., 7., -2.31),
            vec3(6.99, 1.96, 4.65),
            SLATE,
            SEAM,
            DISTRICT,
        );
        self.block(
            vec3(0., 6.34, 4.37),
            vec3(20.24, 0.20, 12.06),
            WHITE,
            PLASTER,
            BLOCK,
        );
        self.block(
            vec3(0., 6.78, -4.33),
            vec3(6.92, 0.22, 0.49),
            GOLD,
            METAL,
            BLOCK,
        );
        self.lobby(0., -4.25, 6.3, 1.95, color(0xab6025), 16);
        self.walk(0., 5.94, -4.24);

        // Glazed exit and a walk to the playground behind the classrooms.
        let back = 4.37 + 11.74 * 0.5;
        let end = self.parcel.size.y * 0.5;
        self.block(
            vec3(0., 0., back + 0.03),
            vec3(3.42, 3.05, 0.21),
            DARK_GLASS,
            GLASS,
            STREET,
        );
        self.block(
            vec3(0., 3.04, back + 0.59),
            vec3(4.12, 0.19, 1.32),
            SLATE,
            METAL,
            BLOCK,
        );
        self.block(
            vec3(0., 0., (back + end) * 0.5),
            vec3(3.96, WALK_HEIGHT, end - back),
            STONE,
            PAVEMENT,
            BLOCK,
        );

        // Painted key and backboard on a small practice court. Leave the
        // school doors and the approach from the footway open.
        let court = vec3(-7.08, 0., -7.05);
        self.block(
            court,
            vec3(6.98, 0.064, 8.76),
            color(0x487e72),
            PLASTER,
            BLOCK,
        );
        self.block(
            court + vec3(0., 0.064, 1.9),
            vec3(2.76, 0.014, 4.32),
            color(0xb96142),
            PLASTER,
            STREET,
        );
        self.block(
            court + vec3(0., 0.064, -0.26),
            vec3(2.84, 0.025, 0.085),
            WHITE,
            PLASTER,
            STREET,
        );
        for side in [-1., 1.] {
            self.block(
                court + vec3(side * 1.38, 0.064, 1.9),
                vec3(0.084, 0.02, 4.32),
                WHITE,
                PLASTER,
                STREET,
            );
            self.block(
                court + vec3(side * 3.19, 0.064, 0.),
                vec3(0.094, 0.011, 8.12),
                WHITE,
                PLASTER,
                STREET,
            );
            self.block(
                court + vec3(0., 0.064, side * 4.08),
                vec3(6.48, 0.024, 0.094),
                WHITE,
                PLASTER,
                STREET,
            );
        }
        self.block(
            court + vec3(0., 0., 4.64),
            vec3(0.13, 3.47, 0.13),
            SLATE,
            METAL,
            STREET,
        );
        self.block(
            court + vec3(0., 3.34, 4.12),
            vec3(0.12, 0.12, 1.12),
            SLATE,
            METAL,
            STREET,
        );
        self.block(
            court + vec3(0., 2.87, 3.51),
            vec3(1.71, 1.02, 0.15),
            WHITE,
            PLASTER,
            STREET,
        );
        self.tube(court + vec3(0., 3.01, 3.22), 0.50, 0.075, RED, METAL, CLOSE);
        self.tree(7.53, -5.69, 7.45, 156);
        self.bench(vec3(6., 0., -7.96), 2.6);
        self.planter(6.91, -10.89, 6.02, 1.05);
    }

    pub(super) fn police(&mut self) {
        // A glazed dispatch room and antenna stand above the station roof.
        // Keep the public lobby between the tower and the two patrol bays.
        let bays = if self.r(418) < 0.5 { 1. } else { -1. };
        let (wall, finish, roof, rise, tile) = match self.family {
            Family::Heritage => (color(0xdcc5a2), BRICK, Shape::Hip, 2.09, NAVY),
            Family::Contemporary => (WHITE, PUBLIC, Shape::Box, 0.32, NAVY),
            Family::Garden => (color(0xede4c4), PUBLIC, Shape::Gable, 1.62, color(0x325464)),
        };
        self.block(vec3(0., 0., 2.), vec3(19.8, 3.73, 14.8), NAVY, PUBLIC, FAR);
        self.block(
            vec3(0., 3.73, 3.05),
            vec3(19.8, 3.73, 12.7),
            wall,
            finish,
            FAR,
        );
        self.piece(
            roof,
            vec3(0., 7.46, 3.05),
            vec3(20.21, rise, 13.11),
            tile,
            if roof == Shape::Box { METAL } else { SEAM },
            DISTRICT,
        );
        self.block(
            vec3(bays * 3.38, 3.73, -4.35),
            vec3(13.52, 0.28, 2.29),
            STONE,
            METAL,
            BLOCK,
        );
        if roof == Shape::Box {
            self.roof_vent(vec3(bays * 4.96, 7.46 + rise, 6.49));
        } else {
            let ridge = vec3(0., 7.46 + rise, 3.05);
            self.block(
                ridge - Vec3::Y * 0.27,
                vec3(4.41, 0.79, 1.48),
                SLATE,
                METAL,
                BLOCK,
            );
            self.block(
                ridge + Vec3::Y * 0.52,
                vec3(4.69, 0.16, 1.75),
                STEEL,
                METAL,
                STREET,
            );
        }

        // Terminate the stepped front at a complete three-bay return.
        let tower = vec3(-6.66 * bays, 0., -3.05);
        self.block(tower, vec3(6.72, 10.97, 5.01), NAVY, PLASTER, DISTRICT);
        self.block(
            tower + Vec3::Y * 8.59,
            vec3(7.06, 2.38, 5.44),
            WHITE,
            CURTAIN,
            BLOCK,
        );
        self.block(
            tower + Vec3::Y * 10.97,
            vec3(7.61, 0.31, 6.06),
            STONE,
            METAL,
            BLOCK,
        );

        // Backlit shield set into the blue stair wall.
        let face = tower - Vec3::Z * 2.53;
        for (width, y, h) in [(1.12, 3.32, 0.46), (1.97, 3.78, 0.49), (2.54, 4.27, 1.85)] {
            self.block(
                face + Vec3::Y * y,
                vec3(width, h, 0.19),
                GOLD * 0.54,
                LIGHT,
                STREET,
            );
        }
        self.block(
            face + vec3(0., 4.97, -0.11),
            vec3(2.62, 0.52, 0.08),
            NAVY,
            METAL,
            STREET,
        );

        let mast = tower + Vec3::Y * 11.28;
        self.block(mast, vec3(0.21, 3.54, 0.21), STEEL, METAL, BLOCK);
        self.block(
            mast + Vec3::Y * 1.84,
            vec3(1.57, 0.18, 0.19),
            SLATE,
            METAL,
            STREET,
        );
        for side in [-1., 1.] {
            self.block(
                mast + vec3(side * 0.76, 1.29, 0.),
                vec3(0.28, 1.65, 0.38),
                WHITE,
                METAL,
                STREET,
            );
        }
        self.lobby(0., -5.4, 6.48, 2.12, NAVY, 19);
        self.planter(tower.x, -7.15, 6.27, 1.07);
        self.tree(-8.95 * bays, -10.05, 5.1, 156);
        for x in [3.43, 6.39, 9.35] {
            self.block(
                vec3(x * bays, 0., -9.08),
                vec3(0.1, 0.017, 5.52),
                WHITE,
                PLASTER,
                STREET,
            );
        }
        for x in [4.91, 7.87] {
            let at = vec3(x * bays, 0., -9.08);
            self.piece(Shape::Sedan, at, vec3(1.86, 1.49, 4.52), WHITE, 14., STREET);
            self.block(
                at + vec3(0., 1.455, 0.38),
                vec3(1.17, 0.09, 0.22),
                CHARCOAL,
                METAL,
                CLOSE,
            );
            for side in [-1., 1.] {
                self.block(
                    at + vec3(side * 0.9, 0.61, 0.13),
                    vec3(0.07, 0.18, 2.56),
                    NAVY,
                    PLASTER,
                    CLOSE,
                );
                self.block(
                    at + vec3(side * 0.32, 1.545, 0.38),
                    vec3(0.47, 0.10, 0.21),
                    if side < 0. { RED } else { color(0x2468bc) },
                    METAL,
                    CLOSE,
                );
            }
        }
    }

    pub(super) fn clinic(&mut self) {
        // A tall solid stair core gives the luminous wall cross a continuous
        // backing. Repeat the mark on the roof for the overhead camera.
        self.block(
            vec3(-3.1, 0., 3.23),
            vec3(13.6, 14.4, 13.34),
            WHITE,
            PUBLIC,
            FAR,
        );
        self.flat_roof(vec3(-3.1, 14.4, 3.23), 13.6, 13.34);
        let vents = 1 + (self.r(241) * 4.) as usize;
        for j in 0..vents {
            self.roof_vent(vec3(-7.45 + 2.76 * j as f32, 14.74, 6.49));
        }
        if self.r(251) > 0.61 {
            for z in [-1.59, 0.25, 2.09] {
                self.block(
                    vec3(-0.27, 14.74, z),
                    vec3(4.78, 0.22, 1.63),
                    DARK_GLASS,
                    SOLAR,
                    BLOCK,
                );
            }
        }
        self.block(
            vec3(6.84, 0., 1.93),
            vec3(6.3, 16.2, 15.94),
            TEAL,
            PUBLIC,
            FAR,
        );
        self.block(
            vec3(6.84, 10.76, -6.11),
            vec3(6.3, 5.39, 0.33),
            TEAL,
            PLASTER,
            DISTRICT,
        );
        for (w, h) in [(4.29, 1.16), (1.16, 4.29)] {
            let depth = if w > h { 0.24 } else { 0.17 };
            self.block(
                vec3(6.84, 13.45 - h * 0.5, -6.32),
                vec3(w, h, depth),
                WHITE,
                LIGHT,
                BLOCK,
            );
            self.block(
                vec3(6.84, 16.2, -1.82),
                vec3(w, depth * 0.44, h),
                WHITE,
                PLASTER,
                BLOCK,
            );
        }
        self.lobby(-2.87, -3.44, 11.77, 5.78, TEAL, 17);
        let van = vec3(-6.03, 0., -7.5);
        self.piece(
            Shape::Delivery,
            van,
            vec3(2.02, 2.41, 5.12),
            WHITE,
            14.,
            STREET,
        );
        self.block(
            van + vec3(0., 2.31, -0.62),
            vec3(1.28, 0.21, 0.33),
            color(0x2586ba),
            METAL,
            CLOSE,
        );
        self.planter(6.86, -7.47, 5.76, 0.99);
        self.tree(8.6, -10.17, 5.53, 156);
        self.bench(vec3(5.88, 0., -8.64), 2.41);
    }
}
