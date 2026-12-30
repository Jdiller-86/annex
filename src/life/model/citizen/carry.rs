//! Objects used on the move. Their contact point drives the wrist, and
//! their final placement uses the solved hand so a limited reach never
//! leaves an object behind.
use super::{rig::Rest, *};
use Act::{Call, Drink, Eat, Share, Snack, Takeaway};

pub(super) struct Carry {
    pub center: Vec3,
    pub turn: Quat,
    /// Local point on the object and matching rest-space point in the palm.
    pub handle: Vec3,
    pub grip: Vec3,
    /// Directions in object space. +Y runs up the handset and the mug.
    pub along: Vec3,
    pub thumb: Vec3,
    pub curl: f32,
    pub oppose: f32,
}
impl Pose {
    pub(super) fn raise(self) -> f32 {
        let cycle = if self.act == Some(Drink) { 0.46 } else { 0.65 };
        crate::land::smooth(-0.32, 0.81, (self.beat * cycle).sin())
    }

    pub(super) fn carry(self, r: &Rest, head: Joint, chest: Joint) -> Option<Carry> {
        if self.walk > 0. || self.service.is_some() {
            return None;
        }
        let center = |p| chest.at(p);
        let lips = head.at(r.head + vec3(0.001, -0.059, 0.098) * r.head_scale);
        let up = self.raise();
        match self.act? {
            Drink => {
                // Tilt around the near side of the rim, keeping the
                // liquid below it as the cup tips towards the mouth.
                let tip = Quat::from_rotation_x(-0.68 * up * up);
                let turn = tip * Quat::from_rotation_y(-0.63);
                let near = vec3(0., 0.049, -0.039);
                let lower = center(vec3(0.063, 1.235, 0.30));
                Some(Carry {
                    center: lower.lerp(lips - tip * near, up) + Vec3::Z * (up * (1. - up) * 0.11),
                    turn,
                    handle: vec3(0.073, 0., 0.),
                    grip: acting::SHAFT,
                    along: Vec3::Z,
                    thumb: Vec3::Y,
                    curl: 0.88,
                    oppose: 0.92,
                })
            }
            Call => {
                // The earpiece follows the speaker's head even on a nod.
                let turn = head.turn * Quat::from_rotation_x(-0.54);
                let ear = head.at(r.head + vec3(0.088, -0.012, -0.004) * r.head_scale);
                Some(Carry {
                    center: ear - turn * vec3(-0.005, 0.052, 0.),
                    turn,
                    handle: vec3(0., -0.036, 0.003),
                    grip: vec3(-0.021, 0.072, 0.),
                    along: vec3(0., 0.91, -0.41),
                    thumb: vec3(0., -0.41, -0.91),
                    curl: 0.057,
                    oppose: 0.17,
                })
            }
            Snack | Eat | Takeaway | Share => {
                let turn = Quat::from_rotation_y(-0.69 - 0.50 * up)
                    * Quat::from_rotation_x(-0.23 - 0.34 * up);
                let lower = center(vec3(0.084, 1.221, 0.315));
                Some(Carry {
                    center: lower.lerp(lips - turn * Vec3::Z * 0.058, up)
                        + Vec3::Z * (up * (1. - up) * 0.18),
                    turn,
                    handle: Vec3::ZERO,
                    grip: vec3(-0.035, 0.087, -0.002),
                    along: Vec3::Z,
                    thumb: Vec3::X,
                    curl: 0.042,
                    oppose: 0.32,
                })
            }
            _ => None,
        }
    }

    pub fn held_focus(self, fig: &Figure) -> Option<Vec3> {
        self.carry(
            &fig.sculpture.rest,
            fig.joints[rig::HEAD],
            fig.joints[rig::CHEST],
        )
        .map(|hold| {
            let focus = match self.act {
                // Frame the earpiece above the fingers, or the rim of the cup.
                Some(Call) => vec3(0.006, 0.055, 0.),
                Some(Drink) => vec3(0., 0.019, 0.),
                _ => Vec3::ZERO,
            };
            (hold.center + hold.turn * focus) * fig.scale
        })
    }
}

impl Model {
    pub(super) fn carry_item(
        &mut self,
        hold: Carry,
        pose: Pose,
        stance: &Stance,
        rest: &Rest,
        trim: Paint,
    ) {
        let first = self.parts.len();
        match pose.act {
            Some(Drink) => {
                self.tube([0., -0.004, 0.], [0.08, 0.089, 0.08], CHINA);
                self.ring([0.054, 0.0, 0.], [0.052, 0.009, 0.063], CHINA)
                    .pitch(QUARTER);
                self.ring([0., 0.044, 0.], [0.082, 0.009, 0.082], CHINA);
                self.tube([0., 0.041, 0.], [0.073, 0.003, 0.073], Paint(0x673423, 0));
                if pose.detail {
                    for y in [-0.034, -0.026] {
                        self.tube([0., y, 0.], [0.081, 0.004, 0.081], trim);
                    }
                    self.tube([0., -0.048, 0.], [0.069, 0.006, 0.069], CHINA);
                }
            }
            Some(Call) => {
                self.round([0., 0., 0.], [0.010, 0.142, 0.069], INK);
                self.round([0.004, 0., 0.], [0.004, 0.138, 0.066], trim);
                self.round([-0.005, 0., 0.], [0.002, 0.132, 0.064], Paint(0x203047, 4));
                if pose.detail {
                    self.round([0.006, 0.050, -0.015], [0.005, 0.029, 0.026], INK);
                    for y in [0.044, 0.056] {
                        self.tube(
                            [0.009, y, -0.015],
                            [0.010, 0.002, 0.010],
                            Paint(0x425167, 4),
                        )
                        .tilt(QUARTER);
                    }
                    self.round([0., 0.022, 0.034], [0.006, 0.023, 0.003], CHROME);
                }
            }
            _ => {
                for y in [-0.014, 0.014] {
                    self.round([0., y, 0.], [0.079, 0.012, 0.109], Paint(0xdd9e53, 0));
                }
                self.round([0., -0.005, 0.], [0.075, 0.007, 0.105], Paint(0xbb6243, 0));
                self.round([0., 0.001, 0.], [0.078, 0.005, 0.106], Paint(0xffcc54, 0))
                    .turn(0.11);
                self.round([0., 0.006, 0.], [0.079, 0.005, 0.107], LEAF)
                    .turn(-0.12);
                if pose.detail {
                    self.round([0., 0.020, 0.], [0.069, 0.002, 0.096], Paint(0xf7d494, 0));
                }
            }
        }
        let center = stance.grip_point(rest, 1, hold.grip) - hold.turn * hold.handle;
        for part in &mut self.parts[first..] {
            part.at = center + hold.turn * part.at;
            part.rot = hold.turn * part.rot;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pads_lie_outside_the_case_bread_and_cup() {
        let p = Profile::new(&mut Dice(14487), 31);
        let rest = figure::rest(&p);
        for act in [Snack, Call, Drink] {
            let pose = Pose {
                act: Some(act),
                beat: 1.4,
                ..Default::default()
            };
            let s = Stance::new(&p, &rest, pose);
            let c = pose
                .carry(&rest, s.joints[rig::HEAD], s.joints[rig::CHEST])
                .unwrap();
            let [root, mid, tip] = Rest::THUMB;
            let mut low = f32::INFINITY;
            for (i, (_, m, t)) in Rest::fingers().chain([(root, mid, tip)]).enumerate() {
                let bind = |v| rest.wrist[1] + rest.palm(1) * v;
                let joint = s.joints[rig::finger(1, i) + 1];
                let local = |v| c.turn.conjugate() * (joint.at(bind(v)) - c.center);
                let finger = local(t);
                let mut gap = f32::INFINITY;
                for k in 0..=6 {
                    let q = finger.lerp(local(m), k as f32 / 6.);
                    let outside = match act {
                        Snack => (q.abs() - vec3(0.0395, 0.02, 0.0545)).max_element(),
                        Call => (q.abs() - vec3(0.005, 0.071, 0.0345)).max_element(),
                        _ => q.x.hypot(q.z) - 0.04,
                    };
                    gap = gap.min(outside);
                }
                low = low.min(gap);
                eprintln!("{act:?} pad {i} at {finger:0.3} nearest {gap:0.4}");
            }
            assert!(low > 0.001, "{act:?} passes through fingers");
        }
    }
    #[test]
    fn objects_follow_the_hand_without_missing_the_mouth_or_ear() {
        let mut failures = Vec::new();
        for act in [Drink, Snack, Call] {
            let mut miss = 0f32;
            let mut strain = 0f32;
            let mut worst = (0, 0);
            for (seed, age) in [(1, 4), (3, 9), (8, 14), (14, 23), (48, 47), (59, 76)] {
                let mut p = Profile::new(&mut Dice(seed), age);
                p.look.breadth = if age % 2 == 1 { 95 } else { 5 };
                p.look.build = if age % 2 == 1 { 75 } else { 27 };
                let r = figure::rest(&p);
                for tick in 0..180 {
                    let pose = Pose {
                        act: Some(act),
                        beat: tick as f32 * 0.11,
                        manner: seed,
                        ..Pose::default()
                    };
                    let s = Stance::new(&p, &r, pose);
                    let grip = pose
                        .carry(&r, s.joints[rig::HEAD], s.joints[rig::CHEST])
                        .unwrap();
                    let held = s.grip_point(&r, 1, grip.grip);
                    let distance = held.distance(grip.center + grip.turn * grip.handle);
                    let palm = r.palm(1);
                    let hand = s.joints[rig::HAND + 1].turn * palm.y_axis;
                    let lower = s.joints[rig::FORE + 1].turn * palm.y_axis;
                    let angle = hand.angle_between(lower);
                    strain = strain.max(angle);
                    if distance > miss {
                        miss = distance;
                        worst = (age, tick);
                    }
                    assert!(distance.is_finite());
                }
            }
            eprintln!("{act:?} contact {miss:0.4} m at {worst:?}, wrist {strain:0.3}");
            if miss > 0.003 || strain > 1.23 {
                failures.push(act);
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }
}
