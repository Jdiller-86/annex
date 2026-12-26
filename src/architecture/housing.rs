use super::*;

impl Kit<'_> {
    pub(super) fn house(&mut self, p: Plan, lot: &Lot) {
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32;
        let edge = self.parcel.size * 0.5;
        let side = if self.r(12) < 0.5 { 1. } else { -1. };
        let x = -side * (1.1 + self.r(13) * 1.7);
        let z = 0.45 + self.r(14) * 2.;
        let front = z - 0.5 * d;
        let base = vec3(x, 0., z);
        let lawn = color(0x728847).lerp(color(0x9aa463), self.r(15));
        let drive = side * (edge.x - 3.27);
        self.pad(lawn, LAWN);
        self.block(base, vec3(w + 0.32, 0.38, d + 0.32), STONE, PLASTER, BLOCK);
        self.block(
            base + vec3(0., 0.36, 0.),
            vec3(w, h, d),
            p.wall,
            if self.r(86) < 0.45 { BRICK } else { SIDING },
            FAR,
        );
        let eave = base + Vec3::Y * (h + 0.33);
        self.block(eave, vec3(w + 0.88, 0.23, d + 0.91), WHITE, PLASTER, BLOCK);
        let rise = 1.6 + self.r(16) * 2.26;
        self.piece(
            p.roof,
            eave + Vec3::Y * 0.22,
            vec3(w + 0.95, rise, d + 1.0),
            p.tile,
            SHINGLE,
            FAR,
        );
        // A perpendicular wing, with a secondary gable and distinct material.
        if self.r(19) > 0.36 {
            let wing = vec3(x - side * w * 0.23, 0., front + 0.84);
            let width = w * 0.46;
            self.block(
                wing,
                vec3(width, h + 0.26, 4.3),
                p.wall * 0.91,
                SIDING,
                DISTRICT,
            );
            self.piece(
                Shape::Gable,
                wing + Vec3::Y * (h + 0.26),
                vec3(width + 0.53, rise * 0.72, 4.95),
                p.tile,
                SHINGLE,
                DISTRICT,
            );
        }
        if self.r(22) > 0.2 {
            let chimney = vec3(x + side * w * 0.29, h + 0.39, z + 1.1);
            self.block(
                chimney,
                vec3(0.85, rise + 0.89, 0.82),
                COPPER,
                PLASTER,
                BLOCK,
            );
            self.block(
                chimney + Vec3::Y * (rise + 0.84),
                vec3(1.02, 0.22, 1.01),
                STONE,
                PLASTER,
                STREET,
            );
        }
        let door = x + side * w * 0.18;
        let entry = vec3(door, 0., front - 0.17);
        self.block(entry, vec3(1.45, 2.94, 0.38), WHITE, PLASTER, STREET);
        self.block(
            entry + vec3(0., 0.37, -0.21),
            vec3(1.1, 2.32, 0.15),
            p.accent,
            PLASTER,
            STREET,
        );
        self.block(
            entry + vec3(0., 0., -0.88),
            vec3(3.44, 0.38, 1.98),
            STONE,
            PLASTER,
            STREET,
        );
        self.block(
            entry + vec3(0., 2.91, -0.85),
            vec3(3.69, 0.21, 2.12),
            p.tile,
            SEAM,
            BLOCK,
        );
        for dx in [-1.4, 1.4] {
            self.block(
                entry + vec3(dx, 0.34, -1.57),
                vec3(0.17, 2.58, 0.17),
                WHITE,
                PLASTER,
                STREET,
            );
        }
        self.block(
            vec3(door, 0.012, (front - edge.y) * 0.5),
            vec3(1.42, 0.052, front + edge.y),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        self.block(
            vec3(drive, 0.011, -edge.y * 0.5),
            vec3(4.1, 0.08, edge.y),
            STEEL,
            PAVEMENT,
            BLOCK,
        );
        if self.r(23) > 0.38 || lot.wealth >= 2 {
            let garage = vec3(drive, 0., 0.39);
            self.block(garage, vec3(4.94, 3.1, 6.9), p.wall, SIDING, DISTRICT);
            self.block(
                garage + vec3(0., 0.1, -3.46),
                vec3(3.79, 2.58, 0.13),
                STONE,
                METAL,
                STREET,
            );
            self.piece(
                Shape::Gable,
                garage + Vec3::Y * 3.1,
                vec3(5.36, 1.33, 7.42),
                p.tile,
                SHINGLE,
                BLOCK,
            );
        }
        if self.r(28) > 0.28 {
            self.car(drive, -edge.y + 4.4, 163);
        }
        let fence = if lot.wealth > 1 {
            color(0x5d713a)
        } else {
            color(0xa48c70)
        };
        self.block(
            vec3(-side * (edge.x - 0.4), 0., 1.),
            vec3(0.5, 1.21, edge.y * 1.82),
            fence,
            LAWN,
            STREET,
        );
        self.block(
            vec3(0., 0., edge.y - 0.4),
            vec3(edge.x * 2. - 0.8, 1.12, 0.43),
            fence,
            LAWN,
            STREET,
        );
        self.tree(
            -side * (edge.x - 3.2),
            -edge.y + 3.9,
            5.4 + self.r(32) * 4.1,
            33,
        );
        if self.r(31) > 0.32 {
            self.tree(
                side * (edge.x - 3.65),
                edge.y - 3.5,
                7. + self.r(35) * 7.,
                36,
            );
        }
        for i in 0..3 {
            self.piece(
                Shape::Grove,
                vec3(x - side * (i as f32 * 1.25 + 0.45), 0., front - 2.14),
                vec3(1.6, 0.7 + self.r(80 + i), 1.44),
                color(0x506134),
                1.5,
                STREET,
            );
        }
    }

    pub(super) fn urban(&mut self, p: Plan, lot: &Lot) {
        let commerce = lot.zone == Zone::Commerce;
        let high = lot.stage == 3;
        let width = p.width;
        let depth = p.depth;
        let floors = p.floors as f32;
        let h = floors * p.floor_height;
        let edge = self.parcel.size * 0.5;
        let z = if floors < 4. {
            edge.y - depth * 0.5 - 1.6
        } else {
            (self.r(4) - 0.5) * 2.8
        };
        let front = z - depth * 0.5;
        let podium = if high {
            2. + (self.r(5) * 3.).floor()
        } else {
            1.
        };
        let start = podium * p.floor_height;
        let mut top = vec3(0., start, z);
        let mut w = width;
        let mut d = depth;
        let curtain = commerce && (self.r(6) > 0.29 || lot.wealth == 3);
        let wall = if curtain {
            p.wall.lerp(color(0x658496), 0.42)
        } else {
            p.wall
        };
        let style = if commerce {
            if curtain { CURTAIN } else { OFFICE }
        } else if self.r(77) < 0.29 {
            BRICK
        } else {
            APARTMENT
        };
        self.pad(
            if commerce {
                color(0xa2a09b)
            } else {
                color(0xb3aea0)
            },
            PAVEMENT,
        );
        let bottom = vec3(0., 0., z);
        self.block(
            bottom,
            vec3(width, start, depth),
            if commerce {
                p.wall * 0.86
            } else {
                p.wall.lerp(COPPER, 0.35)
            },
            if commerce { SHOP } else { BRICK },
            FAR,
        );
        self.block(
            top - Vec3::Y * 0.25,
            vec3(width + 0.62, 0.38, depth + 0.62),
            if commerce { p.accent } else { STONE },
            PLASTER,
            DISTRICT,
        );
        let rounded = commerce && floors > 4. && self.r(401) < 0.29;
        let ridge = high && self.r(403) > 0.66;
        if rounded {
            self.piece(Shape::Tube, top, vec3(w, h - start, d), wall, 3.9, FAR);
            self.piece(
                Shape::Tube,
                vec3(0., h - 0.31, z),
                vec3(w + 0.32, 0.63, d + 0.32),
                STEEL,
                METAL,
                FAR,
            );
            self.piece(
                Shape::Tube,
                vec3(0., h, z),
                vec3(w * 0.72, 1.74, d * 0.72),
                CHARCOAL,
                METAL,
                FAR,
            );
            self.piece(
                Shape::Tube,
                vec3(0., h + 1.71, z),
                vec3(w * 0.54, 1.1, d * 0.54),
                STEEL,
                METAL,
                DISTRICT,
            );
            self.block(
                vec3(w * 0.34, start, z + 0.13 * d),
                vec3(w * 0.29, h - start + 3.2, d * 0.50),
                p.wall,
                OFFICE,
                FAR,
            );
        } else if floors > podium {
            let setback = if self.r(19) > 0.38 {
                0.84 + 0.13 * self.r(22)
            } else {
                1.
            };
            w = width * setback;
            d = depth * setback;
            top.x = (width - w) * 0.38;
            top.z += (depth - d) * 0.32;
            let upper = if high && self.r(24) > 0.30 {
                ((floors - podium) * 0.26).floor() * p.floor_height
            } else {
                0.
            };
            self.block(top, vec3(w, h - start - upper, d), wall, style, FAR);
            if upper > 0. {
                self.block(
                    vec3(top.x, h - upper - 0.21, top.z),
                    vec3(w + 0.42, 0.38, d + 0.42),
                    STEEL,
                    METAL,
                    DISTRICT,
                );
                top.x -= w * 0.085;
                top.z += d * 0.07;
                w *= 0.78;
                d *= 0.81;
                self.block(
                    vec3(top.x, h - upper, top.z),
                    vec3(w, upper, d),
                    wall * 1.05,
                    style,
                    FAR,
                );
            }
            // Vertical risers, balcony stacks, and an offset stair core.
            let band = if commerce { STEEL } else { p.wall * 0.68 };
            let shaft_x = if self.r(27) < 0.5 { -1. } else { 1. };
            self.block(
                vec3(shaft_x * width * 0.43, 0., z + depth * 0.14),
                vec3(width * 0.18, h * 0.83, depth * 0.41),
                band,
                if commerce { CURTAIN } else { BRICK },
                DISTRICT,
            );
            for side in [-1., 1.] {
                self.block(
                    vec3(side * (w * 0.5 - 0.34) + top.x, start, top.z - d * 0.5),
                    vec3(0.42, h - start, 0.36),
                    band,
                    METAL,
                    BLOCK,
                );
            }
            if commerce && self.r(405) > 0.43 {
                let spacing = if high { 3 } else { 2 };
                for level in ((podium as usize + 1)..floors as usize).step_by(spacing) {
                    let altitude = p.floor_height * level as f32;
                    if altitude >= h - upper {
                        break;
                    }
                    self.block(
                        vec3(
                            (width - width * setback) * 0.38,
                            altitude,
                            z + (depth - depth * setback) * 0.32,
                        ),
                        vec3(width * setback + 0.65, 0.30, depth * setback + 0.65),
                        if lot.wealth > 1 { STONE } else { p.accent },
                        METAL,
                        BLOCK,
                    );
                }
            }
            if !commerce {
                for row in 1..((h - upper - start) / p.floor_height) as usize {
                    let x = if row % 2 == 0 && self.r(67) > 0.5 {
                        -1.
                    } else {
                        1.
                    };
                    let anchor = vec3(
                        x * width * 0.18,
                        start + row as f32 * p.floor_height,
                        z - depth * setback * 0.5 - 0.46,
                    );
                    self.block(
                        anchor,
                        vec3(width * 0.43, 0.19, 1.49),
                        STONE,
                        PLASTER,
                        STREET,
                    );
                    self.block(
                        anchor + vec3(0., 0.19, -0.65),
                        vec3(width * 0.43, 0.84, 0.13),
                        DARK_GLASS,
                        GLASS,
                        STREET,
                    );
                }
            }
        }
        if !rounded && ((floors < 7. && self.r(91) > 0.62) || ridge) {
            self.piece(
                Shape::Hip,
                vec3(top.x, h, top.z),
                vec3(w + 0.73, if high { 10.3 } else { 3.2 }, d + 0.72),
                p.tile,
                if high { SEAM } else { SHINGLE },
                FAR,
            );
        } else if !rounded {
            self.rooftop(top.x, h, top.z, w, d);
            if high {
                let height = 2.3 + self.r(104) * 5.;
                self.block(
                    vec3(top.x, h, top.z - d * 0.15),
                    vec3(w * 0.48, height, d * 0.38),
                    wall * 0.77,
                    METAL,
                    FAR,
                );
                if self.r(109) > 0.36 {
                    self.block(
                        vec3(top.x, h + height, top.z - d * 0.15),
                        vec3(0.31, 9., 0.31),
                        STEEL,
                        METAL,
                        DISTRICT,
                    );
                    self.tube(
                        vec3(top.x, h + height + 9., top.z - d * 0.15),
                        0.45,
                        0.35,
                        color(0xf34d32),
                        LIGHT,
                        BLOCK,
                    );
                }
            }
        }
        if commerce {
            let sign = vec3(0., 3.34, front - 1.6);
            self.block(
                sign,
                vec3(width * 0.52, 0.78, 0.24),
                p.accent,
                PLASTER,
                BLOCK,
            );
            for j in 0..6 {
                let q = sign + vec3((j as f32 - 2.5) * 0.66, 0.14, -0.135);
                self.block(
                    q,
                    vec3(
                        0.15 + 0.41 * self.r(j + 453),
                        0.24 + 0.27 * self.r(j + 390),
                        0.04,
                    ),
                    WHITE,
                    LIGHT,
                    CLOSE,
                );
            }
            if front + edge.y > 5.9 {
                for j in [-1., 1.] {
                    for offset in [-1.29, 1.29] {
                        self.block(
                            vec3(j * width * 0.29 + offset, 0.02, -edge.y + 2.8),
                            vec3(0.12, 0.015, 4.6),
                            WHITE,
                            PLASTER,
                            CLOSE,
                        );
                    }
                }
            }
        }
        self.block(
            vec3(0., 0., front - 0.18),
            vec3(3.45, 3.05, 0.48),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.block(
            vec3(0., 3., front - 0.86),
            vec3(if commerce { width * 0.87 } else { 4.8 }, 0.23, 2.05),
            p.accent,
            METAL,
            BLOCK,
        );
        for side in [-1., 1.] {
            self.block(
                vec3(side * 1.55, 0., front - 1.63),
                vec3(0.145, 3.05, 0.145),
                STEEL,
                METAL,
                CLOSE,
            );
            if front + edge.y > 5.8 {
                self.car(
                    side * width * 0.29,
                    -edge.y + 2.8,
                    if side < 0. { 18 } else { 97 },
                );
            }
            if self.r(122) > 0.28 {
                let x = side * (edge.x - 1.65);
                self.block(
                    vec3(x, 0., -edge.y + 1.83),
                    vec3(2.2, 0.38, 2.3),
                    STONE,
                    PLASTER,
                    STREET,
                );
                self.tree(x, -edge.y + 1.83, 5.6 + self.r(123) * 2.3, 155);
            }
        }
    }
}
