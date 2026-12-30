//! Everything which grows, and what it grows in.
use super::*;
use Cut::*;

pub(super) const SOIL: Paint = Paint(0x46332a, 2);

impl Model {
    /// A pot whose rim is at `h`.
    fn planter(&mut self, k: &Kit, r: f32, h: f32) {
        let c = k.body.kind(4);
        match k.pick(
            &[
                Caned, Stone, Hairpin, Gourd, Shell, Tapered, Knit, Fluting, Metal, Bare,
            ],
            [Bare, Tapered, Fluting][k.seed as usize % 3],
        ) {
            Caned => {
                self.part(
                    Solid::Basin,
                    [0., h * 0.5, 0.],
                    [r, h, r],
                    Paint(k.body.0, 20),
                )
                .extra = 23.;
            }
            Stone => {
                self.part(
                    Solid::Urn,
                    [0., h * 0.5, 0.],
                    [r * 1.04, h, r * 1.04],
                    k.body.kind(19),
                )
                .extra = 2.;
            }
            Shell => {
                self.part(Solid::Urn, [0., h * 0.5, 0.], [r * 1.04, h, r * 1.04], c);
            }
            Hairpin | Tapered => {
                // Held off the floor in a stand.
                for i in 0..4 {
                    let t = TAU * (i as f32 + 0.5) / 4.;
                    let (a, b) = (t.cos() * r * 0.54, t.sin() * r * 0.54);
                    self.rod([a, 0., b], [a, h * 0.72, b], 0.022, k.timber);
                }
                self.rod(
                    [-r * 0.38, h * 0.30, -r * 0.38],
                    [r * 0.38, h * 0.30, r * 0.38],
                    0.018,
                    k.timber,
                );
                self.rod(
                    [r * 0.38, h * 0.30, -r * 0.38],
                    [-r * 0.38, h * 0.30, r * 0.38],
                    0.018,
                    k.timber,
                );
                self.part(
                    Solid::Basin,
                    [0., h * 0.65, 0.],
                    [r * 0.98, h * 0.70, r * 0.98],
                    c,
                );
            }
            Fluting => {
                self.part(Solid::Fluted, [0., h * 0.5, 0.], [r, h, r], c);
                self.ring([0., h - 0.01, 0.], [r * 1.01, 0.03, r * 1.01], c);
            }
            Metal => {
                self.tube([0., h * 0.5, 0.], [r, h, r], k.body.kind(3));
                self.ring([0., h - 0.012, 0.], [r * 1.02, 0.02, r * 1.02], BRASS);
            }
            Knit => {
                self.part(
                    Solid::Donut,
                    [0., h * 0.5, 0.],
                    [r * 1.05, h, r * 1.05],
                    k.cloth,
                );
            }
            _ => {
                self.part(Solid::Basin, [0., h * 0.5, 0.], [r, h, r], c);
                self.tube([0., 0.012, 0.], [r * 0.86, 0.024, r * 0.86], c.shade(0.85));
            }
        }
        self.tube([0., h - 0.035, 0.], [r * 0.86, 0.02, r * 0.86], SOIL);
    }
    /// One leaf from its stem at `at`, growing the way of `t` and up by `lift`.
    fn leaf(&mut self, kind: Solid, at: Vec3, t: f32, lift: f32, size: [f32; 3], c: Paint) {
        let turn = yaw(QUARTER - t) * Quat::from_rotation_x(-lift);
        let p = self.part(
            kind,
            at + turn * vec3(0., 0.42 * size[1] * 0., size[2] * 0.5),
            size,
            c,
        );
        p.rot = turn;
    }
    fn blossom(&mut self, at: Vec3, r: f32, way: Vec3, c: Paint) {
        let p = self.part(Solid::Bloom, at, [r, r * 0.8, r], c);
        p.rot = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
    }
    /// A crown of leaves in clumps round the end of its branches.
    fn crown(&mut self, at: Vec3, size: Vec3, n: usize, c: Paint, tufts: Solid) {
        for i in 0..n {
            let v = 1. - 2. * (i as f32 + 0.5) / n as f32;
            let t = i as f32 * 2.399_96;
            let r = (1. - v * v).sqrt();
            let p = at + vec3(r * t.cos(), v, r * t.sin()) * size * 0.30;
            let s = 0.52 + 0.10 * (i as f32 * 1.7).sin();
            self.part(
                tufts,
                p,
                size * s,
                c.shade(0.86 + 0.13 * (v + 1.) + 0.05 * (t * 0.7).sin()),
            )
            .turn(t);
        }
    }

    pub(super) fn plant(&mut self, k: Kit, growth: u8) {
        let Kit {
            w,
            d,
            timber,
            body,
            trim,
            f,
            ..
        } = k;
        match f {
            Form::Planter | Form::Greenhouse => return self.beds(&k, growth),
            Form::Flower => return self.flowers(&k),
            Form::Tree => return self.tree(&k),
            _ => {}
        }
        let r = w.min(d);
        let kind = k.pick(
            &[
                Palm, Fern, Fig, Snake, Cactus, Trailing, Bonsai, Orchid, Monstera, Bamboo, Aloe,
                Lily, Topiary, Rubber,
            ],
            Trailing,
        );
        let big = r > 0.7;
        let (pot, h) = if big { (0.42, 0.36) } else { (0.30, 0.26) };
        self.planter(&k, pot, h);
        let top = vec3(0., h - 0.03, 0.);
        let green = |i: usize| LEAF.shade(0.88 + 0.06 * (i % 6) as f32);
        match kind {
            Palm => {
                let n = if big { 13 } else { 8 };
                let long = if big { 0.80 } else { 0.42 };
                for i in 0..n {
                    let t = i as f32 * 2.4;
                    let lift = 0.35 + 0.95 * (i as f32 / n as f32);
                    let base = vec3(0.03 * t.cos(), 0., 0.03 * t.sin());
                    let up = 0.35 + 0.75 * i as f32 / n as f32;
                    let knee = top + base + vec3(0.05 * t.cos(), up * long, 0.05 * t.sin());
                    self.span(Solid::Drum, top + base, knee, 0.013, 0.013, LEAF);
                    let reach = (r * 0.425 + 0.008).min(long);
                    self.leaf(
                        Solid::Frond,
                        knee,
                        t,
                        lift * 0.45,
                        [0.34 * long / 0.8, 0.30, reach],
                        Paint(0x4f8a4a, 0).shade(0.9 + 0.02 * i as f32),
                    );
                }
            }
            Fern => {
                for i in 0..17 {
                    let t = i as f32 * 2.4;
                    let lift = 0.25 + 0.055 * i as f32;
                    self.leaf(
                        Solid::Frond,
                        top + vec3(0., 0.02, 0.),
                        t,
                        lift,
                        [0.13, 0.20, r * 0.52],
                        Paint(0x5c9a48, 0).shade(0.85 + 0.02 * i as f32),
                    );
                }
            }
            Fig | Rubber => {
                let tall = if big { 1.62 } else { 1.30 };
                let c = if kind == Fig {
                    Paint(0x3f7440, 0)
                } else {
                    Paint(0x37503a, 4)
                };
                self.rod(top.to_array(), [0.02, tall * 0.92, 0.], 0.030, WALNUT);
                for i in 0..22 {
                    let t = i as f32 * 2.4;
                    let y = h + 0.16 + (tall - h - 0.22) * i as f32 / 21.;
                    let s = 0.30 - 0.004 * i as f32;
                    self.leaf(
                        Solid::Broad,
                        vec3(0., y, 0.),
                        t,
                        0.35 + 0.02 * i as f32,
                        [s * 0.66, 0.13, s.min(r * 0.52)],
                        c.shade(0.88 + 0.015 * i as f32),
                    );
                }
            }
            Monstera | Lily => {
                let n = if big { 15 } else { 11 };
                let long = if big { 0.62 } else { 0.38 };
                for i in 0..n {
                    let t = i as f32 * 2.4;
                    let y = 0.20 + (long * 1.25) * i as f32 / n as f32;
                    let out = r * 0.24 * (1. - 0.5 * i as f32 / n as f32);
                    let tip = top + vec3(out * t.cos(), y, out * t.sin());
                    self.span(Solid::Drum, top, tip, 0.012, 0.012, LEAF);
                    let s = long * if kind == Monstera { 0.46 } else { 0.42 };
                    self.leaf(
                        Solid::Broad,
                        tip,
                        t,
                        0.05 + 0.03 * i as f32,
                        [
                            s * if kind == Monstera { 1.0 } else { 0.5 },
                            0.10,
                            s.min(r * 0.32),
                        ],
                        green(i),
                    );
                }
                if kind == Lily {
                    for i in 0..4 {
                        let t = i as f32 * 1.7;
                        let at = top + vec3(0.07 * t.cos(), 0.56 + 0.04 * i as f32, 0.07 * t.sin());
                        self.span(Solid::Drum, top, at, 0.009, 0.009, LEAF);
                        self.leaf(Solid::Broad, at, t, 1.1, [0.09, 0.06, 0.13], WHITE);
                        self.span(
                            Solid::Limb,
                            at,
                            at + vec3(0.02 * t.cos(), 0.07, 0.02 * t.sin()),
                            0.016,
                            0.016,
                            finish(25),
                        );
                    }
                }
            }
            Snake | Aloe => {
                let c = if kind == Snake {
                    Paint(0x5d8550, 0)
                } else {
                    Paint(0x7ea789, 0)
                };
                let tall = if kind == Snake { 0.72 } else { 0.34 };
                for i in 0..3 {
                    let t = i as f32 * 2.1;
                    self.part(
                        Solid::Blades,
                        top + vec3(0.03 * t.cos(), tall * 0.48, 0.03 * t.sin()),
                        [0.42, tall, 0.42],
                        c.shade(0.85 + 0.12 * i as f32),
                    )
                    .turn(t);
                }
            }
            Cactus => {
                let c = Paint(0x5b8c5a, 0);
                self.part(
                    Solid::Fluted,
                    top + vec3(0., 0.29, 0.),
                    [0.15, 0.62, 0.15],
                    c,
                );
                self.part(Solid::Dome, top + vec3(0., 0.63, 0.), [0.15, 0.09, 0.15], c);
                for (a, y, up) in [(-1., 0.26, 0.24), (1., 0.36, 0.18)] {
                    self.span(
                        Solid::Limb,
                        top + vec3(a * 0.05, y, 0.),
                        top + vec3(a * 0.15, y + 0.01, 0.),
                        0.075,
                        0.075,
                        c,
                    );
                    self.part(
                        Solid::Fluted,
                        top + vec3(a * 0.15, y + up * 0.5, 0.),
                        [0.075, up, 0.075],
                        c,
                    );
                    self.part(
                        Solid::Dome,
                        top + vec3(a * 0.15, y + up + 0.02, 0.),
                        [0.075, 0.045, 0.075],
                        c,
                    );
                }
                self.blossom(
                    top + vec3(0.02, 0.70, 0.02),
                    0.10,
                    vec3(0.2, 1., 0.3),
                    finish(20),
                );
            }
            Bonsai => {
                let path = [
                    vec3(0., h - 0.03, 0.),
                    vec3(0.06, 0.36, 0.02),
                    vec3(-0.02, 0.48, 0.),
                    vec3(0.09, 0.62, -0.01),
                ];
                for (i, p) in path.windows(2).enumerate() {
                    let r = 0.05 - 0.012 * i as f32;
                    self.span(Solid::Limb, p[0], p[1], r, r, WALNUT);
                }
                for (at, s) in [
                    (vec3(0.11, 0.66, 0.), 0.24),
                    (vec3(-0.12, 0.52, 0.03), 0.22),
                    (vec3(0.02, 0.76, -0.02), 0.19),
                    (vec3(0.17, 0.48, -0.03), 0.17),
                ] {
                    self.span(Solid::Drum, vec3(0.03, 0.48, 0.), at, 0.014, 0.014, WALNUT);
                    self.part(Solid::Tuft, at, [s, s * 0.52, s], green(2));
                    self.part(
                        Solid::Tuft,
                        at + vec3(0., 0.02, 0.),
                        [s * 0.8, s * 0.46, s * 0.8],
                        green(4),
                    )
                    .turn(1.);
                }
            }
            Orchid => {
                for i in 0..5 {
                    self.leaf(
                        Solid::Broad,
                        top,
                        i as f32 * 2.4,
                        0.3,
                        [0.085, 0.07, 0.22],
                        green(i),
                    );
                }
                for (s, lean) in [(1., 0.12), (-1., 0.07)] {
                    let mut last = top;
                    for i in 1..=8 {
                        let t = i as f32 / 8.;
                        let next =
                            top + vec3(s * lean * 1.4 * t * t, 0.62 * (t * 1.5).sin(), lean * t);
                        self.span(Solid::Drum, last, next, 0.008, 0.008, LEAF);
                        if i > 3 {
                            self.blossom(
                                next + vec3(0.015 * s, 0., 0.03),
                                0.10,
                                vec3(0.3 * s, 0.1, 1.),
                                k.accent(6).kind(0).shade(1.3),
                            );
                        }
                        last = next;
                    }
                }
            }
            Bamboo => {
                for i in 0..7 {
                    let t = i as f32 * 2.4;
                    let (x, z) = (0.10 * t.cos(), 0.08 * t.sin());
                    let tall = 1.25 + 0.38 * k.chance(i);
                    self.rod(
                        [x, h - 0.03, z],
                        [x * 1.3, tall, z * 1.3],
                        0.026,
                        Paint(0x8fa650, 0),
                    );
                    for j in 1..7 {
                        let y = h + (tall - h) * j as f32 / 7.;
                        self.ring(
                            [x * 1.15, y, z * 1.15],
                            [0.034, 0.010, 0.034],
                            Paint(0x6e8140, 0),
                        );
                    }
                    for j in 0..3 {
                        let y = tall * (0.62 + 0.17 * j as f32);
                        self.part(
                            Solid::Tuft,
                            [x * 1.3, y, z * 1.3],
                            [0.27, 0.25, 0.27],
                            Paint(0x79a24d, 0).shade(0.9 + 0.1 * j as f32),
                        )
                        .turn(t + j as f32);
                    }
                }
            }
            Topiary => {
                self.rod(top.to_array(), [0., 1.22, 0.], 0.035, WALNUT);
                for (y, s) in [(0.62, 0.42), (0.97, 0.34), (1.26, 0.25)] {
                    self.orb(
                        [0., y, 0.],
                        [s * 0.82, s * 0.80, s * 0.82],
                        LEAF.shade(0.62),
                    );
                    for i in 0..3 {
                        self.part(
                            Solid::Tuft,
                            [0., y, 0.],
                            [s * 1.06, s * 1.02, s * 1.06],
                            green(i + 1),
                        )
                        .turn(i as f32);
                    }
                }
            }
            _ => {
                // Vines spilling over the rim.
                for i in 0..4 {
                    self.part(
                        Solid::Tuft,
                        top + vec3(0., 0.09, 0.),
                        [0.32, 0.24, 0.32],
                        green(i),
                    )
                    .turn(i as f32);
                }
                for i in 0..7 {
                    let t = i as f32 * 0.9;
                    let long = (0.10 + 0.12 * k.chance(i)).min((h - 0.05) / 2.4);
                    let (a, b) = (t.cos(), t.sin());
                    let mut last = vec3(a * pot * 0.42, h + 0.03, b * pot * 0.42);
                    for j in 1..=3 {
                        let next = vec3(
                            a * (pot * 0.52 + 0.01 * j as f32),
                            h - long * (j as f32 - 0.6),
                            b * (pot * 0.52 + 0.01 * j as f32),
                        );
                        self.span(Solid::Drum, last, next, 0.007, 0.007, LEAF);
                        self.leaf(
                            Solid::Broad,
                            next,
                            t + 0.5,
                            -0.5,
                            [0.075, 0.04, 0.085],
                            green(j),
                        );
                        self.leaf(
                            Solid::Broad,
                            (last + next) * 0.5,
                            t - 0.7,
                            -0.4,
                            [0.07, 0.04, 0.08],
                            green(j + 2),
                        );
                        last = next;
                    }
                }
            }
        }
        let _ = (timber, body, trim);
    }

    fn tree(&mut self, k: &Kit) {
        let Kit { w, d, .. } = *k;
        let kind = k.pick(
            &[Maple, Citrus, Olive, Cherry, Birch, Palm, Topiary, Willow],
            Olive,
        );
        let potted = w < 1.0;
        let (base, tall) = if potted {
            self.planter(k, 0.46, 0.38);
            (0.35, 1.62)
        } else {
            self.part(
                Solid::Dome,
                [0., 0.02, 0.],
                [w * 0.46, 0.05, d * 0.46],
                SOIL,
            );
            for i in 0..9 {
                let t = TAU * i as f32 / 9.;
                self.orb(
                    [w * 0.23 * t.cos(), 0.03, d * 0.23 * t.sin()],
                    [0.15, 0.09, 0.12],
                    k.body.kind(19),
                )
                .turn(t)
                .extra = 2.;
            }
            (0.02, 2.35)
        };
        let bark = match kind {
            Birch => Paint(0xe6e1d6, 0),
            Cherry => Paint(0x5b3a34, 1),
            _ => Paint(0x74573f, 1),
        };
        if kind == Palm {
            let mut last = vec3(0., base, 0.);
            for i in 1..=9 {
                let t = i as f32 / 9.;
                let next = vec3(0.12 * (t * 1.6).sin(), base + (tall - base - 0.35) * t, 0.);
                self.span(
                    Solid::Shade,
                    last,
                    next,
                    0.17 - 0.05 * t,
                    0.17 - 0.05 * t,
                    bark.shade(0.9 + 0.15 * (i % 2) as f32),
                );
                last = next;
            }
            for i in 0..14 {
                let t = i as f32 * 2.4;
                self.leaf(
                    Solid::Frond,
                    last,
                    t,
                    0.1 + 0.055 * i as f32,
                    [0.40, 0.38, w * (0.405 + 0.025 * t.sin())],
                    Paint(0x4f8a4a, 0).shade(0.88 + 0.015 * i as f32),
                );
            }
            for i in 0..4 {
                let t = i as f32 * 1.6;
                self.orb(
                    [last.x + 0.09 * t.cos(), last.y - 0.06, 0.09 * t.sin()],
                    [0.12, 0.13, 0.12],
                    WALNUT,
                );
            }
            return;
        }
        let r = if potted { 0.055 } else { 0.11 };
        let fork = base + (tall - base) * 0.42;
        self.span(
            Solid::Shade,
            [0., base, 0.],
            [0.03, fork, 0.],
            r * 1.35,
            r * 1.35,
            bark,
        );
        if kind == Birch {
            for i in 0..9 {
                let t = i as f32 * 2.4;
                self.block(
                    [
                        0.02 + r * 0.5 * t.cos(),
                        base + 0.1 + i as f32 * 0.09,
                        r * 0.5 * t.sin(),
                    ],
                    [0.05, 0.012, 0.05],
                    DARK,
                )
                .turn(-t);
            }
        }
        let leaf = match kind {
            Maple => Paint(0xb8492f, 0),
            Citrus => Paint(0x4f8a3e, 0),
            Cherry => Paint(0xf0b7c4, 0),
            Birch => Paint(0x8fae4a, 0),
            Willow => Paint(0x86a85a, 0),
            Topiary => Paint(0x3f7440, 0),
            _ => Paint(0x8a9f74, 0),
        };
        let span = vec3(w, tall - fork, d);
        let n = 6;
        for i in 0..n {
            let t = i as f32 * 2.4;
            let out = if i == 0 { 0. } else { 0.23 };
            let at = vec3(
                span.x * out * t.cos(),
                fork + span.y * (0.36 + 0.36 * i as f32 / n as f32),
                span.z * out * t.sin(),
            );
            self.span(
                Solid::Limb,
                [0.03, fork - 0.05, 0.],
                at,
                r * 0.5,
                r * 0.5,
                bark,
            );
            let s = vec3(span.x * 0.52, span.y * 0.50, span.z * 0.52);
            self.crown(at, s, 7, leaf.shade(0.94 + 0.03 * i as f32), Solid::Tuft);
            if kind == Citrus {
                for j in 0..3 {
                    let u = t + j as f32 * 2.1;
                    self.orb(
                        [
                            at.x + s.x * 0.40 * u.cos(),
                            at.y - 0.05 + 0.07 * j as f32,
                            at.z + s.z * 0.40 * u.sin(),
                        ],
                        [0.075, 0.085, 0.075],
                        Paint(0xffc82a, 4),
                    );
                }
            }
        }
        if kind == Willow {
            for i in 0..18 {
                let t = i as f32 * 2.4;
                let q = 0.32 + 0.10 * k.chance(i);
                let (x, z) = (w * q * t.cos(), d * q * t.sin());
                self.part(
                    Solid::Tuft,
                    [x, tall * 0.48, z],
                    [0.18, tall * 0.55, 0.18],
                    leaf.shade(0.9 + 0.1 * k.chance(i + 9)),
                );
            }
        }
        if matches!(kind, Cherry | Maple) {
            for i in 0..14 {
                let (x, z) = (
                    (k.chance(i) - 0.5) * w * 0.8,
                    (k.chance(i + 40) - 0.5) * d * 0.8,
                );
                self.orb([x, 0.012, z], [0.05, 0.008, 0.035], leaf)
                    .turn(i as f32);
            }
        }
    }

    fn flowers(&mut self, k: &Kit) {
        let Kit { w, d, body, .. } = *k;
        let colours: &[u8] = match k.letter().unwrap_or(k.seed as usize) % 6 {
            0 => &[25, 19, 4],
            1 => &[24, 23, 16],
            2 => &[27, 20, 22],
            3 => &[22, 19, 21],
            4 => &[4, 27, 25],
            _ => &[28, 24, 19],
        };
        let kind = k.pick(
            &[Rose, Lavender, Tulip, Sunflower, Hedge, Daisy, Lily, Fern],
            Daisy,
        );
        let (urn, base) = if k.has(Stone) || k.has(Shell) || k.has(Tall) {
            // Raised in an urn.
            let r = w.min(d).min(0.62);
            self.round([0., 0.045, 0.], [r * 0.72, 0.09, r * 0.72], body.kind(19))
                .extra = 2.;
            self.part(
                Solid::Urn,
                [0., 0.36, 0.],
                [r * 0.95, 0.56, r * 0.95],
                body.kind(19),
            )
            .extra = 2.;
            (Some(r * 0.62), 0.60)
        } else {
            (None, 0.05)
        };
        let (fw, fd) = urn.map_or((w - 0.12, d - 0.12), |r| (r, r));
        if urn.is_none() {
            self.part(
                Solid::Bevel,
                [0., 0.02, 0.],
                [w - 0.04, 0.05, d - 0.04],
                SOIL,
            );
            if !k.has(Framed) && !k.has(Round) {
                // A low edge to finish an unframed bed. Only stone and
                // timber take the chosen dye; leaves keep their colour.
                for s in [-1., 1.] {
                    self.round(
                        [0., 0.041, s * (d * 0.5 - 0.025)],
                        [w - 0.048, 0.077, 0.046],
                        body.kind(19),
                    )
                    .extra = 2.;
                    self.round(
                        [s * (w * 0.5 - 0.025), 0.041, 0.],
                        [0.047, 0.077, d],
                        body.kind(19),
                    )
                    .extra = 2.;
                }
            }
            if k.has(Framed) || k.has(Round) {
                let n = (2. * (w + d) / 0.17) as i32;
                for i in 0..n {
                    // Stones or bricks all round.
                    let t = i as f32 / n as f32 * 2. * (w + d);
                    let (x, z, turn) = if t < w {
                        (t - w * 0.5, d * 0.5, 0.)
                    } else if t < w + d {
                        (w * 0.5, w + d * 0.5 - t, QUARTER)
                    } else if t < 2. * w + d {
                        (1.5 * w + d - t, -d * 0.5, 0.)
                    } else {
                        (-w * 0.5, t - 2. * w - 1.5 * d, QUARTER)
                    };
                    self.round(
                        [x * 0.97, 0.05, z * 0.97],
                        [0.155, 0.10, 0.08],
                        body.kind(1).shade(0.85 + 0.2 * k.chance(i as u32)),
                    )
                    .turn(turn);
                }
            }
        }
        if kind == Hedge {
            let tall = 0.86;
            self.round(
                [0., tall * 0.5, 0.],
                [w - 0.12, tall - 0.1, d - 0.14],
                LEAF.shade(0.55),
            );
            let n = (w / 0.24).round() as i32;
            for i in 0..n {
                for j in 0..4 {
                    for b in [-1., 1.] {
                        let at = [
                            (i as f32 + 0.5 - n as f32 * 0.5) * (w - 0.08) / n as f32,
                            0.14 + j as f32 * 0.21,
                            b * d * 0.16,
                        ];
                        self.part(
                            Solid::Tuft,
                            at,
                            [0.36, 0.34, d * 0.72],
                            LEAF.shade(0.86 + 0.07 * j as f32),
                        )
                        .turn((i * 3 + j) as f32);
                    }
                }
            }
            return;
        }
        let gap = match kind {
            Rose | Sunflower => 0.24,
            _ => 0.165,
        };
        let (cols, rows) = (
            (fw / gap).round().max(1.) as i32,
            (fd / gap).round().max(1.) as i32,
        );
        for i in 0..cols {
            for j in 0..rows {
                let n = (i * 7 + j * 13) as u32;
                let x = (i as f32 + 0.5 - cols as f32 * 0.5) * fw / cols as f32
                    + 0.07 * (k.chance(n) - 0.5);
                let z = (j as f32 + 0.5 - rows as f32 * 0.5) * fd / rows as f32
                    + 0.07 * (k.chance(n + 7) - 0.5);
                let c = finish(colours[(n % 3) as usize]).kind(0);
                let green = LEAF.shade(0.88 + 0.25 * k.chance(n + 2));
                let foot = vec3(x, base, z);
                match kind {
                    Lavender => {
                        self.part(
                            Solid::Blades,
                            foot + Vec3::Y * 0.13,
                            [0.24, 0.28, 0.24],
                            Paint(0x7f9a7a, 0),
                        )
                        .turn(n as f32);
                        for s in 0..4 {
                            let t = s as f32 * 1.7 + n as f32;
                            let tip = foot
                                + vec3(
                                    0.07 * t.cos(),
                                    0.36 + 0.05 * k.chance(n + s),
                                    0.07 * t.sin(),
                                );
                            self.span(Solid::Drum, foot, tip, 0.005, 0.005, green);
                            self.span(
                                Solid::Bobbin,
                                tip - Vec3::Y * 0.05,
                                tip + Vec3::Y * 0.07,
                                0.026,
                                0.026,
                                Paint(0x8a74bd, 0),
                            );
                        }
                    }
                    Rose => {
                        for s in 0..2 {
                            self.part(
                                Solid::Tuft,
                                foot + Vec3::Y * (0.18 + 0.14 * s as f32),
                                [0.34, 0.32, 0.34],
                                green,
                            )
                            .turn(n as f32 + s as f32);
                        }
                        for s in 0..4 {
                            let t = s as f32 * 1.6 + n as f32;
                            let way = vec3(t.cos(), 0.9, t.sin());
                            self.blossom(foot + Vec3::Y * 0.30 + way * 0.13, 0.115, way, c);
                            self.orb(
                                (foot + Vec3::Y * 0.30 + way * 0.135).to_array(),
                                [0.05; 3],
                                c.shade(0.85),
                            );
                        }
                    }
                    Sunflower => {
                        let tall = 1.0 + 0.35 * k.chance(n);
                        let head = foot + vec3(0., tall, 0.03);
                        self.span(Solid::Drum, foot, head, 0.022, 0.022, green);
                        for s in 0..4 {
                            self.leaf(
                                Solid::Broad,
                                foot + Vec3::Y * tall * (0.25 + 0.16 * s as f32),
                                s as f32 * 2.4,
                                0.2,
                                [0.13, 0.07, 0.19],
                                green,
                            );
                        }
                        for s in 0..2 {
                            self.blossom(
                                head + vec3(0., 0., 0.02),
                                0.27,
                                vec3(0.1, 0.25, 1.),
                                finish(25).kind(0).shade(1. - 0.06 * s as f32),
                            );
                        }
                        self.tube(
                            [head.x, head.y + 0.01, head.z + 0.05],
                            [0.11, 0.035, 0.11],
                            WALNUT,
                        )
                        .pitch(QUARTER - 0.2);
                    }
                    Fern => {
                        for s in 0..6 {
                            self.leaf(
                                Solid::Frond,
                                foot,
                                s as f32 * 1.1 + n as f32,
                                0.7,
                                [0.085, 0.11, 0.19],
                                green,
                            );
                        }
                    }
                    _ => {
                        self.part(
                            Solid::Blades,
                            foot + Vec3::Y * 0.11,
                            [0.20, 0.23, 0.20],
                            green,
                        )
                        .turn(n as f32);
                        for s in 0..if kind == Tulip { 2 } else { 3 } {
                            let t = s as f32 * 2.1 + n as f32;
                            let tall = 0.27 + 0.14 * k.chance(n + s * 3);
                            let tip = foot + vec3(0.05 * t.cos(), tall, 0.05 * t.sin());
                            self.span(Solid::Drum, foot, tip, 0.006, 0.006, green);
                            if kind == Tulip {
                                self.part(
                                    Solid::Bloom,
                                    tip + Vec3::Y * 0.02,
                                    [0.06, 0.085, 0.06],
                                    c,
                                );
                                self.orb(
                                    (tip + Vec3::Y * 0.012).to_array(),
                                    [0.045, 0.06, 0.045],
                                    c,
                                );
                            } else {
                                let way = vec3(0.3 * t.cos(), 1., 0.3 * t.sin() + 0.3);
                                self.blossom(tip, if kind == Lily { 0.15 } else { 0.105 }, way, c);
                                self.orb(
                                    (tip + way.normalize() * 0.02).to_array(),
                                    [0.026; 3],
                                    finish(25),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    fn beds(&mut self, k: &Kit, growth: u8) {
        let Kit {
            w,
            d,
            body,
            trim,
            f,
            timber,
            ..
        } = *k;
        let nursery = f == Form::Greenhouse;
        let edge = body.kind(1);
        let h = if k.has(Tall) { 0.72 } else { 0.35 };
        let sides = |m: &mut Self, w: f32, d: f32, h: f32, at: f32| {
            // Boards pinned to posts, with soil inside.
            let n = (h / 0.12).round().max(1.) as i32;
            for i in 0..n {
                let y = (i as f32 + 0.5) * h / n as f32;
                for a in [-1., 1.] {
                    m.round(
                        [at, y, a * (d * 0.5 - 0.014)],
                        [w, h / n as f32 - 0.004, 0.026],
                        edge.shade(0.93 + 0.05 * (i % 3) as f32),
                    );
                    m.round(
                        [at + a * (w * 0.5 - 0.014), y, 0.],
                        [0.026, h / n as f32 - 0.004, d],
                        edge.shade(0.97),
                    );
                }
            }
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    m.round(
                        [
                            at + a * (w * 0.5 - 0.03),
                            h * 0.5 + 0.01,
                            b * (d * 0.5 - 0.03),
                        ],
                        [0.06, h + 0.02, 0.06],
                        timber,
                    );
                }
            }
            m.block([at, h - 0.05, 0.], [w - 0.05, 0.05, d - 0.05], SOIL);
        };
        if nursery {
            // Timber below, glazing bars above.
            let (x, z) = (w * 0.5 - 0.03, d * 0.5 - 0.03);
            let (eave, ridge) = (1.62, 2.12);
            for a in [-1., 1.] {
                for i in 0..5 {
                    let v = (i as f32 / 4. - 0.5) * 2.;
                    self.block([a * x, eave * 0.5, v * z], [0.035, eave, 0.035], trim);
                    self.beam([a * x, eave, v * z], [0., ridge, v * z], 0.03, trim);
                    if i % 4 == 0 {
                        self.block(
                            [a * x * 0.5, eave * 0.5 + 0.12, v * z],
                            [0.03, eave + 0.24, 0.03],
                            trim,
                        );
                    }
                }
                for y in [0.55, 1.08, eave] {
                    self.block([a * x, y, 0.], [0.03, 0.03, 2. * z], trim);
                    if a < 0. {
                        self.block([0., y, a * z], [2. * x, 0.03, 0.03], trim);
                    }
                }
                self.block([a * x, 0.27, 0.], [0.05, 0.54, 2. * z], edge);
                self.block([a * x, 1.09, 0.], [0.008, 1.04, 2. * z], GLASS);
                let run = vec3(x, eave - ridge, 0.);
                self.block(
                    [a * x * 0.5, (eave + ridge) * 0.5, 0.],
                    [run.length(), 0.008, 2. * z],
                    GLASS,
                )
                .tilt(-a * (ridge - eave).atan2(x));
            }
            self.block([0., 0.27, -z], [2. * x, 0.54, 0.05], edge);
            self.block([0., 1.09, -z], [2. * x, 1.04, 0.008], GLASS);
            self.block([0., eave, z], [2. * x, 0.03, 0.03], trim);
            self.round([0., ridge + 0.01, 0.], [0.07, 0.05, 2. * z + 0.06], trim);
            for a in [-1., 1.] {
                sides(self, 0.55, d - 0.18, 0.62, a * (x - 0.33));
            }
            self.crops(k, growth, 0.55, d - 0.24, 0.60, -(x - 0.33));
            self.crops(k, growth, 0.55, d - 0.24, 0.60, x - 0.33);
            return;
        }
        if k.has(Tall) {
            self.feet(k, w * 0.5 - 0.05, d * 0.5 - 0.05, 0.42);
            let from = self.parts.len();
            sides(self, w, d, 0.30, 0.);
            self.transform(from, Vec3::ZERO, Quat::IDENTITY, vec3(0., 0.42, 0.));
        } else if k.has(Metal) {
            self.round([0., h * 0.5, 0.], [w, h, d], body.kind(3));
            for i in 0..(w / 0.09) as i32 {
                for b in [-1., 1.] {
                    self.tube(
                        [-w * 0.5 + 0.05 + i as f32 * 0.09, h * 0.5, b * d * 0.5],
                        [0.035, h, 0.02],
                        body.kind(3),
                    );
                }
            }
            self.block([0., h + 0.002, 0.], [w - 0.05, 0.02, d - 0.05], SOIL);
        } else {
            sides(self, w, d, h, 0.);
        }
        self.crops(
            k,
            growth,
            w - 0.12,
            d - 0.12,
            if k.has(Tall) { 0.70 } else { h - 0.02 },
            0.,
        );
        if k.has(Ladder) && growth > 0 {
            // Something to climb.
            for i in 0..4 {
                let x = (i as f32 / 3. - 0.5) * (w - 0.12);
                self.rod(
                    [x, h, -d * 0.5 + 0.05],
                    [x, 1.55, -d * 0.5 + 0.05],
                    0.018,
                    timber,
                );
            }
            for i in 0..5 {
                self.rod(
                    [-w * 0.5 + 0.05, h + 0.2 + i as f32 * 0.23, -d * 0.5 + 0.05],
                    [w * 0.5 - 0.05, h + 0.2 + i as f32 * 0.23, -d * 0.5 + 0.05],
                    0.014,
                    timber,
                );
            }
            for i in 0..(growth / 9) as u32 {
                let at = [
                    (k.chance(i) - 0.5) * (w - 0.2),
                    h + 0.15 + 0.10 * i as f32,
                    -d * 0.5 + 0.09,
                ];
                self.part(
                    Solid::Tuft,
                    at,
                    [0.30, 0.26, 0.17],
                    LEAF.shade(0.9 + 0.2 * k.chance(i + 3)),
                );
            }
        }
    }
    /// Rows of vegetables, each in its season.
    fn crops(&mut self, k: &Kit, growth: u8, w: f32, d: f32, y: f32, at: f32) {
        if growth == 0 {
            return;
        }
        let g = growth as f32 / 100.;
        let (cols, rows) = (
            (w / 0.27).round().max(1.) as i32,
            (d / 0.27).round().max(1.) as i32,
        );
        for i in 0..cols {
            for j in 0..rows {
                let n = (i * 11 + j * 3) as u32;
                let x = at + (i as f32 + 0.5 - cols as f32 * 0.5) * w / cols as f32;
                let z = (j as f32 + 0.5 - rows as f32 * 0.5) * d / rows as f32;
                let s = (0.10 + 0.19 * g) * (0.9 + 0.2 * k.chance(n));
                let c = LEAF.shade(0.9 + 0.3 * k.chance(n + 5));
                // One kind to a column of the bed.
                match (i as u32 + k.seed) % 5 {
                    0 => {
                        self.part(
                            Solid::Bloom,
                            [x, y + s * 0.42, z],
                            [s * 1.1, s * 0.9, s * 1.1],
                            Paint(0x8fbf56, 0),
                        );
                        self.part(
                            Solid::Bloom,
                            [x, y + s * 0.5, z],
                            [s * 0.7, s * 0.8, s * 0.7],
                            Paint(0xb3d372, 0),
                        )
                        .turn(1.);
                    }
                    1 => {
                        let tall = 0.12 + 0.50 * g;
                        self.rod([x, y, z], [x, y + tall, z], 0.012, k.timber);
                        for v in 0..3 {
                            self.part(
                                Solid::Tuft,
                                [x, y + tall * (0.3 + 0.28 * v as f32), z],
                                [s * 0.9, tall * 0.42, s * 0.9],
                                c,
                            )
                            .turn(v as f32);
                        }
                        if growth >= 70 {
                            for v in 0..4 {
                                let t = v as f32 * 1.8 + n as f32;
                                self.orb(
                                    [
                                        x + 0.09 * t.cos(),
                                        y + tall * (0.3 + 0.14 * v as f32),
                                        z + 0.09 * t.sin(),
                                    ],
                                    [0.062; 3],
                                    if growth > 88 {
                                        Paint(0xd8402c, 4)
                                    } else {
                                        Paint(0xc9b13e, 4)
                                    },
                                );
                            }
                        }
                    }
                    2 => {
                        self.part(
                            Solid::Blades,
                            [x, y + s * 0.8, z],
                            [s * 1.0, s * 1.6, s * 1.0],
                            c,
                        );
                        if growth >= 80 {
                            self.orb([x, y + 0.008, z], [0.055, 0.05, 0.055], Paint(0xe57f2c, 0));
                        }
                    }
                    3 => {
                        self.part(
                            Solid::Tuft,
                            [x, y + s * 0.45, z],
                            [s * 1.2, s * 0.9, s * 1.2],
                            c,
                        );
                        if growth >= 80 {
                            self.orb(
                                [x + 0.05, y + 0.06, z + 0.05],
                                [0.17, 0.12, 0.17],
                                Paint(0xe0812b, 4),
                            );
                        }
                    }
                    _ => {
                        self.part(
                            Solid::Bloom,
                            [x, y + s * 0.35, z],
                            [s * 1.2, s * 0.8, s * 1.2],
                            Paint(0x5f8f78, 0),
                        );
                        self.orb(
                            [x, y + s * 0.42, z],
                            [s * 0.62, s * 0.56, s * 0.62],
                            Paint(0x9fc08a, 0),
                        );
                    }
                }
            }
        }
    }
}
