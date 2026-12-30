//! Toys, games and exercise.
use super::*;
use Cut::*;

const TOYS: [u8; 6] = [27, 25, 10, 28, 4, 20];

impl Model {
    pub(super) fn kids(&mut self, k: Kit) {
        use Form as F;
        let Kit {
            body,
            timber,
            f,
            w,
            d,
            ..
        } = k;
        let toy = |i: usize| finish(TOYS[i % 6]).kind(4);
        match f {
            F::Teddy => {
                let fur = k.cloth;
                let pale = fur.shade(1.22);
                match k.pick(&[A, B, C, D, E], A) {
                    B => {
                        // A rabbit with long ears.
                        self.orb([0., 0.12, 0.], [0.19, 0.24, 0.17], fur);
                        self.orb([0., 0.29, 0.01], [0.18, 0.17, 0.16], fur);
                        self.orb([0., 0.11, 0.045], [0.12, 0.16, 0.10], pale);
                        for s in [-1., 1.] {
                            self.orb([s * 0.05, 0.44, -0.01], [0.055, 0.20, 0.035], fur)
                                .tilt(-s * 0.16);
                            self.orb([s * 0.05, 0.44, 0.005], [0.03, 0.15, 0.02], finish(22))
                                .tilt(-s * 0.16);
                            self.orb([s * 0.07, 0.04, 0.09], [0.07, 0.07, 0.14], fur);
                            self.orb([s * 0.10, 0.14, 0.05], [0.06, 0.12, 0.07], fur)
                                .tilt(s * 0.5);
                        }
                    }
                    C => {
                        // An elephant.
                        self.orb([0., 0.13, 0.], [0.24, 0.26, 0.22], fur);
                        self.orb([0., 0.30, 0.02], [0.21, 0.19, 0.18], fur);
                        for s in [-1., 1.] {
                            self.orb(
                                [s * 0.135, 0.31, -0.01],
                                [0.14, 0.16, 0.03],
                                fur.shade(0.92),
                            );
                            self.orb([s * 0.135, 0.31, 0.006], [0.09, 0.11, 0.02], finish(22));
                            self.orb([s * 0.08, 0.04, 0.08], [0.09, 0.08, 0.14], fur);
                        }
                        self.span(
                            Solid::Limb,
                            [0., 0.28, 0.10],
                            [0., 0.17, 0.15],
                            0.05,
                            0.05,
                            fur,
                        );
                        self.span(
                            Solid::Limb,
                            [0., 0.17, 0.15],
                            [0., 0.19, 0.20],
                            0.04,
                            0.04,
                            fur,
                        );
                    }
                    D => {
                        // A dinosaur with a crest of felt.
                        self.orb([0., 0.13, -0.02], [0.19, 0.24, 0.22], fur);
                        self.orb([0., 0.12, 0.05], [0.13, 0.17, 0.12], pale);
                        self.orb([0., 0.32, 0.05], [0.15, 0.14, 0.20], fur);
                        self.span(
                            Solid::Cone,
                            [0., 0.08, -0.08],
                            [0., 0.05, -0.18],
                            0.13,
                            0.13,
                            fur,
                        );
                        for i in 0..5 {
                            let t = i as f32 / 4.;
                            self.part(
                                Solid::Wedge,
                                [0., 0.41 - 0.26 * t, -0.03 - 0.10 * (t * 2.6).sin()],
                                [0.06, 0.06, 0.03],
                                k.accent(1),
                            )
                            .pitch(-0.4 - t)
                            .turn(QUARTER);
                        }
                        for s in [-1., 1.] {
                            self.orb([s * 0.07, 0.035, 0.07], [0.08, 0.07, 0.13], fur);
                            self.orb([s * 0.09, 0.19, 0.08], [0.04, 0.05, 0.09], fur);
                        }
                    }
                    _ => {
                        self.orb([0., 0.13, 0.], [0.22, 0.25, 0.19], fur);
                        self.orb([0., 0.12, 0.05], [0.14, 0.17, 0.11], pale);
                        self.orb([0., 0.31, 0.01], [0.21, 0.195, 0.185], fur);
                        for s in [-1., 1.] {
                            self.orb([s * 0.085, 0.395, 0.], [0.08, 0.08, 0.05], fur);
                            self.orb([s * 0.085, 0.393, 0.016], [0.045, 0.045, 0.03], pale);
                            self.orb([s * 0.085, 0.04, 0.09], [0.09, 0.085, 0.16], fur);
                            self.orb([s * 0.085, 0.045, 0.168], [0.06, 0.06, 0.012], pale);
                            self.orb([s * 0.12, 0.17, 0.045], [0.075, 0.14, 0.08], fur)
                                .tilt(s * 0.55);
                        }
                        self.orb([0., 0.285, 0.09], [0.095, 0.075, 0.07], pale);
                        self.orb([0., 0.305, 0.122], [0.03, 0.02, 0.018], INK);
                    }
                }
                let e = if k.has(D) { 0.115 } else { 0.092 };
                for s in [-1., 1.] {
                    self.orb([s * 0.045, 0.335, e], [0.020, 0.024, 0.014], BLACK);
                }
                if k.has(A) || k.has(B) {
                    // A ribbon round the neck.
                    self.ring([0., 0.225, 0.01], [0.15, 0.025, 0.14], k.accent(0));
                    for s in [-1., 1.] {
                        self.part(
                            Solid::Pillow,
                            [s * 0.035, 0.222, 0.095],
                            [0.06, 0.045, 0.02],
                            k.accent(0),
                        )
                        .tilt(s * 0.3);
                    }
                }
            }
            F::Dollhouse => {
                let h = 0.66;
                let deep = d - 0.04;
                let outer = body.kind(1);
                self.block(
                    [0., h * 0.5 + 0.02, -deep * 0.5 + 0.01],
                    [w, h, 0.02],
                    outer,
                );
                for x in [-w * 0.5 + 0.01, -0.02, w * 0.5 - 0.01] {
                    self.block([x, h * 0.5 + 0.02, 0.], [0.018, h, deep], outer);
                }
                for y in [0.02, 0.34, h + 0.02] {
                    self.block([0., y, 0.], [w, 0.018, deep], timber);
                }
                for (i, (x, y)) in [(-0.25, 0.18), (0.24, 0.18), (-0.25, 0.50), (0.24, 0.50)]
                    .into_iter()
                    .enumerate()
                {
                    self.block(
                        [x * w, y, -deep * 0.5 + 0.022],
                        [w * 0.46, 0.30, 0.004],
                        [k.accent(0), k.pale, k.accent(1), k.accent(2)][i].shade(1.15),
                    );
                }
                for s in [-1., 1.] {
                    let run = vec3(s * (w * 0.5 + 0.03), 0.24 - 0.50, 0.);
                    self.block(
                        [s * w * 0.255, h + 0.155, 0.],
                        [run.length(), 0.022, deep + 0.05],
                        body.shade(0.66).kind(0),
                    )
                    .tilt(-s * 0.26f32.atan2(w * 0.5 + 0.03));
                }
                self.part(
                    Solid::Wedge,
                    [0., h + 0.15, -deep * 0.5 + 0.012],
                    [w, 0.26, 0.016],
                    outer,
                );
                self.block(
                    [w * 0.24, h + 0.27, 0.],
                    [0.07, 0.20, 0.07],
                    Paint(0x9a4b3a, 0),
                );
                // Furniture for people a hand tall.
                self.round(
                    [-w * 0.30, 0.065, 0.],
                    [0.17, 0.06, 0.08],
                    finish(20).kind(2),
                );
                self.round(
                    [-w * 0.30, 0.10, -0.035],
                    [0.17, 0.07, 0.02],
                    finish(20).kind(2),
                );
                self.tube([w * 0.20, 0.10, 0.], [0.12, 0.010, 0.12], timber);
                self.tube([w * 0.20, 0.06, 0.], [0.02, 0.08, 0.02], timber);
                self.round(
                    [-w * 0.28, 0.385, 0.],
                    [0.11, 0.06, 0.17],
                    finish(23).kind(2),
                );
                self.round([-w * 0.28, 0.42, -0.075], [0.11, 0.09, 0.012], timber);
                self.round(
                    [w * 0.34, 0.42, -0.04],
                    [0.09, 0.15, 0.05],
                    finish(13).kind(1),
                );
                self.orb([w * 0.10, 0.41, 0.03], [0.04, 0.05, 0.04], finish(22));
                self.span(
                    Solid::Cone,
                    [w * 0.10, 0.355, 0.03],
                    [w * 0.10, 0.41, 0.03],
                    0.055,
                    0.055,
                    finish(27),
                );
            }
            F::Horse => {
                let coat = body.kind(1);
                for v in [-1., 1.] {
                    for i in 0..6 {
                        let at = |i: f32| {
                            let t = (i / 6. - 0.5) * 1.3;
                            [0.70 * t.sin() * w, 0.02 + 0.55 * (1. - t.cos()), v * 0.13]
                        };
                        self.beam(at(i as f32), at(i as f32 + 1.), 0.036, timber);
                    }
                    for s in [-1., 1.] {
                        self.span(
                            Solid::Limb,
                            [s * 0.25, 0.06, v * 0.13],
                            [s * 0.16, 0.40, v * 0.07],
                            0.07,
                            0.07,
                            coat,
                        );
                        self.orb([s * 0.25, 0.065, v * 0.13], [0.07, 0.05, 0.06], DARK);
                    }
                }
                for s in [-0.24, 0.24] {
                    self.rod([s, 0.055, -0.13], [s, 0.055, 0.13], 0.024, timber);
                }
                self.orb([0., 0.45, 0.], [0.54, 0.24, 0.22], coat);
                self.span(
                    Solid::Limb,
                    [0.18, 0.46, 0.],
                    [0.32, 0.74, 0.],
                    0.15,
                    0.12,
                    coat,
                );
                self.span(
                    Solid::Limb,
                    [0.29, 0.77, 0.],
                    [0.45, 0.66, 0.],
                    0.12,
                    0.10,
                    coat,
                );
                for a in [-1., 1.] {
                    self.part(
                        Solid::Cone,
                        [0.28, 0.85, a * 0.035],
                        [0.035, 0.08, 0.03],
                        coat,
                    );
                    self.orb([0.36, 0.755, a * 0.048], [0.024; 3], BLACK);
                }
                for i in 0..7 {
                    let t = i as f32 / 6.;
                    self.part(
                        Solid::Pillow,
                        [0.26 - 0.16 * t, 0.83 - 0.27 * t, 0.],
                        [0.10, 0.10, 0.05],
                        k.accent(0),
                    )
                    .tilt(0.5);
                }
                self.span(
                    Solid::Limb,
                    [-0.25, 0.48, 0.],
                    [-0.36, 0.28, 0.],
                    0.07,
                    0.07,
                    k.accent(0),
                );
                self.pad([0., 0.57, 0.], [0.24, 0.06, 0.20], finish(27).kind(6));
                self.rod([0.30, 0.70, -0.12], [0.30, 0.70, 0.12], 0.022, timber);
            }
            F::Train => {
                self.feet(&k, w * 0.5 - 0.08, d * 0.5 - 0.08, 0.36);
                self.round([0., 0.38, 0.], [w, 0.045, d], Paint(0x6f9a52, 2));
                for a in [-1., 1.] {
                    self.round([0., 0.40, a * (d * 0.5 - 0.012)], [w, 0.075, 0.024], timber);
                    self.round([a * (w * 0.5 - 0.012), 0.40, 0.], [0.024, 0.075, d], timber);
                }
                let (rx, rz) = (w * 0.38, d * 0.33);
                for i in 0..36 {
                    let t = TAU * i as f32 / 36.;
                    self.block(
                        [rx * t.cos(), 0.408, rz * t.sin()],
                        [0.09, 0.008, 0.02],
                        WALNUT,
                    )
                    .turn(t);
                }
                for s in [0.965, 1.035] {
                    self.ring([0., 0.414, 0.], [2. * rx * s, 0.008, 2. * rz * s], CHROME);
                }
                for j in 0..4 {
                    let t = 0.6 + j as f32 * 0.32;
                    let at = vec3(rx * t.cos(), 0.42, rz * t.sin());
                    let from = self.parts.len();
                    let c = toy(j);
                    if j == 0 {
                        self.tube([0., 0.055, 0.02], [0.06, 0.12, 0.06], c)
                            .pitch(QUARTER);
                        self.round([0., 0.065, -0.055], [0.075, 0.10, 0.06], c);
                        self.tube([0., 0.105, 0.055], [0.022, 0.05, 0.022], DARK);
                        self.round([0., 0.12, -0.055], [0.085, 0.012, 0.07], DARK);
                    } else {
                        self.round([0., 0.05, 0.], [0.075, 0.075, 0.14], c);
                        self.round([0., 0.092, 0.], [0.082, 0.012, 0.15], DARK);
                    }
                    for a in [-1., 1.] {
                        for b in [-0.042, 0.042] {
                            self.tube([a * 0.036, 0.018, b], [0.036, 0.012, 0.036], BLACK)
                                .tilt(QUARTER);
                        }
                    }
                    self.transform(from, Vec3::ZERO, yaw(t), at);
                }
                // A village inside the loop.
                for (x, z, c) in [(-0.15, 0.05, 27), (0.02, -0.10, 14), (0.20, 0.08, 4)] {
                    self.round([x, 0.44, z], [0.11, 0.08, 0.09], finish(19).kind(1));
                    self.part(
                        Solid::Wedge,
                        [x, 0.505, z],
                        [0.13, 0.055, 0.10],
                        finish(c).kind(4),
                    );
                }
                for i in 0..6 {
                    let (x, z) = (
                        (k.chance(i) - 0.5) * w * 0.5,
                        (k.chance(i + 9) - 0.5) * d * 0.4,
                    );
                    self.part(Solid::Cone, [x, 0.46, z], [0.07, 0.12, 0.07], LEAF);
                }
            }
            F::Slide => {
                let c = body.kind(4);
                let (top, foot) = (vec3(0., 0.98, -0.42), vec3(0., 0.13, d * 0.5 - 0.10));
                // A chute with raised sides which runs out flat.
                let p = self.span(Solid::Box, top, foot, 0.44, 0.03, c);
                p.rot = Quat::from_rotation_x((foot.z - top.z).atan2(foot.y - top.y) - PI)
                    * Quat::IDENTITY;
                let along = foot - top;
                let turn = Quat::from_rotation_x((-along.y).atan2(along.z));
                self.parts.pop();
                for (x, w, h, y) in [
                    (0., 0.46, 0.03, 0.),
                    (-0.23, 0.04, 0.15, 0.06),
                    (0.23, 0.04, 0.15, 0.06),
                ] {
                    let p = self.round(
                        ((top + foot) * 0.5 + turn * vec3(x, y, 0.)).to_array(),
                        [w, h, along.length()],
                        if x == 0. { c } else { c.shade(0.88) },
                    );
                    p.rot = turn;
                }
                self.round([0., 0.115, foot.z + 0.05], [0.46, 0.03, 0.22], c);
                self.round([0., 0.96, -0.58], [0.60, 0.04, 0.36], timber);
                for a in [-1., 1.] {
                    for z in [-0.74, -0.42] {
                        self.round([a * 0.28, 0.75, z], [0.055, 1.50, 0.055], timber);
                    }
                    for y in [1.18, 1.38] {
                        self.round(
                            [a * 0.28, y, -0.58],
                            [0.035, 0.05, 0.36],
                            k.accent(1).kind(4),
                        );
                    }
                    self.beam(
                        [a * 0.24, 0., -d * 0.5 + 0.02],
                        [a * 0.24, 0.96, -0.76],
                        0.045,
                        timber,
                    );
                    self.rod([a * 0.20, 0., 0.20], [a * 0.20, 0.52, 0.18], 0.035, k.trim);
                }
                for n in 0..4 {
                    let t = (n as f32 + 0.8) / 4.6;
                    self.rod(
                        [-0.24, t * 0.96, -d * 0.5 + 0.02 + t * (d * 0.5 - 0.78)],
                        [0.24, t * 0.96, -d * 0.5 + 0.02 + t * (d * 0.5 - 0.78)],
                        0.04,
                        toy(n),
                    );
                }
                self.part(Solid::Wedge, [0., 1.64, -0.76], [0.72, 0.30, 0.02], k.cloth);
                for s in [-1., 1.] {
                    self.block([s * 0.18, 1.64, -0.58], [0.47, 0.014, 0.42], k.cloth)
                        .tilt(-s * 0.695);
                }
            }
            F::Swing => {
                let (sx, high) = (w * 0.5 - 0.06, 1.98);
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        self.beam(
                            [a * sx, 0., b * (d * 0.5 - 0.10)],
                            [a * (sx - 0.05), high, 0.],
                            0.075,
                            timber,
                        );
                    }
                    self.beam(
                        [a * (sx - 0.02), 0.85, -(d * 0.27)],
                        [a * (sx - 0.02), 0.85, d * 0.27],
                        0.05,
                        timber,
                    );
                }
                self.beam([-sx, high, 0.], [sx, high, 0.], 0.09, timber);
                let seats = if w > 1.7 { 2 } else { 1 };
                for i in 0..seats {
                    let at = if seats == 2 {
                        (i as f32 - 0.5) * 0.76
                    } else {
                        0.
                    };
                    for a in [-1., 1.] {
                        for j in 0..18 {
                            let y = 0.49 + j as f32 * 0.083;
                            self.part(
                                Solid::Loop,
                                [at + a * 0.22, y, 0.],
                                [0.026, 0.008, 0.085],
                                CHROME,
                            )
                            .pitch(QUARTER)
                            .turn(if j % 2 == 0 {
                                QUARTER
                            } else {
                                0.
                            });
                        }
                    }
                    if k.has(Tent) || i == 1 && !k.has(Bare) {
                        self.part(
                            Solid::Basin,
                            [at, 0.52, 0.],
                            [0.40, 0.24, 0.34],
                            body.kind(4),
                        );
                    } else {
                        self.round([at, 0.475, 0.], [0.48, 0.03, 0.20], body.kind(4));
                    }
                }
            }
            _ => match k.pick(&[Stack, Cubes, Ring, Tall], Cubes) {
                Ring => {
                    // Rings of every colour on a peg.
                    for a in 0..2 {
                        let at = a as f32 * 0.42 - 0.20;
                        self.tube([at, 0.02, 0.], [0.34, 0.04, 0.34], timber);
                        self.tube([at, 0.22, 0.], [0.03, 0.40, 0.03], timber);
                        for i in 0..5 {
                            let r = 0.32 - 0.045 * i as f32;
                            self.part(
                                Solid::Donut,
                                [at, 0.075 + i as f32 * 0.065, 0.],
                                [r, 0.07, r],
                                toy(i + a * 2),
                            );
                        }
                        self.orb([at, 0.43, 0.], [0.08; 3], toy(3 + a));
                    }
                }
                Tall => {
                    // Bricks which became a castle.
                    for (x, h) in [(-0.27, 3), (0.27, 3), (0., 2)] {
                        for j in 0..h {
                            self.round(
                                [x, 0.075 + j as f32 * 0.15, 0.],
                                [0.15, 0.148, 0.15],
                                toy(j + (x * 10.) as i32 as usize % 5),
                            );
                        }
                        self.part(
                            Solid::Cone,
                            [x, h as f32 * 0.15 + 0.08, 0.],
                            [0.18, 0.16, 0.18],
                            body.kind(4),
                        );
                    }
                    self.part(Solid::Arch, [0., 0.10, 0.09], [0.12, 0.16, 0.03], BLACK);
                    for x in [-0.135, 0.135] {
                        self.round([x, 0.11, 0.], [0.12, 0.22, 0.08], toy(1));
                    }
                }
                _ => {
                    for i in 0..3 {
                        for j in 0..(3 - i) {
                            let x = (j as f32 - (2 - i) as f32 * 0.5) * 0.17 - 0.06;
                            let c = toy(i * 2 + j);
                            self.round(
                                [x, 0.08 + i as f32 * 0.16, -0.10],
                                [0.158, 0.158, 0.158],
                                c,
                            )
                            .turn(0.1 * (i + j) as f32);
                            self.round(
                                [x, 0.08 + i as f32 * 0.16, -0.10],
                                [0.11, 0.11, 0.162],
                                k.pale.kind(1),
                            )
                            .turn(0.1 * (i + j) as f32);
                        }
                    }
                    self.part(Solid::Wedge, [0.24, 0.07, 0.16], [0.18, 0.14, 0.12], toy(0))
                        .turn(0.5);
                    self.tube([0.05, 0.05, 0.20], [0.10, 0.10, 0.10], toy(3));
                    self.part(Solid::Bow, [-0.24, 0.07, 0.18], [0.22, 0.14, 0.10], toy(4))
                        .turn(-0.3);
                    self.orb([0.30, 0.09, -0.12], [0.18; 3], toy(5));
                    self.ring([0.30, 0.09, -0.12], [0.182, 0.03, 0.182], WHITE);
                }
            },
        }
    }

    pub(super) fn sport(&mut self, k: Kit) {
        let Kit {
            w,
            d,
            body,
            trim,
            f,
            timber,
            ..
        } = k;
        match f {
            Form::Hoop => {
                self.round([0., 0.09, -0.46], [0.72, 0.18, 0.46], INK);
                for a in [-1., 1.] {
                    self.part(
                        Solid::Donut,
                        [a * 0.30, 0.07, -0.22],
                        [0.12, 0.05, 0.12],
                        DARK,
                    )
                    .tilt(QUARTER);
                }
                self.block([0., 1.20, -0.50], [0.09, 2.2, 0.09], trim);
                self.beam([0., 2.05, -0.50], [0., 2.18, -0.36], 0.06, trim);
                self.round(
                    [0., 2.34, -0.34],
                    [w * 0.80, 0.80, 0.03],
                    Paint(0xe9eeee, 4),
                );
                for (s, h, c) in [(w * 0.80, 0.80, body), (0.50, 0.36, body)] {
                    let y = if h > 0.5 { 2.34 } else { 2.24 };
                    for a in [-1., 1.] {
                        self.block([a * (s * 0.5 - 0.016), y, -0.322], [0.032, h, 0.006], c);
                        self.block(
                            [0., y + a * (h * 0.5 - 0.016), -0.322],
                            [s, 0.032, 0.006],
                            c,
                        );
                    }
                }
                let rim = [0., 2.07, -0.07];
                self.ring(rim, [0.46, 0.024, 0.46], Paint(0xe95820, 4));
                self.block([0., 2.07, -0.31], [0.12, 0.03, 0.05], Paint(0xe95820, 4));
                for n in 0..12 {
                    let t = |i: f32| TAU * i / 12.;
                    let n = n as f32;
                    for (a, b, r1, r2, y1, y2) in [
                        (0., 0.5, 0.225, 0.19, 2.06, 1.93),
                        (0.5, 0., 0.19, 0.15, 1.93, 1.80),
                        (0.5, 1., 0.19, 0.225, 1.93, 2.06),
                        (0., 0.5, 0.15, 0.19, 1.80, 1.93),
                    ] {
                        self.rod(
                            [r1 * t(n + a).cos(), y1, rim[2] + r1 * t(n + a).sin()],
                            [r2 * t(n + b).cos(), y2, rim[2] + r2 * t(n + b).sin()],
                            0.006,
                            WHITE,
                        );
                    }
                }
                self.orb([0.42, 0.12, 0.35], [0.24; 3], Paint(0xd9722e, 2));
                for q in [0., QUARTER] {
                    self.ring([0.42, 0.12, 0.35], [0.242, 0.005, 0.242], BLACK)
                        .tilt(q);
                }
            }
            Form::Bike => {
                // The rider looks towards -Z.
                let c = body.kind(4);
                for (z, wide) in [(-0.52, 0.52), (0.46, 0.46)] {
                    self.round([0., 0.04, z], [wide, 0.05, 0.08], INK);
                    for a in [-1., 1.] {
                        self.tube([a * wide * 0.5, 0.035, z], [0.07, 0.04, 0.07], DARK)
                            .tilt(QUARTER);
                    }
                }
                self.beam([0., 0.07, 0.46], [0., 0.36, 0.02], 0.065, c);
                self.beam([0., 0.07, -0.52], [0., 0.40, -0.30], 0.065, c);
                self.beam([0., 0.38, -0.34], [0., 0.38, 0.06], 0.075, c);
                self.tube([0., 0.36, -0.36], [0.46, 0.05, 0.46], CHROME)
                    .tilt(QUARTER);
                self.tube([0., 0.36, -0.36], [0.36, 0.056, 0.36], INK)
                    .tilt(QUARTER);
                self.rod([0., 0.36, 0.04], [0., 0.78, 0.12], 0.045, CHROME);
                self.pad([0., 0.808, 0.10], [0.20, 0.07, 0.26], DARK);
                self.rod([0., 0.38, -0.32], [0., 1.06, -0.42], 0.045, CHROME);
                self.rod([-0.22, 1.08, -0.42], [0.22, 1.08, -0.42], 0.030, DARK);
                for a in [-1., 1.] {
                    self.rod(
                        [a * 0.21, 1.08, -0.42],
                        [a * 0.21, 1.13, -0.56],
                        0.032,
                        DARK,
                    );
                    let t = if a > 0. { 0.10 } else { -0.10 };
                    self.rod([a * 0.06, 0.34, 0.], [a * 0.09, 0.34 + t, t], 0.022, CHROME);
                    self.round([a * 0.14, 0.34 + t, t], [0.10, 0.025, 0.07], DARK);
                }
                self.tube([0., 0.34, 0.], [0.17, 0.02, 0.17], CHROME)
                    .tilt(QUARTER);
                self.round([0., 1.18, -0.47], [0.20, 0.14, 0.02], INK)
                    .pitch(0.35);
                self.block(
                    [0., 1.18, -0.458],
                    [0.17, 0.11, 0.004],
                    if k.on { Paint(0x7fd0ff, 7) } else { BLACK },
                )
                .pitch(0.35);
                self.tube([0.09, 0.62, -0.20], [0.06, 0.18, 0.06], k.accent(1).kind(4));
            }
            Form::Treadmill => {
                let incline = k.s == Style::Deluxe;
                let angle = if incline { 0.112 } else { 0. };
                let rise = if incline { 0.10 } else { 0. };
                let deck = self.parts.len();
                self.round([0., 0.11, 0.02], [w - 0.02, 0.16, d - 0.05], DARK);
                self.round([0., 0.214, 0.10], [w - 0.24, 0.02, d - 0.26], INK);
                for a in [-1., 1.] {
                    self.round(
                        [a * (w * 0.5 - 0.07), 0.205, 0.08],
                        [0.11, 0.05, d - 0.20],
                        body.kind(4),
                    );
                }
                self.pad(
                    [0., 0.23, -d * 0.5 + 0.17],
                    [w - 0.03, 0.18, 0.30],
                    body.kind(4),
                );
                for z in [-0.4, 0.0, 0.4] {
                    self.block(
                        [0., 0.2245, z + 0.1],
                        [w - 0.26, 0.001, 0.008],
                        CHROME.shade(0.6),
                    );
                }
                if incline {
                    self.transform(
                        deck,
                        Vec3::ZERO,
                        Quat::from_rotation_x(angle),
                        Vec3::Y * rise,
                    );
                    self.round([0., 0.125, -d * 0.5 + 0.15], [w - 0.015, 0.25, 0.20], INK);
                    for a in [-1., 1.] {
                        self.tube(
                            [a * (w * 0.5 - 0.065), 1.184, -d * 0.5 + 0.27],
                            [0.103, 0.174, 0.103],
                            body.kind(3),
                        );
                    }
                }
                for a in [-1., 1.] {
                    self.beam(
                        [a * (w * 0.5 - 0.06), 0.18 + rise, -d * 0.5 + 0.30],
                        [a * (w * 0.5 - 0.06), 1.18, -d * 0.5 + 0.16],
                        0.055,
                        CHROME,
                    );
                    self.rod(
                        [a * (w * 0.5 - 0.06), 1.02, -d * 0.5 + 0.18],
                        [a * (w * 0.5 - 0.06), 0.98, -d * 0.5 + 0.62],
                        0.036,
                        DARK,
                    );
                }
                if k.has(Flat) {
                    self.rod(
                        [-w * 0.44, 1.175, -d * 0.5 + 0.17],
                        [w * 0.44, 1.175, -d * 0.5 + 0.17],
                        0.048,
                        body.kind(4),
                    );
                    self.round([0., 1.208, -d * 0.5 + 0.171], [0.433, 0.194, 0.052], DARK)
                        .pitch(0.45);
                } else {
                    self.round([0., 1.20, -d * 0.5 + 0.17], [w - 0.06, 0.24, 0.06], INK)
                        .pitch(0.45);
                }
                self.block(
                    [0., 1.215, -d * 0.5 + 0.208],
                    [w * 0.42, 0.14, 0.004],
                    if k.on { Paint(0x7fd0ff, 7) } else { BLACK },
                )
                .pitch(0.45);
                self.round(
                    [0., 1.10, -d * 0.5 + 0.22],
                    [0.05, 0.03, 0.02],
                    finish(27).kind(4),
                );
                self.round([-0.02, 1.02, -d * 0.5 + 0.30], [w - 0.12, 0.02, 0.05], DARK);
            }
            Form::Punchbag => {
                if k.has(Tall) || k.loft {
                    // Hung from a frame on chains.
                    self.round([0., 0.03, -0.28], [w * 0.9, 0.06, 0.08], INK);
                    for a in [-1., 1.] {
                        self.beam(
                            [a * w * 0.40, 0.03, -0.28],
                            [a * w * 0.40, 0.03, 0.34],
                            0.06,
                            INK,
                        );
                        self.beam([a * w * 0.25, 0.04, -0.28], [0., 0.55, -0.32], 0.05, INK);
                    }
                    self.block([0., 1.10, -0.33], [0.07, 2.2, 0.07], INK);
                    self.beam([0., 2.18, -0.35], [0., 2.18, 0.06], 0.07, INK);
                    self.beam([0., 1.85, -0.33], [0., 2.17, -0.08], 0.05, INK);
                    for i in 0..4 {
                        let t = TAU * i as f32 / 4. + 0.4;
                        self.rod(
                            [0.14 * t.cos(), 1.80, 0.02 + 0.14 * t.sin()],
                            [0., 2.15, 0.02],
                            0.010,
                            CHROME,
                        );
                    }
                    self.tube([0., 1.26, 0.02], [0.34, 1.06, 0.34], body.kind(6));
                    self.part(
                        Solid::Dome,
                        [0., 0.72, 0.02],
                        [0.34, 0.08, 0.34],
                        body.kind(6),
                    )
                    .pitch(PI);
                    for y in [1.74, 1.50, 0.82] {
                        self.ring([0., y, 0.02], [0.345, 0.045, 0.345], DARK);
                    }
                } else {
                    self.part(Solid::Dome, [0., 0.10, 0.], [0.62, 0.21, 0.62], INK);
                    self.tube([0., 0.42, 0.], [0.07, 0.55, 0.07], CHROME);
                    self.part(
                        Solid::Limb,
                        [0., 1.15, 0.],
                        [0.40, 1.02, 0.40],
                        body.kind(6),
                    );
                    self.ring([0., 1.38, 0.], [0.385, 0.09, 0.385], k.pale.kind(6));
                }
                for a in [-1., 1.] {
                    // Gloves by the foot of it.
                    self.orb(
                        [w * 0.30 + a * 0.06, 0.07, 0.30],
                        [0.11, 0.13, 0.16],
                        finish(27).kind(6),
                    );
                }
            }
            _ => {
                if w > 1.2 {
                    // A bench below a loaded bar.
                    if k.has(Planks) {
                        for a in [-1., 1.] {
                            self.round([a * 0.15, 0.387, 0.06], [0.085, 0.095, d - 0.15], k.timber);
                            self.block([a * 0.45, 0.61, -0.285], [0.102, 1.22, 0.082], k.timber);
                        }
                        self.round([0., 0.26, -0.302], [0.98, 0.106, 0.075], k.timber);
                    }
                    self.round([0., 0.42, 0.06], [0.28, 0.07, d - 0.14], body.kind(6));
                    self.block([0., 0.37, 0.06], [0.20, 0.04, d - 0.2], INK);
                    for z in [-0.18, 0.28] {
                        self.block([0., 0.18, z], [0.06, 0.36, 0.05], INK);
                        self.round([0., 0.02, z], [0.42, 0.04, 0.06], INK);
                    }
                    for a in [-1., 1.] {
                        self.block([a * 0.45, 0.60, -0.26], [0.05, 1.20, 0.05], INK);
                        self.round([a * 0.45, 0.02, -0.16], [0.06, 0.04, d - 0.32], INK);
                        self.part(
                            Solid::Bow,
                            [a * 0.45, 1.06, -0.21],
                            [0.09, 0.07, 0.05],
                            CHROME,
                        )
                        .tilt(PI)
                        .turn(QUARTER);
                        for (i, r) in [0.42, 0.34, 0.24].into_iter().enumerate() {
                            self.tube(
                                [a * (0.545 + i as f32 * 0.05), 1.06, -0.20],
                                [r, 0.042, r],
                                if i == 0 { DARK } else { body.kind(4) },
                            )
                            .tilt(QUARTER);
                        }
                    }
                    self.rod(
                        [-w * 0.5 + 0.01, 1.06, -0.20],
                        [w * 0.5 - 0.01, 1.06, -0.20],
                        0.024,
                        CHROME,
                    );
                } else if k.has(Metal) {
                    self.pad([0., 0.036, 0.], [w, 0.072, d - 0.02], INK);
                    for a in [-1., 1.] {
                        self.span(
                            Solid::Drum,
                            [a * 0.277, 0.065, 0.],
                            [a * 0.056, 1.04, 0.],
                            0.075,
                            0.075,
                            k.metal(),
                        );
                        for i in 0..5 {
                            let r = 0.186 - 0.016 * i as f32;
                            let x = a * (0.309 - i as f32 * 0.037);
                            let h = 0.219 + i as f32 * 0.175;
                            self.rod(
                                [x - a * 0.118, h - 0.027, 0.],
                                [x + a * 0.042, h - 0.027, 0.],
                                0.032,
                                INK,
                            );
                            self.rod([x, h, -0.118], [x, h, 0.118], 0.036, DARK);
                            for z in [-0.106, 0.106] {
                                self.tube([x, h, z], [r, 0.073, r], CHROME).pitch(QUARTER);
                                self.tube(
                                    [x, h, z * 1.36],
                                    [r * 0.57, 0.012, r * 0.57],
                                    body.kind(4),
                                )
                                .pitch(QUARTER);
                            }
                        }
                    }
                    self.rod([-0.058, 1.03, 0.], [0.058, 1.03, 0.], 0.078, CHROME);
                } else {
                    for a in [-1., 1.] {
                        self.beam(
                            [a * (w * 0.5 - 0.03), 0., d * 0.4],
                            [a * (w * 0.5 - 0.03), 0.84, -d * 0.3],
                            0.05,
                            INK,
                        );
                        self.beam(
                            [a * (w * 0.5 - 0.03), 0., -d * 0.4],
                            [a * (w * 0.5 - 0.03), 0.84, -d * 0.3],
                            0.05,
                            INK,
                        );
                    }
                    for j in 0..3 {
                        let (y, z) = (0.24 + j as f32 * 0.26, d * 0.22 - j as f32 * d * 0.21);
                        self.round([0., y, z], [w - 0.05, 0.03, 0.15], INK)
                            .pitch(0.25);
                        for i in 0..4 {
                            let x = (i as f32 - 1.5) * w * 0.225;
                            let r = 0.13 - 0.018 * j as f32;
                            self.rod(
                                [x, y + 0.07, z - 0.07],
                                [x, y + 0.07, z + 0.07],
                                0.025,
                                CHROME,
                            );
                            for s in [-1., 1.] {
                                self.tube(
                                    [x, y + 0.07, z + s * 0.065],
                                    [r, 0.05, r],
                                    if (i + j) % 2 == 0 { body.kind(4) } else { DARK },
                                )
                                .pitch(QUARTER);
                            }
                        }
                    }
                }
                let _ = timber;
            }
        }
    }

    pub(super) fn games(&mut self, k: Kit) {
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
        let (x, z) = (w * 0.5, d * 0.5);
        match f {
            F::Arcade => {
                let c = body.kind(4);
                let ww = w * 0.80;
                for a in [-1., 1.] {
                    // Sides cut in the old profile.
                    let side = a * ww * 0.5;
                    self.round([side, 0.45, 0.], [0.03, 0.90, d - 0.10], c);
                    self.round([side, 1.25, -0.10], [0.03, 0.80, d - 0.32], c);
                    self.round([side, 1.76, -0.03], [0.03, 0.26, d - 0.16], c);
                    self.block(
                        [side + a * 0.016, 1.2, -0.10],
                        [0.004, 0.5, 0.10],
                        k.accent(0).kind(0),
                    )
                    .pitch(0.5);
                    self.block(
                        [side + a * 0.016, 0.55, 0.],
                        [0.004, 0.6, 0.10],
                        k.accent(1).kind(0),
                    )
                    .pitch(0.5);
                }
                self.round([0., 0.44, 0.], [ww - 0.02, 0.86, d - 0.14], INK);
                self.round([0., 0.40, z - 0.075], [ww * 0.5, 0.36, 0.014], DARK);
                for a in [-1., 1.] {
                    self.round(
                        [a * 0.05, 0.47, z - 0.066],
                        [0.03, 0.05, 0.006],
                        Paint(0xff8a3a, if on { 7 } else { 4 }),
                    );
                }
                self.round([0., 0.93, z - 0.18], [ww - 0.02, 0.06, 0.32], DARK)
                    .pitch(0.14);
                self.block([0., 1.28, -z + 0.12], [ww - 0.02, 0.76, 0.12], INK);
                let from = self.parts.len();
                self.block([0., 0., 0.], [ww - 0.05, 0.56, 0.02], BLACK);
                if on {
                    self.picture([0., 0., 0.012], ww - 0.15, 0.46, Paint(0xffffff, 0), 6);
                }
                self.transform(
                    from,
                    Vec3::ZERO,
                    Quat::from_rotation_x(-0.26),
                    vec3(0., 1.30, -0.05),
                );
                self.round(
                    [0., 1.76, z - 0.14],
                    [ww - 0.03, 0.19, 0.03],
                    if on { body.kind(7) } else { body.kind(4) },
                );
                for i in 0..5 {
                    self.block(
                        [(i as f32 - 2.) * ww * 0.13, 1.76, z - 0.122],
                        [ww * 0.085, 0.09, 0.006],
                        WHITE,
                    )
                    .tilt(0.1);
                }
                for (a, c) in [(-1., 27), (1., 28)] {
                    let at = a * ww * 0.26;
                    self.rod(
                        [at - 0.05, 0.95, z - 0.17],
                        [at - 0.05, 1.03, z - 0.17],
                        0.014,
                        CHROME,
                    );
                    self.orb([at - 0.05, 1.04, z - 0.17], [0.045; 3], finish(c).kind(4));
                    for i in 0..3 {
                        self.tube(
                            [
                                at + 0.02 + i as f32 * 0.04,
                                0.965,
                                z - 0.16 - 0.01 * i as f32,
                            ],
                            [0.030, 0.016, 0.030],
                            finish([25, 26, 20][i]).kind(4),
                        )
                        .pitch(0.14);
                    }
                }
                if on {
                    self.lamp([0., 1.35, 0.2], 0.25);
                }
            }
            F::Pinball => {
                let c = if k.has(Turned) {
                    k.timber
                } else {
                    body.kind(4)
                };
                let ww = w * 0.74;
                for a in [-1., 1.] {
                    for (z, h) in [(z - 0.08, 0.72), (-z + 0.10, 0.84)] {
                        let center = [a * (ww * 0.5 - 0.02), h * 0.5, z];
                        if k.has(Turned) {
                            self.part(Solid::Turned, center, [0.085, h, 0.085], k.timber);
                        } else {
                            self.block(center, [0.04, h, 0.04], CHROME);
                        }
                    }
                }
                let from = self.parts.len();
                self.round([0., 0., 0.], [ww, 0.20, d - 0.14], c);
                let p = self.block(
                    [0., 0.098, 0.],
                    [ww - 0.06, 0.008, d - 0.22],
                    Paint(0xffffff, 13),
                );
                p.extra = if k.classic { 33. } else { 28. };
                for a in [-1., 1.] {
                    self.round(
                        [a * (ww * 0.5 - 0.012), 0.115, 0.],
                        [0.026, 0.05, d - 0.13],
                        CHROME,
                    );
                }
                for (i, (px, pz)) in [
                    (-0.11, -0.25),
                    (0.12, -0.30),
                    (0.01, -0.10),
                    (-0.14, 0.08),
                    (0.14, 0.06),
                ]
                .into_iter()
                .enumerate()
                {
                    self.tube(
                        [px, 0.12, pz],
                        [0.075, 0.04, 0.075],
                        finish(TOYS[i]).kind(4),
                    );
                    self.tube(
                        [px, 0.142, pz],
                        [0.085, 0.010, 0.085],
                        if on { Paint(0xfff0b0, 7) } else { WHITE },
                    );
                }
                for a in [-1., 1.] {
                    self.span(
                        Solid::Peg,
                        [a * 0.04, 0.115, 0.42],
                        [a * 0.13, 0.115, 0.37],
                        0.022,
                        0.022,
                        finish(27).kind(4),
                    );
                }
                self.orb([0.05, 0.116, 0.22], [0.03; 3], CHROME);
                self.block([0., 0.145, 0.], [ww - 0.05, 0.004, d - 0.20], GLASS);
                self.transform(
                    from,
                    Vec3::ZERO,
                    Quat::from_rotation_x(0.10),
                    vec3(0., 0.80, 0.),
                );
                self.rod(
                    [ww * 0.42, 0.72, z - 0.05],
                    [ww * 0.42, 0.72, z + 0.02],
                    0.02,
                    CHROME,
                );
                self.round([0., 1.30, -z + 0.14], [ww + 0.06, 0.66, 0.17], c);
                self.block([0., 1.34, -z + 0.228], [ww - 0.02, 0.44, 0.008], BLACK);
                self.picture(
                    [0., 1.34, -z + 0.231],
                    ww - 0.05,
                    0.42,
                    if on {
                        Paint(0xffffff, 0)
                    } else {
                        Paint(0x808080, 0)
                    },
                    13,
                );
                self.block(
                    [0., 1.07, -z + 0.228],
                    [ww * 0.7, 0.05, 0.008],
                    if on { Paint(0xff8a3a, 7) } else { BLACK },
                );
                if on {
                    self.lamp([0., 1.35, 0.1], 0.25);
                }
            }
            F::Darts => {
                let back = -0.155;
                if !k.has(Bare) {
                    // A cupboard whose doors keep the score.
                    self.round(
                        [0., 1.60, back - 0.01],
                        [w.min(0.44) + 0.02, 0.56, 0.04],
                        timber,
                    );
                }
                self.tube([0., 1.60, back + 0.012], [0.42, 0.03, 0.42], BLACK)
                    .pitch(QUARTER);
                for i in 0..20 {
                    let t = TAU * i as f32 / 20.;
                    let (a, b) = (t.sin(), t.cos());
                    let (c, r) = if i % 2 == 0 {
                        (Paint(0x1d1e20, 0), 27)
                    } else {
                        (Paint(0xeadfc4, 0), 12)
                    };
                    let p = self.part(
                        Solid::Wedge,
                        [a * 0.088, 1.60 + b * 0.088, back + 0.028],
                        [0.0525, 0.168, 0.004],
                        c,
                    );
                    p.rot = Quat::from_rotation_z(-t + PI);
                    for (at, s) in [(0.165, 0.05), (0.102, 0.031)] {
                        self.block(
                            [a * at, 1.60 + b * at, back + 0.031],
                            [s, 0.010, 0.004],
                            finish(r).kind(0),
                        )
                        .tilt(-t);
                    }
                }
                self.tube([0., 1.60, back + 0.032], [0.032, 0.006, 0.032], finish(12))
                    .pitch(QUARTER);
                self.tube([0., 1.60, back + 0.034], [0.014, 0.006, 0.014], finish(27))
                    .pitch(QUARTER);
                for (a, b) in [(0.03, 0.05), (-0.06, -0.02), (0.012, -0.004)] {
                    self.rod(
                        [a, 1.60 + b, back + 0.03],
                        [a, 1.60 + b + 0.012, back + 0.14],
                        0.008,
                        CHROME,
                    );
                    self.part(
                        Solid::Wedge,
                        [a, 1.60 + b + 0.014, back + 0.15],
                        [0.04, 0.035, 0.003],
                        body.kind(0),
                    )
                    .turn(QUARTER);
                }
            }
            F::Pool | F::Foosball => {
                let pool = f == F::Pool;
                let c = body.kind(if k.has(Metal) { 3 } else { 1 });
                if !pool && k.has(Metal) {
                    for a in [-1., 1.] {
                        self.round([a * (x - 0.10), 0.265, 0.], [0.076, 0.102, d - 0.247], INK);
                        self.round([0., 0.36, a * (z - 0.15)], [w - 0.17, 0.36, 0.051], INK);
                        self.round(
                            [0., 0.37, a * (z - 0.109)],
                            [w - 0.26, 0.21, 0.049],
                            k.timber,
                        );
                    }
                    self.round([0.35, 0.72, z - 0.065], [0.251, 0.178, 0.052], CHROME);
                    self.round([0.316, 0.74, z - 0.035], [0.042, 0.083, 0.012], DARK);
                }
                let felt = k.pale.kind(2).with(if k.has(Velvet) {
                    [0.45, 0.16, 0.22]
                } else {
                    [0.14, 0.40, 0.30]
                });
                if pool {
                    for a in [-1., 1.] {
                        for b in [-1., 1.] {
                            self.part(
                                Solid::Turned,
                                [a * (x - 0.20), 0.32, b * (z - 0.18)],
                                [0.17, 0.64, 0.17],
                                c,
                            );
                        }
                    }
                    self.round([0., 0.70, 0.], [w - 0.10, 0.16, d - 0.10], c.shade(0.9));
                    self.round([0., 0.79, 0.], [w - 0.12, 0.03, d - 0.12], felt);
                    for a in [-1., 1.] {
                        self.round([0., 0.815, a * (z - 0.05)], [w, 0.07, 0.10], c);
                        self.round([a * (x - 0.05), 0.815, 0.], [0.10, 0.07, d], c);
                        self.round(
                            [0., 0.82, a * (z - 0.115)],
                            [w - 0.30, 0.045, 0.04],
                            felt.shade(0.9),
                        );
                        self.round(
                            [a * (x - 0.115), 0.82, 0.],
                            [0.04, 0.045, d - 0.30],
                            felt.shade(0.9),
                        );
                        for b in [-1., 0., 1.] {
                            self.tube(
                                [b * (x - 0.09), 0.846, a * (z - 0.09)],
                                [0.12, 0.016, 0.12],
                                BLACK,
                            );
                        }
                        for i in 0..7 {
                            self.tube(
                                [(i as f32 - 3.) * w * 0.125, 0.852, a * (z - 0.035)],
                                [0.014, 0.004, 0.014],
                                CHINA,
                            );
                        }
                    }
                    let y = 0.835;
                    let r = 0.056;
                    let mut n = 0;
                    for i in 0..5 {
                        for j in 0..=i {
                            let c = finish([25, 28, 27, 24, 4, 12, 21, 18][n % 8]).kind(4);
                            let at = [
                                w * 0.20 + i as f32 * r * 0.88,
                                y,
                                (j as f32 - i as f32 * 0.5) * r,
                            ];
                            self.orb(at, [r; 3], c);
                            if n > 7 {
                                self.ring(at, [r * 1.01, r * 0.5, r * 1.01], WHITE);
                            }
                            n += 1;
                        }
                    }
                    self.orb([-w * 0.24, y, 0.03], [r; 3], CHINA);
                    self.span(
                        Solid::Peg,
                        [-w * 0.27, 0.85, 0.05],
                        [-w * 0.27 - 0.62, 0.90, 0.36],
                        0.03,
                        0.03,
                        timber.shade(1.2),
                    );
                } else {
                    for a in [-1., 1.] {
                        for b in [-1., 1.] {
                            self.round(
                                [a * (x - 0.10), 0.34, b * (z - 0.15)],
                                [0.09, 0.70, 0.09],
                                c,
                            );
                        }
                        self.round([0., 0.79, a * (z - 0.10)], [w - 0.06, 0.26, 0.035], c);
                        self.round([a * (x - 0.045), 0.79, 0.], [0.035, 0.26, d - 0.18], c);
                        self.block([a * (x - 0.063), 0.76, 0.], [0.006, 0.12, 0.22], BLACK);
                    }
                    self.round([0., 0.68, 0.], [w - 0.08, 0.05, d - 0.20], felt);
                    self.ring([0., 0.707, 0.], [0.24, 0.004, 0.24], WHITE);
                    self.block([0., 0.706, 0.], [0.008, 0.003, d - 0.24], WHITE);
                    for i in 0..8 {
                        let at = (i as f32 - 3.5) * (w - 0.20) / 8.;
                        let reach = z + 0.02;
                        self.rod([at, 0.83, -reach], [at, 0.83, reach], 0.014, CHROME);
                        let s = if i % 2 == 0 { 1. } else { -1. };
                        self.tube([at, 0.83, s * (reach + 0.01)], [0.034, 0.08, 0.034], DARK)
                            .pitch(QUARTER);
                        let n = [1, 2, 3, 5, 5, 3, 2, 1][i as usize];
                        let c = finish(if matches!(i, 0 | 1 | 3 | 5) { 27 } else { 28 }).kind(4);
                        for j in 0..n {
                            let v =
                                (j as f32 - (n - 1) as f32 * 0.5) * (d - 0.30) / n.max(2) as f32;
                            self.round([at, 0.79, v], [0.028, 0.10, 0.034], c);
                            self.orb([at, 0.862, v], [0.030, 0.034, 0.030], Paint(0xd9a57c, 0));
                            self.round([at, 0.735, v], [0.045, 0.022, 0.030], DARK);
                        }
                    }
                    self.orb([0.12, 0.72, 0.08], [0.032; 3], WHITE);
                }
            }
            _ => {
                // A small table for chess or cards with its two chairs' room.
                let round = k.has(Round);
                if round {
                    self.pedestal(&k, w.min(d) * 0.42, 0.70, timber);
                } else {
                    self.feet(&k, x - 0.08, z - 0.08, 0.68);
                    for a in [-1., 1.] {
                        self.block([0., 0.665, a * (z - 0.07)], [w - 0.16, 0.07, 0.02], timber);
                        self.block([a * (x - 0.07), 0.665, 0.], [0.02, 0.07, d - 0.16], timber);
                    }
                }
                self.part(
                    if round { Solid::Drum } else { Solid::Bevel },
                    [0., 0.725, 0.],
                    [w, 0.045, d],
                    body.kind(1),
                );
                let y = 0.748;
                if f == F::Chess {
                    let e = 0.062;
                    self.round([0., y, 0.], [e * 8. + 0.05, 0.014, e * 8. + 0.05], WALNUT);
                    for a in 0..8 {
                        for b in 0..8 {
                            let (px, pz) = ((a as f32 - 3.5) * e, (b as f32 - 3.5) * e);
                            self.block(
                                [px, y + 0.008, pz],
                                [e, 0.004, e],
                                if (a + b) % 2 == 0 {
                                    OAK.shade(1.45)
                                } else {
                                    WALNUT.shade(0.8)
                                },
                            );
                        }
                    }
                    let ivory = Paint(0xf0e2c2, 4);
                    let ebony = Paint(0x3a2a26, 4);
                    let piece = |m: &mut Self, a: i32, b: i32, rank: i32, c: Paint| {
                        let (px, pz) = ((a as f32 - 3.5) * e, (b as f32 - 3.5) * e);
                        let h = [0.045, 0.055, 0.065, 0.066, 0.082, 0.092][rank as usize];
                        let base = y + 0.01;
                        m.tube([px, base + 0.005, pz], [0.036, 0.010, 0.036], c);
                        m.part(
                            Solid::Cone,
                            [px, base + h * 0.42, pz],
                            [0.030, h * 0.8, 0.030],
                            c,
                        );
                        match rank {
                            0 => m.orb([px, base + h * 0.82, pz], [0.022; 3], c),
                            1 => m.tube([px, base + h * 0.80, pz], [0.030, h * 0.32, 0.030], c),
                            2 => m.round(
                                [px, base + h * 0.76, pz + 0.004],
                                [0.014, h * 0.42, 0.030],
                                c,
                            ),
                            3 => m.part(
                                Solid::Gourd,
                                [px, base + h * 0.80, pz],
                                [0.024, h * 0.45, 0.024],
                                c,
                            ),
                            4 => m.part(
                                Solid::Bloom,
                                [px, base + h * 0.86, pz],
                                [0.034, h * 0.28, 0.034],
                                c,
                            ),
                            _ => {
                                m.block([px, base + h * 1.0, pz], [0.018, 0.005, 0.005], c);
                                m.block([px, base + h * 0.92, pz], [0.006, h * 0.30, 0.006], c)
                            }
                        };
                    };
                    let row = [1, 2, 3, 4, 5, 3, 2, 1];
                    for a in 0..8 {
                        piece(self, a, 0, row[a as usize], ebony);
                        piece(self, a, 7, row[a as usize], ivory);
                        piece(self, a, if a == 3 { 3 } else { 1 }, 0, ebony);
                        piece(self, a, if a == 4 { 4 } else { 6 }, 0, ivory);
                    }
                } else {
                    let felt = Paint(0x2b6650, 2);
                    self.part(
                        if round { Solid::Drum } else { Solid::Bevel },
                        [0., y + 0.002, 0.],
                        [w - 0.14, 0.006, d - 0.14],
                        felt,
                    );
                    for (s, at) in [
                        (0., [0., 0.24]),
                        (PI, [0., -0.24]),
                        (QUARTER, [-0.24, 0.]),
                        (-QUARTER, [0.24, 0.]),
                    ] {
                        for j in 0..5 {
                            let from = self.parts.len();
                            self.block(
                                [(j as f32 - 2.) * 0.026, 0.001 * j as f32, 0.],
                                [0.055, 0.0015, 0.082],
                                if s == 0. { WHITE } else { finish(27).kind(0) },
                            )
                            .turn((j as f32 - 2.) * 0.16);
                            self.transform(from, Vec3::ZERO, yaw(s), vec3(at[0], y + 0.007, at[1]));
                        }
                    }
                    self.round(
                        [0.03, y + 0.015, 0.],
                        [0.055, 0.022, 0.082],
                        finish(28).kind(0),
                    );
                    for i in 0..4 {
                        for j in 0..(2 + i % 3) {
                            let t = i as f32 * 1.6 + 0.8;
                            self.tube(
                                [0.13 * t.cos(), y + 0.010 + j as f32 * 0.007, 0.13 * t.sin()],
                                [0.036, 0.006, 0.036],
                                finish([27, 28, 12, 25][i]).kind(4),
                            );
                        }
                    }
                }
                let _ = trim;
            }
        }
    }
}
