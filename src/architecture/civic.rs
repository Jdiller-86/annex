use super::*;
use crate::city::Service;

impl Kit<'_> {
    pub(super) fn civic(&mut self, k: Service) {
        let lawn = color(0x869c53);
        let blue = color(0x39708e);
        let teal = color(0x339188);
        let red = color(0xb94733);
        if !k.transit() {
            self.pad(
                if k == Service::Park { lawn } else { STONE },
                if k == Service::Park { LAWN } else { PAVEMENT },
            );
        }
        match k {
            Service::Bus | Service::Metro => {
                let bus = k == Service::Bus;
                let w = if bus { 4.3 } else { 7.5 };
                let paint = if bus { teal } else { blue };
                // The parcel is anchored at the boarding point. Use the
                // setback behind the kerb, leaving both sidewalk lanes clear.
                self.parcel.pos += self.parcel.along().perp() * (2.56 - self.parcel.size.y * 0.5);
                self.block(
                    vec3(0., -0.32, 0.),
                    vec3(w, 0.59, 1.45),
                    STONE,
                    PAVEMENT,
                    DISTRICT,
                );
                self.block(
                    vec3(0., 0.27, 0.635),
                    vec3(w, 2.31, 0.13),
                    DARK_GLASS,
                    GLASS,
                    BLOCK,
                );
                self.block(
                    vec3(0., 2.57, 0.),
                    vec3(w + 0.16, 0.29, 1.6),
                    paint,
                    METAL,
                    DISTRICT,
                );
                self.block(
                    vec3(0., 2.53, -0.52),
                    vec3(w * 0.82, 0.065, 0.11),
                    WHITE,
                    LIGHT,
                    STREET,
                );
                for i in [-1., 1.] {
                    self.block(
                        vec3(i * (w * 0.5 - 0.052), 0.27, 0.03),
                        vec3(0.105, 2.34, 1.31),
                        DARK_GLASS,
                        GLASS,
                        BLOCK,
                    );
                    self.block(
                        vec3(i * (w * 0.5 - 0.052), 0.27, -0.599),
                        vec3(0.099, 2.34, 0.095),
                        STEEL,
                        METAL,
                        STREET,
                    );
                }
                if bus {
                    self.block(
                        vec3(0., 0.51, 0.125),
                        vec3(w * 0.69, 0.133, 0.53),
                        STEEL,
                        METAL,
                        STREET,
                    );
                    for x in [-1., 1.] {
                        self.block(
                            vec3(x, 0.27, 0.125),
                            vec3(0.11, 0.24, 0.5),
                            STEEL,
                            METAL,
                            STREET,
                        );
                    }
                } else {
                    self.block(
                        vec3(0.55, 0.28, 0.),
                        vec3(w * 0.77, 0.09, 1.26),
                        CHARCOAL,
                        PLASTER,
                        BLOCK,
                    );
                    self.block(
                        vec3(-1.75, 0.27, -0.568),
                        vec3(3.68, 1.09, 0.157),
                        STEEL,
                        METAL,
                        STREET,
                    );
                    for j in 0..5 {
                        self.block(
                            vec3(0.82 + 0.53 * j as f32, 0.33, -0.075),
                            vec3(0.535, 0.033 + j as f32 * 0.116, 1.08),
                            STONE,
                            PAVEMENT,
                            STREET,
                        );
                    }
                    for j in 0..3 {
                        self.block(
                            vec3(j as f32 * 1.57 - 1.48, 0.27, -0.61),
                            vec3(0.09, 1.28, 0.09),
                            STEEL,
                            METAL,
                            BLOCK,
                        );
                    }
                    self.block(
                        vec3(-0.7, 1.55, -0.61),
                        vec3(4.76, 0.094, 0.102),
                        STEEL,
                        METAL,
                        BLOCK,
                    );
                }
                self.block(
                    vec3(-w * 0.42, 0., -0.35),
                    vec3(0.1, 4.2, 0.1),
                    CHARCOAL,
                    METAL,
                    BLOCK,
                );
                self.sign(
                    vec3(-w * 0.42, 3.1, -0.35),
                    vec3(1.34, 1., 0.19),
                    paint,
                    if bus { 20 } else { 21 },
                );
            }
            Service::Water => {
                self.tube(Vec3::ZERO, 12.7, 0.48, STONE, PLASTER, BLOCK);
                self.tube(Vec3::ZERO, 2.2, 18., STEEL, METAL, FAR);
                for x in [-3.6, 3.6] {
                    for z in [-3.6, 3.6] {
                        self.tube(vec3(x, 0., z), 0.51, 17., STEEL, METAL, DISTRICT);
                    }
                }
                self.tube(vec3(0., 15.2, 0.), 12., 6.8, color(0xb6c8c9), METAL, FAR);
                self.tube(vec3(0., 16.3, 0.), 12.2, 1.4, blue, PLASTER, FAR);
                self.tube(vec3(0., 21.9, 0.), 12.4, 0.49, STEEL, METAL, FAR);
                self.tube(vec3(0., 22.3, 0.), 8., 0.39, WHITE, METAL, BLOCK);
                // Leave a gap beside the nearest trestle leg.
                let pump = vec3(-5.82, 0., 4.9);
                self.block(pump, vec3(3.5, 3.6, 4.), blue, FACTORY, BLOCK);
                self.block(
                    pump + Vec3::Y * 3.58,
                    vec3(3.78, 0.24, 4.25),
                    STEEL,
                    METAL,
                    BLOCK,
                );
                self.block(
                    pump - Vec3::Z * 2.,
                    vec3(2.16, 2.82, 0.15),
                    STONE,
                    ROLLER,
                    STREET,
                );
            }
            Service::Power | Service::Waste => {
                let power = k == Service::Power;
                self.block(
                    vec3(-3., 0., 1.),
                    vec3(17., 9.3, 21.),
                    if power { color(0x867b72) } else { teal },
                    FACTORY,
                    FAR,
                );
                self.rooftop(-3., 9.3, 1., 17., 21.);
                if power {
                    self.stack(9., 8., 32.);
                    self.stack(13., 8., 29.);
                    for j in 0..3 {
                        self.tank(10., -9. + 5. * j as f32, 4.1, 6.9);
                    }
                    for j in 0..4 {
                        self.block(
                            vec3(-13.6, 0., -8. + 4.6 * j as f32),
                            vec3(2.3, 3.6, 3.6),
                            STEEL,
                            SEAM,
                            BLOCK,
                        );
                    }
                } else {
                    for j in 0..5 {
                        self.block(
                            vec3(10., 0., -9.6 + 4.7 * j as f32),
                            vec3(8., 3.1, 3.5),
                            if j % 2 == 0 { blue } else { teal },
                            SEAM,
                            BLOCK,
                        );
                    }
                }
            }
            Service::Park => {
                for width in [true, false] {
                    self.block(
                        vec3(0., 0., 0.),
                        if width {
                            vec3(22.9, 0.08, 2.)
                        } else {
                            vec3(2.1, 0.09, 24.9)
                        },
                        color(0xcfbb94),
                        PAVEMENT,
                        BLOCK,
                    );
                }
                self.tube(Vec3::ZERO, 7.7, 0.5, WHITE, PLASTER, DISTRICT);
                self.tube(Vec3::Y * 0.49, 6.8, 0.09, color(0x4e9fa7), GLASS, DISTRICT);
                self.tube(Vec3::Y * 0.49, 1.2, 2., WHITE, METAL, BLOCK);
                for side in [-1., 1.] {
                    for j in 0..4 {
                        let salt = if side < 0. { j } else { j + 10 };
                        self.tree(
                            side * (6.7 + 2.1 * self.r(55 + salt)),
                            -9.6 + j as f32 * 6.35 + 0.75 * (self.r(120 + salt) - 0.5),
                            7. + self.r(72 + salt) * 5.,
                            21 + salt,
                        );
                    }
                    self.block(
                        vec3(side * 4.9, 0., 3.3),
                        vec3(2.5, 0.6, 0.61),
                        COPPER,
                        PLASTER,
                        CLOSE,
                    );
                }
            }
            Service::School | Service::Health | Service::Fire | Service::Police => {
                let tint = match k {
                    Service::School => color(0xc69452),
                    Service::Health => teal,
                    Service::Fire => red,
                    _ => blue,
                };
                let h = if k == Service::Health { 14.4 } else { 7.2 };
                self.block(
                    vec3(-2., 0., 2.),
                    vec3(15.5, h, 14.8),
                    if k == Service::School { COPPER } else { WHITE },
                    PUBLIC,
                    FAR,
                );
                // Fit equipment on the exposed roof, up to the taller wing.
                self.rooftop(-2.975, h, 2., 13.55, 14.8);
                self.block(
                    vec3(6.9, 0., 1.4),
                    vec3(6.2, h + 1.8, 16.9),
                    tint,
                    PUBLIC,
                    FAR,
                );
                self.block(
                    vec3(-2., 3.3, -6.3),
                    vec3(15.6, 0.46, 2.6),
                    tint,
                    PLASTER,
                    DISTRICT,
                );
                self.sign(
                    vec3(-2., 3.61, -7.52),
                    vec3(7.1, 0.81, 0.24),
                    tint,
                    match k {
                        Service::School => 16,
                        Service::Health => 17,
                        Service::Fire => 18,
                        _ => 19,
                    },
                );
                if k == Service::Health {
                    self.block(
                        vec3(6.9, h, -7.12),
                        vec3(1.05, 3.9, 0.17),
                        WHITE,
                        LIGHT,
                        BLOCK,
                    );
                    self.block(
                        vec3(6.9, h + 1.48, -7.14),
                        vec3(3.94, 1., 0.18),
                        WHITE,
                        LIGHT,
                        BLOCK,
                    );
                }
                for j in 0..3 {
                    let x = -7. + j as f32 * 4.95;
                    if k == Service::Fire {
                        self.block(
                            vec3(x, 0.04, -5.42),
                            vec3(4.17, 3.27, 0.32),
                            red,
                            SEAM,
                            BLOCK,
                        );
                    } else {
                        self.car(vec3(x, 0., -9.), 135 + j);
                    }
                }
                self.tree(8.2, -10., 6.7, 156);
            }
        }
    }
}
