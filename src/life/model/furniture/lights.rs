//! Lamps for tables, floors, walls and ceilings.
use super::*;
use Cut::*;

impl Kit {
    fn lit(&self) -> Paint {
        if self.on { BULB } else { Paint(0xd9d6cb, 4) }
    }
    /// A shade the light shines through.
    fn silk(&self) -> Paint {
        self.body.kind(if self.on { 7 } else { 2 })
    }
}
impl Model {
    /// A lampshade whose middle is at `at`.
    fn shade(&mut self, k: &Kit, style: Cut, at: [f32; 3], size: [f32; 3]) {
        let [x, y, z] = at;
        let [w, h, d] = size;
        let silk = k.silk();
        let trim = k.body.shade(0.72).kind(2);
        match style {
            Pleated => {
                self.part(Solid::Pleated, at, size, silk);
            }
            Empire => {
                self.part(Solid::Shade, at, size, silk);
                for (s, e) in [(-0.5, 1.0), (0.5, 0.62)] {
                    self.ring([x, y + s * h, z], [w * e * 0.99, 0.014, d * e * 0.99], trim);
                }
            }
            Drumbase | Column => {
                self.tube(at, [w * 0.92, h, d * 0.92], silk);
                for s in [-0.5, 0.5] {
                    self.ring([x, y + s * h, z], [w * 0.925, 0.012, d * 0.925], trim);
                }
            }
            Cone => {
                let c = k.body.kind(3);
                self.part(Solid::Shade, at, [w, h, d], c);
                self.tube([x, y - h * 0.47, z], [w * 0.9, 0.008, d * 0.9], k.lit());
                self.tube([x, y + h * 0.56, z], [w * 0.2, h * 0.2, d * 0.2], k.metal());
            }
            Dome => {
                self.part(Solid::Dome, at, [w, h, d], k.body.kind(4));
                self.tube([x, y - h * 0.49, z], [w * 0.92, 0.008, d * 0.92], k.lit());
                self.orb([x, y + h * 0.5, z], [0.03, 0.03, 0.03], k.metal());
            }
            Bell => {
                self.part(
                    Solid::Urn,
                    at,
                    [w, h, d],
                    k.body.kind(if k.on { 7 } else { 5 }),
                )
                .pitch(PI);
            }
            Globe => {
                self.orb(at, [w.min(h) * 1.05; 3], k.lit());
                self.tube(
                    [x, y - w.min(h) * 0.5, z],
                    [w * 0.3, 0.03, d * 0.3],
                    k.metal(),
                );
            }
            Paper => {
                // Ribs of split bamboo around rice paper.
                self.orb(at, size, silk);
                let n = 7;
                for i in 1..n {
                    let v = i as f32 / n as f32 * 2. - 1.;
                    let r = (1. - v * v).sqrt() * 1.004;
                    self.ring([x, y + v * h * 0.5, z], [w * r, 0.007, d * r], trim);
                }
            }
            Caned | Wire | Cage => {
                let weave = style == Caned;
                if weave {
                    let p = self.part(Solid::Shade, at, size, Paint(0xc99f68, 20).part(0));
                    p.extra = 23.;
                } else {
                    for i in 0..10 {
                        let t = TAU * i as f32 / 10.;
                        let (a, b) = (t.cos(), t.sin());
                        self.rod(
                            [x + a * w * 0.48, y - h * 0.5, z + b * d * 0.48],
                            [x + a * w * 0.28, y + h * 0.5, z + b * d * 0.28],
                            0.008,
                            k.trim,
                        );
                    }
                    for (v, r) in [(-0.5, 0.97), (0., 0.78), (0.5, 0.58)] {
                        self.ring([x, y + v * h, z], [w * r, 0.010, d * r], k.trim);
                    }
                }
                self.orb(
                    [x, y - if weave { h * 0.36 } else { 0. }, z],
                    [0.11, 0.13, 0.11],
                    k.lit(),
                );
            }
            _ => {
                self.part(Solid::Shade, at, size, silk);
            }
        }
        if !matches!(style, Globe | Paper | Caned | Wire | Cage | Cone | Dome) {
            self.tube([x, y - h * 0.46, z], [w * 0.72, 0.008, d * 0.72], k.lit());
        }
    }
    pub(super) fn lighting(&mut self, k: Kit) {
        use Form as F;
        let Kit {
            body,
            trim,
            timber,
            f,
            on,
            w,
            d,
            ..
        } = k;
        let shade = k.pick(
            &[
                Pleated, Empire, Drumbase, Cone, Dome, Bell, Globe, Paper, Caned, Wire, Cage,
            ],
            match k.s {
                Style::Loft => Cone,
                Style::Reed => Caned,
                Style::Arc => Globe,
                Style::Deluxe => Pleated,
                Style::Classic => Empire,
                _ => Drumbase,
            },
        );
        let light = k.lit();
        let metal = k.metal();
        match f {
            F::Lamp => {
                let base = k.pick(
                    &[
                        Gourd, Column, Banker, Arm, Stack, Tripod, Stick, Mushroom, Lantern, Ring,
                        Cubes, Critter, Turned, Shell,
                    ],
                    match k.s {
                        Style::Arc => Gourd,
                        Style::Classic => Turned,
                        Style::Loft => Arm,
                        _ => Stick,
                    },
                );
                let clay = body.kind(4);
                let (mut size, mut y) = ([0.29, 0.19, 0.29], 0.40);
                match base {
                    Banker => {
                        self.part(
                            Solid::Dome,
                            [0., 0.022, 0.],
                            [0.21, 0.044, 0.16],
                            BRASS.part(2),
                        );
                        self.tube([0., 0.17, -0.01], [0.022, 0.30, 0.022], BRASS.part(2));
                        self.part(
                            Solid::Dome,
                            [0., 0.35, 0.03],
                            [0.16, 0.34, 0.15],
                            body.kind(5),
                        )
                        .tilt(QUARTER)
                        .size = vec3(0.10, 0.30, 0.17);
                        self.tube([0., 0.325, 0.03], [0.04, 0.26, 0.04], light)
                            .tilt(QUARTER);
                        self.rod([0.05, 0.31, 0.05], [0.05, 0.22, 0.05], 0.004, BRASS);
                        self.orb([0.05, 0.215, 0.05], [0.014; 3], BRASS);
                        if on {
                            self.lamp([0., 0.29, 0.06], 0.70);
                        }
                        return;
                    }
                    Arm => {
                        self.tube([0., 0.016, 0.], [0.19, 0.032, 0.19], trim);
                        let (a, b, c) = ([0., 0.03, 0.], [-0.10, 0.27, -0.06], [0.07, 0.44, 0.03]);
                        self.rod(a, b, 0.016, trim);
                        self.rod(b, c, 0.016, trim);
                        for p in [a, b, c] {
                            self.orb(p, [0.034; 3], metal);
                        }
                        self.part(
                            Solid::Shade,
                            [0.10, 0.41, 0.05],
                            [0.18, 0.15, 0.18],
                            body.kind(3),
                        )
                        .tilt(0.35)
                        .pitch(-0.25);
                        self.orb([0.115, 0.355, 0.068], [0.075; 3], light);
                        if on {
                            self.lamp([0.12, 0.33, 0.08], 0.70);
                        }
                        return;
                    }
                    Mushroom => {
                        self.part(Solid::Cone, [0., 0.10, 0.], [0.18, 0.21, 0.18], clay);
                        self.tube([0., 0.15, 0.], [0.07, 0.20, 0.07], clay);
                        self.part(
                            Solid::Dome,
                            [0., 0.30, 0.],
                            [0.34, 0.16, 0.34],
                            if on { body.kind(7) } else { clay },
                        );
                        self.tube([0., 0.219, 0.], [0.30, 0.008, 0.30], light);
                        if on {
                            self.lamp([0., 0.25, 0.10], 0.72);
                        }
                        return;
                    }
                    Critter => {
                        // A night light in the shape of a rabbit.
                        let c = if on { body.kind(7) } else { clay };
                        self.orb([0., 0.10, 0.], [0.21, 0.20, 0.19], c);
                        self.orb([0., 0.235, 0.02], [0.17, 0.15, 0.15], c);
                        for a in [-1., 1.] {
                            self.orb([a * 0.04, 0.35, 0.01], [0.045, 0.15, 0.03], c)
                                .tilt(-a * 0.14);
                            self.orb([a * 0.035, 0.245, 0.09], [0.016, 0.02, 0.012], INK);
                        }
                        if on {
                            self.lamp([0., 0.2, 0.12], 0.5);
                        }
                        return;
                    }
                    Ring => {
                        self.tube([0., 0.016, 0.], [0.17, 0.032, 0.17], timber);
                        self.part(Solid::Loop, [0., 0.24, 0.], [0.38, 0.03, 0.38], light)
                            .pitch(QUARTER);
                        if on {
                            self.lamp([0., 0.24, 0.08], 0.72);
                        }
                        return;
                    }
                    Lantern | Cubes => {
                        for a in [-1., 1.] {
                            for b in [-1., 1.] {
                                self.block(
                                    [a * 0.075, 0.17, b * 0.075],
                                    [0.016, 0.34, 0.016],
                                    timber,
                                );
                            }
                        }
                        self.block([0., 0.175, 0.], [0.148, 0.29, 0.148], k.silk());
                        for y in [0.02, 0.33] {
                            self.round([0., y, 0.], [0.185, 0.022, 0.185], timber);
                        }
                        if on {
                            self.lamp([0., 0.2, 0.10], 0.68);
                        }
                        return;
                    }
                    Gourd => {
                        self.part(Solid::Gourd, [0., 0.145, 0.], [0.21, 0.29, 0.21], clay);
                        self.tube([0., 0.30, 0.], [0.03, 0.05, 0.03], metal);
                    }
                    Column => {
                        self.part(Solid::Fluted, [0., 0.15, 0.], [0.11, 0.25, 0.11], clay);
                        self.round([0., 0.015, 0.], [0.16, 0.03, 0.16], metal);
                        self.tube([0., 0.285, 0.], [0.12, 0.018, 0.12], metal);
                    }
                    Stack => {
                        for (i, r) in [0.18, 0.15, 0.12].into_iter().enumerate() {
                            let c = if i % 2 == 0 { clay } else { k.pale.kind(4) };
                            self.orb([0., 0.055 + i as f32 * 0.085, 0.], [r, 0.10, r], c);
                        }
                        size[0] = 0.26;
                        size[2] = 0.26;
                    }
                    Shell => {
                        self.part(Solid::Urn, [0., 0.15, 0.], [0.21, 0.30, 0.21], clay);
                    }
                    Tripod => {
                        for n in 0..3 {
                            let t = TAU * n as f32 / 3.;
                            self.rod(
                                [0.12 * t.cos(), 0., 0.12 * t.sin()],
                                [0., 0.31, 0.],
                                0.018,
                                timber,
                            );
                        }
                    }
                    Turned => {
                        self.part(Solid::Turned, [0., 0.16, 0.], [0.085, 0.28, 0.085], timber);
                        self.tube([0., 0.015, 0.], [0.16, 0.03, 0.16], timber);
                    }
                    _ => {
                        self.tube([0., 0.012, 0.], [0.17, 0.024, 0.17], trim);
                        self.tube([0., 0.17, 0.], [0.016, 0.31, 0.016], trim);
                    }
                }
                if shade == Globe {
                    size = [0.20; 3];
                    y = 0.40;
                }
                self.shade(&k, shade, [0., y, 0.], size);
                if on {
                    self.lamp([0., y - 0.10, 0.021], 0.736);
                }
            }
            F::FloorLamp => {
                let h = 1.50;
                match k.pick(
                    &[
                        Tripod, Arm, Column, Stack, Stick, Turned, Ring, Shelved, Lantern, Tent,
                    ],
                    Stick,
                ) {
                    Tripod => {
                        for n in 0..3 {
                            let t = TAU * n as f32 / 3. + 0.5;
                            self.span(
                                Solid::Peg,
                                [0.19 * t.cos(), 0., 0.19 * t.sin()],
                                [0., h - 0.16, 0.],
                                0.034,
                                0.034,
                                timber,
                            );
                        }
                        self.tube([0., h - 0.17, 0.], [0.075, 0.05, 0.075], metal);
                        self.ring([0., 0.55, 0.], [0.24, 0.014, 0.24], metal);
                        self.shade(&k, shade, [0., h - 0.01, 0.], [0.42, 0.27, 0.42]);
                    }
                    Arm => {
                        // A long arc over the end of a sofa.
                        let x = -w * 0.5 + 0.16;
                        self.tube([x, 0.025, 0.], [0.27, 0.05, 0.27], Paint(0xe9e5dc, 19));
                        let at = |t: f32| {
                            [
                                x + (w - 0.36) * (1. - (t * QUARTER * 1.12).cos()) * 0.92,
                                0.05 + 1.76 * (t * QUARTER * 1.12).sin(),
                                0.,
                            ]
                        };
                        for i in 0..9 {
                            self.rod(at(i as f32 / 9.), at((i as f32 + 1.) / 9.), 0.022, metal);
                        }
                        let e = at(1.);
                        self.rod(e, [e[0], e[1] - 0.10, 0.], 0.012, metal);
                        self.shade(
                            &k,
                            if shade == Globe { Globe } else { Dome },
                            [e[0], e[1] - 0.20, 0.],
                            [0.30, 0.22, 0.30],
                        );
                        if on {
                            self.lamp([e[0], e[1] - 0.32, 0.02], 1.14);
                        }
                        return;
                    }
                    Column | Lantern => {
                        self.round([0., 0.02, 0.], [w * 0.92, 0.04, d * 0.92], timber);
                        if k.has(Lantern) {
                            // A cane cage around a frosted cylinder.
                            self.tube([0., 0.595, 0.], [0.206, 1.08, 0.206], k.silk());
                            for i in 0..13 {
                                let t = TAU * i as f32 / 13.;
                                let a = vec3(0.156 * t.sin(), 0., 0.156 * t.cos());
                                let b =
                                    vec3(0.156 * (t + 0.52).sin(), 1.162, 0.156 * (t + 0.52).cos());
                                self.span(Solid::Drum, a, b, 0.012, 0.012, timber);
                            }
                            for i in 0..22 {
                                self.ring(
                                    [0., 0.052 + 0.052 * i as f32, 0.],
                                    [0.319, 0.012, 0.319],
                                    timber.shade(0.85),
                                );
                            }
                            self.part(Solid::Bow, [0., 1.235, 0.], [0.29, 0.12, 0.019], timber);
                        } else if k.has(Paper) {
                            for (i, r) in [0.32, 0.36, 0.33, 0.36, 0.30].into_iter().enumerate() {
                                self.shade(
                                    &k,
                                    Paper,
                                    [0., 0.19 + i as f32 * 0.265, 0.],
                                    [r, 0.275, r],
                                );
                            }
                        } else {
                            self.tube([0., 0.78, 0.], [0.31, 1.44, 0.31], k.silk());
                            for y in [0.06, 0.42, 0.78, 1.14, 1.50] {
                                self.ring([0., y, 0.], [0.32, 0.014, 0.32], trim);
                            }
                        }
                        if on {
                            self.lamp([0., 0.95, 0.18], 1.10);
                        }
                        return;
                    }
                    Stack if w < 0.5 => {
                        self.part(Solid::Dome, [0., 0.032, 0.], [0.32, 0.064, 0.32], trim);
                        self.tube([0., 0.762, 0.], [0.032, 1.41, 0.032], metal);
                        for (i, r) in [0.21, 0.256, 0.295].into_iter().enumerate() {
                            let y = 0.87 + 0.303 * i as f32;
                            self.orb([0., y, 0.], [r; 3], k.silk());
                            self.ring([0., y - r * 0.46, 0.], [r * 0.50, 0.022, r * 0.50], trim);
                        }
                    }
                    Stack => {
                        self.part(Solid::Dome, [0., 0.02, 0.], [0.28, 0.04, 0.28], trim);
                        self.tube([0., 0.78, 0.], [0.022, 1.52, 0.022], trim);
                        for i in 0..3 {
                            let t = i as f32 * 2.1 + 0.6;
                            let y = 0.92 + i as f32 * 0.29;
                            let (a, b) = (0.13 * t.cos(), 0.13 * t.sin());
                            self.rod([0., y, 0.], [a, y, b], 0.016, metal);
                            self.part(
                                Solid::Shade,
                                [a * 1.12, y - 0.03, b * 1.12],
                                [0.15, 0.16, 0.15],
                                finish([4, 10, 20][i]).kind(3),
                            );
                            self.orb([a * 1.12, y - 0.10, b * 1.12], [0.08, 0.07, 0.08], light);
                        }
                    }
                    Ring => {
                        self.tube([0., 0.02, 0.], [0.28, 0.04, 0.28], trim);
                        self.tube([0., 0.55, 0.], [0.018, 1.08, 0.018], metal);
                        self.ring([0., 1.32, 0.], [0.44, 0.03, 0.44], light)
                            .pitch(QUARTER);
                    }
                    Shelved => {
                        for a in [-1., 1.] {
                            for b in [-1., 1.] {
                                self.block(
                                    [a * 0.13, 0.62, b * 0.13],
                                    [0.022, 1.24, 0.022],
                                    timber,
                                );
                            }
                        }
                        for y in [0.16, 0.52, 0.88] {
                            self.round([0., y, 0.], [0.29, 0.02, 0.29], timber);
                        }
                        self.books([0., 0.17, 0.], 3, k.seed);
                        self.pot([0., 0.53, 0.], 0.13, 0.27, k.seed);
                        self.shade(&k, shade, [0., h - 0.10, 0.], [0.32, 0.38, 0.32]);
                    }
                    Turned => {
                        self.tube([0., 0.022, 0.], [0.29, 0.044, 0.29], timber);
                        self.part(Solid::Bobbin, [0., 0.38, 0.], [0.06, 0.70, 0.06], timber);
                        self.part(Solid::Turned, [0., 1.03, 0.], [0.06, 0.62, 0.06], timber);
                        self.shade(&k, shade, [0., h - 0.03, 0.], [0.44, 0.30, 0.44]);
                    }
                    _ => {
                        self.part(Solid::Dome, [0., 0.018, 0.], [0.29, 0.036, 0.29], trim);
                        self.tube([0., h * 0.47, 0.], [0.02, h * 0.92, 0.02], trim);
                        if shade == Cone {
                            // A reading head on a swan neck.
                            self.rod([0., h - 0.09, 0.], [0., h + 0.02, 0.06], 0.016, trim);
                            self.part(
                                Solid::Shade,
                                [0., h - 0.02, 0.13],
                                [0.20, 0.19, 0.20],
                                body.kind(3),
                            )
                            .pitch(-0.45);
                            self.orb([0., h - 0.09, 0.165], [0.09; 3], light);
                        } else {
                            self.shade(&k, shade, [0., h - 0.02, 0.], [0.41, 0.29, 0.41]);
                        }
                    }
                }
                if on {
                    self.lamp([0., h - 0.12, 0.04], 1.14);
                }
            }
            F::Pendant => {
                let y = 2.14;
                self.part(Solid::Dome, [0., 2.79, 0.], [0.15, 0.045, 0.15], trim)
                    .pitch(PI);
                match k.pick(&[Crowned, Sputnik, Stack, Arm, Ring, Boat, Tripod], A) {
                    Crowned => {
                        // Candles on curling arms, hung with drops.
                        self.tube([0., 2.62, 0.], [0.02, 0.36, 0.02], metal);
                        self.part(Solid::Urn, [0., 2.33, 0.], [0.12, 0.32, 0.12], metal);
                        self.orb([0., 2.12, 0.], [0.07, 0.09, 0.07], GLASS);
                        let r = w * 0.40;
                        for i in 0..8 {
                            let t = TAU * i as f32 / 8.;
                            let (a, b) = (t.cos(), t.sin());
                            let bend = [a * r * 0.6, 2.13, b * r * 0.6];
                            self.rod([0., 2.28, 0.], bend, 0.016, metal);
                            self.rod(bend, [a * r, 2.24, b * r], 0.016, metal);
                            self.tube([a * r, 2.25, b * r], [0.075, 0.012, 0.075], metal);
                            self.tube([a * r, 2.30, b * r], [0.022, 0.09, 0.022], CHINA);
                            self.orb([a * r, 2.37, b * r], [0.035, 0.065, 0.035], light);
                            for (s, h) in [(1., 2.19), (0.62, 2.07)] {
                                self.orb([a * r * s, h, b * r * s], [0.022, 0.045, 0.022], GLASS);
                            }
                        }
                    }
                    Sputnik => {
                        self.tube([0., 2.59, 0.], [0.018, 0.42, 0.018], metal);
                        self.orb([0., 2.34, 0.], [0.12; 3], metal);
                        for i in 0..14 {
                            let v = 1. - 2. * (i as f32 + 0.5) / 14.;
                            let t = i as f32 * 2.4;
                            let r = (1. - v * v).sqrt();
                            let way =
                                vec3(r * t.cos() * w * 0.42, v * 0.32, r * t.sin() * d * 0.42);
                            let tip = vec3(0., 2.34, 0.) + way;
                            self.span(Solid::Drum, [0., 2.34, 0.], tip, 0.011, 0.011, metal);
                            self.orb(tip.to_array(), [0.085; 3], light);
                        }
                    }
                    Stack => {
                        for i in 0..5 {
                            let t = i as f32 * 2.4;
                            let r = w.min(d) * 0.30 * if i == 0 { 0. } else { 1. };
                            let (a, b) = (r * t.cos() * w / d.max(w) * 1.2, r * t.sin());
                            let h = 2.32 - 0.09 * i as f32;
                            self.rod([a, h + 0.09, b], [a, 2.775, b], 0.007, DARK);
                            self.shade(&k, Globe, [a, h, b], [0.19; 3]);
                        }
                        self.round([0., 2.775, 0.], [w * 0.62, 0.03, d * 0.62], metal);
                    }
                    Ring => {
                        for (i, r) in [0.92, 0.62].into_iter().enumerate() {
                            let h = 2.18 + i as f32 * 0.20;
                            self.ring([0., h, 0.], [w * r, 0.045, d * r], light);
                            self.ring(
                                [0., h + 0.028, 0.],
                                [w * r + 0.004, 0.014, d * r + 0.004],
                                metal,
                            );
                            for j in 0..3 {
                                let t = TAU * j as f32 / 3. + i as f32;
                                self.rod(
                                    [t.cos() * w * r * 0.48, h, t.sin() * d * r * 0.48],
                                    [0., 2.77, 0.],
                                    0.005,
                                    metal,
                                );
                            }
                        }
                    }
                    Boat => {
                        // A bar over a long table.
                        for a in [-1., 1.] {
                            self.rod(
                                [a * w * 0.32, 2.2, 0.],
                                [a * w * 0.10, 2.77, 0.],
                                0.007,
                                DARK,
                            );
                        }
                        self.round([0., 2.19, 0.], [w * 0.94, 0.045, 0.06], timber);
                        let n = (w / 0.34).round() as i32;
                        for i in 0..n {
                            let at = (i as f32 + 0.5 - n as f32 * 0.5) * w * 0.94 / n as f32;
                            self.tube([at, 2.14, 0.], [0.03, 0.06, 0.03], metal);
                            self.orb([at, 2.08, 0.], [0.10, 0.11, 0.10], light);
                        }
                    }
                    Arm => {
                        self.tube([0., 2.60, 0.], [0.02, 0.40, 0.02], metal);
                        for i in 0..5 {
                            let t = TAU * i as f32 / 5.;
                            let (a, b) = (t.cos() * w * 0.34, t.sin() * d * 0.34);
                            self.rod([0., 2.42, 0.], [a, 2.36, b], 0.014, metal);
                            self.shade(&k, shade, [a, 2.24, b], [0.20, 0.17, 0.20]);
                        }
                    }
                    _ => {
                        let r = (w * 0.86).min(0.80);
                        let h = match shade {
                            Globe => r,
                            Paper => r * 0.82,
                            Dome | Cone => r * 0.55,
                            _ => r * 0.62,
                        };
                        self.rod([0., y + h * 0.45, 0.], [0., 2.775, 0.], 0.009, DARK);
                        self.shade(&k, shade, [0., y + 0.02, 0.], [r, h, r]);
                    }
                }
                if on {
                    self.lamp([0., 1.95, 0.], 1.593);
                }
            }
            F::Sconce => {
                let (y, back) = (1.83, -0.165);
                match k.pick(
                    &[Crowned, Arm, Ring, Column, Shell, Lantern],
                    if k.classic { Crowned } else { Column },
                ) {
                    Crowned => {
                        self.part(Solid::Orb, [0., y - 0.02, back], [0.10, 0.20, 0.03], metal);
                        for a in [-1., 1.] {
                            self.rod(
                                [0., y - 0.05, back],
                                [a * 0.09, y - 0.07, back + 0.10],
                                0.014,
                                metal,
                            );
                            self.rod(
                                [a * 0.09, y - 0.07, back + 0.10],
                                [a * 0.10, y + 0.01, back + 0.10],
                                0.014,
                                metal,
                            );
                            self.shade(
                                &k,
                                if shade == Globe { Globe } else { Empire },
                                [a * 0.10, y + 0.09, back + 0.10],
                                [0.13, 0.11, 0.13],
                            );
                        }
                    }
                    Arm => {
                        self.tube([0., y, back], [0.11, 0.025, 0.11], metal)
                            .pitch(QUARTER);
                        self.rod([0., y, back], [0., y + 0.09, back + 0.17], 0.016, metal);
                        self.part(
                            Solid::Shade,
                            [0., y + 0.05, back + 0.20],
                            [0.20, 0.15, 0.20],
                            body.kind(3),
                        )
                        .pitch(-0.3);
                        self.orb([0., y - 0.01, back + 0.215], [0.08; 3], light);
                    }
                    Ring => {
                        self.tube([0., y, back], [0.30, 0.02, 0.30], timber)
                            .pitch(QUARTER);
                        self.ring([0., y, back + 0.03], [0.33, 0.035, 0.33], light)
                            .pitch(QUARTER);
                    }
                    Shell => {
                        // Light thrown up the wall from a scalloped bowl.
                        for i in 0..7 {
                            let t = PI * (i as f32 + 0.5) / 7.;
                            self.span(
                                Solid::Limb,
                                [0., y - 0.09, back + 0.02],
                                [-0.16 * t.cos(), y - 0.05 + 0.15 * t.sin(), back + 0.07],
                                0.06,
                                0.035,
                                body.kind(if on { 7 } else { 4 }),
                            );
                        }
                        self.orb([0., y - 0.09, back + 0.03], [0.06, 0.05, 0.05], metal);
                    }
                    Lantern => {
                        self.block([0., y, back], [0.10, 0.22, 0.02], trim);
                        self.rod(
                            [0., y + 0.10, back],
                            [0., y + 0.16, back + 0.12],
                            0.016,
                            trim,
                        );
                        self.part(
                            Solid::Pleated,
                            [0., y + 0.12, back + 0.13],
                            [0.21, 0.07, 0.21],
                            trim,
                        );
                        self.tube([0., y, back + 0.13], [0.13, 0.19, 0.13], light);
                        self.tube([0., y - 0.10, back + 0.13], [0.16, 0.02, 0.16], trim);
                    }
                    _ => {
                        self.block([0., y, back], [0.07, 0.30, 0.022], metal);
                        self.tube(
                            [0., y, back + 0.07],
                            [0.10, 0.27, 0.10],
                            if on { body.kind(7) } else { light },
                        );
                        for s in [-1., 1.] {
                            self.tube(
                                [0., y + s * 0.14, back + 0.07],
                                [0.106, 0.016, 0.106],
                                metal,
                            );
                        }
                    }
                }
                if on {
                    self.lamp([0., y, 0.05], 0.987);
                }
            }
            F::Lantern => {
                let tall = k.has(Tall);
                let h = if tall { 1.62 } else { 0.30 };
                if tall {
                    // A post beside the path.
                    self.tube([0., 0.05, 0.], [0.24, 0.10, 0.24], trim);
                    self.part(Solid::Turned, [0., 0.75, 0.], [0.09, 1.34, 0.09], trim);
                    self.tube([0., 1.43, 0.], [0.20, 0.03, 0.20], trim);
                } else {
                    self.round([0., 0.025, 0.], [0.24, 0.05, 0.24], trim);
                }
                match k.pick(&[Stone, Round, Paper], Cage) {
                    Stone => {
                        let c = Paint(0xaaa69b, 19).part(0);
                        self.part(Solid::Urn, [0., 0.18, 0.], [0.24, 0.34, 0.24], c)
                            .extra = 2.;
                        self.round([0., 0.45, 0.], [0.25, 0.20, 0.25], c).extra = 2.;
                        self.block([0., 0.45, 0.], [0.13, 0.13, 0.27], light);
                        self.block([0., 0.45, 0.], [0.27, 0.13, 0.13], light);
                        self.part(Solid::Pleated, [0., 0.61, 0.], [0.44, 0.14, 0.44], c)
                            .extra = 2.;
                        self.orb([0., 0.71, 0.], [0.08, 0.09, 0.08], c).extra = 2.;
                    }
                    Round | Paper => {
                        self.shade(&k, Paper, [0., h, 0.], [0.34, 0.36, 0.34]);
                    }
                    _ => {
                        for a in [-1., 1.] {
                            for b in [-1., 1.] {
                                self.block([a * 0.085, h, b * 0.085], [0.014, 0.34, 0.014], trim);
                            }
                        }
                        self.block([0., h, 0.], [0.158, 0.32, 0.158], GLASS);
                        self.tube([0., h - 0.08, 0.], [0.05, 0.16, 0.05], CHINA);
                        self.orb([0., h + 0.03, 0.], [0.045, 0.08, 0.045], light);
                        self.part(
                            Solid::Pleated,
                            [0., h + 0.215, 0.],
                            [0.27, 0.10, 0.27],
                            trim,
                        );
                        self.part(Solid::Loop, [0., h + 0.29, 0.], [0.10, 0.014, 0.10], trim)
                            .pitch(QUARTER);
                    }
                }
                if on {
                    self.lamp([0., h, 0.103], 0.987);
                }
            }
            F::Neon => {
                let glow = |c: u32| {
                    if on {
                        Paint(c, 7).part(0)
                    } else {
                        Paint(c, 4).shade(0.7).part(0)
                    }
                };
                let y = 1.58;
                self.round([0., y, -0.165], [w, 0.60, 0.024], Paint(0x2b2d33, 5));
                let c = body.color();
                let own = Paint::from_rgb((c * 255.).to_array().map(|v| v as u8), 0).0;
                match k.letter().unwrap_or(0) % 8 {
                    1 => {
                        // A heart.
                        for a in [-1., 1.] {
                            self.ring([a * 0.085, y + 0.07, -0.13], [0.19, 0.026, 0.19], glow(own))
                                .pitch(QUARTER);
                            self.rod(
                                [a * 0.17, y + 0.03, -0.13],
                                [0., y - 0.19, -0.13],
                                0.026,
                                glow(own),
                            );
                        }
                    }
                    2 => {
                        // Lightning.
                        let p = [[0.09, 0.23], [-0.08, 0.02], [0.06, 0.02], [-0.07, -0.23]];
                        for q in p.windows(2) {
                            self.rod(
                                [q[0][0], y + q[0][1], -0.13],
                                [q[1][0], y + q[1][1], -0.13],
                                0.03,
                                glow(0xffd75e),
                            );
                        }
                    }
                    3 => {
                        // A cactus.
                        self.rod(
                            [0., y - 0.22, -0.13],
                            [0., y + 0.20, -0.13],
                            0.03,
                            glow(0x6fe08a),
                        );
                        for (a, h) in [(-1., 0.02), (1., -0.05)] {
                            self.rod(
                                [0., y + h, -0.13],
                                [a * 0.12, y + h, -0.13],
                                0.026,
                                glow(0x6fe08a),
                            );
                            self.rod(
                                [a * 0.12, y + h, -0.13],
                                [a * 0.12, y + h + 0.13, -0.13],
                                0.026,
                                glow(0x6fe08a),
                            );
                        }
                        self.rod(
                            [-0.14, y - 0.23, -0.13],
                            [0.14, y - 0.23, -0.13],
                            0.026,
                            glow(own),
                        );
                    }
                    4 => {
                        // A new moon with one star.
                        let at = |t: f32| [-0.025 + 0.18 * t.cos(), y + 0.18 * t.sin(), -0.13];
                        for i in 0..14 {
                            let t = |i: i32| 0.95 + (TAU - 1.90) * i as f32 / 14.;
                            self.rod(at(t(i)), at(t(i + 1)), 0.026, glow(own));
                        }
                        // The inner edge runs from horn to horn.
                        let horn = glam::vec2(0.18 * 0.95f32.cos() - 0.025, 0.18 * 0.95f32.sin());
                        for i in 0..10 {
                            let p = |i: i32| {
                                let v = i as f32 / 10. * 2. - 1.;
                                [horn.x - 0.155 * (1. - v * v), y + horn.y * v, -0.13]
                            };
                            self.rod(p(i), p(i + 1), 0.022, glow(own));
                        }
                        for i in 0..4 {
                            let t = PI * i as f32 / 4.;
                            let r = if i % 2 == 0 { 0.055 } else { 0.030 };
                            let (a, b) = (r * t.cos(), r * t.sin());
                            self.rod(
                                [0.125 - a, y - b, -0.13],
                                [0.125 + a, y + b, -0.13],
                                0.014,
                                glow(0xffd75e),
                            );
                        }
                    }
                    5 => {
                        // Cocktail glass, liquid line, pick and cherry.
                        for (a, b, tint) in [
                            ([-0.185, 0.125], [0.185, 0.125], 0xffe6a5),
                            ([-0.185, 0.125], [0., -0.05], 0xb5f3fd),
                            ([0.185, 0.125], [0., -0.05], 0xb5f3fd),
                            ([0., -0.05], [0., -0.208], 0xb5f3fd),
                            ([-0.114, -0.21], [0.114, -0.21], 0xb5f3fd),
                            ([-0.126, 0.074], [0.126, 0.074], 0xff5580),
                            ([0.035, 0.02], [0.17, 0.24], 0xffe6a5),
                        ] {
                            self.rod(
                                [a[0], y + a[1], -0.13],
                                [b[0], y + b[1], -0.13],
                                0.017,
                                glow(tint),
                            );
                        }
                        self.ring(
                            [0.141, y + 0.192, -0.119],
                            [0.086, 0.021, 0.086],
                            glow(0xfb4277),
                        )
                        .pitch(QUARTER);
                    }
                    6 => {
                        // A star with its trail.
                        for i in 0..5 {
                            let at = |i: i32| {
                                let t = TAU * i as f32 / 5.;
                                [0.14 + 0.15 * t.sin(), y + 0.05 + 0.15 * t.cos(), -0.13]
                            };
                            self.rod(at(i), at(i + 2), 0.02, glow(0xffd75e));
                        }
                        for i in 0..3 {
                            let h = y - 0.02 - i as f32 * 0.07;
                            self.rod(
                                [-0.34 + i as f32 * 0.05, h, -0.13],
                                [-0.03 - i as f32 * 0.02, h + 0.06, -0.13],
                                0.02,
                                glow(own),
                            );
                        }
                    }
                    7 => {
                        // A cup with steam.
                        for (a, b) in [
                            ([-0.13, 0.03], [0.13, 0.03]),
                            ([-0.13, 0.03], [-0.09, -0.18]),
                            ([0.13, 0.03], [0.09, -0.18]),
                            ([-0.09, -0.18], [0.09, -0.18]),
                        ] {
                            self.rod(
                                [a[0] - 0.035, y + a[1], -0.13],
                                [b[0] - 0.035, y + b[1], -0.13],
                                0.024,
                                glow(own),
                            );
                        }
                        self.ring([0.12, y - 0.06, -0.13], [0.12, 0.022, 0.12], glow(own))
                            .pitch(QUARTER);
                        for a in [-0.10, 0.01] {
                            self.rod(
                                [a, y + 0.08, -0.13],
                                [a + 0.02, y + 0.15, -0.13],
                                0.02,
                                glow(0xffffff),
                            );
                            self.rod(
                                [a + 0.02, y + 0.15, -0.13],
                                [a, y + 0.22, -0.13],
                                0.02,
                                glow(0xffffff),
                            );
                        }
                    }
                    _ => {
                        // The sun going down behind bars.
                        self.ring([0., y + 0.02, -0.13], [0.46, 0.028, 0.46], glow(own))
                            .pitch(QUARTER);
                        for i in 0..4 {
                            let long = 0.40 - i as f32 * 0.085;
                            self.rod(
                                [-long, y - 0.03 - i as f32 * 0.055, -0.115],
                                [long, y - 0.03 - i as f32 * 0.055, -0.115],
                                0.02,
                                glow(0xffb35e),
                            );
                        }
                    }
                }
                if on {
                    self.lamp([0., 1.596, 0.088], 0.696);
                }
            }
            _ => {
                // Candles.
                let wax = body.kind(4);
                let mut flames = vec![];
                match k.pick(&[Crowned, Stick, Stack, Glass, Round], A) {
                    Crowned => {
                        self.tube([0., 0.02, 0.], [0.16, 0.04, 0.16], metal);
                        self.part(Solid::Bobbin, [0., 0.16, 0.], [0.035, 0.26, 0.035], metal);
                        for a in [-1., 0., 1.] {
                            if a != 0. {
                                self.part(
                                    Solid::Bow,
                                    [a * 0.075, 0.22, 0.],
                                    [0.15, 0.07, 0.014],
                                    metal,
                                )
                                .tilt(PI);
                            }
                            let y = if a == 0. { 0.30 } else { 0.265 };
                            self.tube([a * 0.15, y, 0.], [0.045, 0.02, 0.045], metal);
                            self.tube([a * 0.15, y + 0.08, 0.], [0.022, 0.15, 0.022], wax);
                            flames.push([a * 0.15, y + 0.18, 0.]);
                        }
                    }
                    Stick => {
                        for (x, z, h) in
                            [(-0.07, 0.02, 0.24), (0.07, 0.05, 0.17), (0.02, -0.07, 0.31)]
                        {
                            self.tube([x, 0.01, z], [0.09, 0.02, 0.09], metal);
                            self.part(
                                Solid::Turned,
                                [x, h * 0.35, z],
                                [0.03, h * 0.66, 0.03],
                                metal,
                            );
                            self.tube([x, h * 0.84, z], [0.02, h * 0.36, 0.02], wax);
                            flames.push([x, h * 1.02 + 0.03, z]);
                        }
                    }
                    Glass => {
                        self.tube([0., 0.09, 0.], [0.13, 0.18, 0.13], GLASS);
                        self.tube([0., 0.05, 0.], [0.115, 0.09, 0.115], wax);
                        flames.push([0., 0.13, 0.]);
                    }
                    Round => {
                        self.part(Solid::Basin, [0., 0.05, 0.], [0.30, 0.10, 0.30], k.timber);
                        for i in 0..5 {
                            let t = TAU * i as f32 / 5.;
                            let (x, z) = (0.08 * t.cos(), 0.08 * t.sin());
                            self.orb([x, 0.09, z], [0.075, 0.07, 0.075], wax);
                            flames.push([x, 0.155, z]);
                        }
                    }
                    _ => {
                        self.tube([0., 0.012, 0.], [0.27, 0.022, 0.21], k.timber);
                        for (x, z, r, h) in [
                            (-0.05, 0.02, 0.085, 0.19),
                            (0.05, 0.035, 0.07, 0.12),
                            (0.03, -0.045, 0.06, 0.15),
                        ] {
                            self.tube([x, 0.022 + h * 0.5, z], [r, h, r], wax);
                            self.orb(
                                [x, 0.022 + h, z],
                                [r * 0.96, 0.012, r * 0.96],
                                wax.shade(0.94),
                            );
                            flames.push([x, h + 0.06, z]);
                        }
                    }
                }
                for p in flames {
                    self.tube([p[0], p[1] - 0.026, p[2]], [0.005, 0.03, 0.005], DARK);
                    if on {
                        self.part(Solid::Gourd, p, [0.022, 0.055, 0.022], BULB);
                    }
                }
                if on {
                    self.lamp([0., 0.281, 0.], 0.40);
                }
            }
        }
    }
}
