//! Fountains, birds, shade and water for the garden.
use super::*;
use Cut::*;

impl Model {
    pub(super) fn garden(&mut self, k: Kit) {
        use Form as F;
        let Kit {
            w,
            d,
            body,
            timber,
            trim,
            on,
            f,
            ..
        } = k;
        match f {
            F::Parasol => {
                let c = k.cloth;
                self.part(
                    Solid::Dome,
                    [0., 0.05, 0.],
                    [0.52, 0.11, 0.52],
                    Paint(0x8d8a84, 19),
                )
                .extra = 2.;
                self.tube([0., 1.10, 0.], [0.045, 2.16, 0.045], timber);
                // Eight gores between the ribs, in turn plain and pale.
                let r = w.min(d) * 0.5;
                let square = k.has(Block);
                let n = if square { 4 } else { 8 };
                let other = if c.color().min_element() > 0.5 {
                    k.accent(1)
                } else {
                    k.pale
                };
                for i in 0..n {
                    let offset = if square { 0. } else { 0.5 };
                    let t = TAU * (i as f32 + offset) / n as f32;
                    let from = self.parts.len();
                    let wide = 2. * r * (PI / n as f32).tan() * if square { 0.94 } else { 0.98 };
                    let run = vec3(0., -0.36, r * if square { 0.92 } else { 0.96 });
                    let p = self.part(
                        Solid::Wedge,
                        [0., 0., 0.],
                        [wide * 0.985, run.length(), 0.012],
                        if i % 2 == 0 { c } else { other },
                    );
                    p.rot = Quat::from_rotation_arc(Vec3::Y, -run.normalize());
                    p.at = run * 0.5;
                    self.block(
                        [0., run.y - 0.05, run.z - 0.005],
                        [wide * 0.97, 0.11, 0.010],
                        if i % 2 == 0 { c } else { other },
                    );
                    self.transform(from, Vec3::ZERO, yaw(t), vec3(0., 2.18, 0.));
                    let e = t - PI / n as f32;
                    self.rod(
                        [0., 1.72, 0.],
                        [-e.sin() * r * 0.55, 1.94, e.cos() * r * 0.55],
                        0.014,
                        timber,
                    );
                }
                self.orb([0., 2.21, 0.], [0.07, 0.10, 0.07], timber);
            }
            F::Fountain => {
                let stone = body.kind(19);
                let e = k.stone();
                let water = Paint(0x8fc4cf, 5);
                if k.has(Slab) {
                    // Water falling down a wall into a trough.
                    self.round([0., 0.20, 0.10], [w, 0.40, d * 0.55], stone)
                        .extra = e;
                    self.block([0., 0.385, 0.10], [w - 0.14, 0.02, d * 0.55 - 0.14], water);
                    self.round(
                        [0., 0.90, -d * 0.22],
                        [w * 0.86, 1.70, 0.16],
                        stone.shade(0.95),
                    )
                    .extra = e;
                    for i in 0..3 {
                        self.round(
                            [(i as f32 - 1.) * w * 0.25, 1.30, -d * 0.22 + 0.12],
                            [0.14, 0.05, 0.12],
                            k.metal(),
                        );
                        if on {
                            self.block(
                                [(i as f32 - 1.) * w * 0.25, 0.84, -d * 0.22 + 0.17],
                                [0.10, 0.92, 0.012],
                                water,
                            );
                        }
                    }
                    return;
                }
                self.part(Solid::Basin, [0., 0.17, 0.], [w, 0.34, d], stone)
                    .extra = e;
                self.ring([0., 0.34, 0.], [w, 0.09, d], stone).extra = e;
                self.tube([0., 0.335, 0.], [w * 0.92, 0.02, d * 0.92], water);
                let tiers = if k.has(Low) { 1 } else { 2 };
                for i in 0..tiers {
                    let y = 0.40 + i as f32 * 0.52;
                    let b = w * (0.52 - i as f32 * 0.24);
                    self.part(
                        Solid::Urn,
                        [0., y, 0.],
                        [
                            0.26 - 0.06 * i as f32,
                            0.62 - 0.08 * i as f32,
                            0.26 - 0.06 * i as f32,
                        ],
                        stone,
                    )
                    .extra = e;
                    self.part(Solid::Basin, [0., y + 0.36, 0.], [b, 0.15, b], stone)
                        .extra = e;
                    self.ring([0., y + 0.435, 0.], [b, 0.035, b], stone).extra = e;
                    self.tube([0., y + 0.436, 0.], [b * 0.92, 0.012, b * 0.92], water);
                    if on {
                        for j in 0..12 {
                            let t = j as f32 * TAU / 12.;
                            let (c, s) = (t.cos(), t.sin());
                            let lip = vec3(b * 0.49 * c, y + 0.43, b * 0.49 * s);
                            let mid = lip + vec3(0.05 * c, -0.10, 0.05 * s);
                            let low = lip + vec3(0.075 * c, -0.44, 0.075 * s);
                            self.span(Solid::Drum, lip, mid, 0.016, 0.016, water);
                            self.span(Solid::Drum, mid, low, 0.013, 0.013, water);
                            self.orb(low.to_array(), [0.07, 0.03, 0.07], CHINA);
                        }
                    }
                }
                let top = 0.40 + tiers as f32 * 0.52 + 0.02;
                if k.has(Critter) {
                    // A swan with its wings half raised.
                    self.orb([0., top + 0.07, -0.02], [0.19, 0.17, 0.32], stone);
                    let neck = [
                        vec3(0., 0.09, 0.10),
                        vec3(0., 0.20, 0.17),
                        vec3(0., 0.31, 0.13),
                        vec3(0., 0.40, 0.12),
                        vec3(0., 0.42, 0.17),
                    ];
                    for p in neck.windows(2) {
                        self.span(
                            Solid::Limb,
                            p[0] + Vec3::Y * top,
                            p[1] + Vec3::Y * top,
                            0.055,
                            0.055,
                            stone,
                        );
                        self.orb((p[0] + Vec3::Y * top).to_array(), [0.056; 3], stone);
                    }
                    self.orb([0., top + 0.415, 0.185], [0.06, 0.06, 0.085], stone);
                    self.span(
                        Solid::Cone,
                        [0., top + 0.41, 0.21],
                        [0., top + 0.385, 0.27],
                        0.035,
                        0.035,
                        Paint(0xc08a4a, 3),
                    );
                    for a in [-1., 1.] {
                        self.orb(
                            [a * 0.10, top + 0.14, -0.06],
                            [0.045, 0.19, 0.27],
                            stone.shade(1.05),
                        )
                        .tilt(-a * 0.34)
                        .pitch(0.35);
                    }
                    self.part(
                        Solid::Wedge,
                        [0., top + 0.12, -0.20],
                        [0.10, 0.13, 0.05],
                        stone,
                    )
                    .pitch(-0.7);
                } else {
                    self.part(Solid::Urn, [0., top, 0.], [0.15, 0.24, 0.15], stone)
                        .extra = e;
                }
                if on {
                    for j in 0..6 {
                        let t = j as f32 * TAU / 6.;
                        let (c, s) = (t.cos(), t.sin());
                        self.span(
                            Solid::Drum,
                            [0., top + 0.12, 0.],
                            [0.06 * c, top + 0.28, 0.06 * s],
                            0.012,
                            0.012,
                            water,
                        );
                        self.span(
                            Solid::Drum,
                            [0.06 * c, top + 0.28, 0.06 * s],
                            [0.13 * c, top + 0.02, 0.13 * s],
                            0.012,
                            0.012,
                            water,
                        );
                    }
                }
            }
            F::Birdhouse => {
                if k.has(Basin) || k.has(Stone) {
                    // A bath with a visitor.
                    let c = body.kind(19);
                    self.part(Solid::Urn, [0., 0.36, 0.], [0.26, 0.74, 0.26], c)
                        .extra = 2.;
                    self.part(Solid::Basin, [0., 0.79, 0.], [w + 0.10, 0.14, d + 0.10], c)
                        .extra = 2.;
                    self.tube(
                        [0., 0.838, 0.],
                        [w * 0.98, 0.010, d * 0.98],
                        Paint(0x8fc4cf, 5),
                    );
                    self.bird([0.13, 0.90, 0.08], finish(15), 0.6);
                    return;
                }
                self.rod([0., 0., 0.], [0., 1.32, 0.], 0.045, timber);
                self.span(
                    Solid::Peg,
                    [0.10, 1.10, 0.],
                    [0., 0.98, 0.],
                    0.03,
                    0.03,
                    timber,
                );
                let c = body.kind(1);
                if k.has(Tall) {
                    // A dovecote of three floors.
                    for i in 0..3 {
                        self.round(
                            [0., 1.40 + i as f32 * 0.19, 0.],
                            [0.30, 0.18, 0.26],
                            c.shade(1. - 0.05 * i as f32),
                        );
                        self.round(
                            [0., 1.315 + i as f32 * 0.19, 0.02],
                            [0.35, 0.016, 0.33],
                            timber,
                        );
                        for a in [-1., 1.] {
                            self.part(
                                Solid::Arch,
                                [a * 0.075, 1.40 + i as f32 * 0.19, 0.128],
                                [0.065, 0.09, 0.008],
                                BLACK,
                            );
                        }
                    }
                    self.part(Solid::Wedge, [0., 1.95, 0.], [0.40, 0.17, 0.34], timber);
                    self.bird([-0.10, 1.36, 0.17], WHITE, 0.3);
                    return;
                }
                self.round([0., 1.44, 0.], [0.25, 0.24, 0.22], c);
                self.part(Solid::Wedge, [0., 1.615, 0.], [0.25, 0.12, 0.215], c);
                for s in [-1., 1.] {
                    self.round(
                        [0.085 * s, 1.63, 0.01],
                        [0.225, 0.018, 0.30],
                        if k.loft { trim } else { timber },
                    )
                    .tilt(-s * 0.76);
                }
                self.tube([0., 1.46, 0.112], [0.085, 0.010, 0.085], BLACK)
                    .pitch(QUARTER);
                self.ring([0., 1.46, 0.114], [0.10, 0.012, 0.10], k.pale.kind(1))
                    .pitch(QUARTER);
                self.rod([0., 1.385, 0.11], [0., 1.385, 0.20], 0.016, timber);
                self.round([0., 1.31, 0.03], [0.33, 0.018, 0.33], timber);
                self.bird([0.10, 1.35, 0.13], finish(27), -0.7);
            }
            _ => {
                // A can with a long spout.
                let c = body.kind(if k.classic { 3 } else { 4 });
                self.part(Solid::Shade, [-0.04, 0.10, 0.], [0.20, 0.19, 0.17], c);
                self.tube([-0.04, 0.198, 0.], [0.12, 0.012, 0.11], DARK);
                self.ring([-0.04, 0.012, 0.], [0.205, 0.02, 0.175], c.shade(0.8));
                self.span(
                    Solid::Peg,
                    [0.21, 0.235, 0.],
                    [0.03, 0.055, 0.],
                    0.045,
                    0.045,
                    c,
                );
                self.span(
                    Solid::Cone,
                    [0.245, 0.27, 0.],
                    [0.195, 0.22, 0.],
                    0.075,
                    0.075,
                    c,
                );
                self.part(Solid::Bow, [-0.05, 0.245, 0.], [0.15, 0.11, 0.018], c);
                self.part(Solid::Bow, [-0.15, 0.12, 0.], [0.15, 0.07, 0.016], c)
                    .tilt(QUARTER);
            }
        }
    }
    fn bird(&mut self, at: [f32; 3], c: Paint, turn: f32) {
        let from = self.parts.len();
        let c = c.kind(4);
        self.orb([0., 0.045, 0.], [0.055, 0.06, 0.09], c);
        self.orb([0., 0.045, 0.012], [0.045, 0.05, 0.07], WHITE);
        self.orb([0., 0.085, 0.03], [0.045, 0.045, 0.045], c);
        self.span(
            Solid::Cone,
            [0., 0.084, 0.05],
            [0., 0.082, 0.072],
            0.012,
            0.012,
            finish(4),
        );
        self.block([0., 0.05, -0.06], [0.022, 0.006, 0.06], c.shade(0.8))
            .pitch(0.3);
        for a in [-1., 1.] {
            self.orb(
                [a * 0.026, 0.05, -0.008],
                [0.014, 0.035, 0.07],
                c.shade(0.8),
            );
            self.orb([a * 0.018, 0.092, 0.042], [0.007; 3], BLACK);
            self.rod([a * 0.012, 0., 0.], [a * 0.012, 0.02, 0.], 0.004, finish(4));
        }
        self.transform(from, Vec3::ZERO, yaw(turn), Vec3::from(at));
    }
}
