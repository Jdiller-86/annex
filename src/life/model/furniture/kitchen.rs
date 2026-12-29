use super::*;
impl Model {
    fn faucet(&mut self, z: f32, y: f32, c: Paint) {
        self.tube([0., y + 0.123, z], [0.034, 0.246, 0.034], c);
        self.rod([0., y + 0.237, z], [0., y + 0.237, z + 0.19], 0.034, c);
        self.tube([0., y + 0.205, z + 0.182], [0.038, 0.074, 0.038], c);
        for a in [-0.094, 0.094] {
            self.tube([a, y + 0.025, z], [0.067, 0.054, 0.067], c);
        }
    }
    fn bowl(&mut self, x: f32, z: f32, w: f32, d: f32, y: f32, c: Paint) {
        self.round([x, y, z], [w, 0.015, d], c);
        self.round(
            [x, y + 0.012, z],
            [w - 0.042, 0.015, d - 0.049],
            c.shade(0.49),
        );
        self.tube([x, y + 0.024, z], [0.056, 0.012, 0.056], DARK);
    }
    pub(super) fn kitchen(&mut self, k: Kit) {
        use Form::*;
        let Kit {
            w,
            d,
            body,
            trim,
            timber,
            f,
            loft,
            classic,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let metal = if classic { BRASS } else { CHROME };
        if f == Fridge {
            let h = match k.s {
                Style::Simple => 1.473,
                Style::Arc => 1.74,
                _ => 1.91,
            };
            self.round([0., h * 0.5, -0.061], [w, h, d - 0.122], body.shade(0.84));
            self.block([0., 0.068, 0.], [w - 0.07, 0.13, d - 0.066], INK);
            if loft {
                for side in [-1., 1.] {
                    self.round(
                        [side * w * 0.25, 1.198, z - 0.073],
                        [0.49 * w, 1.394, 0.144],
                        body.kind(3),
                    );
                    self.round(
                        [side * 0.064, 1.082, z + 0.026],
                        [0.042, 0.55, 0.054],
                        metal,
                    );
                }
                self.round([0., 0.273, z - 0.06], [w, 0.423, 0.12], body.kind(3));
                self.block([0., 0.354, z + 0.015], [w * 0.78, 0.037, 0.048], CHROME);
                self.block([-x * 0.5, 1.172, z], [0.251, 0.372, 0.024], INK);
            } else {
                for (pos, height) in [(0.375, 0.596), (0.843, 0.296)] {
                    self.round(
                        [0., h * pos, z - 0.061],
                        [w - 0.018, h * height, 0.128],
                        body,
                    );
                    if k.s == Style::Arc {
                        self.round([-0.196, h * pos, z + 0.024], [0.31, 0.044, 0.041], metal);
                    } else {
                        self.round(
                            [-x + 0.089, h * pos, z + 0.021],
                            [0.034, height * 0.76, 0.046],
                            metal,
                        );
                    }
                }
                self.block(
                    [w * 0.27, h * 0.84, z + 0.005],
                    [0.105, 0.053, 0.009],
                    metal,
                );
                self.block([0.065, h * 0.537, z + 0.012], [0.178, 0.213, 0.007], WHITE)
                    .tilt(-0.09);
                for i in 0..4 {
                    self.block(
                        [0.063, h * 0.567 - i as f32 * 0.025, z + 0.016],
                        [0.11, 0.006, 0.004],
                        INK,
                    );
                }
                self.orb(
                    [0.06, h * 0.537 + 0.098, z + 0.027],
                    [0.043, 0.043, 0.025],
                    Paint(0xc05338, 3),
                );
            }
            return;
        }
        if f == Grill && k.s == Style::Simple {
            self.legs(0.218, 0.211, 0.57, 0.032, 0.06, CHROME);
            self.orb([0., 0.704, 0.], [w * 0.88, 0.618, d * 0.88], body.kind(3));
            self.tube([0., 0.746, 0.], [w * 0.91, 0.065, d * 0.91], INK);
            self.round([0., 1.046, 0.], [0.241, 0.052, 0.068], DARK);
            return;
        }
        let wood = matches!(f, Counter | Island | Sink | Bar);
        self.block([0., 0.065, 0.], [w - 0.073, 0.129, d - 0.066], DARK);
        self.round(
            [0., 0.486, -0.021],
            [w - 0.012, 0.797, d - 0.048],
            if wood { timber } else { body },
        );
        let top = if wood {
            if k.s == Style::Oak {
                timber
            } else if loft {
                Paint(0xa69d94, 4)
            } else {
                CHINA
            }
        } else {
            CHROME
        };
        self.round([0., 0.885, 0.], [w, 0.052, d], top);
        match f {
            Cooker | Grill => {
                let n = if w > 1.2 { 3 } else { 2 };
                self.round([0., 0.435, z - 0.004], [w - 0.081, 0.515, 0.038], INK);
                self.round(
                    [0., 0.427, z + 0.014],
                    [w - 0.159, 0.337, 0.012],
                    GLASS.shade(0.56),
                );
                self.round([0., 0.73, z + 0.027], [w - 0.144, 0.044, 0.062], metal);
                self.buttons([0., 0.811, z - 0.023], n * 2, w - 0.098, metal);
                self.block([0., 0.922, 0.], [w - 0.064, 0.024, d - 0.087], INK);
                if f == Grill {
                    for i in 0..15 {
                        self.block(
                            [w * (i as f32 - 7.) / 17., 0.944, 0.],
                            [0.013, 0.015, d - 0.145],
                            CHROME,
                        );
                    }
                    self.round([0., 1.116, -z + 0.03], [w, 0.412, 0.079], body.kind(3))
                        .pitch(-0.084);
                } else {
                    for j in 0..n {
                        let at = w * ((j as f32 + 0.5) / n as f32 - 0.5);
                        for v in [-1., 1.] {
                            self.tube([at, 0.942, v * 0.202], [0.248, 0.023, 0.248], DARK);
                            self.ring([at, 0.956, v * 0.202], [0.225, 0.015, 0.225], metal);
                            self.tube([at, 0.953, v * 0.202], [0.105, 0.014, 0.105], BLACK);
                            for a in [-0.081, 0.081] {
                                self.block([at, 0.967, v * 0.202 + a], [0.251, 0.015, 0.011], INK);
                            }
                        }
                    }
                    self.round([0., 0.966, -z + 0.039], [w, 0.143, 0.047], body);
                }
            }
            Washer => {
                let count = if k.s == Style::Deluxe { 2 } else { 1 };
                for n in 0..count {
                    let base = n as f32 * 0.914;
                    if n > 0 {
                        self.round([0., base + 0.465, 0.], [w, 0.89, d], body);
                    }
                    self.block(
                        [-0.188, base + 0.788, z - 0.016],
                        [0.36, 0.098, 0.019],
                        DARK,
                    );
                    self.buttons([0.203, base + 0.795, z], 3, 0.32, metal);
                    self.tube([0., base + 0.407, z], [0.527, 0.046, 0.527], metal)
                        .pitch(QUARTER);
                    self.tube(
                        [0., base + 0.407, z + 0.035],
                        [0.422, 0.032, 0.422],
                        GLASS.shade(0.55),
                    )
                    .pitch(QUARTER);
                }
            }
            Dishwasher => {
                self.round(
                    [0., 0.421, z - 0.025],
                    [w - 0.048, 0.65, 0.081],
                    body.kind(3),
                );
                self.round([0., 0.687, z + 0.021], [w * 0.78, 0.051, 0.039], DARK);
                self.buttons([0.22, 0.786, z], 4, 0.266, CHROME);
            }
            _ => {
                let n = if w > 1.25 { 3 } else { 2 };
                let pitch = (w - 0.038) / n as f32;
                for j in 0..n {
                    let at = (j as f32 + 0.5 - n as f32 * 0.5) * pitch;
                    self.round(
                        [at, 0.397, z - 0.016],
                        [pitch - 0.012, 0.547, 0.052],
                        body.kind(1),
                    );
                    self.round(
                        [at, 0.768, z - 0.016],
                        [pitch - 0.012, 0.158, 0.053],
                        body.kind(1),
                    );
                    self.block([at, 0.768, z + 0.019], [pitch * 0.45, 0.019, 0.02], metal);
                    self.buttons([at, 0.609, z + 0.018], 1, 0.15, metal);
                    if classic {
                        self.block(
                            [at, 0.396, z + 0.009],
                            [pitch - 0.12, 0.38, 0.012],
                            body.kind(1).shade(0.88),
                        );
                    }
                }
                if f == Sink {
                    if w > 1.2 {
                        for x in [-0.311, 0.311] {
                            self.bowl(x, 0.039, 0.588, 0.291, 0.913, metal);
                        }
                    } else {
                        self.bowl(0., 0.033, w - 0.22, 0.282, 0.913, CHROME);
                    }
                    self.faucet(-z + 0.057, 0.916, metal);
                } else if f == Bar {
                    self.block([0., 1.013, -z + 0.065], [w, 0.264, 0.063], timber);
                    self.round([0., 1.134, -z + 0.113], [w, 0.065, 0.247], trim);
                    for j in 0..5 {
                        let x = 0.26 + j as f32 * 0.112;
                        let c = finish([10, 5, 13, 4, 7][j]).kind(5);
                        self.tube([x, 1.009, -0.059], [0.078, 0.205, 0.078], c);
                        self.tube([x, 1.146, -0.059], [0.033, 0.122, 0.033], c);
                        self.tube([x, 1.018, -0.059], [0.081, 0.086, 0.081], WHITE);
                    }
                }
            }
        }
    }

    pub(super) fn bath(&mut self, k: Kit, product: Product) {
        use Form::*;
        let Kit {
            w,
            d,
            body,
            trim,
            f,
            classic,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let metal = if classic { BRASS } else { CHROME };
        match f {
            Toilet => {
                self.part(
                    Solid::Taper,
                    [0., 0.209, 0.05],
                    [w * 0.81, 0.409, d * 0.55],
                    CHINA,
                );
                self.orb([0., 0.319, 0.107], [w, 0.241, 0.613], CHINA);
                self.tube([0., 0.433, 0.109], [w, 0.038, 0.602], body.kind(4));
                self.tube(
                    [0., 0.452, 0.109],
                    [w * 0.62, 0.009, 0.368],
                    GLASS.shade(0.59),
                );
                self.ring([0., 0.465, 0.109], [w - 0.019, 0.044, 0.548], CHINA);
                self.round([0., 0.475, -z + 0.134], [w - 0.027, 0.795, 0.241], CHINA);
                self.round([0., 0.868, -z + 0.133], [w, 0.048, 0.252], body.kind(4));
                self.tube([0., 0.899, -z + 0.131], [0.073, 0.014, 0.073], metal);
            }
            Basin => {
                self.round([0., 0.401, 0.], [w * 0.84, 0.778, d * 0.75], body.kind(1));
                self.round([0., 0.806, 0.], [w, 0.112, d], CHINA);
                self.bowl(0., 0.049, w * 0.819, d * 0.624, 0.869, CHINA);
                self.faucet(-z + 0.064, 0.872, metal);
                self.block([0., 0.71, z - 0.029], [w * 0.55, 0.026, 0.032], metal);
            }
            Shower => {
                self.round([0., 0.062, 0.], [w, 0.124, d], CHINA);
                self.block([0., 1.086, -z + 0.036], [w, 2.121, 0.068], body.kind(4));
                self.block(
                    [-x + 0.038, 1.086, 0.],
                    [0.057, 2.118, d],
                    body.kind(4).shade(0.86),
                );
                for sign in [-1., 1.] {
                    self.block(
                        [sign * (x - 0.025), 1.096, z - 0.023],
                        [0.034, 2.147, 0.033],
                        metal,
                    );
                    self.block(
                        [x - 0.022, 1.088, sign * (z - 0.021)],
                        [0.029, 2.151, 0.035],
                        metal,
                    );
                }
                for n in [0.129, 1.16, 2.141] {
                    self.block([x - 0.028, n, 0.], [0.022, 0.026, d], metal);
                }
                self.block([0., 2.147, z - 0.015], [w, 0.034, 0.034], metal);
                for n in 1..=6 {
                    self.block(
                        [0., 0.258 + n as f32 * 0.266, -z + 0.069],
                        [w - 0.06, 0.006, 0.004],
                        CHINA,
                    );
                }
                self.rod(
                    [0., 0.955, -z + 0.115],
                    [0., 2.062, -z + 0.115],
                    0.028,
                    metal,
                );
                self.rod([0., 2.044, -z + 0.115], [0., 2.044, 0.025], 0.028, metal);
                self.tube([0., 2.017, 0.026], [0.252, 0.039, 0.252], metal);
                self.buttons([0., 1.068, -z + 0.102], 2, 0.369, metal);
                self.tube([0., 0.129, 0.], [0.113, 0.014, 0.113], INK);
                if k.s != Style::Simple {
                    self.block([-0.254, 1.334, -z + 0.127], [0.232, 0.041, 0.119], metal);
                    self.tube(
                        [-0.26, 1.428, -z + 0.128],
                        [0.079, 0.152, 0.079],
                        Paint(0xed9b49, 4),
                    );
                }
            }
            Tub => {
                self.legs(x * 0.556, z * 0.472, 0.158, 0.066, 0.034, trim);
                self.part(Solid::Taper, [0., 0.347, 0.], [w, 0.514, d], body.kind(4));
                self.tube([0., 0.598, 0.], [w, 0.068, d], CHINA);
                self.tube(
                    [0., 0.637, 0.],
                    [w - 0.199, 0.016, d - 0.16],
                    Paint(0x8ec1c2, 5),
                );
                self.ring([0., 0.648, 0.], [w - 0.1, 0.018, d - 0.082], CHINA);
                self.faucet(-z + 0.047, 0.628, metal);
            }
            Mirror => {
                let h = if product == Product::TallMirror {
                    1.65
                } else {
                    0.715
                };
                let shape = if k.s == Style::Arc {
                    Solid::Drum
                } else {
                    Solid::Bevel
                };
                self.part(shape, [0., 1.403, -z + 0.045], [w, 0.059, h], trim)
                    .pitch(QUARTER);
                self.part(
                    shape,
                    [0., 1.403, -z + 0.075],
                    [w - 0.069, 0.022, h - 0.064],
                    GLASS,
                )
                .pitch(QUARTER);
            }
            _ => {
                self.rod(
                    [-x, 1.348, -z + 0.111],
                    [x, 1.348, -z + 0.111],
                    0.031,
                    metal,
                );
                for j in [-1., 1.] {
                    self.rod(
                        [j * x * 0.89, 1.348, -z + 0.111],
                        [j * x * 0.89, 1.348, -z],
                        0.033,
                        metal,
                    );
                    self.round(
                        [j * 0.174, 1.052, -z + 0.121],
                        [0.297, 0.626, 0.066],
                        if j > 0. { k.cloth } else { k.pale },
                    );
                    self.block(
                        [j * 0.174, 0.79, -z + 0.157],
                        [0.297, 0.03, 0.005],
                        k.cloth.shade(0.75),
                    );
                }
            }
        }
    }

    pub(super) fn appliance(&mut self, k: Kit) {
        use Form::*;
        let material = k.body.kind(3);
        match k.f {
            Kettle => {
                self.orb([0., 0.116, 0.], [0.258, 0.238, 0.242], material);
                self.rod([0.096, 0.106, 0.], [0.176, 0.199, 0.], 0.061, material);
                self.ring([0., 0.206, 0.], [0.211, 0.028, 0.215], DARK)
                    .pitch(QUARTER);
                self.tube([0., 0.221, 0.], [0.092, 0.021, 0.092], CHROME);
            }
            Coffee => {
                self.round([0., 0.149, -0.071], [0.259, 0.302, 0.129], material);
                self.round([0., 0.268, 0.016], [0.261, 0.09, 0.271], material);
                self.round([0., 0.026, 0.014], [0.262, 0.047, 0.279], INK);
                self.tube([0., 0.223, 0.085], [0.069, 0.048, 0.059], CHROME);
                self.tube([0., 0.102, 0.077], [0.106, 0.11, 0.099], CHINA);
                self.buttons([0.056, 0.266, 0.153], 2, 0.081, CHROME);
                if k.loft {
                    self.tube([0., 0.363, -0.076], [0.13, 0.111, 0.13], GLASS);
                }
            }
            Microwave | Toaster => {
                self.round([0., 0.132, 0.], [0.392, 0.264, 0.329], material);
                if k.f == Microwave {
                    self.round(
                        [-0.037, 0.129, 0.164],
                        [0.277, 0.197, 0.015],
                        GLASS.shade(0.55),
                    );
                    self.buttons([0.142, 0.155, 0.169], 1, 0.025, INK);
                } else {
                    for z in [-0.058, 0.058] {
                        self.round([0., 0.264, z], [0.269, 0.008, 0.045], DARK);
                    }
                }
            }
            Radio | Speaker => {
                self.round([0., 0.132, 0.], [0.367, 0.264, 0.174], k.body.kind(1));
                for v in [-1., 1.] {
                    self.tube([0.094 * v, 0.113, 0.088], [0.138, 0.016, 0.138], INK)
                        .pitch(QUARTER);
                    self.tube([0.094 * v, 0.113, 0.101], [0.067, 0.013, 0.067], DARK)
                        .pitch(QUARTER);
                }
                self.block(
                    [-0.055, 0.22, 0.089],
                    [0.161, 0.022, 0.012],
                    if k.on { BULB } else { BLACK },
                );
            }
            Laptop => {
                self.round([0., 0.023, 0.018], [0.367, 0.029, 0.241], material);
                self.round([0., 0.14, -0.099], [0.365, 0.241, 0.021], material)
                    .pitch(-0.166);
                self.round(
                    [0., 0.141, -0.084],
                    [0.335, 0.205, 0.007],
                    if k.on { k.body.kind(13) } else { BLACK },
                )
                .pitch(-0.166);
                self.block([0., 0.039, 0.002], [0.25, 0.007, 0.111], DARK);
            }
            Phone => {
                self.pad([0., 0.062, 0.], [0.225, 0.11, 0.191], material);
                self.tube([0., 0.121, 0.017], [0.139, 0.009, 0.139], DARK);
                self.pad([0., 0.149, -0.06], [0.294, 0.059, 0.066], INK);
            }
            Turntable | Record => {
                self.round([0., 0.046, 0.], [0.409, 0.094, 0.352], k.timber);
                self.tube([-0.024, 0.101, 0.], [0.314, 0.012, 0.314], BLACK);
                self.tube([-0.024, 0.109, 0.], [0.109, 0.009, 0.109], k.body);
                self.rod([0.158, 0.127, -0.157], [0.073, 0.131, 0.026], 0.015, CHROME);
            }
            ConsoleGame => {
                self.round([0., 0.066, -0.029], [0.341, 0.127, 0.195], material);
                self.round([0., 0.073, 0.069], [0.219, 0.012, 0.01], INK);
                self.pad([0., 0.033, 0.133], [0.134, 0.047, 0.088], DARK);
            }
            Fan => {
                self.tube([0., 0.019, 0.], [0.368, 0.037, 0.368], INK);
                self.tube([0., 0.56, 0.], [0.036, 1.087, 0.036], CHROME);
                self.tube([0., 1.158, 0.], [0.419, 0.103, 0.419], DARK)
                    .pitch(QUARTER);
                for i in 0..5 {
                    let t = i as f32 * TAU / 5.;
                    self.pad(
                        [0.11 * t.cos(), 1.158 + 0.11 * t.sin(), 0.051],
                        [0.17, 0.073, 0.028],
                        k.body,
                    )
                    .tilt(t + 0.212);
                }
            }
            _ => unreachable!(),
        }
    }
}
