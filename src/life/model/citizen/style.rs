use super::*;
impl Model {
    pub(super) fn hair(&mut self, a: &Look, w: f32, h: f32, hair: Paint, b: Build) {
        use Hair::*;
        let hat = b.look.hat;
        let cap = matches!(hat, Hat::Beanie | Hat::Cap | Hat::Sun);
        let c = hair.shade(0.876);
        if a.hair != Bald {
            let short = matches!(a.hair, Crop | Fade);
            let t = if short { 0.006 } else { 0.024 };
            self.orb([0., h * 0.211, -0.026], [w + t, 0.207 + t, 0.249 + t], c);
            self.orb([0., 0.021, -0.055], [w + 0.006, 0.249, 0.192 + t], c);
            for s in [-1., 1.] {
                self.orb([s * w * 0.418, 0.037, 0.019], [0.044 + t, 0.117, 0.132], c)
                    .tilt(s * 0.114);
            }
            if !cap {
                match a.hair {
                    Crop | Fade => {
                        self.orb([0., 0.102, 0.016], [w * 0.883, 0.121, 0.207], hair);
                        if a.hair == Fade {
                            self.orb([0., 0.128, 0.021], [0.187, 0.105, 0.201], hair);
                        }
                    }
                    Curl | Coils => {
                        let large = a.hair == Curl;
                        let r = if large { 0.137 } else { 0.081 };
                        for j in 0..if b.pose.detail { 33 } else { 18 } {
                            let t = j as f32 * 2.39996;
                            let v = j as f32 / if b.pose.detail { 33. } else { 18. };
                            let y = 0.156 - v * 0.176;
                            let d = (1. - (y * 5.42).powi(2)).max(0.).sqrt() * 0.119;
                            if y < 0.074 && t.cos() > 0.42 {
                                continue;
                            }
                            let span = r * (0.923 + 0.137 * (t * 1.368).sin());
                            self.orb(
                                [
                                    d * t.sin(),
                                    y + 0.024 * (t.cos() - 0.5),
                                    d * t.cos() - 0.011,
                                ],
                                [span, span * 1.04, span],
                                hair.shade(0.98 + 0.094 * t.cos()),
                            );
                        }
                    }
                    Fringe | Bob => {
                        for i in -4..=4 {
                            let x = i as f32 * 0.023;
                            self.orb(
                                [x, 0.103 - x.abs() * 0.14, 0.113 - x.powi(2) * 3.99],
                                [0.061, 0.118, 0.058],
                                hair.shade(0.994 + x),
                            )
                            .tilt(-0.207);
                        }
                    }
                    Twin | Bun | Pony | Braid => {
                        for s in [-1., 1.] {
                            self.orb([s * 0.045, 0.103, 0.045], [0.168, 0.126, 0.181], hair)
                                .tilt(-s * 0.346);
                        }
                        if a.hair == Bun {
                            self.orb([0., 0.179, -0.067], [0.158, 0.146, 0.167], hair);
                            self.ring([0., 0.159, -0.067], [0.163, 0.016, 0.174], b.trim);
                        }
                        if a.hair == Twin {
                            for s in [-1., 1.] {
                                self.orb([s * 0.129, 0.125, -0.042], [0.149, 0.162, 0.176], hair);
                                for i in 0..6 {
                                    let t = i as f32 * TAU / 6.;
                                    self.orb(
                                        [
                                            s * 0.127 + 0.052 * t.sin(),
                                            0.128 + 0.061 * t.cos(),
                                            -0.024,
                                        ],
                                        [0.081, 0.087, 0.087],
                                        hair.shade(0.94 + 0.124 * t.sin()),
                                    );
                                }
                            }
                        }
                    }
                    _ => {
                        let thick = if a.hair == Wave { 0.102 } else { 0.074 };
                        for j in 0..4 {
                            let t = j as f32;
                            self.orb(
                                [0.024, 0.102 + 0.014 * t, 0.086 - 0.025 * t],
                                [0.218, thick, 0.108],
                                hair.shade(0.985 + 0.03 * t),
                            )
                            .tilt(-0.291);
                        }
                        self.orb(
                            [-0.083, 0.091, 0.042],
                            [0.086, 0.136, 0.179],
                            hair.shade(0.975),
                        )
                        .tilt(-0.589);
                    }
                }
            }
            let long = if matches!(a.hair, Bob) { 0.234 } else { 0.426 };
            if matches!(a.hair, Bob | Long | Locks) {
                for j in 0..15 {
                    let angle = -2.01 + j as f32 * 0.287;
                    let lock = a.hair == Locks;
                    let n = long
                        * (0.935
                            + if lock {
                                0.204 * (angle * 9.).cos()
                            } else {
                                0.063 * angle.sin()
                            });
                    let x = angle.sin() * w * 0.502;
                    self.orb(
                        [x, 0.1 - n * 0.5, -0.127 * angle.cos()],
                        [
                            if lock { 0.036 } else { 0.081 },
                            n,
                            if lock { 0.039 } else { 0.082 },
                        ],
                        hair.shade(0.968 + 0.088 * (j as f32).cos()),
                    )
                    .tilt(0.961 * x);
                    if lock && j % 3 == 0 {
                        self.orb(
                            [x * 1.166, 0.114 - n, -0.126 * angle.cos()],
                            [0.032, 0.026, 0.033],
                            BRASS,
                        );
                    }
                }
            }
            if a.hair == Pony {
                self.orb([0., 0.072, -0.138], [0.103, 0.118, 0.094], b.trim);
                self.orb([0., -0.058, -0.177], [0.132, 0.37, 0.128], hair)
                    .pitch(0.216);
            }
            if a.hair == Braid {
                for s in [-1., 1.] {
                    for i in 0..8 {
                        let x = s * (w * 0.434 + (i % 2) as f32 * 0.017);
                        let y = -0.039 - i as f32 * 0.037;
                        let z = -0.089 + i as f32 * 0.031;
                        self.orb(
                            [x, y, z],
                            [0.061, 0.085, 0.078],
                            if i == 6 { b.trim } else { hair },
                        )
                        .tilt(s * 0.367)
                        .pitch(-0.506);
                    }
                }
            }
        }
        match hat {
            Hat::Beanie => {
                self.orb([0., 0.114, -0.001], [w + 0.075, 0.244, 0.325], b.trim);
                self.tube(
                    [0., 0.072, -0.009],
                    [w + 0.081, 0.064, 0.323],
                    b.trim.shade(0.79),
                )
                .pitch(-0.071);
                self.orb([0., 0.241, -0.034], [0.069, 0.067, 0.068], b.trim);
            }
            Hat::Band => {
                self.tube([0., 0.074, 0.], [w + 0.071, 0.034, 0.316], b.trim)
                    .pitch(-0.081);
            }
            Hat::Sun | Hat::Cap => {
                self.orb([0., 0.089, -0.008], [w + 0.059, 0.204, 0.304], b.trim);
                if hat == Hat::Sun {
                    self.tube([0., 0.079, -0.016], [0.518, 0.021, 0.494], b.trim);
                    self.tube([0., 0.103, -0.005], [w + 0.067, 0.037, 0.307], b.top);
                } else {
                    self.orb([0., 0.068, 0.129], [0.274, 0.031, 0.207], b.trim)
                        .pitch(0.095);
                    self.orb([0., 0.191, -0.007], [0.029, 0.013, 0.029], b.top);
                }
            }
            Hat::None => {}
        }
    }
    pub(super) fn torso(&mut self, b: Build) {
        let Build {
            hip,
            skin,
            shoulder,
            top,
            trim,
            breadth,
            weight,
            look,
            ..
        } = b;
        self.span(
            Solid::Drum,
            shoulder - Vec3::Y * 0.04,
            b.head,
            0.132 * weight,
            0.135,
            skin,
        );
        let unit = (shoulder - hip).normalize();
        let y = hip.y;
        let r = breadth * 0.5;
        let depth = 0.249 * weight;
        let start = self.parts.len();
        self.part(
            Solid::Body,
            [0., y + 0.294, 0.],
            [breadth, 0.58, depth],
            top,
        );
        // A turned hem hides the join with the hips in every pose.
        let tucked = matches!(look.top, Shirt::Dress | Shirt::Coat | Shirt::Overalls)
            || matches!(look.bottom, Bottom::Skirt | Bottom::Long);
        if !tucked {
            self.part(
                Solid::Drum,
                [0., y + 0.014, 0.],
                [
                    (breadth * 0.905).max(b.hips * 1.045),
                    0.094,
                    (depth * 0.93).max(0.206 * weight),
                ],
                top,
            );
        }
        self.orb(
            [0., y + 0.544, 0.006],
            [0.217, 0.065, 0.183],
            trim.shade(0.986),
        );
        self.orb([0., y + 0.549, 0.007], [0.176, 0.065, 0.154], skin);
        let collar = matches!(
            look.top,
            Shirt::Button | Shirt::Blazer | Shirt::Polo | Shirt::Coat
        );
        let jacket = matches!(look.top, Shirt::Blazer | Shirt::Sweater | Shirt::Coat);
        if jacket || look.top == Shirt::Button {
            for j in 0..6 {
                let at = y + 0.069 + 0.071 * j as f32;
                let z = [0.434, 0.42, 0.44, 0.472, 0.491, 0.485][j] * depth;
                self.orb([0., at, z], [0.016, 0.016, 0.016], trim);
                self.round(
                    [0., at, z - 0.006],
                    [
                        if jacket {
                            0.107 - j as f32 * 0.006
                        } else {
                            0.016
                        },
                        0.081,
                        0.017,
                    ],
                    if jacket { trim } else { top.shade(0.86) },
                );
            }
        }
        if collar {
            for s in [-1., 1.] {
                self.pad(
                    [s * 0.051, y + 0.504, depth * 0.355],
                    [0.068, 0.096, 0.03],
                    if jacket { top.shade(0.854) } else { trim },
                )
                .pitch(-0.421)
                .tilt(-0.435 * s)
                .turn(-0.251 * s);
            }
        }
        if look.top == Shirt::Hoodie {
            self.pad(
                [0., y + 0.496, -depth * 0.466],
                [breadth * 0.831, 0.224, 0.131],
                top,
            );
            self.pad(
                [0., y + 0.121, depth * 0.348],
                [breadth * 0.601, 0.157, 0.071],
                top.shade(0.873),
            );
            for s in [-1., 1.] {
                self.rod(
                    [s * 0.04, y + 0.544, depth * 0.425],
                    [s * 0.043, y + 0.386, depth * 0.531],
                    0.009,
                    trim,
                );
            }
        }
        if look.top == Shirt::Overalls {
            self.pad(
                [0., y + 0.218, depth * 0.399],
                [breadth * 0.581, 0.351, 0.057],
                b.bottom,
            );
            for s in [-1., 1.] {
                self.round(
                    [s * r * 0.45, y + 0.447, depth * 0.397],
                    [0.054, 0.25, 0.029],
                    b.bottom,
                )
                .pitch(-0.12);
                self.orb(
                    [s * r * 0.45, y + 0.361, depth * 0.498],
                    [0.019, 0.019, 0.013],
                    BRASS,
                );
            }
        }
        if look.top == Shirt::Stripe {
            for (j, rad) in [0.912, 0.867, 0.833, 0.891, 0.949, 0.958]
                .into_iter()
                .enumerate()
            {
                self.tube(
                    [0., y + 0.011 + j as f32 * 0.084, 0.],
                    [breadth * rad, 0.035, depth * (rad + 0.064)],
                    trim,
                );
            }
        }
        if matches!(look.top, Shirt::Coat | Shirt::Dress) {
            self.tube(
                [0., y + 0.065, 0.],
                [breadth * 0.934, 0.037, depth * 0.969],
                trim,
            );
        }
        if look.necklace {
            for s in [-1., 1.] {
                self.rod(
                    [s * 0.084, y + 0.559, depth * 0.194],
                    [0., y + 0.419, depth * 0.564],
                    0.006,
                    BRASS,
                );
            }
            self.orb([0., y + 0.41, depth * 0.57], [0.03, 0.039, 0.022], BRASS);
        }
        self.transform(
            start,
            hip,
            Quat::from_rotation_arc(Vec3::Y, unit),
            Vec3::ZERO,
        );
    }
}
