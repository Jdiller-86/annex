use super::*;
impl Model {
    pub(super) fn kids(&mut self, k: Kit) {
        use Form::*;
        let Kit {
            body,
            timber,
            f,
            w,
            d,
            ..
        } = k;
        let colors = [27, 25, 10, 28, 4, 20];
        match f {
            Teddy => {
                let fur = body.kind(2);
                self.orb([0., 0.149, 0.], [0.254, 0.278, 0.217], fur);
                self.orb([0., 0.343, 0.], [0.278, 0.253, 0.239], fur);
                for s in [-1., 1.] {
                    self.orb([s * 0.113, 0.441, 0.], [0.096, 0.103, 0.084], fur);
                    self.orb([s * 0.123, 0.067, 0.069], [0.101, 0.119, 0.119], fur);
                    self.orb([s * 0.063, 0.352, 0.103], [0.026, 0.028, 0.021], INK);
                }
                self.orb([0., 0.304, 0.115], [0.124, 0.086, 0.058], WALNUT);
            }
            Dollhouse => {
                self.block([0., 0.339, -0.148], [w, 0.682, 0.052], body);
                for x in [-0.415, 0., 0.415] {
                    self.block([x, 0.34, 0.], [0.036, 0.681, 0.324], k.pale);
                }
                for y in [0.03, 0.336, 0.65] {
                    self.block([0., y, 0.], [w, 0.043, 0.368], k.pale);
                }
                for sign in [-1., 1.] {
                    self.block(
                        [sign * 0.222, 0.795, 0.],
                        [0.561, 0.039, 0.413],
                        body.shade(0.61),
                    )
                    .tilt(-sign * 0.533);
                    self.round(
                        [sign * 0.178, 0.435, -0.026],
                        [0.18, 0.127, 0.149],
                        finish(if sign < 0. { 4 } else { 11 }),
                    );
                }
            }
            Horse => {
                for v in [-1., 1.] {
                    self.round([0., 0.055, v * 0.125], [w, 0.067, 0.052], timber);
                    for s in [-1., 1.] {
                        self.beam(
                            [0.284 * s, 0.05, v * 0.125],
                            [0.185 * s, 0.404, v * 0.06],
                            0.061,
                            timber,
                        );
                    }
                }
                self.orb([0., 0.412, 0.], [0.616, 0.26, 0.257], body.kind(1));
                self.pad([0.265, 0.61, 0.], [0.143, 0.425, 0.154], body.kind(1))
                    .tilt(-0.315);
                self.pad([0.357, 0.794, 0.], [0.288, 0.149, 0.156], body.kind(1))
                    .tilt(-0.258);
            }
            Train => {
                self.legs(w * 0.4, d * 0.34, 0.361, 0.056, 0., timber);
                self.round([0., 0.397, 0.], [w, 0.083, d], LEAF);
                self.ring([0., 0.441, 0.], [w * 0.8, 0.023, d * 0.79], timber);
                for (j, &coat) in colors.iter().take(4).enumerate() {
                    let t = j as f32 * 0.319 + 0.683;
                    self.block(
                        [w * 0.383 * t.cos(), 0.517, d * 0.38 * t.sin()],
                        [0.157, 0.142, 0.111],
                        finish(coat),
                    )
                    .turn(t + QUARTER);
                }
            }
            Slide => {
                self.round([0., 0.434, 0.161], [0.669, 0.103, 1.588], body)
                    .pitch(0.488);
                for side in [-1., 1.] {
                    self.round([side * 0.329, 0.511, 0.147], [0.056, 0.211, 1.612], k.trim)
                        .pitch(0.488);
                    self.rod(
                        [side * 0.294, 0., -0.796],
                        [side * 0.294, 0.914, -0.591],
                        0.055,
                        k.trim,
                    );
                }
                for n in 1..5 {
                    self.block(
                        [0., n as f32 * 0.17, -0.796 + n as f32 * 0.038],
                        [0.586, 0.05, 0.118],
                        k.timber,
                    );
                }
            }
            Swing => {
                for side in [-1., 1.] {
                    for a in [-1., 1.] {
                        self.beam(
                            [side * 0.827, 0., 0.601 * a],
                            [side * 0.793, 1.95, 0.],
                            0.079,
                            timber,
                        );
                    }
                    self.rod(
                        [side * 0.315, 0.467, 0.],
                        [side * 0.315, 1.944, 0.],
                        0.026,
                        CHROME,
                    );
                }
                self.beam([-0.933, 1.933, 0.], [0.933, 1.933, 0.], 0.1, timber);
                self.round([0., 0.478, 0.], [0.687, 0.083, 0.349], body);
            }
            _ => {
                for (i, color) in colors.into_iter().enumerate() {
                    for j in 0..=(i % 3) {
                        self.round(
                            [
                                -0.225 + (i % 3) as f32 * 0.22,
                                0.085 + j as f32 * 0.17,
                                -0.11 + (i / 3) as f32 * 0.223,
                            ],
                            [0.17, 0.17, 0.17],
                            finish(color),
                        )
                        .turn(j as f32 * 0.18);
                    }
                }
            }
        }
    }
    pub(super) fn sport(&mut self, k: Kit) {
        let Kit {
            w,
            d,
            body,
            trim,
            f,
            ..
        } = k;
        match f {
            Form::Hoop => {
                self.round([0., 0.033, -0.465], [0.701, 0.061, 0.422], INK);
                self.block([0., 1.204, -0.476], [0.099, 2.411, 0.103], trim);
                self.round([0., 2.337, -0.427], [w, 0.883, 0.08], body);
                self.block([0., 2.26, -0.381], [0.63, 0.402, 0.028], CHINA);
                self.ring(
                    [0., 2.06, -0.074],
                    [0.587, 0.048, 0.587],
                    Paint(0xe95820, 3),
                );
                for n in 0..10 {
                    let t = TAU * n as f32 / 10.;
                    self.rod(
                        [0.269 * t.cos(), 2.057, -0.074 + 0.269 * t.sin()],
                        [0.172 * t.cos(), 1.749, -0.074 + 0.172 * t.sin()],
                        0.01,
                        WHITE,
                    );
                }
            }
            Form::Bike => {
                for side in [-1., 1.] {
                    self.block([0., 0.06, 0.406 * side], [0.69, 0.103, 0.114], INK);
                    self.beam(
                        [0., 0.089, 0.395 * side],
                        [0., 0.772, 0.202 * side],
                        0.076,
                        body,
                    );
                }
                self.beam([0., 0.317, -0.313], [0., 0.317, 0.336], 0.095, INK);
                self.rod(
                    [-0.086, 0.407, -0.223],
                    [0.084, 0.407, -0.223],
                    0.426,
                    CHROME,
                );
                self.pad([0., 0.822, 0.216], [0.335, 0.109, 0.239], DARK);
                self.rod([0., 0.671, -0.223], [0., 1.137, -0.427], 0.046, INK);
                self.rod([-0.296, 1.125, -0.421], [0.296, 1.125, -0.421], 0.054, DARK);
                if k.loft {
                    self.round([0., 1.227, -0.418], [0.299, 0.103, 0.181], GLASS)
                        .pitch(0.537);
                }
            }
            Form::Treadmill => {
                self.round([0., 0.125, 0.], [w, 0.224, d], body.kind(3));
                self.round([0., 0.24, 0.068], [w - 0.135, 0.028, d - 0.263], INK);
                for sign in [-1., 1.] {
                    self.beam(
                        [0.379 * sign, 0.181, -0.791],
                        [0.379 * sign, 1.173, -0.613],
                        0.061,
                        INK,
                    );
                    self.rod(
                        [0.379 * sign, 1.103, -0.61],
                        [0.379 * sign, 1.103, -0.113],
                        0.051,
                        DARK,
                    );
                }
                self.round([0., 1.212, -0.594], [w, 0.138, 0.41], body)
                    .pitch(0.43);
                self.round([0., 1.28, -0.564], [0.411, 0.039, 0.245], GLASS)
                    .pitch(0.43);
            }
            Form::Punchbag => {
                self.tube([0., 0.108, 0.], [0.673, 0.218, 0.673], INK);
                self.tube([0., 0.53, 0.], [0.068, 0.731, 0.068], CHROME);
                self.part(
                    Solid::Limb,
                    [0., 1.148, 0.],
                    [0.424, 1.074, 0.426],
                    body.kind(6),
                );
                self.tube([0., 1.381, 0.], [0.421, 0.163, 0.421], DARK);
            }
            _ => {
                self.legs(w * 0.398, d * 0.332, 0.563, 0.061, 0.026, trim);
                self.round([0., 0.574, 0.], [w, 0.069, d * 0.697], body);
                for j in 0..3 {
                    let x = w * (j as f32 - 1.) * 0.281;
                    self.rod([x, 0.728, -0.13], [x, 0.728, 0.13], 0.023, CHROME);
                    for sign in [-1., 1.] {
                        self.tube([x, 0.728, 0.113 * sign], [0.225, 0.087, 0.225], INK)
                            .pitch(QUARTER);
                    }
                }
            }
        }
    }
    pub(super) fn games(&mut self, k: Kit) {
        use Form::*;
        let Kit {
            w,
            d,
            body,
            trim,
            timber,
            f,
            ..
        } = k;
        match f {
            Arcade | Pinball => {
                let upright = f == Arcade;
                self.legs(w * 0.41, d * 0.411, 0.659, 0.069, 0.01, trim);
                self.round([0., 0.749, 0.], [w, 0.32, d], body.kind(3));
                self.block([0., 1.152, -d * 0.364], [w, 0.96, d * 0.27], INK);
                if upright {
                    self.block(
                        [0., 1.193, -0.067],
                        [w - 0.081, 0.547, 0.225],
                        body.kind(14),
                    )
                    .pitch(-0.081);
                    self.round([0., 1.605, -0.043], [w, 0.152, d * 0.778], body);
                } else {
                    self.round(
                        [0., 0.934, 0.149],
                        [w - 0.078, 0.058, d - 0.342],
                        body.kind(14),
                    );
                }
                self.orb([-0.21, 0.995, 0.299], [0.081, 0.095, 0.089], finish(27));
                self.tube([-0.21, 0.944, 0.299], [0.031, 0.088, 0.031], CHROME);
                for n in 0..3 {
                    self.tube(
                        [0.063 + n as f32 * 0.087, 0.927, 0.297],
                        [0.061, 0.039, 0.061],
                        finish([24, 3, 4][n]),
                    );
                }
            }
            Darts => {
                for (n, c) in [DARK, WHITE, finish(27), LEAF, BLACK, BULB]
                    .into_iter()
                    .enumerate()
                {
                    let diam = 0.41 - n as f32 * 0.071;
                    self.tube(
                        [0., 1.54, -0.155 + n as f32 * 0.023],
                        [diam, 0.031, diam],
                        c,
                    )
                    .pitch(QUARTER);
                }
            }
            _ => {
                self.legs(w * 0.394, d * 0.379, 0.733, 0.079, 0.015, timber);
                self.round([0., 0.731, 0.], [w, 0.155, d], body.kind(1));
                self.round(
                    [0., 0.813, 0.],
                    [w - 0.078, 0.022, d - 0.078],
                    Paint(0x285d4d, 2),
                );
                if f == Chess {
                    for a in 0..8 {
                        for b in 0..8 {
                            let x = (a as f32 - 3.5) * 0.083;
                            let z = (b as f32 - 3.5) * 0.083;
                            self.block(
                                [x, 0.826, z],
                                [0.083, 0.008, 0.083],
                                if (a + b) % 2 == 0 { WHITE } else { WALNUT },
                            );
                            if b == 0 || b == 7 {
                                let c = if b == 0 { INK } else { CHINA };
                                self.part(Solid::Shade, [x, 0.87, z], [0.056, 0.083, 0.056], c);
                                self.orb([x, 0.911, z], [0.044, 0.047, 0.044], c);
                            }
                        }
                    }
                } else if f == Cards {
                    for j in 0..7 {
                        self.block(
                            [0.102 * (j as f32 - 3.), 0.829, 0.022],
                            [0.074, 0.008, 0.124],
                            WHITE,
                        )
                        .turn(j as f32 * 0.1);
                    }
                } else if f == Foosball {
                    for i in 0..6 {
                        let x = (i as f32 - 2.5) * 0.193;
                        self.rod([x, 0.942, -0.514], [x, 0.942, 0.514], 0.019, CHROME);
                        for j in -1..=1 {
                            self.block(
                                [x, 0.944, j as f32 * 0.244],
                                [0.057, 0.186, 0.059],
                                finish(if i % 2 == 0 { 27 } else { 28 }),
                            );
                        }
                    }
                } else {
                    for j in 0..6 {
                        self.orb(
                            [
                                0.396 + j as f32 * 0.092,
                                0.864,
                                0.184 * (j as f32 * 3.71).sin(),
                            ],
                            [0.085, 0.085, 0.085],
                            finish(4 * j),
                        );
                    }
                    self.rod(
                        [-0.925, 0.844, -0.498],
                        [0.283, 0.844, 0.486],
                        0.027,
                        timber,
                    );
                }
            }
        }
    }
    pub(super) fn garden(&mut self, k: Kit, product: Product, growth: u8) {
        use Form::*;
        let Kit {
            w,
            d,
            timber,
            body,
            trim,
            f,
            on,
            ..
        } = k;
        match f {
            Planter | Greenhouse => {
                let nursery = f == Greenhouse;
                if nursery {
                    for a in [-1., 1.] {
                        for b in [-1., 1.] {
                            self.block([a * 0.91, 0.835, b * 0.91], [0.055, 1.677, 0.055], trim);
                            self.beam(
                                [a * 0.91, 1.668, b * 0.91],
                                [0., 2.085, b * 0.91],
                                0.051,
                                trim,
                            );
                        }
                        self.block([a * 0.91, 1.668, 0.], [0.056, 0.043, 1.879], trim);
                        self.block([0., 1.668, 0.91 * a], [1.844, 0.043, 0.056], trim);
                        self.block(
                            [0.468 * a, 1.868, 0.],
                            [1.059, 0.027, 1.86],
                            Paint(0x8db5b6, 5),
                        )
                        .tilt(-0.423 * a);
                    }
                    self.block([0., 2.085, 0.], [0.054, 0.093, 1.878], trim);
                }
                self.round([0., 0.176, 0.], [w, 0.343, d], body.kind(1));
                self.round(
                    [0., 0.348, 0.],
                    [w - 0.082, 0.03, d - 0.085],
                    Paint(0x48352a, 2),
                );
                if growth == 0 {
                    return;
                }
                let rows = (d * 3.).round().max(1.) as i32;
                let cols = (w * 3.).round().max(1.) as i32;
                for i in 0..rows {
                    for j in 0..cols {
                        let x = w * ((j as f32 + 0.5) / cols as f32 - 0.5);
                        let z = d * ((i as f32 + 0.5) / rows as f32 - 0.5);
                        let h = 0.067 + growth as f32 * (if nursery { 0.0071 } else { 0.0035 });
                        let c = LEAF.shade(0.84 + 0.39 * ((i * 11 + j * 3) as f32).sin().abs());
                        self.orb([x, 0.366 + h * 0.45, z], [0.221, h, 0.22], c)
                            .tilt(0.153 * (x + z));
                        if growth >= 88 {
                            self.orb(
                                [x + 0.064, 0.367 + h * 0.798, z + 0.042],
                                [0.098, 0.092, 0.097],
                                Paint(0xe25523, 4),
                            );
                        }
                    }
                }
            }
            Flower | Tree | Pot => {
                let palm = product == Product::Palm;
                let tree = f == Tree;
                let rose = product == Product::Rose;
                let h = match product {
                    Product::Pothos => 0.56,
                    Product::Wildflower => 0.476,
                    Product::Rose => 0.943,
                    Product::Fiddle => 1.383,
                    Product::Lemon => 1.643,
                    _ if tree => 2.278,
                    _ => 1.684,
                };
                let p = if f == Flower && !rose {
                    0.061
                } else if tree {
                    0.39
                } else {
                    0.235
                };
                if f == Flower && !rose {
                    self.round([0., 0.03, 0.], [w, 0.062, d], body.kind(1));
                } else {
                    let b = (w * 0.73).min(0.534);
                    self.part(
                        Solid::Taper,
                        [0., p * 0.49, 0.],
                        [b, p, 0.89 * b],
                        body.kind(if palm { 2 } else { 4 }),
                    );
                    self.tube(
                        [0., p, 0.],
                        [b + 0.023, 0.045, b * 0.91 + 0.019],
                        body.shade(0.86),
                    );
                    self.tube(
                        [0., p + 0.023, 0.],
                        [b - 0.02, 0.011, b * 0.89 - 0.02],
                        Paint(0x3e2a20, 0),
                    );
                }
                if f != Flower {
                    self.rod(
                        [0., p, 0.],
                        [0., h * 0.94, 0.],
                        if tree { 0.073 } else { 0.025 },
                        if palm { LEAF } else { timber },
                    );
                }
                let c = match product {
                    Product::Maple => Paint(0xb64a36, 0),
                    Product::Olive => Paint(0x73913e, 0),
                    Product::Fiddle => Paint(0x38653a, 0),
                    _ => LEAF,
                };
                for i in 0..if tree { 13 } else { 10 } {
                    let t = i as f32 * 2.39996;
                    let pct = (i as f32 + 0.5) / 13.;
                    let r = if tree {
                        0.137 * (t * 0.52).cos() + 0.197
                    } else {
                        0.278
                    };
                    let x = w * t.sin() * r;
                    let z = d * t.cos() * r;
                    let y = p
                        + (h - p)
                            * (if f == Flower {
                                0.67 + 0.177 * t.cos()
                            } else if palm {
                                0.67 + pct * 0.435
                            } else {
                                0.37 + pct * 0.579
                            });
                    let low = (y - 0.27).max(p + 0.009);
                    let stem = [
                        if f == Flower { x * 0.86 } else { 0. },
                        if f == Flower { p } else { low },
                        if f == Flower { z * 0.76 } else { 0. },
                    ];
                    self.rod(
                        stem,
                        [x, y, z],
                        if tree { 0.031 } else { 0.013 },
                        if tree { WALNUT } else { LEAF },
                    );
                    let scale = if tree {
                        [w * 0.349, 0.392, d * 0.353]
                    } else if palm {
                        [0.161, 0.076, 0.584]
                    } else {
                        [0.139, 0.079, 0.236]
                    };
                    self.orb([x, y, z], scale, c.shade(0.92 + 0.321 * (t * 0.391).cos()))
                        .pitch(-0.324 - t.sin() * 0.343)
                        .turn(-t);
                    match product {
                        Product::Lemon => {
                            self.orb(
                                [x + 0.109, y - 0.103, z + 0.071],
                                [0.078, 0.108, 0.085],
                                Paint(0xffc82a, 0),
                            );
                        }
                        Product::Rose | Product::Wildflower => {
                            self.orb(
                                [x, y + 0.083, z],
                                [0.086, 0.081, 0.084],
                                if rose {
                                    Paint(0xcc3344, 0)
                                } else {
                                    finish([3, 28, 27, 4, 16][i % 5])
                                },
                            );
                        }
                        _ => {}
                    }
                }
            }
            Parasol => {
                self.tube([0., 0.051, 0.], [0.512, 0.093, 0.512], trim);
                self.tube([0., 1.086, 0.], [0.052, 2.173, 0.052], timber);
                self.part(Solid::Shade, [0., 1.961, 0.], [w, 0.367, d], k.cloth);
                for n in 0..12 {
                    let t = TAU * n as f32 / 12.;
                    self.rod(
                        [0., 2.18, 0.],
                        [w * 0.501 * t.cos(), 1.769, d * 0.501 * t.sin()],
                        0.026,
                        k.pale,
                    );
                }
            }
            Fountain => {
                self.tube([0., 0.127, 0.], [w, 0.256, w], body.kind(4));
                self.tube([0., 0.253, 0.], [w - 0.167, 0.018, w - 0.167], GLASS);
                for i in 0..2 {
                    let y = 0.469 + i as f32 * 0.539;
                    let b = 0.954 - i as f32 * 0.498;
                    self.part(Solid::Shade, [0., y, 0.], [0.295, 0.531, 0.295], body);
                    self.part(Solid::Taper, [0., y + 0.23, 0.], [b, 0.162, b], body);
                    self.tube([0., y + 0.313, 0.], [b - 0.075, 0.02, b - 0.075], GLASS);
                    if on {
                        for j in 0..8 {
                            let t = j as f32 * PI * 0.25;
                            self.rod(
                                [b * 0.469 * t.cos(), y + 0.317, b * 0.469 * t.sin()],
                                [b * 0.589 * t.cos(), y - 0.226, b * 0.589 * t.sin()],
                                0.014,
                                GLASS,
                            );
                        }
                    }
                }
                self.orb([0., 1.433, 0.], [0.194, 0.202, 0.197], trim);
            }
            Birdhouse => {
                self.block([0., 0.714, 0.], [0.063, 1.427, 0.063], timber);
                self.round([0., 1.421, 0.], [0.313, 0.402, 0.25], body.kind(1));
                self.tube([0., 1.495, 0.123], [0.121, 0.027, 0.121], BLACK)
                    .pitch(QUARTER);
                self.rod([0., 1.364, 0.117], [0., 1.364, 0.234], 0.022, timber);
                for s in [-1., 1.] {
                    self.block([0.087 * s, 1.651, 0.], [0.249, 0.032, 0.324], trim)
                        .tilt(-s * 0.532);
                }
            }
            _ => {
                self.tube([-0.03, 0.107, 0.], [0.196, 0.215, 0.196], body.kind(3));
                self.ring([-0.03, 0.211, 0.], [0.198, 0.032, 0.203], body.kind(3))
                    .pitch(QUARTER);
                self.rod([0.054, 0.046, 0.], [0.215, 0.229, 0.], 0.037, body.kind(3));
            }
        }
    }
}
