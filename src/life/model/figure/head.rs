//! The head, measured in metres from a point between the eyes, looking along
//! Z. Three outlines give the skull its shape: the front of the face, its
//! side and the back of the head. Features are then modelled on top.
use super::{express::Lids, field::*};
use glam::{Vec2, Vec3, vec2, vec3};

/// What makes one face different from the next, from about -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Face {
    /// Soft to strong.
    pub frame: f32,
    pub jaw: f32,
    pub cheeks: f32,
    pub length: f32,
    pub width: f32,
    pub lip_balance: f32,
    pub opening: f32,
    pub chin: f32,
    pub brow: f32,
    pub nose: f32,
    pub bridge: f32,
    pub wings: f32,
    pub tip: f32,
    pub lips: f32,
    pub mouth: f32,
    pub eye_size: f32,
    pub eye_gap: f32,
    pub tilt: f32,
    pub depth: f32,
    pub ears: f32,
    pub weight: f32,
    pub young: f32,
    pub aged: f32,
}

const CORE: Vec3 = vec3(0., 0.005, -0.012);
const STEPS: usize = 72;
/// Distance from the core to the outline at even steps of elevation.
#[derive(Clone, Copy)]
struct Outline([f32; STEPS + 1]);
impl Outline {
    /// A smooth curve through points given as (away, up) from the crown down.
    fn new(points: &[Vec2]) -> Self {
        let polar: Vec<Vec2> = points
            .iter()
            .map(|p| vec2(p.y.atan2(p.x), p.length()))
            .collect();
        // A cubic spline with even bending, so that no knot shows in the light.
        let n = polar.len();
        let h: Vec<f32> = (1..n).map(|i| polar[i].x - polar[i - 1].x).collect();
        let rise = |i: usize| (polar[i + 1].y - polar[i].y) / h[i];
        let (mut c, mut d) = (vec![0.; n], vec![0.; n]);
        // The outline runs level through the crown and below the chin.
        c[0] = 0.5;
        d[0] = 3. * rise(0) / h[0];
        for i in 1..n {
            let (low, mid, high, value) = if i == n - 1 {
                (h[i - 1], 2. * h[i - 1], 0., -6. * rise(i - 1))
            } else {
                (
                    h[i - 1],
                    2. * (h[i - 1] + h[i]),
                    h[i],
                    6. * (rise(i) - rise(i - 1)),
                )
            };
            let m = mid - low * c[i - 1];
            c[i] = high / m;
            d[i] = (value - low * d[i - 1]) / m;
        }
        for i in (0..n - 1).rev() {
            d[i] -= c[i] * d[i + 1];
        }
        Self(std::array::from_fn(|k| {
            let at = (0.5 - k as f32 / STEPS as f32) * std::f32::consts::PI;
            let i = polar[1..n - 1]
                .iter()
                .position(|p| p.x <= at)
                .unwrap_or(n - 2);
            let (a, b, w) = (polar[i], polar[i + 1], h[i]);
            let (u, v) = ((b.x - at) / w, (at - a.x) / w);
            u * a.y + v * b.y + ((u * u * u - u) * d[i] + (v * v * v - v) * d[i + 1]) * w * w / 6.
        }))
    }
    fn at(&self, up: f32) -> f32 {
        let t = (0.5 - up / std::f32::consts::PI) * STEPS as f32;
        let i = (t.max(0.) as usize).min(STEPS - 1);
        let t = t - i as f32;
        let v = |k: usize| self.0[k];
        let (b, c) = (v(i), v(i + 1));
        // The curve is level at both ends.
        let (a, d) = (
            if i == 0 { c } else { v(i - 1) },
            if i + 2 > STEPS { b } else { v(i + 2) },
        );
        b + 0.5 * t * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
    }
}

/// Where the lips and lids lie, shared with the moving face.
#[derive(Clone, Copy)]
pub struct Head {
    pub face: Face,
    front: Outline,
    side: Outline,
    back: Outline,
    pub eye: Vec3,
    pub ball: f32,
    pub lids: Lids,
    pub mouth: Mouth,
    /// Tip of the nose.
    pub tip: Vec3,
}
#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    pub y: f32,
    pub half: f32,
    pub upper: f32,
    pub lower: f32,
}
impl Mouth {
    /// Where the lips meet.
    pub fn line(&self, x: f32) -> f32 {
        let u = (x.abs() / self.half).min(1.3);
        self.y + 0.0009 * (u * 4.6).cos() * (1. - u * 0.5) + 0.0013 * u * u - 0.0004
    }
    /// Upper and lower edge of the red of the lips.
    pub fn edges(&self, x: f32) -> (f32, f32) {
        let u = (x.abs() / self.half).min(1.);
        let bow =
            1. - 0.2 * (-(x / 0.0042).powi(2)).exp() + 0.06 * (-((u - 0.3) / 0.16).powi(2)).exp();
        let round = (1. - u * u).max(0.);
        (
            self.line(x) + self.upper * bow * round.powf(0.95),
            self.line(x) - self.lower * round.powf(0.80),
        )
    }
}

/// Too far from a feature for it to change the distance `d`.
fn beyond(q: Vec3, at: Vec3, r: f32, d: f32) -> bool {
    q.distance(at) - r > d.max(0.) + 0.03
}

impl Face {
    pub(super) fn ear(self) -> (Vec3, f32) {
        let size =
            0.93 + 0.12 * self.ears + 0.03 * self.frame + 0.05 * self.aged - 0.08 * self.young;
        (
            vec3(
                0.0705 + 0.0017 * self.frame + 0.0034 * self.width,
                -0.0050,
                -0.0160,
            ),
            size,
        )
    }

    /// Centre of the lobe in the resting pose. Undo the ear's lean and
    /// flare here so the earring pierces the same landmark on every head.
    pub(super) fn piercing(self) -> Vec3 {
        let (root, size) = self.ear();
        let (s, c) = (0.21f32).sin_cos();
        let (y, z) = (-0.0215, 0.001);
        root + vec3(0.0055 - 0.42 * z, c * y + s * z, c * z - s * y) * size
    }
}
impl Head {
    pub fn new(face: Face) -> Self {
        let f = face;
        let y = f.young;
        let strong = f.frame.max(-1.);
        let soft = 0.5 - 0.5 * strong.min(1.);
        let long = 0.0091 * f.length + 0.0032 * strong - 0.0005 - 0.0140 * y;
        let chin = 0.0051 * f.chin + 0.0018 * strong - 0.0033 * y;
        let jaw =
            0.0090 * f.jaw + 0.0061 * strong + 0.003 * f.weight - 0.0055 * y + 0.0018 * f.aged;
        let full = 0.0060 * f.cheeks + 0.0036 * f.weight - 0.0018 * f.aged + 0.0018 * y;
        let wide = 0.0020 * strong + 0.0025 * y;
        // The temples and ear anchors stay fixed under hats and hairstyles.
        let span = 0.0068 * f.width;
        let high = 0.004 * y;
        // Everything below the eyes stretches with the length of the face.
        let low = |v: f32, share: f32| v - long * share;
        let side = Outline::new(&[
            vec2(0., 0.1200 + high),
            vec2(0.0300, 0.1142 + high),
            vec2(0.0530, 0.0985 + high),
            vec2(0.0690, 0.0720 + high * 0.7),
            vec2(0.0745 + wide, 0.0400),
            vec2(0.0732 + wide + 0.38 * span, 0.010),
            vec2(0.0700 + wide * 0.8 + full * 0.4 + 0.92 * span, -0.014),
            vec2(0.0650 + full * 0.8 + jaw * 0.3 + span, low(-0.036, 0.3)),
            vec2(
                0.0588 - 0.0022 * soft + full * 0.7 + jaw * 0.9 + 0.70 * span,
                low(-0.055, 0.6),
            ),
            vec2(
                0.0500 - 0.0024 * soft + full * 0.4 + jaw * 0.8 + 0.38 * span,
                low(-0.072, 0.7),
            ),
            vec2(0.0355 + 0.001 * y + jaw * 0.6, low(-0.083, 0.6)),
            vec2(0., low(-0.086, 0.5)),
        ]);
        let front = Outline::new(&[
            vec2(0., 0.1200 + high),
            vec2(0.0400, 0.1130 + high),
            vec2(0.0690, 0.0945 + high),
            vec2(0.0875, 0.0640 + high * 0.6),
            vec2(0.0930 + 0.002 * y - 0.0012 * strong, 0.0370),
            vec2(0.0935 + 0.0016 * f.brow + 0.001 * strong, 0.0210),
            vec2(0.0895, 0.0020),
            vec2(0.0880, low(-0.026, 0.3)),
            vec2(0.0887, low(-0.050, 0.5)),
            vec2(0.0880, low(-0.066, 0.7)),
            vec2(0.0850 + chin * 0.5, low(-0.0815, 0.9)),
            vec2(0.0835 + chin * 1.1, low(-0.0955, 1.) - chin * 0.4),
            vec2(0.0745 + chin, low(-0.1040, 1.) - 0.8 * chin),
            vec2(0.0560, low(-0.1068, 0.9) - chin * 0.6),
            vec2(0.0290, low(-0.0965, 0.7)),
            vec2(0., low(-0.086, 0.5)),
        ]);
        let back = Outline::new(&[
            vec2(0., 0.1200 + high),
            vec2(0.0400, 0.1130 + high),
            vec2(0.0700, 0.0930 + high),
            vec2(0.0885, 0.0620),
            vec2(0.0965, 0.0300),
            vec2(0.0935, -0.0030),
            vec2(0.0820, -0.0320),
            vec2(0.0640, -0.0560),
            vec2(0.0400, -0.0760),
            vec2(0., low(-0.086, 0.5)),
        ]);
        let grow = 1.03 + 0.125 * f.eye_size - 0.032 * strong + 0.12 * y;
        let ball = 0.0166 * (1. + 0.6 * (grow - 1.));
        let eye = vec3(
            0.0312 + 0.0036 * f.eye_gap + 0.18 * span + 0.0006 * strong + 0.00085 * y,
            0.,
            0.0568 - 0.0021 * f.depth - 0.00068 * strong - (ball - 0.0166) * 0.64,
        );
        let lids = Lids {
            half: 0.0150 * grow,
            up: 0.0063 * grow * (1. - 0.065 * strong + 0.19 * y + 0.25 * f.opening)
                - 0.00065 * f.aged,
            low: 0.00515 * grow * (1. + 0.145 * y + 0.17 * f.opening) - 0.00035 * f.aged,
            tilt: 0.054 + 0.133 * f.tilt - 0.015 * strong - 0.05 * f.aged,
        };
        let short = 1. - 0.24 * y;
        let mouth = Mouth {
            y: low(-0.0640, 0.65) + 0.006 * y,
            half: (0.0253 + 0.0046 * f.mouth + 0.0007 * strong) * (1. - 0.24 * y),
            upper: (0.0066 + 0.0030 * f.lips - 0.0007 * strong)
                * (1. - 0.26 * f.lip_balance)
                * (1. - 0.29 * f.aged - 0.07 * y)
                + 0.0004 * y,
            lower: (0.0085 + 0.0032 * f.lips - 0.0004 * strong)
                * (1. + 0.22 * f.lip_balance)
                * (1. - 0.25 * f.aged - 0.048 * y)
                + 0.00035 * y,
        };
        let tip = vec3(
            0.,
            low(-0.0345, 0.45) * short - 0.0032 * f.nose + 0.0038 * f.tip,
            0.0990 + 0.0066 * f.nose + 0.0014 * strong + 0.0013 * f.bridge - 0.0055 * y,
        );
        Self {
            face,
            front,
            side,
            back,
            eye,
            ball,
            lids,
            mouth,
            tip,
        }
    }
    /// The head without features, which hair and hats are fitted to.
    pub fn skull(&self, q: Vec3) -> f32 {
        let d = q - CORE;
        let flat = d.x.hypot(d.z);
        let up = d.y.atan2(flat);
        // At the pole every meridian meets at the same radius. Keep
        // the direction unit length here too, including at the exact
        // centre of the crown where no azimuth is defined.
        let (s, c) = if flat < 1e-7 {
            (0., 1.)
        } else {
            (d.x.abs() / flat, d.z / flat)
        };
        let side = self.side.at(up);
        let t = smooth(-0.6, 0.6, c);
        let far = self.back.at(up) + (self.front.at(up) - self.back.at(up)) * t;
        // Square at the temples, narrower towards the chin.
        let chin = smooth(-0.35, -0.95, up) * t;
        let round = 1. - (d.y / d.length().max(1e-6)).powi(2);
        let square = 0.040 - (0.047 - 0.014 * self.face.frame - 0.038 * self.face.jaw) * chin;
        let r = (s * s / (side * side) + c * c / (far * far)).sqrt().recip()
            * (1. + square * 4. * s * s * c * c * round);
        (d.length() - r) * 0.9
    }
    /// The skull with its soft tissue, but without eyes, nose, mouth or ears.
    fn flesh(&self, q: Vec3) -> f32 {
        let f = self.face;
        let mut d = self.skull(q);
        if beyond(q, vec3(0.02, -0.04, 0.05), 0.09, d) {
            return d;
        }
        let low = 0.0078 * f.length;
        // Cheekbone, and the soft pad below it.
        d = join(
            d,
            egg(
                q,
                vec3(0.0445 + 0.0035 * f.width, -0.0190, 0.0440),
                vec3(0.0170, 0.0110, 0.0165 + 0.0016 * f.cheeks),
            ),
            0.028,
        );
        // Flesh below the eye, so that no hollow rings it.
        d = join(
            d,
            egg(
                q,
                vec3(0.0300, -0.0225, 0.0560),
                vec3(0.0165, 0.0105, 0.0145),
            ),
            0.020,
        );
        d = join(
            d,
            egg(
                q,
                vec3(
                    0.0340 + 0.0046 * f.width,
                    -0.039 - low * 0.4 - 0.004 * f.aged,
                    0.0495,
                ),
                vec3(0.0160, 0.0190, 0.0160)
                    * (1. + 0.12 * f.weight + 0.068 * f.young + 0.07 * f.cheeks),
            ),
            0.028,
        );
        d = join(
            d,
            egg(
                q,
                vec3(
                    0.0330 - 0.0028 * f.young + 0.0032 * f.width,
                    -0.0480 - low * 0.6 + 0.006 * f.young - 0.003 * f.aged,
                    0.0390,
                ),
                vec3(0.0180, 0.0220, 0.0190) * (1. + 0.14 * f.weight - 0.10 * f.young),
            ),
            0.030,
        );
        // On strong faces the jaw runs in one line from below the ear to a
        // broad chin. Soft faces only keep a hint of it.
        let strong = 0.5 + 0.5 * f.frame.clamp(-1., 1.);
        let bone = (smooth(0.15, 0.95, strong) + 0.25 * f.jaw).clamp(0., 1.);
        let smooth_face = d;
        let chin = vec3(
            0.,
            self.mouth.y - 0.0315 - low * 0.35 + 0.003 * f.young,
            0.0625 + 0.0032 * f.chin + 0.001 * f.frame - 0.004 * f.young,
        );
        let wide = 0.0085 + 0.0045 * strong + 0.0026 * f.jaw;
        d = join(
            d,
            cone(
                q,
                chin + vec3(wide, -0.0008, -0.0060),
                vec3(
                    0.0425 + 0.0031 * f.width + 0.0045 * f.jaw + 0.0035 * strong - 0.003 * f.young,
                    -0.0545 - low * 0.5 + 0.006 * f.young,
                    0.0060,
                ),
                0.0108,
                0.0110 + 0.0018 * f.jaw + 0.0012 * strong,
            ),
            0.022,
        );
        d = join(
            d,
            egg(q, chin, vec3(0.0170 + wide * 0.47, 0.0122, 0.0130)),
            0.016,
        );
        d = smooth_face + (d - smooth_face) * (0.34 + 0.66 * bone);
        // Brow: a ridge on strong faces, a smooth arch on soft ones.
        let ridge = 0.0046 + 0.0014 * f.frame + 0.0014 * f.brow - 0.0020 * f.young;
        d = join(
            d,
            cone(
                q,
                vec3(0.0030, 0.0190, 0.0768 - 0.002 * f.young),
                vec3(0.0460, 0.0235, 0.0560),
                ridge,
                ridge * 0.9,
            ),
            0.020,
        );
        d
    }
    /// Everything but the ears and the opening of the eyes.
    pub fn at(&self, p: Vec3) -> f32 {
        let q = vec3(p.x.abs(), p.y, p.z);
        let f = self.face;
        let mut d = self.flesh(q);
        d = self.socket(q, d);
        d = self.nose(q, d);
        d = self.lips(q, d);
        if f.aged > 0. {
            let m = self.mouth;
            let folded = carve(
                d,
                cone(
                    q,
                    vec3(0.0165, self.tip.y + 0.002, 0.0850),
                    vec3(m.half + 0.0065, m.y + 0.001, 0.0735),
                    0.0014,
                    0.0010,
                ),
                0.006,
            );
            d += (folded - d) * f.aged;
        }
        self.ear(q, d)
    }
    fn socket(&self, q: Vec3, d: f32) -> f32 {
        let (eye, r) = (self.eye, self.ball);
        let to = q - eye;
        if beyond(q, eye, 0.045, d) {
            return d;
        }
        let deep =
            0.0008 * self.face.depth + 0.0006 * self.face.frame - 0.0018 - 0.0022 * self.face.young;
        // A hollow under the brow which runs down beside the nose.
        let mut d = carve(
            d,
            egg(
                q,
                eye + vec3(-0.0025, 0.0062, 0.0237 - deep),
                vec3(0.0228, 0.0118, 0.0080),
            ),
            0.014,
        );
        d = carve(
            d,
            egg(
                q,
                vec3(0.0155, 0.0015, 0.0836),
                vec3(0.0042, 0.0062, 0.0074),
            ),
            0.015,
        );
        d = join(d, ball(q, eye, r + 0.0021), 0.0060);
        // The fold above the lid.
        let (up, _) = self.lids.edges(to.x);
        let over = to.y - up;
        let fold = 0.0050 + 0.0010 * self.face.depth - 0.0012 * self.face.aged;
        if over > -0.001 && over < 0.013 && to.z > 0. {
            let across = smooth(1.25, 0.85, (to.x / self.lids.half).abs());
            d += (0.00078 - 0.00043 * self.face.young + 0.00022 * self.face.aged)
                * (-((over - fold) / 0.00165).powi(2)).exp()
                * across;
        }
        // The soft edge of the socket below.
        d
    }
    fn nose_size(&self) -> f32 {
        let f = self.face;
        0.91 + 0.125 * f.nose + 0.085 * f.frame - 0.20 * f.young
    }
    pub(super) fn nose_width(&self) -> f32 {
        self.nose_size() * (1. + 0.242 * self.face.wings)
    }
    pub(super) fn nostril(&self) -> Vec3 {
        self.tip + vec3(0.0060 * self.nose_width(), -0.0078, -0.0132)
    }
    fn nose(&self, q: Vec3, d: f32) -> f32 {
        let f = self.face;
        if beyond(q, vec3(0., -0.012, 0.08), 0.045, d) {
            return d;
        }
        let tip = self.tip;
        let n = self.nose_size();
        let wide = self.nose_width();
        let rise = 0.0033 * f.bridge + 0.0009 * f.frame - 0.0022 * f.young;
        // Bridge, from between the brows to the tip.
        let root = vec3(0., 0.0120, 0.0738 + rise * 0.67);
        let mid = vec3(0., -0.0120, 0.0818 + rise * 1.19);
        let mut b = cone(q, root, mid, 0.0061 * n, 0.0060 * wide);
        b = join(
            b,
            cone(
                q,
                mid,
                tip + vec3(0., 0.0030, -0.0072),
                0.0060 * wide,
                0.0068 * wide,
            ),
            0.006,
        );
        let mut d = join(d, b, 0.012);
        // Its sides slope into the cheeks.
        d = join(
            d,
            egg(
                q,
                vec3(0.0065, tip.y + 0.0085, 0.0775),
                vec3(0.0080 * wide, 0.0150, 0.0090),
            ),
            0.010,
        );
        let mut t = egg(
            q,
            tip + vec3(0., 0., -0.0075),
            vec3(0.0080 * wide, 0.0074 * n, 0.0084),
        );
        let wing = tip + vec3(0.0106 * wide, -0.0014 - 0.0006 * f.tip, -0.0170);
        t = join(
            t,
            egg(q, wing, vec3(0.0056 * n, 0.0062 * n, 0.0092)),
            0.0046,
        );
        // The skin between the nostrils.
        t = join(
            t,
            cone(
                q,
                tip + vec3(0., -0.0046, -0.0090),
                tip + vec3(0., -0.0078, -0.0205),
                0.0027,
                0.0034,
            ),
            0.0040,
        );
        d = join(d, t, 0.0062);
        // Nostrils.
        let hole = self.nostril();
        carve(d, egg(q, hole, vec3(0.0029 * wide, 0.0034, 0.0054)), 0.0022)
    }
    fn lips(&self, q: Vec3, d: f32) -> f32 {
        let m = self.mouth;
        if beyond(q, vec3(0., m.y, 0.06), 0.045, d) {
            return d;
        }
        // Teeth push the mouth forward a little.
        let mut d = join(
            d,
            egg(
                q,
                vec3(0., m.y + 0.001, 0.0530),
                vec3(0.0300, 0.0265, 0.0322),
            ),
            0.016,
        );
        let line = m.line(q.x);
        // The groove above the lip.
        d = carve(
            d,
            egg(
                q,
                vec3(0., m.y + 0.0150, 0.0865),
                vec3(0.0030, 0.0065, 0.0030),
            ),
            0.005,
        );
        // Lips swell out of the skin, fullest in the middle, and part along
        // a fold which runs a little past their corners.
        let front = smooth(0.045, 0.060, q.z);
        if front > 0. {
            let (hi, lo) = m.edges(q.x);
            let u = q.x / m.half;
            let full = (1. - u * u).max(0.);
            let swell = |t: f32, at: f32, half: f32| {
                let v = (t - at) / half;
                (1. - v * v).max(0.).powf(1.4)
            };
            let up = swell((q.y - line) / (hi - line).max(0.0012), 0.50, 0.95);
            let down = swell((line - q.y) / (line - lo).max(0.0012), 0.55, 0.90);
            let thick = 1. + 0.35 * self.face.lips - 0.35 * self.face.aged;
            let rise = if q.y > line {
                0.0021 * up * full.powf(0.6)
            } else {
                0.0031 * down * full.powf(0.8)
            };
            let fold = 0.0015 * (-((q.y - line) / 0.0011).powi(2)).exp() * smooth(1.18, 0.80, u);
            d -= (rise * thick - fold) * front;
        }
        // The corners tuck in, and a hollow lies under the lower lip.
        d += 0.0010
            * front
            * (-((q.x - m.half - 0.0010) / 0.0042).powi(2) - ((q.y - line) / 0.0046).powi(2)).exp();
        carve(
            d,
            egg(
                q,
                vec3(0., m.y - m.lower - 0.0065, 0.0890),
                vec3(0.0140, 0.0036, 0.0044),
            ),
            0.007,
        )
    }
    fn ear(&self, q: Vec3, d: f32) -> f32 {
        let (root, k) = self.face.ear();
        let e = (q - root) / k;
        if beyond(q, root, 0.042, d) {
            return d;
        }
        // The ear leans back and stands a little away from the head.
        let (s, c) = (0.21f32).sin_cos();
        let e = vec3(e.x, e.y * c - e.z * s, e.z * c + e.y * s);
        let e = vec3(e.x + 0.42 * e.z, e.y, e.z);
        let outline = {
            // Broad above, narrow at the lobe.
            let w = 0.0165 - 0.0045 * smooth(0.004, -0.030, e.y);
            vec2(e.z / w, (e.y - 0.0005) / 0.0305).length()
        };
        let plate = both(
            (outline - 1.) * 0.0155,
            (e.x - 0.0055).abs() - 0.0024,
            0.0030,
        );
        let rim = vec2((outline - 0.86) * 0.0165, e.x - 0.0085).length() - 0.0027;
        let rim = both(rim, -0.016 - e.y, 0.004);
        let mut lobe = join(plate, rim, 0.0025);
        // The bowl, and the ridge around it.
        lobe = carve(
            lobe,
            egg(
                e,
                vec3(0.0095, -0.0045, 0.0035),
                vec3(0.0050, 0.0105, 0.0072),
            ),
            0.0030,
        );
        let ridge = {
            let r = vec2((e.z - 0.0020) / 0.0092, (e.y + 0.0015) / 0.0145).length();
            vec2((r - 1.) * 0.0100, e.x - 0.0078).length() - 0.0017
        };
        lobe = join(lobe, both(ridge, e.z - 0.0045, 0.003), 0.0022);
        // The flap in front of the opening.
        lobe = join(
            lobe,
            egg(
                e,
                vec3(0.0055, -0.0065, 0.0125),
                vec3(0.0040, 0.0052, 0.0035),
            ),
            0.004,
        );
        join(d, lobe * k, 0.0055)
    }
    /// Slide a point along Z onto the face.
    pub fn onto(&self, x: f32, y: f32) -> Vec3 {
        let mut z = 0.125;
        for _ in 0..60 {
            let d = self.at(vec3(x, y, z));
            z -= d * 0.8;
            if d.abs() < 0.00002 {
                break;
            }
        }
        vec3(x, y, z)
    }
}
