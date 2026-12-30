//! Kitchens, bathrooms and small machines.
use super::*;
use Cut::*;

impl Model {
    fn faucet(&mut self, x: f32, z: f32, y: f32, k: &Kit) {
        let c = k.metal();
        self.tube([x, y + 0.012, z], [0.055, 0.024, 0.055], c);
        // The spout bends over in a swan's neck.
        self.rod([x, y, z], [x, y + 0.20, z], 0.022, c);
        let from = self.parts.len();
        self.part(Solid::Bow, [0., 0., 0.], [0.15, 0.075, 0.022], c);
        self.transform(
            from,
            Vec3::ZERO,
            yaw(QUARTER),
            vec3(x, y + 0.235, z + 0.064),
        );
        self.tube([x, y + 0.185, z + 0.128], [0.024, 0.05, 0.024], c);
        for a in [-1., 1.] {
            self.tube([x + a * 0.085, y + 0.018, z], [0.034, 0.036, 0.034], c);
            if k.classic {
                self.rod(
                    [x + a * 0.085 - 0.03, y + 0.045, z],
                    [x + a * 0.085 + 0.03, y + 0.045, z],
                    0.012,
                    CHINA,
                );
                self.rod(
                    [x + a * 0.085, y + 0.045, z - 0.03],
                    [x + a * 0.085, y + 0.045, z + 0.03],
                    0.012,
                    CHINA,
                );
            } else {
                self.rod(
                    [x + a * 0.085, y + 0.042, z],
                    [x + a * 0.13, y + 0.052, z + 0.01],
                    0.012,
                    c,
                );
            }
        }
    }
    fn bowl(&mut self, x: f32, z: f32, w: f32, d: f32, y: f32, c: Paint) {
        for a in [-1., 1.] {
            self.round([x + a * (w * 0.5 - 0.010), y, z], [0.022, 0.014, d], c);
            self.round([x, y, z + a * (d * 0.5 - 0.010)], [w, 0.014, 0.022], c);
        }
        self.block(
            [x, y - 0.002, z],
            [w - 0.03, 0.006, d - 0.03],
            c.shade(0.55),
        );
        self.block(
            [x, y, z - d * 0.5 + 0.035],
            [w - 0.04, 0.005, 0.035],
            c.shade(0.38),
        );
        self.tube([x, y + 0.002, z], [0.056, 0.006, 0.056], CHROME.shade(0.8));
    }
    /// The slab over a row of cupboards, `h` to its upper face.
    fn worktop(&mut self, k: &Kit, h: f32, w: f32, d: f32) {
        let c = match k.pick(
            &[Planks, Stone, Tiles, Metal],
            match k.s {
                Style::Oak | Style::Reed => Planks,
                Style::Simple => Bare,
                _ => Stone,
            },
        ) {
            Planks => k.timber.shade(1.12),
            Metal => CHROME.part(1),
            Bare => Paint(0xe9e4d8, 0).part(1),
            _ => Paint(if k.loft { 0x8f8c88 } else { 0xe9e4da }, 19).part(1),
        };
        let p = self.round([0., h - 0.018, 0.], [w, 0.038, d], c);
        if c.1 == 19 {
            p.extra = k.stone();
        }
    }
    /// Cupboards along the front of a kitchen unit.
    fn cupboards(&mut self, k: &Kit, w: f32, d: f32, drawers: bool, back: bool) {
        let c = k.body.kind(if k.has(Planks) || k.s == Style::Oak {
            1
        } else {
            0
        });
        let z = d * 0.5;
        self.block([0., 0.05, -0.02], [w - 0.03, 0.10, d - 0.10], DARK);
        self.round([0., 0.485, 0.], [w - 0.006, 0.775, d - 0.04], c.shade(0.93));
        let n = (w / 0.47).round().max(1.) as i32;
        let each = (w - 0.02) / n as f32;
        for side in if back { &[1., -1.][..] } else { &[1.] } {
            let from = self.parts.len();
            for j in 0..n {
                let at = (j as f32 + 0.5 - n as f32 * 0.5) * each;
                if k.has(Drawers) && j == 0 {
                    for (y, h) in [(0.235, 0.24), (0.485, 0.24), (0.735, 0.24)] {
                        self.drawer(k, [at, y, z - 0.012], each - 0.012, h, c);
                    }
                } else if drawers {
                    self.drawer(k, [at, 0.785, z - 0.012], each - 0.012, 0.15, c);
                    self.door(k, [at, 0.40, z - 0.012], each - 0.012, 0.58, c, j % 2 == 0);
                } else {
                    self.door(k, [at, 0.485, z - 0.012], each - 0.012, 0.75, c, j % 2 == 0);
                }
            }
            if *side < 0. {
                self.transform(from, Vec3::ZERO, yaw(PI), Vec3::ZERO);
            }
        }
    }
    fn fridge(&mut self, k: &Kit) {
        let Kit { w, d, body, .. } = *k;
        let (x, z) = (w * 0.5, d * 0.5);
        let small = k.has(Low);
        let h = if small {
            0.86
        } else {
            match k.s {
                Style::Simple => 1.47,
                Style::Arc => 1.66,
                _ => 1.90,
            }
        };
        let skin = if k.has(Metal) || k.s == Style::Loft {
            body.kind(3)
        } else {
            body.kind(4)
        };
        let handle = k.metal();
        self.block([0., 0.045, 0.], [w - 0.06, 0.09, d - 0.10], DARK);
        self.round(
            [0., h * 0.5 + 0.03, -0.05],
            [w, h - 0.06, d - 0.10],
            skin.shade(0.88),
        );
        if k.has(Glass) {
            // A shop fridge with its door full of bottles.
            self.block(
                [0., h * 0.5 + 0.03, z - 0.10],
                [w - 0.09, h - 0.22, 0.02],
                Paint(0xeef3f3, 0),
            );
            for j in 0..4 {
                let y = 0.20 + j as f32 * (h - 0.36) / 4.;
                self.block([0., y - 0.01, z - 0.07], [w - 0.10, 0.012, 0.07], CHROME);
                for i in 0..6 {
                    let at = (i as f32 - 2.5) * (w - 0.14) / 6.;
                    let c = finish([27, 4, 13, 28, 26, 9][(i + j * 2) % 6]).kind(5);
                    self.tube([at, y + 0.09, z - 0.06], [0.055, 0.18, 0.055], c);
                    self.tube([at, y + 0.20, z - 0.06], [0.022, 0.05, 0.022], WHITE);
                }
            }
            self.block(
                [0., h * 0.5 + 0.03, z - 0.012],
                [w - 0.10, h - 0.22, 0.008],
                GLASS,
            );
            for a in [-1., 1.] {
                self.round(
                    [a * (x - 0.03), h * 0.5 + 0.03, z - 0.01],
                    [0.06, h - 0.10, 0.04],
                    skin,
                );
                self.round(
                    [0., h * 0.5 + 0.03 + a * (h * 0.5 - 0.075), z - 0.01],
                    [w - 0.02, 0.08, 0.04],
                    skin,
                );
            }
            self.round([-x + 0.075, h * 0.55, z + 0.03], [0.02, 0.5, 0.02], handle);
            return;
        }
        if k.has(Doors) || w > 1.2 {
            // French doors over a freezer drawer.
            for a in [-1., 1.] {
                self.pad(
                    [a * w * 0.25, h * 0.655, z - 0.055],
                    [w * 0.5 - 0.005, h * 0.64, 0.10],
                    skin,
                );
                self.round(
                    [a * 0.045, h * 0.62, z + 0.032],
                    [0.022, 0.56, 0.022],
                    handle,
                );
                for b in [-1., 1.] {
                    self.block(
                        [a * 0.045, h * 0.62 + b * 0.24, z + 0.012],
                        [0.016, 0.016, 0.04],
                        handle,
                    );
                }
            }
            self.pad([0., 0.36, z - 0.055], [w, 0.50, 0.10], skin);
            self.round([0., 0.54, z + 0.032], [w * 0.7, 0.022, 0.022], handle);
            self.round([-w * 0.27, h * 0.70, z - 0.002], [0.20, 0.30, 0.014], DARK);
            self.block(
                [-w * 0.27, h * 0.755, z + 0.006],
                [0.12, 0.03, 0.004],
                Paint(0x8fd0e6, 7),
            );
            return;
        }
        let split = if small {
            1.
        } else if k.has(Wide) {
            0.36
        } else {
            0.70
        };
        let doors: &[(f32, f32)] = if split == 1. {
            &[(0.06, 1.)]
        } else {
            &[(0.05, split), (split + 0.004, 1.)]
        };
        for &(a, b) in doors {
            let (y, tall) = ((a + b) * 0.5 * h, (b - a) * h);
            if k.s == Style::Arc {
                // Rounded like an old car, with a chrome lever.
                self.pad([0., y, z - 0.065], [w + 0.004, tall, 0.15], skin);
                self.pad(
                    [0., y, z - 0.03],
                    [w - 0.09, tall - 0.09, 0.10],
                    skin.shade(1.03),
                );
                self.round([-x + 0.10, y, z + 0.035], [0.035, 0.17, 0.026], handle);
                self.orb([-x + 0.10, y + 0.08, z + 0.03], [0.05, 0.05, 0.03], handle);
            } else {
                self.round([0., y, z - 0.05], [w - 0.002, tall - 0.004, 0.09], skin);
                self.round(
                    [-x + 0.065, y - tall * 0.05, z + 0.022],
                    [0.018, (tall * 0.5).min(0.46), 0.022],
                    handle,
                );
            }
        }
        if k.s == Style::Arc {
            self.block([0.06, h * 0.86, z + 0.022], [0.22, 0.025, 0.006], handle);
            self.part(
                Solid::Pad,
                [0., h - 0.02, -0.04],
                [w - 0.01, 0.10, d - 0.10],
                skin,
            );
        }
        if !k.has(Metal) && !small {
            // A shopping list, a drawing and a few magnets.
            self.block([0.07, h * 0.56, z - 0.003], [0.13, 0.18, 0.003], WHITE)
                .tilt(-0.06);
            for i in 0..5 {
                self.block(
                    [0.06, h * 0.56 + 0.055 - i as f32 * 0.024, z],
                    [0.085, 0.004, 0.002],
                    INK,
                )
                .tilt(-0.06);
            }
            self.picture([0.21, h * 0.47, z - 0.002], 0.13, 0.13, body, 7);
            for (a, b, c) in [(0.07, 0.605, 27), (0.21, 0.505, 25), (0.16, 0.62, 14)] {
                self.orb(
                    [a, h * b, z + 0.004],
                    [0.026, 0.026, 0.014],
                    finish(c).kind(4),
                );
            }
        }
    }
    fn cooker(&mut self, k: &Kit) {
        let Kit { w, d, body, .. } = *k;
        let z = d * 0.5;
        let metal = k.metal();
        let skin = if k.has(Metal) || k.s == Style::Loft {
            body.kind(3)
        } else {
            body.kind(4)
        };
        self.block([0., 0.05, 0.], [w - 0.06, 0.10, d - 0.08], DARK);
        self.round([0., 0.49, -0.01], [w, 0.79, d - 0.03], skin);
        let ovens = if w > 1.2 { 2 } else { 1 };
        for i in 0..ovens {
            let each = w / ovens as f32;
            let at = (i as f32 + 0.5 - ovens as f32 * 0.5) * each;
            let rows: &[(f32, f32)] = if k.classic {
                &[(0.265, 0.26), (0.55, 0.26)]
            } else {
                &[(0.41, 0.52)]
            };
            for &(y, tall) in rows {
                self.round(
                    [at, y, z - 0.02],
                    [each - 0.05, tall, 0.035],
                    skin.shade(0.96),
                );
                if k.classic {
                    self.ring(
                        [at, y, z],
                        [each * 0.40, 0.012, tall * 0.7],
                        skin.shade(0.8),
                    )
                    .pitch(QUARTER);
                } else {
                    self.round(
                        [at, y - 0.02, z - 0.002],
                        [each - 0.16, tall * 0.55, 0.008],
                        Paint(0x20242a, 5),
                    );
                    self.block(
                        [at, y - 0.02, z - 0.001],
                        [each - 0.18, 0.006, 0.008],
                        CHROME,
                    );
                }
                self.rod(
                    [at - each * 0.36, y + tall * 0.40, z + 0.03],
                    [at + each * 0.36, y + tall * 0.40, z + 0.03],
                    0.02,
                    metal,
                );
                for a in [-0.32, 0.32] {
                    self.block(
                        [at + a * each, y + tall * 0.40, z + 0.012],
                        [0.014, 0.014, 0.036],
                        metal,
                    );
                }
            }
        }
        // The control strip.
        self.round(
            [0., 0.80, z - 0.01],
            [w - 0.02, 0.10, 0.03],
            if k.loft { INK } else { skin.shade(0.94) },
        );
        let n = (w / 0.13) as i32;
        for i in 0..n {
            let at = (i as f32 + 0.5 - n as f32 * 0.5) * (w - 0.12) / n as f32;
            self.tube(
                [at, 0.80, z + 0.018],
                [0.042, 0.03, 0.042],
                if k.loft { CHROME } else { DARK },
            )
            .pitch(QUARTER);
            self.block([at, 0.812, z + 0.035], [0.005, 0.018, 0.003], WHITE);
        }
        self.round(
            [0., 0.888, 0.],
            [w, 0.030, d],
            if k.classic { skin } else { CHROME },
        );
        let cols = (w / 0.40).round().max(2.) as i32;
        let glass = k.has(Glass) || k.s == Style::Deluxe;
        if glass {
            self.round(
                [0., 0.906, 0.015],
                [w - 0.05, 0.010, d - 0.10],
                Paint(0x17191d, 4),
            );
        }
        for i in 0..cols {
            for b in [-1., 1.] {
                let (at, v) = (
                    (i as f32 + 0.5 - cols as f32 * 0.5) * (w - 0.08) / cols as f32,
                    b * d * 0.215 + 0.015,
                );
                let s = if (i + i32::from(b > 0.)) % 2 == 0 {
                    0.24
                } else {
                    0.19
                };
                if glass {
                    for q in [1., 0.62] {
                        self.ring(
                            [at, 0.912, v],
                            [s * q, 0.003, s * q],
                            if k.on && i == 0 && b > 0. {
                                Paint(0xff5a2a, 7)
                            } else {
                                Paint(0x6b6f75, 0)
                            },
                        );
                    }
                } else if k.classic {
                    self.part(
                        Solid::Dome,
                        [at, 0.93, v],
                        [s * 1.25, 0.06, s * 1.25],
                        CHROME,
                    );
                    self.part(Solid::Bow, [at, 0.965, v], [0.08, 0.03, 0.012], DARK);
                } else {
                    self.tube([at, 0.908, v], [s * 0.45, 0.02, s * 0.45], DARK);
                    self.tube([at, 0.920, v], [s * 0.30, 0.012, s * 0.30], BLACK);
                    for t in [0., QUARTER] {
                        self.round([at, 0.934, v], [s, 0.012, 0.012], INK).turn(t);
                    }
                    self.ring([at, 0.930, v], [s * 0.96, 0.012, s * 0.96], INK);
                }
            }
        }
        if !k.has(Low) {
            self.round([0., 0.99, -z + 0.03], [w, 0.18, 0.04], skin);
            if !k.classic {
                self.block([0., 1.0, -z + 0.052], [0.20, 0.06, 0.006], BLACK);
                self.block(
                    [0., 1.0, -z + 0.056],
                    [0.10, 0.028, 0.003],
                    Paint(0x7fe0a4, if k.on { 7 } else { 0 }),
                );
            }
        }
        if k.has(Pulls) || k.classic {
            // A kettle and a pan left on the hob.
            self.orb(
                [-w * 0.22, 1.02, 0.02],
                [0.17, 0.14, 0.17],
                k.accent(1).kind(4),
            );
            self.part(
                Solid::Bow,
                [-w * 0.22, 1.10, 0.02],
                [0.15, 0.10, 0.014],
                DARK,
            );
        }
        self.block([w * 0.2, 0.62, z + 0.035], [0.17, 0.20, 0.008], k.accent(0));
    }
    pub(super) fn kitchen(&mut self, k: Kit) {
        use Form as F;
        let Kit {
            w,
            d,
            body,
            timber,
            f,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        match f {
            F::Fridge => self.fridge(&k),
            F::Cooker => self.cooker(&k),
            F::Grill => self.grill(&k),
            F::Washer => {
                let n = if k.s == Style::Deluxe { 2 } else { 1 };
                let skin = body.kind(4);
                for i in 0..n {
                    let base = i as f32 * 0.90;
                    self.round([0., base + 0.465, 0.], [w, 0.87, d - 0.02], skin);
                    self.block([0., base + 0.022, 0.], [w - 0.07, 0.044, d - 0.08], DARK);
                    self.round(
                        [0., base + 0.81, z - 0.006],
                        [w - 0.03, 0.12, 0.016],
                        skin.shade(0.94),
                    );
                    self.round(
                        [-w * 0.29, base + 0.81, z + 0.004],
                        [w * 0.30, 0.07, 0.008],
                        skin.shade(0.86),
                    );
                    self.tube(
                        [w * 0.05, base + 0.81, z + 0.012],
                        [0.07, 0.03, 0.07],
                        CHROME,
                    )
                    .pitch(QUARTER);
                    self.block(
                        [w * 0.26, base + 0.81, z + 0.004],
                        [0.14, 0.042, 0.006],
                        if k.on { Paint(0x8fe0d0, 7) } else { BLACK },
                    );
                    self.ring([0., base + 0.42, z + 0.006], [0.50, 0.05, 0.50], CHROME)
                        .pitch(QUARTER);
                    self.tube(
                        [0., base + 0.42, z - 0.004],
                        [0.44, 0.02, 0.44],
                        Paint(0x2b3138, 0),
                    )
                    .pitch(QUARTER);
                    for j in 0..6 {
                        // Washing going round.
                        let t = j as f32 * 1.05 + 0.4;
                        self.orb(
                            [0.10 * t.cos(), base + 0.38 + 0.08 * t.sin(), z + 0.008],
                            [0.15, 0.12, 0.02],
                            k.accent(j),
                        );
                    }
                    self.part(
                        Solid::Dome,
                        [0., base + 0.42, z + 0.014],
                        [0.41, 0.05, 0.41],
                        GLASS,
                    )
                    .pitch(QUARTER);
                }
                if n == 1 {
                    self.part(
                        Solid::Basin,
                        [-0.12, 1.0, 0.],
                        [0.42, 0.18, 0.32],
                        Paint(0xc99f68, 20),
                    )
                    .extra = 23.;
                    self.pad([-0.12, 1.08, 0.], [0.34, 0.12, 0.25], k.pale);
                    self.round([0.28, 0.99, -0.08], [0.12, 0.17, 0.07], k.accent(0).kind(4));
                }
            }
            F::Dishwasher => {
                let skin = if k.loft || k.has(Metal) {
                    body.kind(3)
                } else {
                    body.kind(4)
                };
                self.block([0., 0.05, 0.], [w - 0.04, 0.10, d - 0.08], DARK);
                self.round(
                    [0., 0.485, -0.01],
                    [w - 0.004, 0.77, d - 0.05],
                    skin.shade(0.9),
                );
                self.round([0., 0.45, z - 0.025], [w - 0.012, 0.66, 0.04], skin);
                self.round(
                    [0., 0.82, z - 0.025],
                    [w - 0.012, 0.07, 0.04],
                    if k.classic { skin } else { DARK },
                );
                if k.has(Beaded) {
                    for i in 0..18 {
                        self.round(
                            [(i as f32 - 8.5) * w * 0.05, 0.43, z - 0.004],
                            [0.016, 0.52, 0.012],
                            skin.shade(0.78),
                        );
                    }
                    for a in [-1., 1.] {
                        self.round([a * w * 0.455, 0.43, z], [0.052, 0.536, 0.019], skin);
                        self.round([0., 0.43 + a * 0.268, z], [w * 0.96, 0.042, 0.019], skin);
                    }
                }
                self.round(
                    [0., 0.71, z + 0.018],
                    [w * if k.has(Pulls) { 0.44 } else { 0.82 }, 0.02, 0.022],
                    k.metal(),
                );
                for i in 0..5 {
                    self.orb(
                        [w * 0.12 + i as f32 * 0.055, 0.82, z - 0.002],
                        [0.018, 0.018, 0.008],
                        if k.on && i == 0 {
                            Paint(0x7fe0a4, 7)
                        } else {
                            CHROME
                        },
                    );
                }
                self.worktop(&k, 0.91, w, d);
            }
            _ => {
                self.cupboards(&k, w, d, f != F::Sink, f == F::Island);
                let over = if f == F::Island { 0.05 } else { 0.0 };
                self.worktop(&k, 0.91, w + over, d + over * 0.6);
                match f {
                    F::Sink => {
                        let back = -z + 0.075;
                        if k.has(Wide) || w > 1.2 {
                            for a in [-1., 1.] {
                                self.bowl(a * 0.27, 0.03, 0.46, d - 0.24, 0.912, CHROME);
                            }
                            self.faucet(0., back, 0.91, &k);
                        } else if k.classic {
                            // A deep china sink proud of the cupboards.
                            self.round([0., 0.80, 0.05], [w * 0.74, 0.235, d - 0.10], CHINA);
                            self.bowl(0., 0.045, w * 0.70, d - 0.17, 0.918, CHINA);
                            self.faucet(0., back, 0.91, &k);
                        } else {
                            self.bowl(-0.10, 0.03, w * 0.56, d - 0.20, 0.912, CHROME);
                            for i in 0..6 {
                                self.block(
                                    [w * 0.22 + i as f32 * 0.035, 0.912, 0.03],
                                    [0.008, 0.005, d - 0.22],
                                    CHROME.shade(0.85),
                                );
                            }
                            for i in 0..3 {
                                self.tube(
                                    [w * 0.25 + i as f32 * 0.05, 1.00, 0.],
                                    [0.19, 0.012, 0.19],
                                    CHINA,
                                )
                                .tilt(QUARTER - 0.22);
                            }
                            self.faucet(-0.10, back, 0.91, &k);
                        }
                        self.tube(
                            [x - 0.09, 0.98, back],
                            [0.05, 0.14, 0.05],
                            k.accent(0).kind(5),
                        );
                    }
                    F::Bar => {
                        // A raised counter with a footrail and a shelf of bottles.
                        for a in [-1., 1.] {
                            self.round(
                                [a * (x - 0.035), 0.98, z - 0.06],
                                [0.05, 0.16, 0.09],
                                timber,
                            );
                        }
                        self.round([0., 1.07, z - 0.08], [w + 0.03, 0.045, 0.28], timber);
                        self.rod(
                            [-x + 0.05, 0.17, z + 0.045],
                            [x - 0.05, 0.17, z + 0.045],
                            0.028,
                            k.metal(),
                        );
                        self.block(
                            [0., 1.20, -z + 0.03],
                            [w - 0.05, 0.55, 0.02],
                            timber.shade(0.7),
                        );
                        for (j, y) in [0.96, 1.23].into_iter().enumerate() {
                            if j > 0 {
                                self.round(
                                    [0., y - 0.01, -z + 0.09],
                                    [w - 0.06, 0.02, 0.12],
                                    timber,
                                );
                            }
                            for i in 0..(w / 0.13) as i32 {
                                let at = (i as f32 + 0.5) * 0.128 - x + 0.06;
                                let c = finish(
                                    [10, 5, 13, 4, 7, 27, 12][((i * 3 + j as i32) % 7) as usize],
                                )
                                .kind(5);
                                let tall = 0.16 + 0.04 * k.chance((i + 20 * j as i32) as u32);
                                self.tube([at, y + tall * 0.5, -z + 0.09], [0.07, tall, 0.07], c);
                                self.tube(
                                    [at, y + tall + 0.035, -z + 0.09],
                                    [0.026, 0.08, 0.026],
                                    c,
                                );
                                self.tube(
                                    [at, y + tall * 0.45, -z + 0.09],
                                    [0.0725, tall * 0.4, 0.0725],
                                    k.pale.kind(0),
                                );
                            }
                        }
                        self.tube([-x + 0.25, 1.17, z - 0.08], [0.09, 0.16, 0.09], CHROME);
                        for i in 0..3 {
                            let at = 0.1 + i as f32 * 0.12;
                            self.part(
                                Solid::Cone,
                                [at, 1.18, z - 0.08],
                                [0.085, 0.07, 0.085],
                                GLASS,
                            )
                            .pitch(PI);
                            self.tube([at, 1.12, z - 0.08], [0.009, 0.07, 0.009], GLASS);
                            self.tube([at, 1.095, z - 0.08], [0.06, 0.006, 0.06], GLASS);
                        }
                    }
                    F::Island if k.has(Open) || k.has(Wide) => {
                        self.part(
                            Solid::Basin,
                            [-w * 0.22, 0.965, 0.],
                            [0.32, 0.11, 0.32],
                            timber,
                        );
                        for i in 0..6 {
                            let t = i as f32 * 1.05;
                            self.orb(
                                [-w * 0.22 + 0.08 * t.cos(), 1.0, 0.08 * t.sin()],
                                [0.09; 3],
                                finish([4, 26, 25][i % 3]).kind(4),
                            );
                        }
                    }
                    _ => {}
                }
                if matches!(f, F::Counter) {
                    // What lives on a worktop.
                    match k.seed % 4 {
                        0 => {
                            self.round(
                                [-w * 0.2, 0.93, -0.02],
                                [0.32, 0.025, 0.22],
                                timber.shade(1.2),
                            )
                            .turn(0.2);
                            self.orb(
                                [-w * 0.2, 0.975, -0.02],
                                [0.18, 0.09, 0.10],
                                Paint(0xc88b4d, 0),
                            )
                            .turn(0.2);
                        }
                        1 => {
                            for i in 0..3 {
                                let tall = 0.20 - 0.035 * i as f32;
                                let at = -w * 0.32 + i as f32 * 0.13;
                                self.tube(
                                    [at, 0.91 + tall * 0.5, -z + 0.12],
                                    [0.11, tall, 0.11],
                                    CHINA,
                                );
                                self.tube(
                                    [at, 0.918 + tall, -z + 0.12],
                                    [0.115, 0.018, 0.115],
                                    timber,
                                );
                            }
                        }
                        2 => {
                            self.part(
                                Solid::Basin,
                                [w * 0.3, 0.985, -z + 0.12],
                                [0.11, 0.15, 0.11],
                                k.accent(0).kind(4),
                            );
                            for i in 0..5 {
                                let t = i as f32 * 1.3;
                                self.rod(
                                    [w * 0.3, 1.0, -z + 0.12],
                                    [w * 0.3 + 0.05 * t.cos(), 1.19, -z + 0.12 + 0.04 * t.sin()],
                                    0.013,
                                    timber,
                                );
                            }
                        }
                        _ => self.pot([w * 0.3, 0.91, -z + 0.12], 0.13, 0.27, k.seed),
                    }
                }
            }
        }
    }
    fn grill(&mut self, k: &Kit) {
        let Kit {
            w, d, body, timber, ..
        } = *k;
        let z = d * 0.5;
        if k.has(Stone) {
            // A brick oven with a chimney.
            let c = body.kind(19);
            self.round([0., 0.42, 0.], [w, 0.84, d], c).extra = 2.;
            self.part(
                Solid::Arch,
                [0., 0.38, z - 0.01],
                [w * 0.55, 0.60, 0.05],
                BLACK,
            );
            self.part(
                Solid::Dome,
                [0., 1.12, -0.02],
                [w * 0.96, 0.58, d * 0.96],
                c.shade(1.05),
            )
            .extra = 2.;
            self.part(
                Solid::Arch,
                [0., 1.03, z - 0.16],
                [w * 0.46, 0.34, 0.30],
                c.shade(0.9),
            );
            self.part(
                Solid::Arch,
                [0., 1.01, z - 0.02],
                [w * 0.36, 0.26, 0.04],
                if k.on { Paint(0xff8a3a, 7) } else { BLACK },
            );
            self.tube([0., 1.55, -z * 0.35], [0.17, 0.42, 0.17], DARK);
            self.part(Solid::Cone, [0., 1.80, -z * 0.35], [0.25, 0.10, 0.25], DARK);
            for i in 0..5 {
                self.tube(
                    [
                        (i as f32 - 2.) * 0.085,
                        0.17 + 0.04 * (i % 2) as f32,
                        z - 0.03,
                    ],
                    [0.08, 0.06, 0.08],
                    OAK,
                )
                .pitch(QUARTER);
            }
            return;
        }
        if k.s == Style::Simple || k.has(Round) {
            for i in 0..3 {
                let t = TAU * i as f32 / 3. + 0.5;
                self.rod(
                    [0.30 * t.cos(), 0.02, 0.30 * t.sin()],
                    [0.16 * t.cos(), 0.58, 0.16 * t.sin()],
                    0.024,
                    CHROME,
                );
            }
            for a in [-1., 1.] {
                self.part(
                    Solid::Donut,
                    [a * 0.25, 0.06, -0.16],
                    [0.13, 0.04, 0.13],
                    DARK,
                )
                .tilt(QUARTER);
            }
            self.tube([0., 0.22, 0.], [0.36, 0.012, 0.36], CHROME);
            self.part(
                Solid::Dome,
                [0., 0.66, 0.],
                [0.66, 0.24, 0.66],
                body.kind(4),
            )
            .pitch(PI);
            self.part(
                Solid::Dome,
                [0., 0.90, 0.],
                [0.67, 0.24, 0.67],
                body.kind(4),
            );
            self.ring([0., 0.78, 0.], [0.68, 0.025, 0.68], CHROME);
            self.part(Solid::Bow, [0., 1.045, 0.], [0.16, 0.07, 0.03], timber);
            self.round([0.45, 0.77, 0.], [0.20, 0.02, 0.36], timber);
            self.tube([0.10, 1.0, 0.10], [0.06, 0.02, 0.06], CHROME);
            return;
        }
        let c = body.kind(3);
        self.block([0., 0.05, 0.], [w * 0.6, 0.08, d - 0.12], DARK);
        self.round([0., 0.42, 0.], [w * 0.64, 0.68, d - 0.08], c.shade(0.9));
        for a in [-1., 1.] {
            self.door(
                k,
                [a * w * 0.155, 0.42, z - 0.045],
                w * 0.29,
                0.60,
                c,
                a < 0.,
            );
            self.round(
                [a * w * 0.41, 0.80, 0.],
                [w * 0.19, 0.035, d - 0.12],
                timber,
            );
        }
        self.round([0., 0.83, 0.], [w * 0.66, 0.16, d - 0.04], c);
        for i in 0..4 {
            self.tube(
                [(i as f32 - 1.5) * w * 0.14, 0.83, z - 0.005],
                [0.05, 0.035, 0.05],
                CHROME,
            )
            .pitch(QUARTER);
        }
        let from = self.parts.len();
        self.part(Solid::Arch, [0., 0.13, 0.], [d - 0.08, 0.34, w * 0.64], c)
            .turn(QUARTER);
        self.rod(
            [-w * 0.25, 0.10, z - 0.0],
            [w * 0.25, 0.10, z - 0.0],
            0.026,
            CHROME,
        );
        self.tube([0., 0.20, z - 0.09], [0.10, 0.03, 0.10], CHINA)
            .pitch(QUARTER - 0.5);
        self.transform(
            from,
            vec3(0., 0., -z),
            Quat::from_rotation_x(0.),
            vec3(0., 0.92, 0.),
        );
        self.tube(
            [-w * 0.41, 0.88, 0.05],
            [0.055, 0.14, 0.055],
            finish(27).kind(4),
        );
        self.tube(
            [-w * 0.41 + 0.07, 0.88, 0.0],
            [0.055, 0.14, 0.055],
            finish(25).kind(4),
        );
        self.round([w * 0.41, 0.825, 0.05], [0.19, 0.016, 0.26], CHINA);
        for i in 0..4 {
            self.part(
                Solid::Limb,
                [w * 0.41 - 0.055 + i as f32 * 0.037, 0.845, 0.05],
                [0.03, 0.15, 0.03],
                Paint(0x9c4f35, 4),
            )
            .pitch(QUARTER);
        }
    }

    pub(super) fn bath(&mut self, k: Kit) {
        use Form as F;
        let Kit {
            w,
            d,
            body,
            trim,
            timber,
            f,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let metal = k.metal();
        match f {
            F::Toilet => {
                let seat = if k.has(Planks) || k.classic {
                    timber
                } else {
                    body.kind(4)
                };
                self.part(
                    Solid::Shade,
                    [0., 0.11, 0.02],
                    [0.27, 0.22, d * 0.50],
                    CHINA,
                );
                self.round([0., 0.20, -0.12], [0.19, 0.40, 0.26], CHINA);
                self.part(
                    Solid::Basin,
                    [0., 0.285, 0.085],
                    [w * 0.97, 0.29, 0.57],
                    CHINA,
                );
                self.part(
                    Solid::Loop,
                    [0., 0.440, 0.095],
                    [w * 0.95, 0.024, 0.54],
                    seat,
                );
                self.tube(
                    [0., 0.434, 0.095],
                    [w * 0.68, 0.006, 0.38],
                    Paint(0xbfdde2, 4),
                );
                if k.s == Style::Classic {
                    // The cistern high on the wall with a chain.
                    self.rod([0., 0.45, -z + 0.09], [0., 1.55, -z + 0.09], 0.036, metal);
                    self.round([0., 1.70, -z + 0.12], [w * 0.98, 0.28, 0.20], timber);
                    self.rod(
                        [w * 0.36, 1.58, -z + 0.18],
                        [w * 0.36, 1.10, -z + 0.18],
                        0.006,
                        metal,
                    );
                    self.part(
                        Solid::Urn,
                        [w * 0.36, 1.06, -z + 0.18],
                        [0.03, 0.08, 0.03],
                        CHINA,
                    );
                } else if k.has(Slab) || k.s == Style::Studio || k.s == Style::Deluxe {
                    self.round(
                        [0., 0.52, -z + 0.10],
                        [w * 1.0, 1.02, 0.15],
                        if k.s == Style::Deluxe {
                            DARK.kind(4)
                        } else {
                            CHINA
                        },
                    );
                    self.round([0., 0.88, -z + 0.18], [0.17, 0.10, 0.010], metal);
                    for a in [-1., 1.] {
                        self.round(
                            [a * 0.04, 0.88, -z + 0.187],
                            [0.06, 0.07, 0.008],
                            metal.shade(1.1),
                        );
                    }
                } else {
                    self.round([0., 0.62, -z + 0.115], [w * 0.95, 0.36, 0.18], CHINA);
                    self.round([0., 0.81, -z + 0.115], [w, 0.035, 0.20], CHINA);
                    self.rod(
                        [-w * 0.40, 0.73, -z + 0.21],
                        [-w * 0.24, 0.72, -z + 0.225],
                        0.018,
                        metal,
                    );
                }
                // The lid, up against the tank.
                self.orb([0., 0.63, -z + 0.235], [w * 0.90, 0.42, 0.028], seat)
                    .pitch(-0.10);
                // Paper on a little stand.
                let at = w * 0.5 + 0.02;
                self.tube([at, 0.008, -0.14], [0.13, 0.016, 0.13], metal);
                self.rod([at, 0., -0.14], [at, 0.62, -0.14], 0.012, metal);
                self.rod([at, 0.60, -0.14], [at, 0.60, -0.01], 0.010, metal);
                self.tube([at, 0.60, -0.07], [0.10, 0.10, 0.10], WHITE)
                    .pitch(QUARTER);
            }
            F::Basin => {
                match k.pick(
                    &[Pedestal, Planks, Metal, Gourd, Doors, Skirted],
                    match k.s {
                        Style::Simple => Pedestal,
                        Style::Arc => Gourd,
                        Style::Loft => Metal,
                        _ => Doors,
                    },
                ) {
                    Pedestal => {
                        self.part(Solid::Urn, [0., 0.38, -0.04], [0.21, 0.76, 0.20], CHINA);
                        self.part(Solid::Basin, [0., 0.79, 0.], [w, 0.17, d], CHINA);
                        self.tube(
                            [0., 0.846, 0.012],
                            [w * 0.80, 0.006, d * 0.72],
                            CHINA.shade(0.82),
                        );
                        self.tube([0., 0.850, 0.012], [0.035, 0.004, 0.035], CHROME);
                    }
                    Metal => {
                        for a in [-1., 1.] {
                            for b in [-1., 1.] {
                                self.rod(
                                    [a * (x - 0.03), 0., b * (z - 0.03)],
                                    [a * (x - 0.03), 0.80, b * (z - 0.03)],
                                    0.022,
                                    k.trim,
                                );
                            }
                            self.rod(
                                [a * (x - 0.03), 0.62, z - 0.03],
                                [a * (x - 0.03), 0.62, -z + 0.03],
                                0.016,
                                k.trim,
                            );
                        }
                        self.round([0., 0.20, 0.], [w - 0.05, 0.02, d - 0.05], timber);
                        self.pad([0., 0.26, 0.], [w * 0.55, 0.10, d * 0.7], k.cloth);
                        self.round([0., 0.80, 0.], [w, 0.10, d], CHINA);
                        self.bowl(0., 0.02, w * 0.80, d * 0.68, 0.852, CHINA);
                    }
                    Skirted => {
                        self.part(
                            Solid::Drape,
                            [0., 0.38, z - 0.05],
                            [w - 0.03, 0.74, 0.07],
                            k.cloth,
                        );
                        for a in [-1., 1.] {
                            self.part(
                                Solid::Drape,
                                [a * (x - 0.04), 0.38, 0.],
                                [d - 0.05, 0.74, 0.06],
                                k.cloth,
                            )
                            .turn(QUARTER);
                        }
                        self.round([0., 0.79, 0.], [w, 0.12, d], CHINA);
                        self.bowl(0., 0.02, w * 0.80, d * 0.68, 0.852, CHINA);
                    }
                    form => {
                        let c = body.kind(1);
                        self.block([0., 0.05, 0.], [w - 0.05, 0.10, d - 0.08], DARK);
                        self.round([0., 0.42, 0.], [w - 0.02, 0.70, d - 0.04], c.shade(0.93));
                        let n = if w > 0.7 { 2 } else { 1 };
                        for i in 0..n {
                            let each = (w - 0.04) / n as f32;
                            let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                            self.door(&k, [at, 0.42, z - 0.022], each - 0.012, 0.64, c, i % 2 == 0);
                        }
                        self.worktop(&k, 0.81, w, d);
                        if form == Gourd {
                            // A bowl standing on the counter.
                            self.part(
                                Solid::Basin,
                                [0., 0.875, 0.03],
                                [w.min(0.44), 0.14, 0.36],
                                CHINA,
                            );
                            self.tube(
                                [0., 0.888, 0.03],
                                [w.min(0.44) * 0.78, 0.006, 0.28],
                                Paint(0xa9d3da, 4),
                            );
                        } else {
                            self.round([0., 0.825, 0.], [w * 0.80, 0.05, d * 0.80], CHINA);
                            self.bowl(0., 0.02, w * 0.72, d * 0.60, 0.852, CHINA);
                        }
                    }
                }
                self.faucet(0., -z + 0.05, 0.85, &k);
                self.tube(
                    [x - 0.055, 0.90, -z + 0.06],
                    [0.045, 0.09, 0.045],
                    k.accent(0).kind(4),
                );
            }
            F::Shower => {
                let tile = body.kind(4);
                self.round([0., 0.04, 0.], [w, 0.08, d], CHINA);
                self.tube([0., 0.082, 0.], [0.12, 0.006, 0.12], CHROME);
                // Real tiles on the two walls.
                let (rows, tall) = (14, 2.06 / 14.);
                self.block([0., 1.10, -z + 0.022], [w, 2.08, 0.03], tile.shade(0.7));
                self.block([-x + 0.022, 1.10, 0.], [0.03, 2.08, d], tile.shade(0.7));
                let brick = k.has(Tiles) || k.classic;
                for j in 0..rows {
                    let y = 0.09 + (j as f32 + 0.5) * tall;
                    for (long, side) in [(w, false), (d, true)] {
                        let n = (long / if brick { 0.29 } else { 0.148 }).round() as i32;
                        for i in 0..n {
                            let each = (long - 0.02) / n as f32;
                            let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                            let c = tile.shade(0.95 + 0.09 * k.chance((i * 5 + j * 31) as u32));
                            let c = if k.has(Dots) && (i + j) % 5 == 0 {
                                k.accent(0).kind(4)
                            } else {
                                c
                            };
                            let (p, s) = if side {
                                ([-x + 0.038, y, at], [0.006, tall - 0.006, each - 0.006])
                            } else {
                                ([at, y, -z + 0.038], [each - 0.006, tall - 0.006, 0.006])
                            };
                            self.block(p, s, c);
                        }
                    }
                }
                self.block([x - 0.018, 1.10, 0.], [0.010, 2.0, d - 0.04], GLASS);
                self.block([0.12, 1.10, z - 0.018], [w - 0.28, 2.0, 0.010], GLASS);
                for (px, pz) in [
                    (x - 0.018, z - 0.018),
                    (x - 0.018, -z + 0.03),
                    (-x + 0.03, z - 0.018),
                ] {
                    self.block([px, 1.10, pz], [0.026, 2.06, 0.026], metal);
                }
                self.block([0., 2.13, z - 0.018], [w, 0.026, 0.026], metal);
                self.block([x - 0.018, 2.13, 0.], [0.026, 0.026, d], metal);
                self.round([-0.02, 1.05, z + 0.012], [0.018, 0.30, 0.022], metal);
                let back = -z + 0.075;
                self.rod([0., 0.98, back], [0., 2.04, back], 0.022, metal);
                self.rod([0., 2.04, back], [0., 2.04, 0.02], 0.022, metal);
                self.part(Solid::Dome, [0., 2.02, 0.02], [0.27, 0.05, 0.27], metal);
                self.round([0., 1.02, back], [0.26, 0.05, 0.05], metal);
                for a in [-1., 1.] {
                    self.tube([a * 0.15, 1.02, back], [0.05, 0.05, 0.05], metal)
                        .tilt(QUARTER);
                }
                self.round([-w * 0.26, 1.30, back + 0.01], [0.24, 0.016, 0.10], metal);
                for (i, c) in [4, 14, 20].into_iter().enumerate() {
                    self.tube(
                        [-w * 0.26 - 0.07 + i as f32 * 0.07, 1.38, back + 0.01],
                        [0.05, 0.13 + 0.02 * i as f32, 0.05],
                        finish(c).kind(4),
                    );
                }
                if k.has(Bare) || k.s == Style::Deluxe {
                    self.round([-x + 0.28, 0.42, back + 0.16], [0.42, 0.04, 0.30], timber);
                }
            }
            F::Tub => {
                let c = body.kind(4);
                let water = Paint(0x9fd3da, 5);
                match k.pick(
                    &[Cabriole, Planks, Round, Tiles, Slab],
                    match k.s {
                        Style::Classic => Cabriole,
                        Style::Arc => Round,
                        Style::Simple => Slab,
                        _ => Slab,
                    },
                ) {
                    Slab | Tiles => {
                        // Built in behind a panel.
                        self.round(
                            [0., 0.27, 0.],
                            [w, 0.54, d],
                            if k.has(Tiles) { c } else { CHINA },
                        );
                        if k.has(Tiles) {
                            for i in 0..(w / 0.14) as i32 {
                                for j in 0..3 {
                                    let at = -x + 0.08 + i as f32 * 0.14;
                                    self.block(
                                        [at, 0.10 + j as f32 * 0.14, z + 0.002],
                                        [0.132, 0.132, 0.006],
                                        if (i + j) % 2 == 0 { c } else { CHINA },
                                    );
                                }
                            }
                        } else {
                            self.round(
                                [0., 0.24, z + 0.002],
                                [w - 0.14, 0.34, 0.012],
                                CHINA.shade(0.96),
                            );
                        }
                        for a in [-1., 1.] {
                            self.round([0., 0.565, a * (z - 0.05)], [w, 0.05, 0.10], CHINA);
                            self.round([a * (x - 0.06), 0.565, 0.], [0.12, 0.05, d], CHINA);
                        }
                        self.block([0., 0.545, 0.], [w - 0.22, 0.012, d - 0.18], water);
                    }
                    Planks => {
                        // A cooper's tub of cedar with hoops.
                        self.part(Solid::Basin, [0., 0.32, 0.], [w, 0.64, d], timber);
                        for i in 0..26 {
                            let t = TAU * i as f32 / 26.;
                            self.block(
                                [t.cos() * x * 0.985, 0.35, t.sin() * z * 0.985],
                                [0.008, 0.56, 0.010],
                                timber.shade(0.6),
                            )
                            .turn(t);
                        }
                        for y in [0.16, 0.50] {
                            self.ring([0., y, 0.], [w * 0.99, 0.045, d * 0.99], metal);
                        }
                        self.tube([0., 0.56, 0.], [w * 0.88, 0.012, d * 0.88], water);
                    }
                    form => {
                        if form == Cabriole {
                            for a in [-1., 1.] {
                                for b in [-1., 1.] {
                                    let hip = [a * x * 0.62, 0.20, b * z * 0.62];
                                    self.span(
                                        Solid::Limb,
                                        [a * x * 0.72, 0.03, b * z * 0.80],
                                        hip,
                                        0.07,
                                        0.07,
                                        metal,
                                    );
                                    self.orb(
                                        [a * x * 0.72, 0.03, b * z * 0.80],
                                        [0.08, 0.06, 0.09],
                                        metal,
                                    );
                                }
                            }
                        } else {
                            self.tube([0., 0.03, 0.], [w * 0.62, 0.06, d * 0.62], c.shade(0.8));
                        }
                        self.part(Solid::Basin, [0., 0.35, 0.], [w, 0.54, d], c);
                        self.part(
                            Solid::Basin,
                            [0., 0.362, 0.],
                            [w * 0.93, 0.50, d * 0.90],
                            CHINA,
                        );
                        self.part(
                            Solid::Donut,
                            [0., 0.615, 0.],
                            [w + 0.01, 0.045, d + 0.01],
                            CHINA,
                        );
                        self.tube([0., 0.565, 0.], [w * 0.82, 0.012, d * 0.80], water);
                    }
                }
                for i in 0..12 {
                    // Bubbles at one end.
                    let t = i as f32 * 2.4;
                    let r = 0.02 * i as f32;
                    self.orb(
                        [-w * 0.22 + r * t.cos(), 0.585, r * 0.7 * t.sin()],
                        [0.10, 0.06, 0.10],
                        WHITE.kind(4),
                    );
                }
                let from = self.parts.len();
                self.faucet(0., 0., 0.60, &k);
                self.transform(from, Vec3::ZERO, yaw(QUARTER), vec3(x - 0.075, 0., 0.));
                if k.classic {
                    self.round([0.12, 0.65, 0.], [0.20, 0.018, d + 0.02], timber);
                    self.tube([0.12, 0.70, 0.12], [0.06, 0.09, 0.06], BULB);
                }
            }
            F::Mirror => {
                let back = -z + 0.03;
                let glass = Paint(0xc3d2d4, 10);
                let tall = k.s == Style::Classic || k.has(Tall);
                let h = if tall { 1.62 } else { 0.76 };
                let y = if tall { 1.02 } else { 1.50 };
                let c = if k.has(Crowned) || k.classic {
                    BRASS.part(2)
                } else {
                    trim
                };
                match k.pick(
                    &[Round, Arched, Sputnik, Doors, Oval, Cloudy, Framed],
                    if k.s == Style::Arc {
                        Round
                    } else if k.classic {
                        Arched
                    } else {
                        Framed
                    },
                ) {
                    Round | Oval => {
                        let (a, b) = if k.has(Oval) {
                            (w * 0.8, w * 1.12)
                        } else {
                            (w.min(0.86), w.min(0.86))
                        };
                        self.tube([0., y, back], [a, 0.03, b], c).pitch(QUARTER);
                        self.tube([0., y, back + 0.012], [a - 0.05, 0.014, b - 0.05], glass)
                            .pitch(QUARTER);
                        self.ring([0., y, back + 0.014], [a, 0.022, b], c)
                            .pitch(QUARTER);
                    }
                    Arched => {
                        self.part(
                            Solid::Arch,
                            [0., y, back],
                            [w * if tall { 0.80 } else { 1. }, h, 0.035],
                            c,
                        );
                        self.part(
                            Solid::Arch,
                            [0., y - 0.002, back + 0.012],
                            [w * if tall { 0.80 } else { 1. } - 0.07, h - 0.07, 0.022],
                            glass,
                        );
                    }
                    Sputnik => {
                        for i in 0..24 {
                            let t = TAU * i as f32 / 24.;
                            let long = if i % 2 == 0 { 0.46 } else { 0.38 } * w.min(1.);
                            self.span(
                                Solid::Peg,
                                [long * t.sin(), y + long * t.cos(), back],
                                [0.1 * t.sin(), y + 0.1 * t.cos(), back],
                                0.034,
                                0.014,
                                c,
                            );
                        }
                        self.tube([0., y, back + 0.008], [0.44, 0.03, 0.44], c)
                            .pitch(QUARTER);
                        self.tube([0., y, back + 0.02], [0.39, 0.014, 0.39], glass)
                            .pitch(QUARTER);
                    }
                    Doors => {
                        // A cabinet behind the glass.
                        self.round([0., y, back + 0.05], [w, 0.70, 0.13], body.kind(1));
                        let n = if w > 0.7 { 2 } else { 1 };
                        for i in 0..n {
                            let at = (i as f32 + 0.5 - n as f32 * 0.5) * (w - 0.02) / n as f32;
                            self.round(
                                [at, y, back + 0.118],
                                [(w - 0.02) / n as f32 - 0.008, 0.68, 0.012],
                                glass,
                            );
                        }
                        self.round(
                            [0., y + 0.39, back + 0.08],
                            [w * 0.7, 0.03, 0.06],
                            if k.on { BULB } else { CHINA },
                        );
                    }
                    Cloudy => {
                        let puffs = [
                            (-0.27, -0.04, 0.38),
                            (-0.07, 0.09, 0.50),
                            (0.19, 0.02, 0.44),
                            (0.36, -0.07, 0.27),
                            (0.03, -0.09, 0.42),
                        ];
                        for (a, b, r) in puffs {
                            self.tube(
                                [a * w, y + b * w, back],
                                [r * w + 0.03, 0.024, r * w + 0.03],
                                c,
                            )
                            .pitch(QUARTER);
                        }
                        for (a, b, r) in puffs {
                            self.tube(
                                [a * w, y + b * w, back + 0.012],
                                [r * w, 0.014, r * w],
                                glass,
                            )
                            .pitch(QUARTER);
                        }
                    }
                    _ => {
                        let ww = if tall { w * 0.74 } else { w };
                        self.round([0., y, back], [ww, h, 0.03], c);
                        self.block([0., y, back + 0.013], [ww - 0.06, h - 0.06, 0.010], glass);
                    }
                }
            }
            _ => {
                let back = -z + 0.03;
                let heated = k.has(Ladder);
                if heated {
                    for a in [-1., 1.] {
                        self.rod(
                            [a * (x - 0.06), 0.55, back + 0.05],
                            [a * (x - 0.06), 1.65, back + 0.05],
                            0.034,
                            metal,
                        );
                    }
                    for i in 0..8 {
                        self.rod(
                            [-x + 0.06, 0.62 + i as f32 * 0.14, back + 0.05],
                            [x - 0.06, 0.62 + i as f32 * 0.14, back + 0.05],
                            0.022,
                            metal,
                        );
                    }
                    self.round([-0.06, 1.17, back + 0.085], [w * 0.55, 0.42, 0.03], k.cloth);
                    self.round([0.10, 0.76, back + 0.085], [w * 0.45, 0.26, 0.03], k.pale);
                } else {
                    let y = 1.36;
                    self.rod(
                        [-x + 0.02, y, back + 0.07],
                        [x - 0.02, y, back + 0.07],
                        0.022,
                        metal,
                    );
                    for a in [-1., 1.] {
                        self.rod(
                            [a * (x - 0.05), y, back + 0.07],
                            [a * (x - 0.05), y, back],
                            0.022,
                            metal,
                        );
                        self.tube([a * (x - 0.05), y, back], [0.06, 0.012, 0.06], metal)
                            .pitch(QUARTER);
                        let c = if a > 0. { k.cloth } else { k.pale };
                        let at = a * w * 0.215;
                        for (s, long) in [(0.022, 0.60), (-0.022, 0.52)] {
                            self.round(
                                [at, y - long * 0.5 + 0.012, back + 0.07 + s],
                                [w * 0.36, long, 0.018],
                                c,
                            );
                        }
                        self.pad([at, y + 0.008, back + 0.07], [w * 0.36, 0.034, 0.062], c);
                        for q in [0.50, 0.535] {
                            self.block(
                                [at, y - q, back + 0.102],
                                [w * 0.355, 0.012, 0.003],
                                if a > 0. { k.pale } else { k.cloth },
                            );
                        }
                    }
                }
            }
        }
    }

    pub(super) fn appliance(&mut self, k: Kit) {
        use Form as F;
        let skin = k.body.kind(if k.s == Style::Loft { 3 } else { 4 });
        let wood = k.body.kind(1);
        match k.f {
            F::Kettle => {
                if k.has(Glass) || k.has(Gourd) {
                    // An electric jug on its base.
                    self.tube([0., 0.012, 0.], [0.19, 0.024, 0.19], DARK);
                    self.part(
                        Solid::Shade,
                        [0., 0.125, 0.],
                        [0.17, 0.20, 0.17],
                        if k.has(Glass) { GLASS } else { skin },
                    );
                    self.tube([0., 0.232, 0.], [0.11, 0.02, 0.11], DARK);
                    self.part(Solid::Bow, [-0.10, 0.13, 0.], [0.17, 0.09, 0.022], DARK)
                        .tilt(QUARTER);
                    self.rod([0.05, 0.19, 0.], [0.105, 0.215, 0.], 0.028, skin);
                } else {
                    self.part(Solid::Dome, [0., 0.10, 0.], [0.24, 0.20, 0.24], skin);
                    self.tube([0., 0.012, 0.], [0.235, 0.024, 0.235], CHROME);
                    self.span(
                        Solid::Peg,
                        [0.18, 0.18, 0.],
                        [0.08, 0.09, 0.],
                        0.05,
                        0.05,
                        skin,
                    );
                    self.part(
                        Solid::Bow,
                        [0., 0.225, 0.],
                        [0.20, 0.11, 0.022],
                        if k.classic { k.timber } else { DARK },
                    );
                    self.orb([0., 0.206, 0.], [0.032, 0.03, 0.032], DARK);
                }
            }
            F::Coffee => match k.pick(
                &[Gourd, Drumbase, Tall],
                if k.s == Style::Loft || k.s == Style::Deluxe {
                    Drumbase
                } else {
                    Tall
                },
            ) {
                Drumbase => {
                    // A barista's machine.
                    self.round([0., 0.035, 0.02], [0.36, 0.05, 0.31], CHROME);
                    self.round([0., 0.18, -0.08], [0.36, 0.28, 0.13], skin);
                    self.pad([0., 0.30, 0.01], [0.37, 0.12, 0.30], skin);
                    for a in [-0.09, 0.09] {
                        self.tube([a, 0.225, 0.08], [0.07, 0.05, 0.07], CHROME);
                        self.rod([a, 0.21, 0.09], [a + 0.01, 0.20, 0.20], 0.022, k.timber);
                        self.part(Solid::Basin, [a, 0.085, 0.09], [0.065, 0.06, 0.065], CHINA);
                    }
                    self.rod([0.165, 0.27, 0.13], [0.175, 0.10, 0.15], 0.010, CHROME);
                    self.tube([0., 0.30, 0.162], [0.06, 0.012, 0.06], CHINA)
                        .pitch(QUARTER);
                    for i in 0..4 {
                        self.part(
                            Solid::Basin,
                            [-0.12 + i as f32 * 0.08, 0.385, -0.02],
                            [0.07, 0.055, 0.07],
                            CHINA,
                        );
                    }
                }
                Gourd if k.has(Glass) => {
                    self.round([0., 0.014, 0.], [0.275, 0.028, 0.202], k.timber);
                    self.tube([-0.104, 0.183, 0.], [0.019, 0.32, 0.019], k.metal());
                    self.rod([-0.104, 0.327, 0.], [0.023, 0.327, 0.], 0.016, k.metal());
                    self.ring([0.023, 0.327, 0.], [0.14, 0.02, 0.14], k.metal());
                    self.part(Solid::Cone, [0.023, 0.325, 0.], [0.17, 0.146, 0.17], CHINA)
                        .pitch(PI);
                    self.tube([0.023, 0.252, 0.], [0.045, 0.03, 0.045], skin);
                    self.part(
                        Solid::Gourd,
                        [0.023, 0.12, 0.],
                        [0.133, 0.182, 0.133],
                        GLASS,
                    );
                    self.tube([0.023, 0.15, 0.], [0.111, 0.03, 0.111], k.timber);
                    self.ring([0.098, 0.126, 0.], [0.072, 0.015, 0.075], k.timber)
                        .pitch(QUARTER);
                }
                Gourd => {
                    let c = k.body.kind(3);
                    self.part(Solid::Taper, [0., 0.056, 0.], [0.157, 0.109, 0.157], c);
                    self.ring([0., 0.107, 0.], [0.121, 0.017, 0.121], INK);
                    self.part(Solid::Shade, [0., 0.179, 0.], [0.144, 0.136, 0.144], c)
                        .pitch(PI);
                    self.part(Solid::Dome, [0., 0.255, 0.], [0.152, 0.035, 0.152], c);
                    self.tube([0., 0.281, 0.], [0.041, 0.036, 0.041], DARK);
                    self.part(Solid::Bow, [-0.086, 0.18, 0.], [0.155, 0.089, 0.023], DARK)
                        .tilt(QUARTER);
                    self.span(
                        Solid::Taper,
                        [0.045, 0.187, 0.],
                        [0.102, 0.256, 0.],
                        0.041,
                        0.064,
                        c,
                    );
                }
                _ => {
                    self.round([0., 0.018, 0.02], [0.22, 0.036, 0.26], DARK);
                    self.round([0., 0.18, -0.075], [0.22, 0.32, 0.09], skin);
                    self.round([0., 0.30, 0.02], [0.22, 0.09, 0.24], skin);
                    self.part(Solid::Basin, [0., 0.11, 0.05], [0.15, 0.14, 0.15], GLASS);
                    self.tube([0., 0.085, 0.05], [0.125, 0.08, 0.125], Paint(0x3a241a, 0));
                    self.part(Solid::Bow, [0.10, 0.11, 0.05], [0.11, 0.07, 0.018], DARK)
                        .tilt(-QUARTER);
                    self.block(
                        [0., 0.30, 0.142],
                        [0.09, 0.03, 0.004],
                        if k.on { Paint(0x8fe0d0, 7) } else { BLACK },
                    );
                }
            },
            F::Microwave => {
                if k.has(Round) {
                    self.pad([0., 0.143, 0.], [0.406, 0.263, 0.314], skin);
                    self.pad([-0.039, 0.143, 0.15], [0.291, 0.214, 0.044], CHROME);
                    self.pad(
                        [-0.039, 0.143, 0.158],
                        [0.268, 0.182, 0.038],
                        Paint(0x252731, 5),
                    );
                    self.round([0.077, 0.144, 0.193], [0.015, 0.14, 0.026], k.trim);
                    for h in [0.079, 0.168] {
                        self.tube([0.147, h, 0.156], [0.063, 0.032, 0.063], k.metal())
                            .pitch(QUARTER);
                        self.round([0.147, h, 0.173], [0.009, 0.043, 0.009], skin)
                            .tilt(-0.46);
                    }
                } else {
                    self.round([0., 0.14, 0.], [0.40, 0.25, 0.32], skin);
                    self.round(
                        [-0.045, 0.14, 0.160],
                        [0.29, 0.21, 0.012],
                        Paint(0x20242a, 5),
                    );
                    self.round([0.085, 0.14, 0.178], [0.014, 0.17, 0.018], CHROME);
                    self.block(
                        [0.152, 0.215, 0.161],
                        [0.07, 0.032, 0.004],
                        if k.on { Paint(0x7fe0a4, 7) } else { BLACK },
                    );
                    for i in 0..9 {
                        self.round(
                            [
                                0.13 + (i % 3) as f32 * 0.022,
                                0.165 - (i / 3) as f32 * 0.03,
                                0.161,
                            ],
                            [0.016, 0.018, 0.005],
                            CHROME,
                        );
                    }
                }
                for a in [-0.15, 0.15] {
                    self.round([a, 0.008, 0.], [0.03, 0.016, 0.24], DARK);
                }
            }
            F::Toaster => {
                self.pad([0., 0.115, 0.], [0.32, 0.20, 0.19], skin);
                self.round([0., 0.016, 0.], [0.30, 0.03, 0.17], CHROME);
                for z in [-0.035, 0.035] {
                    self.round([0., 0.212, z], [0.24, 0.006, 0.026], BLACK);
                    if k.has(Bread) || k.on {
                        self.round([0., 0.225, z], [0.12, 0.07, 0.018], Paint(0xd49a58, 0));
                    }
                }
                self.round([0.165, 0.14, 0.], [0.03, 0.018, 0.05], DARK);
                self.tube([0.162, 0.07, 0.04], [0.035, 0.012, 0.035], CHROME)
                    .tilt(QUARTER);
            }
            F::Radio => {
                if k.s == Style::Deluxe {
                    self.round([0., 0.022, 0.], [0.32, 0.044, 0.194], wood);
                    self.part(Solid::Arch, [0., 0.218, 0.], [0.279, 0.359, 0.16], wood);
                    self.part(
                        Solid::Arch,
                        [0., 0.244, 0.081],
                        [0.229, 0.257, 0.014],
                        k.cloth,
                    );
                    for i in -3..=3 {
                        self.round(
                            [i as f32 * 0.029, 0.203, 0.094],
                            [0.013, 0.263 - 0.012 * (i * i) as f32, 0.014],
                            wood.shade(0.68),
                        );
                    }
                    self.tube([0., 0.121, 0.104], [0.117, 0.021, 0.117], BRASS)
                        .pitch(QUARTER);
                    self.tube(
                        [0., 0.121, 0.116],
                        [0.099, 0.009, 0.099],
                        if k.on { BULB } else { CHINA },
                    )
                    .pitch(QUARTER);
                    self.block([0.01, 0.134, 0.122], [0.005, 0.042, 0.005], DARK)
                        .tilt(-0.53);
                    for a in [-0.09, 0.09] {
                        self.tube([a, 0.073, 0.088], [0.037, 0.025, 0.037], k.trim)
                            .pitch(QUARTER);
                    }
                } else if k.has(Arched) || k.classic {
                    self.part(Solid::Arch, [0., 0.15, 0.], [0.30, 0.30, 0.17], wood);
                    self.part(Solid::Arch, [0., 0.19, 0.082], [0.22, 0.17, 0.012], k.pale);
                    for i in -2..=2 {
                        self.block(
                            [i as f32 * 0.042, 0.19, 0.092],
                            [0.010, 0.16 - 0.02 * (i * i) as f32, 0.006],
                            wood.shade(0.8),
                        );
                    }
                    self.round(
                        [0., 0.075, 0.086],
                        [0.10, 0.035, 0.006],
                        if k.on { BULB } else { Paint(0xe8d9b0, 0) },
                    );
                    for a in [-0.09, 0.09] {
                        self.tube([a, 0.06, 0.092], [0.036, 0.024, 0.036], BRASS)
                            .pitch(QUARTER);
                    }
                } else {
                    self.pad([0., 0.12, 0.], [0.36, 0.21, 0.13], skin);
                    self.round([-0.070, 0.115, 0.079], [0.16, 0.15, 0.022], DARK);
                    for i in 0..5 {
                        self.round(
                            [-0.075, 0.063 + i as f32 * 0.026, 0.092],
                            [0.145, 0.012, 0.012],
                            CHROME,
                        );
                    }
                    self.tube([0.10, 0.13, 0.074], [0.09, 0.024, 0.09], CHROME)
                        .pitch(QUARTER);
                    self.part(Solid::Bow, [0., 0.245, 0.], [0.28, 0.07, 0.02], k.timber);
                    self.rod([0.15, 0.22, -0.03], [0.21, 0.42, -0.05], 0.006, CHROME);
                }
            }
            F::Speaker => {
                if k.has(Tall) || k.has(Low) {
                    let tall = k.has(Tall);
                    let h = if tall { 0.605 } else { 0.235 };
                    for a in [-0.112, 0.112] {
                        self.round(
                            [a, h * 0.5, 0.],
                            [0.20, h, 0.21],
                            if tall { INK } else { k.timber },
                        );
                        self.round([a, h * 0.5, 0.105], [0.174, h - 0.019, 0.012], DARK);
                        let mut y = 0.096;
                        for _ in 0..if tall { 3 } else { 1 } {
                            self.part(Solid::Basin, [a, y, 0.112], [0.15, 0.026, 0.15], BLACK)
                                .pitch(QUARTER);
                            self.ring([a, y, 0.122], [0.148, 0.014, 0.148], k.metal())
                                .pitch(QUARTER);
                            self.orb([a, y, 0.124], [0.069, 0.069, 0.043], skin);
                            y += 0.165;
                        }
                        self.tube([a, h - 0.041, 0.115], [0.046, 0.016, 0.046], CHROME)
                            .pitch(QUARTER);
                    }
                } else if k.has(Round) {
                    self.part(Solid::Donut, [0., 0.10, 0.], [0.20, 0.19, 0.20], k.cloth);
                    self.tube([0., 0.196, 0.], [0.12, 0.008, 0.12], DARK);
                    self.ring(
                        [0., 0.200, 0.],
                        [0.11, 0.006, 0.11],
                        if k.on { Paint(0x7fd0ff, 7) } else { CHROME },
                    );
                } else {
                    for a in [-1., 1.] {
                        self.round([a * 0.12, 0.18, 0.], [0.19, 0.36, 0.22], wood);
                        self.round([a * 0.12, 0.18, 0.108], [0.17, 0.34, 0.010], DARK);
                        for (y, r) in [(0.125, 0.135), (0.265, 0.07)] {
                            self.ring([a * 0.12, y, 0.115], [r, 0.014, r], CHROME)
                                .pitch(QUARTER);
                            self.part(
                                Solid::Dome,
                                [a * 0.12, y, 0.118],
                                [r * 0.5, 0.02, r * 0.5],
                                BLACK,
                            )
                            .pitch(QUARTER);
                        }
                    }
                }
            }
            F::Laptop => {
                let pro = k.s == Style::Deluxe;
                let (w, d) = if k.has(Flat) {
                    (0.25, 0.163)
                } else if pro {
                    (0.399, 0.262)
                } else {
                    (0.34, 0.235)
                };
                let c = if pro { k.body.kind(3) } else { skin };
                let from = self.parts.len();
                self.round([0., d * 0.5, 0.], [w, d - 0.008, 0.010], c);
                let frame = if pro { 0.011 } else { 0.026 };
                self.block(
                    [0., d * 0.5, 0.006],
                    [w - frame, d - frame - 0.008, 0.003],
                    if k.on { Paint(0xffffff, 13) } else { BLACK },
                )
                .extra = 139.;
                self.transform(
                    from,
                    Vec3::ZERO,
                    Quat::from_rotation_x(-0.28),
                    vec3(0., 0.009, -d * 0.445),
                );
                self.round([0., 0.012, 0.012], [w, 0.016, d], c);
                for i in 0..4 {
                    self.block(
                        [0., 0.021, d * (-0.23 + i as f32 * 0.105)],
                        [w * 0.82, 0.003, d * 0.083],
                        DARK,
                    );
                }
                self.round(
                    [0., 0.0208, d * 0.37],
                    [w * 0.31, 0.002, d * 0.25],
                    c.shade(0.86),
                );
                if pro {
                    for a in [-1., 1.] {
                        self.round([a * 0.181, 0.021, -0.02], [0.018, 0.003, 0.12], INK);
                    }
                }
                if k.on {
                    self.lamp([0., 0.15, 0.05], 0.12);
                }
            }
            F::Phone => {
                if k.s == Style::Arc {
                    self.pad([0., 0.037, 0.], [0.265, 0.073, 0.162], skin);
                    for a in [-1., 1.] {
                        self.orb([a * 0.096, 0.086, -0.025], [0.083, 0.083, 0.094], skin);
                        self.tube(
                            [a * 0.102, 0.132, -0.022],
                            [0.081, 0.045, 0.081],
                            k.pale.kind(4),
                        );
                    }
                    self.part(Solid::Limb, [0., 0.15, -0.022], [0.043, 0.229, 0.046], skin)
                        .tilt(QUARTER);
                    for i in 0..12 {
                        self.pad(
                            [
                                -0.027 + (i % 3) as f32 * 0.027,
                                0.08,
                                0.01 + (i / 3) as f32 * 0.018,
                            ],
                            [0.02, 0.014, 0.013],
                            CHROME,
                        );
                    }
                    for i in 0..12 {
                        self.ring(
                            [
                                -0.129 - 0.009 * (i as f32 * 0.34).sin(),
                                0.108 - 0.0075 * i as f32,
                                0.005,
                            ],
                            [0.022, 0.005, 0.022],
                            skin,
                        );
                    }
                } else if k.classic || k.has(Round) {
                    self.part(Solid::Dome, [0., 0.05, 0.02], [0.21, 0.11, 0.20], skin);
                    self.tube([0., 0.087, 0.075], [0.11, 0.012, 0.11], CHROME)
                        .pitch(0.7);
                    for i in 0..10 {
                        let t = TAU * i as f32 / 12.;
                        let from = self.parts.len();
                        self.tube(
                            [0.038 * t.cos(), 0.008, 0.038 * t.sin()],
                            [0.017, 0.006, 0.017],
                            WHITE,
                        );
                        self.transform(
                            from,
                            Vec3::ZERO,
                            Quat::from_rotation_x(0.7),
                            vec3(0., 0.087, 0.075),
                        );
                    }
                    for a in [-1., 1.] {
                        self.block([a * 0.05, 0.12, -0.025], [0.02, 0.05, 0.05], skin);
                        self.tube([a * 0.105, 0.135, -0.025], [0.065, 0.04, 0.065], skin);
                    }
                    self.part(Solid::Limb, [0., 0.158, -0.025], [0.034, 0.22, 0.034], skin)
                        .tilt(QUARTER);
                } else {
                    self.round([0., 0.02, 0.], [0.16, 0.04, 0.20], skin);
                    self.round([-0.045, 0.06, 0.], [0.05, 0.04, 0.20], skin);
                    for i in 0..12 {
                        self.round(
                            [
                                0.015 + (i % 3) as f32 * 0.025,
                                0.043,
                                -0.02 + (i / 3) as f32 * 0.024,
                            ],
                            [0.018, 0.006, 0.016],
                            DARK,
                        );
                    }
                    self.block(
                        [0.04, 0.043, -0.065],
                        [0.07, 0.006, 0.03],
                        if k.on { Paint(0x8fe0d0, 7) } else { BLACK },
                    );
                }
            }
            F::Turntable => {
                self.round(
                    [0., 0.045, 0.],
                    [0.42, 0.07, 0.34],
                    if k.has(Bare) { skin } else { k.timber },
                );
                self.round(
                    [0., 0.083, 0.],
                    [0.40, 0.010, 0.32],
                    if k.loft { INK } else { CHINA },
                );
                self.tube([-0.045, 0.094, 0.], [0.29, 0.012, 0.29], CHROME);
                self.tube([-0.045, 0.102, 0.], [0.28, 0.006, 0.28], BLACK);
                for r in [0.24, 0.19, 0.15] {
                    self.ring([-0.045, 0.105, 0.], [r, 0.002, r], Paint(0x34363b, 4));
                }
                self.tube([-0.045, 0.106, 0.], [0.095, 0.004, 0.095], k.body);
                self.tube([0.15, 0.115, -0.11], [0.05, 0.05, 0.05], CHROME);
                self.rod([0.15, 0.135, -0.11], [0.13, 0.125, 0.07], 0.010, CHROME);
                self.rod([0.13, 0.125, 0.07], [0.075, 0.112, 0.10], 0.010, CHROME);
                self.block([0., 0.235, -0.165], [0.42, 0.30, 0.006], GLASS)
                    .pitch(-0.25);
            }
            F::Record => {
                for a in [-1., 1.] {
                    self.round([0., 0.10, a * 0.15], [0.34, 0.20, 0.012], k.timber);
                    self.round([a * 0.165, 0.10, 0.], [0.012, 0.20, 0.30], k.timber);
                }
                self.block([0., 0.012, 0.], [0.33, 0.02, 0.29], k.timber.shade(0.7));
                for i in 0..13 {
                    let z = -0.125 + i as f32 * 0.02;
                    let c = finish([27, 4, 11, 16, 20, 9, 24][i % 7]);
                    self.block([0.004 * (i % 3) as f32, 0.165, z], [0.30, 0.30, 0.007], c)
                        .pitch(-0.12);
                }
                self.picture(
                    [0., 0.175, 0.128],
                    0.30,
                    0.30,
                    k.body,
                    8 + k.seed as usize % 5,
                );
            }
            F::ConsoleGame => {
                if k.has(Tall) {
                    self.round([0., 0.16, -0.03], [0.10, 0.31, 0.22], skin);
                    self.round([0., 0.16, 0.082], [0.05, 0.28, 0.006], DARK);
                } else {
                    self.round([0., 0.03, -0.04], [0.32, 0.055, 0.21], skin);
                    self.round([0., 0.045, -0.04], [0.33, 0.012, 0.22], DARK);
                    if k.has(Flat) {
                        self.round([0., 0.06, -0.056], [0.266, 0.029, 0.128], k.pale.kind(4));
                        self.round([0., 0.074, -0.076], [0.188, 0.015, 0.045], INK);
                        self.round([0., 0.121, -0.076], [0.153, 0.102, 0.028], DARK);
                        self.round(
                            [0., 0.128, -0.06],
                            [0.122, 0.066, 0.005],
                            Paint(0xc4583a, 0).part(3),
                        );
                        for a in [-0.096, 0.096] {
                            self.block([a, 0.073, -0.021], [0.031, 0.01, 0.018], k.trim);
                        }
                    }
                }
                self.block(
                    [0.10, 0.035, 0.068],
                    [0.03, 0.006, 0.004],
                    if k.on { Paint(0x7fd0ff, 7) } else { CHROME },
                );
                for a in [-1., 1.] {
                    // Two pads for two players.
                    let x = a * 0.10;
                    self.pad(
                        [x, 0.025, 0.13],
                        [0.11, 0.034, 0.055],
                        if a > 0. { k.pale.kind(4) } else { DARK },
                    );
                    for s in [-1., 1.] {
                        self.pad(
                            [x + s * 0.045, 0.018, 0.155],
                            [0.035, 0.032, 0.06],
                            if a > 0. { k.pale.kind(4) } else { DARK },
                        );
                        self.tube([x + s * 0.024, 0.045, 0.135], [0.018, 0.012, 0.018], CHROME);
                    }
                }
            }
            F::Fan => {
                if k.has(Column) {
                    self.tube([0., 0.02, 0.], [0.30, 0.04, 0.30], DARK);
                    self.pad([0., 0.55, 0.], [0.20, 1.02, 0.20], skin);
                    self.round([0., 0.58, 0.106], [0.13, 0.86, 0.06], DARK);
                    for i in 0..15 {
                        self.round(
                            [0., 0.19 + i as f32 * 0.056, 0.138],
                            [0.125, 0.020, 0.018],
                            CHROME.shade(0.8),
                        )
                        .pitch(0.4);
                    }
                    return;
                }
                self.part(Solid::Dome, [0., 0.02, 0.], [0.34, 0.04, 0.34], INK);
                self.tube([0., 0.55, 0.], [0.030, 1.06, 0.030], CHROME);
                self.tube([0., 1.16, -0.05], [0.12, 0.12, 0.12], skin)
                    .pitch(QUARTER);
                for i in 0..4 {
                    let t = i as f32 * TAU / 4. + 0.3;
                    self.orb(
                        [0.10 * t.cos(), 1.16 + 0.10 * t.sin(), 0.02],
                        [0.18, 0.11, 0.018],
                        k.body.kind(4),
                    )
                    .tilt(t);
                }
                for (r, z) in [(0.42, 0.02), (0.36, 0.055), (0.22, 0.07), (0.36, -0.02)] {
                    self.ring([0., 1.16, z], [r, 0.010, r], CHROME)
                        .pitch(QUARTER);
                }
                for i in 0..16 {
                    let t = i as f32 * TAU / 16.;
                    let (a, b) = (t.cos(), t.sin());
                    self.rod(
                        [a * 0.208, 1.16 + b * 0.208, 0.02],
                        [a * 0.03, 1.16 + b * 0.03, 0.075],
                        0.005,
                        CHROME,
                    );
                }
                self.tube([0., 1.16, 0.076], [0.07, 0.012, 0.07], skin)
                    .pitch(QUARTER);
            }
            _ => unreachable!(),
        }
    }
}
