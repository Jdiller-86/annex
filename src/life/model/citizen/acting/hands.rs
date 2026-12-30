//! The same rest-space pads drive the skin and the objects in the hand.
//! Wrist targets are in chest space, bends in the mirrored hand frame.
//! The last two finger joints curl together, as they do on a power grip.
use super::*;
use glam::Mat3;

#[derive(Clone, Copy)]
pub(super) struct Hand {
    frame: Quat,
    aim: f32,
    // From an open palm (0) to a closed fist (1).
    curl: [f32; 4],
    oppose: f32,
    spread: f32,
    pub(super) waist: f32,
}
impl Hand {
    pub(super) fn relaxed() -> Self {
        Self {
            frame: Quat::IDENTITY,
            aim: 0.,
            curl: [0.16, 0.19, 0.21, 0.26],
            oppose: 0.,
            spread: 0.,
            waist: 0.,
        }
    }
    pub(super) fn close(self, bend: f32, thumb: f32) -> Self {
        Self {
            curl: [bend; 4],
            oppose: thumb,
            ..self
        }
    }
    /// Use a right-handed frame for interpolation on either side.
    pub(super) fn point(mut self, along: Vec3, thumb: Vec3) -> Self {
        let y = along.normalize();
        let x = y.cross(thumb).normalize();
        self.frame = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        self.aim = 1.;
        self
    }
    pub(super) fn mix(self, b: Self, u: f32) -> Self {
        let lerp = |a: f32, b: f32| a + (b - a) * u;
        let aim = lerp(self.aim, b.aim);
        let frame = self
            .frame
            .slerp(b.frame, (u * b.aim / aim.max(1e-7)).clamp(0., 1.));
        Self {
            frame,
            aim,
            curl: std::array::from_fn(|n| lerp(self.curl[n], b.curl[n])),
            oppose: lerp(self.oppose, b.oppose),
            spread: lerp(self.spread, b.spread),
            waist: lerp(self.waist, b.waist),
        }
    }
    pub(super) fn wave(self, i: usize, along: Vec3) -> Self {
        // Thumb faces outwards with the palm up.
        let mut open = self
            .point(along, vec3(side(i), 0.28, 0.06))
            .close(0.08, 0.12);
        open.spread = 0.94;
        open
    }
    pub(super) fn hip(self, i: usize) -> Self {
        let mut palm = self.point(
            vec3(-0.29 * side(i), -0.61, 0.74),
            vec3(-0.16 * side(i), 0.77, 0.64),
        );
        palm.curl = [0.11, 0.13, 0.15, 0.19];
        palm.spread = 0.62;
        palm.waist = 1.;
        palm
    }
    pub(super) fn book(self, i: usize) -> Self {
        let s = side(i);
        // Fingers under the back cover, thumb on the open page.
        let frame = book::leaf(i);
        let mut hand = self.point(
            frame * vec3(-s * 0.84, 0.54, 0.),
            frame * vec3(s * 0.54, 0.84, 0.),
        );
        hand.curl = [0.075, 0.046, 0.052, 0.095];
        hand.oppose = 0.98;
        hand.spread = 0.49;
        hand
    }
    pub(super) fn point_index(&mut self) {
        self.curl = [0.01, 0.78, 0.80, 0.82];
        self.oppose = 0.54;
    }
    fn axes(self, i: usize) -> Mat3 {
        let mut frame = Mat3::from_quat(self.frame);
        frame.x_axis *= -side(i);
        frame
    }
    pub(super) fn apply(self, rest: &Rest, i: usize, chest: Quat, bones: &mut [Joint; BONES]) {
        let base = rest.palm(i);
        let wrist = rest.wrist[i];
        let mut hand = bones[rig::HAND + i];
        if self.aim > 0. {
            let target = chest * Quat::from_mat3(&(self.axes(i) * base.transpose()));
            let turn = hand.turn.slerp(target, self.aim);
            hand = Joint::about(wrist, turn, hand.at(wrist));
            bones[rig::HAND + i] = hand;
        }
        let hinge = |p: Vec3, r: Quat, parent: Joint| {
            let pivot = wrist + base * p;
            let turn =
                parent.turn * Quat::from_mat3(&(base * Mat3::from_quat(r) * base.transpose()));
            Joint::about(pivot, turn, parent.at(pivot))
        };
        for (n, (root, mid, tip)) in Rest::fingers().enumerate() {
            let v = rig::finger(i, n);
            let bend = self.curl[n];
            let outward = self.spread * [0.129, 0.034, -0.045, -0.157][n];
            let angle = |p: Vec3| (-p.x).atan2(p.y);
            let at = angle(mid - root);
            let start = 0.038 + 1.39 * bend - at;
            let end = 0.026 + 1.64 * bend + at - angle(tip - mid);
            bones[v] = hinge(
                root,
                Quat::from_rotation_x(outward) * Quat::from_rotation_z(start),
                hand,
            );
            bones[v + 1] = hinge(mid, Quat::from_rotation_z(end), bones[v]);
        }
        // Swing the thumb out of the plane of the palm, then bend the
        // second joint across the shaft. Never scale the bones to a prop.
        let v = rig::finger(i, 4);
        let [root, mid, tip] = Rest::THUMB;
        let turn = Quat::from_rotation_arc(
            (mid - root).normalize(),
            vec3(-0.031, 0.026, 0.017).normalize(),
        );
        let bend = Quat::from_rotation_arc(
            (tip - mid).normalize(),
            turn.conjugate() * vec3(-0.012, 0.026, -0.016).normalize(),
        );
        let close = |q: Quat| Quat::IDENTITY.slerp(q, self.oppose);
        bones[v] = hinge(root, close(turn), hand);
        bones[v + 1] = hinge(mid, close(bend), bones[v]);
    }
}

impl Stance {
    /// Bring the four pads up to the cloth. Calculated when the meshes
    /// are cut, once for both sides and both levels of detail.
    pub fn fit(mut rest: Rest, shirt: impl Fn(Vec3) -> f32) -> Rest {
        let mut j = [Joint::default(); BONES];
        Hand::relaxed()
            .hip(1)
            .apply(&rest, 1, Quat::IDENTITY, &mut j);
        let finger = |n: usize, v: Vec3, k: usize| {
            j[rig::finger(1, n) + k].at(rest.wrist[1] + rest.palm(1) * v) - rest.wrist[1]
        };
        let pads: Vec<_> = Rest::fingers()
            .chain(Some((Rest::THUMB[0], Rest::THUMB[1], Rest::THUMB[2])))
            .enumerate()
            .flat_map(|(n, (a, b, c))| [finger(n, a, 0), finger(n, b, 0), finger(n, c, 1)])
            .collect();
        for _ in 0..6 {
            let wrist = rest.waist + vec3(rest.waist_reach, 0., 0.007);
            let gap = pads
                .iter()
                .map(|p| shirt(wrist + *p))
                .fold(f32::MAX, f32::min);
            rest.waist_reach += (0.011 - gap).clamp(-0.018, 0.018);
        }
        rest
    }
    /// A local point on the hand, in the same units as the sculpture.
    pub(in super::super) fn grip_point(&self, rest: &Rest, i: usize, offset: Vec3) -> Vec3 {
        self.joints[rig::HAND + i].at(rest.wrist[i] + rest.palm(i) * offset)
    }
}

// The small hollow between the last knuckles and the thumb pad.
pub(in super::super) const SHAFT: Vec3 = vec3(-0.024, 0.073, 0.0);

impl Plan {
    /// Roll the palm about a fixed grip if a tool would pull the wrist
    /// through too large an angle. Solve in shoulder space just as the
    /// final arm pass does, including the adjusted elbow on a wide build.
    fn on_tool(
        &mut self,
        bio: &Profile,
        rest: &Rest,
        i: usize,
        mut hand: Hand,
        grip: Vec3,
        u: f32,
    ) {
        let shoulder = rest.shoulder[i] - vec3(0., 1.423, 0.);
        let relaxed = self.hands[i];
        for _ in 0..5 {
            self.hands[i] = relaxed.lerp(grip - hand.axes(i) * SHAFT, u);
            let (wrist, hint) = clearance::arm(bio, rest, self, i);
            let (elbow, end) = solve(shoulder, wrist, hint, UPPER_ARM, LOWER_ARM);
            let arm = (end - elbow).normalize();
            let palm = hand.frame * Vec3::Y;
            let bend = arm.angle_between(palm);
            if bend <= 1.115 {
                break;
            }
            let turn = Quat::from_rotation_arc(palm, arm);
            hand.frame = Quat::IDENTITY.slerp(turn, 1. - 1.04 / bend) * hand.frame;
        }
        self.hands[i] = relaxed.lerp(grip - hand.axes(i) * SHAFT, u);
        self.fingers[i] = self.fingers[i].mix(hand, u);
    }

    pub(super) fn hold(&mut self, bio: &Profile, rest: &Rest, head: Joint, torso: Joint) {
        let Some((pose, u)) = self.contact else {
            return;
        };
        let chest = torso.turn;
        let base = torso.at(vec3(0., 1.423, 0.));
        if let Some(music) = strings::Performance::play(pose, rest, head, torso, body_scale(bio)) {
            for (i, c) in music.hands.into_iter().enumerate() {
                let u = pose
                    .instrument
                    .unwrap()
                    .reach(i, pose.item == Some(Form::Violin));
                let mut hand = Hand::relaxed()
                    .point(chest.conjugate() * c.along, chest.conjugate() * c.thumb)
                    .close(c.bend, 0.90);
                for (v, change) in hand.curl.iter_mut().zip(c.digit) {
                    *v += change;
                }
                let grip = chest.conjugate() * (c.at - base);
                self.on_tool(bio, rest, i, hand, grip, u);
            }
            return;
        }
        if let Some(pair) = pose.pair {
            let weight = u * pair.touching();
            for (i, target) in pair.grips().into_iter().enumerate() {
                let s = side(i);
                let (along, thumb, bend, oppose) = match pair.action {
                    Hug if pair.shoulders() => (vec3(-0.81 * s, -0.46, -0.29), Vec3::Y, 0.14, 0.24),
                    Hug => (vec3(-0.96 * s, 0.16, -0.34), Vec3::Y, 0.14, 0.29),
                    Gift if !pair.initiating => (vec3(-s * 0.043, 0., 1.), Vec3::Y, 0.125, 0.56),
                    _ => (vec3(-s * 0.242, 0.036, 1.), s * Vec3::X, 0.121, 0.45),
                };
                let hand = Hand::relaxed()
                    .point(chest.conjugate() * along, chest.conjugate() * thumb)
                    .close(bend, oppose);
                let grip = chest.conjugate() * (target / body_scale(bio) - base);
                self.on_tool(bio, rest, i, hand, grip, weight);
            }
            return;
        }
        if let Some(project) = pose.project() {
            let scale = body_scale(bio);
            let stroke = project.stroke(pose.beat, scale.y);
            for i in 0..2 {
                let s = side(i);
                let (along, thumb, curl, oppose) = match (project, i) {
                    (Project::Carpentry, 1) => {
                        (vec3(-0.2, -1., 0.08), stroke.turn * Vec3::Z, 0.83, 0.96)
                    }
                    (Project::Repair, 0) => (vec3(0.28, 0.09, 1.), Vec3::NEG_X, 0.41, 0.76),
                    (Project::Repair, _) => (
                        stroke.turn * vec3(-0.68, 0.0, 0.77),
                        stroke.turn * Vec3::Y,
                        0.79,
                        0.93,
                    ),
                    (Project::Carpentry, _) => {
                        (vec3(0.16, -0.25, 0.93), vec3(1., 0.04, -0.1), 0.32, 0.52)
                    }
                    _ => (
                        vec3(-0.17 * s, -0.06, 0.95),
                        vec3(-s, 0.09, -0.18),
                        0.085,
                        0.21,
                    ),
                };
                let hand = Hand::relaxed()
                    .point(chest.conjugate() * along, chest.conjugate() * thumb)
                    .close(curl, oppose);
                let grip = chest.conjugate() * (stroke.grips[i] / scale - base);
                self.on_tool(bio, rest, i, hand, grip, u);
            }
            return;
        }
        if let Some(canvas) = pose.canvas {
            let scale = body_scale(bio);
            let stroke = canvas.stroke(pose.beat, scale);
            let grip = |i: usize| chest.conjugate() * (stroke.grips[i] / scale - base);
            if canvas.table {
                let hand = Hand::relaxed()
                    .point(
                        chest.conjugate() * vec3(0.18, -0.06, 0.99),
                        chest.conjugate() * vec3(0.94, 0.09, -0.14),
                    )
                    .close(0.087, 0.21);
                self.on_tool(bio, rest, 0, hand, grip(0), u);
            } else {
                let hand = Hand::relaxed()
                    .point(vec3(0.55, 0.047, 0.76), vec3(0.69, 0.34, -0.4))
                    .close(0.48, 0.94);
                self.on_tool(bio, rest, 0, hand, grip(0), u);
            }
            let mut brush = Hand::relaxed()
                .point(vec3(-0.32, 0.19, 0.87), vec3(-0.69, 0.64, -0.18))
                .close(0.63, 0.94);
            brush.curl[0] = 0.49;
            self.on_tool(bio, rest, 1, brush, grip(1), u);
            return;
        }
        if let Some(c) = pose.carry(rest, head, torso) {
            let rot = chest.conjugate() * c.turn;
            let hand = Hand::relaxed()
                .point(rot * c.along, rot * c.thumb)
                .close(c.curl, c.oppose);
            let target =
                chest.conjugate() * (c.center - base) + rot * c.handle - hand.axes(1) * c.grip;
            self.hands[1] = self.hands[1].lerp(target, u);
            self.fingers[1] = self.fingers[1].mix(hand, u);
            return;
        }
        let Some(at) = pose.service else { return };
        let k = stature(bio);
        let scale = vec3(0.21 + k * 0.79, k, 0.21 + k * 0.79);
        let tip = pose.spoon_tip(at, head, rest, scale) / scale;
        let lift = pose.bite();
        let (point, thumb, length) = if pose.act == Some(Eat) {
            // The thumb leads at the mouth. Keep knuckles beside the face.
            (
                vec3(-0.26, -0.04, 0.94).lerp(vec3(-0.37, 0.79, 0.66), lift),
                vec3(-0.78, -0.61, -0.22).lerp(vec3(-0.72, 0.38, -0.61), lift),
                0.112,
            )
        } else {
            // Overhand grip, stirring from above the stove.
            (vec3(-0.73, -0.06, 0.68), vec3(0.23, 0.89, -0.43), -0.173)
        };
        let axis = thumb.normalize();
        let y = (point - axis * point.dot(axis)).normalize();
        let hand = Hand::relaxed()
            .point(chest.conjugate() * y, chest.conjugate() * axis)
            .close(0.90, 0.89);
        let target = chest.conjugate() * (tip - base) - hand.axes(1) * (SHAFT + Vec3::Z * length);
        self.hands[1] = self.hands[1].lerp(target, u);
        self.fingers[1] = self.fingers[1].mix(hand, u);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fist_closes_around_the_handle_and_a_point_only_extends_the_index() {
        let r = Rest::new(1., 1., 1.);
        let mut j = [Joint::default(); BONES];
        for i in 0..2 {
            let palm = r.palm(i);
            for pointing in [false, true] {
                let mut hand = Hand::relaxed().close(0.9, 0.89);
                if pointing {
                    hand.point_index();
                }
                hand.apply(&r, i, Quat::IDENTITY, &mut j);
                for (n, (base, mid, tip)) in Rest::fingers().enumerate() {
                    let index = rig::finger(i, n);
                    let bind = |pt: Vec3| r.wrist[i] + palm * pt;
                    let p = j[index + 1].at(bind(tip));
                    let local = palm.transpose() * (p - r.wrist[i]);
                    assert!(j[index].at(bind(base)).distance(bind(base)) < 0.0001);
                    assert!(j[index + 1].at(bind(mid)).distance(j[index].at(bind(mid))) < 0.0001);
                    assert!(
                        (j[index].at(bind(mid)).distance(p) - tip.distance(mid)).abs() < 0.0001
                    );
                    let skin = rig::grip(&r, bind(tip), rig::Follows::Hand(i), 0.);
                    assert!(
                        Joint::blend(&j, skin.bones, skin.weights)
                            .at(bind(tip))
                            .distance(p)
                            < 0.001
                    );
                    if pointing && n == 0 {
                        assert!(local.y > 0.135 && local.x.abs() < 0.013);
                    } else {
                        assert!(
                            local.x < SHAFT.x + 0.003 && local.y < SHAFT.y + 0.012,
                            "{i} {n} {local}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn food_reaches_the_mouth_from_a_real_grip() {
        for (act, at, support, target) in [
            (Eat, vec3(0., 0.30, 0.46), Support::Chair, 0.112),
            (Meal, vec3(0., 0.976, 0.54), Support::Feet, 0.173),
        ] {
            let mut worst = 0f32;
            let mut angle = 0f32;
            let mut wrist_bend = 0f32;
            let mut bad = (0, 0);
            for h in [5, 50, 95] {
                let mut bio = Profile::new(&mut Dice(34632), 29);
                bio.look.height = h;
                let k = stature(&bio);
                let scale = vec3(0.21 + k * 0.79, k, 0.21 + k * 0.79);
                let r = figure::rest(&bio);
                for t in 0..180 {
                    let pose = Pose {
                        act: Some(act),
                        beat: t as f32 * 0.058,
                        service: Some(at),
                        support,
                        ..Pose::default()
                    };
                    let s = Stance::new(&bio, &r, pose);
                    let grip = s.grip_point(&r, 1, SHAFT);
                    let tip = pose.spoon_tip(at, s.joints[rig::HEAD], &r, scale) / scale;
                    let axes = r.palm(1);
                    let hand = s.joints[rig::HAND + 1].turn;
                    let fore = s.joints[rig::FORE + 1].turn;
                    let axis = hand * axes.z_axis * if act == Eat { 1. } else { -1. };
                    let off = (tip.distance(grip) - target).abs();
                    if off > worst {
                        worst = off;
                        bad = (h, t);
                    }
                    angle = angle.max(axis.angle_between(tip - grip));
                    wrist_bend =
                        wrist_bend.max((fore * axes.y_axis).angle_between(hand * axes.y_axis));
                }
            }
            eprintln!(
                "Handle {act:?} extra length {worst:0.4} at {bad:?} angle {angle:0.4} wrist bend {wrist_bend:0.4}"
            );
            assert!(worst < 0.03 && angle < 0.29 && wrist_bend < 1.5);
        }
    }
}
