//! Rugs, pictures, curtains and things to put on shelves.
use super::*;
use Cut::*;

/// Where the pictures start among the prints. See `prints`.
const PICTURES: f32 = 18.;

impl Model {
    /// A flat picture facing +Z, `n` counted from the first one.
    pub(super) fn picture(&mut self, at: [f32; 3], w: f32, h: f32, tint: Paint, n: usize) {
        self.block(at, [w, h, 0.008], tint.kind(13)).extra = PICTURES + (n % 22) as f32;
    }
    fn rug(&mut self, k: &Kit) {
        let Kit { w, d, f, body, .. } = *k;
        let layer = k.letter().unwrap_or(match f {
            Form::Playmat => 12,
            Form::Doormat => 16,
            Form::Yoga => 0,
            _ => [2, 5, 1, 14, 17, 8][k.seed as usize % 6],
        });
        if f == Form::Yoga {
            self.round([0., 0.006, 0.02], [w * 0.66, 0.010, d - 0.10], body.kind(2));
            for a in [-1., 1.] {
                self.block(
                    [a * w * 0.29, 0.0115, 0.02],
                    [0.012, 0.002, d - 0.2],
                    k.pale,
                );
            }
            self.tube(
                [0.02, 0.05, -d * 0.5 + 0.09],
                [0.09, w * 0.66, 0.09],
                body.shade(0.9).kind(2),
            )
            .tilt(QUARTER);
            self.round([w * 0.41, 0.045, 0.25], [0.10, 0.085, 0.20], k.accent(0));
            self.tube(
                [w * 0.42, 0.11, -0.35],
                [0.065, 0.22, 0.065],
                k.accent(1).kind(4),
            );
            return;
        }
        let rug = body.kind(11);
        if k.has(Round) {
            self.tube([0., 0.010, 0.], [w, 0.018, d], rug).extra = layer as f32;
            if k.has(Beaded) {
                for (i, r) in [0.96, 0.905, 0.84, 0.52, 0.455, 0.29, 0.22]
                    .into_iter()
                    .enumerate()
                {
                    self.ring(
                        [0., 0.018, 0.],
                        [w * r, 0.014, d * r],
                        if i % 2 == 0 {
                            k.pale
                        } else {
                            k.accent(i as u32)
                        },
                    );
                }
            }
            self.ring(
                [0., 0.012, 0.],
                [w + 0.01, 0.020, d + 0.01],
                body.shade(0.75).kind(2),
            );
        } else if k.has(Shell) {
            // A fleece, all curls and no corners.
            let c = k.cloth;
            self.orb([0., 0.012, 0.02 * d], [w * 0.80, 0.036, d * 0.84], c);
            for (x, z) in [
                (-0.33, 0.33),
                (0.33, 0.33),
                (-0.32, -0.27),
                (0.32, -0.27),
                (0., -0.40),
            ] {
                let (a, b): (f32, f32) = (x * w, z * d);
                let long = if x == 0. { 0.26 } else { 0.38 };
                for i in 0..10 {
                    let u = 0.62 + 0.10 * (i / 2) as f32;
                    let e = if i % 2 == 0 { 0.035 } else { -0.035 };
                    let way = glam::vec2(a, b);
                    let at = way * (u + 0.14) + way.perp().normalize() * e;
                    self.orb(
                        [at.x, 0.024, at.y],
                        [0.085 - 0.02 * u, 0.020, 0.07],
                        c.shade(0.94 + 0.11 * k.chance(i + 200)),
                    );
                }
                self.orb([a, 0.011, b], [w * 0.22, 0.030, d * long], c)
                    .turn(if x == 0. { 0. } else { -a.atan2(b) });
            }
            for i in 0..90 {
                let t = i as f32 * 2.4;
                let r = ((i as f32 + 0.5) / 90.).sqrt();
                let ear = 1. + 0.10 * (4. * t).cos().abs() * r;
                let (x, z) = (
                    t.cos() * w * 0.39 * r * ear,
                    0.02 * d + t.sin() * d * 0.41 * r * ear,
                );
                let s = 0.075 + 0.05 * k.chance(i);
                self.orb(
                    [x, 0.030 - 0.012 * r * r, z],
                    [s, 0.022, s * 0.8],
                    c.shade(0.94 + 0.11 * k.chance(i + 99)),
                )
                .turn(t);
            }
        } else {
            self.round([0., 0.010, 0.], [w, 0.018, d], rug).extra = layer as f32;
            if matches!(f, Form::Carpet | Form::Rug) && !k.has(Bare) {
                // The warp is knotted at both ends.
                let n = (d / 0.055) as i32;
                for a in [-1., 1.] {
                    for i in 0..n {
                        let z = (i as f32 + 0.5 - n as f32 * 0.5) * d / n as f32;
                        self.block(
                            [a * (w * 0.5 + 0.022), 0.006, z],
                            [0.05, 0.007, 0.014],
                            k.pale.shade(0.95),
                        );
                    }
                }
            }
        }
    }
    fn framed(&mut self, k: &Kit, at: [f32; 2], w: f32, h: f32, n: usize) {
        let [x, y] = at;
        let back = -0.170;
        let gilt = k.pick(
            &[Slab, Metal, Crowned, Round, Bare],
            if k.s == Style::Deluxe || k.s == Style::Classic {
                Crowned
            } else {
                Slab
            },
        );
        let c = match gilt {
            Metal => k.trim,
            Crowned => BRASS.part(2),
            _ => k.timber,
        };
        if gilt == Bare {
            // Canvas wrapped round its stretcher.
            self.block([x, y, back + 0.012], [w, h, 0.034], WHITE.shade(0.92));
            self.picture([x, y, back + 0.028], w - 0.002, h - 0.002, k.body, n);
            return;
        }
        if gilt == Round {
            self.tube([x, y, back + 0.01], [w, 0.03, w], c)
                .pitch(QUARTER);
            let p = self.part(
                Solid::Drum,
                [x, y, back + 0.022],
                [w - 0.05, 0.02, w - 0.05],
                k.body.kind(13),
            );
            p.pitch(QUARTER);
            p.extra = PICTURES + (n % 22) as f32;
            return;
        }
        let e = if gilt == Crowned { 0.055 } else { 0.026 };
        for a in [-1., 1.] {
            self.round([x + a * (w - e) * 0.5, y, back + 0.016], [e, h, 0.032], c);
            self.round([x, y + a * (h - e) * 0.5, back + 0.016], [w, e, 0.033], c);
            if gilt == Crowned {
                self.round(
                    [x + a * (w - e * 0.6) * 0.5, y, back + 0.030],
                    [e * 0.4, h, 0.018],
                    c.shade(1.12),
                );
                self.round(
                    [x, y + a * (h - e * 0.6) * 0.5, back + 0.030],
                    [w, e * 0.4, 0.018],
                    c.shade(1.12),
                );
                self.orb(
                    [x + a * (w - e) * 0.5, y + (h - e) * 0.5, back + 0.035],
                    [0.05, 0.05, 0.02],
                    c,
                );
                self.orb(
                    [x + a * (w - e) * 0.5, y - (h - e) * 0.5, back + 0.035],
                    [0.05, 0.05, 0.02],
                    c,
                );
            }
        }
        let mat = if gilt == Crowned {
            0.
        } else {
            (w.min(h) * 0.10).min(0.08)
        };
        self.block([x, y, back + 0.004], [w - e, h - e, 0.008], WHITE);
        self.picture(
            [x, y, back + 0.008],
            w - 2. * (e + mat) + 0.004,
            h - 2. * (e + mat) + 0.004,
            k.body,
            n,
        );
    }
    pub(super) fn decor(&mut self, k: Kit) {
        use Form as F;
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
        let clay = body.kind(4);
        match f {
            F::Rug | F::Carpet | F::Playmat | F::Doormat | F::Yoga => self.rug(&k),
            F::Art | F::Print | F::Frame => {
                let n = k.letter().unwrap_or(k.seed as usize % 20);
                match k.pick(&[Stack, Cubes, Rungs], A) {
                    // Several small ones hung together.
                    Stack => {
                        let s = w / 1.42;
                        for (i, (x, y, a, b)) in [
                            (-0.44, 0.16, 0.50, 0.62),
                            (0.13, 0.25, 0.50, 0.44),
                            (0.13, -0.26, 0.50, 0.46),
                            (-0.44, -0.37, 0.50, 0.34),
                            (0.56, 0.05, 0.26, 0.40),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            self.framed(&k, [x * s, 1.56 + y * s], a * s, b * s, (n + i * 3) % 20);
                        }
                    }
                    // Three in a row.
                    Cubes => {
                        for i in -1i32..=1 {
                            self.framed(
                                &k,
                                [i as f32 * w * 0.345, 1.55],
                                w * 0.31,
                                w * 0.52,
                                (n + (i + 1) as usize * 4) % 20,
                            );
                        }
                    }
                    Rungs => {
                        // Leaning on a ledge.
                        self.round([0., 1.26, -0.12], [w, 0.024, 0.13], timber);
                        for (i, (x, a, b)) in
                            [(-0.28, 0.40, 0.50), (0.08, 0.30, 0.36), (0.34, 0.24, 0.30)]
                                .into_iter()
                                .enumerate()
                        {
                            self.framed(
                                &k,
                                [x * w, 1.272 + b * w * 0.5],
                                a * w,
                                b * w,
                                (n + i * 4) % 20,
                            );
                        }
                    }
                    _ => {
                        let h = match f {
                            F::Print => (w * 1.36).min(1.24),
                            F::Frame => w * 1.22,
                            _ if k.has(Tall) => (w * 1.35).min(1.3),
                            _ => w * 0.67,
                        };
                        self.framed(&k, [0., 1.55], w, h, n);
                    }
                }
            }
            F::Board => {
                let h = w * 0.67;
                let back = -0.165;
                let chalk = k.pick(&[Slab, Glass, Metal], Bare);
                let face = match chalk {
                    Slab => Paint(0x2f3d38, 0),
                    Glass | Metal => Paint(0xf4f5f2, 4),
                    _ => Paint(0xc49a68, 2),
                };
                self.block([0., 1.55, back], [w - 0.03, h - 0.03, 0.02], face);
                for a in [-1., 1.] {
                    self.round(
                        [a * (w * 0.5 - 0.013), 1.55, back + 0.006],
                        [0.026, h, 0.032],
                        timber,
                    );
                    self.round(
                        [0., 1.55 + a * (h * 0.5 - 0.013), back + 0.006],
                        [w, 0.026, 0.032],
                        timber,
                    );
                }
                if chalk == Slab {
                    for i in 0..5 {
                        let long = w * (0.3 + 0.35 * k.chance(i));
                        self.block(
                            [
                                -w * 0.42 + long * 0.5,
                                1.55 + h * (0.30 - i as f32 * 0.13),
                                back + 0.011,
                            ],
                            [long, 0.012, 0.002],
                            WHITE.shade(0.9),
                        );
                    }
                    self.round(
                        [0., 1.55 - h * 0.5 - 0.01, back + 0.04],
                        [w * 0.7, 0.012, 0.06],
                        timber,
                    );
                } else {
                    for n in 0..7 {
                        let x = (n as f32 - 3.) * w * 0.125;
                        let y = 1.55 + h * 0.27 * (n as f32 * 4.7).sin();
                        let tall = 0.13 + 0.05 * k.chance(n);
                        if n % 3 == 0 {
                            self.picture([x, y, back + 0.013], 0.13, tall, body, n as usize * 5);
                        } else {
                            self.block(
                                [x, y, back + 0.012],
                                [0.11, tall, 0.003],
                                finish([0, 25, 3, 15, 9, 22, 19][n as usize]),
                            )
                            .tilt(0.1 * (n as f32 * 2.).sin());
                        }
                        self.orb(
                            [x, y + tall * 0.42, back + 0.018],
                            [0.016; 3],
                            finish([27, 28, 5][n as usize % 3]).kind(4),
                        );
                    }
                }
            }
            F::Blinds => self.curtains(&k),
            F::Clock => self.clock(&k),
            F::Vase => {
                let shape = [Solid::Gourd, Solid::Urn, Solid::Basin, Solid::Cone]
                    [k.letter().unwrap_or(k.seed as usize) % 4];
                let shape = match k.pick(&[Gourd, Shell, Column, Glass, Round, Stack], A) {
                    Gourd => Solid::Gourd,
                    Shell => Solid::Urn,
                    Column | Glass => Solid::Drum,
                    Round => Solid::Orb,
                    _ => shape,
                };
                let tall = if shape == Solid::Drum { 0.30 } else { 0.34 };
                let c = if k.has(Glass) { body.kind(5) } else { clay };
                if k.has(Stack) {
                    // Three of a family.
                    for (x, z, s, form) in [
                        (-0.10, -0.02, 1.0, Solid::Gourd),
                        (0.09, -0.05, 0.72, Solid::Urn),
                        (0.03, 0.10, 0.45, Solid::Orb),
                    ] {
                        self.part(
                            form,
                            [x, 0.18 * s, z],
                            [0.18 * s, 0.36 * s, 0.18 * s],
                            if s < 0.8 && s > 0.5 {
                                k.accent(0).kind(4)
                            } else {
                                c
                            },
                        );
                    }
                    return;
                }
                let r = if shape == Solid::Drum { 0.13 } else { 0.21 };
                self.part(shape, [0., tall * 0.5, 0.], [r, tall, r], c);
                let from = tall * 0.9;
                match k.pick(&[Floral, Leaves, Dots, Stars, Boat], Bare) {
                    Floral => {
                        for i in 0..9 {
                            let t = i as f32 * 2.4;
                            let r = 0.045 + 0.013 * i as f32;
                            let h = 0.60 - 0.017 * i as f32;
                            let (a, b) = (t.cos() * r, t.sin() * r);
                            self.rod([a * 0.2, from - 0.06, b * 0.2], [a, h, b], 0.007, LEAF);
                            let c = finish([27, 25, 22, 19, 4, 24][(k.seed as usize + i / 3) % 6]);
                            let p = self.part(
                                Solid::Bloom,
                                [a * 1.04, h + 0.012, b * 1.04],
                                [0.115, 0.10, 0.115],
                                c,
                            );
                            p.rot = Quat::from_rotation_arc(
                                Vec3::Y,
                                vec3(a * 3., 0.5, b * 3.).normalize(),
                            );
                        }
                        self.part(Solid::Tuft, [0., from + 0.07, 0.], [0.24, 0.17, 0.24], LEAF);
                    }
                    Leaves => {
                        for i in 0..6 {
                            let t = i as f32 * 2.4;
                            let p = self.part(
                                Solid::Frond,
                                [t.cos() * 0.11, from + 0.12, t.sin() * 0.11],
                                [0.12, 0.17, 0.32],
                                LEAF.shade(0.9 + 0.05 * i as f32),
                            );
                            p.pitch(-0.9).turn(-t + QUARTER);
                        }
                    }
                    Dots | Stars => {
                        // Dried stems with cotton heads.
                        for i in 0..8 {
                            let t = i as f32 * 2.4;
                            let (a, b) = (t.cos() * 0.10, t.sin() * 0.10);
                            let h = 0.52 + 0.16 * k.chance(i);
                            self.rod([0., from - 0.05, 0.], [a, h, b], 0.006, WALNUT);
                            self.orb(
                                [a, h, b],
                                [0.05, 0.055, 0.05],
                                if k.has(Dots) {
                                    WHITE
                                } else {
                                    Paint(0xd9a25a, 2)
                                },
                            );
                        }
                    }
                    Boat => {
                        for i in 0..5 {
                            let t = i as f32 * 1.3;
                            let p = self.part(
                                Solid::Blades,
                                [0.02 * t.cos(), from + 0.13, 0.02 * t.sin()],
                                [0.34, 0.42, 0.34],
                                Paint(0xc9ad7e, 0),
                            );
                            p.turn(t);
                        }
                    }
                    _ => {
                        self.tube([0., tall - 0.002, 0.], [r * 0.3, 0.005, r * 0.3], DARK);
                    }
                }
            }
            F::Bowl => {
                match k.pick(
                    &[Glass, Tiles, Stack, Wire, Caned, Stone, Nested, Cloche],
                    Bare,
                ) {
                    Stack => {
                        // A stand of cakes under glass.
                        self.part(Solid::Dome, [0., 0.012, 0.], [0.19, 0.024, 0.19], clay);
                        self.tube([0., 0.07, 0.], [0.035, 0.12, 0.035], clay);
                        self.tube([0., 0.135, 0.], [0.34, 0.016, 0.34], clay);
                        self.tube([0., 0.185, 0.], [0.21, 0.085, 0.21], Paint(0x7b4a34, 0));
                        self.part(
                            Solid::Donut,
                            [0., 0.23, 0.],
                            [0.215, 0.035, 0.215],
                            Paint(0xf3e3cf, 0),
                        );
                        self.orb([0., 0.255, 0.], [0.03; 3], finish(27).kind(4));
                        self.part(Solid::Dome, [0., 0.245, 0.], [0.29, 0.20, 0.29], GLASS);
                        self.orb([0., 0.355, 0.], [0.03; 3], GLASS);
                        return;
                    }
                    Nested => {
                        // One inside another, and a whisk in the smallest.
                        for (i, (r, y)) in [(0.38, 0.085), (0.29, 0.135), (0.20, 0.175)]
                            .into_iter()
                            .enumerate()
                        {
                            let c = if i == 1 {
                                k.accent(1)
                            } else if i == 2 {
                                k.pale
                            } else {
                                body
                            };
                            self.part(Solid::Basin, [0., y, 0.], [r, r * 0.44, r], c.kind(4));
                            self.ring(
                                [0., y + r * 0.215, 0.],
                                [r * 1.01, 0.010, r * 1.01],
                                c.kind(4).shade(1.08),
                            );
                        }
                        self.rod([0.02, 0.17, 0.], [0.14, 0.33, 0.02], 0.014, k.timber);
                        for t in 0..3 {
                            self.orb([-0.006, 0.17, 0.], [0.045, 0.07, 0.008], CHROME)
                                .turn(t as f32);
                        }
                        return;
                    }
                    Cloche => {
                        // A garden under glass.
                        self.tube([0., 0.018, 0.], [0.31, 0.036, 0.31], timber);
                        self.part(
                            Solid::Dome,
                            [0., 0.060, 0.],
                            [0.26, 0.055, 0.26],
                            super::plants::SOIL,
                        );
                        for i in 0..7 {
                            let t = i as f32 * 2.4;
                            let r = 0.03 + 0.012 * i as f32;
                            self.part(
                                Solid::Tuft,
                                [r * t.cos(), 0.085, r * t.sin()],
                                [0.09, 0.06, 0.09],
                                LEAF.shade(0.8 + 0.09 * k.chance(i) * 4.),
                            )
                            .turn(t);
                        }
                        for i in 0..7 {
                            let t = i as f32 * 0.9;
                            self.part(
                                Solid::Frond,
                                [0.045 * t.cos(), 0.15 + 0.012 * i as f32, 0.045 * t.sin()],
                                [0.055, 0.09, 0.13],
                                Paint(0x6aa04c, 0),
                            )
                            .pitch(-0.9)
                            .turn(-t + QUARTER);
                        }
                        self.orb(
                            [0.07, 0.085, 0.06],
                            [0.05, 0.035, 0.04],
                            Paint(0xa39d92, 19),
                        )
                        .extra = 2.;
                        self.part(Solid::Dome, [0., 0.19, 0.], [0.27, 0.31, 0.27], GLASS);
                        self.orb([0., 0.355, 0.], [0.035; 3], timber);
                        return;
                    }
                    Tiles => {
                        // A tray with a teapot and cups.
                        self.round([0., 0.012, 0.], [0.40, 0.022, 0.28], timber);
                        for a in [-1., 1.] {
                            self.part(
                                Solid::Bow,
                                [a * 0.19, 0.035, 0.],
                                [0.10, 0.04, 0.012],
                                k.metal(),
                            )
                            .turn(QUARTER);
                        }
                        self.orb([-0.06, 0.09, -0.02], [0.16, 0.13, 0.15], clay);
                        self.part(Solid::Dome, [-0.06, 0.155, -0.02], [0.08, 0.03, 0.08], clay);
                        self.orb([-0.06, 0.176, -0.02], [0.02; 3], clay);
                        self.rod([0.0, 0.08, -0.02], [0.07, 0.14, -0.02], 0.022, clay);
                        self.ring([-0.15, 0.09, -0.02], [0.08, 0.014, 0.08], clay)
                            .pitch(QUARTER);
                        for (x, z) in [(0.12, 0.04), (0.10, -0.08), (-0.12, 0.09)] {
                            self.tube([x, 0.027, z], [0.09, 0.008, 0.09], clay);
                            self.part(Solid::Basin, [x, 0.053, z], [0.06, 0.05, 0.06], clay);
                        }
                        return;
                    }
                    Glass => {
                        self.part(
                            Solid::Basin,
                            [0., 0.08, 0.],
                            [0.32, 0.16, 0.32],
                            body.kind(5),
                        );
                    }
                    Wire => {
                        for i in 0..14 {
                            let t = TAU * i as f32 / 14.;
                            self.rod(
                                [t.cos() * 0.09, 0.012, t.sin() * 0.09],
                                [t.cos() * 0.185, 0.12, t.sin() * 0.185],
                                0.007,
                                trim,
                            );
                        }
                        self.ring([0., 0.12, 0.], [0.38, 0.012, 0.38], trim);
                        self.ring([0., 0.012, 0.], [0.19, 0.012, 0.19], trim);
                    }
                    Caned => {
                        self.part(
                            Solid::Basin,
                            [0., 0.065, 0.],
                            [0.38, 0.13, 0.38],
                            Paint(0xc99f68, 20),
                        )
                        .extra = 23.;
                    }
                    _ => {
                        self.part(
                            Solid::Basin,
                            [0., 0.065, 0.],
                            [0.37, 0.13, 0.37],
                            if k.has(Stone) {
                                body.kind(19)
                            } else {
                                body.kind(1)
                            },
                        );
                    }
                }
                // Fruit: apples, oranges, a lemon or two and bananas.
                let kinds = [(27, 0.092), (4, 0.095), (26, 0.09), (25, 0.08)];
                for i in 0..9 {
                    let t = i as f32 * 2.4;
                    let ring = if i < 6 { 0.095 } else { 0.035 };
                    let y = if i < 6 { 0.125 } else { 0.185 };
                    let (c, r) = kinds[(i + k.seed as usize) % 4];
                    self.orb(
                        [t.sin() * ring, y, t.cos() * ring],
                        [r, r * 0.95, r],
                        finish(c).kind(4).shade(0.95),
                    );
                    self.rod(
                        [t.sin() * ring, y + r * 0.42, t.cos() * ring],
                        [t.sin() * ring + 0.006, y + r * 0.62, t.cos() * ring],
                        0.005,
                        WALNUT,
                    );
                }
                for i in 0..3 {
                    let from = self.parts.len();
                    self.part(Solid::Bow, [0., 0.225, 0.], [0.17, 0.09, 0.034], finish(25))
                        .tilt(PI);
                    self.transform(
                        from,
                        Vec3::ZERO,
                        yaw(0.5 + i as f32 * 0.2),
                        vec3(0., 0.004 * i as f32, 0.03 * i as f32),
                    );
                }
            }
            F::Books => {
                match k.pick(&[Tall, Stack, Leather], Bare) {
                    Tall => {
                        // A row held up by two bookends.
                        self.book_row(-0.17, 0., 0., 0.32, 0.27, k.seed as usize);
                        for a in [-1., 1.] {
                            self.orb([a * 0.215, 0.10, 0.], [0.10, 0.12, 0.12], clay);
                            self.orb([a * 0.215, 0.20, 0.03], [0.07, 0.09, 0.08], clay);
                            self.round([a * 0.21, 0.02, 0.], [0.09, 0.04, 0.15], timber);
                        }
                    }
                    Leather => {
                        self.books([0., 0., 0.], 2, k.seed);
                        self.round([0., 0.085, 0.], [0.19, 0.03, 0.14], body.kind(6))
                            .turn(0.3);
                        self.rod([-0.05, 0.106, 0.02], [0.07, 0.106, -0.02], 0.009, BRASS);
                    }
                    _ => {
                        let first = self.parts.len();
                        self.books([0., 0., 0.], if k.has(Stack) { 7 } else { 4 }, k.seed);
                        for (i, cover) in
                            self.parts[first..].iter_mut().step_by(2).rev().enumerate()
                        {
                            match i % 3 {
                                0 => cover.paint = body.kind(6),
                                1 => cover.paint = cover.paint.part(3),
                                _ => (),
                            }
                        }
                        if k.has(Stack) {
                            return;
                        }
                        self.ring([0.04, 0.128, 0.], [0.075, 0.01, 0.06], DARK);
                        self.ring([-0.04, 0.128, 0.], [0.075, 0.01, 0.06], DARK);
                    }
                }
            }
            F::Globe => {
                self.part(Solid::Turned, [0., 0.05, 0.], [0.17, 0.09, 0.17], timber);
                self.ring([0., 0.27, 0.], [0.355, 0.012, 0.355], BRASS.part(2))
                    .pitch(QUARTER);
                let sea = k.body.kind(4);
                self.orb([0., 0.27, 0.], [0.30; 3], sea);
                for i in 0..16 {
                    let v = 0.86 - 1.6 * k.chance(i * 3);
                    let t = i as f32 * 1.07;
                    let r = (1. - v * v).max(0.).sqrt();
                    let way = vec3(r * t.cos(), v, r * t.sin());
                    let land = [Paint(0x8fa35c, 0), Paint(0xc9b077, 0), Paint(0x6f8f5a, 0)]
                        [i as usize % 3];
                    let size = 0.05 + 0.07 * k.chance(i + 50);
                    let p = self.orb(
                        (vec3(0., 0.27, 0.) + way * 0.143).to_array(),
                        [size, 0.022, size * 0.7],
                        land,
                    );
                    p.rot = Quat::from_rotation_arc(Vec3::Y, way);
                }
                for a in [-1., 1.] {
                    self.orb([0., 0.27 + a * 0.172, 0.], [0.022, 0.03, 0.022], BRASS);
                }
            }
            F::Sculpture => self.sculpture(&k),
            _ => {
                // A tank with sand, weed and fish.
                let bowl = k.has(Round);
                let (y, h) = if bowl { (0.72, 0.42) } else { (0.75, 0.70) };
                if !bowl {
                    self.carcass_stand(&k, y);
                } else {
                    self.feet(&k, 0.14, 0.14, 0.70);
                    self.round([0., 0.70, 0.], [w.min(0.5), 0.03, d.min(0.5)], timber);
                }
                let mid = y + h * 0.5;
                if bowl {
                    self.orb([0., mid, 0.], [0.44, 0.42, 0.44], GLASS);
                } else {
                    self.block(
                        [0., mid, -d * 0.5 + 0.02],
                        [w - 0.05, h - 0.04, 0.012],
                        Paint(0x2f6f8c, 0),
                    );
                    self.block(
                        [0., y + 0.05, 0.],
                        [w - 0.04, 0.09, d - 0.05],
                        Paint(0xdcc79a, 0),
                    );
                    self.round([0., mid, 0.], [w - 0.02, h, d - 0.02], Paint(0x9fd0dc, 5));
                    for (v, t) in [(y + 0.012, 0.04), (y + h - 0.01, 0.055)] {
                        self.round([0., v, 0.], [w, t, d], trim);
                    }
                }
                let n = if bowl { 2 } else { (w * 6.) as i32 };
                for i in 0..n {
                    let x = (k.chance(i as u32) - 0.5) * (w * if bowl { 0.24 } else { 0.8 });
                    let v = mid + (k.chance(i as u32 + 30) - 0.45) * h * 0.55;
                    let z = (k.chance(i as u32 + 60) - 0.3) * d * 0.4;
                    let c = finish([20, 4, 28, 25, 24][i as usize % 5]).kind(4);
                    let s = if i % 2 == 0 { 1. } else { -1. };
                    self.orb([x, v, z], [0.085, 0.045, 0.022], c);
                    self.part(
                        Solid::Wedge,
                        [x - s * 0.05, v, z],
                        [0.045, 0.035, 0.008],
                        c.shade(0.85),
                    )
                    .tilt(s * QUARTER);
                    self.orb([x + s * 0.028, v + 0.006, z + 0.010], [0.009; 3], BLACK);
                }
                if !bowl {
                    for i in 0..(w * 7.) as i32 {
                        let x = (i as f32 + 0.5) / (w * 7.).floor() - 0.5;
                        let c = [LEAF, Paint(0x7fae4c, 0), Paint(0xb3524f, 0)][i as usize % 3];
                        let shape = if i % 3 == 2 {
                            Solid::Tuft
                        } else {
                            Solid::Blades
                        };
                        let tall = 0.18 + 0.24 * k.chance(i as u32 + 8);
                        self.part(
                            shape,
                            [x * (w - 0.14), y + 0.08 + tall * 0.5, -d * 0.16],
                            [0.17, tall, 0.15],
                            c,
                        );
                    }
                    self.part(
                        Solid::Bow,
                        [w * 0.2, y + 0.16, 0.],
                        [0.20, 0.17, 0.10],
                        Paint(0x9b9387, 19),
                    )
                    .extra = 2.;
                }
                if on {
                    self.block([0., y + h - 0.045, 0.], [w - 0.12, 0.012, 0.05], BULB);
                    self.lamp([0., 1.289, d * 0.516], 0.376);
                }
            }
        }
    }
    fn carcass_stand(&mut self, k: &Kit, h: f32) {
        let c = k.body.kind(1);
        self.round(
            [0., h * 0.5 + 0.02, 0.],
            [k.w - 0.01, h - 0.06, k.d - 0.02],
            c.shade(0.92),
        );
        self.block([0., 0.03, 0.], [k.w - 0.06, 0.06, k.d - 0.06], DARK);
        let n = (k.w / 0.45).round().max(1.) as i32;
        for i in 0..n {
            let each = (k.w - 0.04) / n as f32;
            let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
            self.door(
                k,
                [at, h * 0.5 + 0.02, k.d * 0.5 - 0.008],
                each - 0.012,
                h - 0.10,
                c,
                i % 2 == 0,
            );
        }
    }
    fn curtains(&mut self, k: &Kit) {
        let Kit {
            w,
            body,
            trim,
            timber,
            ..
        } = *k;
        let back = -0.115;
        let top = 2.36;
        match k.pick(
            &[Louvre, Rolled, Pleated, Doors, Paper, Rungs],
            if k.loft { Louvre } else { Drape },
        ) {
            Louvre | Rungs => {
                self.round([0., 2.37, back - 0.01], [w, 0.06, 0.08], body.kind(1));
                for i in 0..25 {
                    self.block(
                        [0., 2.31 - i as f32 * 0.052, back - 0.01],
                        [w - 0.02, 0.006, 0.052],
                        body.kind(1),
                    )
                    .pitch(0.72);
                }
                self.round(
                    [0., 1.015, back - 0.01],
                    [w - 0.02, 0.022, 0.055],
                    body.kind(1),
                );
                for s in [-1., 0., 1.] {
                    self.block(
                        [s * w * 0.36, 1.68, back + 0.018],
                        [if k.has(Rungs) { 0.026 } else { 0.006 }, 1.32, 0.003],
                        k.pale,
                    );
                }
                self.rod(
                    [w * 0.43, 2.34, back + 0.03],
                    [w * 0.43, 1.5, back + 0.03],
                    0.006,
                    k.pale,
                );
            }
            Rolled | Paper => {
                self.tube([0., 2.35, back - 0.01], [0.07, w, 0.07], k.cloth)
                    .tilt(QUARTER);
                self.block(
                    [0., 1.88, back],
                    [w - 0.05, 0.92, 0.006],
                    if k.has(Paper) { body.kind(16) } else { k.cloth },
                );
                self.round([0., 1.415, back], [w - 0.05, 0.026, 0.018], timber);
                self.rod([0., 1.40, back], [0., 1.30, back], 0.004, k.pale);
                self.orb([0., 1.29, back], [0.025, 0.03, 0.025], timber);
            }
            Pleated => {
                // Folds drawn up on cords.
                self.round([0., 2.37, back - 0.01], [w, 0.05, 0.07], k.cloth);
                self.block([0., 2.12, back], [w - 0.02, 0.48, 0.012], k.cloth);
                for i in 0..5 {
                    self.pad(
                        [0., 1.90 - i as f32 * 0.055, back + 0.004 + i as f32 * 0.004],
                        [w - 0.02, 0.085, 0.05],
                        k.cloth.shade(1.03 - 0.02 * i as f32),
                    );
                }
            }
            Doors => {
                // Shutters folded back to either side.
                for s in [-1., 1.] {
                    self.door(
                        &Kit {
                            cuts: &[Cut::Louvre, Cut::Knobs],
                            ..*k
                        },
                        [s * w * 0.335, 1.68, back],
                        w * 0.31,
                        1.34,
                        body.kind(1),
                        s < 0.,
                    );
                }
            }
            _ => {
                let c = if k.has(Tent) { body.kind(16) } else { k.cloth };
                self.rod(
                    [-w * 0.5 + 0.02, top, back],
                    [w * 0.5 - 0.02, top, back],
                    0.026,
                    k.metal(),
                );
                for s in [-1., 1.] {
                    self.orb(
                        [s * (w * 0.5 - 0.01), top, back],
                        [0.05, 0.055, 0.05],
                        k.metal(),
                    );
                    let x = s * w * 0.335;
                    if k.has(Bow) {
                        // Caught back with a cord at the waist.
                        self.part(
                            Solid::Drape,
                            [x - s * 0.01, 1.76, back],
                            [w * 0.30, 1.18, 0.11],
                            c,
                        );
                        self.part(
                            Solid::Drape,
                            [x + s * 0.03, 0.72, back],
                            [w * 0.23, 1.00, 0.10],
                            c,
                        )
                        .pitch(PI);
                        self.pad(
                            [x + s * 0.02, 1.19, back],
                            [w * 0.24, 0.07, 0.13],
                            k.accent(1),
                        );
                    } else {
                        self.part(Solid::Drape, [x, 1.21, back], [w * 0.33, 2.27, 0.11], c);
                    }
                    for i in 0..5 {
                        self.part(
                            Solid::Loop,
                            [x + (i as f32 - 2.) * w * 0.062, top - 0.005, back],
                            [0.045, 0.010, 0.045],
                            k.metal(),
                        )
                        .tilt(QUARTER);
                    }
                }
                if k.has(Crowned) {
                    self.part(
                        Solid::Drape,
                        [0., top - 0.10, back + 0.03],
                        [w, 0.30, 0.12],
                        c.shade(0.9),
                    );
                    self.round(
                        [0., top + 0.045, back + 0.01],
                        [w + 0.02, 0.05, 0.14],
                        timber,
                    );
                } else if k.has(Tent) {
                    self.part(
                        Solid::Drape,
                        [0., 1.26, back - 0.03],
                        [w * 0.55, 2.16, 0.05],
                        k.pale.kind(16),
                    );
                }
            }
        }
        let _ = trim;
    }
    fn clock(&mut self, k: &Kit) {
        let Kit { body, timber, .. } = *k;
        let y = 1.86;
        let mut r = 0.36;
        let mut front = -0.104;
        match k.pick(&[Crowned, Sputnik, Bell, Cubes, Shell, Round], Round) {
            Sputnik => {
                // Rays of brass and wood.
                for i in 0..16 {
                    let t = TAU * i as f32 / 16.;
                    let (a, b) = (t.sin(), t.cos());
                    let long = if i % 2 == 0 { 0.235 } else { 0.185 };
                    self.rod(
                        [a * 0.07, y + b * 0.07, -0.15],
                        [a * long, y + b * long, -0.15],
                        0.012,
                        if i % 2 == 0 { BRASS.part(2) } else { timber },
                    );
                    self.orb([a * long, y + b * long, -0.15], [0.03; 3], body.kind(4));
                }
                r = 0.20;
            }
            Crowned => {
                // A little house with a pendulum.
                self.round([0., y - 0.02, -0.13], [0.27, 0.34, 0.12], timber);
                for s in [-1., 1.] {
                    self.round(
                        [s * 0.085, y + 0.20, -0.12],
                        [0.24, 0.022, 0.17],
                        timber.shade(0.8),
                    )
                    .tilt(-s * 0.72);
                }
                self.part(
                    Solid::Wedge,
                    [0., y + 0.21, -0.13],
                    [0.24, 0.12, 0.10],
                    timber,
                );
                self.rod([0., y - 0.19, -0.11], [0., y - 0.40, -0.11], 0.007, BRASS);
                self.tube([0., y - 0.41, -0.11], [0.06, 0.012, 0.06], BRASS)
                    .pitch(QUARTER);
                for s in [-1., 1.] {
                    self.rod(
                        [s * 0.06, y - 0.19, -0.12],
                        [s * 0.06, y - 0.36 - 0.05 * s, -0.12],
                        0.004,
                        BRASS,
                    );
                    self.part(
                        Solid::Cone,
                        [s * 0.06, y - 0.40 - 0.05 * s, -0.12],
                        [0.035, 0.09, 0.035],
                        WALNUT,
                    );
                }
                r = 0.18;
                front = -0.062;
            }
            Bell | Cubes => {
                self.round([0., y, -0.14], [0.40, 0.40, 0.05], body.kind(1));
                r = 0.32;
            }
            Shell => {
                // A cat whose tail keeps time.
                let c = body.kind(4);
                self.orb([0., y - 0.02, -0.14], [0.27, 0.36, 0.07], c);
                self.orb([0., y + 0.21, -0.13], [0.21, 0.17, 0.08], c);
                for s in [-1., 1.] {
                    self.part(
                        Solid::Cone,
                        [s * 0.07, y + 0.31, -0.13],
                        [0.07, 0.09, 0.04],
                        c,
                    );
                    self.orb([s * 0.045, y + 0.22, -0.088], [0.05, 0.045, 0.02], WHITE);
                    self.orb([s * 0.05, y + 0.22, -0.078], [0.018, 0.034, 0.01], BLACK);
                }
                self.rod([0., y - 0.17, -0.14], [0.05, y - 0.37, -0.14], 0.022, c);
                r = 0.19;
                front = -0.098;
            }
            _ => {
                self.tube(
                    [0., y, -0.145],
                    [0.40, 0.07, 0.40],
                    if k.classic { timber } else { body.kind(3) },
                )
                .pitch(QUARTER);
                self.ring([0., y, -0.112], [0.40, 0.02, 0.40], k.metal())
                    .pitch(QUARTER);
            }
        }
        self.tube([0., y, front], [r, 0.010, r], CHINA)
            .pitch(QUARTER);
        for i in 0..12 {
            let t = TAU * i as f32 / 12.;
            let (a, b) = (t.sin() * r * 0.42, t.cos() * r * 0.42);
            let s = if i % 3 == 0 {
                [0.026 * r, 0.09 * r]
            } else {
                [0.014 * r, 0.05 * r]
            };
            self.block([a, y + b, front + 0.007], [s[0], s[1], 0.003], INK)
                .tilt(-t);
        }
        for (t, long, wide) in [(-0.9f32, 0.24, 0.045), (1.05, 0.38, 0.03)] {
            let tip = [t.sin() * r * long, y + t.cos() * r * long, front + 0.012];
            self.beam([0., y, front + 0.012], tip, wide * r, BLACK)
                .size
                .z = 0.003;
        }
        self.orb([0., y, front + 0.014], [0.05 * r, 0.05 * r, 0.006], BRASS);
    }
    fn sculpture(&mut self, k: &Kit) {
        let Kit {
            w, body, timber, ..
        } = *k;
        let plinth = |m: &mut Self, h: f32, r: f32| {
            m.round([0., h * 0.5, 0.], [r, h, r], Paint(0xd8d2c6, 19).part(1))
                .extra = 0.;
            m.round(
                [0., h - 0.015, 0.],
                [r + 0.03, 0.03, r + 0.03],
                Paint(0xd8d2c6, 19).part(1),
            );
        };
        let s = w.min(k.d);
        match k.pick(
            &[
                Globe, Ring, Shell, Column, Boat, Stack, Critter, Bell, Spool, Wader, Chimes,
            ],
            Spool,
        ) {
            Globe => {
                plinth(self, 0.42, s * 0.55);
                self.orb([0., 0.42 + s * 0.42, 0.], [s * 0.86; 3], body.kind(10));
            }
            Ring => {
                // A hoop turning inside another.
                plinth(self, 0.70, s * 0.6);
                self.part(
                    Solid::Donut,
                    [0., 0.71 + s * 0.42, 0.],
                    [s * 0.84, 0.10, s * 0.84],
                    body.kind(3),
                )
                .pitch(QUARTER);
                self.part(
                    Solid::Donut,
                    [0., 0.71 + s * 0.42, 0.],
                    [s * 0.54, 0.07, s * 0.54],
                    BRASS.part(2),
                )
                .pitch(QUARTER)
                .turn(1.0);
            }
            Shell => {
                // A head and shoulders in marble.
                plinth(self, 1.02, s * 0.66);
                let c = body.kind(19);
                self.part(Solid::Urn, [0., 1.09, 0.], [0.16, 0.14, 0.14], c);
                self.pad([0., 1.235, 0.], [s.min(0.36), 0.20, 0.19], c);
                self.tube([0., 1.36, 0.], [0.10, 0.13, 0.10], c);
                self.orb([0., 1.51, 0.015], [0.165, 0.24, 0.20], c);
                self.part(Solid::Wedge, [0., 1.50, 0.125], [0.034, 0.055, 0.03], c);
                for i in 0..18 {
                    let t = i as f32 * 2.4;
                    let v = 0.3 + 0.7 * i as f32 / 18.;
                    let r = (1. - v * v * 0.8).max(0.).sqrt() * 0.095;
                    self.orb(
                        [r * t.cos(), 1.51 + v * 0.115, r * t.sin() - 0.012],
                        [0.065, 0.05, 0.065],
                        c.shade(0.96),
                    );
                }
            }
            Column => {
                // A fluted column with a sundial, engraved hours and gnomon.
                let stone = body.kind(19);
                self.round([0., 0.05, 0.], [s * 0.86, 0.10, s * 0.86], stone);
                self.part(
                    Solid::Fluted,
                    [0., 0.51, 0.],
                    [s * 0.47, 0.84, s * 0.47],
                    stone,
                );
                for h in [0.14, 0.87] {
                    self.tube([0., h, 0.], [s * 0.58, 0.06, s * 0.58], stone);
                    self.ring([0., h, 0.], [s * 0.62, 0.028, s * 0.62], k.trim);
                }
                self.tube([0., 0.939, 0.], [s, 0.054, s], stone);
                self.tube([0., 0.973, 0.], [s * 0.89, 0.014, s * 0.89], k.trim);
                for i in 0..12 {
                    let a = PI * i as f32 / 6.;
                    self.block(
                        [s * 0.38 * a.sin(), 0.98, s * 0.38 * a.cos()],
                        [0.012, 0.006, 0.046],
                        INK,
                    )
                    .turn(-a);
                }
                self.part(
                    Solid::Wedge,
                    [0., 1.045, -0.04],
                    [0.114, 0.13, 0.011],
                    k.trim,
                )
                .turn(QUARTER);
            }
            Boat => {
                // A ship in a glass case.
                self.round([0., 0.38, 0.], [w, 0.05, s * 0.9], timber);
                self.feet(k, w * 0.5 - 0.05, s * 0.4, 0.36);
                self.orb([0., 0.52, 0.], [w * 0.72, 0.14, s * 0.24], body.kind(1));
                self.block(
                    [0., 0.56, 0.],
                    [w * 0.60, 0.02, s * 0.19],
                    timber.shade(1.2),
                );
                for (x, h) in [(-0.18, 0.42), (0.02, 0.52), (0.20, 0.38)] {
                    self.rod([x * w, 0.56, 0.], [x * w, 0.56 + h, 0.], 0.010, timber);
                    for i in 0..3 {
                        let v = 0.20 + 0.27 * i as f32;
                        self.pad(
                            [x * w + 0.012, 0.56 + h * v + 0.03, 0.],
                            [0.016, h * 0.23, s * (0.44 - 0.09 * i as f32)],
                            k.pale,
                        );
                    }
                }
                self.round([0., 0.76, 0.], [w - 0.03, 0.72, s * 0.88], GLASS);
            }
            Stack => {
                // Flat stones balanced by somebody patient.
                let mut y = 0.;
                for (i, (r, t)) in [
                    (0.98, 0.17),
                    (0.78, 0.14),
                    (0.86, 0.12),
                    (0.58, 0.15),
                    (0.44, 0.10),
                    (0.30, 0.11),
                    (0.17, 0.08),
                ]
                .into_iter()
                .enumerate()
                {
                    let lean = 0.07 * (k.chance(i as u32) - 0.5);
                    let c = body.kind(19).shade(0.80 + 0.34 * k.chance(i as u32 + 9));
                    let p = self.orb(
                        [
                            0.05 * s * (i as f32 * 2.3).sin(),
                            y + t * 0.5,
                            0.05 * s * (i as f32 * 1.7).cos(),
                        ],
                        [s * r, t * 1.12, s * r * 0.82],
                        c,
                    );
                    p.turn(i as f32 * 1.3).tilt(lean);
                    p.extra = 3.;
                    y += t * 0.93;
                }
            }
            Wader => {
                // A flamingo for the lawn.
                let c = body.kind(4);
                for a in [-1., 1.] {
                    self.rod(
                        [a * 0.05, 0., 0.],
                        [a * 0.04, 0.62, 0.],
                        0.014,
                        Paint(0x4b4b4e, 3),
                    );
                }
                self.orb([0., 0.70, -0.045], [0.20, 0.23, 0.36], c);
                let neck = [
                    vec3(0., 0.74, 0.08),
                    vec3(0., 0.83, 0.17),
                    vec3(0., 0.94, 0.165),
                    vec3(0., 1.05, 0.10),
                    vec3(0., 1.15, 0.11),
                    vec3(0., 1.18, 0.16),
                ];
                for p in neck.windows(2) {
                    let more = (p[1] - p[0]) * 0.3;
                    self.span(Solid::Limb, p[0] - more, p[1] + more, 0.055, 0.055, c);
                }
                self.orb([0., 1.175, 0.175], [0.075, 0.08, 0.11], c);
                self.span(
                    Solid::Cone,
                    [0., 1.16, 0.215],
                    [0., 1.10, 0.275],
                    0.035,
                    0.04,
                    BLACK,
                );
                self.orb([0., 0.74, -0.15], [0.17, 0.14, 0.20], c.shade(0.9));
            }
            Chimes => {
                // Wind chimes in a frame.
                for a in [-1., 1.] {
                    self.round(
                        [a * (s * 0.5 - 0.02), 0.72, 0.],
                        [0.045, 1.44, 0.07],
                        timber,
                    );
                }
                self.round([0., 1.44, 0.], [s + 0.06, 0.06, 0.10], timber);
                for i in 0..6 {
                    let x = (i as f32 - 2.5) * s * 0.13;
                    let long = 0.42 + 0.085 * i as f32;
                    self.rod([x, 1.40, 0.], [x, 1.32, 0.], 0.004, DARK);
                    self.tube(
                        [x, 1.32 - long * 0.5, 0.],
                        [0.032, long, 0.032],
                        body.kind(3),
                    );
                }
            }
            Critter => {
                // A seated hound, long ears framing a tilted muzzle.
                let bronze = Paint(0x92623e, 3).part(0);
                let high = bronze.shade(1.25);
                plinth(self, 0.09, 0.35);
                self.orb([0., 0.205, -0.048], [0.223, 0.245, 0.258], bronze);
                self.orb([0., 0.343, 0.011], [0.181, 0.37, 0.19], bronze)
                    .pitch(0.23);
                self.orb([0., 0.455, 0.048], [0.152, 0.245, 0.141], high)
                    .pitch(0.12);
                self.orb([0., 0.599, 0.063], [0.173, 0.184, 0.174], bronze);
                self.orb([0., 0.583, 0.157], [0.124, 0.093, 0.172], high)
                    .pitch(-0.08);
                self.orb([0., 0.604, 0.235], [0.071, 0.05, 0.033], INK);
                self.ring([0., 0.495, 0.052], [0.16, 0.034, 0.15], k.trim)
                    .pitch(0.19);
                for a in [-1., 1.] {
                    self.orb(
                        [a * 0.09, 0.555, 0.054],
                        [0.053, 0.19, 0.10],
                        bronze.shade(0.78),
                    )
                    .pitch(0.23);
                    self.orb([a * 0.046, 0.631, 0.137], [0.025, 0.026, 0.025], BLACK);
                    self.orb([a * 0.093, 0.191, -0.03], [0.102, 0.187, 0.225], bronze);
                    self.span(
                        Solid::Limb,
                        [a * 0.065, 0.368, 0.055],
                        [a * 0.058, 0.12, 0.10],
                        0.055,
                        0.058,
                        bronze,
                    );
                    self.orb([a * 0.058, 0.118, 0.135], [0.071, 0.057, 0.109], high);
                    self.orb([a * 0.107, 0.121, 0.075], [0.066, 0.062, 0.108], bronze);
                }
                self.span(
                    Solid::Limb,
                    [-0.01, 0.18, -0.131],
                    [-0.15, 0.125, -0.178],
                    0.06,
                    0.06,
                    bronze,
                );
                self.span(
                    Solid::Limb,
                    [-0.15, 0.125, -0.178],
                    [-0.195, 0.127, 0.012],
                    0.037,
                    0.038,
                    bronze,
                );
            }
            Bell => {
                // Garden gnome with an upturned cap and clay boots.
                let coat = body.kind(4);
                for a in [-1., 1.] {
                    self.orb([a * 0.081, 0.063, 0.039], [0.149, 0.125, 0.222], DARK);
                    self.orb(
                        [a * 0.081, 0.155, -0.02],
                        [0.143, 0.21, 0.15],
                        Paint(0x425e80, 4).part(1),
                    );
                    self.span(
                        Solid::Limb,
                        [a * 0.116, 0.354, 0.],
                        [a * 0.165, 0.233, 0.077],
                        0.102,
                        0.11,
                        coat,
                    );
                    self.orb(
                        [a * 0.16, 0.215, 0.085],
                        [0.093, 0.104, 0.108],
                        k.pale.kind(4),
                    );
                }
                self.orb([0., 0.274, 0.], [0.31, 0.30, 0.284], coat);
                self.tube([0., 0.262, 0.], [0.314, 0.05, 0.284], DARK);
                self.round([0., 0.259, 0.143], [0.08, 0.06, 0.02], BRASS);
                self.orb([0., 0.455, 0.012], [0.245, 0.23, 0.249], Paint(0xeaa578, 4));
                self.part(
                    Solid::Cone,
                    [0., 0.346, 0.107],
                    [0.216, 0.22, 0.158],
                    k.pale.kind(4),
                )
                .pitch(PI);
                for a in [-1., 1.] {
                    self.orb([a * 0.041, 0.457, 0.13], [0.019, 0.027, 0.019], INK);
                    self.orb(
                        [a * 0.048, 0.407, 0.148],
                        [0.124, 0.053, 0.061],
                        k.pale.kind(4),
                    )
                    .tilt(-a * 0.26);
                }
                self.orb([0., 0.429, 0.167], [0.09, 0.071, 0.076], Paint(0xe28a67, 4));
                let cap = Paint(0xcd3e29, 4).part(3);
                self.part(Solid::Cone, [0., 0.655, -0.027], [0.276, 0.365, 0.276], cap)
                    .pitch(-0.22);
                self.ring([0., 0.489, 0.], [0.268, 0.044, 0.268], cap);
            }
            _ => {
                // Carved heads, one on another.
                let c = body.kind(1);
                self.tube([0., 0.05, 0.], [s * 0.95, 0.10, s * 0.95], timber);
                for i in 0..4 {
                    let y = 0.276 + i as f32 * 0.36;
                    let tone = c.shade([1., 0.8, 1.12, 0.9][i]);
                    self.tube([0., y, 0.], [s * 0.72, 0.36, s * 0.72], tone);
                    for a in [-1., 1.] {
                        self.orb(
                            [a * s * 0.17, y + 0.06, s * 0.31],
                            [0.09, 0.075, 0.06],
                            k.pale.kind(0),
                        );
                        self.orb(
                            [a * s * 0.17, y + 0.06, s * 0.355],
                            [0.04, 0.045, 0.03],
                            INK,
                        );
                        if i % 2 == 0 {
                            self.part(
                                Solid::Wedge,
                                [a * s * 0.41, y + 0.05, 0.],
                                [0.24, 0.20, 0.05],
                                k.accent(i as u32).kind(1),
                            )
                            .tilt(-a * QUARTER);
                        }
                    }
                    self.part(
                        Solid::Wedge,
                        [0., y - 0.01, s * 0.39],
                        [0.10, 0.14, 0.09],
                        k.accent(i as u32 + 1).kind(1),
                    );
                    self.round([0., y - 0.11, s * 0.34], [s * 0.44, 0.05, 0.05], INK);
                    self.ring([0., y - 0.18, 0.], [s * 0.76, 0.03, s * 0.76], timber);
                }
            }
        }
    }
}
