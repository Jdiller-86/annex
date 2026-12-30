//! The skeleton at rest, and how firmly each point of the body follows it.
//! At rest a person stands with the arms a little away from the sides.
use super::field::smooth;
use glam::{Mat3, Quat, Vec3, vec3};

pub const HIPS: usize = 0;
pub const SPINE: usize = 1;
pub const CHEST: usize = 2;
pub const NECK: usize = 3;
pub const HEAD: usize = 4;
pub const ARM: usize = 5;
pub const FORE: usize = 7;
pub const HAND: usize = 9;
pub const THIGH: usize = 11;
pub const SHIN: usize = 13;
pub const FOOT: usize = 15;
/// Paired bones store the person's left side in the picture first.
const BODY: usize = 17;
// Each digit has a knuckle and a second bend shared by its last two
// phalanges. These indices travel in the same four bytes as all other bones.
pub const BONES: usize = BODY + 2 * 5 * 2;
pub fn finger(i: usize, n: usize) -> usize {
    BODY + i * 10 + n * 2
}

pub const UPPER_ARM: f32 = 0.287;
pub const LOWER_ARM: f32 = 0.25;
pub const UPPER_LEG: f32 = 0.42;
pub const LOWER_LEG: f32 = 0.404;

#[derive(Clone, Copy, Debug)]
pub struct Rest {
    pub hip: Vec3,
    pub waist: Vec3,
    /// Horizontal reach for a hand resting against this particular outfit.
    pub waist_reach: f32,
    pub chest: Vec3,
    pub neck: Vec3,
    pub head: Vec3,
    pub head_scale: f32,
    pub piercing: Vec3,
    pub shoulder: [Vec3; 2],
    pub elbow: [Vec3; 2],
    pub wrist: [Vec3; 2],
    pub leg: [Vec3; 2],
    pub knee: [Vec3; 2],
    pub ankle: [Vec3; 2],
}
pub fn side(i: usize) -> f32 {
    i as f32 * 2. - 1.
}
impl Rest {
    pub fn new(breadth: f32, hips: f32, head_scale: f32) -> Self {
        let pair = |f: &dyn Fn(f32) -> Vec3| [f(-1.), f(1.)];
        // Arms are held out while the clothes are cut, so that sleeves and
        // sides stay apart.
        let shoulder = pair(&|s| vec3(s * breadth * 0.408, 1.368, -0.014));
        let arm = |s: f32| vec3(s * 0.756, -0.655, -0.02).normalize();
        let fore = |s: f32| vec3(s * 0.681, -0.718, 0.13).normalize();
        let elbow = [0, 1].map(|i| shoulder[i] + arm(side(i)) * UPPER_ARM);
        Self {
            hip: vec3(0., 0.915, 0.),
            waist: vec3(0., 1.055, 0.),
            waist_reach: 0.455 * hips + 0.064,
            chest: vec3(0., 1.21, 0.),
            neck: vec3(0., 1.462, -0.02),
            head: vec3(0., 1.614 + 0.008 * (head_scale - 1.), 0.016),
            head_scale,
            piercing: Vec3::ZERO,
            shoulder,
            elbow,
            wrist: [0, 1].map(|i| elbow[i] + fore(side(i)) * LOWER_ARM),
            leg: pair(&|s| vec3(s * hips * 0.262, 0.9, 0.)),
            knee: pair(&|s| vec3(s * hips * 0.292, 0.482, 0.008)),
            ankle: pair(&|s| vec3(s * hips * 0.306, 0.079, -0.018)),
        }
    }
    /// Dorsal side, fingertips and thumb. Reflected for the other hand.
    pub fn palm(&self, i: usize) -> Mat3 {
        let y = (self.wrist[i] - self.elbow[i]).normalize();
        let z = (Vec3::Z - y * y.z).normalize();
        Mat3::from_cols(-side(i) * y.cross(z), y, z)
    }
    // From here x points away from the body and y towards the fingers.
    pub fn fingers() -> impl Iterator<Item = (Vec3, Vec3, Vec3)> {
        [
            (0.066, 0.0285),
            (0.076, 0.0095),
            (0.071, -0.0095),
            (0.054, -0.0275),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (len, at))| {
            let k = i as f32;
            let base = vec3(0., 0.081 - 0.004 * (k - 1.).abs(), at);
            let mid = base + vec3(-0.007 - 0.002 * k, len * 0.52, at * 0.08);
            let tip = mid + vec3(-0.017 - 0.003 * k, len * 0.42, -at * 0.05);
            (base, mid, tip)
        })
    }
    pub const THUMB: [Vec3; 3] = [
        vec3(-0.004, 0.018, 0.026),
        vec3(-0.013, 0.052, 0.05),
        vec3(-0.018, 0.083, 0.054),
    ];

    /// A point near the head in adult metres, from the middle of the face.
    pub fn face(&self, p: Vec3) -> Vec3 {
        (p - self.head) / self.head_scale
    }
    /// The plane in which a sleeve is sewn on: a point and a direction.
    pub fn scye(&self, i: usize) -> (Vec3, Vec3) {
        (
            self.shoulder[i] - vec3(0.006 * side(i), 0.045, 0.),
            vec3(0.99 * side(i), -0.10, 0.).normalize(),
        )
    }
    /// Where the skull turns on the neck.
    pub fn nape(&self) -> Vec3 {
        self.head + vec3(0., -0.082, -0.03) * self.head_scale
    }
}

/// Which moving parts a surface belongs to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Follows {
    Body,
    Skirt { top: f32, hem: f32 },
    Head,
    Hair,
    Face,
    Foot(usize),
    Hand(usize),
}

#[derive(Clone, Copy, Default)]
pub struct Grip {
    pub bones: [u8; 4],
    pub weights: [u8; 4],
}

/// `own` is how much nearer a point of the body lies to the arm than to the
/// chest, from 0 to 1.
pub fn grip(rest: &Rest, p: Vec3, follows: Follows, own: f32) -> Grip {
    let mut w = [0f32; BODY];
    match follows {
        Follows::Head => w[HEAD] = 1.,
        Follows::Foot(i) => {
            // The shaft and its rolled cuff turn with the shin. Keep
            // the sole rigid and let the tongue flex around the ankle.
            let t = ankle_weight(rest, i, p);
            w[FOOT + i] = t;
            w[SHIN + i] = 1. - t;
        }
        Follows::Hand(i) => return hand(rest, p, i),
        Follows::Face => face(rest, p, &mut w),
        Follows::Hair => {
            // Long hair rests on the shoulders.
            let q = rest.face(p);
            let loose = smooth(-0.055, -0.177, q.y);
            let collar = smooth(1.56, 1.419, p.y);
            w[HEAD] = 1. - loose;
            w[NECK] = loose * (1. - collar) * 0.65;
            w[CHEST] = loose - w[NECK];
        }
        Follows::Skirt { top, hem } => {
            let t = smooth(top, (hem - 0.1).max(0.55), p.y);
            let right = smooth(-0.085, 0.085, p.x);
            w[HIPS] = 1. - 0.92 * t;
            for (j, share) in [(0, 1. - right), (1, right)] {
                let shin = smooth(-0.07, 0.07, rest.knee[j].y - p.y);
                w[THIGH + j] = 0.92 * t * share * (1. - shin);
                w[SHIN + j] = 0.92 * t * share * shin;
            }
        }
        Follows::Body => body(rest, p, own, &mut w),
    }
    pack(w)
}
fn hand(rest: &Rest, p: Vec3, i: usize) -> Grip {
    let q = rest.palm(i).transpose() * (p - rest.wrist[i]);
    let wrist = smooth(-0.022, 0.012, q.y);
    let mut w = [0.; BONES];
    w[FORE + i] = 1. - wrist;
    w[HAND + i] = wrist;
    if q.y > 0.012 {
        // Keep the web of the hand attached at the base of the thumb.
        // Below the web, only its own two joints move the pad.
        let thumb = smooth(0.032, 0.046, q.z - q.x * 0.29)
            * smooth(0.012, 0.046, q.y)
            * smooth(0.092, 0.078, q.y);
        let first = finger(i, 4);
        let flex = smooth(0.039, 0.068, q.y);
        w[first] = thumb * (1. - flex);
        w[first + 1] = thumb * flex;
        w[HAND + i] -= thumb;
        for (n, (base, mid, _)) in Rest::fingers().enumerate() {
            let first = finger(i, n);
            let z = q.z / 1.06;
            let share = |edge: f32| smooth(edge - 0.0035, edge + 0.0035, z);
            let nearest = match n {
                0 => share(0.019),
                1 => share(0.) - share(0.019),
                2 => share(-0.0185) - share(0.),
                _ => 1. - share(-0.0185),
            };
            let grip = nearest * (1. - thumb) * smooth(base.y - 0.015, base.y + 0.018, q.y);
            let flex = smooth(mid.y - 0.013, mid.y + 0.010, q.y);
            w[first] = grip * (1. - flex);
            w[first + 1] = grip * flex;
            w[HAND + i] -= grip;
        }
    }
    pack(w)
}
/// How firmly a point follows the skull rather than the neck.
fn held(q: Vec3) -> f32 {
    smooth(-0.115, -0.055, q.y + 0.9 * q.z.max(0.) + 0.35 * q.z.min(0.))
}
/// Expressions move the face afterwards. Here it only leaves the neck.
fn face(rest: &Rest, p: Vec3, w: &mut [f32; BODY]) {
    let q = rest.face(p);
    let neck = 1. - held(q);
    let chest = 1. - smooth(1.425, 1.487, p.y);
    w[HEAD] = 1. - neck;
    w[NECK] = neck * (1. - chest);
    w[CHEST] = neck * chest;
}
fn body(rest: &Rest, p: Vec3, own: f32, w: &mut [f32; BODY]) {
    let i = usize::from(p.x > 0.);
    let dir = (rest.elbow[i] - rest.shoulder[i]).normalize();
    let from = p - rest.shoulder[i];
    let along = from.dot(dir);
    // Loose sleeves belong to the arm all the way around.
    let away = |a: Vec3, b: Vec3| {
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 2.);
        p.distance(a + (b - a) * t)
    };
    let away = away(rest.shoulder[i], rest.elbow[i]).min(away(rest.elbow[i], rest.wrist[i]));
    // The side of the chest stays with the chest when an arm is raised.
    let (at, out) = rest.scye(i);
    let arm = smooth(-0.056, 0.071, along)
        * (1. - smooth(0.080, 0.139, away))
        * smooth(-0.047, 0.043, (p - at).dot(out));
    let under = smooth(rest.shoulder[i].y - 0.03, rest.shoulder[i].y - 0.09, p.y);
    let arm = arm * (1. - under * (1. - own));
    let fore = smooth(-0.079, 0.066, along - UPPER_ARM);
    let reach = (p - rest.wrist[i]).dot((rest.wrist[i] - rest.elbow[i]).normalize());
    let hand = smooth(-0.022, 0.012, reach) * arm;
    w[ARM + i] = arm * (1. - fore);
    w[FORE + i] = arm * fore - hand * fore;
    w[HAND + i] = hand * fore;
    let torso = 1. - arm;
    let hip_y = rest.leg[i].y;
    let leg = torso * smooth(-0.055, 0.085, hip_y - 0.03 - p.y);
    let right = smooth(-0.022, 0.022, p.x);
    for (j, share) in [(0, 1. - right), (1, right)] {
        let shin = smooth(-0.05, 0.05, rest.knee[j].y - p.y);
        let foot = ankle_weight(rest, j, p);
        w[THIGH + j] = leg * share * (1. - shin);
        w[SHIN + j] = leg * share * shin * (1. - foot);
        w[FOOT + j] = leg * share * shin * foot;
    }
    let trunk = torso - leg;
    let spine = smooth(0.94, 1.09, p.y);
    let chest = smooth(1.1, 1.26, p.y);
    let neck = smooth(1.425, 1.487, p.y) * (1. - smooth(0.06, 0.1, p.x.abs()));
    let q = rest.face(p);
    let head = held(q) * neck;
    w[HIPS] = trunk * (1. - spine);
    w[SPINE] = trunk * spine * (1. - chest);
    w[CHEST] = trunk * chest * (1. - neck);
    w[NECK] = trunk * (neck - head);
    w[HEAD] = trunk * head;
}
fn pack<const N: usize>(w: [f32; N]) -> Grip {
    let mut order: [usize; N] = std::array::from_fn(|i| i);
    order.sort_by(|&a, &b| w[b].total_cmp(&w[a]));
    let top: [f32; 4] = std::array::from_fn(|i| w[order[i]].max(0.));
    let sum: f32 = top.iter().sum::<f32>().max(1e-6);
    let mut weights = top.map(|v| (v / sum * 255.).round() as i32);
    weights[0] += 255 - weights.iter().sum::<i32>();
    Grip {
        bones: std::array::from_fn(|i| order[i] as u8),
        weights: weights.map(|v| v.clamp(0, 255) as u8),
    }
}

/// An axis system along a limb, turned so its hinge faces `pole`.
fn limb(dir: Vec3, pole: Vec3) -> Quat {
    let y = dir.normalize_or(-Vec3::Y);
    let x = y.cross(pole).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub turn: Quat,
    pub shift: Vec3,
}
impl Default for Joint {
    fn default() -> Self {
        Self::about(Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO)
    }
}
impl Joint {
    /// Turn around a point of the resting body and carry it to `to`.
    pub fn about(pivot: Vec3, turn: Quat, to: Vec3) -> Self {
        Self {
            turn,
            shift: to - turn * pivot,
        }
    }
    pub fn at(&self, p: Vec3) -> Vec3 {
        self.turn * p + self.shift
    }
    /// Rigid motion as a rotation and twice the dual part of a unit dual
    /// quaternion. Interpolate the rotations before moving a surface point.
    /// Blending already-rotated positions flattens a bent elbow or wrist.
    pub fn pair(&self) -> [Quat; 2] {
        let t = Quat::from_xyzw(self.shift.x, self.shift.y, self.shift.z, 0.);
        [self.turn, t * self.turn]
    }
    pub fn blend(bones: &[Self; BONES], ids: [u8; 4], weights: [u8; 4]) -> Self {
        let first = bones[ids[0] as usize];
        if weights[0] == 255 {
            return first;
        }
        let [mut q, mut d] = first.pair().map(|x| x * weights[0] as f32);
        for i in 1..4 {
            if weights[i] == 0 {
                continue;
            }
            let [r, t] = bones[ids[i] as usize].pair();
            // q and -q are the same rotation. Use one hemisphere with
            // the strongest influence as the reference, as in people.wgsl.
            let w = weights[i] as f32 * if first.turn.dot(r) < 0. { -1. } else { 1. };
            q += r * w;
            d += t * w;
        }
        let inv = q.length_recip();
        let turn = q * inv;
        let shift = (d * turn.conjugate()) * inv;
        Self {
            turn,
            shift: Vec3::new(shift.x, shift.y, shift.z),
        }
    }
    pub fn segment(rest: [Vec3; 2], rest_pole: Vec3, now: [Vec3; 2], pole: Vec3) -> Self {
        let turn = limb(now[1] - now[0], pole) * limb(rest[1] - rest[0], rest_pole).conjugate();
        Self::about(rest[0], turn, now[0])
    }
    pub fn then(&self, turn: Quat, shift: Vec3) -> Self {
        Self {
            turn: turn * self.turn,
            shift: turn * self.shift + shift,
        }
    }
}

fn ankle_weight(rest: &Rest, i: usize, p: Vec3) -> f32 {
    smooth(-0.02, 0.025, rest.ankle[i].y + 0.012 - p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elbow_keeps_a_round_section_even_under_a_deep_bend() {
        let mut bones = [Joint::default(); BONES];
        let hinge = vec3(-0.374, 1.139, 0.015);
        let elbow = vec3(-0.198, 1.258, 0.184);
        for angle in [0., 0.1, 1.3, 2.5, -2.61] {
            let base = Quat::from_rotation_z(0.8) * Quat::from_rotation_y(-0.39);
            bones[ARM] = Joint::about(hinge, base, elbow);
            bones[FORE] = Joint::about(hinge, base * Quat::from_rotation_x(angle), elbow);
            for w in [0, 20, 127, 128, 200, 255] {
                let sample = |j: &[Joint; BONES]| {
                    Joint::blend(j, [ARM as u8, FORE as u8, 0, 0], [w, 255 - w, 0, 0])
                };
                let pose = sample(&bones);
                assert!(pose.at(hinge).distance(elbow) < 2e-6);
                for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                    let p = hinge + axis * 0.035;
                    assert!((pose.at(p).distance(elbow) - 0.035).abs() < 2e-6);
                    let mut neg = bones;
                    neg[FORE].turn = -neg[FORE].turn;
                    assert!(pose.at(p).distance(sample(&neg).at(p)) < 2e-6);
                }
            }
        }
    }
}
