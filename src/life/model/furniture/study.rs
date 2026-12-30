//! Screens, instruments and everything a hobby needs.
use super::*;
use Cut::*;

impl Model {
    /// A flat screen showing something when it is switched on.
    fn display(&mut self, k: &Kit, at: [f32; 3], w: f32, h: f32, n: usize) {
        let [x, y, z] = at;
        self.round([x, y, z], [w, h, 0.030], INK);
        if k.on {
            let p = self.block(
                [x, y, z + 0.0145],
                [w - 0.026, h - 0.026, 0.004],
                Paint(0xffffff, 13),
            );
            p.extra = 118. + n as f32;
        } else {
            self.block(
                [x, y, z + 0.0145],
                [w - 0.026, h - 0.026, 0.004],
                Paint(0x1a1f27, 5),
            );
        }
    }
    pub(super) fn equipment(&mut self, k: Kit) {
        use Form as F;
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
        let (x, z) = (w * 0.5, d * 0.5);
        match f {
            F::Computer => {
                let h = 0.75;
                self.feet(&k, x - 0.06, z - 0.06, h - 0.04);
                self.top(&k, h, w, d, false);
                if k.has(Drawers) || k.classic || k.s == Style::Simple {
                    let c = body.kind(1);
                    self.round([x - 0.24, 0.42, 0.], [0.36, 0.56, d - 0.12], c.shade(0.93));
                    for j in 0..3 {
                        self.drawer(
                            &k,
                            [x - 0.24, 0.23 + j as f32 * 0.185, z - 0.058],
                            0.34,
                            0.17,
                            c,
                        );
                    }
                }
                let screens = if k.has(Wide) || w > 1.8 { 2 } else { 1 };
                for j in 0..screens {
                    let from = self.parts.len();
                    let sw = if screens == 2 { 0.60 } else { 0.56 };
                    if k.s == Style::Simple {
                        // One of the old deep ones.
                        self.pad([0., 0.20, -0.10], [0.40, 0.36, 0.30], CHINA.shade(0.92));
                        self.round([0., 0.20, 0.04], [0.42, 0.37, 0.05], CHINA.shade(0.96));
                        let p = self.pad(
                            [0., 0.21, 0.055],
                            [0.33, 0.27, 0.03],
                            if on {
                                Paint(0xffffff, 13)
                            } else {
                                Paint(0x20302c, 5)
                            },
                        );
                        p.extra = 39.;
                        self.round([0., 0.012, -0.05], [0.26, 0.024, 0.24], CHINA.shade(0.85));
                    } else {
                        self.round([0., 0.008, -0.03], [0.22, 0.014, 0.17], CHROME);
                        self.block([0., 0.12, -0.06], [0.04, 0.22, 0.014], CHROME);
                        self.display(&k, [0., 0.30, -0.02], sw, 0.35, if j == 1 { 2 } else { 21 });
                    }
                    let turn = if screens == 2 {
                        if j == 0 { 0.18 } else { -0.18 }
                    } else {
                        0.
                    };
                    let at = if screens == 2 {
                        (j as f32 - 0.5) * 0.62
                    } else {
                        -0.05
                    };
                    self.transform(from, Vec3::ZERO, yaw(-turn), vec3(at, h, -z + 0.22));
                }
                self.round(
                    [-0.05, h + 0.012, 0.12],
                    [0.38, 0.018, 0.13],
                    if k.s == Style::Simple { CHINA } else { DARK },
                );
                for j in 0..4 {
                    self.block(
                        [-0.05, h + 0.0225, 0.075 + j as f32 * 0.029],
                        [0.35, 0.005, 0.022],
                        if k.s == Style::Simple {
                            CHINA.shade(0.8)
                        } else {
                            INK.shade(1.6)
                        },
                    );
                }
                self.orb(
                    [0.24, h + 0.016, 0.13],
                    [0.055, 0.032, 0.09],
                    if k.s == Style::Simple { CHINA } else { DARK },
                );
                if k.loft {
                    // The case, with a window and lights.
                    self.round([x - 0.12, 0.27, 0.], [0.19, 0.42, 0.42], DARK);
                    for j in 0..3 {
                        self.ring(
                            [x - 0.12, 0.16 + j as f32 * 0.12, 0.212],
                            [0.10, 0.012, 0.10],
                            if on { body.kind(7) } else { CHROME },
                        )
                        .pitch(QUARTER);
                    }
                }
                self.part(
                    Solid::Basin,
                    [-x + 0.13, h + 0.05, 0.05],
                    [0.075, 0.09, 0.075],
                    k.accent(0).kind(4),
                );
                for j in 0..4 {
                    let t = j as f32 * 1.6;
                    self.rod(
                        [-x + 0.13, h + 0.03, 0.05],
                        [-x + 0.13 + 0.03 * t.cos(), h + 0.17, 0.05 + 0.03 * t.sin()],
                        0.008,
                        finish(3 + 6 * j).kind(4),
                    );
                }
                if on {
                    self.lamp([0., 1.14, 0.135], 0.19);
                }
            }
            F::Television | F::Projector => {
                let c = body.kind(1);
                if f == F::Projector {
                    // A screen on a stand and the lamp throwing the film on it.
                    let (sw, sh) = (w - 0.1, (w - 0.1) * 0.56);
                    for a in [-1., 1.] {
                        self.rod(
                            [a * (x - 0.03), 0., -z + 0.10],
                            [a * (x - 0.03), 0.62 + sh + 0.05, -z + 0.10],
                            0.028,
                            INK,
                        );
                        self.rod(
                            [a * (x - 0.03), 0.02, -z + 0.02],
                            [a * (x - 0.03), 0.02, z],
                            0.026,
                            INK,
                        );
                    }
                    self.tube([0., 0.66 + sh, -z + 0.10], [0.06, w - 0.02, 0.06], INK)
                        .tilt(QUARTER);
                    self.block([0., 0.63 + sh * 0.5, -z + 0.11], [sw, sh, 0.008], WHITE);
                    if on {
                        self.picture(
                            [0., 0.63 + sh * 0.5, -z + 0.114],
                            sw - 0.06,
                            sh - 0.06,
                            Paint(0xffffff, 0),
                            2,
                        );
                    }
                    self.feet(&k, 0.20, z - 0.09, 0.40);
                    self.round([0., 0.41, 0.02], [0.50, 0.03, d - 0.10], timber);
                    self.round([0., 0.475, 0.03], [0.28, 0.10, 0.21], CHINA);
                    self.tube(
                        [0.06, 0.475, -0.085],
                        [0.07, 0.03, 0.07],
                        if on { BULB } else { GLASS },
                    )
                    .pitch(QUARTER);
                } else {
                    let floating = k.has(Slab) || k.s == Style::Deluxe;
                    let old = k.has(Tapered) || k.s == Style::Simple;
                    if old {
                        // A set in a wooden cabinet, with rabbit ears.
                        self.feet(&k, x - 0.08, z - 0.08, 0.30);
                        self.round([0., 0.36, 0.], [w, 0.10, d - 0.03], timber);
                        self.round([0., 0.74, -0.01], [w * 0.78, 0.60, d - 0.08], c);
                        self.pad(
                            [-0.06, 0.76, z - 0.06],
                            [w * 0.52, 0.44, 0.07],
                            Paint(0x20282a, 5),
                        );
                        if on {
                            self.picture(
                                [-0.06, 0.76, z - 0.028],
                                w * 0.46,
                                0.37,
                                Paint(0xffffff, 0),
                                20,
                            );
                        }
                        for i in 0..2 {
                            self.tube(
                                [w * 0.30, 0.90 - i as f32 * 0.11, z - 0.05],
                                [0.055, 0.03, 0.055],
                                CHROME,
                            )
                            .pitch(QUARTER);
                        }
                        for i in 0..5 {
                            self.block(
                                [w * 0.30, 0.67 - i as f32 * 0.025, z - 0.05],
                                [0.09, 0.008, 0.01],
                                DARK,
                            );
                        }
                        for a in [-1., 1.] {
                            self.rod([0., 1.05, -0.05], [a * 0.17, 1.38, -0.08], 0.007, CHROME);
                        }
                        self.part(Solid::Dome, [0., 1.05, -0.05], [0.09, 0.04, 0.09], DARK);
                    } else {
                        let h = (w - 0.02) * 0.56;
                        let h = h.min(1.12);
                        let sw = h / 0.565;
                        if !floating {
                            self.feet(&k, x - 0.08, z - 0.07, 0.13);
                        }
                        let base = if floating { 0.20 } else { 0.13 };
                        self.round([0., base + 0.16, 0.], [w, 0.32, d - 0.03], c.shade(0.93));
                        self.round([0., base + 0.33, 0.], [w + 0.01, 0.026, d - 0.01], timber);
                        let n = (w / 0.52).round().max(2.) as i32;
                        for i in 0..n {
                            let each = (w - 0.03) / n as f32;
                            let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                            if i == n / 2 && n % 2 == 1 {
                                self.block(
                                    [at, base + 0.165, z - 0.02],
                                    [each - 0.03, 0.25, 0.012],
                                    DARK,
                                );
                                self.round(
                                    [at, base + 0.09, z - 0.05],
                                    [each * 0.7, 0.06, 0.10],
                                    INK,
                                );
                                self.block(
                                    [at + each * 0.25, base + 0.09, z + 0.002],
                                    [0.02, 0.008, 0.004],
                                    if on { Paint(0x7fd0ff, 7) } else { CHROME },
                                );
                            } else {
                                self.drawer(
                                    &k,
                                    [at, base + 0.165, z - 0.022],
                                    each - 0.012,
                                    0.28,
                                    c,
                                );
                            }
                        }
                        if floating {
                            self.block(
                                [0., base + h * 0.5 + 0.36, -z + 0.02],
                                [w, 1.42, 0.03],
                                timber.shade(0.8),
                            );
                            for i in 0..(w / 0.10) as i32 {
                                self.block(
                                    [
                                        -x + 0.05 + i as f32 * 0.10,
                                        base + h * 0.5 + 0.36,
                                        -z + 0.037,
                                    ],
                                    [0.05, 1.42, 0.012],
                                    timber,
                                );
                            }
                        } else {
                            self.round([0., base + 0.35, -0.02], [sw * 0.42, 0.016, 0.18], CHROME);
                            self.block([0., base + 0.39, -0.05], [0.09, 0.09, 0.02], CHROME);
                        }
                        let y = base + 0.42 + h * 0.5;
                        self.display(
                            &k,
                            [0., y, if floating { -z + 0.07 } else { -0.03 }],
                            sw - 0.04,
                            h,
                            20,
                        );
                        self.round([0., base + 0.37, z - 0.10], [sw * 0.5, 0.05, 0.07], DARK);
                    }
                }
                if on {
                    self.lamp([0., 1.0, 0.33], 0.285);
                }
            }
            F::Fireplace => {
                let glow = Paint(0xff8a30, 7);
                let flames = |m: &mut Self, at: [f32; 3], s: f32| {
                    for i in 0..4 {
                        let t = (i as f32 - 1.5) * 0.11 * s;
                        m.rod(
                            [at[0] + t - 0.13 * s, at[1] + 0.03, at[2] - 0.02],
                            [
                                at[0] + t + 0.13 * s,
                                at[1] + 0.07 + 0.02 * (i % 2) as f32,
                                at[2] + 0.02,
                            ],
                            0.065 * s,
                            WALNUT.shade(0.7),
                        );
                    }
                    if on {
                        for (i, h) in [0.24, 0.36, 0.30, 0.20].into_iter().enumerate() {
                            let t = (i as f32 - 1.5) * 0.10 * s;
                            m.flame([at[0] + t, at[1] + 0.05, at[2]], 0.125 * s, h * s, glow);
                            m.flame(
                                [at[0] + t * 0.96, at[1] + 0.05, at[2] + 0.034 * s],
                                0.07 * s,
                                h * 0.58 * s,
                                Paint(0xffd873, 7),
                            );
                        }
                    }
                };
                if k.has(Metal) || k.s == Style::Loft {
                    // A wood stove with its pipe.
                    let iron = Paint(0x2d2f33, 3).part(0);
                    self.round([0., 0.05, 0.], [w, 0.06, d], Paint(0x8d8a84, 19))
                        .extra = 3.;
                    self.feet(&k, 0.22, 0.17, 0.28);
                    self.round([0., 0.54, 0.], [0.60, 0.54, 0.46], iron);
                    self.round([0., 0.825, 0.], [0.68, 0.035, 0.54], iron);
                    self.round([0., 0.53, 0.232], [0.46, 0.40, 0.02], iron.shade(1.2));
                    self.part(
                        Solid::Arch,
                        [0., 0.54, 0.243],
                        [0.36, 0.30, 0.008],
                        if on {
                            Paint(0xff9a45, 7)
                        } else {
                            Paint(0x1a1c20, 5)
                        },
                    );
                    flames(self, [0., 0.35, 0.248], 0.62);
                    self.rod([0.19, 0.60, 0.25], [0.19, 0.48, 0.265], 0.016, BRASS);
                    self.tube([0., 1.80, -0.08], [0.15, 1.95, 0.15], iron);
                    for y in [0.86, 1.5, 2.2] {
                        self.ring([0., y, -0.08], [0.17, 0.03, 0.17], iron.shade(0.8));
                    }
                    for i in 0..6 {
                        self.tube(
                            [
                                x - 0.12,
                                0.13 + (i / 2) as f32 * 0.09,
                                -0.06 + (i % 2) as f32 * 0.10,
                            ],
                            [0.09, 0.30, 0.09],
                            OAK.shade(0.85),
                        )
                        .tilt(QUARTER)
                        .size
                        .y = 0.2;
                    }
                } else {
                    let stone = k.has(Stone);
                    let c = if stone { body.kind(19) } else { body.kind(1) };
                    let e = k.stone();
                    let opening = w * 0.52;
                    self.round([0., 0.045, 0.02], [w, 0.09, d + 0.02], Paint(0x8d8a84, 19))
                        .extra = 3.;
                    for a in [-1., 1.] {
                        let at = a * (x - (w - opening) * 0.25 - 0.02);
                        let ww = (w - opening) * 0.5;
                        self.round([at, 0.56, -0.02], [ww, 0.98, d - 0.06], c).extra =
                            if stone { e } else { 0. };
                        if k.has(Fluting) || k.classic {
                            self.part(
                                Solid::Fluted,
                                [at, 0.52, z - 0.04],
                                [ww * 0.62, 0.76, 0.06],
                                c.shade(1.05),
                            );
                            self.round([at, 0.94, z - 0.03], [ww * 0.82, 0.09, 0.08], c);
                            self.round([at, 0.12, z - 0.03], [ww * 0.82, 0.10, 0.08], c);
                        }
                    }
                    self.round([0., 0.94, -0.02], [w - 0.03, 0.23, d - 0.06], c)
                        .extra = if stone { e } else { 0. };
                    for (i, s) in [0., 0.03, 0.06].into_iter().enumerate() {
                        self.round(
                            [0., 1.06 + i as f32 * 0.028, 0.],
                            [w - 0.04 + s, 0.03, d - 0.02 + s * 0.4],
                            c.shade(1.04),
                        )
                        .extra = if stone { e } else { 0. };
                    }
                    self.block(
                        [0., 0.45, -z + 0.03],
                        [opening, 0.76, 0.03],
                        Paint(0x2a211e, 0),
                    );
                    for j in 0..6 {
                        for i in 0..5 {
                            let at = (i as f32 - 2. + 0.5 * (j % 2) as f32 - 0.25) * opening * 0.2;
                            self.block(
                                [at, 0.15 + j as f32 * 0.115, -z + 0.048],
                                [opening * 0.185, 0.10, 0.006],
                                Paint(0x6d3b2e, 0).shade(0.75 + 0.3 * k.chance((i + j * 9) as u32)),
                            );
                        }
                    }
                    for i in 0..5 {
                        self.rod(
                            [(i as f32 - 2.) * 0.09, 0.15, -0.09],
                            [(i as f32 - 2.) * 0.09, 0.15, 0.12],
                            0.016,
                            INK,
                        );
                    }
                    flames(self, [0., 0.15, 0.02], opening / 0.62);
                    // What stands on the mantel.
                    self.part(
                        Solid::Gourd,
                        [-w * 0.32, 1.24, 0.],
                        [0.12, 0.24, 0.12],
                        k.accent(0).kind(4),
                    );
                    self.part(
                        Solid::Arch,
                        [0., 1.22, 0.],
                        [0.22, 0.20, 0.10],
                        timber.part(1),
                    );
                    self.tube([0., 1.225, 0.053], [0.13, 0.008, 0.13], CHINA)
                        .pitch(QUARTER);
                    for (i, h) in [0.20, 0.14].into_iter().enumerate() {
                        self.tube(
                            [w * 0.28 + i as f32 * 0.09, 1.13 + h * 0.5, 0.],
                            [0.045, h, 0.045],
                            CHINA,
                        );
                    }
                }
                if on {
                    self.lamp([0., 0.411, d * 0.5 + 0.17], 1.16);
                }
            }
            _ => {
                let r = w.min(d) * 0.46;
                let top = 1.20;
                for n in 0..3 {
                    let t = n as f32 * TAU / 3. + 0.5;
                    let foot = vec3(r * t.cos(), 0.01, r * t.sin());
                    let hip = vec3(0.03 * t.cos(), top, 0.03 * t.sin());
                    self.span(Solid::Peg, foot, hip, 0.036, 0.036, timber);
                    self.span(
                        Solid::Drum,
                        foot.lerp(hip, 0.42),
                        vec3(0., 0.42, 0.),
                        0.010,
                        0.010,
                        k.metal(),
                    );
                }
                self.tube([0., top, 0.], [0.09, 0.05, 0.09], k.metal());
                self.rod([0., top, 0.], [0., top + 0.09, 0.], 0.028, trim);
                if f == F::Camera {
                    let y = 1.33;
                    self.round([0., y, 0.], [0.15, 0.10, 0.07], body.kind(6));
                    self.round([0., y + 0.052, 0.], [0.15, 0.022, 0.07], CHROME);
                    self.part(
                        Solid::Wedge,
                        [0., y + 0.085, 0.],
                        [0.09, 0.05, 0.06],
                        CHROME,
                    );
                    for (at, r, l) in [(0.055, 0.085, 0.05), (0.095, 0.075, 0.04)] {
                        self.tube([0., y - 0.005, at], [r, l, r], INK)
                            .pitch(QUARTER);
                    }
                    self.part(
                        Solid::Dome,
                        [0., y - 0.005, 0.118],
                        [0.06, 0.012, 0.06],
                        GLASS,
                    )
                    .pitch(QUARTER);
                    self.tube([-0.05, y + 0.070, 0.], [0.024, 0.014, 0.024], CHROME);
                    self.part(
                        Solid::Bow,
                        [0., y - 0.03, -0.05],
                        [0.13, 0.16, 0.01],
                        WALNUT.kind(6),
                    )
                    .tilt(PI);
                } else {
                    let (a, b) = (vec3(0., 1.16, -0.34), vec3(0., 1.52, 0.40));
                    let at = |t: f32| a.lerp(b, t);
                    self.span(Solid::Drum, at(0.18), at(0.66), 0.095, 0.095, body.kind(4));
                    self.span(Solid::Drum, at(0.62), at(1.), 0.125, 0.125, body.kind(4));
                    self.span(Solid::Drum, at(0.96), at(1.02), 0.140, 0.140, BRASS.part(2));
                    self.span(Solid::Drum, at(0.60), at(0.64), 0.130, 0.130, BRASS.part(2));
                    self.span(Solid::Drum, at(0.06), at(0.20), 0.055, 0.055, BRASS.part(2));
                    self.span(Solid::Drum, at(0.), at(0.08), 0.035, 0.035, DARK);
                    self.span(
                        Solid::Drum,
                        at(0.24) + Vec3::Y * 0.075,
                        at(0.46) + Vec3::Y * 0.075,
                        0.028,
                        0.028,
                        DARK,
                    );
                    self.span(Solid::Drum, at(1.021), at(1.024), 0.115, 0.115, GLASS);
                }
            }
        }
    }

    pub(super) fn maker(&mut self, k: Kit) {
        use Form as F;
        let Kit {
            w,
            d,
            body,
            trim,
            f,
            timber,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        match f {
            F::Easel => {
                let big = k.s == Style::Studio || k.has(Doors);
                if big {
                    // A studio easel on a square base with a crank.
                    for a in [-1., 1.] {
                        self.round([a * 0.24, 0.05, 0.], [0.06, 0.06, d - 0.10], timber);
                        self.round([a * 0.13, 0.98, -0.12], [0.045, 1.88, 0.05], timber)
                            .pitch(-0.07);
                        self.beam(
                            [a * 0.24, 0.07, -z + 0.12],
                            [a * 0.13, 1.05, -0.15],
                            0.034,
                            timber,
                        );
                    }
                    self.round([0., 0.05, z - 0.09], [0.54, 0.06, 0.06], timber);
                    self.round([0., 1.90, -0.18], [0.36, 0.05, 0.05], timber);
                } else {
                    for a in [-1., 1.] {
                        self.beam([a * 0.36, 0., 0.24], [a * 0.05, 1.82, -0.09], 0.038, timber);
                    }
                    self.beam([0., 0., -z + 0.06], [0., 1.72, -0.10], 0.036, timber);
                    self.rod([-0.25, 0.60, 0.13], [0.25, 0.60, 0.13], 0.03, timber);
                }
                self.round([0., 0.72, 0.13], [0.80, 0.035, 0.12], timber);
                let from = self.parts.len();
                self.block([0., 0.45, 0.], [0.66, 0.88, 0.022], WHITE);
                self.picture(
                    [0., 0.45, 0.013],
                    0.655,
                    0.875,
                    Paint(0xffffff, 0),
                    k.letter().unwrap_or([0, 11, 17][k.seed as usize % 3]),
                );
                self.transform(
                    from,
                    Vec3::ZERO,
                    Quat::from_rotation_x(-0.14),
                    vec3(0., 0.74, 0.12),
                );
                self.part(Solid::Basin, [0.31, 0.79, 0.15], [0.09, 0.11, 0.09], CHINA);
                for n in 0..5 {
                    let t = n as f32 * 1.3;
                    let tip = [0.31 + 0.035 * t.cos(), 0.99, 0.15 + 0.03 * t.sin()];
                    self.rod([0.31, 0.78, 0.15], tip, 0.007, timber);
                    self.orb(tip, [0.014, 0.035, 0.014], finish(3 + n * 5));
                }
                for n in 0..6 {
                    self.tube(
                        [-0.34 + n as f32 * 0.065, 0.745, 0.165],
                        [0.04, 0.016, 0.04],
                        finish([27, 25, 4, 10, 28, 24][n]).kind(4),
                    );
                }
            }
            F::Piano => {
                let concert = k.has(Turned);
                let ink = body.kind(4);
                let lift: f32 = if concert { 0.62 } else { 0.335 };
                let (keys, front, y) = match k.s {
                    Style::Deluxe => (1.26, z - 0.10, 0.73),
                    Style::Studio => (w - 0.10, 0.03, 0.75),
                    _ => (1.26, z - 0.13, 0.73),
                };
                match k.s {
                    Style::Deluxe => {
                        // The case narrows to a curve at the back.
                        for a in [-1., 1.] {
                            self.part(
                                Solid::Turned,
                                [a * (x - 0.16), 0.32, z - 0.30],
                                [0.12, 0.64, 0.12],
                                ink,
                            );
                        }
                        self.part(
                            Solid::Turned,
                            [-0.30, 0.32, -z + if concert { 0.30 } else { 0.63 }],
                            [0.12, 0.64, 0.12],
                            ink,
                        );
                        let n = 34;
                        for i in 0..n {
                            let t = i as f32 / (n - 1) as f32;
                            let depth = z - 0.22 - t * (d - 0.36) * if concert { 1. } else { 0.78 };
                            // Straight on the left, waisted on the right.
                            let right =
                                x - 0.03 - (x * 1.02) * (0.5 - 0.5 * (t * PI).cos()).powf(1.25);
                            let left = -x + 0.02 + 0.10 * (t - 0.8).max(0.) * 5. * 0.35;
                            let (mid, wide) = ((left + right) * 0.5, right - left);
                            self.round(
                                [mid, 0.78, depth],
                                [wide, 0.28, (d - 0.36) / n as f32 + 0.035],
                                ink,
                            );
                            self.block(
                                [mid, 0.925, depth],
                                [wide - 0.05, 0.006, (d - 0.36) / n as f32 + 0.014],
                                Paint(0xb98a48, 1).shade(0.95),
                            );
                            let from = self.parts.len();
                            self.block(
                                [mid + x, 0., depth],
                                [wide, 0.022, (d - 0.36) / n as f32 + 0.03],
                                ink,
                            );
                            self.transform(
                                from,
                                Vec3::ZERO,
                                Quat::from_rotation_z(lift),
                                vec3(-x + 0.01, 0.95, 0.),
                            );
                        }
                        for i in 0..18 {
                            let at = -x + 0.12 + i as f32 * 0.052;
                            let long = (d - 0.55)
                                * (1. - i as f32 * 0.034)
                                * if concert { 1. } else { 0.78 };
                            self.block(
                                [at, 0.935, z - 0.30 - long * 0.5],
                                [0.004, 0.004, long],
                                BRASS,
                            );
                        }
                        self.rod(
                            [x * 0.62, 0.93, 0.12],
                            [x * 0.42, 0.945 + (x * 1.42 - 0.01) * lift.tan(), 0.10],
                            0.024,
                            ink,
                        );
                        self.round([0., 1.04, z - 0.34], [0.72, 0.24, 0.012], ink)
                            .pitch(-0.26);
                        self.round([0., 1.03, z - 0.325], [0.42, 0.22, 0.006], WHITE)
                            .pitch(-0.26);
                        self.round([0., 0.74, front - 0.01], [w - 0.04, 0.12, 0.24], ink);
                        self.rod([0., 0.10, 0.35], [0., 0.64, 0.35], 0.05, ink);
                        for a in [-1., 0., 1.] {
                            self.round([a * 0.06, 0.06, 0.42], [0.035, 0.012, 0.11], BRASS);
                        }
                    }
                    Style::Studio => {
                        for a in [-1., 1.] {
                            self.beam(
                                [a * (x - 0.10), 0.02, -z + 0.02],
                                [a * (x - 0.22), 0.70, z - 0.02],
                                0.034,
                                trim,
                            );
                            self.beam(
                                [a * (x - 0.10), 0.02, z - 0.02],
                                [a * (x - 0.22), 0.70, -z + 0.02],
                                0.034,
                                trim,
                            );
                        }
                        self.round([0., 0.725, 0.], [w, 0.08, d - 0.02], ink);
                        for i in 0..7 {
                            self.tube(
                                [-w * 0.30 + i as f32 * 0.10, 0.772, -z + 0.07],
                                [0.028, 0.02, 0.028],
                                CHROME,
                            );
                        }
                        self.block(
                            [0., 0.768, -z + 0.07],
                            [0.14, 0.008, 0.05],
                            if k.on { Paint(0x8fe0d0, 7) } else { BLACK },
                        );
                        self.round([0., 0.90, -z + 0.05], [0.42, 0.26, 0.010], GLASS)
                            .pitch(-0.2);
                        self.block([0., 0.89, -z + 0.062], [0.34, 0.22, 0.004], WHITE)
                            .pitch(-0.2);
                    }
                    _ => {
                        let c = body.kind(1);
                        let top = if k.has(Tapered) {
                            1.145
                        } else if k.has(Planks) {
                            1.374
                        } else {
                            1.22
                        };
                        let h = top - 0.02;
                        self.round([0., 0.02 + h * 0.5, -z + 0.20], [w, h, 0.36], c);
                        if k.has(Planks) {
                            for board in 0..11 {
                                self.round(
                                    [(board as f32 - 5.) * w * 0.086, 0.33, -z + 0.405],
                                    [w * 0.079, 0.462, 0.028],
                                    k.timber.shade(0.9 + 0.13 * k.chance(board)),
                                );
                            }
                            self.round(
                                [0., top - 0.094, -z + 0.387],
                                [w * 0.94, 0.112, 0.048],
                                k.trim,
                            );
                        }
                        self.round(
                            [0., top + 0.02, -z + 0.20],
                            [w + 0.03, 0.04, 0.40],
                            c.shade(1.05),
                        );
                        for a in [-1., 1.] {
                            self.round([a * (x - 0.03), 0.70, front - 0.02], [0.06, 0.14, 0.30], c);
                            self.part(
                                if k.has(Tapered) {
                                    Solid::Taper
                                } else {
                                    Solid::Turned
                                },
                                [a * (x - 0.05), 0.33, front + 0.05],
                                [0.08, 0.62, 0.08],
                                c,
                            );
                            self.block(
                                [a * w * 0.24, 1.02, -z + 0.385],
                                [w * 0.40, 0.26, 0.008],
                                c.shade(0.8),
                            );
                            self.round(
                                [a * w * 0.24, 1.02, -z + 0.388],
                                [w * 0.36, 0.22, 0.012],
                                c.shade(1.1),
                            );
                            self.rod(
                                [a * w * 0.40, 1.0, -z + 0.39],
                                [a * w * 0.40, 1.0, -z + 0.47],
                                0.014,
                                BRASS,
                            );
                            self.tube([a * w * 0.40, 1.06, -z + 0.47], [0.02, 0.11, 0.02], CHINA);
                            self.round(
                                [a * w * 0.24, 0.34, -z + 0.385],
                                [w * 0.40, 0.42, 0.012],
                                c.shade(0.88),
                            );
                        }
                        self.round([0., 0.66, front - 0.02], [w - 0.06, 0.06, 0.28], c);
                        self.round([0., 0.93, -z + 0.41], [0.46, 0.025, 0.06], c);
                        self.block([0., 1.05, -z + 0.41], [0.38, 0.24, 0.006], WHITE)
                            .pitch(-0.12);
                        for i in 0..5 {
                            self.block(
                                [0., 1.12 - i as f32 * 0.035, -z + 0.418],
                                [0.32, 0.006, 0.003],
                                INK,
                            )
                            .pitch(-0.12);
                        }
                        for a in [-1., 1.] {
                            self.round([a * 0.05, 0.07, -z + 0.44], [0.035, 0.012, 0.10], BRASS);
                        }
                    }
                }
                // Five octaves of keys.
                let n = if k.s == Style::Studio { 42 } else { 36 };
                let each = keys / n as f32;
                self.block(
                    [0., y + 0.025, front - 0.02],
                    [keys + 0.01, 0.012, 0.16],
                    Paint(0x8f8a80, 0),
                );
                for i in 0..n {
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.round(
                        [at, y + 0.036, front - 0.005],
                        [each - 0.003, 0.018, 0.15],
                        CHINA,
                    );
                    if !matches!(i % 7, 2 | 6) && i + 1 < n {
                        self.round(
                            [at + each * 0.5, y + 0.052, front - 0.035],
                            [each * 0.52, 0.018, 0.095],
                            BLACK,
                        );
                    }
                }
            }
            F::Guitar | F::Violin => {
                let violin = f == F::Violin;
                let s = if violin { 0.62 } else { 1. };
                let electric = k.loft && !violin;
                // The stand.
                for a in [-1., 1.] {
                    self.rod([a * 0.17, 0.01, 0.12], [0., 0.30, -0.06], 0.018, DARK);
                }
                self.rod([0., 0.01, -0.18], [0., 0.62 * s + 0.1, -0.07], 0.018, DARK);
                self.rod([-0.10, 0.10, 0.045], [0.10, 0.10, 0.045], 0.018, DARK);
                if violin {
                    self.rod([0., 0.34, -0.07], [-0.061, 0.678, -0.064], 0.014, DARK);
                    self.rod([-0.061, 0.678, -0.064], [-0.061, 0.678, 0.002], 0.01, DARK);
                }
                let from = self.parts.len();
                let c = if electric { body.kind(4) } else { body.kind(1) };
                let deep = if electric { 0.045 } else { 0.10 * s.max(0.7) };
                let outline = if violin { Solid::Violin } else { Solid::Guitar };
                let width = if violin { 0.34 } else { 0.39 };
                self.part(
                    outline,
                    [0., 0.27 * s, 0.],
                    [width * s, 0.54 * s, deep],
                    c.shade(if electric { 0.91 } else { 0.65 }),
                );
                if !electric {
                    self.part(
                        outline,
                        [0., 0.27 * s, deep * 0.5],
                        [width * s + 0.003, 0.54 * s + 0.003, 0.006],
                        if violin { WALNUT } else { Paint(0xe8ce9c, 1) },
                    );
                }
                self.part(
                    outline,
                    [0., 0.27 * s, deep * 0.5 + 0.002],
                    [(width - 0.009) * s, 0.531 * s, 0.006],
                    c,
                );
                let face = deep * 0.5 + 0.005;
                if electric {
                    for a in [-1., 1.] {
                        self.span(
                            Solid::Limb,
                            [a * 0.10, 0.42, 0.],
                            [a * 0.15, 0.56, 0.],
                            0.075,
                            0.045,
                            c,
                        );
                    }
                    self.orb([0.05, 0.24, face], [0.24, 0.30, 0.006], k.pale.kind(4));
                    for y in [0.22, 0.31, 0.39] {
                        self.round([0., y, face + 0.006], [0.085, 0.030, 0.012], INK);
                    }
                    for i in 0..3 {
                        self.tube(
                            [0.11, 0.10 + i as f32 * 0.04, face + 0.01],
                            [0.026, 0.018, 0.026],
                            CHROME,
                        )
                        .pitch(QUARTER);
                    }
                } else if violin {
                    for a in [-1., 1.] {
                        let slot = |b: f32, y: f32| [a * b, y, face + 0.0003];
                        self.rod(slot(0.047, 0.141), slot(0.036, 0.198), 0.005, BLACK);
                        for (x, y) in [(0.049, 0.14), (0.033, 0.20)] {
                            self.tube(slot(x, y), [0.010, 0.0015, 0.010], BLACK)
                                .pitch(QUARTER);
                        }
                    }
                    self.round([0., 0.054, face + 0.005], [0.034, 0.094, 0.014], INK);
                    self.round(
                        [0., 0.169, face + 0.006],
                        [0.044, 0.006, 0.014],
                        Paint(0xd9b878, 1),
                    );
                    self.orb([0.03, 0.045, face + 0.004], [0.07, 0.05, 0.02], INK);
                } else {
                    self.tube([0., 0.33, face], [0.105, 0.004, 0.105], BLACK)
                        .pitch(QUARTER);
                    self.ring([0., 0.33, face], [0.13, 0.004, 0.13], WALNUT)
                        .pitch(QUARTER);
                }
                if !violin {
                    self.round([0., 0.15, face + 0.006], [0.14, 0.02, 0.014], WALNUT);
                    self.round(
                        [0., 0.151, face + 0.013],
                        [0.059, 0.006, 0.004],
                        Paint(0xe8cd9f, 0),
                    );
                    if !electric {
                        for width in [0.112, 0.141] {
                            self.ring([0., 0.33, face + 0.001], [width, 0.002, width], INK)
                                .pitch(QUARTER);
                        }
                    }
                }
                let long = 0.50 * s;
                self.round(
                    [0., 0.52 * s + long * 0.5, face - 0.012],
                    [0.052 * s.max(0.7), long + 0.06, 0.028],
                    timber,
                );
                if !violin {
                    // Equal temperament. The twelfth fret halves the sounding length.
                    let mut previous = 1.02;
                    for i in 1..=14 {
                        let y = 0.15 + 0.87 * (-f32::from(i as u8) / 12.).exp2();
                        self.block([0., y, face + 0.004], [0.052, 0.0024, 0.003], CHROME);
                        if [3, 5, 7, 9, 12].contains(&i) {
                            self.tube(
                                [0., (previous + y) * 0.5, face + 0.0023],
                                [0.007, 0.001, 0.007],
                                WHITE,
                            )
                            .pitch(QUARTER);
                        }
                        previous = y;
                    }
                }
                let head = 0.52 * s + long;
                self.round(
                    [0., head + 0.08 * s, face - 0.02],
                    [0.075 * s.max(0.6), 0.15 * s, 0.022],
                    c.shade(0.85),
                );
                if violin {
                    self.part(
                        Solid::Donut,
                        [0., head + 0.17 * s, face - 0.03],
                        [0.05, 0.03, 0.05],
                        c.shade(0.85),
                    )
                    .tilt(QUARTER);
                }
                let pairs = if violin { 2 } else { 3 };
                for i in 0..pairs {
                    for a in [-1., 1.] {
                        let x = a * 0.056 * s.max(0.7);
                        let y = head
                            + (0.03 + i as f32 * 0.045) * s
                            + if violin && a > 0. { 0.013 } else { 0. };
                        let tone = if violin { INK } else { CHROME };
                        self.rod(
                            [a * 0.016, y, face - 0.02],
                            [x, y, face - 0.02],
                            0.007,
                            tone,
                        );
                        self.orb([x, y, face - 0.02], [0.023, 0.028, 0.012], tone);
                        self.tube(
                            [a * 0.018 * s, y, face - 0.007],
                            [0.011, 0.022, 0.011],
                            tone,
                        )
                        .pitch(QUARTER);
                        let at = a * (pairs - i) as f32 * 0.0077;
                        let bridge = if violin { 0.169 } else { 0.15 };
                        let nut = [at * 0.8, head, face + 0.008];
                        self.rod([at, bridge, face + 0.014], nut, 0.002, CHROME);
                        self.rod(nut, [a * 0.018 * s, y, face + 0.0025], 0.0018, CHROME);
                        if violin {
                            self.rod(
                                [at, 0.169, face + 0.014],
                                [at * 0.78, 0.083, face + 0.012],
                                0.002,
                                CHROME,
                            );
                        }
                    }
                }
                self.round(
                    [0., head, face + 0.003],
                    [0.054 * s.max(0.7), 0.006, 0.011],
                    WHITE,
                );
                let bow = self.parts.len();
                if violin {
                    // Horsehair on the underside, a slight inward curve on
                    // the stick and an ebony frog at the player's thumb.
                    self.round([0., 0.326, 0.], [0.009, 0.65, 0.0026], Paint(0xf1e4cc, 0));
                    self.round([0., 0.016, 0.009], [0.016, 0.045, 0.020], INK);
                    self.round([0., 0.649, 0.009], [0.010, 0.014, 0.023], timber);
                    for (start, end) in [(0., 0.093), (0.093, 0.286), (0.286, 0.52), (0.52, 0.65)] {
                        let tip = |v: f32| [0., v, 0.017 - 0.006 * (v * 4.82).sin()];
                        self.rod(tip(start), tip(end), 0.0075, WALNUT);
                    }
                    self.rod([0., 0.032, 0.016], [0., 0.085, 0.014], 0.010, INK);
                    self.rod([0., -0.022, 0.017], [0., 0.009, 0.017], 0.008, CHROME);
                }
                self.park_strings(from, bow);
            }
            F::Drum => {
                let jazz = k.has(Metal);
                let shell = body.kind(if jazz { 3 } else { 4 });
                let drum = |m: &mut Self, at: [f32; 3], r: f32, h: f32, pitch: f32| {
                    let from = m.parts.len();
                    m.tube([0., 0., 0.], [r, h, r], shell);
                    for s in [-0.5, 0.5] {
                        m.ring([0., s * h, 0.], [r + 0.014, 0.02, r + 0.014], CHROME);
                    }
                    m.tube(
                        [0., h * 0.5 + 0.002, 0.],
                        [r - 0.008, 0.006, r - 0.008],
                        WHITE,
                    );
                    for i in 0..8 {
                        let t = TAU * i as f32 / 8.;
                        m.block(
                            [(r * 0.5 + 0.004) * t.cos(), 0., (r * 0.5 + 0.004) * t.sin()],
                            [0.012, h * 0.8, 0.012],
                            CHROME,
                        );
                    }
                    m.transform(
                        from,
                        Vec3::ZERO,
                        Quat::from_rotation_x(pitch),
                        Vec3::from(at),
                    );
                };
                let bass = if jazz { 0.49 } else { 0.58 };
                drum(self, [0., 0.02 + bass * 0.5, 0.16], bass, 0.42, QUARTER);
                for a in [-1., 1.] {
                    if jazz && a > 0. {
                        continue;
                    }
                    drum(
                        self,
                        [a * 0.17, if jazz { 0.71 } else { 0.80 }, 0.14],
                        0.29,
                        0.20,
                        -0.25,
                    );
                    self.rod(
                        [a * 0.17, if jazz { 0.69 } else { 0.78 }, 0.14],
                        [0., bass - 0.03, 0.14],
                        0.018,
                        CHROME,
                    );
                }
                drum(self, [-0.44, 0.38, -0.20], 0.40, 0.40, 0.);
                drum(self, [0.42, 0.60, -0.16], 0.35, 0.14, 0.);
                for (px, pz, h, r) in [
                    (-0.50, 0.24, 1.16, 0.42),
                    (0.52, 0.26, 1.08, 0.40),
                    (0.56, -0.18, 0.88, 0.32),
                ] {
                    self.rod([px, 0.08, pz], [px, h, pz], 0.014, CHROME);
                    for i in 0..3 {
                        let t = TAU * i as f32 / 3.;
                        self.rod(
                            [px + 0.12 * t.cos(), 0.01, pz + 0.12 * t.sin()],
                            [px, 0.22, pz],
                            0.012,
                            CHROME,
                        );
                    }
                    self.part(Solid::Cone, [px, h, pz], [r, 0.025, r], BRASS)
                        .tilt(px * 0.2);
                    self.orb([px, h + 0.012, pz], [0.04, 0.02, 0.04], BRASS);
                }
                for i in 0..3 {
                    let t = TAU * i as f32 / 3.;
                    self.rod(
                        [0.42 + 0.13 * t.cos(), 0.01, -0.16 + 0.13 * t.sin()],
                        [0.42, 0.54, -0.16],
                        0.014,
                        CHROME,
                    );
                    self.rod(
                        [0.13 * t.cos(), 0.01, -0.44 + 0.13 * t.sin()],
                        [0., 0.40, -0.44],
                        0.016,
                        CHROME,
                    );
                }
                self.tube([0., 0.45, -0.44], [0.30, 0.08, 0.30], DARK);
                for a in [0., 0.03] {
                    self.rod(
                        [0.33, 0.685, -0.08 + a],
                        [0.52, 0.69, -0.22 + a * 2.],
                        0.012,
                        OAK,
                    );
                }
            }
            F::Machine => {
                self.feet(&k, x - 0.06, z - 0.06, 0.70);
                self.round([0., 0.725, 0.], [w, 0.045, d], timber);
                self.drawer(&k, [-w * 0.32, 0.64, z - 0.05], w * 0.26, 0.11, timber);
                self.drawer(&k, [w * 0.32, 0.64, z - 0.05], w * 0.26, 0.11, timber);
                let c = body.kind(4);
                self.round([0.02, 0.77, -0.02], [0.42, 0.045, 0.18], c);
                self.round([0.17, 0.89, -0.02], [0.095, 0.22, 0.12], c);
                self.pad([0.02, 0.995, -0.02], [0.42, 0.095, 0.12], c);
                self.round([-0.15, 0.92, -0.02], [0.08, 0.10, 0.10], c);
                let needle = self.parts.len();
                self.rod([-0.15, 0.88, -0.02], [-0.15, 0.80, -0.02], 0.006, CHROME);
                self.round([-0.15, 0.80, -0.02], [0.03, 0.008, 0.04], CHROME);
                self.tube([0.245, 0.96, -0.02], [0.12, 0.03, 0.12], CHROME)
                    .tilt(QUARTER);
                self.tube(
                    [0.10, 1.07, -0.02],
                    [0.034, 0.055, 0.034],
                    finish(27).kind(4),
                );
                self.block([-0.19, 0.796, 0.06], [0.42, 0.006, 0.32], k.accent(0))
                    .turn(0.1);
                self.part(
                    Solid::Basin,
                    [-w * 0.38, 0.79, -z + 0.10],
                    [0.13, 0.08, 0.13],
                    Paint(0xc99f68, 20),
                )
                .extra = 23.;
                for i in 0..4 {
                    self.tube(
                        [
                            w * 0.36 + (i % 2) as f32 * 0.05,
                            0.775,
                            -z + 0.08 + (i / 2) as f32 * 0.05,
                        ],
                        [0.032, 0.05, 0.032],
                        finish([4, 20, 11, 24][i]).kind(4),
                    );
                }
                if k.classic {
                    self.ring([0.12, 0.30, 0.], [0.30, 0.02, 0.30], trim)
                        .tilt(QUARTER);
                    self.round([0., 0.10, 0.04], [0.34, 0.02, 0.22], trim)
                        .pitch(0.18);
                }
                let seat = self.parts.len();
                self.tube([0., 0.394, 0.], [0.335, 0.04, 0.335], timber);
                self.tube([0., 0.431, 0.], [0.34, 0.052, 0.34], k.accent(0).kind(6));
                self.ring(
                    [0., 0.428, 0.],
                    [0.339, 0.009, 0.339],
                    k.accent(0).shade(0.65),
                );
                self.tube([0., 0.313, 0.], [0.055, 0.131, 0.055], trim);
                self.tube([0., 0.184, 0.], [0.081, 0.179, 0.081], timber);
                for n in 0..4 {
                    let foot = yaw(QUARTER * n as f32 + 0.785) * vec3(0.173, 0.029, 0.);
                    self.span(Solid::Bevel, [0., 0.159, 0.], foot, 0.035, 0.053, timber);
                    self.part(
                        Solid::Drum,
                        foot - Vec3::Y * 0.013,
                        [0.04, 0.032, 0.04],
                        INK,
                    );
                }
                self.transform(seat, Vec3::ZERO, Quat::IDENTITY, vec3(-0.102, 0., 0.002));
                self.sewing = Some((needle, seat..self.parts.len()));
            }
            _ => {
                // A bench below a board of tools.
                let metal = k.loft;
                let c = if metal { body.kind(3) } else { timber };
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        self.round(
                            [a * (x - 0.06), 0.40, b * (z - 0.07)],
                            [0.085, 0.80, 0.085],
                            c,
                        );
                    }
                }
                self.round([0., 0.18, 0.], [w - 0.14, 0.03, d - 0.12], timber);
                for i in 0..5 {
                    self.round(
                        [0., 0.835, (i as f32 - 2.) * d * 0.197],
                        [w, 0.065, d * 0.193],
                        timber.shade(0.95 + 0.1 * k.chance(i)),
                    );
                }
                self.round(
                    [w * 0.24, 0.62, 0.02],
                    [w * 0.36, 0.32, d - 0.16],
                    body.kind(if metal { 3 } else { 1 }),
                );
                for i in 0..3 {
                    self.drawer(
                        &k,
                        [w * 0.24, 0.52 + i as f32 * 0.10, z - 0.06],
                        w * 0.35,
                        0.09,
                        body.kind(if metal { 3 } else { 1 }),
                    );
                }
                self.block(
                    [0., 1.36, -z + 0.02],
                    [w, 0.92, 0.024],
                    body.kind(1).shade(0.95),
                );
                self.round([0., 1.83, -z + 0.05], [w, 0.03, 0.12], timber);
                let hang = -z + 0.045;
                for i in 0..6 {
                    let at = w * (i as f32 / 6. - 0.41);
                    match i {
                        0 => {
                            self.rod([at, 1.20, hang], [at, 1.52, hang], 0.026, OAK);
                            self.round([at, 1.54, hang], [0.12, 0.045, 0.04], CHROME);
                        }
                        1 => {
                            self.part(Solid::Wedge, [at, 1.36, hang], [0.14, 0.40, 0.006], CHROME)
                                .tilt(PI);
                            self.round([at, 1.60, hang], [0.13, 0.10, 0.026], OAK);
                        }
                        2 | 3 => {
                            self.rod([at, 1.28, hang], [at, 1.44, hang], 0.010, CHROME);
                            self.rod(
                                [at, 1.44, hang],
                                [at, 1.56, hang],
                                0.030,
                                finish(if i == 2 { 27 } else { 25 }).kind(4),
                            );
                        }
                        4 => {
                            self.part(Solid::Loop, [at, 1.52, hang], [0.07, 0.014, 0.07], CHROME)
                                .pitch(QUARTER);
                            self.round([at, 1.38, hang], [0.03, 0.22, 0.012], CHROME);
                        }
                        _ => {
                            self.round([at, 1.40, hang], [0.10, 0.18, 0.06], finish(4).kind(4));
                            self.rod(
                                [at, 1.46, hang + 0.02],
                                [at - 0.12, 1.46, hang + 0.02],
                                0.022,
                                CHROME,
                            );
                        }
                    }
                }
                // A vice, a plane and shavings.
                self.round([-x + 0.16, 0.90, z - 0.10], [0.15, 0.085, 0.10], INK);
                self.round([-x + 0.16, 0.90, z + 0.01], [0.15, 0.085, 0.035], INK);
                self.rod(
                    [-x + 0.08, 0.885, z + 0.05],
                    [-x + 0.24, 0.885, z + 0.05],
                    0.014,
                    CHROME,
                );
                self.round([0.06, 0.90, 0.04], [0.24, 0.055, 0.065], WALNUT)
                    .turn(0.4);
                self.orb([0.0, 0.945, 0.015], [0.04, 0.05, 0.04], WALNUT);
                for i in 0..6 {
                    self.part(
                        Solid::Loop,
                        [
                            0.20 + 0.10 * k.chance(i),
                            0.878,
                            0.10 * k.chance(i + 9) - 0.10,
                        ],
                        [0.045, 0.02, 0.045],
                        OAK.shade(1.3),
                    )
                    .turn(i as f32);
                }
            }
        }
    }
}

impl Model {
    /// Slide the stool out from below the table before the resident sits.
    /// The change is applied to the cached, styled design only for this instance.
    pub(in crate::life) fn stitch(&self, position: Vec3, beat: f32, seated: f32) -> Self {
        let mut used = self.clone();
        if let Some((needle, stool)) = self.sewing.clone() {
            let offset = position - used.parts[stool.start].at;
            let pull = crate::land::smooth(0.015, 0.67, seated);
            for part in &mut used.parts[stool] {
                part.at += vec3(offset.x, 0., offset.z) * pull;
            }
            used.parts[needle].at.y += 0.012 + 0.012 * (beat * 5.1).cos();
            used.parts[needle + 1].at.y += 0.009;
        }
        used
    }
}
