//! How a face moves. Each point is carried by the muscles near it, starting
//! from where it rests, so paint and lashes travel with the skin. People.wgsl
//! has a twin of `warp` for the graphics card.
use super::{Tone, field::smooth};
use glam::{Vec3, Vec4, vec3};

/// The opening between the lids, measured from the middle of the eye.
#[derive(Clone, Copy, Debug)]
pub struct Lids {
    pub half: f32,
    pub up: f32,
    pub low: f32,
    pub tilt: f32,
}
impl Lids {
    /// Height of the upper and lower lid. X grows towards the temple.
    pub fn edges(&self, x: f32) -> (f32, f32) {
        let t = (x / self.half).clamp(-1., 1.);
        let e = 1. - t * t;
        let (a, b) = (t + 0.07 * e, t - 0.2 * e);
        let line = self.tilt * x;
        (
            line + self.up * (1. - a * a).max(0.).powf(0.74),
            line - self.low * (1. - b * b).max(0.).powf(0.86),
        )
    }
}

/// What the muscles of the face are doing. Zero is a face at rest. Pairs hold
/// the left of the picture first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Expression {
    pub smile: [f32; 2],
    /// Stretched, or drawn into a kiss.
    pub wide: f32,
    pub jaw: f32,
    /// The upper lip raised off the teeth.
    pub lift: f32,
    /// The lower lip pulled down, or pushed up into a pout.
    pub drop: f32,
    pub squint: f32,
    pub wrinkle: f32,
    pub brow_in: f32,
    pub brow_out: [f32; 2],
    pub frown: f32,
    /// One is shut. Below zero the eyes are wide open.
    pub lids: [f32; 2],
    pub look: [f32; 2],
    pub puff: f32,
}
impl Expression {
    pub fn pack(&self) -> [[f32; 4]; 4] {
        [
            [self.smile[0], self.smile[1], self.wide, self.jaw],
            [self.lift, self.drop, self.squint, self.wrinkle],
            [self.brow_in, self.brow_out[0], self.brow_out[1], self.frown],
            [self.lids[0], self.lids[1], self.puff, 0.],
        ]
    }
    pub fn mix(&self, o: &Self, t: f32) -> Self {
        let m = |a: f32, b: f32| a + (b - a) * t;
        let two = |a: [f32; 2], b: [f32; 2]| [m(a[0], b[0]), m(a[1], b[1])];
        Self {
            smile: two(self.smile, o.smile),
            wide: m(self.wide, o.wide),
            jaw: m(self.jaw, o.jaw),
            lift: m(self.lift, o.lift),
            drop: m(self.drop, o.drop),
            squint: m(self.squint, o.squint),
            wrinkle: m(self.wrinkle, o.wrinkle),
            brow_in: m(self.brow_in, o.brow_in),
            brow_out: two(self.brow_out, o.brow_out),
            frown: m(self.frown, o.frown),
            lids: two(self.lids, o.lids),
            look: two(self.look, o.look),
            puff: m(self.puff, o.puff),
        }
    }
}

/// Where the lips meet.
pub fn parting(x: f32, mouth: &[f32; 4]) -> f32 {
    let u = (x.abs() / mouth[1]).min(1.3);
    mouth[0] + 0.0009 * (u * 4.6).cos() * (1. - u * 0.5) + 0.0013 * u * u - 0.0004
}
fn bell(v: f32, r: f32) -> f32 {
    (-(v / r) * (v / r)).exp()
}
/// Turn with the jaw, around a hinge in front of the ear.
pub fn swing(q: Vec3, angle: f32) -> Vec3 {
    let (y, z) = (q.y + 0.022, q.z + 0.002);
    let (s, c) = angle.sin_cos();
    vec3(q.x, y * c - z * s - 0.022, y * s + z * c - 0.002)
}
pub const JAW: f32 = 0.34;

/// Carry a point at rest to where the expression puts it. `low` tells the
/// lower lip from the upper.
pub fn warp(q: Vec3, low: bool, t: &Tone) -> Vec3 {
    let front = smooth(-0.03, 0.025, q.z);
    if front <= 0. || q.y < -0.17 {
        return q;
    }
    let [e0, e1, e2, e3] = t.express.map(Vec4::from_array);
    let right = q.x > 0.;
    let s = if right { 1. } else { -1. };
    let x = q.x.abs();
    let pick = |a: f32, b: f32| if right { b } else { a };
    let (smile, wide, jaw) = (pick(e0.x, e0.y), e0.z, e0.w);
    let (lift, drop, squint, wrinkle) = (e1.x, e1.y, e1.z, e1.w);
    let (inner, outer, frown) = (e2.x, pick(e2.y, e2.z), e2.w);
    let (shut, puff) = (pick(e3.x, e3.y), e3.z);
    let mut p = vec3(x, q.y, q.z);

    // Lids slide over the ball.
    let to = p - Vec3::from_slice(&t.eye);
    let r = to.length();
    let half = t.lid[0];
    if to.z > 0. && r < t.eye[3] + 0.010 && to.x.abs() < half * 1.3 {
        let lids = Lids {
            half,
            up: t.lid[1],
            low: t.lid[2],
            tilt: t.lid[3],
        };
        let (up, lo) = lids.edges(to.x);
        let fade = smooth(1.3, 0.95, to.x.abs() / half);
        let meet = up + (lo - up) * 0.82;
        let y = if to.y > (up + lo) * 0.5 {
            let w = smooth(up + 0.0105, up + 0.0008, to.y) * fade;
            to.y + w * ((meet - up) * shut.max(0.) - 0.0024 * shut.min(0.))
        } else {
            let w = smooth(lo - 0.0090, lo - 0.0008, to.y) * fade;
            to.y + w * ((meet - lo) * shut.max(0.) + 0.0021 * squint + 0.0012 * shut.min(0.))
        };
        let z = (r * r - to.x * to.x - y * y).max(1e-8).sqrt();
        p.y += y - to.y;
        p.z += z - to.z;
    }

    // Brows, with the forehead above them.
    let center = t.arch[0] + 0.45 * t.arch[1];
    let tall = if q.y > center { 0.032 } else { 0.0108 };
    let v = bell(q.y - center, tall);
    let (a, b) = (v * bell(x - 0.012, 0.0170), v * bell(x - 0.044, 0.0200));
    p.y += a * (0.0088 * inner - 0.0047 * frown) + b * 0.0080 * outer;
    p.x -= a * 0.0034 * frown * smooth(0., 0.010, x);
    p.z += a * 0.0012 * frown;

    // The jaw. Lips part between the corners of the mouth and nowhere else.
    let half = t.mouth[1];
    let line = parting(x, &t.mouth);
    let d = q.y - line;
    let u = (x / half).min(1.);
    let open = (1. - u * u).sqrt();
    let reach = 0.024 + 0.024 * smooth(half, 0.062, x);
    let w = if low {
        let edge = 0.5 + 0.5 * open;
        edge + (1. - edge) * smooth(0., -reach, d)
    } else {
        let edge = 0.5 - 0.5 * open;
        edge * (1. - smooth(0., reach, d))
    };
    let throat = smooth(t.mouth[0] - 0.088, t.mouth[0] - 0.060, q.y);
    let turned = swing(vec3(x, q.y, q.z), JAW * jaw * w * throat);
    p += (turned - vec3(x, q.y, q.z)) * front;

    // Corners of the mouth, and the cheeks they push up.
    let side = if x < half {
        u.powf(1.7)
    } else {
        bell(x - half, 0.0165)
    };
    let c = side * bell(d, if d > 0. { 0.024 } else { 0.019 }) * front;
    let (up, down) = (smile.max(0.), (-smile).max(0.));
    p.x += c * (0.0070 * up + 0.0012 * down + if wide > 0. { 0.0060 } else { 0.0085 } * wide);
    p.y += c * (0.0084 * up - 0.0068 * down);
    p.z -= c * (0.0042 * up + 0.0010 * down);
    let near = bell(d, 0.0145) * smooth(half * 1.5, half * 0.6, x);
    p.z += near * (0.0052 * (-wide).max(0.) - 0.0011 * up);
    let cheek = bell(x - 0.043, 0.0180) * bell(q.y + 0.031, 0.0160);
    let rise = up + 0.7 * squint;
    p += vec3(0.0013, 0.0044, 0.0032) * (cheek * rise);
    let blow = bell(x - 0.043, 0.0190) * bell(q.y - t.mouth[0], 0.0210);
    p += vec3(0.0042, 0., 0.0030) * (blow * puff);

    // Each lip on its own.
    let lip = bell(d, 0.0125) * open.powf(0.75);
    if low {
        p.y -= 0.0046 * lip * drop;
        p.z += 0.0030 * lip * (-drop).max(0.);
    } else {
        p.y += 0.0046 * lip * lift;
        p.z += 0.0008 * lip * lift;
    }
    let sneer = bell(x - 0.0115, 0.0085) * bell(q.y + 0.032, 0.0130);
    p.y += 0.0026 * sneer * (wrinkle + 0.25 * up);
    vec3(p.x * s, p.y, p.z)
}
/// The surface moves, so its direction does as well.
pub fn warp_normal(q: Vec3, n: Vec3, low: bool, t: &Tone) -> (Vec3, Vec3) {
    const H: f32 = 0.0006;
    let a = n
        .cross(if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X })
        .normalize_or(Vec3::X);
    let b = n.cross(a);
    let p = warp(q, low, t);
    let u = warp(q + a * H, low, t) - p;
    let v = warp(q + b * H, low, t) - p;
    (p, u.cross(v).normalize_or(n))
}
