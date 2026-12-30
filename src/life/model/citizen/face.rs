use super::*;
impl Model {
    pub(super) fn face(&mut self, bio: &Profile, b: Build) {
        let a = &bio.look;
        let c = b.skin;
        let pose = b.pose;
        let hair = Paint::from_rgb(a.hair_tint, 9);
        let eyes = Paint::from_rgb(a.eye, 4);
        // A natural mouth is a warmer version of the complexion around it.
        let lips = Paint::from_rgb(
            std::array::from_fn(|i| (a.lip[i] as f32 * 0.5 + a.skin[i] as f32 * 0.42) as u8),
            8,
        );
        let w = 0.241 + offset(a.cheeks) * 0.019 + offset(a.jaw) * 0.008;
        let h = 0.295 + offset(a.jaw) * 0.014;
        let depth = 0.252;
        self.part(Solid::Face, [0., 0., 0.], [w, h, depth], c.kind(PORTRAIT));
        // Jaw and cheek contours blend into the base facial profile.
        self.orb(
            [0., -h * 0.335, 0.048],
            [w * (0.61 + 0.077 * offset(a.jaw)), 0.089, 0.102],
            c,
        );
        let eye = 0.049 + 0.008 * offset(a.eye_gap);
        let size = 0.8 + offset(a.eye_size) * 0.17;
        let brow = hair.shade(0.713);
        let smile = pose.smiles();
        let brow_h = 0.024 + 0.009 * offset(a.eyebrows) + if smile < 0. { 0.004 } else { 0. };
        let closed = pose.blink || pose.sleeping();
        let z_eyes = 0.112 * (1. - (eye / (w * 0.471)).powi(2)).sqrt();
        let cheek_z = 0.113 * (1. - (0.059 / (w * 0.45)).powi(2)).sqrt();
        let wide = 0.031 + 0.008 * offset(a.lips);
        let y = -0.079 - offset(a.jaw) * 0.004;
        let mouth = if pose.talking() {
            0.013 * (pose.beat * 2.53).sin().abs()
        } else {
            0.
        };
        for side in [-1., 1.] {
            let x = side * w * 0.46;
            self.orb([x, -0.026, -0.003], [0.047, 0.081, 0.042], c)
                .tilt(-side * 0.135);
            if pose.detail {
                self.orb(
                    [x * 1.044, -0.026, 0.008],
                    [0.029, 0.059, 0.025],
                    c.shade(0.823),
                )
                .tilt(-side * 0.136);
                if b.look.earrings {
                    self.orb([x * 1.042, -0.056, 0.016], [0.017, 0.019, 0.018], BRASS);
                    self.ring([x * 1.056, -0.074, 0.013], [0.031, 0.008, 0.036], BRASS)
                        .pitch(QUARTER);
                }
                if a.blush {
                    let rose = Paint::from_rgb(
                        std::array::from_fn(|i| {
                            (a.skin[i] as f32 * 0.68 + a.lip[i] as f32 * 0.32) as u8
                        }),
                        8,
                    );
                    self.orb(
                        [side * 0.059, -0.043, cheek_z - 0.001],
                        [0.045, 0.017, 0.008],
                        rose,
                    )
                    .turn(-side * 0.589);
                }
                if a.freckles {
                    for j in 0..6 {
                        let v = 0.028 + 0.0092 * j as f32;
                        let y = -0.037 + 0.007 * (j as f32 * 4.97 + side).sin();
                        let z = (0.118 * (1. - (v / (w * 0.461)).powi(2)).sqrt()).max(0.088);
                        self.orb([side * v, y, z], [0.004, 0.0035, 0.006], c.shade(0.652));
                    }
                }
            }
            let center = vec3(eye * side, -0.006, z_eyes);
            let pivot = self.parts.len();
            let sclera = Paint(0xeee6da, 4);
            if !closed && a.glasses != Glasses::Sun {
                self.orb(
                    [0., 0.002, 0.001],
                    [0.058 * size, 0.036 * size, 0.026 * size],
                    brow,
                );
                self.orb(
                    [0., -0.001, 0.002],
                    [0.056 * size, 0.035 * size, 0.026 * size],
                    sclera,
                );
                self.orb(
                    [-0.0056 * side, 0., 0.011 * size],
                    [0.032 * size, 0.033 * size, 0.012 * size],
                    eyes.shade(0.618),
                );
                self.orb(
                    [-0.0056 * side, -0.001, 0.014 * size],
                    [0.027 * size, 0.03 * size, 0.012 * size],
                    eyes,
                );
                self.orb(
                    [-0.0056 * side, 0.001, 0.017 * size],
                    [0.016 * size, 0.022 * size, 0.009 * size],
                    BLACK,
                );
                if pose.detail {
                    self.orb(
                        [-0.006 - 0.005 * side, 0.007 * size, 0.021 * size],
                        [0.008, 0.008, 0.004],
                        WHITE,
                    );
                    self.orb(
                        [0.004 - 0.005 * side, -0.006 * size, 0.021 * size],
                        [0.003, 0.003, 0.003],
                        WHITE,
                    );
                }
            } else {
                self.orb([0., 0.001, 0.001], [0.05 * size, 0.004, 0.012], brow)
                    .tilt(0.106 * side);
            }
            self.orb(
                [0., brow_h + 0.011, 0.002],
                [0.051, 0.011 + offset(a.eyebrows) * 0.003, 0.019],
                brow,
            )
            .tilt(if smile < 0. {
                0.331 * side
            } else {
                -0.131 * side
            });
            self.transform(pivot, Vec3::ZERO, yaw(-side * 0.405), center);
            if a.glasses != Glasses::None {
                let glass = if a.glasses == Glasses::Round {
                    BRASS
                } else {
                    INK
                };
                let x = side * 0.051;
                if a.glasses == Glasses::Round {
                    self.ring([x, -0.008, 0.127], [0.089, 0.007, 0.086], glass)
                        .pitch(QUARTER)
                        .turn(-side * 0.193);
                } else {
                    for s in [-1., 1.] {
                        self.rod(
                            [x - 0.043, -0.006 + 0.031 * s, 0.129 + side * 0.008],
                            [x + 0.043, -0.006 + 0.031 * s, 0.129 - side * 0.008],
                            0.007,
                            glass,
                        );
                        self.rod(
                            [x + 0.043 * s, -0.037, 0.129 - s * side * 0.008],
                            [x + 0.043 * s, 0.026, 0.129 - s * side * 0.008],
                            0.007,
                            glass,
                        );
                    }
                    if a.glasses == Glasses::Sun {
                        self.pad(
                            [x, -0.006, 0.128],
                            [0.085, 0.064, 0.007],
                            Paint(0x34313c, 5),
                        )
                        .turn(-side * 0.192);
                    }
                }
                self.rod(
                    [side * 0.094, 0.012, 0.119],
                    [side * w * 0.487, 0.004, -0.02],
                    0.006,
                    glass,
                );
            }
        }
        if a.glasses != Glasses::None {
            self.rod([-0.009, 0.006, 0.139], [0.009, 0.006, 0.139], 0.006, INK);
        }
        let nose = 0.031 + 0.011 * offset(a.nose);
        self.orb([0., -0.026, 0.116], [nose * 0.66, 0.054, 0.017], c)
            .pitch(-0.241);
        self.orb(
            [0., -0.042, 0.124],
            [nose, 0.022, 0.024 + offset(a.nose) * 0.012],
            c,
        );
        if pose.detail {
            for s in [-1., 1.] {
                self.orb(
                    [s * nose * 0.296, -0.049, 0.127],
                    [nose * 0.422, 0.015, 0.014],
                    c,
                );
                self.orb(
                    [s * nose * 0.275, -0.054, 0.13],
                    [0.007, 0.003, 0.008],
                    c.shade(0.582),
                );
            }
        }
        let thickness = 0.012 + 0.005 * offset(a.lips);
        let lip_z = 0.114;
        for s in [-1., 1.] {
            self.orb(
                [s * wide * 0.43, y + smile * 0.002, lip_z],
                [wide * 1.382, thickness, 0.015],
                lips.shade(0.877),
            )
            .tilt(s * smile * 0.18)
            .turn(-s * 0.226);
            self.orb(
                [
                    s * wide * 0.43,
                    y + smile * 0.002 - 0.002 - mouth * 0.36,
                    lip_z + 0.001,
                ],
                [wide * 1.275, 0.002 + mouth, 0.012],
                lips.shade(0.48),
            )
            .tilt(s * smile * 0.276)
            .turn(-s * 0.21);
        }
        self.orb(
            [0., y - 0.005 - mouth * 0.77, lip_z - 0.001],
            [wide * 1.452, thickness * 1.03, 0.018],
            lips,
        );
        if mouth > 0.005 && smile >= 0. {
            self.orb(
                [0., y - 0.005, lip_z + 0.004],
                [wide * 1.51, mouth * 0.698, 0.012],
                WHITE,
            );
        }
        if bio.stage().adult() {
            self.beard(a, w, h, hair);
        }
        self.hair(a, w, h, hair, b);
    }

    fn beard(&mut self, a: &Look, w: f32, h: f32, hair: Paint) {
        let shade = match a.beard {
            FacialHair::None => return,
            FacialHair::Stubble => Paint::from_rgb(
                std::array::from_fn(|i| {
                    (a.skin[i] as f32 * 0.62 + a.hair_tint[i] as f32 * 0.38) as u8
                }),
                9,
            ),
            _ => hair.shade(0.848),
        };
        for side in [-1., 1.] {
            self.orb([side * 0.02, -0.066, 0.114], [0.047, 0.015, 0.016], shade)
                .tilt(-side * 0.227)
                .turn(-side * 0.243);
        }
        if a.beard == FacialHair::Mustache {
            return;
        }
        let big = a.beard == FacialHair::Beard;
        self.orb(
            [0., -0.129, 0.064],
            [
                if big { 0.141 } else { 0.093 },
                if big { 0.089 } else { 0.051 },
                0.104,
            ],
            shade,
        );
        if a.beard == FacialHair::Goatee {
            return;
        }
        for side in [-1., 1.] {
            self.orb(
                [side * w * 0.243, -h * 0.36, 0.063],
                [if big { 0.087 } else { 0.062 }, 0.084, 0.087],
                shade,
            )
            .tilt(side * 0.381);
            self.orb(
                [side * w * 0.351, -h * 0.255, 0.035],
                [if big { 0.066 } else { 0.046 }, 0.122, 0.102],
                shade,
            )
            .tilt(-side * 0.438);
        }
    }
}
