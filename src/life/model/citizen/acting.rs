//! How people hold themselves. Gestures are broad enough to read from across
//! the room, where a face is only a few points tall.
use super::{figure::Expression, *};
mod clearance;
mod hands;
use Act::*;
use hands::Hand;
pub(super) use hands::SHAFT;
use rig::{LOWER_ARM, LOWER_LEG, Rest, UPPER_ARM, UPPER_LEG, side};

/// Two links with a pole vector to keep the elbow or knee pointing out
/// of the body. Clamp reach so short arms never detach from sleeves.
fn solve(root: Vec3, target: Vec3, pole: Vec3, upper: f32, lower: f32) -> (Vec3, Vec3) {
    let v = target - root;
    let length = v
        .length()
        .clamp((upper - lower).abs() + 0.003, upper + lower - 0.0005);
    let dir = v.normalize_or(-Vec3::Y);
    let axial = (upper * upper - lower * lower + length * length) / (2. * length);
    let bend = (upper * upper - axial * axial).max(0.).sqrt();
    let out = (pole - dir * pole.dot(dir)).normalize_or(Vec3::Z);
    (root + dir * axial + out * bend, root + dir * length)
}
/// A pulse which rises, holds and falls once in every turn of `t`.
fn beat(t: f32) -> f32 {
    let u = (t.sin() * 1.8).clamp(-1., 1.);
    u * (1.5 - 0.5 * u * u)
}

#[derive(Clone, Copy, Debug)]
pub struct Stance {
    pub joints: [Joint; BONES],
    pub face: Expression,
    /// Colour rising to the cheeks.
    pub flush: f32,
}
/// The choices behind a stance, before they reach the bones.
#[derive(Clone, Copy)]
struct Plan {
    hip: Vec3,
    sway: f32,
    lean: f32,
    roll: f32,
    twist: f32,
    /// Yaw, nod and tilt of the head.
    head: Vec3,
    hands: [Vec3; 2],
    elbows: [Vec3; 2],
    fingers: [Hand; 2],
    contact: Option<(Pose, f32)>,
    /// How far the hand has turned to support the jaw.
    cradle: f32,
    feet: [Vec3; 2],
    heels: [f32; 2],
    face: Expression,
    flush: f32,
}
/// The face each feeling makes at its strongest.
fn expression(e: Emotion) -> Expression {
    let rest = Expression {
        smile: [0.10, 0.14],
        ..Default::default()
    };
    match e {
        Emotion::Neutral => rest,
        Emotion::Happy => Expression {
            smile: [0.91, 1.],
            lift: 0.79,
            drop: 0.18,
            jaw: 0.10,
            squint: 0.53,
            lids: [0.07; 2],
            brow_out: [0.34, 0.28],
            ..rest
        },
        Emotion::Sad => Expression {
            smile: [-0.88, -0.99],
            brow_in: 1.,
            brow_out: [-0.35; 2],
            frown: 0.35,
            lids: [0.24; 2],
            drop: -0.45,
            look: [0., -0.45],
            ..rest
        },
        Emotion::Angry => Expression {
            smile: [-0.5; 2],
            wide: -0.12,
            frown: 1.,
            brow_in: -1.,
            brow_out: [0.25; 2],
            squint: 0.7,
            lids: [0.05; 2],
            wrinkle: 0.7,
            ..rest
        },
        Emotion::Afraid => Expression {
            smile: [-0.64, -0.62],
            wide: 0.71,
            lift: 0.47,
            jaw: 0.205,
            brow_in: 1.,
            brow_out: [0.45; 2],
            frown: 0.6,
            lids: [-0.9; 2],
            drop: 0.35,
            ..rest
        },
        Emotion::Embarrassed => Expression {
            smile: [0.61, 0.14],
            wide: 0.2,
            brow_in: 0.75,
            brow_out: [0.1; 2],
            lids: [0.25; 2],
            look: [0.6, -0.5],
            squint: 0.2,
            ..rest
        },
        Emotion::Flirty => Expression {
            smile: [0.36, 1.],
            brow_out: [0.1, 0.95],
            lids: [0.46, 0.21],
            look: [0.26, 0.25],
            squint: 0.35,
            ..rest
        },
        Emotion::Focused => Expression {
            smile: [-0.057; 2],
            wide: -0.27,
            frown: 0.56,
            brow_in: -0.43,
            brow_out: [0.01, 0.27],
            lids: [0.16; 2],
            squint: 0.55,
            look: [0., -0.1],
            ..rest
        },
        Emotion::Bored => Expression {
            smile: [-0.38, 0.04],
            lids: [0.37; 2],
            brow_out: [0.58, -0.12],
            look: [0.73, 0.4],
            ..rest
        },
        Emotion::Tired => Expression {
            smile: [-0.21; 2],
            jaw: 0.17,
            lids: [0.69; 2],
            brow_in: 0.45,
            brow_out: [-0.2; 2],
            look: [0., -0.2],
            ..rest
        },
        Emotion::Disgusted => Expression {
            smile: [-0.55, -0.35],
            lift: 0.85,
            wrinkle: 1.3,
            frown: 0.75,
            brow_in: -0.5,
            brow_out: [0.1, 0.35],
            squint: 0.8,
            lids: [0.15; 2],
            ..rest
        },
        Emotion::Surprised => Expression {
            smile: [0.; 2],
            wide: -0.43,
            jaw: 0.55,
            brow_in: 1.,
            brow_out: [1.; 2],
            lids: [-1.; 2],
            ..rest
        },
    }
}
const ELBOW: Vec3 = vec3(0.2, -0.45, -0.95);

impl Plan {
    /// Blend the targets, then solve the joints. Blending matrices after
    /// the fact shortens the limbs and opens gaps in clothes and skin.
    fn towards(self, goal: Self, u: f32) -> Self {
        let amount = |a: f32, b: f32| a + (b - a) * u;
        Self {
            hip: self.hip.lerp(goal.hip, u),
            sway: amount(self.sway, goal.sway),
            lean: amount(self.lean, goal.lean),
            roll: amount(self.roll, goal.roll),
            twist: amount(self.twist, goal.twist),
            head: self.head.lerp(goal.head, u),
            hands: [0, 1].map(|i| self.hands[i].lerp(goal.hands[i], u)),
            elbows: [0, 1].map(|i| self.elbows[i].lerp(goal.elbows[i], u)),
            fingers: [0, 1].map(|i| self.fingers[i].mix(goal.fingers[i], u)),
            contact: match (self.contact, goal.contact) {
                (_, Some((p, v))) => Some((p, v * u)),
                (Some((p, v)), None) => Some((p, v * (1. - u))),
                _ => None,
            },
            cradle: amount(self.cradle, goal.cradle),
            feet: [0, 1].map(|i| self.feet[i].lerp(goal.feet[i], u)),
            heels: [0, 1].map(|i| amount(self.heels[i], goal.heels[i])),
            face: self.face.mix(&goal.face, u),
            flush: amount(self.flush, goal.flush),
        }
    }
    fn new(bio: &Profile, rest: &Rest, p: Pose) -> Self {
        let t = p.beat;
        let low = (0.42 - p.energy).max(0.) * 2.2;
        let breath = (t * 0.43).sin();
        let span = rest.shoulder[1].x;
        let mut plan = Self {
            hip: match p.support {
                Support::Feet => rest.hip,
                Support::Chair => vec3(0., 0.093, 0.),
                Support::Bed => vec3(0., 0.911, 0.),
            },
            sway: 0.,
            lean: 0.012 + 0.16 * low,
            roll: 0.,
            twist: 0.,
            head: vec3(0.1 * (t * 0.19).sin(), 0.02 + 0.3 * low, 0.),
            hands: [0, 1].map(|i| vec3(side(i) * (span + 0.075), -0.548 + 0.004 * breath, 0.045)),
            elbows: [0, 1].map(|i| ELBOW * vec3(side(i), 1., 1.)),
            cradle: 0.,
            fingers: [Hand::relaxed(); 2],
            contact: None,
            feet: rest.ankle,
            heels: [0.; 2],
            face: Expression::default(),
            flush: 0.,
        };
        if p.fitting {
            // Keep the chin level and eyes on the lens. A slight shift onto
            // one leg and relaxed elbows leave the face and outfit visible.
            plan.face.smile = [0.06, 0.095];
            plan.face.look = [0., 0.04];
            plan.sway = 0.013;
            plan.hip.y -= 0.005;
            plan.roll = -0.025;
            plan.head = vec3(0., -0.019, 0.);
            plan.lean = 0.005;
            plan.feet[0] += vec3(-0.009, 0., 0.063);
            plan.hands = [
                vec3(-span - 0.061, -0.568, 0.071),
                vec3(span + 0.063, -0.577, 0.052),
            ];
            plan.elbows = [vec3(-0.18, -0.3, -1.), vec3(0.21, -0.35, -1.)];
            return plan;
        }
        plan.feel(bio, p);
        if bio.stage() == Stage::Elder && !matches!(p.support, Support::Bed) {
            plan.lean += 0.055;
        }
        match p.support {
            Support::Chair => plan.sit(p, span),
            Support::Bed => plan.lie(span),
            Support::Feet if p.walk > 0. => {
                plan.stride(t, p.walk, rest, low, span);
                if let Some(feet) = p.soles {
                    plan.plant(feet, rest, stature(bio));
                }
            }
            Support::Feet => plan.stand(p, rest, span, bio.stage()),
        }
        if p.walk == 0. {
            if let Some(project) = p.project() {
                plan.work_at(project, p, stature(bio));
            } else if p.pair.is_none() {
                plan.work(p, span);
            }
            if let Some(canvas) = p.canvas {
                plan.paint(canvas, p, stature(bio));
            }
            if let Some(pair) = p.pair {
                plan.together(p, pair);
            } else {
                plan.speak(p, span);
            }
        }
        for shut in &mut plan.face.lids {
            *shut = if p.sleeping() { 1. } else { shut.max(p.blink) };
        }
        plan
    }
    fn smiling(&mut self, v: f32) {
        let v = v.max(0.);
        self.face = self.face.mix(&expression(Emotion::Happy), v);
    }
    fn concentrate(&mut self, v: f32) {
        self.face = self.face.mix(&expression(Emotion::Focused), v);
    }
    /// Lips move through open, wide and round shapes as words go by.
    fn say(&mut self, t: f32) {
        let (a, b) = ((t * 3.1).sin(), (t * 4.7 + 1.).sin());
        let loud = 0.65 + 0.35 * (t * 1.3).cos();
        let f = &mut self.face;
        f.jaw = (0.10 + 0.34 * (0.5 + 0.5 * a) * (0.6 + 0.4 * b)) * loud;
        f.wide = 0.42 * (t * 2.3 + 0.7).sin();
        f.lift = 0.15 + 0.25 * b.max(0.);
        f.drop = 0.25 * a.max(0.);
    }
    /// A feeling shows in the face first, then in how the body is carried.
    fn feel(&mut self, bio: &Profile, p: Pose) {
        use Emotion::*;
        let t = p.beat;
        let k = p.feeling;
        // Everyone's face rests a little differently.
        let own = (p.manner % 11) as f32 * 0.1 - 0.5;
        let mut calm = expression(Neutral);
        let bright = (p.energy * 1.5 - 1.0).clamp(-0.45, 0.4);
        calm.smile = [bright + 0.12 * own, bright - 0.10 * own];
        calm.brow_out = [0.12 * own, -0.1 * own];
        if p.energy < 0.4 {
            calm = calm.mix(&expression(Tired), (0.4 - p.energy) * 1.6);
        }
        // Feelings come and go in strength rather than freezing in place.
        let rise = (t * 0.28 + own * 9.).sin();
        let swell = 0.84 + 0.16 * rise;
        if p.emotion == Neutral {
            // The resting mouth belongs to the person. Keep its corners
            // relaxed unless the current mood really calls for a grin.
            calm.smile = calm.smile.map(|s| s * 0.37 + 0.12 * own);
            self.face = calm;
        } else {
            self.face = calm.mix(&expression(p.emotion), k * swell);
            if p.emotion == Happy {
                // The cheeks hold a smile longer than the lips part.
                let part = 0.34 + 0.66 * crate::land::smooth(-0.47, 0.64, rise);
                self.face.lift *= part;
                self.face.drop *= part;
                self.face.jaw *= part;
            }
        }
        // A glance lasts a few frames, followed by a much longer fixation.
        // Stagger the rhythm across the room without flickering on pause.
        let fix = t * (0.127 + own * 0.032) + own;
        let change = crate::land::smooth(0., 0.052, fix.rem_euclid(1.));
        let glance = |s: f32| {
            let a = (fix.floor() - 1.) * 8.41 + s + own * 5.;
            a.sin() + ((a + 8.41).sin() - a.sin()) * change
        };
        self.face.look[0] += 0.16 * glance(0.);
        self.face.look[1] += 0.073 * glance(2.);
        if bio.stage() == Stage::Elder {
            self.face.lids = self.face.lids.map(|v| v + 0.06);
        }
        match p.emotion {
            Sad => {
                self.head.y += 0.20 * k;
                self.lean += 0.07 * k;
            }
            Angry => {
                self.head.y += 0.07 * k;
                self.lean += 0.04 * k;
                self.flush += 0.35 * k;
                self.fingers = [self.fingers[0].mix(Hand::relaxed().close(0.76, 0.68), k); 2];
            }
            Afraid => {
                self.head.y -= 0.05 * k;
                self.lean -= 0.06 * k;
            }
            Embarrassed => {
                self.head += vec3(0.22, 0.13, 0.08) * k;
                self.flush += 0.9 * k;
            }
            Flirty => {
                self.head += vec3(-0.12, 0.04, 0.11) * k;
                self.flush += 0.2 * k;
            }
            Focused => self.head.y += 0.06 * k,
            Bored => self.head += vec3(0.22, -0.038, 0.14) * k,
            Tired => {
                let nod = crate::land::smooth(0.33, 1., (t * 0.67).sin());
                self.head.y += (0.15 + 0.083 * nod) * k;
                self.head.z -= 0.092 * k;
                self.face.lids = self.face.lids.map(|v| v + 0.27 * nod * k);
            }
            Disgusted => self.head += vec3(-0.16, -0.06, 0.05) * k,
            Surprised => self.head.y -= 0.08 * k,
            Happy => self.head.z += 0.04 * (t * 0.23).sin() * k,
            Neutral => {}
        }
    }
    fn stride(&mut self, t: f32, walk: f32, rest: &Rest, low: f32, span: f32) {
        self.hip.y -= walk * (0.03 - 0.014 * (2. * t).cos());
        self.sway = 0.018 * t.cos() * walk;
        self.twist = 0.13 * t.sin() * walk;
        self.lean += 0.05 * walk;
        self.head.x = -self.twist * 0.8;
        for i in 0..2 {
            let u = t + if i == 1 { PI } else { 0. };
            let swing = u.cos().max(0.);
            self.feet[i] = vec3(
                rest.ankle[i].x * 0.8,
                rest.ankle[i].y + 0.085 * swing + 0.045 * (-u.sin()).max(0.),
                0.285 * u.sin() - 0.02,
            );
            self.heels[i] = 0.62 * (-u.sin()).max(0.) - 0.3 * u.sin().max(0.) * swing.max(0.35);
            let arm = -(t + if i == 1 { PI } else { 0. }).sin();
            self.hands[i] = vec3(
                side(i) * (span + 0.028),
                -0.525 + 0.045 * arm.max(0.),
                0.04 + (0.235 - 0.12 * low) * arm,
            );
        }
    }
    fn plant(&mut self, feet: [Vec3; 2], rest: &Rest, k: f32) {
        let girth = 0.21 + k * 0.79;
        let rise = feet[1].y - feet[0].y;
        self.lean += rise.abs() * 0.12;
        self.sway *= 0.7;
        for (i, v) in feet.into_iter().enumerate() {
            let ankle = vec3(
                rest.ankle[i].x * 0.81,
                rest.ankle[i].y + v.y / k,
                v.z / girth,
            );
            self.feet[i] = ankle;
            let lift = (v.y - feet[1 - i].y).max(0.);
            let travel = (v.z / girth * 3.95).clamp(-1., 1.);
            self.hands[i].z = 0.045 - travel * 0.198;
            self.heels[i] = -0.26 * travel * (lift * 7.).min(1.);
            // Lower the pelvis before an outstretched leg would lose the floor.
            let delta = ankle - Vec3::X * self.sway - rest.leg[i];
            let reach =
                ((UPPER_LEG + LOWER_LEG - 0.008).powi(2) - delta.x * delta.x - delta.z * delta.z)
                    .max(0.)
                    .sqrt();
            self.hip.y = self.hip.y.min(rest.hip.y + delta.y + reach);
        }
    }
    /// A person at ease puts their weight on one leg.
    fn stand(&mut self, p: Pose, rest: &Rest, span: f32, stage: Stage) {
        let t = p.beat;
        let drift = (t * 0.052 + p.manner as f32 * 1.7).sin();
        let weight = drift.signum() * (drift.abs() * 4.).min(1.);
        self.sway = 0.03 * weight;
        self.hip.y -= 0.006;
        self.roll = -0.035 * weight;
        self.head.z = 0.04 * weight;
        let free = usize::from(weight < 0.);
        self.feet[free] = rest.ankle[free] + vec3(side(free) * 0.022, 0., 0.055 * weight.abs());
        if p.act.is_some() {
            return;
        }
        // The resting habit changes from time to time.
        let phase = t * 0.021;
        let habit = (p.manner as usize + phase as usize) % 6;
        let (arms, elbows, head, lean, face) =
            (self.hands, self.elbows, self.head, self.lean, self.face);
        let idle = self.fingers;
        let tired = p.energy < 0.33;
        match habit {
            _ if tired => {
                for hand in &mut self.hands {
                    hand.z = 0.09;
                    hand.x *= 0.93;
                }
            }
            _ if stage == Stage::Toddler => {
                let bounce = (t * 0.73).sin();
                self.hip.y -= 0.01 * (1. + bounce);
                self.head.y -= 0.18 + 0.08 * (t * 0.26).sin();
                for (i, hand) in self.hands.iter_mut().enumerate() {
                    let up = 0.5 + side(i) * 0.5 * bounce;
                    *hand = vec3(
                        (span + 0.102) * side(i),
                        -0.363 + 0.14 * up,
                        0.20 + 0.024 * up,
                    );
                }
            }
            1 => self.on_hips([true, true], span),
            2 => self.folded(),
            3 => {
                self.on_hips([true, false], span);
                self.head.x += 0.16;
            }
            4 => {
                self.hands = [vec3(0.046, -0.294, 0.226), vec3(0.112, -0.018, 0.160)];
                self.cradle = 1.;
                self.elbows[1] = vec3(0.35, -1., 0.1);
                self.head += vec3(-0.12, 0.05, -0.08);
                self.face.brow_out[0] += 0.5;
                self.face.look = [0.4, 0.35];
            }
            5 => {
                self.hands = [vec3(-0.068, -0.395, 0.209), vec3(0.072, -0.413, 0.23)];
                self.elbows = [0, 1].map(|i| vec3(side(i), -0.28, -0.25));
                self.head.z += 0.05;
            }
            _ => {}
        }
        // Relax through neutral at the turn of a habit. Otherwise the wrists
        // can jump half a metre between adjacent frames.
        let amount = crate::land::smooth(0., 0.079, phase.fract().min(1. - phase.fract()));
        for i in 0..2 {
            self.fingers[i] = idle[i].mix(self.fingers[i], amount);
            self.hands[i] = arms[i].lerp(self.hands[i], amount);
            self.elbows[i] = elbows[i].lerp(self.elbows[i], amount);
        }
        self.cradle *= amount;
        self.face = face.mix(&self.face, amount);
        self.head = head.lerp(self.head, amount);
        self.lean = lean + (self.lean - lean) * amount;
    }
    fn on_hips(&mut self, which: [bool; 2], span: f32) {
        for i in (0..2).filter(|&i| which[i]) {
            self.hands[i] = vec3(side(i) * (span + 0.040), -0.355, 0.033);
            self.fingers[i] = self.fingers[i].hip(i);
            self.elbows[i] = vec3(side(i), -0.1, -0.35);
        }
    }
    fn folded(&mut self) {
        // Rest one arm above the other. Leave the upper wrist forward of
        // the lower elbow so the fingers can fall alongside its sleeve.
        self.hands = [vec3(0.082, -0.174, 0.238), vec3(-0.078, -0.316, 0.209)];
        self.elbows = [vec3(-0.55, -0.8, 0.1), vec3(0.55, -0.8, 0.1)];
        self.lean -= 0.02;
    }
    fn sit(&mut self, p: Pose, span: f32) {
        self.lean -= 0.075;
        for i in 0..2 {
            self.feet[i] = self.hip
                + vec3(
                    side(i) * (0.088 + 0.02 * (p.manner % 3) as f32),
                    -0.463,
                    0.41,
                );
            self.hands[i] = vec3(side(i) * (span - 0.03), -0.415, 0.275);
        }
        if p.manner.is_multiple_of(2) && matches!(p.act, Some(Rest | Think | Watch) | None) {
            // One ankle tucked behind the other.
            self.feet[0] += vec3(0.055, 0.0, -0.05);
        }
    }
    fn lie(&mut self, span: f32) {
        // Raise the shoulders and curl the neck onto the pillow.
        self.lean = 0.076;
        self.head = vec3(0.31, 0.23, 0.035);
        self.hands = [
            vec3(-span - 0.049, -0.53, -0.026),
            vec3(span + 0.048, -0.528, -0.025),
        ];
        self.elbows = [vec3(-0.62, -0.35, -0.18), vec3(0.65, -0.33, -0.12)];
        self.feet[0].x -= 0.032;
        self.feet[1].x += 0.025;
        self.heels = [0.216, 0.286];
        self.face = Expression {
            smile: [0.04, 0.055],
            lids: [1.; 2],
            ..Expression::default()
        };
    }
    /// Hands on whatever they are doing.
    fn work(&mut self, p: Pose, span: f32) {
        let t = p.beat;
        let wave = t.sin();
        let reach = [0, 1].map(|i| {
            vec3(
                side(i) * span * 0.72,
                -0.27 + 0.04 * wave * side(i),
                0.375 - 0.05 * wave * side(i),
            )
        });
        let down = |s: &mut Self, nod: f32| s.head = vec3(0.04 * wave, nod, 0.);
        match p.act {
            Some(Eat) if p.service.is_some() => {
                self.contact = Some((p, 1.));
                let up = p.bite();
                let anchor = p.service.unwrap();
                self.lean += 0.19 - 0.05 * up;
                self.hands = [
                    vec3(-0.155, anchor.y - 0.57, 0.266),
                    vec3(0.085, anchor.y - 0.482, 0.307).lerp(vec3(0.101, 0.031, 0.194), up),
                ];
                self.elbows[1] = vec3(0.74, -0.78, -0.19).lerp(vec3(0.21, -0.97, 0.20), up);
                self.face.jaw = 0.44 * up;
                self.face.puff = 0.52 * (-beat(t * 0.8)).max(0.);
                self.face.look = [0., -0.52 + up * 0.15];
                down(self, 0.31 - 0.23 * up);
            }
            Some(Meal | Serve | Bake) if p.service.is_some() => {
                self.contact = Some((p, 1.));
                let top = p.service.unwrap();
                self.lean += 0.09;
                self.hands = [
                    vec3(-0.152, top.y - 1.311, top.z - 0.132),
                    vec3(
                        0.085 + 0.071 * wave,
                        top.y - 1.164 + 0.013 * (2. * t).sin(),
                        top.z - 0.22 + 0.06 * t.cos(),
                    ),
                ];
                self.elbows = [0, 1].map(|i| vec3(side(i) * 0.76, -0.46, -0.28));
                self.face.look = [0.11 * wave, -0.61];
                down(self, 0.38);
            }
            Some(Eat | Snack | Takeaway | Drink | Share) => {
                let up = p.raise();
                self.contact = Some((p, 1.));
                self.elbows[1] = vec3(0.32, -0.88, -0.25).lerp(vec3(0.22, -1., 0.18), up);
                self.hands[1] = vec3(0.14, -0.18, 0.25);
                self.face.look = [-0.11, -0.22 * (1. - up)];
                if p.act == Some(Drink) {
                    self.face.jaw = 0.10 * up;
                    self.face.lids = [0.25 * up; 2];
                    down(self, 0.10 - 0.25 * up);
                } else {
                    self.elbows[1] = self.elbows[1].lerp(vec3(0.56, -0.76, 0.36), up);
                    self.face.jaw = 0.48 * up;
                    self.face.puff = 0.38 * (-beat(t * 0.65)).max(0.);
                    down(self, 0.13 - 0.06 * up);
                }
            }
            Some(Fix | Tend | Harvest | Plant | Clean | Toy | Upgrade) => {
                self.lean += 0.42 + 0.03 * wave;
                self.hip.z -= 0.09;
                self.hip.y -= if matches!(p.support, Support::Feet) {
                    0.09
                } else {
                    0.
                };
                self.hands = [0, 1]
                    .map(|i| vec3(side(i) * span * 0.75, -0.37, 0.3 + 0.075 * side(i) * wave));
                down(self, 0.2);
                self.concentrate(0.7);
            }
            Some(Practice) if matches!(p.item, Some(Form::Guitar | Form::Violin)) => {
                self.contact = Some((p, 1.));
                let violin = p.item == Some(Form::Violin);
                self.elbows = [
                    vec3(-0.66, if violin { -0.34 } else { -0.19 }, 0.63),
                    vec3(0.23, -1., -0.27),
                ];
                self.hands = [vec3(-0.12, -0.21, 0.23), vec3(0.28, -0.11, 0.29)];
                self.head = if violin {
                    vec3(0.42, 0.078, -0.095)
                } else {
                    vec3(0.32, 0.185 + 0.075 * wave, 0.06 * wave)
                };
                self.lean = 0.013;
                self.sway += 0.018 * wave;
                self.roll += 0.025 * (t * 0.67).cos();
                self.face.look = [0.28, -0.42];
                self.face.lids = [0.16; 2];
                self.smiling(0.27);
            }
            Some(Act::Paint | Photo | Admire) => {
                self.hands[1] = vec3(0.09 + 0.1 * wave, -0.06 + 0.13 * (1.5 * t).cos(), 0.4);
                self.hands[0] = vec3(-0.14, -0.27, 0.22);
                self.head = vec3(-0.05 * wave, 0.03, 0.13 * (t * 0.23).sin());
                self.concentrate(0.6);
            }
            Some(Read | Learn | Homework) => {
                let center = p.binding(Joint::default()) - Vec3::Y * 1.423;
                self.hands = [0, 1].map(|i| center + book::wrist(i));
                self.elbows = [0, 1].map(|i| vec3(side(i) * 0.79, -0.73, -0.48));
                self.fingers = [0, 1].map(|i| self.fingers[i].book(i));
                down(self, 0.405);
                self.concentrate(0.35);
                self.face.look = [0.35 * beat(t * 0.9), -0.45];
            }
            Some(Think) => {
                self.hands[1] = vec3(0.112, -0.018, 0.160);
                self.cradle = 1.;
                self.elbows[1] = vec3(0.35, -1., 0.1);
                self.head = vec3(0.28 * (t * 0.21).sin(), -0.1, -0.1);
                self.face.brow_out = [0.7, 0.2];
                self.face.look = [0.55 * (t * 0.21).sin(), 0.6];
                self.face.wide = -0.2;
            }
            Some(Workout) if p.item == Some(Form::Punchbag) => {
                self.fingers = [Hand::relaxed().close(0.96, 1.); 2];
                let jab = beat(t * 1.6);
                self.hands = [0, 1]
                    .map(|i| vec3(side(i) * 0.1, -0.055, 0.2 + 0.24 * (jab * side(i)).max(0.)));
                self.twist = 0.32 * jab;
                self.lean += 0.08;
                self.concentrate(1.);
                self.face.jaw = 0.12 + 0.1 * jab.abs();
            }
            Some(Workout | Stretch) => {
                let up = 0.5 + 0.5 * beat(t * 0.6);
                self.hands = [0, 1].map(|i| {
                    vec3(
                        side(i) * (span + 0.25 * (1. - (2. * up - 1.).abs())),
                        -0.5 + 0.95 * up,
                        0.05,
                    )
                });
                self.elbows = [0, 1].map(|i| vec3(side(i), 0.1, -0.3));
                self.roll += 0.16 * wave * up;
            }
            Some(Dance) => {
                self.sway = 0.055 * wave;
                self.hip.y -= 0.035 + 0.025 * (2. * t).cos();
                self.twist = 0.26 * (t * 0.5).sin();
                self.roll = -0.1 * wave;
                self.hands = [0, 1].map(|i| {
                    let u = beat(t * 0.5 + i as f32 * 1.8);
                    vec3(side(i) * (span + 0.13), -0.1 + 0.33 * u, 0.2)
                });
                self.elbows = [0, 1].map(|i| vec3(side(i), -0.55, -0.1));
                self.head = vec3(0.2 * wave, -0.05, 0.12 * wave);
                self.smiling(1.);
                self.face.jaw = 0.18 + 0.1 * wave;
            }
            Some(Hug | Care | Duet) => {
                self.hands = [0, 1].map(|i| vec3(side(i) * 0.15, -0.09 + 0.05 * side(i), 0.4));
                self.elbows = [0, 1].map(|i| vec3(side(i), -0.35, 0.));
                self.lean += 0.09;
                self.head = vec3(0.12, 0.04, 0.2);
                self.smiling(0.75);
                self.face.lids = [0.92; 2];
            }
            Some(Gift) => {
                self.hands = [0, 1].map(|i| vec3(side(i) * 0.09, -0.2, 0.36));
                self.smiling(0.9);
                self.face.brow_in = 0.5;
                self.face.brow_out = [0.7; 2];
            }
            Some(Birthday) => {
                let up = beat(t * 1.4);
                self.hands = [0, 1].map(|i| vec3(side(i) * (span + 0.09), 0.27 + 0.1 * up, 0.13));
                self.elbows = [0, 1].map(|i| vec3(side(i), 0., 0.1));
                self.hip.y += 0.012 * up.max(0.);
                self.smiling(1.);
                self.face.jaw = 0.55;
                self.face.brow_out = [0.8; 2];
            }
            Some(
                Meal | Serve | Bake | Wash | Dishes | Craft | Practice | Code | Contract | Write
                | Game | Laundry | Makeup,
            ) => {
                self.hands = reach;
                self.lean += 0.06;
                down(self, 0.2);
            }
            Some(Watch) => self.smiling(0.35 + 0.35 * (t * 0.17).sin()),
            _ => {}
        }
    }
    fn work_at(&mut self, project: Project, p: Pose, k: f32) {
        self.contact = Some((p, 1.));
        let beat = p.beat;
        let (lean, hip, nod) = match project {
            Project::Carpentry => {
                let tall = ((k - 0.87) * 2.).clamp(0., 0.65);
                let swing = (beat * 1.54).cos();
                (
                    0.219 + 0.38 * tall + 0.018 * swing,
                    0.176 * tall,
                    0.4 + 0.025 * swing,
                )
            }
            Project::Sewing => {
                let tall = ((k - 0.79) * 3.2).clamp(0., 1.13);
                (0.145 + 0.141 * tall, 0., 0.248 + 0.086 * tall)
            }
            Project::Repair => (0.142, 0.0, 0.43),
        };
        self.lean = lean;
        self.hip.y -= hip;
        self.hip.z -= 0.165 * lean;
        self.elbows = [vec3(-0.87, -0.51, -0.41), vec3(0.89, -0.48, -0.36)];
        self.head = vec3(0.024 * (0.6 * beat).sin(), nod, 0.023 * (0.43 * beat).sin());
        self.face.look = [
            if project == Project::Carpentry {
                0.29
            } else {
                -0.08
            },
            -0.57,
        ];
        self.concentrate(0.66);
    }
    fn paint(&mut self, canvas: Canvas, p: Pose, k: f32) {
        let stroke = canvas.stroke(p.beat, vec3(0.21 + 0.79 * k, k, 0.21 + 0.79 * k));
        self.contact = Some((p, 1.));
        self.head = vec3(
            0.044 * p.beat.sin(),
            if canvas.table { 0.53 } else { 0.17 },
            0.045 * (p.beat * 0.61).cos(),
        );
        self.face.look = [
            0.14 * (p.beat * 0.41).cos(),
            if canvas.table { -0.5 } else { -0.28 },
        ];
        self.concentrate(0.65);
        self.elbows = [vec3(-0.84, -0.69, -0.21), vec3(0.92, -0.43, -0.23)];
        if canvas.table {
            let crouch = ((k - 0.61) * 2.46).clamp(0., 1.12);
            self.lean = 0.50 + 0.51 * crouch;
            self.hip.y -= 0.251 * crouch;
            self.hip.z -= 0.062 * crouch;
            self.hands[0] = vec3(-0.21, -0.45, 0.287);
        } else {
            self.lean = 0.056 + 0.075 * (p.beat * 0.37).sin();
        }
        self.head.x += (stroke.grips[1].x - 0.13) * 0.56;
    }
    fn together(&mut self, p: Pose, pair: Pair) {
        let wave = (0.72 * p.beat).sin();
        let gaze = p.exchange.map_or(0., |(_, v)| v);
        self.roll = 0.;
        self.lean = 0.036;
        self.head = vec3(0.025 * wave, 0.024 + 0.71 * gaze, -0.041);
        self.face.look = [0., -0.61 * gaze];
        self.smiling(0.81);
        self.face.brow_in = 0.45;
        self.elbows = [vec3(-0.67, -0.65, -0.31), vec3(0.67, -0.65, -0.31)];
        match pair.action {
            Hug => {
                self.contact = Some((p, 1.));
                let under = if pair.shoulders() { 0.33 } else { -0.36 };
                self.elbows = [vec3(-1., under, 0.08), vec3(1., under, 0.05)];
                let ease = (pair.phase * std::f32::consts::TAU).sin();
                self.sway = 0.023 + 0.006 * ease;
                self.roll = -0.053 + 0.012 * ease;
                self.head = vec3(
                    0.57 + 0.07 * ease,
                    0.046 + 0.27 * gaze + 0.031 * wave,
                    0.171,
                );
                self.hip.y -= pair.dip() * 0.7;
                self.lean = 0.114 + 0.115 * pair.dip() - 0.028 * ease;
                let shut = crate::land::smooth(0.06, 0.24, pair.phase)
                    * (1. - crate::land::smooth(0.69, 0.98, pair.phase));
                self.face.lids = [0.96 * shut; 2];
            }
            Gift => {
                self.contact = Some((p, 1.));
                let dip = pair.dip() * pair.presenting();
                self.hip.y -= dip;
                self.hip.z -= 0.042 - 0.095 * dip;
                self.lean = 0.082 + 1.29 * dip;
                let look = crate::land::smooth(0.14, 0.32, pair.phase)
                    * (1. - crate::land::smooth(0.62, 0.94, pair.phase));
                self.head.y += (0.31 - self.head.y) * look;
                self.face.look[1] += (-0.44 - self.face.look[1]) * look;
                self.face.jaw = if !pair.initiating {
                    0.14 + 0.22 * look
                } else {
                    0.072 + 0.076 * wave
                };
                self.face.brow_out = [0.64; 2];
            }
            Propose if pair.initiating => {
                self.contact = Some((p, 1.));
                self.hip = vec3(0., 0.51, -0.06);
                self.feet = [vec3(-0.09, 0.079, 0.29), vec3(0.09, 0.1, -0.44)];
                self.heels = [0., 1.1];
                self.sway = 0.;
                self.head = vec3(
                    0.038 * wave,
                    (-0.321 + 0.45 * gaze).clamp(-0.50, -0.025),
                    0.022 * wave,
                );
                self.face.brow_in = 0.86;
                self.face.look = [0., 0.43 - 0.27 * gaze];
                self.say(p.beat);
            }
            Propose => {
                // The listener looks down to the open case, then back to
                // the person's eyes. Both hands remain above the waist.
                self.head = vec3(
                    0.08 * wave,
                    (0.34 + 0.44 * gaze).clamp(0.17, 0.62) + 0.033 * wave,
                    0.108,
                );
                self.hands = [
                    vec3(-0.022, -0.117, 0.209),
                    vec3(0.101, -0.053 + 0.027 * wave, 0.195),
                ];
                self.elbows = [vec3(-0.64, -1., 0.23), vec3(0.48, -1., 0.27)];
                self.face.look = [0.02, -0.47];
                self.face.jaw = 0.27 + 0.126 * wave;
                self.face.brow_out = [0.95; 2];
                self.flush = 0.34;
            }
            _ => {}
        }
    }
    fn speak(&mut self, p: Pose, span: f32) {
        if !p.talking() {
            return;
        }
        let t = p.beat;
        // Speak for a while, then listen. The two sides of a chat differ in phase.
        let (phase, gaze) = p.exchange.unwrap_or((t * 0.22 + p.manner as f32 * 2.1, 0.));
        let turn = phase.sin();
        let listening = *self;
        let speaking = turn > 0.;
        let (a, b) = (beat(t * 0.9), beat(t * 0.63 + 1.));
        let gesture = (p.manner as usize + (phase / PI) as usize) % 4;
        if speaking {
            self.say(t);
        }
        self.head = vec3(0.09 * a, 0.03 - 0.07 * b, 0.07 * b);
        let lively = 0.25 + 0.45 * b;
        self.face.brow_in += 0.6 * lively;
        self.face.brow_out = self.face.brow_out.map(|v| v + lively);
        if speaking && !matches!(p.support, Support::Bed) {
            match gesture {
                // Both palms out, explaining.
                0 => {
                    self.fingers = [0, 1].map(|i| {
                        self.fingers[i].wave(i, vec3(side(i) * 0.07, 0.38 + 0.12 * b, 0.91))
                    });
                    self.hands = [0, 1]
                        .map(|i| vec3(side(i) * (span + 0.09 + 0.05 * a), -0.2 + 0.08 * b, 0.26));
                }
                1 => {
                    self.hands[1] = vec3(0.17 + 0.07 * a, -0.08 + 0.11 * b, 0.31);
                    self.fingers[1] = self.fingers[1].wave(1, vec3(-0.25, 0.51 + 0.23 * b, 0.87));
                    self.on_hips([matches!(p.support, Support::Feet), false], span);
                }
                2 => {
                    self.hands = [
                        vec3(-0.08, -0.21, 0.24),
                        vec3(0.08 + 0.1 * a.max(0.), -0.2 + 0.07 * b, 0.28),
                    ];
                }
                _ => self.hands[0] = vec3(-0.2 - 0.09 * a, -0.05 + 0.13 * b, 0.27),
            }
        } else if matches!(p.support, Support::Feet) && gesture % 2 == 1 {
            self.folded();
        }
        // Brief pauses between turns let the hands return to a neutral
        // position. Only the current speaker is forming words.
        *self = listening.towards(*self, crate::land::smooth(0., 0.43, turn.abs()));
        if p.exchange.is_some() {
            self.head.y += gaze * 0.68 + if speaking { 0. } else { 0.085 * a.max(0.) };
            self.face.look[1] = (self.face.look[1] - gaze * 0.62).clamp(-0.9, 0.9);
        }
        match p.act {
            Some(Joke) => {
                self.lean -= 0.07 * a.max(0.);
                self.smiling(1.);
                self.face.jaw = 0.22 + 0.35 * (t * 2.6).sin().abs();
                self.face.lids = [0.5 * a.max(0.); 2];
                self.head.y -= 0.12 * a.max(0.);
            }
            Some(Argue) => {
                self.lean += 0.13;
                self.on_hips([true, false], span);
                self.hands[1] = vec3(0.12 + 0.05 * (t * 2.4).sin(), -0.03 + 0.05 * a, 0.37);
                self.elbows[1] = vec3(0.7, -0.6, 0.);
                self.fingers[1] = self.fingers[1].point(vec3(-0.116, 0.36 + 0.08 * a, 1.), Vec3::Y);
                self.fingers[1].point_index();
                self.head = vec3(0.06 * a, 0.02, 0.05 * a);
                self.face = expression(Emotion::Angry);
                self.face.jaw = 0.15 + 0.5 * (t * 2.9).sin().abs();
                self.face.lift = 0.5;
                self.face.drop = 0.6;
            }
            Some(Sorry) => {
                self.hands = [vec3(-0.035, -0.32, 0.22), vec3(0.035, -0.31, 0.23)];
                self.lean += 0.08;
                self.head = vec3(0.1, 0.32, 0.06);
                let words = self.face.jaw * 0.5;
                self.face = expression(Emotion::Sad);
                self.face.jaw = words;
            }
            Some(Flirt) => {
                self.hands[1] = vec3(0.17, 0.045, 0.085);
                self.elbows[1] = vec3(1., -0.5, 0.2);
                self.sway += 0.035;
                self.head = vec3(-0.16, 0.05, 0.19);
                let words = self.face.jaw * 0.6;
                self.face = expression(Emotion::Flirty);
                self.face.jaw = words;
                self.flush = 0.25;
            }
            Some(Call) => {
                self.contact = Some((p, 1.));
                self.fingers[1] = Hand::relaxed();
                self.hands[1] = vec3(0.125, 0.045, 0.045);
                self.elbows[1] = vec3(0.6, -1., 0.35);
                self.head.z = 0.12;
            }
            Some(Marry) => {
                self.hands = [0, 1].map(|i| vec3(side(i) * 0.06, -0.2, 0.35));
                self.smiling(1.);
            }
            Some(Propose) if matches!(p.support, Support::Feet) => {
                self.hip = vec3(0., 0.51, -0.06);
                self.feet = [vec3(-0.09, 0.079, 0.29), vec3(0.09, 0.1, -0.44)];
                self.heels = [0., 1.1];
                self.sway = 0.;
                self.hands = [vec3(-0.05, -0.17, 0.33), vec3(0.05, -0.16, 0.34)];
                self.head = vec3(0., -0.32, 0.);
                self.smiling(0.8);
                self.face.brow_in = 0.9;
                self.face.look = [0., 0.4];
            }
            _ => {}
        }
    }
}

impl Stance {
    pub fn new(bio: &Profile, rest: &Rest, pose: Pose) -> Self {
        Self::solve(bio, rest, Plan::new(bio, rest, pose))
    }
    pub(super) fn between(bio: &Profile, rest: &Rest, from: Pose, to: Pose, u: f32) -> Self {
        let mut plan = Plan::new(bio, rest, from).towards(Plan::new(bio, rest, to), u);
        let bend = 4. * u * (1. - u);
        if let Some(i) = from.instrument.or(to.instrument) {
            // Crouch to reach the stand. Shorter players need less of
            // a dip even though they will play a smaller instrument.
            let dip = crate::land::smooth(0.009, 0.23, i.held)
                * (1. - crate::land::smooth(0.27, 0.558, i.held))
                * ((stature(bio) - 0.545) * 2.24).clamp(0., 1.13);
            plan.hip.y -= 0.342 * dip;
            plan.hip.z -= 0.082 * dip;
            plan.lean += 0.74 * dip;
            plan.head.y += 0.527 * dip;
        }
        if from.support != to.support {
            if from.support == Support::Bed || to.support == Support::Bed {
                // Draw the knees up before swinging the legs over the side.
                for foot in &mut plan.feet {
                    *foot += vec3(0., 0.23, 0.38) * bend;
                }
                plan.lean += 0.24 * bend;
            } else {
                plan.lean += 0.34 * bend;
                plan.head.y -= 0.12 * bend;
                plan.hip.z -= 0.05 * bend;
            }
        }
        Self::solve(bio, rest, plan)
    }
    fn solve(bio: &Profile, rest: &Rest, plan: Plan) -> Self {
        let mut j = [Joint::default(); BONES];
        let hips =
            Quat::from_rotation_z(-plan.sway * 1.6) * Quat::from_rotation_y(-plan.twist * 0.5);
        let chest = Quat::from_rotation_y(plan.twist)
            * Quat::from_rotation_z(plan.roll + plan.sway * 0.8)
            * Quat::from_rotation_x(plan.lean);
        let head = Quat::from_rotation_y(plan.head.x + plan.twist * 0.3)
            * Quat::from_rotation_z(plan.head.z)
            * Quat::from_rotation_x(plan.head.y + plan.lean * 0.35);
        let hip = plan.hip + Vec3::X * plan.sway;
        j[rig::HIPS] = Joint::about(rest.hip, hips, hip);
        j[rig::SPINE] = Joint::about(
            rest.waist,
            hips.slerp(chest, 0.55),
            j[rig::HIPS].at(rest.waist),
        );
        j[rig::CHEST] = Joint::about(rest.chest, chest, j[rig::SPINE].at(rest.chest));
        j[rig::NECK] = Joint::about(
            rest.neck,
            chest.slerp(head, 0.45),
            j[rig::CHEST].at(rest.neck),
        );
        j[rig::HEAD] = Joint::about(rest.nape(), head, j[rig::NECK].at(rest.nape()));
        let base = j[rig::CHEST].at(vec3(0., 1.423, 0.));
        let mut plan = plan;
        plan.hold(bio, rest, j[rig::HEAD], j[rig::CHEST]);
        for i in 0..2 {
            let s = side(i);
            let start = j[rig::CHEST].at(rest.shoulder[i]);
            let (reach, hint) = clearance::arm(bio, rest, &plan, i);
            let pole = chest * hint;
            let waist = j[rig::SPINE].at(rest.waist + vec3(s * rest.waist_reach, 0., 0.007));
            // Travel around the hip and collar on the way to or from
            // contact. A straight path cuts through a loose jacket.
            let near = plan.fingers[i].waist;
            let cheek = if i == 1 { plan.cradle } else { 0. };
            let bend = |u: f32| 4. * u * (1. - u);
            let arc = vec3(
                s * (0.055 * bend(near) + 0.026 * bend(cheek)),
                0.,
                0.039 * bend(cheek),
            );
            let target = (base + chest * reach).lerp(waist, near) + chest * arc;
            let (elbow, wrist) = solve(start, target, pole, UPPER_ARM, LOWER_ARM);
            let calm = ELBOW * vec3(s, 1., 1.);
            let sleeve = Joint::segment(
                [rest.shoulder[i], rest.elbow[i]],
                calm,
                [start, elbow],
                pole,
            );
            // The wrist can turn a great deal without twisting the shirt
            // at its shoulder. Transfer most of that roll past the elbow,
            // keeping exactly the same contact points on both bones.
            let upper = (rest.elbow[i] - rest.shoulder[i]).normalize();
            let swing = Quat::from_rotation_arc(chest * upper, (elbow - start).normalize()) * chest;
            j[rig::ARM + i] = Joint::about(rest.shoulder[i], swing.slerp(sleeve.turn, 0.32), start);
            j[rig::FORE + i] =
                Joint::segment([rest.elbow[i], rest.wrist[i]], calm, [elbow, wrist], pole);
            let fore = j[rig::FORE + i];
            j[rig::HAND + i] = if i == 1 && plan.cradle > 0. {
                // Rest the index finger under the cheek. Move the target
                // with the head as it turns, then let the wrist follow.
                let touch =
                    j[rig::HEAD].at(rest.head + vec3(0.033, -0.084, 0.089) * rest.head_scale);
                let reach = (wrist - elbow).normalize();
                let aim = (touch - wrist).normalize_or(reach);
                let turn = Quat::from_rotation_arc(reach, aim);
                let slack = (0.64 / turn.angle_between(Quat::IDENTITY).max(0.001)).min(1.);
                let roll = Quat::from_axis_angle(reach, 0.93 * plan.cradle);
                let turn = Quat::IDENTITY.slerp(turn, slack * plan.cradle) * roll * fore.turn;
                Joint::about(rest.wrist[i], turn, wrist)
            } else {
                fore
            };
            let mut hand = plan.fingers[i];
            if i == 1 && plan.cradle > 0. {
                let mut point = hand;
                point.point_index();
                hand = hand.mix(point, plan.cradle * 0.62);
            }
            let carrier = chest.slerp(j[rig::HIPS].turn, hand.waist);
            hand.apply(rest, i, carrier, &mut j);
            let root = j[rig::HIPS].at(rest.leg[i]);
            let out = vec3(0.1 * s, 0., 1.);
            let (knee, ankle) = solve(root, plan.feet[i], out, UPPER_LEG, LOWER_LEG);
            j[rig::THIGH + i] = Joint::segment([rest.leg[i], rest.knee[i]], out, [root, knee], out);
            j[rig::SHIN + i] =
                Joint::segment([rest.knee[i], rest.ankle[i]], out, [knee, ankle], out);
            j[rig::FOOT + i] =
                Joint::about(rest.ankle[i], Quat::from_rotation_x(plan.heels[i]), ankle);
        }
        Self {
            joints: j,
            face: plan.face,
            flush: plan.flush,
        }
    }
}
