//! The sculpture itself. All measurements are metres on an adult of average
//! height. A child or a tall person is the same sculpture at another scale.
use super::{
    field::*,
    rig::{Follows, Rest, UPPER_ARM, side},
};
use crate::life::people::*;
use glam::{Vec3, vec2, vec3};

/// Sliders, from about minus one half to one half.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub breadth: f32,
    pub hips: f32,
    pub weight: f32,
    /// How far the figure narrows at the waist.
    pub curve: f32,
    pub jaw: f32,
    pub cheeks: f32,
    pub nose: f32,
    pub lips: f32,
    pub eye_size: f32,
    pub eye_gap: f32,
    pub young: f32,
    pub aged: f32,
}

#[derive(Clone, Copy)]
pub struct Shape {
    pub b: Build,
    pub r: Rest,
    pub look: Outfit,
    pub hair: Hair,
    pub beard: FacialHair,
}
/// Radius and place of the eyeball in the face's own metres.
pub const EYE: f32 = 0.0152;

fn even(p: Vec3) -> Vec3 {
    vec3(p.x.abs(), p.y, p.z)
}
impl Shape {
    pub fn eye(&self) -> (Vec3, f32) {
        let b = self.b;
        let r = EYE * (1. + 0.16 * b.eye_size + 0.1 * b.young);
        (
            vec3(0.0322 + 0.005 * b.eye_gap, 0.001, 0.0668 - 0.4 * (r - EYE)),
            r,
        )
    }
    fn torso(&self, p: Vec3) -> f32 {
        let Build {
            breadth,
            hips,
            weight,
            curve,
            aged,
            ..
        } = self.b;
        let q = even(p);
        let slim = 1. - 0.10 * curve - 0.03 * self.b.young;
        let mut d = egg(
            q,
            vec3(0., 0.925, -0.008),
            vec3(0.152 * hips, 0.118, 0.104 * weight),
        );
        d = join(
            d,
            egg(
                q,
                vec3(0.062 * hips, 0.878, -0.05),
                vec3(0.078 * hips, 0.086, 0.07 * weight),
            ),
            0.05,
        );
        d = join(
            d,
            egg(
                q,
                vec3(0., 1.055, 0.004),
                vec3(
                    0.1285 * slim * (0.5 * breadth + 0.5 * hips),
                    0.14,
                    0.09 * weight,
                ),
            ),
            0.09,
        );
        let belly = (weight - 1.).max(0.) + 0.05 * aged;
        d = join(
            d,
            egg(q, vec3(0., 1.03, 0.03), vec3(0.1, 0.1, 0.066 + belly * 0.2)),
            0.07,
        );
        d = join(
            d,
            egg(
                q,
                vec3(0., 1.235, -0.01),
                vec3(0.143 * breadth, 0.18, 0.099 * weight),
            ),
            0.08,
        );
        let bust = curve * curve;
        d = join(
            d,
            egg(
                q,
                vec3(
                    0.064 * breadth,
                    1.285 - 0.02 * curve,
                    0.046 * weight + 0.012 * curve,
                ),
                vec3(
                    0.07 - 0.004 * bust,
                    0.058 + 0.006 * bust,
                    0.041 + 0.024 * bust,
                ) * (1. - 0.35 * self.b.young),
            ),
            0.045,
        );
        // Shoulder blades, collar bones and the slope up to the neck.
        let s = self.r.shoulder[1];
        d = join(
            d,
            cone(
                q,
                vec3(0.03, 1.4, -0.03),
                s + vec3(-0.014, 0.0, -0.002),
                0.062,
                0.046,
            ),
            0.05,
        );
        d = join(
            d,
            cone(
                q,
                vec3(0.1, 1.402, -0.022),
                vec3(0.018, 1.5, -0.026),
                0.028,
                0.04,
            ),
            0.05,
        );
        d
    }
    fn neck(&self, p: Vec3) -> f32 {
        let w = 0.0465 + 0.006 * (self.b.breadth - 1.) + 0.012 * (self.b.weight - 1.)
            - 0.004 * self.b.curve
            - 0.006 * self.b.young;
        let top = self.r.nape() + vec3(0., 0.045, 0.012) * self.r.head_scale;
        cone(p, vec3(0., 1.41, -0.024), top, w + 0.007, w)
    }
    fn arm(&self, p: Vec3) -> f32 {
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let w = self.b.weight.sqrt() * (1. - 0.05 * self.b.curve) * (1. - 0.09 * self.b.young);
        let (s, e, h) = (r.shoulder[i], r.elbow[i], r.wrist[i]);
        let mut d = ball(p, s + (e - s) * 0.1, 0.0475 * w);
        d = join(d, cone(p, s, e, 0.0435 * w, 0.0345 * w), 0.03);
        d = join(
            d,
            cone(
                p,
                s.lerp(e, 0.36) + Vec3::Z * 0.008,
                s.lerp(e, 0.72) + Vec3::Z * 0.006,
                0.038 * w,
                0.034 * w,
            ),
            0.03,
        );
        d = join(
            d,
            cone(p, e, e.lerp(h, 0.42), 0.0345 * w, 0.0375 * w),
            0.025,
        );
        join(
            d,
            oval(
                p,
                e.lerp(h, 0.3),
                h,
                0.0365 * w,
                0.0275 * w,
                vec3(0.86, 1., 1.),
            ),
            0.02,
        )
    }
    pub fn hand(&self, p: Vec3) -> f32 {
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let s = side(i);
        let y = (r.wrist[i] - r.elbow[i]).normalize();
        // The palm faces the thigh, with the thumb in front.
        let z = (Vec3::Z - y * y.z).normalize();
        let x = y.cross(z) * -s;
        let to = p - r.wrist[i];
        let q = vec3(
            to.dot(x) * if x.x * s > 0. { 1. } else { -1. },
            to.dot(y),
            to.dot(z),
        );
        // From here x points away from the body, y towards the fingers.
        let mut d = oval(
            q,
            vec3(0., -0.02, 0.),
            vec3(0., 0.03, 0.002),
            0.0275,
            0.031,
            vec3(0.62, 1., 1.),
        );
        d = join(
            d,
            slab(
                q,
                vec3(-0.001, 0.052, 0.001),
                vec3(0.0135, 0.036, 0.037),
                0.0125,
            ),
            0.016,
        );
        for (k, (len, at)) in [
            (0.066, 0.0285),
            (0.076, 0.0095),
            (0.071, -0.0095),
            (0.054, -0.0275),
        ]
        .into_iter()
        .enumerate()
        {
            let base = vec3(0., 0.081 - 0.004 * (k as f32 - 1.).abs(), at);
            let mid = base + vec3(-0.007 - 0.002 * k as f32, len * 0.52, at * 0.08);
            let tip = mid + vec3(-0.017 - 0.003 * k as f32, len * 0.42, -at * 0.05);
            let finger = cone(q, base, mid, 0.0098, 0.0089).min(cone(q, mid, tip, 0.0089, 0.0073));
            d = join(d, finger, 0.006);
        }
        let root = vec3(-0.004, 0.018, 0.026);
        let knuckle = vec3(-0.013, 0.052, 0.05);
        d = join(d, cone(q, root, knuckle, 0.0155, 0.0112), 0.014);
        join(
            d,
            cone(q, knuckle, vec3(-0.018, 0.083, 0.054), 0.0108, 0.0085),
            0.005,
        )
    }
    fn leg(&self, p: Vec3) -> f32 {
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let w = self.b.weight.sqrt() * (0.55 + 0.45 * self.b.hips) * (1. - 0.05 * self.b.young);
        let (a, k, f) = (r.leg[i], r.knee[i], r.ankle[i]);
        let mut d = cone(p, a - Vec3::Y * 0.02, k, 0.0835 * w, 0.0525 * w);
        d = join(
            d,
            cone(
                p,
                a.lerp(k, 0.2) + Vec3::Z * 0.012,
                a.lerp(k, 0.75) + Vec3::Z * 0.012,
                0.066 * w,
                0.052 * w,
            ),
            0.03,
        );
        d = join(d, cone(p, k, f, 0.0465 * w, 0.0325 * w), 0.03);
        join(
            d,
            egg(
                p,
                k.lerp(f, 0.3) - Vec3::Z * 0.017,
                vec3(0.05, 0.12, 0.05) * w,
            ),
            0.04,
        )
    }
    /// The whole body without the head.
    pub fn limbs(&self, p: Vec3) -> f32 {
        let mut d = f32::MAX;
        if p.y > 0.6 {
            d = self.torso(p);
        }
        if p.y > 0.55 && p.x.abs() > 0.07 {
            d = join(d, self.arm(p), 0.028);
        }
        if p.y < 1.05 {
            let legs = self.leg(p);
            // Keep the thighs apart below the seat.
            d = if d == f32::MAX {
                legs
            } else {
                join(d, legs, 0.05)
            };
        }
        if p.y > 1.26 {
            d = join(d, self.neck(p), 0.05);
        }
        d
    }
    pub fn skin(&self, p: Vec3) -> f32 {
        let body = self.limbs(p);
        if p.y < 1.4 {
            return body;
        }
        join(body, self.head(self.r.face(p)) * self.r.head_scale, 0.022)
    }

    /// The head in its own metres, looking along Z.
    fn skull(&self, q: Vec3) -> f32 {
        let b = self.b;
        let wide = 0.0755 + 0.003 * b.cheeks;
        let mut d = egg(q, vec3(0., 0.036, -0.014), vec3(wide, 0.0865, 0.0955));
        d = join(
            d,
            egg(
                q,
                vec3(0., -0.02, 0.018),
                vec3(0.0655 + 0.005 * b.cheeks, 0.084, 0.0705),
            ),
            0.03,
        );
        let narrow = 0.005 * b.curve + 0.003 * b.young;
        d = join(
            d,
            egg(
                q,
                vec3(0., -0.066, 0.026),
                vec3(0.0475 + 0.011 * b.jaw - narrow, 0.043, 0.055),
            ),
            0.03,
        );
        // Full cheeks, so the face has no hollows.
        d = join(
            d,
            egg(
                q,
                vec3(0.034, -0.05, 0.047),
                vec3(0.022 + 0.004 * b.cheeks + 0.006 * b.young, 0.03, 0.028),
            ),
            0.03,
        );
        d
    }
    pub fn head(&self, p: Vec3) -> f32 {
        let b = self.b;
        let q = even(p);
        let mut d = self.skull(q);
        let long = 0.006 * b.jaw - 0.006 * b.young;
        d = join(
            d,
            egg(
                q,
                vec3(0., -0.1 - long, 0.063),
                vec3(0.021 + 0.006 * b.jaw, 0.0145, 0.0165),
            ),
            0.022,
        );
        // Jaw line back to the ear.
        d = join(
            d,
            cone(
                q,
                vec3(0.017, -0.097 - long * 0.7, 0.05),
                vec3(0.0515 + 0.006 * b.jaw - 0.003 * b.curve, -0.05, -0.004),
                0.011,
                0.013,
            ),
            0.034,
        );
        let bone = 0.0175 + 0.004 * b.cheeks + 0.004 * b.young;
        d = join(
            d,
            egg(
                q,
                vec3(0.0445, -0.023 - 0.004 * b.young, 0.0535),
                vec3(0.0205, bone, 0.0205),
            ),
            0.032,
        );
        // Brow, and the hollow below it.
        d = join(
            d,
            cone(
                q,
                vec3(0., 0.0245, 0.0815),
                vec3(0.052, 0.024, 0.058),
                0.0066 - 0.0012 * b.curve,
                0.006,
            ),
            0.026,
        );
        let (eye, r) = self.eye();
        d = carve(
            d,
            egg(
                q,
                eye + vec3(-0.001, 0.001, 0.0245),
                vec3(0.0215, 0.0135, 0.0165),
            ),
            0.014,
        );
        // Lids close over the ball, then open to an almond.
        d = join(d, ball(q, eye, r + 0.0019), 0.0055);
        let at = vec2(q.x - eye.x, q.y - eye.y);
        let lift = 0.0016 * (at.x / r);
        let round = 0.0205 * (r / EYE);
        let tall = 0.0066 * (r / EYE) * (1. + 0.12 * b.young - 0.12 * b.aged);
        let upper = at.distance(vec2(0., lift - round + tall * 1.12)) - round;
        let lower = at.distance(vec2(0., lift + round - tall * 0.8)) - round;
        let almond = upper.max(lower).max(eye.z - q.z);
        d = carve(d, almond, 0.0012);
        // Nose: bridge, tip and wings.
        let n = 1. + 0.22 * b.nose - 0.14 * b.young;
        let tip = vec3(0., -0.0345, 0.0965 + 0.007 * n);
        d = join(
            d,
            cone(
                q,
                vec3(0., 0.013, 0.0805),
                tip + vec3(0., 0.004, -0.004),
                0.0068,
                0.0084 * n,
            ),
            0.013,
        );
        d = join(d, egg(q, tip, vec3(0.0098 * n, 0.0085, 0.0095)), 0.008);
        d = join(
            d,
            egg(
                q,
                tip + vec3(0.0108 * n, -0.0028, -0.0095),
                vec3(0.0066, 0.0066, 0.009),
            ),
            0.0055,
        );
        d = carve(
            d,
            egg(
                q,
                tip + vec3(0.0058 * n, -0.0105, -0.005),
                vec3(0.0034, 0.0035, 0.0052),
            ),
            0.003,
        );
        // The mound of the mouth, two lips and the line between them.
        let full = 1. + 0.3 * b.lips;
        d = join(
            d,
            egg(q, vec3(0., -0.0625, 0.066), vec3(0.029, 0.024, 0.0245)),
            0.018,
        );
        d = join(
            d,
            egg(
                q,
                vec3(0.0072, -0.058, 0.0885),
                vec3(0.0165, 0.0046 * full, 0.0058),
            ),
            0.0065,
        );
        d = join(
            d,
            egg(
                q,
                vec3(0., -0.0682, 0.0878),
                vec3(0.0175, 0.0056 * full, 0.0062),
            ),
            0.0065,
        );
        d = carve(
            d,
            cone(
                q,
                vec3(0., -0.0628, 0.098),
                vec3(0.0245, -0.0622, 0.085),
                0.0021,
                0.0013,
            ),
            0.005,
        );
        d = carve(
            d,
            egg(q, vec3(0., -0.0485, 0.0955), vec3(0.0032, 0.006, 0.0035)),
            0.005,
        );
        if b.aged > 0. {
            d = carve(
                d,
                cone(
                    q,
                    vec3(0.019, -0.036, 0.0885),
                    vec3(0.031, -0.064, 0.0755),
                    0.002,
                    0.0016,
                ),
                0.006,
            );
        }
        // Ears.
        let ear = vec3(0.0775 + 0.003 * b.cheeks, -0.006, -0.012);
        let e = q - ear;
        let e = vec3(e.x - e.z * -0.35, e.y, e.z);
        let mut lobe = egg(e, vec3(0.003, 0.003, 0.), vec3(0.0072, 0.029, 0.0175));
        lobe = carve(
            lobe,
            egg(e, vec3(0.0085, 0.004, 0.003), vec3(0.0052, 0.0185, 0.0095)),
            0.004,
        );
        join(d, lobe, 0.007)
    }

    // ---- Hair -----------------------------------------------------------

    /// Hair grows inside this line, from the brow over the ears to the nape.
    fn hairline(&self, q: Vec3, brow: f32) -> f32 {
        // The forehead below this height, and the cheek before this line, are bare.
        let top = q.y - brow + 4.2 * q.x * q.x;
        let temple =
            0.052 - 0.058 * smooth(0.052, -0.018, q.y) - 0.034 * smooth(-0.022, -0.05, q.y);
        let nape = -0.066 - q.y - 0.55 * (q.z + 0.05).max(0.);
        -both(top, temple - q.z, 0.022).min(-nape * 0.8).min(1.)
    }
    fn lock(q: Vec3, path: [Vec3; 3], r: [f32; 3], squash: Vec3) -> f32 {
        let at = |t: f32| path[0].lerp(path[1], t).lerp(path[1].lerp(path[2], t), t);
        let wide = |t: f32| (r[0] + (r[1] - r[0]) * t) * (1. - t) + (r[1] + (r[2] - r[1]) * t) * t;
        let mut d = f32::MAX;
        for i in 0..5 {
            let (a, b) = (i as f32 / 5., (i + 1) as f32 / 5.);
            d = d.min(oval(q, at(a), at(b), wide(a), wide(b), squash));
        }
        d
    }
    /// Volume in the face's metres, or nothing for a shaved head.
    pub fn hair(&self, p: Vec3) -> f32 {
        use Hair::*;
        let q = self.r.face(p);
        let e = even(q);
        let skull = self.skull(e);
        let turn = q.x.atan2(q.z + 0.02);
        // Combed ridges, running away from the crown.
        let comb = |n: f32, wave: f32| {
            0.0011 * (turn * n + 5. * (q.y * 23.).sin() * wave).sin()
                + 0.0007 * (turn * n * 2.3 + q.y * 41.).sin()
        };
        let cap = |thick: f32, brow: f32, k: f32| {
            let top = smooth(-0.03, 0.09, q.y);
            both(
                skull - thick * (0.45 + 0.55 * top),
                self.hairline(q, brow),
                k,
            )
        };
        let d = match self.hair {
            Bald => 1.,
            Fade => {
                cap(0.0045 + 0.007 * smooth(0.03, 0.075, q.y), 0.08, 0.004)
                    + 0.0004 * (turn * 60.).sin()
            }
            Crop => cap(0.0115, 0.082, 0.006) + comb(26., 0.6),
            Coils | Curl => {
                let big = self.hair == Curl;
                let f = if big { 118. } else { 190. };
                let bump = (q.x * f).sin() * (q.y * f + 1.).cos()
                    + (q.y * f).sin() * (q.z * f + 2.).cos()
                    + (q.z * f).sin() * (q.x * f).cos();
                let thick = if big { 0.036 } else { 0.021 };
                let round = egg(q, vec3(0., 0.05, -0.02), vec3(0.075, 0.075, 0.092) + thick);
                both(skull - thick, round, 0.02).max(self.hairline(q, 0.08) - 0.003)
                    + bump * if big { 0.0036 } else { 0.0022 }
            }
            Pixie | Wave | Part => {
                let thick = if self.hair == Wave { 0.02 } else { 0.0145 };
                let mut d = cap(thick, 0.08, 0.007);
                // Sections swept from a side parting across the forehead.
                for i in 0..6 {
                    let t = i as f32 / 5.;
                    let root = vec3(0.034 - 0.012 * t, 0.118 - 0.012 * t, 0.045 - 0.075 * t);
                    let bend = vec3(-0.035 - 0.02 * t, 0.128 - 0.01 * t, 0.082 - 0.085 * t);
                    let end = vec3(-0.079 - 0.004 * t, 0.03 - 0.02 * t, 0.055 - 0.075 * t);
                    d = join(
                        d,
                        Self::lock(q, [root, bend, end], [0.012, 0.0185, 0.006], Vec3::ONE),
                        0.009,
                    );
                }
                for i in 0..4 {
                    let t = i as f32 / 3.;
                    let root = vec3(0.036, 0.117 - 0.008 * t, 0.035 - 0.07 * t);
                    let end = vec3(0.081, 0.018 - 0.02 * t, 0.042 - 0.07 * t);
                    d = join(
                        d,
                        Self::lock(
                            q,
                            [root, vec3(0.076, 0.105, 0.045 - 0.075 * t), end],
                            [0.01, 0.0135, 0.005],
                            Vec3::ONE,
                        ),
                        0.009,
                    );
                }
                let wave = if self.hair == Wave {
                    0.0028 * (q.y * 74. + turn * 2.).sin()
                } else {
                    0.
                };
                d + comb(19., 1.) + wave
            }
            Bob | Fringe | Long => {
                let long = self.hair == Long;
                let hem = if long { -0.27 } else { -0.088 };
                let drop = smooth(0.02, -0.09, q.y);
                let mut d = cap(0.017, 0.082, 0.008);
                // A curtain hanging from the widest part of the head.
                let flare = 0.084 + 0.007 * drop - 0.016 * smooth(-0.005, 0.06, q.y)
                    + if long { 0. } else { 0.003 };
                let ring = vec2(
                    q.x / flare,
                    (q.z + 0.018 + 0.008 * drop)
                        / (0.094 + 0.004 * drop - 0.014 * smooth(-0.005, 0.06, q.y)),
                );
                let shell = (ring.length() - 1.) * 0.086;
                let thick = 0.0125 - 0.003 * drop;
                let sheet = both(shell.abs() - thick, (q.y - 0.055).max(hem - q.y), 0.016);
                let open = 0.018 - q.z - 0.10 * (-0.02 - q.y).clamp(0., 0.12)
                    + if long { 0.012 } else { 0.006 };
                d = join(d, both(sheet, -open, 0.012), 0.014);
                if long {
                    for s in [-1., 1.] {
                        let a = vec3(s * 0.07, 0.01, 0.025);
                        let b = vec3(s * 0.099, -0.1, 0.02);
                        let c = vec3(s * 0.082, -0.235, 0.05);
                        d = join(
                            d,
                            Self::lock(q, [a, b, c], [0.012, 0.021, 0.007], vec3(1., 1., 0.9)),
                            0.016,
                        );
                    }
                }
                if self.hair == Fringe {
                    for i in -4..=4 {
                        let x = i as f32 * 0.0125;
                        let end = vec3(x * 1.22, 0.034 - 0.02 * (x * 9.).abs(), 0.091 - x * x * 7.);
                        d = join(
                            d,
                            Self::lock(
                                q,
                                [
                                    vec3(x * 0.35, 0.121, 0.03),
                                    vec3(x * 0.95, 0.103, 0.094 - x * x * 5.),
                                    end,
                                ],
                                [0.009, 0.0125, 0.005],
                                Vec3::ONE,
                            ),
                            0.006,
                        );
                    }
                } else {
                    for s in [-1., 1.] {
                        let end = vec3(s * 0.0775, -0.02, 0.056);
                        d = join(
                            d,
                            Self::lock(
                                q,
                                [
                                    vec3(s * 0.008, 0.123, 0.02),
                                    vec3(s * 0.057, 0.118, 0.074),
                                    end,
                                ],
                                [0.01, 0.0155, 0.008],
                                Vec3::ONE,
                            ),
                            0.011,
                        );
                    }
                }
                d + comb(23., 0.5) * (1. + drop)
            }
            Bun | Pony | Braid | Twin => {
                let mut d = cap(0.0085, 0.084, 0.006);
                match self.hair {
                    Bun => {
                        d = join(
                            d,
                            ball(
                                q,
                                vec3(0., 0.122, -0.066),
                                0.036 + 0.0014 * (turn * 9. + q.y * 120.).sin(),
                            ),
                            0.008,
                        )
                    }
                    Pony => {
                        let a = vec3(0., 0.068, -0.106);
                        let path = [a, vec3(0., 0.095, -0.2), vec3(0., -0.13, -0.158)];
                        d = join(d, ball(q, a, 0.019), 0.008);
                        d = join(
                            d,
                            Self::lock(q, path, [0.017, 0.036, 0.009], Vec3::ONE),
                            0.006,
                        );
                    }
                    Twin => {
                        let bump = (q.x * 150.).sin() * (q.y * 150.).cos() + (q.z * 150.).sin();
                        d = join(
                            d,
                            ball(e, vec3(0.071, 0.105, -0.034), 0.043) + 0.0024 * bump,
                            0.006,
                        );
                    }
                    _ => {
                        for i in 0..9 {
                            let t = i as f32 / 8.;
                            let at = vec3(
                                0.071 + 0.013 * (t * 3.1).sin(),
                                -0.045 - 0.2 * t,
                                -0.055 + 0.085 * t,
                            );
                            let r = 0.0175 - 0.006 * t;
                            d = join(d, egg(e, at, vec3(r, r * 0.92, r)), 0.0045);
                        }
                    }
                }
                d + comb(30., 0.)
            }
            Locks => {
                let mut d =
                    cap(0.014, 0.08, 0.006) + 0.0018 * (turn * 21.).sin() * (q.y * 60.).cos();
                for i in 0..17 {
                    let a = -2.05 + 4.1 * i as f32 / 16. + std::f32::consts::PI;
                    let long = 0.165 + 0.04 * (i as f32 * 2.7).sin();
                    let (s, c) = a.sin_cos();
                    let top = vec3(s * 0.076, 0.045, c * 0.09 - 0.016);
                    let end = vec3(s * 0.093, 0.03 - long, c * 0.098 - 0.02);
                    let twist = 0.0009 * ((q.y * 260.) + i as f32).sin();
                    d = join(d, cone(q, top, end, 0.0098, 0.0072) + twist, 0.004);
                }
                d
            }
        };
        let d = if self.look.hat == Hat::None || self.look.hat == Hat::Band {
            d
        } else {
            // Pressed flat under a hat.
            both(d, skull - 0.007 + 1.5 * (0.052 - q.y).max(0.), 0.008)
        };
        d * self.r.head_scale
    }
    pub fn whiskers(&self, p: Vec3) -> f32 {
        let q = self.r.face(p);
        let e = even(q);
        let skin = self.head(q);
        let rough = 0.0006 * ((q.x * 900.).sin() + (q.y * 700.).cos());
        let mouth = egg(e, vec3(0., -0.0635, 0.09), vec3(0.0235, 0.0115, 0.03));
        let lip = egg(e, vec3(0.013, -0.0495, 0.088), vec3(0.0185, 0.0068, 0.02));
        let chin = egg(e, vec3(0., -0.099, 0.062), vec3(0.027, 0.024, 0.036));
        let cheek = (e.y + 0.052 - 0.9 * (e.x - 0.045).max(0.) + 0.35 * (0.04 - e.z).max(0.))
            .max(0.012 - e.z);
        let zone = match self.beard {
            FacialHair::Mustache => lip,
            FacialHair::Goatee => lip.min(chin),
            FacialHair::Beard => lip.min(cheek),
            _ => return 1.,
        };
        let thick = if self.beard == FacialHair::Beard {
            0.0075
        } else {
            0.0045
        };
        carve(both(skin - thick + rough, zone, 0.004), mouth, 0.004) * self.r.head_scale
    }

    // ---- Clothing -------------------------------------------------------

    pub fn sleeves(&self) -> f32 {
        match self.look.top {
            Shirt::Tee | Shirt::Stripe | Shirt::Overalls => 0.17,
            Shirt::Polo => 0.19,
            Shirt::Dress => 0.12,
            _ => 1.,
        }
    }
    pub fn dress(&self) -> bool {
        self.look.top == Shirt::Dress
    }
    pub fn skirted(&self) -> bool {
        self.dress() || matches!(self.look.bottom, Bottom::Skirt | Bottom::Long)
    }
    /// Loose cloth. The offset grows where a garment hangs free.
    pub fn top(&self, p: Vec3) -> f32 {
        use Shirt::*;
        let t = self.look.top;
        let (ease, hem) = match t {
            Tee | Stripe | Overalls => (0.0095, 0.872),
            Polo => (0.0105, 0.868),
            Button => (0.0115, 0.862),
            Knit | Hoodie => (0.0195, 0.878),
            Sweater => (0.0185, 0.85),
            Blazer => (0.0205, 0.812),
            Coat => (0.0225, 0.9),
            Dress => (0.0085, 0.95),
        };
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let q = even(p);
        let low = smooth(1.12, 0.9, p.y);
        // Cloth bridges the chest and falls from it rather than clinging.
        let mut trunk = self.torso(p);
        if p.y < 1.08 {
            trunk = join(trunk, self.leg(p), 0.05);
        }
        trunk -= ease + 0.007 * low;
        if t != Dress {
            let drape = egg(
                q,
                vec3(0., 1.06, 0.004),
                vec3(
                    0.137 * (0.5 * self.b.breadth + 0.5 * self.b.hips),
                    0.33,
                    0.1 * self.b.weight,
                ) + ease,
            );
            trunk = join(trunk, drape, 0.05);
        }
        let fold = 0.0028 * low * (q.x * 46. + p.y * 38. + 2. * (p.y * 21.).sin()).sin()
            + 0.0018
                * smooth(1.2, 1.32, p.y)
                * (q.x * 60. - p.y * 70.).sin()
                * smooth(0.06, 0.12, q.x);
        trunk += fold;
        trunk = both(trunk, hem - p.y, 0.007);
        let (s, e, h) = (r.shoulder[i], r.elbow[i], r.wrist[i]);
        let dir = (e - s).normalize();
        let along = (p - s).dot(dir);
        let mut sleeve = self.arm(p) - ease * 0.92;
        let cut = self.sleeves();
        if cut < 0.5 {
            let flare = 0.012 * smooth(0., cut, along);
            sleeve = both(sleeve - flare, along - cut, 0.004);
        } else {
            let past = (p - e).dot((h - e).normalize());
            let crease = (-((along - UPPER_ARM) / 0.06).powi(2)).exp();
            sleeve += 0.003 * crease * ((p.y * 170.) + p.z * 60.).sin();
            sleeve += 0.0016 * (along * 63. + p.z * 40.).sin();
            let cuff = if matches!(t, Knit | Hoodie | Sweater) {
                0.005
            } else {
                -0.003
            };
            sleeve += cuff * smooth(0.2, 0.225, past) - 0.004 * smooth(0.12, 0.19, past);
            sleeve = both(sleeve, past - 0.243, 0.004);
        }
        let mut d = if q.x > 0.06 {
            join(trunk, sleeve, 0.024)
        } else {
            trunk
        };
        if t == Coat {
            d = join(d, self.flare(p, 1.0, 0.5, 0.03, 0.05), 0.03);
        }
        if t == Hoodie {
            let hood = egg(p, vec3(0., 1.44, -0.072), vec3(0.103, 0.062, 0.05));
            let inner = egg(p, vec3(0., 1.478, -0.04), vec3(0.073, 0.05, 0.056));
            d = join(d, carve(hood, inner, 0.012), 0.022);
            d = join(
                d,
                slab(
                    p,
                    vec3(0., 1.0, 0.088 * self.b.weight + 0.012),
                    vec3(0.092, 0.058, 0.026),
                    0.012,
                ),
                0.008,
            );
        }
        // Neck opening.
        let (at, size) = self.neckline();
        d = carve(d, egg(p, at, size), 0.005);
        if matches!(t, Blazer | Coat | Sweater) {
            // Open to the button, with the shirt showing between.
            let button = if t == Blazer { 1.13 } else { 1.2 };
            let vee = (q.x - (p.y - button) * 0.235).max(-p.z + 0.02);
            d = carve(d, vee, 0.006);
            d = carve(
                d,
                (q.x - 0.0016).max(-p.z + 0.02).max(p.y - button - 0.02),
                0.004,
            );
        }
        if matches!(t, Button | Polo | Blazer | Coat) {
            // Drawn finer, in a layer of its own.
            d = both(d, p.y - 1.482, 0.004);
        }
        if t == Knit {
            let roll = hoop(p, vec3(0., 1.452, -0.008), vec2(0.066, 0.068), 0.0105);
            d = join(d, roll, 0.006);
        }
        d
    }
    fn neckline(&self) -> (Vec3, Vec3) {
        use Shirt::*;
        match self.look.top {
            Button | Polo | Knit | Hoodie => (vec3(0., 1.487, 0.0), vec3(0.069, 0.052, 0.074)),
            Dress => (vec3(0., 1.48, 0.03), vec3(0.095, 0.085, 0.085)),
            _ => (vec3(0., 1.488, 0.012), vec3(0.078, 0.064, 0.08)),
        }
    }
    /// A sewn band finishes a plain neckline.
    pub fn band(&self, p: Vec3) -> f32 {
        let (at, size) = self.neckline();
        // Proud of the cloth it finishes.
        let proud = if self.look.top == Shirt::Hoodie {
            0.021
        } else {
            0.0134
        };
        both(
            egg(p, at, size).abs() - 0.0064,
            self.limbs(p) - proud,
            0.003,
        )
    }
    pub fn banded(&self) -> bool {
        matches!(
            self.look.top,
            Shirt::Tee | Shirt::Stripe | Shirt::Overalls | Shirt::Dress | Shirt::Hoodie
        )
    }
    pub fn collared(&self) -> bool {
        matches!(
            self.look.top,
            Shirt::Button | Shirt::Polo | Shirt::Blazer | Shirt::Coat
        )
    }
    /// A stand around the neck which folds over into two points.
    pub fn collar(&self, p: Vec3) -> f32 {
        let q = even(p);
        let out = if matches!(self.look.top, Shirt::Blazer | Shirt::Coat) {
            0.011
        } else {
            0.
        };
        let fit = 0.94 + 0.35 * (self.b.breadth - 1.);
        let y = p.y + 0.27 * (p.z + 0.02);
        let front = smooth(0.0, 0.05, p.z);
        let fall = (1.488 - y).max(0.);
        let grow = 0.35 * fall + 5.5 * fall * fall;
        let round = vec2(0.066 * fit + out + grow, 0.068 + out + grow * 0.75);
        let ring = (vec2(p.x / round.x, (p.z + 0.012) / round.y).length() - 1.) * round.x;
        let band = ring.abs() - 0.0043;
        let point = 0.03 * front * smooth(0.062, 0.02, q.x);
        let edge = (y - 1.489).max(1.447 - point - y);
        let gap = 0.005 + 0.42 * (1.482 - y).max(0.) - q.x;
        both(band, if p.z > 0. { edge.max(gap) } else { edge }, 0.0035)
    }
    /// The shirt worn beneath an open jacket.
    pub fn under(&self, p: Vec3) -> f32 {
        let d = self.limbs(p) - 0.0062;
        let d = both(
            d,
            (0.95 - p.y)
                .max(p.x.abs() - 0.115)
                .max(-p.z - 0.01 - smooth(1.36, 1.41, p.y)),
            0.004,
        );
        carve(
            d,
            egg(p, vec3(0., 1.487, 0.0), vec3(0.069, 0.05, 0.072)),
            0.004,
        )
    }
    /// A skirt from the waist, folding more towards the hem.
    fn flare(&self, p: Vec3, waist: f32, hem: f32, spread: f32, fold: f32) -> f32 {
        let t = ((waist - p.y) / (waist - hem)).clamp(0., 1.);
        let hip = smooth(0., 0.13, waist - p.y);
        let turn = p.x.atan2(p.z);
        let wave = 1. + fold * t * (turn * 9. + 1.3 * (turn * 2.).sin()).cos();
        let w = self.b.hips;
        let rx = (0.129 * w + 0.056 * hip * w + spread * t) * wave;
        let rz = (0.1 * self.b.weight + 0.036 * hip + spread * t) * wave;
        let d = (vec2(p.x / rx, (p.z + 0.012) / rz).length() - 1.) * rx.min(rz) * 0.94;
        both(d, (p.y - waist).max(hem - p.y), 0.006)
    }
    pub fn skirt(&self, p: Vec3) -> f32 {
        let (waist, hem) = self.skirt_span();
        let long = hem < 0.4;
        let d = self.flare(
            p,
            waist,
            hem,
            if long { 0.055 } else { 0.05 },
            if long { 0.085 } else { 0.07 },
        );
        if self.dress() {
            d
        } else {
            join(
                d,
                hoop(
                    p,
                    vec3(0., waist - 0.012, -0.01),
                    vec2(0.13 * self.b.hips, 0.1 * self.b.weight),
                    0.013,
                ),
                0.008,
            )
        }
    }
    pub fn skirt_span(&self) -> (f32, f32) {
        match (self.dress(), self.look.bottom) {
            (true, _) => (1.09, 0.53),
            (_, Bottom::Long) => (1.0, 0.13),
            _ => (1.0, 0.565),
        }
    }
    pub fn follows_skirt(&self) -> Follows {
        let (top, hem) = self.skirt_span();
        Follows::Skirt {
            top: top - 0.08,
            hem,
        }
    }
    pub fn trousers(&self, p: Vec3) -> f32 {
        use Bottom::*;
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let (a, k, f) = (r.leg[i], r.knee[i], r.ankle[i]);
        let w = self.b.weight.sqrt() * (0.55 + 0.45 * self.b.hips);
        let (ease, cut, knee, hem) = match self.look.bottom {
            Jeans => (0.0065, 0.062, 0.057, 0.0565),
            Cuff => (0.0085, 0.118, 0.061, 0.051),
            Jog => (0.0135, 0.092, 0.065, 0.05),
            Shorts => (0.0125, 0.53, 0.08, 0.08),
            _ => (0.0105, 0.05, 0.067, 0.069),
        };
        let mut d = f32::MAX;
        if p.y > 0.6 {
            d = self.torso(p) - ease;
        }
        let mut leg = self.leg(p) - ease;
        // Straight cloth from the thigh over the knee to the hem.
        leg = join(leg, cone(p, a.lerp(k, 0.25), k, 0.078 * w, knee * w), 0.02);
        leg = join(leg, cone(p, k, f - Vec3::Y * 0.03, knee * w, hem * w), 0.02);
        let near = |y: f32, r: f32| (-((p.y - y) / r).powi(2)).exp();
        let swirl = (p.y * 118. + p.x * 40. + 3. * (p.z * 17.).sin()).sin();
        leg += swirl
            * (0.0026 * near(k.y, 0.055)
                + 0.0032 * near(cut + 0.035, 0.04)
                + 0.002 * near(0.83, 0.05));
        if self.look.bottom == Shorts {
            leg -= 0.012 * smooth(0.72, 0.54, p.y);
        }
        d = if d == f32::MAX {
            leg
        } else {
            join(d, leg, 0.035)
        };
        d = both(d, (cut - p.y).max(p.y - 1.0), 0.005);
        let ankle = f.lerp(k, ((cut + 0.012 - f.y) / (k.y - f.y)).clamp(0., 1.));
        match self.look.bottom {
            Cuff => join(
                d,
                hoop(p, ankle + Vec3::Y * 0.008, vec2(0.05, 0.053) * w, 0.0125),
                0.003,
            ),
            Jog => join(d, hoop(p, ankle, vec2(0.039, 0.042) * w, 0.0145), 0.005),
            _ => d,
        }
    }
    /// The bib and straps of a pair of overalls.
    pub fn bib(&self, p: Vec3) -> f32 {
        let q = even(p);
        let coat = self.top(p) - 0.0045;
        let front = slab(q, vec3(0., 1.13, 0.1), vec3(0.088, 0.135, 0.12), 0.012);
        let strap = ((q.x - 0.068).abs() - 0.0155)
            .max(1.2 - p.y)
            .max(p.y - 1.47);
        let waist = (p.y - 1.045).max(0.985 - p.y);
        both(coat, front.min(strap).min(waist), 0.004)
    }
    pub fn shoe(&self, p: Vec3) -> f32 {
        let i = usize::from(p.x > 0.);
        let f = self.r.ankle[i];
        let a = -side(i) * 0.11;
        let to = p - vec3(f.x, 0., f.z);
        let q = vec3(
            (to.x * a.cos() + to.z * a.sin()) * side(i),
            to.y,
            to.z * a.cos() - to.x * a.sin(),
        );
        use Shoe::*;
        let kind = self.look.shoes;
        // The outline of a foot, wider at the ball and pointing inwards.
        let along = ((q.z + 0.058) / 0.205).clamp(0., 1.);
        let mid = -0.006 * (along * 3.1).sin() + 0.003;
        let wide = 0.0325 + 0.0135 * smooth(0.2, 0.72, along) - 0.004 * along;
        let plan = vec2(q.x - mid, q.z - (-0.058 + 0.205 * along)).length() - wide;
        let sole = both(plan, (q.y - 0.024).max(0.001 - q.y), 0.006);
        let crown = 0.071 - 0.036 * smooth(0.18, 0.85, along) - 0.008 * smooth(0.85, 1., along);
        let lift = crown.max(0.02);
        let upper = both(
            plan + 0.003 + 0.42 * (q.y - lift * 0.62).max(0.),
            q.y - lift,
            0.022,
        );
        let mut d = join(sole, upper, 0.0035);
        let leg = vec3(0., 0.09, 0.002);
        match kind {
            Boot => {
                d = join(
                    d,
                    cone(
                        q,
                        leg - Vec3::Y * 0.03,
                        vec3(0., 0.235, -0.006),
                        0.0455,
                        0.0535,
                    ),
                    0.03,
                )
                .max(q.y - 0.238)
            }
            Trainer => {
                d = join(
                    d,
                    cone(q, leg - Vec3::Y * 0.03, vec3(0., 0.142, 0.), 0.0445, 0.0465),
                    0.028,
                )
                .max(q.y - 0.14)
            }
            _ => {
                d = join(
                    d,
                    cone(
                        q,
                        vec3(0., 0.05, -0.012),
                        vec3(0., 0.083, -0.008),
                        0.043,
                        0.0425,
                    ),
                    0.02,
                );
                d = carve(
                    d,
                    egg(
                        q,
                        vec3(0., 0.108, -0.006),
                        vec3(0.037, 0.034, if kind == Slip { 0.062 } else { 0.047 }),
                    ),
                    0.004,
                );
            }
        }
        both(d, 0.001 - q.y, 0.004)
    }
    pub fn hat(&self, p: Vec3) -> f32 {
        let q = self.r.face(p);
        let e = even(q);
        let puff = if self.hair == Hair::Bald {
            0.006
        } else {
            0.0135
        };
        let shell = self.skull(e) - puff;
        let slant = q.y + 0.12 * q.z;
        let d = match self.look.hat {
            Hat::None => return 1.,
            Hat::Beanie => {
                let peak = egg(
                    q,
                    vec3(0., 0.075, -0.026),
                    vec3(0.083, 0.088, 0.1) + puff * 0.5,
                );
                let knit = 0.0011 * (q.x.atan2(q.z) * 34.).sin();
                let fold = both(shell - 0.0095, (slant - 0.074).abs() - 0.021, 0.005);
                join(
                    both(join(shell - 0.004, peak, 0.03), 0.055 - slant, 0.004),
                    fold,
                    0.003,
                ) + knit
            }
            Hat::Band => both(shell - 0.0015, (slant - 0.072).abs() - 0.0135, 0.004),
            Hat::Cap => {
                let dome = both(
                    join(
                        shell - 0.003,
                        egg(q, vec3(0., 0.06, -0.012), vec3(0.082, 0.086, 0.1)),
                        0.02,
                    ),
                    0.052 - q.y,
                    0.004,
                );
                let brim = both(
                    (vec2(q.x / 0.077, (q.z - 0.07) / 0.085).length() - 1.) * 0.075,
                    (q.y - 0.058 + 0.28 * (q.z - 0.08).max(0.) + 5. * q.x * q.x).abs() - 0.0042,
                    0.002,
                );
                join(dome, brim.max(0.05 - q.z), 0.004)
            }
            Hat::Sun => {
                let dome = both(
                    join(
                        shell - 0.004,
                        egg(q, vec3(0., 0.062, -0.012), vec3(0.084, 0.082, 0.1)),
                        0.02,
                    ),
                    0.05 - q.y,
                    0.004,
                );
                let flat = vec2(q.x, q.z + 0.01).length();
                let sag = 0.054 - 0.9 * (flat - 0.1).max(0.) * (flat - 0.1).max(0.) * 4.;
                let brim = both(flat - 0.185, (q.y - sag).abs() - 0.0032, 0.003);
                join(dome, brim, 0.008)
            }
        };
        d * self.r.head_scale
    }
}
