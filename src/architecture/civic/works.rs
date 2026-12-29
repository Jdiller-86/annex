use super::*;
use Service::*;

impl Kit<'_> {
    pub(super) fn works(&mut self, k: Service) {
        match k {
            Wind => {
                self.tube(Vec3::ZERO, 5., 0.44, STONE, PLASTER, BLOCK);
                self.tube(Vec3::ZERO, 1.44, 27., WHITE, METAL, FAR);
                self.block(vec3(0., 26., 0.), vec3(1.95, 1.85, 4.), WHITE, METAL, FAR);
                self.block(
                    vec3(0., 26.34, -2.2),
                    vec3(1.25, 1.26, 1.53),
                    STONE,
                    METAL,
                    DISTRICT,
                );
                for blade in 0..3 {
                    // All three rotate around the hub in both vertex passes.
                    self.block(
                        vec3(0., 26.97, -2.5),
                        vec3(1., 12.5, 0.22),
                        WHITE,
                        4.2,
                        DISTRICT,
                    );
                    self.parts.last_mut().unwrap().data.color[3] =
                        self.r(203) * 6.28 + blade as f32 * std::f32::consts::TAU / 3.;
                }
                self.walk(0., 2., -1.5);
                self.block(
                    vec3(3.45, 0., 1.6),
                    vec3(2.68, 2.08, 3.4),
                    TEAL,
                    ROLLER,
                    BLOCK,
                );
                self.block(
                    vec3(0., 27.85, 0.),
                    vec3(0.2, 0.24, 0.2),
                    RED,
                    LIGHT,
                    STREET,
                );
            }
            Solar => {
                for i in 0..7 {
                    let z = i as f32 * 5.1 - 13.1;
                    for x in [-11., 11.] {
                        self.block(vec3(x, 0., z), vec3(17., 1.1, 1.1), SLATE, METAL, BLOCK);
                        self.block(vec3(x, 1.1, z), vec3(20., 0.25, 4.2), NAVY, SOLAR, BLOCK);
                        for dx in [-6.6, 0., 6.6] {
                            self.block(
                                vec3(x + dx, 1.35, z),
                                vec3(0.07, 0.05, 4.18),
                                STEEL,
                                METAL,
                                STREET,
                            );
                        }
                    }
                }
                self.block(
                    vec3(0., 0., -17.),
                    vec3(7., 2.44, 3.8),
                    STONE,
                    FACTORY,
                    DISTRICT,
                );
                self.block(
                    vec3(0., 2.44, -17.),
                    vec3(7.32, 0.33, 4.),
                    TEAL,
                    METAL,
                    DISTRICT,
                );
                self.walk(0., 3., -18.8);
            }
            Pump => {
                self.block(vec3(-2., 0., -1.), vec3(10., 5.5, 15.), STONE, FACTORY, FAR);
                self.piece(
                    Shape::Gable,
                    vec3(-2., 5.5, -1.),
                    vec3(10.6, 2.3, 15.6),
                    TEAL,
                    SEAM,
                    DISTRICT,
                );
                self.shutter(vec3(-2., 0., -8.6), 5.5, 4.25, SLATE);
                for z in [-5., 2., 7.] {
                    self.tank(6.4, z, 4.2, 4.7);
                    self.block(vec3(4., 2.7, z), vec3(5.6, 0.7, 0.7), TEAL, METAL, BLOCK);
                }
                for x in [-5., 0.] {
                    self.block(vec3(x, 0., 8.), vec3(1.7, 1.44, 4.46), NAVY, METAL, BLOCK);
                }
            }
            Incinerator => {
                self.block(vec3(-4., 0., 3.), vec3(23., 14., 22.), STEEL, FACTORY, FAR);
                self.block(
                    vec3(-4., 14., 3.),
                    vec3(23.32, 0.75, 22.3),
                    TEAL,
                    METAL,
                    DISTRICT,
                );
                self.block(
                    vec3(-4., 0., -10.),
                    vec3(23., 6., 6.),
                    SLATE,
                    METAL,
                    DISTRICT,
                );
                for x in [-11., -4., 3.] {
                    self.shutter(vec3(x, 0., -13.1), 5.4, 4.9, GOLD);
                }
                for z in [2., 11.] {
                    self.stack(12., z, 39.);
                    self.tank(12., z, 7.1, 12.);
                }
                self.block(vec3(12., 0., -8.), vec3(6., 7., 9.), WHITE, FACTORY, BLOCK);
            }
            Reactor => {
                for x in [-15., 14.] {
                    // Waisted cooling towers, intake skirts and open mouths.
                    let z = 12.;
                    self.tube(vec3(x, 0., z), 20., 13., STONE, PLASTER, FAR);
                    self.tube(vec3(x, 13., z), 16., 17., STONE, PLASTER, FAR);
                    self.tube(vec3(x, 30., z), 18., 6., STONE, PLASTER, DISTRICT);
                    self.tube(vec3(x, 36., z), 16.8, 0.18, CHARCOAL, PLASTER, BLOCK);
                    for j in 0..16 {
                        let a = j as f32 * std::f32::consts::TAU / 16.;
                        self.tube(
                            vec3(x + 10. * a.cos(), 0., z + 10. * a.sin()),
                            0.83,
                            9.7,
                            STEEL,
                            METAL,
                            STREET,
                        );
                    }
                }
                self.block(vec3(9., 0., -10.), vec3(34., 14., 19.), STONE, FACTORY, FAR);
                self.rooftop(9., 14., -10., 34., 19.);
                self.tube(vec3(-20., 0., -11.), 18., 16., STEEL, METAL, DISTRICT);
                self.tube(vec3(-20., 16., -11.), 14., 3.2, WHITE, PLASTER, BLOCK);
                for x in [0., 9., 18.] {
                    self.shutter(vec3(x, 0., -19.62), 6.5, 5., NAVY);
                }
            }
            Landfill => {
                for j in 0..3 {
                    let n = j as f32;
                    self.block(
                        vec3(0., 3. * n, 4.),
                        vec3(40. - 6. * n, 3., 25. - 6. * n),
                        color([0x877658, 0x918463, 0x83724b][j]),
                        HAY,
                        DISTRICT,
                    );
                }
                for j in 0..27 {
                    let at = vec3(self.r(j) * 24. - 12., 9., self.r(100 + j) * 10. - 1.);
                    self.block(
                        at,
                        vec3(2.4, 0.3 + self.r(j + 70), 1.4),
                        color([0x81745f, 0x484937, 0x645748, 0x9a8b79][j as usize % 4]),
                        HAY,
                        BLOCK,
                    );
                }
                self.block(
                    vec3(-13., 0., -14.),
                    vec3(13., 4.2, 7.),
                    STEEL,
                    FACTORY,
                    FAR,
                );
                self.shutter(vec3(-13., 0., -17.6), 6., 3.3, TEAL);
                for x in [5., 10., 15.] {
                    self.block(
                        vec3(x, 0., -14.),
                        vec3(3.75, 2.2, 6.),
                        TEAL,
                        CONTAINER,
                        BLOCK,
                    );
                }
            }
            _ => unreachable!(),
        }
    }
}
