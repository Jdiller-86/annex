use super::*;
impl Model {
    pub(super) fn lighting(&mut self, k: Kit, p: Product) {
        use Form::*;
        let Kit {
            body,
            trim,
            f,
            on,
            w,
            ..
        } = k;
        let light = if on { BULB } else { Paint(0xb7b5ab, 4) };
        let silk = body.kind(if on { 7 } else { 2 });
        match f {
            FloorLamp | Lamp => {
                let tall = f == FloorLamp;
                let h = if tall { 1.487 } else { 0.393 };
                let (a, b) = if tall { (0.406, 0.304) } else { (0.294, 0.213) };
                if p == Product::Tripod {
                    for n in 0..3 {
                        let t = TAU * n as f32 / 3.;
                        self.rod(
                            [0.184 * t.cos(), 0., 0.184 * t.sin()],
                            [0., h - 0.061, 0.],
                            0.026,
                            k.timber,
                        );
                    }
                } else {
                    self.tube([0., 0.024, 0.], [a * 0.786, 0.045, a * 0.786], trim);
                    self.tube(
                        [0., h * 0.5, 0.],
                        [0.035, h, 0.035],
                        if p == Product::Banker { BRASS } else { trim },
                    );
                }
                let x = if p == Product::Pole { 0.298 } else { 0. };
                if p == Product::Pole {
                    self.rod([0., h - 0.062, 0.], [0.109, h + 0.218, 0.], 0.026, INK);
                    self.rod([0.109, h + 0.218, 0.], [x, h + 0.183, 0.], 0.026, INK);
                    self.orb([x, h, 0.], [0.349, 0.35, 0.349], light);
                } else if p == Product::Banker {
                    self.pad([0., h, 0.], [0.364, 0.133, 0.158], body.kind(5))
                        .pitch(0.23);
                    self.tube([0., h - 0.086, 0.], [0.073, 0.259, 0.073], light)
                        .tilt(QUARTER);
                } else if p == Product::Silk {
                    self.round([0., 0.843, 0.], [0.364, 1.267, 0.32], silk);
                    for y in [0.211, 0.635, 1.059, 1.483] {
                        self.block([0., y, 0.], [0.38, 0.017, 0.333], trim);
                    }
                } else {
                    if p == Product::Pear {
                        self.orb([0., 0.148, 0.], [0.198, 0.247, 0.197], body.kind(4));
                    }
                    self.part(
                        Solid::Shade,
                        [0., h, 0.],
                        [a, b, a],
                        if p == Product::Pear { light } else { silk },
                    );
                    self.tube([0., h - b * 0.5, 0.], [a * 0.98, 0.015, a * 0.98], light);
                    self.orb([0., h - b * 0.49, 0.], [0.115, 0.078, 0.114], light);
                }
                if on {
                    self.lamp([x, h - 0.108, 0.021], if tall { 1.14 } else { 0.736 });
                }
            }
            Pendant => {
                self.tube([0., 2.778, 0.], [0.176, 0.058, 0.176], trim);
                let n = match p {
                    Product::Chandelier => 6,
                    Product::Cluster => 5,
                    _ => 1,
                };
                let r = if n == 1 { 0. } else { w * 0.338 };
                self.tube([0., 2.611, 0.], [0.025, 0.347, 0.025], trim);
                for i in 0..n {
                    let t = TAU * i as f32 / n as f32;
                    let (x, z) = (r * t.cos(), r * t.sin() * 0.794);
                    let y = if p == Product::Cluster {
                        2.27 + 0.198 * t.sin()
                    } else {
                        2.134
                    };
                    if n != 1 {
                        self.rod([0., 2.449, 0.], [x, y + 0.083, z], 0.024, trim);
                    }
                    if p == Product::Rattan {
                        self.part(Solid::Shade, [x, y, z], [0.628, 0.374, 0.628], silk);
                        self.tube([x, y - 0.192, z], [0.528, 0.013, 0.528], light);
                        self.tube([x, y + 0.202, z], [0.031, 0.302, 0.031], trim);
                    } else {
                        let b = if n == 1 { 0.389 } else { 0.203 };
                        self.orb([x, y, z], [b, b, b], light);
                        self.tube([x, y + b * 0.498, z], [0.068, 0.128, 0.068], body.kind(3));
                    }
                }
                if on {
                    self.lamp([0., 1.95, 0.], 1.593);
                }
            }
            Lantern | Sconce => {
                let h = if f == Sconce { 1.856 } else { 0.329 };
                if f == Sconce {
                    self.block([0., h, -0.149], [0.149, 0.206, 0.026], trim);
                    self.rod([0., h, -0.164], [0., h, -0.02], 0.025, trim);
                } else {
                    self.tube([0., 0.083, 0.], [0.213, 0.166, 0.213], trim);
                }
                self.tube([0., h, 0.], [0.212, 0.321, 0.212], light);
                for y in [h - 0.153, h + 0.153] {
                    self.tube([0., y, 0.], [0.238, 0.039, 0.238], body.kind(3));
                }
                if f == Lantern {
                    self.part(
                        Solid::Shade,
                        [0., h + 0.197, 0.],
                        [0.312, 0.109, 0.312],
                        trim,
                    );
                }
                if on {
                    self.lamp([0., h, 0.103], 0.987);
                }
            }
            Neon => {
                self.round([0., 1.563, -0.16], [w, 0.594, 0.034], DARK);
                self.ring([0., 1.564, -0.119], [0.502, 0.047, 0.501], silk)
                    .pitch(QUARTER);
                for i in 0..3 {
                    self.block(
                        [0., 1.454 - i as f32 * 0.049, -0.094],
                        [0.685 - i as f32 * 0.058, 0.021, 0.022],
                        light,
                    );
                }
                if on {
                    self.lamp([0., 1.596, 0.088], 0.696);
                }
            }
            _ => {
                self.tube([0., 0.096, 0.], [0.153, 0.196, 0.153], body.kind(4));
                self.tube([0., 0.207, 0.], [0.012, 0.038, 0.012], DARK);
                if on {
                    self.orb([0., 0.244, 0.], [0.034, 0.081, 0.034], BULB);
                    self.lamp([0., 0.281, 0.], 0.316);
                }
            }
        }
    }
    pub(super) fn decor(&mut self, k: Kit, p: Product) {
        use Form::*;
        let Kit {
            w,
            d,
            body,
            timber,
            trim,
            f,
            on,
            ..
        } = k;
        match f {
            Rug | Carpet | Playmat | Doormat | Yoga => {
                let pattern = body.kind(match f {
                    Carpet | Playmat => 12,
                    Yoga | Doormat => 2,
                    _ => 11,
                });
                if matches!(p, Product::Braided | Product::LoopRug) {
                    self.tube([0., 0.01, 0.], [w, 0.018, d], pattern);
                    self.ring([0., 0.018, 0.], [w * 0.887, 0.007, d * 0.887], k.pale);
                } else {
                    self.round([0., 0.01, 0.], [w, 0.017, d], pattern);
                    if f == Carpet {
                        for sign in [-1., 1.] {
                            self.block(
                                [sign * (w * 0.5 - 0.106), 0.019, 0.],
                                [0.048, 0.003, d - 0.15],
                                k.pale,
                            );
                            self.block(
                                [0., 0.019, sign * (d * 0.5 - 0.102)],
                                [w - 0.18, 0.003, 0.048],
                                k.pale,
                            );
                        }
                    }
                }
            }
            Art | Print | Frame | Board => {
                let h = if f == Print { 1.149 } else { w * 0.67 };
                self.round(
                    [0., 1.535, -0.161],
                    [w, h, 0.056],
                    if f == Board { OAK } else { trim },
                );
                if f == Board {
                    for n in 0..5 {
                        let x = (n as f32 - 2.) * 0.155;
                        self.block(
                            [x, 1.54 + 0.123 * (n as f32 * 4.7).sin(), -0.123],
                            [0.145, 0.196, 0.017],
                            finish([0, 27, 3, 15, 9][n]),
                        )
                        .tilt(x);
                    }
                } else {
                    self.block([0., 1.534, -0.131], [w - 0.055, h - 0.057, 0.019], WHITE);
                    self.block(
                        [0., 1.534, -0.117],
                        [w * 0.846, h * 0.822, 0.012],
                        body.kind(if f == Print { 14 } else { 13 }),
                    );
                }
            }
            Blinds => {
                self.rod(
                    [-w * 0.5, 2.369, -0.117],
                    [w * 0.5, 2.369, -0.117],
                    0.034,
                    trim,
                );
                if p == Product::Drapes {
                    for s in [-1., 1.] {
                        self.round(
                            [s * w * 0.372, 1.341, -0.105],
                            [w * 0.325, 2.043, 0.087],
                            body.kind(16),
                        );
                        self.block(
                            [s * w * 0.372, 1.211, -0.101],
                            [w * 0.328, 0.084, 0.098],
                            trim,
                        );
                    }
                } else {
                    for i in 0..17 {
                        self.block(
                            [0., 2.304 - i as f32 * 0.075, -0.125],
                            [w, 0.023, 0.098],
                            body.kind(1),
                        )
                        .pitch(0.67);
                    }
                    for s in [-1., 1.] {
                        self.rod(
                            [s * w * 0.372, 2.347, -0.067],
                            [s * w * 0.372, 1.018, -0.064],
                            0.011,
                            trim,
                        );
                    }
                }
            }
            Clock => {
                self.tube([0., 1.873, -0.141], [0.395, 0.085, 0.395], body.kind(3))
                    .pitch(QUARTER);
                self.tube([0., 1.873, -0.097], [0.343, 0.011, 0.343], CHINA)
                    .pitch(QUARTER);
                for i in 0..12 {
                    let t = TAU * i as f32 / 12.;
                    self.block(
                        [0.147 * t.sin(), 1.873 + 0.147 * t.cos(), -0.086],
                        [0.01, 0.029, 0.011],
                        INK,
                    )
                    .tilt(-t);
                }
                self.beam([0., 1.873, -0.072], [-0.09, 1.959, -0.072], 0.017, BLACK);
                self.beam([0., 1.873, -0.071], [0.056, 1.916, -0.071], 0.021, BLACK);
            }
            Vase => {
                self.orb([0., 0.158, 0.], [0.231, 0.296, 0.231], body.kind(4));
                self.part(
                    Solid::Taper,
                    [0., 0.294, 0.],
                    [0.12, 0.167, 0.12],
                    body.kind(4),
                );
                self.tube([0., 0.383, 0.], [0.095, 0.011, 0.095], DARK);
                if p == Product::Tulips {
                    for i in 0..7 {
                        let t = i as f32 * 2.4;
                        let (x, z) = (t.sin() * 0.132, t.cos() * 0.132);
                        let h = 0.565 + 0.066 * (2.05 * t).cos();
                        self.rod([0., 0.342, 0.], [x, h, z], 0.009, LEAF);
                        self.part(
                            Solid::Taper,
                            [x, h, z],
                            [0.077, 0.111, 0.077],
                            finish([27, 3, 5, 23][i % 4]),
                        )
                        .tilt(-x * 1.8);
                    }
                }
            }
            Bowl => {
                self.part(
                    Solid::Taper,
                    [0., 0.073, 0.],
                    [0.372, 0.126, 0.372],
                    body.kind(1),
                );
                for i in 0..7 {
                    let t = i as f32 * 2.4;
                    self.orb(
                        [
                            t.sin() * 0.109,
                            0.157 + 0.048 * (t * 0.33).sin(),
                            t.cos() * 0.109,
                        ],
                        [0.108, 0.127, 0.104],
                        finish([27, 4, 9][i % 3]),
                    );
                }
            }
            Books => {
                for n in 0..4 {
                    let t = n as f32 * 0.193;
                    self.round(
                        [0., 0.023 + 0.048 * n as f32, 0.],
                        [0.279, 0.048, 0.188],
                        if n == 3 { body } else { finish(6 * n) },
                    )
                    .turn(t);
                    self.block(
                        [0., 0.023 + 0.048 * n as f32, 0.008],
                        [0.272, 0.031, 0.182],
                        k.pale,
                    )
                    .turn(t);
                }
            }
            Globe => {
                self.tube([0., 0.015, 0.], [0.219, 0.034, 0.219], timber);
                self.tube([0., 0.084, 0.], [0.024, 0.155, 0.024], BRASS);
                self.ring([0., 0.292, 0.], [0.369, 0.013, 0.365], BRASS)
                    .pitch(QUARTER);
                self.orb([0., 0.294, 0.], [0.293, 0.291, 0.293], Paint(0x588c98, 4));
                for t in [0., 2., 4., 6., 8., 10., 12.] {
                    let angle: f32 = t * 1.21;
                    let y = angle.cos() * 0.098;
                    let r = (0.132f32.powi(2) - y * y).sqrt();
                    self.orb(
                        [angle.sin() * r, 0.294 + y, angle.cos() * r],
                        [0.093, 0.1, 0.059],
                        body,
                    )
                    .turn(-angle);
                }
            }
            Sculpture => {
                self.round([0., 0.364, 0.], [w * 0.63, 0.722, w * 0.63], DARK);
                if p == Product::Sphere {
                    self.orb(
                        [0., 1.124, 0.],
                        [w * 0.938, w * 0.938, w * 0.938],
                        body.kind(10),
                    );
                } else {
                    for i in 0..4 {
                        self.round(
                            [0., 0.826 + i as f32 * 0.205, 0.],
                            [w * 0.787, 0.207, w * 0.572],
                            body.kind(1),
                        )
                        .turn(i as f32 * 0.597);
                    }
                }
            }
            _ => {
                self.round([0., 0.376, 0.], [w, 0.751, d], body.kind(1));
                self.round([0., 1.123, 0.], [w, 0.711, d], Paint(0x265a71, 5));
                for n in 0..7 {
                    let x = (n as f32 - 3.) * w * 0.112;
                    let y = 1.141 + 0.16 * (n as f32 * 2.891).sin();
                    self.orb(
                        [x, y, d * 0.502],
                        [0.171, 0.074, 0.044],
                        finish([27, 3, 4, 0][n % 4]),
                    );
                    self.orb([x - 0.079, y, d * 0.499], [0.046, 0.094, 0.029], finish(3));
                }
                for y in [0.761, 1.489] {
                    self.block([0., y, 0.], [w, 0.067, d], trim);
                }
                if on {
                    self.lamp([0., 1.289, d * 0.516], 0.376);
                }
            }
        }
    }
}
