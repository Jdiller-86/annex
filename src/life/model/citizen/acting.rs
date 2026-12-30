//! How people hold themselves. Gestures are broad enough to read from across
//! the room, where a face is only a few points tall.
use super::*;
mod clearance;
use Act::*;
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
    pub closed: f32,
    pub open: f32,
    pub gaze: f32,
}
/// The choices behind a stance, before they reach the bones.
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
    feet: [Vec3; 2],
    heels: [f32; 2],
    smile: f32,
    /// Raised or drawn together.
    brows: [f32; 2],
    open: f32,
    closed: f32,
    gaze: f32,
}
const ELBOW: Vec3 = vec3(0.2, -0.45, -0.95);

impl Plan {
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
            feet: rest.ankle,
            heels: [0.; 2],
            smile: (p.energy * 2.4 - 1.15).clamp(-0.8, 0.75),
            brows: [-0.4 * low, 0.],
            open: 0.,
            closed: if p.sleeping() {
                1.
            } else if p.blink {
                0.95
            } else {
                0.16 * low
            },
            gaze: 0.1 * (t * 0.31).sin(),
        };
        if bio.stage() == Stage::Elder && !matches!(p.support, Support::Bed) {
            plan.lean += 0.055;
        }
        match p.support {
            Support::Chair => plan.sit(p, span),
            Support::Bed => plan.lie(span),
            Support::Feet if p.walk > 0. => plan.stride(t, p.walk, rest, low, span),
            Support::Feet => plan.stand(p, rest, span),
        }
        if p.walk == 0. {
            plan.work(p, span);
            plan.speak(p, span);
        }
        plan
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
    /// A person at ease puts their weight on one leg.
    fn stand(&mut self, p: Pose, rest: &Rest, span: f32) {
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
        let (arms, elbows, head, lean) = (self.hands, self.elbows, self.head, self.lean);
        let tired = p.energy < 0.33;
        match habit {
            _ if tired => {
                for hand in &mut self.hands {
                    hand.z = 0.09;
                    hand.x *= 0.93;
                }
            }
            1 => self.on_hips([true, true], span),
            2 => self.folded(),
            3 => {
                self.on_hips([true, false], span);
                self.head.x += 0.16;
            }
            4 => {
                self.hands = [vec3(0.02, -0.235, 0.205), vec3(0.055, -0.075, 0.185)];
                self.elbows[1] = vec3(0.35, -1., 0.1);
                self.head += vec3(-0.12, 0.05, -0.08);
                self.brows[0] = 0.3;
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
            self.hands[i] = arms[i].lerp(self.hands[i], amount);
            self.elbows[i] = elbows[i].lerp(self.elbows[i], amount);
        }
        self.head = head.lerp(self.head, amount);
        self.lean = lean + (self.lean - lean) * amount;
    }
    fn on_hips(&mut self, which: [bool; 2], span: f32) {
        for i in (0..2).filter(|&i| which[i]) {
            self.hands[i] = vec3(side(i) * (span + 0.035), -0.37, 0.028);
            self.elbows[i] = vec3(side(i), -0.1, -0.35);
        }
    }
    fn folded(&mut self) {
        self.hands = [vec3(0.085, -0.225, 0.19), vec3(-0.075, -0.25, 0.215)];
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
        self.lean = 0.;
        self.head = vec3(0.45, 0., 0.);
        self.hands = [vec3(-span * 0.6, -0.3, 0.17), vec3(span + 0.06, -0.5, 0.05)];
        self.smile = 0.15;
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
            Some(Eat | Snack | Takeaway | Drink | Share) => {
                let up = beat(t * 0.8).max(0.);
                self.hands = [
                    vec3(-0.085, -0.26, 0.26),
                    vec3(0.075, -0.24 + 0.2 * up, 0.27 - 0.07 * up),
                ];
                self.elbows[1] = vec3(0.6, -0.8, -0.2);
                self.open = 0.5 * up;
                down(self, 0.1 - 0.05 * up);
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
                self.brows[1] = 0.35;
            }
            Some(Practice) if matches!(p.item, Some(Form::Guitar | Form::Violin)) => {
                self.hands = [
                    vec3(-0.09, -0.29 + 0.075 * (t * 2.).sin(), 0.19),
                    vec3(0.32, -0.12, 0.23),
                ];
                self.head = vec3(0.32, 0.16, 0.06 * wave);
                self.sway += 0.02 * wave;
                self.closed = 0.3;
            }
            Some(Act::Paint | Photo | Admire) => {
                self.hands[1] = vec3(0.09 + 0.1 * wave, -0.06 + 0.13 * (1.5 * t).cos(), 0.4);
                self.hands[0] = vec3(-0.14, -0.27, 0.22);
                self.head = vec3(-0.05 * wave, 0.03, 0.13 * (t * 0.23).sin());
                self.brows[1] = 0.3;
            }
            Some(Read | Learn | Homework) => {
                self.hands = [0, 1].map(|i| vec3(side(i) * 0.125, -0.205 + 0.01 * wave, 0.25));
                down(self, 0.33);
            }
            Some(Think) => {
                self.hands[1] = vec3(0.055, -0.075, 0.185);
                self.elbows[1] = vec3(0.35, -1., 0.1);
                self.head = vec3(0.28 * (t * 0.21).sin(), -0.1, -0.1);
                self.brows[0] = 0.6;
            }
            Some(Workout) if p.item == Some(Form::Punchbag) => {
                let jab = beat(t * 1.6);
                self.hands = [0, 1]
                    .map(|i| vec3(side(i) * 0.1, -0.055, 0.2 + 0.24 * (jab * side(i)).max(0.)));
                self.twist = 0.32 * jab;
                self.lean += 0.08;
                self.brows[1] = 1.;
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
                self.smile = 1.;
                self.open = 0.35;
            }
            Some(Hug | Care | Duet) => {
                self.hands = [0, 1].map(|i| vec3(side(i) * 0.15, -0.09 + 0.05 * side(i), 0.4));
                self.elbows = [0, 1].map(|i| vec3(side(i), -0.35, 0.));
                self.lean += 0.09;
                self.head = vec3(0.12, 0.04, 0.2);
                self.closed = 0.7;
                self.smile = 0.9;
            }
            Some(Gift) => {
                self.hands = [0, 1].map(|i| vec3(side(i) * 0.09, -0.2, 0.36));
                self.smile = 1.;
                self.brows[0] = 0.7;
            }
            Some(Birthday) => {
                let up = beat(t * 1.4);
                self.hands = [0, 1].map(|i| vec3(side(i) * (span + 0.09), 0.27 + 0.1 * up, 0.13));
                self.elbows = [0, 1].map(|i| vec3(side(i), 0., 0.1));
                self.hip.y += 0.012 * up.max(0.);
                self.smile = 1.;
                self.open = 0.8;
                self.brows[0] = 1.;
            }
            Some(
                Meal | Serve | Bake | Wash | Dishes | Craft | Practice | Code | Contract | Write
                | Game | Laundry | Makeup,
            ) => {
                self.hands = reach;
                self.lean += 0.06;
                down(self, 0.2);
            }
            Some(Watch) => self.smile = 0.5 + 0.3 * (t * 0.17).sin(),
            _ => {}
        }
    }
    fn speak(&mut self, p: Pose, span: f32) {
        if !p.talking() {
            return;
        }
        let t = p.beat;
        // Speak for a while, then listen. The two sides of a chat differ in phase.
        let turn = (t * 0.22 + p.manner as f32 * 2.1).sin();
        let speaking = turn > -0.15;
        let (a, b) = (beat(t * 0.9), beat(t * 0.63 + 1.));
        let gesture = (p.manner as usize + (t * 0.11) as usize) % 4;
        self.open = if speaking {
            0.18 + 0.62 * (t * 3.1).sin().abs() * (0.6 + 0.4 * (t * 1.3).cos())
        } else {
            0.
        };
        self.head = vec3(0.09 * a, 0.03 - 0.07 * b, 0.07 * b);
        self.brows[0] = 0.45 + 0.4 * b;
        if speaking && !matches!(p.support, Support::Bed) {
            match gesture {
                // Both palms out, explaining.
                0 => {
                    self.hands = [0, 1]
                        .map(|i| vec3(side(i) * (span + 0.09 + 0.05 * a), -0.2 + 0.08 * b, 0.26));
                }
                1 => {
                    self.hands[1] = vec3(0.17 + 0.07 * a, -0.08 + 0.11 * b, 0.31);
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
        match p.act {
            Some(Joke) => {
                self.lean -= 0.07 * a.max(0.);
                self.smile = 1.;
                self.open = 0.35 + 0.55 * (t * 2.6).sin().abs();
                self.closed = 0.35 * a.max(0.);
                self.head.y -= 0.12 * a.max(0.);
            }
            Some(Argue) => {
                self.lean += 0.13;
                self.on_hips([true, false], span);
                self.hands[1] = vec3(0.12 + 0.05 * (t * 2.4).sin(), -0.03 + 0.05 * a, 0.37);
                self.elbows[1] = vec3(0.7, -0.6, 0.);
                self.head = vec3(0.06 * a, 0.02, 0.05 * a);
                self.smile = -1.;
                self.brows = [0., 1.2];
                self.open = 0.3 + 0.65 * (t * 2.9).sin().abs();
            }
            Some(Sorry) => {
                self.hands = [vec3(-0.035, -0.32, 0.22), vec3(0.035, -0.31, 0.23)];
                self.lean += 0.08;
                self.head = vec3(0.1, 0.32, 0.06);
                self.smile = -0.75;
                self.brows = [0.8, -0.5];
                self.open *= 0.35;
            }
            Some(Flirt) => {
                self.hands[1] = vec3(0.17, 0.045, 0.085);
                self.elbows[1] = vec3(1., -0.5, 0.2);
                self.sway += 0.035;
                self.head = vec3(-0.16, 0.05, 0.19);
                self.smile = 0.9;
                self.closed = 0.24;
            }
            Some(Call) => {
                self.hands[1] = vec3(0.125, 0.045, 0.045);
                self.elbows[1] = vec3(0.6, -1., 0.35);
                self.head.z = 0.12;
            }
            Some(Marry) => {
                self.hands = [0, 1].map(|i| vec3(side(i) * 0.06, -0.2, 0.35));
                self.smile = 1.;
            }
            Some(Propose) if matches!(p.support, Support::Feet) => {
                self.hip = vec3(0., 0.51, -0.06);
                self.feet = [vec3(-0.09, 0.079, 0.29), vec3(0.09, 0.1, -0.44)];
                self.heels = [0., 1.1];
                self.sway = 0.;
                self.hands = [vec3(-0.05, -0.17, 0.33), vec3(0.05, -0.16, 0.34)];
                self.head = vec3(0., -0.32, 0.);
                self.smile = 1.;
                self.brows = [1., -0.4];
            }
            _ => {}
        }
    }
}

impl Stance {
    pub fn new(bio: &Profile, rest: &Rest, pose: Pose) -> Self {
        let plan = Plan::new(bio, rest, pose);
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
        let skull = j[rig::HEAD];
        let hs = rest.head_scale;
        let on_face = |turn: Quat, pivot: Vec3, shift: Vec3| {
            let local = Joint::about(pivot, turn, pivot + shift * hs);
            Joint {
                turn: skull.turn * local.turn,
                shift: skull.at(local.shift),
            }
        };
        let hinge = rest.head + vec3(0., -0.03, -0.004) * hs;
        j[rig::JAW] = on_face(
            Quat::from_rotation_x(0.27 * plan.open.min(1.)),
            hinge,
            Vec3::ZERO,
        );
        for i in 0..2 {
            let s = side(i);
            let v = plan.smile;
            j[rig::SMILE + i] = on_face(
                Quat::IDENTITY,
                rest.head,
                vec3(
                    s * 0.0042 * v.max(-0.3),
                    0.0052 * v - 0.003 * plan.open,
                    -0.0022 * v.max(0.),
                ),
            );
            let [up, frown] = plan.brows;
            j[rig::BROW + i] = on_face(
                Quat::from_rotation_z(s * 0.24 * frown),
                rest.head + vec3(s * 0.045, 0.028, 0.06) * hs,
                vec3(-s * 0.0022 * frown.max(0.), 0.0052 * up - 0.002 * frown, 0.),
            );
        }
        let base = j[rig::CHEST].at(vec3(0., 1.423, 0.));
        for i in 0..2 {
            let s = side(i);
            let start = j[rig::CHEST].at(rest.shoulder[i]);
            let (reach, hint) = clearance::arm(bio, rest, &plan, i);
            let pole = chest * hint;
            let target = base + chest * reach;
            let (elbow, wrist) = solve(start, target, pole, UPPER_ARM, LOWER_ARM);
            let calm = ELBOW * vec3(s, 1., 1.);
            j[rig::ARM + i] = Joint::segment(
                [rest.shoulder[i], rest.elbow[i]],
                calm,
                [start, elbow],
                pole,
            );
            j[rig::FORE + i] =
                Joint::segment([rest.elbow[i], rest.wrist[i]], calm, [elbow, wrist], pole);
            j[rig::HAND + i] = j[rig::FORE + i];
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
            closed: plan.closed,
            open: plan.open,
            gaze: plan.gaze,
        }
    }
    /// The middle of the palm and the direction of the fingers.
    pub fn palm(&self, rest: &Rest, i: usize) -> (Vec3, Vec3) {
        let dir = (rest.wrist[i] - rest.elbow[i]).normalize();
        let hand = &self.joints[rig::HAND + i];
        (hand.at(rest.wrist[i] + dir * 0.075), hand.turn * dir)
    }
}
