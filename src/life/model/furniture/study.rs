use super::*;
impl Model {
    pub(super) fn equipment(&mut self, k: Kit, product: Product) {
        use Form::*;
        let Kit {
            w,
            d,
            timber,
            trim,
            body,
            f,
            on,
            ..
        } = k;
        let screen = if on {
            Paint(0x6198b1, 13)
        } else {
            Paint(0x1d2430, 5)
        };
        match f {
            Computer => {
                self.legs(w * 0.425, d * 0.37, 0.747, 0.043, 0.009, trim);
                self.round([0., 0.74, 0.], [w, 0.057, d], timber);
                let n = if product == Product::Coder { 2 } else { 1 };
                let at = if n == 2 { 0.348 } else { 0. };
                for j in 0..n {
                    let x = if j == 1 { at } else { -at };
                    self.round([x, 0.782, -0.091], [0.221, 0.025, 0.121], INK);
                    self.block([x, 0.886, -0.117], [0.038, 0.23, 0.04], CHROME);
                    self.round([x, 1.089, -0.104], [0.664, 0.397, 0.045], INK);
                    self.block([x, 1.089, -0.08], [0.624, 0.353, 0.007], screen);
                }
                self.round([0., 0.78, 0.109], [0.376, 0.019, 0.135], DARK);
                for j in 0..4 {
                    self.block(
                        [0., 0.795, 0.065 + j as f32 * 0.027],
                        [0.334, 0.014, 0.016],
                        CHROME,
                    );
                }
                self.orb([0.255, 0.792, 0.103], [0.063, 0.043, 0.101], INK);
                if on {
                    self.lamp([0., 1.14, 0.135], 0.19);
                }
            }
            Television | Projector => {
                let h = w * 0.51;
                let base = if f == Projector { 0.83 } else { 0.64 };
                self.round([0., 0.265, 0.], [w, 0.41, d], body.kind(1));
                self.block([0., 0.277, d * 0.5], [w - 0.108, 0.251, 0.024], DARK);
                self.round([0., 0.489, 0.], [w + 0.041, 0.056, d + 0.012], timber);
                self.round([0., 0.54, 0.], [w * 0.36, 0.048, 0.202], INK);
                self.block([0., base - 0.04, -0.036], [0.088, base - 0.42, 0.081], INK);
                self.round([0., base + h * 0.5, 0.], [w - 0.021, h, 0.079], INK);
                self.block(
                    [0., base + h * 0.5, 0.043],
                    [w - 0.079, h - 0.059, 0.009],
                    screen,
                );
                self.block(
                    [0.28, 0.4, d * 0.5 + 0.022],
                    [0.028, 0.011, 0.01],
                    if on { BULB } else { DARK },
                );
                if on {
                    self.lamp([0., base + 0.32, 0.33], 0.285);
                }
            }
            Fireplace => {
                self.round([0., 0.52, 0.], [w - 0.12, 1.04, d - 0.1], body.kind(4));
                self.round([0., 0.531, d * 0.5 - 0.048], [w * 0.68, 0.691, 0.053], INK);
                self.round([0., 1.048, 0.], [w, 0.103, d], trim);
                self.round([0., 0.087, 0.], [w, 0.173, d], CHROME);
                for layer in 0..3 {
                    let x = w * 0.186 * (layer as f32 - 1.);
                    self.rod(
                        [x - 0.16, 0.23, d * 0.5 - 0.024],
                        [x + 0.14, 0.253, d * 0.5 - 0.034],
                        0.09,
                        WALNUT,
                    );
                    if on {
                        self.orb(
                            [x, 0.375, d * 0.5],
                            [0.112, 0.198 + 0.081 * layer as f32, 0.071],
                            Paint(0xff9433, 7),
                        )
                        .tilt(0.16);
                    }
                }
                if on {
                    self.lamp([0., 0.411, d * 0.5 + 0.17], 1.16);
                }
            }
            _ => {
                for n in 0..3 {
                    let t = n as f32 * TAU / 3.;
                    let r = w * 0.514;
                    self.rod([r * t.cos(), 0., r * t.sin()], [0., 1.255, 0.], 0.026, trim);
                }
                if f == Camera {
                    self.round([0., 1.308, 0.], [0.252, 0.158, 0.124], body);
                    self.tube([0., 1.313, 0.107], [0.126, 0.161, 0.126], INK)
                        .pitch(QUARTER);
                    self.tube([0., 1.313, 0.189], [0.111, 0.01, 0.111], GLASS)
                        .pitch(QUARTER);
                } else {
                    self.rod([0., 1.178, -0.313], [0., 1.562, 0.358], 0.143, body.kind(3));
                    self.rod([0., 1.534, 0.3185], [0., 1.594, 0.412], 0.168, INK);
                }
            }
        }
    }
    pub(super) fn maker(&mut self, k: Kit) {
        use Form::*;
        let Kit {
            w,
            d,
            body,
            trim,
            f,
            loft,
            timber,
            ..
        } = k;
        match f {
            Easel => {
                for sign in [-1., 1.] {
                    self.beam(
                        [sign * 0.396, 0., 0.255],
                        [sign * 0.079, 1.775, -0.065],
                        0.049,
                        timber,
                    );
                }
                self.beam([0., 0., -0.383], [0., 1.69, -0.05], 0.052, timber);
                self.block([0., 0.658, 0.195], [0.836, 0.052, 0.17], timber);
                self.round([0., 1.133, 0.109], [0.667, 0.897, 0.041], body.kind(13))
                    .pitch(-0.161);
                self.block([0., 1.586, 0.037], [0.148, 0.039, 0.038], trim);
                self.tube([0.339, 0.742, 0.223], [0.107, 0.162, 0.107], CHINA);
                for n in 0..4 {
                    self.rod(
                        [0.338, 0.746, 0.222],
                        [0.316 + 0.019 * n as f32, 0.968, 0.189],
                        0.009,
                        finish(3 + n),
                    );
                }
            }
            Piano => {
                let grand = k.s == Style::Deluxe;
                let h = if grand {
                    0.823
                } else if k.s == Style::Studio {
                    0.73
                } else {
                    1.23
                };
                self.legs(w * 0.42, d * 0.38, 0.73, 0.067, 0.013, trim);
                self.round([0., h - 0.053, 0.], [w, 0.102, d], body.kind(6));
                if grand {
                    self.round([0., 1.119, -0.033], [w, 0.067, d - 0.244], body.kind(6))
                        .tilt(0.317);
                    self.rod(
                        [w * 0.3185, h, 0.079],
                        [w * 0.334, 1.327, 0.079],
                        0.038,
                        timber,
                    );
                    for j in 0..16 {
                        self.block(
                            [-0.74 + j as f32 * 0.092, h + 0.01, -0.113],
                            [0.012, 0.011, 1.36],
                            BRASS,
                        );
                    }
                } else if k.s != Style::Studio {
                    self.round([0., 0.764, -0.114], [w, 0.864, d - 0.263], body.kind(1));
                }
                self.block([0., 0.693, d * 0.5 - 0.112], [w, 0.101, 0.223], INK);
                self.block([0., 0.762, d * 0.5 - 0.09], [w * 0.9, 0.035, 0.166], CHINA);
                for n in 0..35 {
                    let x = w * ((n as f32 + 0.5) / 35. - 0.5) * 0.892;
                    if n % 7 != 2 && n % 7 != 6 {
                        self.block([x, 0.793, d * 0.5 - 0.129], [0.019, 0.031, 0.105], BLACK);
                    }
                }
                self.round([0., 0.915, d * 0.5 - 0.244], [0.309, 0.245, 0.014], WHITE)
                    .pitch(-0.2);
            }
            Guitar | Violin => {
                let s = if f == Violin { 0.64 } else { 1. };
                self.tube([0., 0.029, 0.], [0.376, 0.055, 0.356], DARK);
                self.rod([0., 0., -0.063], [0., 0.783 * s, -0.063], 0.028, INK);
                self.orb(
                    [0., s * 0.27, 0.],
                    [0.395 * s, 0.384 * s, 0.131],
                    body.kind(1),
                );
                self.orb(
                    [0., s * 0.49, 0.],
                    [0.293 * s, 0.277 * s, 0.123],
                    body.kind(1),
                );
                self.block(
                    [0., 0.727 * s, 0.024],
                    [0.064 * s, 0.693 * s, 0.048],
                    WALNUT,
                );
                self.tube(
                    [0., 0.413 * s, 0.057],
                    [0.112 * s, 0.024, 0.112 * s],
                    if loft { CHROME } else { INK },
                )
                .pitch(QUARTER);
                self.round(
                    [0., 1.089 * s, 0.018],
                    [0.116 * s, 0.213 * s, 0.063],
                    body.kind(1),
                );
                for n in 0..4 {
                    self.block(
                        [-0.022 + 0.014 * n as f32, 0.687 * s, 0.069],
                        [0.0025, 0.834 * s, 0.003],
                        CHROME,
                    );
                }
            }
            Drum => {
                self.tube([0., 0.305, 0.266], [0.601, 0.525, 0.601], body)
                    .pitch(QUARTER);
                self.tube([0., 0.305, 0.536], [0.571, 0.029, 0.571], CHINA)
                    .pitch(QUARTER);
                for s in [-1., 1.] {
                    self.rod(
                        [0.433 * s, 0., -0.217],
                        [0.433 * s, 1.028, -0.217],
                        0.028,
                        CHROME,
                    );
                    self.tube(
                        [0.433 * s, 0.596, -0.217],
                        [0.365, 0.316, 0.365],
                        body.kind(3),
                    );
                    self.tube([0.433 * s, 0.755, -0.217], [0.372, 0.026, 0.372], WHITE);
                    self.tube([0.433 * s, 1.037, -0.217], [0.431, 0.032, 0.431], BRASS)
                        .tilt(s * 0.156);
                }
            }
            _ => {
                self.legs(w * 0.411, d * 0.376, 0.807, 0.076, 0.012, trim);
                self.round([0., 0.801, 0.], [w, 0.089, d], timber);
                if f == Machine {
                    self.round([0.157, 1.004, 0.], [0.141, 0.326, 0.159], body);
                    self.round([0., 1.129, 0.], [0.451, 0.122, 0.154], body);
                    self.rod([-0.151, 0.85, 0.], [-0.151, 1.09, 0.], 0.017, CHROME);
                    self.tube([0.134, 1.261, 0.], [0.081, 0.152, 0.081], WALNUT);
                } else {
                    self.block([0., 1.249, -d * 0.46], [w, 0.845, 0.073], body.kind(1));
                    for n in 0..6 {
                        let x = w * (n as f32 / 7. - 0.35);
                        self.block([x, 1.347, -d * 0.396], [0.034, 0.377, 0.033], WALNUT);
                        self.block([x, 1.524, -d * 0.396], [0.137, 0.073, 0.053], CHROME);
                    }
                    self.round([w * 0.243, 0.942, 0.112], [0.297, 0.142, 0.183], INK);
                }
            }
        }
    }
}
