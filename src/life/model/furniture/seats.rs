//! Everything to sit on.
use super::*;
use Cut::*;

impl Model {
    pub(super) fn sofa(&mut self, k: Kit) {
        let Kit {
            w,
            d,
            cloth,
            timber,
            s,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let single = k.f == Form::Armchair;
        let arm = k.pick(
            &[Track, Rolled, Sloped, Paddle, Slats, Plush, Armless, Barrel],
            match s {
                Style::Classic | Style::Deluxe => Rolled,
                Style::Loft => Slats,
                Style::Reed | Style::Oak => Paddle,
                Style::Arc if single => Barrel,
                Style::Arc | Style::Studio => Plush,
                Style::Simple => Track,
            },
        );
        let back = k.pick(
            &[
                Loose, Tight, Tufted, Channel, Camel, Caned, Spindle, Ladder, Oval, Shell,
            ],
            match s {
                Style::Classic => Tufted,
                Style::Arc => Channel,
                Style::Deluxe => Camel,
                _ => Loose,
            },
        );
        let open = matches!(arm, Paddle | Slats);
        let thick = match arm {
            Plush => 0.2,
            Rolled => 0.15,
            Barrel => 0.12,
            Armless => 0.0,
            Paddle | Slats => 0.075,
            _ => 0.13,
        };
        let seat = w - 2. * thick;
        let n = if k.has(Mono) || single {
            1
        } else {
            (seat / 0.62).round().clamp(1., 4.) as i32
        };
        let bay = seat / n as f32;
        let low = k.pick(&[Skirted, Plinth, Bun], A) != A || matches!(arm, Plush);
        let foot = if low { 0.07 } else { 0.15 };
        if k.has(Swivel) {
            self.tube([0., 0.02, 0.], [w * 0.62, 0.04, w * 0.62], k.metal());
            self.tube([0., 0.09, 0.], [0.09, 0.13, 0.09], k.metal());
        } else if k.has(Rocker) {
            for a in [-1., 1.] {
                // Two runners bent to a long curve.
                for i in 0..6 {
                    let at = |i: f32| {
                        let t = (i / 6. - 0.5) * 1.1;
                        [a * (x - 0.09), 0.02 + 0.75 * (1. - t.cos()), 0.80 * t.sin()]
                    };
                    self.beam(at(i as f32), at(i as f32 + 1.), 0.038, timber);
                }
                for b in [-1., 1.] {
                    self.rod(
                        [a * (x - 0.09), 0.05, b * 0.25],
                        [a * (x - 0.09), 0.2, b * 0.25],
                        0.036,
                        timber,
                    );
                }
            }
        } else if arm == Barrel {
            let from = self.parts.len();
            self.feet(&k, x * 0.60, z * 0.62, foot + 0.01);
            self.transform(from, Vec3::ZERO, Quat::IDENTITY, vec3(0., 0., d * 0.07));
        } else {
            self.feet(
                &k,
                x - 0.09,
                z - 0.085,
                if open { 0.245 } else { foot + 0.01 },
            );
        }
        // The frame.
        if open {
            self.round([0., 0.265, z - 0.045], [w - 0.1, 0.075, 0.034], timber);
            self.round([0., 0.265, -z + 0.06], [w - 0.1, 0.075, 0.034], timber);
            for a in [-1., 1.] {
                self.round(
                    [a * (x - 0.05), 0.265, 0.],
                    [0.034, 0.075, d - 0.08],
                    timber,
                );
            }
            self.block(
                [0., 0.285, 0.],
                [w - 0.12, 0.03, d - 0.12],
                k.timber.shade(0.6),
            );
        } else if arm == Barrel {
            // Round behind like the shell it carries.
            let base = foot + 0.005;
            let (y, h) = ((base + 0.325) * 0.5, 0.325 - base);
            let c = cloth.shade(0.93);
            self.tube([0., y, -0.02], [w * 0.80, h, d - 0.16], c);
            self.round([0., y, d * 0.22], [w * 0.80, h, d * 0.5], c);
        } else {
            let base = foot + 0.005;
            self.round(
                [0., (base + 0.325) * 0.5, 0.012],
                [w - 0.03, 0.325 - base, d - 0.05],
                cloth.shade(0.93),
            );
            if k.has(Nailed) {
                self.nails(
                    [-x + 0.04, base + 0.022, z - 0.01],
                    [x - 0.04, base + 0.022, z - 0.01],
                    BRASS,
                );
            }
        }
        // Arms.
        for a in [-1., 1.] {
            let at = a * (x - thick * 0.5);
            match arm {
                Track => {
                    self.round([at, 0.385, 0.], [thick, 0.60 - foot, d - 0.01], cloth);
                    self.block(
                        [at, 0.45, z - 0.003],
                        [thick - 0.03, 0.004, 0.006],
                        cloth.shade(0.7),
                    );
                }
                Rolled => {
                    self.round(
                        [at - a * 0.012, 0.35, 0.],
                        [thick - 0.035, 0.56 - foot, d - 0.02],
                        cloth,
                    );
                    self.tube([at + a * 0.004, 0.60, 0.], [0.17, d - 0.015, 0.17], cloth)
                        .pitch(QUARTER);
                    // The scroll on the front, gathered into a button.
                    self.tube(
                        [at + a * 0.004, 0.60, z - 0.004],
                        [0.142, 0.016, 0.142],
                        cloth.shade(0.9),
                    )
                    .pitch(QUARTER);
                    self.ring(
                        [at + a * 0.004, 0.60, z + 0.004],
                        [0.148, 0.012, 0.148],
                        cloth.shade(0.72),
                    )
                    .pitch(QUARTER);
                    self.orb(
                        [at + a * 0.004, 0.60, z + 0.006],
                        [0.028, 0.028, 0.016],
                        cloth.shade(0.72),
                    );
                    if k.has(Nailed) {
                        let e = at - a * 0.012;
                        self.nails(
                            [e - 0.045, 0.2, z - 0.006],
                            [e - 0.045, 0.52, z - 0.006],
                            BRASS,
                        );
                        self.nails(
                            [e + 0.045, 0.2, z - 0.006],
                            [e + 0.045, 0.52, z - 0.006],
                            BRASS,
                        );
                    }
                }
                Sloped => {
                    self.round([at, 0.34, 0.], [thick, 0.40, d - 0.02], cloth);
                    self.pad([at, 0.565, -0.01], [thick, 0.15, d - 0.03], cloth)
                        .pitch(0.17);
                }
                Plush => {
                    self.pad([at, 0.33, 0.], [thick, 0.48, d - 0.01], cloth);
                    self.pad([at, 0.555, 0.01], [thick + 0.015, 0.13, d - 0.03], cloth);
                }
                Paddle | Slats => {
                    let y = 0.615;
                    self.round([at, y, 0.02], [thick + 0.02, 0.034, d - 0.02], timber);
                    for b in [-1., 1.] {
                        let foot = [at, 0.23, b * (z - 0.08)];
                        self.span(
                            Solid::Bevel,
                            foot,
                            [at, y, b * (z - 0.10)],
                            0.04,
                            0.055,
                            timber,
                        );
                    }
                    if arm == Slats {
                        for j in 0..7 {
                            let z = (d - 0.30) * (j as f32 / 6. - 0.5);
                            if k.loft {
                                self.rod([at, 0.28, z], [at, y, z], 0.014, k.trim);
                            } else {
                                self.block([at, 0.445, z], [0.014, 0.33, 0.042], timber);
                            }
                        }
                    } else if k.has(Caned) {
                        self.cane([at, 0.44, 0.], [0.012, 0.30, d - 0.24], &k);
                    }
                }
                _ => {}
            }
        }
        if arm == Barrel {
            // Arms and back in one sweep.
            let (h, y) = (0.46, 0.485);
            self.part(Solid::Barrel, [0., y, -0.02], [w, h, d - 0.08], cloth);
            if back == Channel {
                for i in 0..15 {
                    let t = PI * (i as f32 + 0.5) / 15.;
                    let (px, pz) = (-(x - 0.135) * t.cos(), z - 0.06 - (d - 0.20) * t.sin());
                    self.pad([px, y - 0.005, pz], [0.105, h - 0.03, 0.08], cloth)
                        .turn(t - QUARTER);
                }
            } else {
                self.part(
                    Solid::Barrel,
                    [0., y + 0.01, 0.015],
                    [w - 0.13, h - 0.06, d - 0.18],
                    cloth,
                );
            }
        }
        // The back.
        let lean = 0.16;
        let deep = -z + 0.09;
        if !open && arm != Barrel {
            match back {
                Camel => {
                    self.part(
                        Solid::Arch,
                        [0., 0.545, deep],
                        [w - 0.03, 0.74, 0.15],
                        cloth,
                    )
                    .pitch(-0.06);
                    self.part(
                        Solid::Arch,
                        [0., 0.61, deep + 0.075],
                        [seat - 0.02, 0.58, 0.07],
                        cloth.shade(1.03),
                    )
                    .pitch(-0.10);
                    if k.trim.1 != 1 {
                        self.orb([0., 0.92, deep + 0.03], [0.05, 0.05, 0.04], timber);
                    }
                }
                Oval => {
                    self.part(
                        Solid::Drum,
                        [0., 0.70, deep + 0.01],
                        [w * 0.92, 0.09, 0.64],
                        timber,
                    )
                    .pitch(QUARTER - 0.10);
                    self.part(
                        Solid::Orb,
                        [0., 0.70, deep + 0.045],
                        [w * 0.80, 0.54, 0.16],
                        cloth,
                    )
                    .pitch(-0.10);
                }
                _ => {
                    let h = if back == Tufted { 0.60 } else { 0.56 };
                    self.round([0., 0.30 + h * 0.5, deep], [w - 0.02, h, 0.13], cloth)
                        .pitch(-0.05);
                    if back == Tufted {
                        self.tube([0., 0.30 + h, deep - 0.012], [0.12, w - 0.03, 0.12], cloth)
                            .tilt(QUARTER);
                    }
                }
            }
        }
        match back {
            Tufted => {
                self.pad([0., 0.66, deep + 0.10], [seat - 0.01, 0.46, 0.10], cloth)
                    .pitch(-lean);
                self.tufts([0., 0.665, deep + 0.145], seat - 0.04, 0.40, lean, cloth);
            }
            Channel if arm != Barrel => {
                self.channels([0., 0.655, deep + 0.105], [seat, 0.50, 0.15], lean, cloth);
            }
            Tight => {
                for j in 0..n {
                    let cx = -seat * 0.5 + (j as f32 + 0.5) * bay;
                    self.pad(
                        [cx, 0.655, deep + 0.105],
                        [bay - 0.003, 0.46, 0.13],
                        cloth.shade(1.02),
                    )
                    .pitch(-lean);
                }
            }
            Loose => {
                for j in 0..n {
                    let cx = -seat * 0.5 + (j as f32 + 0.5) * bay;
                    let tub = arm == Barrel;
                    let h = if tub {
                        0.32
                    } else if single {
                        0.54
                    } else {
                        0.47
                    };
                    let (bay, deep) = if tub {
                        (bay * 0.74, deep + 0.05)
                    } else {
                        (bay, deep)
                    };
                    let y = 0.43 + h * 0.5;
                    self.pad(
                        [cx, y, deep + 0.125],
                        [bay - 0.012, h, 0.185],
                        cloth.shade(1.03),
                    )
                    .pitch(-lean - 0.03)
                    .tilt(0.014 * (k.chance(j as u32) - 0.5));
                    if k.has(Piped) {
                        self.block(
                            [cx, y + h * 0.5 - 0.026, deep + 0.155],
                            [bay - 0.07, 0.009, 0.009],
                            k.pale,
                        )
                        .pitch(-lean);
                    }
                }
            }
            Caned | Spindle | Ladder => {
                let y = 0.63;
                let from = self.parts.len();
                self.round([0., y + 0.22, 0.], [w - 0.02, 0.055, 0.036], timber);
                self.round([0., y - 0.22, 0.], [w - 0.02, 0.04, 0.03], timber);
                for a in [-1., 1.] {
                    self.round([a * (x - 0.028), y - 0.05, 0.], [0.038, 0.60, 0.04], timber);
                }
                match back {
                    Caned => self.cane([0., y, 0.], [w - 0.07, 0.40, 0.012], &k),
                    Spindle => {
                        let n = (w / 0.085) as i32;
                        for i in 0..n {
                            let at = (w - 0.12) * ((i as f32 + 0.5) / n as f32 - 0.5);
                            self.tube([at, y, 0.], [0.018, 0.42, 0.018], timber);
                        }
                    }
                    _ => {
                        for i in -1..=1 {
                            self.round(
                                [0., y + i as f32 * 0.12, 0.],
                                [w - 0.06, 0.06, 0.018],
                                timber,
                            );
                        }
                    }
                }
                self.transform(
                    from,
                    vec3(0., 0.3, 0.),
                    Quat::from_rotation_x(-0.17),
                    vec3(0., 0., deep + 0.03),
                );
                for j in 0..n {
                    let cx = -seat * 0.5 + (j as f32 + 0.5) * bay;
                    self.pad([cx, 0.635, deep + 0.125], [bay - 0.02, 0.38, 0.12], cloth)
                        .pitch(-lean - 0.02);
                }
            }
            _ => {}
        }
        if open
            && matches!(
                back,
                Loose | Tight | Channel | Tufted | Camel | Oval | Shell
            )
        {
            // A slatted frame behind the cushions.
            for (y, h) in [(0.80, 0.06), (0.66, 0.05), (0.52, 0.05), (0.38, 0.05)] {
                self.round(
                    [0., y, deep - 0.01 - (y - 0.4) * 0.13],
                    [w - 0.1, h, 0.022],
                    timber,
                );
            }
            for a in [-1., 1.] {
                self.beam(
                    [a * (x - 0.05), 0.26, deep + 0.005],
                    [a * (x - 0.05), 0.84, deep - 0.07],
                    0.036,
                    timber,
                );
            }
        }
        if k.has(Wing) {
            for a in [-1., 1.] {
                let at = a * (x - 0.062);
                self.pad([at, 0.86, -z + 0.20], [0.10, 0.52, 0.30], cloth)
                    .pitch(-0.06);
                self.tube([at, 0.86, -z + 0.35], [0.10, 0.44, 0.10], cloth)
                    .pitch(-0.06);
            }
            self.pad([0., 0.99, deep + 0.05], [w - 0.05, 0.36, 0.14], cloth)
                .pitch(-0.10);
        }
        // Seat cushions, a hand's width of gap between them.
        for j in 0..n {
            let cx = -seat * 0.5 + (j as f32 + 0.5) * bay;
            let deepest = d - 0.13;
            if arm == Barrel {
                self.tube(
                    [0., 0.393, 0.],
                    [seat - 0.02, 0.15, d - 0.24],
                    cloth.shade(1.02),
                );
                self.pad(
                    [0., 0.393, 0.055 + deepest * 0.25],
                    [seat - 0.006, 0.165, deepest * 0.5],
                    cloth.shade(1.02),
                );
            } else {
                self.pad(
                    [cx, 0.393, 0.055],
                    [bay - 0.006, 0.165, deepest],
                    cloth.shade(1.02),
                );
            }
            let front = 0.055 + deepest * 0.5;
            if k.has(Piped) {
                for y in [0.327, 0.459] {
                    self.block([cx, y, front - 0.014], [bay - 0.05, 0.009, 0.009], k.pale);
                }
            } else {
                self.block(
                    [cx, 0.393, front + 0.001],
                    [bay - 0.075, 0.004, 0.006],
                    cloth.shade(0.7),
                );
            }
        }
        self.soften(&k, seat, z);
    }
    /// Cushions and a blanket, unless the design is bare.
    fn soften(&mut self, k: &Kit, seat: f32, z: f32) {
        if k.has(Bare) {
            return;
        }
        let y = 0.625;
        if k.f == Form::Armchair {
            if k.has(Scatter) {
                self.cushion([0.02, y, -z + 0.30], 0.36, k.accent(0), 0.28, 0.06);
            }
        } else {
            let e = seat * 0.5 - 0.20;
            self.cushion([-e, y, -z + 0.32], 0.40, k.accent(0), 0.30, 0.10);
            self.cushion([e, y, -z + 0.32], 0.40, k.accent(1), 0.30, -0.12);
            if k.has(Scatter) && seat > 1.3 {
                self.cushion(
                    [-e + 0.24, y - 0.02, -z + 0.41],
                    0.33,
                    k.accent(2),
                    0.36,
                    -0.16,
                );
                self.cushion(
                    [e - 0.26, y - 0.02, -z + 0.41],
                    0.33,
                    k.accent(3),
                    0.36,
                    0.2,
                );
            }
        }
        if k.has(Throw) {
            // Folded over the back, with a fringe.
            let at = if k.f == Form::Armchair {
                0.
            } else {
                seat * 0.22
            };
            let c = k.accent(5);
            let wide = 0.44;
            let path = [
                vec3(at, 0.60, -z + 0.005),
                vec3(at, 0.875, -z + 0.012),
                vec3(at, 0.915, -z + 0.09),
                vec3(at, 0.912, -z + 0.22),
                vec3(at, 0.84, -z + 0.315),
                vec3(at, 0.66, -z + 0.372),
                vec3(at, 0.53, -z + 0.392),
            ];
            for p in path.windows(2) {
                let way = p[1] - p[0];
                let part = self.round([0.; 3], [wide, way.length() + 0.012, 0.022], c);
                part.at = (p[0] + p[1]) * 0.5;
                part.rot = Quat::from_rotation_arc(Vec3::NEG_Y, vec3(0., way.y, way.z).normalize());
            }
            for i in 0..13 {
                let x = at + wide * (i as f32 / 12. - 0.5) * 0.96;
                self.block([x, 0.508, -z + 0.396], [0.010, 0.055, 0.007], c.shade(0.85))
                    .pitch(-0.26);
            }
        }
    }
    /// A woven panel.
    pub(super) fn cane(&mut self, at: [f32; 3], size: [f32; 3], k: &Kit) {
        let c = Paint(0xd9b67e, 20).part(2);
        self.block(at, size, c).extra = 22.;
        let _ = k;
    }

    pub(super) fn seat(&mut self, k: Kit) {
        let (x, z) = (k.w * 0.5, k.d * 0.5);
        match k.f {
            Form::Chair => self.chair(k, x, z),
            Form::Stool => self.stool(k, x, z),
            Form::Bench => self.bench(k, x, z),
            Form::Deckchair => self.lounger(k, x, z),
            _ => self.ottoman(k, x, z),
        }
    }

    fn chair(&mut self, k: Kit, x: f32, z: f32) {
        let Kit {
            w,
            d,
            cloth,
            timber,
            s,
            ..
        } = k;
        let y = 0.434;
        let back = k.pick(
            &[
                Ladder, Splat, CrossBack, Windsor, Spindle, Caned, Shell, Oval, Wire, Tufted,
                Channel, Tight, Barrel, Slats, Camel,
            ],
            match s {
                Style::Oak => Ladder,
                Style::Reed => Caned,
                Style::Classic => Oval,
                Style::Deluxe => Tufted,
                Style::Arc => Shell,
                Style::Loft => Slats,
                _ => Tight,
            },
        );
        let wood = matches!(
            back,
            Ladder | Splat | CrossBack | Windsor | Spindle | Caned | Slats
        );
        // Legs.
        if k.has(Swivel) {
            for i in 0..5 {
                let t = TAU * i as f32 / 5.;
                let foot = [0.235 * t.sin(), 0.055, 0.235 * t.cos()];
                self.beam([0., 0.09, 0.], foot, 0.036, k.metal());
                self.part(
                    Solid::Donut,
                    [foot[0], 0.026, foot[2]],
                    [0.052, 0.03, 0.052],
                    DARK,
                )
                .pitch(QUARTER);
            }
            self.tube([0., 0.23, 0.], [0.05, 0.30, 0.05], INK);
            self.tube([0., 0.33, 0.], [0.033, 0.12, 0.033], CHROME);
            self.round([0., 0.385, 0.], [0.20, 0.03, 0.20], INK);
        } else if k.has(Pedestal) {
            self.pedestal(&k, 0.17, y - 0.02, k.timber.kind(4));
        } else if k.has(Sled) {
            for a in [-1., 1.] {
                let x = a * (x - 0.04);
                self.rod([x, 0.012, -z + 0.05], [x, 0.012, z - 0.03], 0.02, k.trim);
                self.rod([x, 0.012, z - 0.03], [x, y - 0.02, z - 0.06], 0.02, k.trim);
                self.rod(
                    [x, y - 0.02, z - 0.06],
                    [x, y - 0.02, -z + 0.05],
                    0.02,
                    k.trim,
                );
            }
            self.rod(
                [-x + 0.04, 0.012, -z + 0.05],
                [x - 0.04, 0.012, -z + 0.05],
                0.02,
                k.trim,
            );
        } else {
            self.feet(&k, x - 0.05, z - 0.05, y - 0.02);
            if !k.has(Hairpin) && !k.has(Cabriole) {
                for a in [-1., 1.] {
                    self.rod(
                        [a * (x - 0.04), 0.19, -z + 0.04],
                        [a * (x - 0.04), 0.19, z - 0.04],
                        0.02,
                        timber,
                    );
                }
                self.rod([-x + 0.04, 0.23, 0.], [x - 0.04, 0.23, 0.], 0.02, timber);
            }
        }
        // Seat.
        if back == Shell {
            self.part(
                Solid::Shell,
                [0., 0.655, 0.0],
                [w + 0.03, 0.50, d + 0.04],
                k.body.kind(4),
            );
            if !k.has(Bare) {
                self.pad([0., y + 0.035, 0.03], [w - 0.09, 0.04, d - 0.12], k.pale);
            }
        } else if back == Wire {
            for i in 0..9 {
                let at = (w - 0.03) * (i as f32 / 8. - 0.5);
                self.rod(
                    [at, y + 0.01, z - 0.01],
                    [at, y - 0.005, -z + 0.06],
                    0.007,
                    k.trim,
                );
                self.rod(
                    [at, y - 0.005, -z + 0.06],
                    [at * 0.86, 0.86, -z - 0.03],
                    0.007,
                    k.trim,
                );
            }
            for i in 0..5 {
                let v = i as f32 / 4.;
                self.rod(
                    [-x + 0.015, y, z - 0.01 - v * (d - 0.07)],
                    [x - 0.015, y, z - 0.01 - v * (d - 0.07)],
                    0.007,
                    k.trim,
                );
                let (h, r) = (
                    0.86 - 0.1 * i as f32,
                    (w * 0.5 - 0.015) * (1. - 0.14 * (1. - v)),
                );
                self.rod(
                    [-r, h, -z - 0.03 + v * 0.085],
                    [r, h, -z - 0.03 + v * 0.085],
                    0.009,
                    k.trim,
                );
            }
            self.tube([0., y + 0.025, 0.02], [w - 0.07, 0.036, d - 0.07], cloth);
        } else if wood {
            self.round([0., y - 0.022, 0.], [w - 0.01, 0.045, d - 0.01], timber);
            if k.s == Style::Reed || k.has(Caned) {
                self.block(
                    [0., y + 0.003, 0.004],
                    [w - 0.06, 0.012, d - 0.07],
                    Paint(0xd9b67e, 20).part(2),
                )
                .extra = 23.;
            } else if !k.has(Bare) {
                self.pad([0., y + 0.022, 0.012], [w - 0.03, 0.05, d - 0.04], cloth);
                for a in [-1., 1.] {
                    self.block(
                        [a * (x - 0.05), y + 0.018, -z + 0.045],
                        [0.02, 0.012, 0.045],
                        cloth.shade(0.8),
                    );
                }
            } else {
                // A saddle worn into the seat.
                self.orb(
                    [0., y + 0.001, 0.02],
                    [w * 0.8, 0.012, d * 0.72],
                    timber.shade(0.93),
                );
            }
        } else {
            self.round(
                [0., y - 0.03, 0.],
                [w - 0.01, 0.055, d - 0.01],
                if k.classic { timber } else { cloth.shade(0.9) },
            );
            self.pad([0., y + 0.012, 0.005], [w - 0.012, 0.085, d - 0.02], cloth);
            if k.has(Nailed) {
                self.nails([-x + 0.02, y - 0.022, z], [x - 0.02, y - 0.022, z], BRASS);
            }
        }
        // Back.
        let from = self.parts.len();
        let post = |m: &mut Self, h: f32| {
            for a in [-1., 1.] {
                m.span(
                    Solid::Bevel,
                    [a * (x - 0.022), y - 0.03, 0.],
                    [a * (x - 0.026), y + h, 0.],
                    0.03,
                    0.034,
                    timber,
                );
            }
        };
        match back {
            Ladder => {
                post(self, 0.50);
                for i in 0..4 {
                    self.round(
                        [0., y + 0.12 + 0.105 * i as f32, 0.],
                        [w - 0.05, 0.045 + 0.006 * i as f32, 0.016],
                        timber,
                    );
                }
                for a in [-1., 1.] {
                    self.orb(
                        [a * (x - 0.026), y + 0.51, 0.],
                        [0.036, 0.045, 0.036],
                        timber,
                    );
                }
            }
            Slats => {
                post(self, 0.42);
                self.round([0., y + 0.36, 0.], [w - 0.02, 0.12, 0.018], timber);
                self.round([0., y + 0.20, 0.], [w - 0.02, 0.06, 0.018], timber);
            }
            Splat if k.has(Tapered) => {
                post(self, 0.40);
                self.round([0., y + 0.372, 0.], [w + 0.006, 0.099, 0.025], timber);
                for x in [-0.093, 0., 0.093] {
                    self.round(
                        [x, y + 0.173, 0.],
                        [0.046, 0.306, 0.024],
                        timber.shade(0.94),
                    );
                }
                self.round([0., y + 0.035, 0.], [w - 0.05, 0.038, 0.022], timber);
            }
            Splat => {
                post(self, 0.46);
                self.part(
                    Solid::Arch,
                    [0., y + 0.45, 0.],
                    [w + 0.01, 0.09, 0.028],
                    timber,
                );
                self.part(Solid::Urn, [0., y + 0.21, 0.], [0.17, 0.40, 0.018], timber);
                self.round([0., y + 0.035, 0.], [w - 0.05, 0.03, 0.022], timber);
            }
            CrossBack => {
                self.part(
                    Solid::Bow,
                    [0., y + 0.225, 0.],
                    [w - 0.02, 0.47, 0.03],
                    timber,
                );
                for a in [-1., 1.] {
                    self.rod(
                        [a * (x - 0.05), y + 0.02, 0.005],
                        [-a * (x - 0.10), y + 0.40, 0.005],
                        0.018,
                        timber,
                    );
                }
                self.ring([0., y + 0.21, 0.008], [0.06, 0.016, 0.06], k.metal())
                    .pitch(QUARTER);
            }
            Windsor | Spindle => {
                let tall = if back == Windsor { 0.52 } else { 0.42 };
                if back == Windsor {
                    self.part(
                        Solid::Bow,
                        [0., y + tall * 0.5, 0.],
                        [w, tall, 0.026],
                        timber,
                    );
                } else {
                    post(self, tall - 0.02);
                    self.round([0., y + tall, 0.], [w + 0.02, 0.07, 0.024], timber);
                }
                for i in 0..7 {
                    let u = (i as f32 - 3.) / 3.4;
                    let top = if back == Windsor {
                        tall * (1. - u * u).sqrt()
                    } else {
                        tall
                    };
                    self.rod(
                        [u * (x - 0.08), y, 0.],
                        [u * (x - 0.02), y + top - 0.012, 0.],
                        0.013,
                        timber,
                    );
                }
            }
            Caned => {
                post(self, 0.45);
                self.round([0., y + 0.44, 0.], [w, 0.045, 0.03], timber);
                self.round([0., y + 0.12, 0.], [w - 0.04, 0.03, 0.024], timber);
                self.cane([0., y + 0.28, 0.], [w - 0.07, 0.29, 0.01], &k);
            }
            Oval => {
                for a in [-1., 1.] {
                    self.rod(
                        [a * (x - 0.09), y - 0.02, 0.],
                        [a * (x - 0.10), y + 0.14, 0.],
                        0.032,
                        timber,
                    );
                }
                self.tube([0., y + 0.30, 0.], [w + 0.01, 0.034, 0.42], timber)
                    .pitch(QUARTER);
                self.orb([0., y + 0.30, 0.012], [w - 0.065, 0.35, 0.075], cloth);
            }
            Tufted => {
                self.round([0., y + 0.27, -0.008], [w - 0.01, 0.52, 0.05], cloth);
                self.tufts([0., y + 0.29, 0.028], w - 0.03, 0.42, 0., cloth);
            }
            Channel => self.channels([0., y + 0.26, 0.], [w - 0.01, 0.46, 0.075], 0., cloth),
            Camel => {
                self.part(
                    Solid::Arch,
                    [0., y + 0.27, 0.],
                    [w - 0.01, 0.52, 0.055],
                    cloth,
                );
                self.part(
                    Solid::Arch,
                    [0., y + 0.27, 0.012],
                    [w - 0.07, 0.46, 0.055],
                    cloth.shade(1.04),
                );
            }
            Barrel => {
                self.transform(from, Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO);
                self.part(
                    Solid::Barrel,
                    [0., y + 0.17, z * 0.9],
                    [w + 0.05, 0.32, d - 0.02],
                    cloth,
                );
            }
            Tight => {
                self.pad([0., y + 0.29, 0.], [w - 0.02, 0.36, 0.06], cloth);
                for a in [-1., 1.] {
                    self.rod(
                        [a * (x - 0.07), y - 0.02, -0.01],
                        [a * (x - 0.07), y + 0.2, -0.012],
                        0.024,
                        timber,
                    );
                }
            }
            _ => {}
        }
        self.transform(
            from,
            vec3(0., y, 0.),
            Quat::from_rotation_x(-0.11),
            vec3(0., 0., -z + 0.025),
        );
        // Arms, for a carver.
        if k.has(Paddle) {
            for a in [-1., 1.] {
                let at = a * (x + 0.015);
                self.round([at, 0.655, -0.01], [0.045, 0.026, d - 0.04], timber);
                self.rod([at, 0.42, z - 0.10], [at, 0.65, z - 0.07], 0.026, timber);
            }
        }
        if k.has(Swivel) && !k.has(Armless) {
            for a in [-1., 1.] {
                let at = a * (x + 0.02);
                self.beam([a * (x - 0.05), 0.40, 0.], [at, 0.46, 0.], 0.026, INK);
                self.beam([at, 0.45, 0.], [at, 0.63, 0.], 0.024, INK);
                self.pad([at, 0.645, 0.01], [0.055, 0.034, 0.24], DARK);
            }
        }
    }

    fn stool(&mut self, k: Kit, x: f32, z: f32) {
        let Kit {
            w,
            d,
            cloth,
            timber,
            ..
        } = k;
        let h = 0.64;
        if k.has(Pedestal) || k.has(Swivel) {
            self.part(Solid::Dome, [0., 0.02, 0.], [w, 0.04, w], k.metal());
            self.tube([0., 0.32, 0.], [0.046, 0.60, 0.046], k.metal());
            self.ring([0., 0.23, 0.], [0.31, 0.022, 0.31], k.metal());
            self.rod([-0.14, 0.23, 0.], [0.14, 0.23, 0.], 0.016, k.metal());
        } else {
            self.feet(&k, x - 0.06, z - 0.06, h - 0.02);
            let c = if k.trim.1 == 1 { timber } else { k.trim };
            for a in [-1., 1.] {
                self.rod(
                    [-x + 0.045, 0.22, a * (z - 0.045)],
                    [x - 0.045, 0.22, a * (z - 0.045)],
                    0.02,
                    c,
                );
                self.rod(
                    [a * (x - 0.05), 0.31, -z + 0.05],
                    [a * (x - 0.05), 0.31, z - 0.05],
                    0.02,
                    c,
                );
            }
        }
        if k.has(Bare) || k.has(Caned) {
            self.round([0., h, 0.], [w, 0.045, d * 0.86], timber);
            if k.has(Caned) {
                self.block(
                    [0., h + 0.021, 0.],
                    [w - 0.07, 0.008, d * 0.86 - 0.07],
                    Paint(0xd9b67e, 20).part(2),
                )
                .extra = 23.;
            } else {
                self.orb(
                    [0., h + 0.022, 0.],
                    [w * 0.8, 0.01, d * 0.6],
                    timber.shade(0.92),
                );
            }
        } else {
            self.tube(
                [0., h - 0.022, 0.],
                [w - 0.02, 0.03, d - 0.02],
                if k.classic { BRASS.part(2) } else { timber },
            );
            self.tube([0., h + 0.018, 0.], [w, 0.062, d], cloth);
            self.part(
                Solid::Dome,
                [0., h + 0.056, 0.],
                [w - 0.004, 0.026, d - 0.004],
                cloth.shade(1.04),
            );
            if k.has(Tufted) || k.classic {
                self.orb([0., h + 0.07, 0.], [0.03, 0.012, 0.03], cloth.shade(0.7));
            }
        }
        match k.pick(&[Barrel, Ladder, Spindle, Tight], Bare) {
            Barrel => {
                self.part(
                    Solid::Barrel,
                    [0., h + 0.17, -0.02],
                    [w + 0.03, 0.25, d],
                    cloth,
                );
            }
            Ladder | Spindle => {
                for a in [-1., 1.] {
                    self.beam(
                        [a * (x - 0.04), h, -z + 0.04],
                        [a * (x - 0.03), h + 0.29, -z - 0.005],
                        0.026,
                        timber,
                    );
                }
                self.round([0., h + 0.27, -z], [w - 0.02, 0.07, 0.02], timber);
                self.round([0., h + 0.15, -z + 0.016], [w - 0.03, 0.035, 0.018], timber);
            }
            Tight => {
                self.pad([0., h + 0.21, -z + 0.025], [w - 0.02, 0.22, 0.055], cloth)
                    .pitch(-0.1);
                self.rod(
                    [0., h, -z + 0.04],
                    [0., h + 0.2, -z + 0.005],
                    0.03,
                    k.metal(),
                );
            }
            _ => {}
        }
    }

    fn bench(&mut self, k: Kit, x: f32, z: f32) {
        let Kit {
            w,
            d,
            cloth,
            timber,
            ..
        } = k;
        let y = 0.43;
        let wood = k.body.kind(1);
        match k.pick(
            &[
                Iron, Stone, Tufted, Tight, Spindle, Bare, Bookcase, Slats, CrossBack,
            ],
            Slats,
        ) {
            Stone => {
                let c = k.body.kind(19);
                self.round([0., y, 0.], [w, 0.10, d], c);
                for a in [-1., 1.] {
                    self.part(
                        Solid::Urn,
                        [a * (x - 0.22), 0.19, 0.],
                        [0.24, 0.38, d * 0.75],
                        c.shade(0.94),
                    );
                }
            }
            up @ (Tufted | Tight) => {
                // A long upholstered seat for a hall or the foot of a bed.
                self.feet(&k, x - 0.09, z - 0.06, 0.28);
                self.round([0., 0.32, 0.], [w, 0.09, d], cloth.shade(0.9));
                self.pad([0., 0.405, 0.], [w, 0.13, d], cloth);
                if up == Tufted {
                    for i in 0..(w / 0.2) as i32 {
                        for b in [-1., 1.] {
                            let at = -x + 0.1 + i as f32 * 0.2 + if b > 0. { 0.05 } else { -0.03 };
                            self.orb(
                                [at, 0.478, b * d * 0.2],
                                [0.03, 0.014, 0.03],
                                cloth.shade(0.7),
                            );
                        }
                    }
                }
                if k.has(Rolled) {
                    for a in [-1., 1.] {
                        self.tube([a * (x - 0.06), 0.55, 0.], [0.15, d, 0.15], cloth)
                            .pitch(QUARTER);
                        self.round([a * (x - 0.05), 0.45, 0.], [0.08, 0.2, d], cloth);
                    }
                }
            }
            Bookcase => {
                // Boots below, a cushion above.
                self.round([0., 0.225, 0.], [w, 0.41, d], wood);
                let n = (w / 0.42).round() as i32;
                for i in 0..n {
                    let at = (w - 0.04) * ((i as f32 + 0.5) / n as f32 - 0.5);
                    self.block(
                        [at, 0.22, z - 0.006],
                        [(w - 0.04) / n as f32 - 0.035, 0.31, 0.02],
                        wood.shade(0.42),
                    );
                    self.part(
                        Solid::Basin,
                        [at, 0.19, z - 0.09],
                        [0.26, 0.22, 0.17],
                        Paint(0xc99f68, 20).part(2),
                    )
                    .extra = 23.;
                }
                self.pad([0., 0.455, 0.], [w - 0.01, 0.075, d - 0.01], cloth);
            }
            Bare => {
                self.feet(&k, x - 0.10, z - 0.05, y - 0.03);
                self.round([0., y, 0.], [w, 0.055, d], timber);
                self.beam([-x + 0.1, 0.16, 0.], [x - 0.1, 0.16, 0.], 0.034, timber);
            }
            back => {
                let iron = back == Iron;
                let c = if iron { k.trim } else { timber };
                for a in [-1., 1.] {
                    let at = a * (x - 0.05);
                    if iron {
                        // Cast ends with a scrolled arm.
                        self.part(Solid::Bow, [at, 0.21, 0.], [d - 0.04, 0.42, 0.03], c)
                            .turn(QUARTER);
                        self.part(Solid::Bow, [at, 0.56, 0.05], [d - 0.12, 0.22, 0.034], c)
                            .turn(QUARTER);
                        self.ring([at, 0.53, z - 0.08], [0.09, 0.03, 0.09], c)
                            .tilt(QUARTER);
                    } else {
                        for b in [-1., 1.] {
                            self.round([at, 0.21, b * (z - 0.04)], [0.055, 0.42, 0.055], c);
                        }
                        self.round([at, 0.62, 0.02], [0.065, 0.032, d - 0.02], c);
                        self.round([at, 0.52, z - 0.05], [0.045, 0.2, 0.045], c);
                    }
                    self.beam([at, 0.40, -z + 0.03], [at, 0.92, -z - 0.05], 0.044, c);
                }
                for n in 0..5 {
                    let at = -z + 0.045 + n as f32 * (d - 0.09) / 4.;
                    self.round([0., y, at], [w, 0.028, d / 5. - 0.014], wood);
                }
                let from = self.parts.len();
                if back == Spindle || back == CrossBack {
                    self.round([0., 0.89, 0.], [w - 0.05, 0.065, 0.03], wood);
                    self.round([0., 0.52, 0.], [w - 0.05, 0.045, 0.03], wood);
                    if back == Spindle {
                        for i in 0..(w / 0.09) as i32 {
                            self.tube(
                                [-x + 0.1 + i as f32 * 0.09, 0.70, 0.],
                                [0.018, 0.34, 0.018],
                                wood,
                            );
                        }
                    } else {
                        let n = (w / 0.45).round();
                        for i in 0..n as i32 {
                            let (a, b) = (
                                -x + 0.06 + (w - 0.12) * i as f32 / n,
                                -x + 0.06 + (w - 0.12) * (i as f32 + 1.) / n,
                            );
                            self.beam([a, 0.54, 0.], [b, 0.87, 0.], 0.026, wood);
                            self.beam([a, 0.87, 0.], [b, 0.54, 0.], 0.026, wood);
                        }
                    }
                } else if iron {
                    for i in 0..(w / 0.11) as i32 {
                        let at = -x + 0.09 + i as f32 * 0.11;
                        self.rod([at, 0.45, 0.], [at, 0.90, 0.], 0.014, c);
                        self.ring([at + 0.055, 0.80, 0.], [0.09, 0.012, 0.09], c)
                            .pitch(QUARTER);
                    }
                    self.rod([-x + 0.04, 0.90, 0.], [x - 0.04, 0.90, 0.], 0.032, c);
                    self.rod([-x + 0.04, 0.70, 0.], [x - 0.04, 0.70, 0.], 0.016, c);
                } else {
                    for n in 0..4 {
                        self.round([0., 0.55 + n as f32 * 0.108, 0.], [w, 0.078, 0.024], wood);
                    }
                }
                self.transform(
                    from,
                    vec3(0., 0.43, 0.),
                    Quat::from_rotation_x(-0.15),
                    vec3(0., 0., -z + 0.045),
                );
                if k.has(Scatter) {
                    self.pad([0., 0.468, 0.02], [w - 0.13, 0.055, d - 0.06], cloth);
                    self.cushion([-x + 0.26, 0.64, -z + 0.12], 0.36, k.accent(0), 0.24, 0.1);
                    self.cushion([x - 0.26, 0.64, -z + 0.12], 0.36, k.accent(1), 0.24, -0.08);
                }
            }
        }
    }

    fn lounger(&mut self, k: Kit, x: f32, z: f32) {
        let Kit {
            w,
            d,
            cloth,
            timber,
            ..
        } = k;
        match k.pick(
            &[Slats, Caned, Metal, Shell, Boat],
            if k.classic { Caned } else { Slats },
        ) {
            Shell => {
                // A wide-armed porch chair of broad slats.
                for a in [-1., 1.] {
                    self.beam(
                        [a * (x - 0.10), 0.02, z - 0.28],
                        [a * (x - 0.10), 0.34, z - 0.28],
                        0.07,
                        timber,
                    );
                    self.beam(
                        [a * (x - 0.10), 0.02, -z + 0.35],
                        [a * (x - 0.10), 0.36, z - 0.45],
                        0.05,
                        timber,
                    );
                    self.round([a * (x - 0.05), 0.565, 0.18], [0.14, 0.03, 0.86], timber);
                    self.beam(
                        [a * (x - 0.05), 0.02, z - 0.36],
                        [a * (x - 0.05), 0.55, z - 0.36],
                        0.05,
                        timber,
                    );
                    self.beam(
                        [a * (x - 0.05), 0.02, -0.12],
                        [a * (x - 0.05), 0.55, -0.16],
                        0.05,
                        timber,
                    );
                }
                for i in 0..6 {
                    self.round(
                        [0., 0.35 - i as f32 * 0.018, z - 0.28 - i as f32 * 0.10],
                        [w - 0.18, 0.026, 0.085],
                        timber,
                    );
                }
                for i in -2i32..=2 {
                    let h = 0.86 - 0.05 * (i * i) as f32;
                    self.part(
                        Solid::Arch,
                        [i as f32 * 0.125, 0.24 + h * 0.5, -0.22],
                        [0.112, h, 0.024],
                        timber,
                    )
                    .pitch(-0.40);
                }
                self.pad([0., 0.355, 0.24], [w - 0.24, 0.06, 0.50], cloth)
                    .pitch(0.17);
            }
            Metal | Boat => {
                // Canvas slung in a folding frame.
                for a in [-1., 1.] {
                    self.beam(
                        [a * (x - 0.04), 0.03, z - 0.1],
                        [a * (x - 0.04), 0.98, -z + 0.18],
                        0.04,
                        timber,
                    );
                    self.beam(
                        [a * (x - 0.09), 0.03, -z + 0.35],
                        [a * (x - 0.09), 0.55, z - 0.35],
                        0.04,
                        timber,
                    );
                }
                for (y, at) in [(0.98, -z + 0.18), (0.52, z - 0.35), (0.05, -z + 0.36)] {
                    self.rod([-x + 0.02, y, at], [x - 0.02, y, at], 0.036, timber);
                }
                let at = |t: f32| {
                    vec3(
                        0.,
                        0.97 - 1.55 * t + 1.12 * t * t,
                        -z + 0.20 + (d - 0.55) * t,
                    )
                };
                for i in 0..8 {
                    let (a, b) = (at(i as f32 / 8.), at((i as f32 + 1.) / 8.));
                    let p = self.span(Solid::Box, a, b, w - 0.18, 0.012, cloth);
                    p.size.y += 0.012;
                }
                self.pillow(
                    [0., 0.93, -z + 0.26],
                    [w - 0.22, 0.10, 0.26],
                    k.accent(0),
                    0.85,
                );
            }
            style => {
                self.feet(&k, x - 0.07, z - 0.22, 0.22);
                if style == Caned {
                    self.round([0., 0.22, 0.], [w, 0.10, d], Paint(0xc99f68, 20).part(1))
                        .extra = 23.;
                } else {
                    for a in [-1., 1.] {
                        self.round([a * (x - 0.03), 0.23, 0.], [0.05, 0.06, d], timber);
                    }
                    for i in 0..9 {
                        self.round(
                            [0., 0.25, z - 0.06 - i as f32 * 0.13],
                            [w - 0.02, 0.018, 0.09],
                            timber,
                        );
                    }
                }
                self.pad([0., 0.325, 0.30], [w - 0.05, 0.12, d - 0.62], cloth);
                self.pad([0., 0.50, -z + 0.37], [w - 0.05, 0.12, 0.72], cloth)
                    .pitch(0.48);
                for a in [0.12, 0.5] {
                    self.block([0., 0.388, a], [w - 0.10, 0.004, 0.008], cloth.shade(0.7));
                }
                self.pillow(
                    [0., 0.73, -z + 0.24],
                    [w - 0.16, 0.13, 0.26],
                    k.accent(0),
                    0.48,
                );
                if k.has(Throw) {
                    self.round(
                        [0.03, 0.392, z - 0.20],
                        [w - 0.02, 0.018, 0.22],
                        k.accent(1),
                    );
                }
                if k.classic {
                    // A shade to pull over.
                    self.part(
                        Solid::Dome,
                        [0., 0.82, -z + 0.20],
                        [w + 0.02, 0.5, 0.42],
                        k.pale,
                    )
                    .pitch(-0.5);
                }
            }
        }
    }

    fn ottoman(&mut self, k: Kit, x: f32, z: f32) {
        let Kit { w, d, cloth, s, .. } = k;
        match k.pick(
            &[Round, Tufted, Knit, Leather, Bookcase, Caned],
            if s == Style::Arc { Round } else { Tight },
        ) {
            Round => {
                self.tube([0., 0.035, 0.], [w - 0.07, 0.05, d - 0.07], k.metal());
                if k.has(Channel) || s == Style::Arc {
                    self.part(
                        Solid::Fluted,
                        [0., 0.215, 0.],
                        [w - 0.01, 0.31, d - 0.01],
                        cloth,
                    );
                } else {
                    self.tube([0., 0.215, 0.], [w - 0.01, 0.31, d - 0.01], cloth);
                }
                self.part(
                    Solid::Donut,
                    [0., 0.365, 0.],
                    [w + 0.004, 0.07, d + 0.004],
                    cloth,
                );
                self.part(
                    Solid::Dome,
                    [0., 0.395, 0.],
                    [w - 0.06, 0.045, d - 0.06],
                    cloth.shade(1.04),
                );
            }
            Knit => {
                // A great ball of wool.
                self.orb([0., 0.20, 0.], [w + 0.02, 0.40, d + 0.02], cloth);
                self.orb([0., 0.395, 0.], [0.06, 0.02, 0.06], cloth.shade(0.7));
            }
            Leather => {
                // Stitched in segments like an orange.
                self.orb([0., 0.19, 0.], [w, 0.38, d], cloth);
                for i in 0..10 {
                    let t = TAU * i as f32 / 10.;
                    let (sx, sz) = (t.cos() * w * 0.5, t.sin() * d * 0.5);
                    self.rod(
                        [sx * 0.62, 0.345, sz * 0.62],
                        [sx * 0.94, 0.25, sz * 0.94],
                        0.008,
                        k.pale,
                    );
                    self.rod(
                        [sx * 0.16, 0.383, sz * 0.16],
                        [sx * 0.62, 0.345, sz * 0.62],
                        0.008,
                        k.pale,
                    );
                }
                self.tube([0., 0.378, 0.], [w * 0.30, 0.012, d * 0.30], k.pale);
            }
            Caned => {
                self.round([0., 0.20, 0.], [w, 0.36, d], Paint(0xc99f68, 20).part(1))
                    .extra = 23.;
                self.pad([0., 0.405, 0.], [w, 0.09, d], cloth);
            }
            up => {
                self.feet(&k, x - 0.05, z - 0.05, 0.13);
                self.round([0., 0.225, 0.], [w, 0.20, d], cloth.shade(0.95));
                self.pad([0., 0.36, 0.], [w + 0.005, 0.12, d + 0.005], cloth);
                if up == Tufted || k.classic {
                    let n = (w / 0.17).round() as i32;
                    for i in 0..n {
                        for b in [-0.25, 0.25] {
                            let at = w * ((i as f32 + 0.5) / n as f32 - 0.5);
                            self.orb([at, 0.424, b * d], [0.026, 0.014, 0.026], cloth.shade(0.7));
                        }
                    }
                    self.nails([-x, 0.148, z], [x, 0.148, z], BRASS);
                } else {
                    self.block([0., 0.30, z], [w - 0.02, 0.005, 0.007], cloth.shade(0.7));
                }
            }
        }
    }
}
