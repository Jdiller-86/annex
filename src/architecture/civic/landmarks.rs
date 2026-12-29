//! Large institutions have distinctive public entrances and a street-facing
//! forecourt. The district silhouette survives after the detailing fades.
use super::*;
use Service::*;

impl Kit<'_> {
    pub(super) fn nameplate(&mut self, at: Vec3, width: f32, paint: Vec3, k: Service) {
        let label = match k {
            Hospital => "HOSPITAL",
            Library => "LIBRARY",
            College => "COLLEGE",
            HighSchool => "SCHOOL",
            PoliceHq => "POLICE",
            FireHq => "FIRE",
            TownHall => "TOWN HALL",
            Museum => "MUSEUM",
            Stadium => "STADIUM",
            Tower => "TOWER",
            Garden => "GARDENS",
            _ => unreachable!(),
        };
        self.sign(
            at,
            vec3(width, width / 8.22, 0.17),
            paint,
            crate::material::wordmark(label),
        );
    }

    // The dial uses the city clock. Each face has its own hands and
    // chapter ring even beyond the range of the coping and weather vane.
    fn clock_house(&mut self, base: Vec3, height: f32, paint: Vec3) {
        self.block(base, vec3(7., height, 7.), paint, CLOCK, FAR);
        for h in [height - 7.16, height - 0.38] {
            self.block(
                base + Vec3::Y * h,
                vec3(7.36, 0.38, 7.36),
                STONE,
                PLASTER,
                BLOCK,
            );
        }
        for x in [-3.21, 3.21] {
            for z in [-3.21, 3.21] {
                self.block(
                    base + vec3(x, 0., z),
                    vec3(0.83, height, 0.83),
                    WHITE,
                    PLASTER,
                    BLOCK,
                );
            }
        }
        let cap = base + Vec3::Y * height;
        self.piece(
            Shape::Hip,
            cap,
            vec3(7.84, 5.46, 7.84),
            color(0x47796f),
            SEAM,
            DISTRICT,
        );
        self.tube(cap + Vec3::Y * 5.08, 1.03, 0.64, GOLD, METAL, BLOCK);
        self.tube(cap + Vec3::Y * 5.71, 0.134, 2.17, GOLD, METAL, STREET);
        self.block(
            cap + vec3(0.55, 7.16, 0.),
            vec3(1.14, 0.492, 0.066),
            GOLD,
            METAL,
            STREET,
        );
    }

    pub(super) fn campus(&mut self, k: Service) {
        let (w, d, h, paint, body) = match k {
            HighSchool => (29., 14., 10., GOLD, color(0xac6550)),
            College => (39., 18., 16., COPPER, color(0xaf7150)),
            Hospital => (34., 18., 26., TEAL, WHITE),
            PoliceHq => (26., 16., 16., NAVY, STEEL),
            FireHq => (28., 15., 9., RED, STONE),
            Library => (18., 13., 8., color(0x607a50), STONE),
            _ => unreachable!(),
        };
        let z = if k == College { 8. } else { 2. };
        let front = z - d * 0.5;
        self.block(
            vec3(0., 0., z),
            vec3(w, h, d),
            body,
            if k == FireHq { APPARATUS } else { PUBLIC },
            FAR,
        );
        self.rooftop(0., h, z, w, d);
        if k == FireHq {
            self.nameplate(vec3(10., 22.01, z - 3.45), 5.85, RED, k);
            for x in [-10., -3., 4.] {
                self.shutter(vec3(x, 0., front - 0.09), 5.35, 5.38, paint);
            }
            self.block(vec3(10., 0., z), vec3(6., 22., 6.), RED, BRICK, FAR);
            self.block(
                vec3(10., 22., z),
                vec3(6.8, 0.82, 6.8),
                SLATE,
                METAL,
                DISTRICT,
            );
            for y in [11., 14., 17., 20.] {
                self.block(
                    vec3(10., y, z - 3.),
                    vec3(3., 1.64, 0.3),
                    DARK_GLASS,
                    GLASS,
                    BLOCK,
                );
            }
        } else {
            // The public entrance projects beyond the ambulance bays as
            // well as the main wall. Even the back of the door reveals is
            // outside the tower, so no pane can protrude into the lobby.
            let face = if k == Hospital { -8.5 } else { front };
            self.block(
                vec3(0., 0., face - 0.48),
                vec3(7.2, h + 0.57, 1.28),
                DARK_GLASS,
                GLAZED_LOBBY,
                DISTRICT,
            );
            self.block(
                vec3(0., 3.42, face - 2.),
                vec3(9., 0.48, 3.94),
                paint,
                METAL,
                BLOCK,
            );
            self.nameplate(vec3(0., 3.2, face - 3.99), 8.44, paint, k);
            self.walk(0., 5., face - 1.12);
            for side in [-1., 1.] {
                self.tube(
                    vec3(side * 4., 0., face - 3.4),
                    0.26,
                    3.5,
                    WHITE,
                    METAL,
                    STREET,
                );
                self.planter(side * 6., face - 4., 2.9, 1.6);
            }
        }
        match k {
            College | HighSchool => {
                for sign in [-1., 1.] {
                    let x = sign * (w * 0.5 + 0.6);
                    let width = if k == College { 12. } else { 6. };
                    let depth = if k == College { 32. } else { 23. };
                    let base = vec3(x, 0., -1.);
                    self.block(base, vec3(width, h * 0.72, depth), body, BRICK, DISTRICT);
                    self.piece(
                        Shape::Hip,
                        base + Vec3::Y * (h * 0.72),
                        vec3(width + 0.44, 2.1, depth + 0.32),
                        SLATE,
                        SHINGLE,
                        BLOCK,
                    );
                    let verge = -self.parcel.size.y * 0.5;
                    let salt = if sign < 0. { 62 } else { 73 };
                    self.park_tree(sign * 9., verge + 3.22, salt);
                    self.ornamental(
                        vec3(sign * 4.89, 0., verge + 2.26),
                        4.62,
                        color(0x7f9834),
                        salt + 1,
                    );
                    self.path_lamp(sign * 3.07, verge + 1.56);
                    if k == College {
                        self.park_tree(sign * 10.44, -9.96, salt + 2);
                        self.park_tree(sign * 10.44, -16.14, salt + 3);
                    }
                }
                if k == College {
                    self.clock_house(vec3(0., h, z), 11., color(0xbb8c75));
                    for side in [-1., 1.] {
                        self.bench(vec3(side * 5., 0., -12.), 3.);
                        self.bench(vec3(side * 5., 0., -18.), 3.);
                    }
                }
            }
            Hospital => {
                self.block(vec3(0., 0., -4.), vec3(42., 7., 9.), STONE, APPARATUS, FAR);
                self.block(
                    vec3(0., 7., -8.5),
                    vec3(16., 0.88, 3.45),
                    TEAL,
                    METAL,
                    BLOCK,
                );
                for size in [vec3(4., 1.25, 0.26), vec3(1.25, 4., 0.25)] {
                    self.block(
                        vec3(0., h - 5. + (4. - size.y) * 0.5, -9.68),
                        size,
                        WHITE,
                        LIGHT,
                        BLOCK,
                    );
                }
                for x in [-16., -11., 11., 16.] {
                    self.shutter(vec3(x, 0., -8.59), 4., 4., TEAL);
                }
            }
            PoliceHq => {
                self.tube(vec3(-9., h, 6.), 0.56, 12., STEEL, METAL, DISTRICT);
                for y in [22., 25., 27.] {
                    self.block(vec3(-9., y, 6.), vec3(2.64, 0.2, 0.22), NAVY, METAL, BLOCK);
                }
                for x in [-14., -10., 10., 14.] {
                    self.car(vec3(x, 0., -10.), x.abs() as u32);
                }
            }
            Library => {
                for x in [-7.5, -5., 5., 7.5] {
                    self.block(
                        vec3(x, 0., front - 0.41),
                        vec3(0.51, 8.29, 1.24),
                        COPPER,
                        TIMBER,
                        BLOCK,
                    );
                }
                self.bench(vec3(-5., 0., -10.3), 2.4);
                self.bench(vec3(5., 0., -10.3), 2.4);
            }
            _ => {}
        }
    }

    pub(super) fn landmark(&mut self, k: Service) {
        match k {
            Tower => {
                self.tube(Vec3::ZERO, 20., 6., STONE, OFFICE, FAR);
                self.block(
                    vec3(0., 0., -10.),
                    vec3(7., 3.75, 2.8),
                    DARK_GLASS,
                    GLAZED_LOBBY,
                    BLOCK,
                );
                self.block(
                    vec3(0., 3.72, -10.45),
                    vec3(7.55, 0.29, 4.35),
                    SLATE,
                    METAL,
                    BLOCK,
                );
                self.nameplate(vec3(0., 3.49, -12.67), 6.94, SLATE, k);
                self.walk(0., 4.54, -11.4);
                self.tube(Vec3::Y * 6., 5.2, 102., STONE, METAL, FAR);
                self.tube(Vec3::Y * 91., 21., 6.3, SLATE, CURTAIN, FAR);
                for y in [90., 97.3] {
                    self.tube(Vec3::Y * y, 22., 1., STONE, METAL, DISTRICT);
                }
                self.tube(Vec3::Y * 108., 0.87, 26., RED, METAL, DISTRICT);
                self.tube(Vec3::Y * 134., 0.94, 0.59, RED, LIGHT, STREET);
                for sign in [-1., 1.] {
                    self.planter(sign * 9., -10., 6., 2.);
                    self.bench(vec3(sign * 9., 0., -12.), 3.7);
                }
            }
            Plaza => {
                self.tube(Vec3::ZERO, 5., 0.46, STONE, PLASTER, DISTRICT);
                self.tube(Vec3::Y * 0.46, 4.6, 0.045, TEAL, 15.9, BLOCK);
                self.tube(Vec3::Y * 0.5, 1., 1.54, COPPER, METAL, BLOCK);
                self.tube(Vec3::Y * 2.04, 0.48, 0.84, WHITE, 15.9, STREET);
                for side in [-1., 1.] {
                    self.bench(vec3(0., 0., side * 5.1), 3.2);
                    self.planter(5.8 * side, 0., 1.75, 9.4);
                    self.tree(side * 5.8, -2.8, 5.5, 18);
                    self.tree(side * 5.8, 2.8, 6.2, 303);
                }
            }
            Garden => {
                for (x, w, h) in [(-16., 11., 6.), (0., 19., 11.), (16., 11., 6.)] {
                    self.block(vec3(x, 0., 4.), vec3(w, 3.28, 26.), TEAL, GLAZED_LOBBY, FAR);
                    self.piece(
                        Shape::Tunnel,
                        vec3(x, 3.28, 4.),
                        vec3(w, h, 26.),
                        color(0x79ac93),
                        15.8,
                        FAR,
                    );
                    self.block(
                        vec3(x, 3.26, 4.),
                        vec3(w + 0.18, 0.19, 26.22),
                        WHITE,
                        METAL,
                        BLOCK,
                    );
                    self.block(
                        vec3(x, 3.13 + h, 4.),
                        vec3(0.72, 0.35, 26.31),
                        SLATE,
                        METAL,
                        BLOCK,
                    );
                    if x == 0. {
                        self.block(
                            vec3(x, 3.28, -10.02),
                            vec3(8.23, 0.38, 2.34),
                            SLATE,
                            METAL,
                            BLOCK,
                        );
                        self.nameplate(vec3(x, 3.07, -11.22), 7.63, TEAL, k);
                    }
                    self.walk(x, 3.82, -9.);
                }
                // Planted parterres lead between the three glasshouses.
                // The low flowers give way to larger trees at the sides.
                for sign in [-1., 1.] {
                    let salt = if sign < 0. { 82 } else { 91 };
                    for (i, z) in [-21., -11., -2., 8., 18.].into_iter().enumerate() {
                        self.park_tree(
                            sign * (25.2 + self.r(salt + i as u32) * 0.89),
                            z,
                            salt + i as u32,
                        );
                    }
                    for (i, z) in [-22.6, -16.4].into_iter().enumerate() {
                        let ctr = vec3(sign * 8., 0., z);
                        self.block(ctr, vec3(7.48, 0.28, 4.38), color(0x425c32), HEDGE, BLOCK);
                        self.ornamental(
                            ctr + vec3(sign * 1.64, 0.28, 0.39),
                            4.74 + 0.84 * i as f32,
                            color(0x739838),
                            salt + 5 + i as u32,
                        );
                        for j in 0..3 {
                            let rose = color([0xb0463b, 0xefcd72, 0xbd706a][(i + j) % 3]);
                            self.piece(
                                Shape::Scrub,
                                ctr + vec3(sign * (j as f32 * 2.16 - 2.09), 0.26, -1.06),
                                vec3(2.53, 1.33, 1.54),
                                rose,
                                1.8,
                                STREET,
                            );
                        }
                    }
                    self.path_lamp(3.25 * sign, -18.82);
                    self.bench(vec3(8. * sign, 0., -19.52), 3.72);
                    self.tree(sign * 11.37, 22., 7.65, salt + 7);
                    self.tree(sign * 4.67, 22., 6.42, salt + 8);
                }
            }
            TownHall | Museum => {
                let museum = k == Museum;
                let w = if museum { 38. } else { 29. };
                let h = if museum { 12. } else { 16. };
                self.block(
                    vec3(0., 0., 3.),
                    vec3(w, h, 20.),
                    if museum { STONE } else { color(0xae7157) },
                    LOBBY,
                    FAR,
                );
                self.piece(
                    Shape::Hip,
                    vec3(0., h, 3.),
                    vec3(w + 0.64, 3.78, 21.),
                    SLATE,
                    SEAM,
                    DISTRICT,
                );
                // Split the stone plinth under the colonnade. A level
                // passage between the piers reaches the recessed doors.
                for side in [-1., 1.] {
                    self.block(
                        vec3(side * 6.62, 0., -9.),
                        vec3(8.76, 0.65, 5.4),
                        STONE,
                        PLASTER,
                        BLOCK,
                    );
                    for j in 0..3 {
                        self.block(
                            vec3(side * 6.87, 0., -11.9 - 0.4 * j as f32),
                            vec3(9.26, 0.49 - 0.16 * j as f32, 0.405),
                            STONE,
                            PLASTER,
                            STREET,
                        );
                        self.parts.last_mut().unwrap().mount = Mount::Level;
                    }
                }
                self.walk(0., 4.48, -7.);
                for side in [-1., 1.] {
                    let salt = if side < 0. { 128 } else { 139 };
                    self.path_lamp(side * 3.1, -14.26);
                    self.park_tree(side * (w * 0.5), -11.54, salt);
                    self.planter(side * 8.43, -14.61, 4.78, 1.26);
                    self.bench(vec3(side * 8.43, 0., -15.96), 3.26);
                }
                for x in [-9., -6., -3., 3., 6., 9.] {
                    self.tube(vec3(x, 0.64, -10.), 1.16, h - 1.6, WHITE, PLASTER, BLOCK);
                    for y in [0.65, h - 1.73] {
                        self.block(
                            vec3(x, y, -10.),
                            vec3(1.58, 0.25, 1.58),
                            STONE,
                            PLASTER,
                            STREET,
                        );
                        self.tube(vec3(x, y + 0.24, -10.), 1.49, 0.26, WHITE, PLASTER, STREET);
                        self.tube(vec3(x, y + 0.49, -10.), 1.26, 0.18, STONE, PLASTER, STREET);
                    }
                }
                self.block(
                    vec3(0., h - 1., -9.),
                    vec3(22., 1.3, 6.),
                    STONE,
                    PLASTER,
                    BLOCK,
                );
                self.nameplate(vec3(0., h - 0.92, -12.04), 9.1, SLATE, k);
                self.front_gable(
                    vec3(0., h + 0.3, -9.),
                    vec3(22.96, 3.24, 6.54),
                    STONE,
                    PLASTER,
                    BLOCK,
                );
                self.front_gable(
                    vec3(0., h + 0.61, -12.285),
                    vec3(18.32, 2.44, 0.092),
                    WHITE,
                    PLASTER,
                    STREET,
                );
                if museum {
                    self.piece(
                        Shape::Tunnel,
                        vec3(0., h, 3.),
                        vec3(12., 6., 17.),
                        TEAL,
                        15.8,
                        DISTRICT,
                    );
                } else {
                    self.clock_house(vec3(0., h, 3.), 11., color(0xe6d6b6));
                }
            }
            _ => unreachable!(),
        }
    }
}
