//! Cloth hangs. It touches the body where the body carries it, spans the
//! hollows between, and falls almost straight from the widest place above.
use super::field::smooth;
use glam::Vec3;
use std::f32::consts::PI;

const TURNS: usize = 48;
const ROWS: usize = 72;
const LOW: f32 = 0.74;
const HIGH: f32 = 1.42;
/// The axis of the trunk runs a little behind the middle.
pub const AXIS: f32 = -0.012;

/// How far out the cloth hangs at each height and direction around the body,
/// from straight ahead to straight behind, and how much cloth that takes.
#[derive(Clone, Default)]
pub struct Drape {
    out: Vec<f32>,
    wrap: Vec<f32>,
}
pub struct Fit {
    /// Room between cloth and body.
    pub ease: f32,
    /// How quickly the cloth may close in again below a wide place.
    pub taper: f32,
}
impl Drape {
    pub fn new(body: impl Fn(Vec3) -> f32, fit: Fit) -> Self {
        let turn = |i: usize| i as f32 / (TURNS - 1) as f32 * PI;
        let height = |j: usize| LOW + (HIGH - LOW) * j as f32 / (ROWS - 1) as f32;
        let dy = (HIGH - LOW) / (ROWS - 1) as f32;
        let mut out = vec![0f32; TURNS * ROWS];
        for j in (0..ROWS).rev() {
            let y = height(j);
            let mut row = [0f32; TURNS];
            for (i, r) in row.iter_mut().enumerate() {
                let (sin, cos) = turn(i).sin_cos();
                *r = 0.27;
                for _ in 0..14 {
                    *r -= body(Vec3::new(sin * *r, y, AXIS + cos * *r)) * 0.92;
                }
                *r = r.max(0.04) + fit.ease;
            }
            // Cloth is pulled straight across a hollow: the convex outline.
            let reach: [f32; TURNS] = std::array::from_fn(|k| {
                (0..TURNS)
                    .map(|i| row[i] * (turn(i) - turn(k)).cos())
                    .fold(0., f32::max)
            });
            for (i, r) in row.iter_mut().enumerate() {
                let flat = (0..TURNS)
                    .filter_map(|k| {
                        let c = (turn(i) - turn(k)).cos();
                        (c > 0.2).then(|| reach[k] / c)
                    })
                    .fold(f32::MAX, f32::min);
                *r += (flat - *r) * 0.9;
                if j + 1 < ROWS {
                    *r = r.max(out[(j + 1) * TURNS + i] - fit.taper * dy);
                }
                out[j * TURNS + i] = *r;
            }
        }
        for _ in 0..3 {
            let old = out.clone();
            for j in 1..ROWS - 1 {
                for i in 0..TURNS {
                    let k = j * TURNS + i;
                    out[k] = (old[k - TURNS] + old[k] * 2. + old[k + TURNS]) * 0.25;
                }
            }
        }
        let mut wrap = vec![0f32; TURNS * ROWS];
        for j in 0..ROWS {
            for i in 1..TURNS {
                let (a, b) = (out[j * TURNS + i - 1], out[j * TURNS + i]);
                let step = PI / (TURNS - 1) as f32;
                wrap[j * TURNS + i] = wrap[j * TURNS + i - 1] + ((a + b) * 0.5 * step).hypot(b - a);
            }
        }
        Self { out, wrap }
    }
    /// Smooth in both directions, so folds of light never show the table.
    fn read(&self, from: &[f32], turn: f32, y: f32) -> f32 {
        let u = (turn / PI).clamp(0., 1.) * (TURNS - 1) as f32;
        let v = ((y - LOW) / (HIGH - LOW)).clamp(0., 1.) * (ROWS - 1) as f32;
        let (i, j) = ((u as usize).min(TURNS - 2), (v as usize).min(ROWS - 2));
        let spline = |t: f32| {
            let r = 1. - t;
            [
                r * r * r,
                3. * t * t * t - 6. * t * t + 4.,
                3. * r * r * r - 6. * r * r + 4.,
                t * t * t,
            ]
            .map(|w| w / 6.)
        };
        let (a, b) = (spline(u - i as f32), spline(v - j as f32));
        let mut sum = 0.;
        for (n, b) in b.into_iter().enumerate() {
            let row = (j + n).saturating_sub(1).min(ROWS - 1) * TURNS;
            for (m, a) in a.into_iter().enumerate() {
                sum += from[row + (i + m).saturating_sub(1).min(TURNS - 1)] * a * b;
            }
        }
        sum
    }
    /// How far a point is from the hanging cloth.
    pub fn at(&self, p: Vec3) -> f32 {
        let (x, z) = (p.x.abs(), p.z - AXIS);
        (x.hypot(z) - self.read(&self.out, x.atan2(z), p.y)) * 0.93
    }
    /// Cloth from the middle of the front to this point, along the weave.
    pub fn across(&self, p: Vec3) -> f32 {
        let turn = p.x.abs().atan2(p.z - AXIS);
        self.read(&self.wrap, turn, p.y.min(1.3)).copysign(p.x)
    }
}

/// A fold with a sharp crest and a wide valley, from 0 to 1.
fn pinch(x: f32) -> f32 {
    (0.5 + 0.5 * x.sin()).powf(2.2)
}
/// Folds of a shirt: it bunches above the hem, is pulled from the armpits and
/// hangs in soft pleats at the sides. `loose` runs from fitted to baggy.
pub fn folds(p: Vec3, hem: f32, loose: f32) -> f32 {
    let x = p.x.abs();
    // The two sides differ, without a step in the middle.
    let side = smooth(-0.04, 0.04, p.x) * 2. - 1.;
    let turn = x.atan2(p.z - AXIS);
    let y = p.y;
    let low = smooth(1.14, hem + 0.03, y);
    // Cloth settles in uneven, slanting waves over the hips.
    let bunch = pinch((y - hem) * 86. - 2.4 * turn + 1.7 * (turn * 2.3 + side).sin() + side)
        * smooth(hem + 0.17, hem + 0.06, y)
        * smooth(hem + 0.005, hem + 0.045, y)
        * (0.35 + 0.65 * smooth(0.5, 1.4, turn));
    // Long pleats which fall from the chest and the shoulder blades.
    let pleat = pinch(turn * 7.6 + 0.9 * (y * 7. + side).sin() + 0.7 * side) * low;
    // Pulled towards the armpit.
    let (ax, ay) = (0.178 - x, y - 1.315);
    let far = ax.hypot(ay);
    let fan = pinch(ay.atan2(ax.max(0.001)) * 6.4 + 0.8 * side)
        * smooth(0.035, 0.06, far)
        * smooth(0.135, 0.07, far)
        * smooth(1.38, 1.33, y);
    -(0.0030 + 0.0034 * loose) * bunch
        - (0.0028 + 0.0042 * loose) * pleat
        - (0.0022 + 0.0020 * loose) * fan
}
/// Folds of a long sleeve, deepest inside the elbow and above the cuff.
pub fn creases(along: f32, elbow: f32, end: f32, around: f32, loose: f32) -> f32 {
    let near = |at: f32, r: f32| (-((along - at) / r).powi(2)).exp();
    let bend = near(elbow, 0.055) * (0.55 + 0.45 * around.cos());
    let cuff = near(end - 0.055, 0.045);
    let wave = pinch(along * 165. + 2.3 * around.sin() + 1.1 * (around * 2.).cos());
    -(0.0022 + 0.0022 * loose) * wave * (0.9 * bend + 0.55 * cuff + 0.05)
}
/// Trouser legs break over the shoe, crease behind the knee and pull from
/// the crotch.
pub fn breaks(y: f32, knee: f32, cut: f32, around: f32, loose: f32) -> f32 {
    let near = |at: f32, r: f32| (-((y - at) / r).powi(2)).exp();
    let wave = pinch(y * 150. + 1.5 * around.sin() + 0.9 * (around * 2. + 1.).cos());
    let top = pinch(y * 92. - 3.2 * around.cos()) * near(0.815, 0.055) * (0.5 + 0.5 * around.cos());
    -(0.0024 + 0.0030 * loose)
        * (wave * (near(knee, 0.06) * (0.6 - 0.4 * around.cos()) + near(cut + 0.05, 0.05)) + top)
}
