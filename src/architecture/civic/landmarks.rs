//! Large institutions have distinctive public entrances and a street-facing
//! forecourt. The district silhouette survives after the detailing fades.
use super::*;
use Service::*;

impl Kit<'_> {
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
                    for j in 0..3 {
                        self.tree(
                            sign * (9. + j as f32 * 1.7),
                            -self.parcel.size.y * 0.5 + 2.1,
                            5. + j as f32,
                            62 + j,
                        );
                    }
                }
                if k == College {
                    self.block(vec3(0., h, z), vec3(7., 11., 7.), STONE, PUBLIC, FAR);
                    self.piece(
                        Shape::Hip,
                        vec3(0., h + 11., z),
                        vec3(7.6, 5., 7.6),
                        TEAL,
                        SEAM,
                        BLOCK,
                    );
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
                    self.walk(x, 3.82, -9.);
                }
                for z in [-20., -14., 22.] {
                    for x in [-25., -11., -6., 6., 11., 25.] {
                        self.tree(
                            x,
                            z,
                            6. + self.r(x as i32 as u32) * 3.,
                            (x + z + 80.) as u32,
                        );
                    }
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
                for x in [-9., -6., -3., 3., 6., 9.] {
                    self.tube(vec3(x, 0.64, -10.), 1.16, h - 1.6, WHITE, PLASTER, BLOCK);
                }
                self.block(
                    vec3(0., h - 1., -9.),
                    vec3(22., 1.3, 6.),
                    STONE,
                    PLASTER,
                    BLOCK,
                );
                self.piece(
                    Shape::Gable,
                    vec3(0., h + 0.3, -9.),
                    vec3(22.4, 3., 6.1),
                    WHITE,
                    PLASTER,
                    BLOCK,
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
                    self.block(vec3(0., h, 3.), vec3(7., 9., 7.), WHITE, PUBLIC, FAR);
                    self.piece(
                        Shape::Hip,
                        vec3(0., h + 9., 3.),
                        vec3(7.3, 6.5, 7.3),
                        TEAL,
                        SEAM,
                        DISTRICT,
                    );
                }
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn arena(&mut self, stadium: bool) {
        let scale = if stadium { 1. } else { 0.83 };
        let w = 53. * scale;
        let d = 32. * scale;
        self.block(Vec3::ZERO, vec3(w, 0.12, d), color(0x528d46), LAWN, FAR);
        self.block(Vec3::Y * 0.12, vec3(0.15, 0.02, d), WHITE, PLASTER, BLOCK);
        for sign in [-1., 1.] {
            self.block(
                vec3(0., 0.12, sign * (d * 0.5 - 0.5)),
                vec3(w - 0.9, 0.02, 0.16),
                WHITE,
                PLASTER,
                BLOCK,
            );
            let x = sign * (w * 0.5 - 0.6);
            self.block(
                vec3(x, 0.12, 0.),
                vec3(0.16, 0.02, d - 1.),
                WHITE,
                PLASTER,
                BLOCK,
            );
            for z in [-3.4, 3.4] {
                self.block(vec3(x, 0., z), vec3(0.18, 2.45, 0.18), WHITE, METAL, BLOCK);
            }
            self.block(vec3(x, 2.44, 0.), vec3(0.18, 0.18, 7.), WHITE, METAL, BLOCK);
            if stadium {
                self.block(
                    vec3(0., 0., sign * 26.),
                    vec3(64., 12., 10.),
                    STONE,
                    if sign < 0. { LOBBY } else { PUBLIC },
                    FAR,
                );
                if sign < 0. {
                    self.walk(0., 5., -31.);
                    self.block(
                        vec3(0., 3.44, -31.88),
                        vec3(10.42, 0.56, 2.06),
                        NAVY,
                        METAL,
                        BLOCK,
                    );
                }
                self.block(
                    vec3(0., 12., sign * 23.),
                    vec3(65., 1., 17.),
                    WHITE,
                    METAL,
                    DISTRICT,
                );
                self.block(
                    vec3(sign * 32., 0., 0.),
                    vec3(9., 9., 41.),
                    SLATE,
                    METAL,
                    DISTRICT,
                );
                for row in 0..5 {
                    self.block(
                        vec3(0., 0., sign * (16.6 + row as f32)),
                        vec3(52., 1. + row as f32 * 1.13, 1.02),
                        if row % 2 == 0 { TEAL } else { NAVY },
                        PLASTER,
                        BLOCK,
                    );
                }
            } else {
                self.block(
                    vec3(0., 0., sign * 16.6),
                    vec3(24., 1.8, 4.),
                    STONE,
                    PLASTER,
                    DISTRICT,
                );
                self.block(
                    vec3(0., 1.8, sign * 16.6),
                    vec3(24., 0.43, 4.),
                    NAVY,
                    METAL,
                    BLOCK,
                );
            }
            for sx in [-1., 1.] {
                let pos = vec3(sx * (w * 0.5 - 2.), 0., sign * (d * 0.5 + 2.));
                self.tube(pos, 0.48, 18., STEEL, METAL, BLOCK);
                self.block(
                    pos + Vec3::Y * 18.,
                    vec3(3., 1.7, 0.35),
                    WHITE,
                    LIGHT,
                    BLOCK,
                );
            }
        }
    }
}
