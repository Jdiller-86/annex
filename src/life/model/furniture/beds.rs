//! Beds, bunks and daybeds.
use super::*;
use Cut::*;

/// Tops of the mattress and of a bunk's second one.
const DECK: f32 = 0.575;
const LIFT: f32 = 1.13;

impl Model {
    pub(super) fn bed(&mut self, k: Kit) {
        let from = self.parts.len();
        match k.f {
            Form::Bunk => self.bunk(&k),
            Form::Daybed => {
                self.daybed(&k);
                self.transform(from, Vec3::ZERO, yaw(-QUARTER), Vec3::ZERO);
            }
            _ => self.bedstead(&k),
        }
    }
    fn occupied(&mut self, k: &Kit, x: f32, y: f32, width: f32, depth: f32, v: Sleeper) {
        let z = depth * 0.5;
        let at = |p: i16| p as f32 * 0.01;
        // The weight of the head compresses the down. Tuck presentation
        // cushions out of the way until the bed is made again.
        let pillow = at(v.pillow).clamp(0.18 - z, z - 0.18);
        self.pillow(
            [x, y + DECK + 0.022, pillow],
            [(width * 0.89).min(0.68), 0.109, 0.351],
            k.pale,
            0.035,
        );
        let lo = at(v.chest).max(-z + 0.24);
        let hi = at(v.foot).min(z - 0.012);
        let height = v.height as f32 * 0.01;
        if height > 0.01 && hi - lo > 0.1 {
            self.part(
                Solid::Cover,
                [x, y + DECK + 0.014 + height * 0.5, (hi + lo) * 0.5],
                [width * 0.998, height, hi - lo],
                k.cloth,
            );
        }
    }

    /// Mattress, sheets, duvet and pillows, its deck `y` above the usual one.
    fn bedding(&mut self, k: &Kit, w: f32, d: f32, y: f32, plump: bool) {
        let z = d * 0.5;
        let sheet = k.pale;
        let c = k.cloth;
        self.round(
            [0., y + DECK - 0.12, 0.],
            [w - 0.03, 0.20, d - 0.09],
            sheet.shade(0.97),
        );
        self.block(
            [0., y + DECK - 0.115, 0.],
            [w - 0.022, 0.006, d - 0.08],
            sheet.shade(0.8),
        );
        // The duvet falls over both sides and is turned back at the top.
        let long = d - 0.66;
        self.pad(
            [0., y + DECK - 0.03, z - long * 0.5 - 0.035],
            [w + 0.012, 0.15, long],
            c,
        );
        for a in [-1., 1.] {
            self.round(
                [
                    a * (w * 0.5 - 0.004),
                    y + DECK - 0.13,
                    z - long * 0.5 - 0.05,
                ],
                [0.028, 0.19, long - 0.03],
                c.shade(0.97),
            );
        }
        self.round(
            [0., y + DECK - 0.12, z - 0.028],
            [w - 0.02, 0.20, 0.022],
            c.shade(0.97),
        );
        self.pad(
            [0., y + DECK + 0.025, z - long - 0.02],
            [w + 0.014, 0.065, 0.19],
            sheet,
        );
        if k.has(Quilt) {
            // Patchwork in the colours of the room.
            let n = (w / 0.2).round() as i32;
            for i in 0..n {
                for j in 0..3 {
                    let a = w / n as f32;
                    let at = [
                        (i as f32 + 0.5 - n as f32 * 0.5) * a,
                        y + DECK + 0.047,
                        z - 0.17 - j as f32 * a,
                    ];
                    self.round(
                        at,
                        [a - 0.004, 0.012, a - 0.004],
                        k.accent((i * 3 + j) as u32),
                    );
                }
            }
        } else if k.has(Throw) || !k.has(Bare) {
            // A throw across the foot, bound at both edges.
            let t = if k.has(Throw) {
                k.accent(0)
            } else {
                c.shade(0.78)
            };
            self.pad(
                [0., y + DECK - 0.026, z - 0.33],
                [w + 0.036, 0.162, 0.40],
                t,
            );
            for a in [-1., 1.] {
                self.round(
                    [a * (w * 0.5 + 0.013), y + DECK - 0.14, z - 0.33],
                    [0.012, 0.21, 0.36],
                    t,
                );
            }
            for b in [-0.13, 0.13] {
                self.block(
                    [0., y + DECK + 0.054, z - 0.33 + b],
                    [w - 0.10, 0.004, 0.012],
                    t.shade(1.35),
                );
            }
        }
        // Pillows in two rows.
        let pair = w > 1.16;
        let (n, wide) = if pair { (2, w * 0.45) } else { (1, w * 0.74) };
        for i in 0..n {
            let at = if pair {
                (i as f32 - 0.5) * w * 0.47
            } else {
                0.
            };
            let slot = if k.f == Form::Bunk {
                usize::from(y > 0.)
            } else {
                i
            };
            if let Some(sleeper) = k.sleepers[slot] {
                let width = w / n as f32;
                self.occupied(
                    k,
                    if pair { (i as f32 - 0.5) * width } else { 0. },
                    y,
                    width,
                    d,
                    sleeper,
                );
                continue;
            }
            self.pillow(
                [at, y + DECK + 0.075, -z + 0.27],
                [wide, 0.21, 0.44],
                sheet,
                0.36,
            );
            if plump {
                self.pillow(
                    [at, y + DECK + 0.13, -z + 0.36],
                    [wide * 0.92, 0.19, 0.40],
                    c.shade(1.05),
                    0.72,
                );
            }
        }
        if plump && !k.has(Bare) && k.sleepers == [None; 2] {
            if k.has(Bolster) {
                self.part(
                    Solid::Limb,
                    [0., y + DECK + 0.11, -z + 0.55],
                    [0.17, w * 0.55, 0.17],
                    k.accent(1),
                )
                .tilt(QUARTER);
            } else {
                self.cushion(
                    [-0.06, y + DECK + 0.17, -z + 0.50],
                    0.36,
                    k.accent(1),
                    0.55,
                    0.05,
                );
                if pair && k.has(Scatter) {
                    self.cushion(
                        [0.22, y + DECK + 0.14, -z + 0.57],
                        0.29,
                        k.accent(2),
                        0.62,
                        -0.18,
                    );
                }
            }
        }
    }
    fn bedstead(&mut self, k: &Kit) {
        let Kit {
            w,
            d,
            timber,
            cloth,
            s,
            ..
        } = *k;
        let (x, z) = (w * 0.5, d * 0.5);
        let head = k.pick(
            &[
                Tufted, Channel, Panel, Spindle, Iron, Arched, Bookcase, Low, Sleigh, Posts, Tent,
                Racer, Boat, Cloudy, Crowned, Caned, Wing, Slats, Shell, Camel,
            ],
            match s {
                Style::Oak | Style::Simple => Slats,
                Style::Classic => Panel,
                Style::Reed => Caned,
                Style::Studio => Tufted,
                Style::Loft => Low,
                Style::Arc => Channel,
                Style::Deluxe => Posts,
            },
        );
        let soft = matches!(
            head,
            Tufted | Channel | Wing | Shell | Camel | Cloudy | Crowned
        );
        // The frame below the mattress.
        let rail = if soft { cloth } else { timber };
        if !matches!(head, Racer | Boat) {
            self.feet(k, x - 0.07, z - 0.07, 0.20);
            for a in [-1., 1.] {
                self.round([a * (x - 0.018), 0.285, 0.0], [0.045, 0.19, d - 0.05], rail);
            }
            self.round([0., 0.285, z - 0.022], [w, 0.19, 0.045], rail);
            self.block([0., 0.27, 0.], [w - 0.06, 0.10, d - 0.08], rail.shade(0.6));
        }
        let back = -z + 0.035;
        match head {
            Tufted => {
                self.round([0., 0.70, back], [w + 0.02, 1.0, 0.085], cloth);
                self.tufts([0., 0.86, back + 0.052], w - 0.09, 0.56, 0., cloth);
                self.rod([-x, 1.20, back], [x, 1.20, back], 0.09, cloth);
            }
            Channel | Shell => {
                let n = (w / 0.19).round().max(3.) as i32;
                let each = w / n as f32;
                for i in 0..n {
                    let u = (i as f32 + 0.5) / n as f32 * 2. - 1.;
                    let top = if head == Shell {
                        0.92 + 0.40 * (1. - u * u).max(0.).sqrt()
                    } else {
                        1.18
                    };
                    let at = u * w * 0.5;
                    self.pad(
                        [at, (top + 0.24) * 0.5, back + 0.012],
                        [each - 0.002, top - 0.24, 0.12],
                        cloth,
                    );
                }
                self.round(
                    [0., 0.62, back - 0.015],
                    [w - 0.08, 0.72, 0.05],
                    cloth.shade(0.7),
                );
            }
            Camel => {
                self.part(Solid::Arch, [0., 0.76, back], [w + 0.02, 1.08, 0.08], cloth);
                self.part(
                    Solid::Arch,
                    [0., 0.76, back + 0.022],
                    [w - 0.09, 0.96, 0.08],
                    cloth.shade(1.05),
                );
                for i in 0..=22 {
                    let t = PI * i as f32 / 22.;
                    let at = [-(x - 0.02) * t.cos(), 0.80 + 0.47 * t.sin(), back + 0.048];
                    self.orb(at, [0.016, 0.016, 0.012], BRASS);
                }
            }
            Wing => {
                self.round([0., 0.72, back], [w + 0.03, 1.04, 0.09], cloth);
                self.pad(
                    [0., 0.86, back + 0.055],
                    [w - 0.09, 0.66, 0.07],
                    cloth.shade(1.04),
                );
                for a in [-1., 1.] {
                    self.round(
                        [a * (x + 0.012), 0.80, back + 0.12],
                        [0.05, 0.88, 0.26],
                        cloth,
                    );
                }
                self.nails(
                    [-x - 0.01, 1.215, back + 0.05],
                    [x + 0.01, 1.215, back + 0.05],
                    BRASS,
                );
            }
            Panel => {
                for a in [-1., 1.] {
                    self.round([a * (x - 0.01), 0.60, back], [0.075, 1.20, 0.075], timber);
                    self.part(
                        Solid::Urn,
                        [a * (x - 0.01), 1.26, back],
                        [0.075, 0.13, 0.075],
                        timber,
                    );
                    self.round(
                        [a * (x - 0.01), 0.36, z - 0.03],
                        [0.075, 0.72, 0.075],
                        timber,
                    );
                    self.part(
                        Solid::Urn,
                        [a * (x - 0.01), 0.77, z - 0.03],
                        [0.07, 0.10, 0.07],
                        timber,
                    );
                }
                self.round([0., 0.76, back], [w - 0.05, 0.82, 0.035], timber);
                self.round([0., 1.17, back], [w - 0.05, 0.06, 0.06], timber);
                let n = if w > 1.2 { 3 } else { 2 };
                for i in 0..n {
                    let each = (w - 0.10) / n as f32;
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.block(
                        [at, 0.86, back + 0.02],
                        [each - 0.04, 0.50, 0.006],
                        timber.shade(0.7),
                    );
                    self.round(
                        [at, 0.86, back + 0.024],
                        [each - 0.07, 0.46, 0.012],
                        timber.shade(1.08),
                    );
                }
                self.round([0., 0.46, z - 0.03], [w - 0.05, 0.32, 0.035], timber);
                self.round([0., 0.64, z - 0.03], [w - 0.05, 0.04, 0.055], timber);
            }
            Spindle | Iron => {
                let c = if head == Iron { k.trim } else { timber };
                let r = if head == Iron { 0.032 } else { 0.05 };
                for (at, h) in [(back, 1.16), (z - 0.025, 0.74)] {
                    for a in [-1., 1.] {
                        let part = if head == Iron {
                            Solid::Drum
                        } else {
                            Solid::Bobbin
                        };
                        self.part(part, [a * (x - 0.01), h * 0.5, at], [r, h, r], c);
                        self.orb(
                            [a * (x - 0.01), h + 0.022, at],
                            [0.055, 0.06, 0.055],
                            if head == Iron { BRASS.part(2) } else { c },
                        );
                    }
                    if head == Iron {
                        // A bow over the rails, with rings where they meet.
                        self.part(Solid::Bow, [0., h - 0.06, at], [w - 0.04, 0.30, 0.026], c);
                    } else {
                        self.round([0., h - 0.06, at], [w - 0.04, 0.055, 0.032], c);
                    }
                    self.rod([-x, 0.40, at], [x, 0.40, at], r * 0.8, c);
                    if head == Iron {
                        self.rod([-x, h - 0.20, at], [x, h - 0.20, at], 0.022, c);
                    }
                    let n = (w / 0.13).round() as i32;
                    for i in 1..n {
                        let at_x = w * (i as f32 / n as f32 - 0.5);
                        let top = if head == Iron {
                            let u = at_x / (x - 0.02);
                            h - 0.21 + 0.27 * (1. - u * u).max(0.).sqrt()
                        } else {
                            h - 0.08
                        };
                        self.rod(
                            [at_x, 0.40, at],
                            [at_x, top, at],
                            if head == Iron { 0.014 } else { 0.022 },
                            c,
                        );
                        if head == Iron && i % 2 == 0 {
                            self.orb([at_x, h - 0.20, at], [0.04, 0.04, 0.03], BRASS.part(2));
                        }
                    }
                }
            }
            Arched => {
                self.part(
                    Solid::Arch,
                    [0., 0.70, back],
                    [w + 0.01, 1.20, 0.05],
                    timber,
                );
                self.part(
                    Solid::Arch,
                    [0., 0.72, back + 0.02],
                    [w - 0.12, 1.04, 0.03],
                    timber.shade(1.08),
                );
            }
            Bookcase => {
                self.round([0., 0.62, back + 0.05], [w + 0.02, 1.16, 0.17], timber);
                let n = if w > 1.2 { 3 } else { 2 };
                for i in 0..n {
                    let each = (w - 0.04) / n as f32;
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.block(
                        [at, 0.98, back + 0.132],
                        [each - 0.03, 0.32, 0.012],
                        timber.shade(0.4),
                    );
                    self.book_row(
                        at - each * 0.42,
                        0.825,
                        back + 0.075,
                        each * 0.55,
                        0.25,
                        i * 4 + k.seed as usize,
                    );
                }
            }
            Low => {
                self.round([0., 0.55, back], [w + 0.05, 0.62, 0.06], timber);
                self.round([0., 0.18, 0.02], [w + 0.05, 0.05, d - 0.03], timber);
                for a in [-1., 1.] {
                    self.pad(
                        [a * w * 0.25, 0.80, back + 0.06],
                        [w * 0.46, 0.34, 0.09],
                        cloth,
                    )
                    .pitch(-0.12);
                    self.rod(
                        [a * w * 0.25 - 0.1, 0.99, back + 0.03],
                        [a * w * 0.25 + 0.1, 0.99, back + 0.03],
                        0.012,
                        DARK,
                    );
                }
            }
            Sleigh => {
                for (sign, at, h) in [(1., back + 0.05, 1.06), (-1., z - 0.06, 0.78)] {
                    let mut last = vec3(0., 0.2, at);
                    for i in 1..=7 {
                        let t = i as f32 / 7.;
                        let next = vec3(
                            0.,
                            0.2 + (h - 0.2) * t,
                            at + sign * (0.045 * (t * PI).sin() - 0.075 * t * t),
                        );
                        let p = self.span(
                            Solid::Box,
                            last,
                            next,
                            w,
                            0.035,
                            timber.shade(0.95 + 0.06 * t),
                        );
                        p.size.y += 0.01;
                        last = next;
                    }
                    self.tube(
                        [0., h, last.z - sign * 0.02],
                        [0.095, w + 0.03, 0.095],
                        timber,
                    )
                    .tilt(QUARTER);
                    for a in [-1., 1.] {
                        self.tube(
                            [a * (x + 0.016), h, last.z - sign * 0.02],
                            [0.06, 0.012, 0.06],
                            k.metal(),
                        )
                        .tilt(QUARTER);
                    }
                }
            }
            Posts | Tent => {
                let h = 2.18;
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        let at = [a * (x - 0.02), 0., b * (z - 0.035)];
                        self.part(
                            Solid::Turned,
                            [at[0], 0.42, at[2]],
                            [0.105, 0.84, 0.105],
                            timber,
                        );
                        self.part(Solid::Peg, [at[0], 1.46, at[2]], [0.07, 1.26, 0.07], timber)
                            .pitch(PI);
                        self.part(
                            Solid::Urn,
                            [at[0], h - 0.02, at[2]],
                            [0.085, 0.14, 0.085],
                            timber,
                        );
                    }
                    self.round(
                        [a * (x - 0.02), h - 0.07, 0.],
                        [0.05, 0.05, d - 0.07],
                        timber,
                    );
                    self.round(
                        [0., h - 0.07, a * (z - 0.035)],
                        [w - 0.04, 0.05, 0.05],
                        timber,
                    );
                }
                self.round([0., 0.80, back], [w - 0.08, 0.66, 0.05], timber);
                self.pad([0., 0.86, back + 0.04], [w - 0.18, 0.46, 0.06], cloth);
                let veil = k.pale.kind(16);
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        self.part(
                            Solid::Drape,
                            [a * (x - 0.02), 1.18, b * (z - 0.20)],
                            [0.30, 1.86, 0.09],
                            veil,
                        )
                        .turn(QUARTER);
                        self.tube(
                            [a * (x - 0.02), 1.02, b * (z - 0.18)],
                            [0.12, 0.03, 0.22],
                            k.accent(1),
                        );
                    }
                }
                if head == Tent {
                    for i in 0..9 {
                        let at = (i as f32 / 8. - 0.5) * (d - 0.1);
                        let sag = 0.05 * (i as f32 / 8. * TAU).cos();
                        self.round(
                            [0., h - 0.02 + sag * 0.4, at],
                            [w - 0.03, 0.014, (d - 0.1) / 8. + 0.02],
                            veil,
                        );
                    }
                }
                self.round([0., h - 0.115, z - 0.03], [w - 0.05, 0.10, 0.012], cloth);
            }
            Caned => {
                for a in [-1., 1.] {
                    self.round([a * (x - 0.012), 0.58, back], [0.05, 1.16, 0.05], timber);
                    self.round(
                        [a * (x - 0.012), 0.32, z - 0.025],
                        [0.05, 0.64, 0.05],
                        timber,
                    );
                }
                self.round([0., 1.15, back], [w + 0.01, 0.055, 0.05], timber);
                self.round([0., 0.62, back], [w, 0.045, 0.04], timber);
                self.block([0., 0.885, back], [0.035, 0.5, 0.03], timber);
                self.cane([0., 0.885, back], [w - 0.06, 0.49, 0.014], k);
                self.round([0., 0.63, z - 0.025], [w, 0.045, 0.04], timber);
                self.cane([0., 0.50, z - 0.025], [w - 0.06, 0.22, 0.014], k);
            }
            Racer => {
                // A little racing car.
                let c = k.body.kind(4);
                self.round([0., 0.30, 0.02], [w + 0.02, 0.36, d - 0.06], c);
                self.pad([0., 0.33, z - 0.06], [w - 0.03, 0.27, 0.16], c);
                for a in [-1., 1.] {
                    for b in [-0.56, 0.58] {
                        self.tube([a * (x - 0.01), 0.17, b], [0.34, 0.08, 0.34], DARK)
                            .tilt(QUARTER);
                        self.tube([a * (x + 0.022), 0.17, b], [0.19, 0.03, 0.19], CHROME)
                            .tilt(QUARTER);
                    }
                    self.round(
                        [a * (x + 0.012), 0.33, 0.02],
                        [0.012, 0.09, d * 0.42],
                        k.pale.kind(4),
                    );
                    self.orb([a * (x - 0.13), 0.37, z + 0.012], [0.11, 0.10, 0.05], BULB);
                    self.beam(
                        [a * (x - 0.13), 0.5, back + 0.04],
                        [a * (x - 0.13), 0.90, back + 0.02],
                        0.035,
                        DARK,
                    );
                }
                self.round([0., 0.92, back + 0.04], [w + 0.03, 0.03, 0.17], c);
                self.round([0., 0.64, back + 0.03], [w - 0.06, 0.32, 0.05], c);
                self.block([0., 0.28, z + 0.022], [w * 0.42, 0.06, 0.012], DARK);
            }
            Boat => {
                let c = k.body.kind(1);
                for i in 0..4 {
                    let y = 0.14 + i as f32 * 0.105;
                    let out = 0.012 * i as f32 - 0.02;
                    for a in [-1., 1.] {
                        self.round(
                            [a * (x + out), y, -0.08],
                            [0.03, 0.11, d - 0.30],
                            c.shade(0.94 + 0.04 * i as f32),
                        );
                        self.beam(
                            [a * (x + out), y, z - 0.24],
                            [0., y + 0.02, z + 0.03],
                            0.09,
                            c.shade(0.92 + 0.04 * i as f32),
                        )
                        .size
                        .z = 0.03;
                    }
                }
                self.round([0., 0.55, back], [w, 0.86, 0.05], c);
                self.block([0., 0.27, 0.], [w - 0.06, 0.22, d - 0.36], c.shade(0.6));
                self.rod([0., 0.4, z - 0.12], [0., 1.52, z - 0.12], 0.045, timber);
                self.part(
                    Solid::Wedge,
                    [0.005, 1.10, z - 0.42],
                    [0.62, 0.72, 0.012],
                    k.pale,
                )
                .turn(QUARTER);
                self.part(
                    Solid::Wedge,
                    [0., 1.55, z - 0.20],
                    [0.09, 0.15, 0.01],
                    k.accent(0),
                )
                .tilt(-QUARTER)
                .turn(QUARTER);
                self.ring([0., 0.72, back + 0.03], [0.36, 0.05, 0.36], WHITE)
                    .pitch(QUARTER);
            }
            Cloudy => {
                for (px, py, r) in [
                    (-0.30, 0.82, 0.40),
                    (0.30, 0.82, 0.40),
                    (0., 0.97, 0.52),
                    (-0.16, 0.74, 0.42),
                    (0.18, 0.74, 0.42),
                ] {
                    self.tube(
                        [px * w * 1.05, py, back + 0.015],
                        [r * w.min(1.2), 0.075, r * w.min(1.2)],
                        cloth,
                    )
                    .pitch(QUARTER);
                }
                self.round([0., 0.55, back + 0.01], [w - 0.02, 0.5, 0.07], cloth);
                for a in [-1., 1.] {
                    // Two ears make a rabbit of it.
                    if k.has(A) {
                        self.orb([a * 0.13, 1.24, back + 0.01], [0.11, 0.38, 0.05], cloth)
                            .tilt(-a * 0.16);
                        self.orb(
                            [a * 0.13, 1.24, back + 0.03],
                            [0.055, 0.28, 0.03],
                            k.accent(6),
                        )
                        .tilt(-a * 0.16);
                        self.orb([a * 0.10, 0.95, back + 0.055], [0.035, 0.05, 0.02], INK);
                    }
                }
            }
            Crowned => {
                self.part(
                    Solid::Shell,
                    [0., 0.76, back + 0.02],
                    [0.1, 0.1, 0.1],
                    cloth,
                );
                for i in 0..9 {
                    let t = PI * (i as f32 + 0.5) / 9.;
                    let tip = [(x + 0.01) * -t.cos(), 0.52 + 0.74 * t.sin(), back + 0.02];
                    self.span(Solid::Limb, [0., 0.42, back + 0.02], tip, 0.20, 0.09, cloth);
                }
                self.orb([0., 0.62, back + 0.07], [0.11, 0.11, 0.06], BRASS);
            }
            _ => {
                for a in [-1., 1.] {
                    self.round([a * (x - 0.01), 0.55, back], [0.06, 1.10, 0.06], timber);
                    self.round(
                        [a * (x - 0.01), 0.28, z - 0.025],
                        [0.06, 0.56, 0.06],
                        timber,
                    );
                }
                for (i, h) in [0.10, 0.09, 0.09].into_iter().enumerate() {
                    self.round(
                        [0., 1.03 - i as f32 * 0.15, back],
                        [w - 0.04, h, 0.028],
                        timber,
                    );
                }
                self.round([0., 0.50, z - 0.025], [w - 0.04, 0.09, 0.028], timber);
            }
        }
        self.bedding(
            k,
            w - 0.06,
            d - 0.05,
            0.,
            !matches!(k.s, Style::Simple) && !matches!(head, Racer | Boat),
        );
    }
    fn bunk(&mut self, k: &Kit) {
        let Kit { w, d, timber, .. } = *k;
        let (x, z) = (w * 0.5, d * 0.5);
        let paint = k.body.kind(1);
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                self.round(
                    [a * (x - 0.03), 1.0, b * (z - 0.03)],
                    [0.07, 2.0, 0.07],
                    timber,
                );
                self.orb(
                    [a * (x - 0.03), 2.01, b * (z - 0.03)],
                    [0.07, 0.05, 0.07],
                    timber,
                );
            }
        }
        for deck in 0..2 {
            let y = deck as f32 * LIFT;
            for a in [-1., 1.] {
                self.round(
                    [a * (x - 0.02), y + 0.32, 0.],
                    [0.032, 0.18, d - 0.08],
                    timber,
                );
                for n in 0..3 {
                    self.round(
                        [0., y + 0.55 + n as f32 * 0.12, a * (z - 0.03)],
                        [w - 0.10, 0.075, 0.022],
                        timber,
                    );
                }
            }
            for n in 0..7 {
                self.block(
                    [0., y + 0.30, (n as f32 / 6. - 0.5) * (d - 0.2)],
                    [w - 0.05, 0.02, 0.07],
                    timber.shade(0.75),
                );
            }
            self.bedding(k, w - 0.09, d - 0.09, y, false);
        }
        for a in [-1., 1.] {
            // Rails to keep a sleeper in.
            let long = if a > 0. { d - 0.62 } else { d - 0.08 };
            for y in [1.80, 1.92] {
                self.round(
                    [a * (x - 0.02), y, if a > 0. { -0.26 } else { 0. }],
                    [0.026, 0.065, long],
                    timber,
                );
            }
        }
        if k.has(Drawers) || k.s == Style::Studio {
            for a in [-0.5, 0.5] {
                let from = self.parts.len();
                self.drawer(k, [a * d * 0.45, 0.13, x - 0.012], d * 0.42, 0.18, paint);
                self.transform(from, Vec3::ZERO, yaw(-QUARTER), Vec3::ZERO);
            }
            self.block([0., 0.13, 0.], [w - 0.06, 0.19, d - 0.12], paint.shade(0.7));
        }
        // The ladder hooks over the upper rail.
        for a in [-1., 1.] {
            self.beam(
                [a * 0.17, 0.01, z + 0.025],
                [a * 0.17, 1.90, z + 0.008],
                0.036,
                timber,
            );
        }
        for n in 0..6 {
            self.rod(
                [-0.17, 0.24 + n as f32 * 0.28, z + 0.026],
                [0.17, 0.24 + n as f32 * 0.28, z + 0.026],
                0.032,
                k.accent(0).kind(1),
            );
        }
        if k.has(Tent) {
            for a in [-1., 1.] {
                self.beam([a * (x + 0.01), 2.02, 0.], [0., 2.48, 0.], 0.02, paint)
                    .size
                    .z = d - 0.04;
            }
            self.part(
                Solid::Wedge,
                [0., 2.24, -z + 0.03],
                [w, 0.46, 0.03],
                paint.shade(0.85),
            );
        }
    }
    /// Drawn lengthways like a bed, then turned with its back to the wall.
    fn daybed(&mut self, k: &Kit) {
        let (w, d) = (k.d, k.w);
        let Kit { timber, cloth, .. } = *k;
        let (x, z) = (w * 0.5, d * 0.5);
        self.feet(k, x - 0.06, z - 0.06, 0.20);
        self.round([0., 0.28, 0.], [w - 0.02, 0.16, d - 0.03], timber);
        let style = k.pick(
            &[Caned, Iron, Tufted, Rolled, Spindle, Panel, Channel],
            Panel,
        );
        let soft = matches!(style, Tufted | Rolled | Channel);
        let c = match style {
            Iron => k.trim,
            _ if soft => cloth,
            _ => timber,
        };
        for b in [-1., 1.] {
            let at = b * (z - 0.035);
            match style {
                Caned => {
                    self.round([0., 0.92, at], [w, 0.05, 0.045], c);
                    self.cane([0., 0.65, at], [w - 0.06, 0.49, 0.016], k);
                    for a in [-1., 1.] {
                        self.round([a * (x - 0.02), 0.62, at], [0.045, 0.64, 0.045], c);
                    }
                }
                Iron | Spindle => {
                    self.part(Solid::Bow, [0., 0.72, at], [w - 0.02, 0.56, 0.028], c);
                    for i in 1..7 {
                        let u = i as f32 / 7. * 2. - 1.;
                        self.rod(
                            [u * (x - 0.02), 0.34, at],
                            [u * (x - 0.02), 0.44 + 0.55 * (1. - u * u).sqrt(), at],
                            0.016,
                            c,
                        );
                    }
                }
                Rolled | Tufted | Channel => {
                    self.round([0., 0.55, at], [w - 0.01, 0.54, 0.09], c);
                    self.tube([0., 0.83, at], [0.15, w, 0.15], c).tilt(QUARTER);
                }
                _ => {
                    self.round([0., 0.62, at], [w, 0.60, 0.05], c);
                    self.block(
                        [0., 0.68, at - b * 0.026],
                        [w - 0.12, 0.36, 0.006],
                        c.shade(0.82),
                    );
                }
            }
        }
        // The long back.
        let at = x - 0.035;
        match style {
            Caned => {
                self.round([at, 0.92, 0.], [0.045, 0.05, d], c);
                let p = self.cane_at([at, 0.65, 0.], [0.016, 0.49, d - 0.1]);
                p.paint = p.paint.part(2);
            }
            Iron | Spindle => {
                self.rod([at, 0.86, -z + 0.03], [at, 0.86, z - 0.03], 0.03, c);
                for i in 1..16 {
                    let v = (i as f32 / 16. - 0.5) * (d - 0.06);
                    self.rod([at, 0.34, v], [at, 0.86, v], 0.014, c);
                }
            }
            Rolled | Tufted | Channel => {
                self.round([at, 0.60, 0.], [0.09, 0.56, d - 0.1], c);
                self.tube([at, 0.88, 0.], [0.12, d - 0.1, 0.12], c)
                    .pitch(QUARTER);
            }
            _ => {
                self.round([at, 0.60, 0.], [0.05, 0.54, d], c);
                self.block(
                    [at - 0.026, 0.66, 0.],
                    [0.006, 0.34, d - 0.14],
                    c.shade(0.82),
                );
            }
        }
        // Made up as a sofa: a flat cover and a row of cushions.
        self.round(
            [-0.04, 0.455, 0.],
            [w - 0.13, 0.22, d - 0.14],
            k.pale.shade(0.97),
        );
        self.pad([-0.045, 0.545, 0.], [w - 0.11, 0.075, d - 0.13], cloth);
        self.round(
            [-x + 0.008, 0.48, 0.],
            [0.018, 0.15, d - 0.15],
            cloth.shade(0.96),
        );
        if let Some(sleeper) = k.sleepers[0] {
            self.occupied(k, -0.035, 0., w - 0.10, d - 0.10, sleeper);
            return;
        }
        let n = 4;
        for i in 0..n {
            let v = (i as f32 + 0.5 - n as f32 * 0.5) * (d - 0.26) / n as f32;
            let c = if i % 2 == 0 {
                k.accent(i as u32)
            } else {
                k.pale
            };
            let from = self.parts.len();
            self.cushion([0., 0., 0.], 0.41, c, 0.24, 0.05 - 0.03 * i as f32);
            self.transform(from, Vec3::ZERO, yaw(QUARTER), vec3(x - 0.21, 0.76, v));
        }
        self.pillow(
            [-0.06, 0.64, -z + 0.27],
            [w * 0.72, 0.17, 0.36],
            k.pale,
            0.42,
        );
    }
    fn cane_at(&mut self, at: [f32; 3], size: [f32; 3]) -> &mut Part {
        let p = self.block(at, size, Paint(0xd9b67e, 20));
        p.extra = 22.;
        p
    }
}
