//! Both arms aim at the same piece of work. Surface heights are in metres.
//! A bench stays put even when a tall resident bends to reach it.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::life) enum Project {
    Carpentry,
    Sewing,
    Repair,
}

impl Pose {
    pub(in crate::life) fn project(self) -> Option<Project> {
        if self.walk > 0. {
            return None;
        }
        match (self.act?, self.item?) {
            (Act::Craft, Form::Workbench) => Some(Project::Carpentry),
            (Act::Craft, Form::Machine) => Some(Project::Sewing),
            (Act::Fix | Act::Upgrade, _) => Some(Project::Repair),
            _ => None,
        }
    }
}

pub(super) struct Stroke {
    pub grips: [Vec3; 2],
    pub turn: Quat,
    tip: Vec3,
}

impl Project {
    pub const SEAT_HEIGHT: f32 = 0.457;
    /// Where the bench and needle stand relative to the furniture origin,
    /// before resizing the lot. Service parts are held free of the appliance.
    pub fn station(self) -> Option<Vec3> {
        match self {
            Self::Carpentry => Some(vec3(-0.08, 0.8675, 0.303)),
            Self::Sewing => Some(vec3(-0.15, 0.800, -0.02)),
            Self::Repair => None,
        }
    }

    pub fn focus(self, k: f32) -> Vec3 {
        match self {
            Self::Carpentry => vec3(0.019, 1.011, 0.436 * k + 0.102),
            Self::Sewing => vec3(0.036, 0.800 - Self::SEAT_HEIGHT, 0.41 * k + 0.092),
            Self::Repair => vec3(-0.071, 1.046, 0.385) * k,
        }
    }

    /// Frame the joint, seam or removed part instead of the empty box interior.
    pub fn detail(self, k: f32) -> Vec3 {
        self.focus(k)
            + match self {
                Self::Carpentry => vec3(0.139, -0.045, -0.043),
                Self::Sewing => vec3(0., 0.005, -0.082),
                Self::Repair => vec3(0.024, 0.008, 0.),
            }
    }

    pub(super) fn stroke(self, t: f32, k: f32) -> Stroke {
        let center = self.focus(k);
        match self {
            Self::Carpentry => {
                // Two taps and a longer pause to check the joint. Rotation about
                // the elbow gives the hammer a small arc into the head of the tack.
                let wave = t * 1.54;
                let lift = ((0.49 - 0.55 * wave.cos()).max(0.)
                    * (0.72 + 0.28 * (wave * 0.5).sin()))
                .powf(0.78);
                let turn = Quat::from_rotation_x(-0.79 * lift);
                let tip = center + vec3(0.125, 0.002, -0.046) + vec3(0.006, 0.229, -0.073) * lift;
                let tool = tip + turn * vec3(0., 0.063, -0.209);
                let brace = center + vec3(-0.124, 0.036, -0.019);
                Stroke {
                    turn,
                    tip,
                    grips: [brace, tool],
                }
            }
            Self::Sewing => {
                let feed = t * 0.59;
                let grip = |sign: f32| {
                    center
                        + vec3(
                            sign * (0.118 + 0.009 * feed.sin()),
                            0.036 + 0.008 * (feed + sign).sin(),
                            -0.101 + 0.05 * (feed + sign * 0.4).cos(),
                        )
                };
                Stroke {
                    turn: Quat::IDENTITY,
                    tip: center,
                    grips: [grip(-1.), grip(1.)],
                }
            }
            Self::Repair => {
                let q = 0.72 * (t * 1.47).sin();
                let turn = Quat::from_rotation_arc(Vec3::Y, vec3(0.66, 0.74, -0.158).normalize())
                    * Quat::from_rotation_y(q);
                let tip = center + vec3(0.054, 0.049, -0.006);
                let tool = tip + turn * Vec3::Y * (0.17 + 0.012 * q);
                Stroke {
                    turn,
                    tip,
                    grips: [center + vec3(-0.056, -0.034, -0.011), tool],
                }
            }
        }
    }
}

impl Model {
    pub(super) fn workshop(&mut self, rest: &rig::Rest, stance: &Stance, pose: Pose, scale: Vec3) {
        let Some(project) = pose.project() else {
            return;
        };
        let now = pose.beat;
        let k = scale.y;
        let at = project.focus(k);
        let stroke = project.stroke(now, k);
        let hand = |i| stance.grip_point(rest, i, acting::SHAFT) * scale;
        match project {
            Project::Carpentry => {
                self.planter_box(at);
                let grip = hand(1);
                let center = stroke.tip + stroke.turn * Vec3::Y * 0.063;
                let axis = (grip - center).normalize_or(-Vec3::Z);
                self.span(
                    Solid::Bevel,
                    center - axis * 0.022,
                    grip + axis * 0.072,
                    0.026,
                    0.034,
                    OAK.shade(1.34),
                );
                self.span(
                    Solid::Drum,
                    grip + axis * 0.027,
                    grip + axis * 0.073,
                    0.033,
                    0.033,
                    OAK,
                );
                // Forged claw, cheek, neck and polished striking face.
                let start = self.parts.len();
                self.round([0., 0.062, 0.], [0.038, 0.047, 0.077], INK);
                self.tube([0., 0.034, 0.], [0.028, 0.04, 0.029], INK);
                self.tube([0., 0.013, 0.], [0.044, 0.021, 0.044], CHROME.shade(0.69));
                self.tube([0., 0.002, 0.], [0.042, 0.004, 0.042], CHROME);
                for sign in [-1., 1.] {
                    self.beam(
                        [0.009 * sign, 0.077, 0.],
                        [0.011 * sign, 0.112, -0.018],
                        0.017,
                        INK,
                    );
                    self.beam(
                        [0.011 * sign, 0.112, -0.018],
                        [0.012 * sign, 0.127, -0.048],
                        0.014,
                        INK,
                    );
                }
                self.transform(start, Vec3::ZERO, stroke.turn, stroke.tip);
            }
            Project::Sewing => {
                // Fabric travels under the presser foot. Keep the darker
                // folded hem and top-stitch on the same moving piece.
                let feed = (now * 0.59).cos();
                let mid = at + vec3(-0.012, 0.003, -0.071 + 0.031 * feed);
                let cloth = Paint(0x27636a, 6);
                self.part(Solid::Bevel, mid, [0.352, 0.005, 0.221], cloth);
                for x in [-0.16, 0.162] {
                    self.part(
                        Solid::Bevel,
                        mid + vec3(x, 0.003, 0.),
                        [0.016, 0.005, 0.221],
                        cloth.shade(0.78),
                    );
                }
                for i in 0..10 {
                    let z =
                        at.z + 0.003 + (i as f32 + (0.031 * feed / 0.012).rem_euclid(1.)) * 0.012;
                    if z < mid.z + 0.105 {
                        self.part(
                            Solid::Box,
                            vec3(at.x, mid.y + 0.003, z),
                            [0.003, 0.002, 0.008],
                            WHITE,
                        );
                    }
                }
            }
            Project::Repair => {
                // The small removable drive is braced in one hand. Turn the
                // slotted tip, rubber grip and the wrist about the screw.
                let base = hand(0) + at - stroke.grips[0];
                let finish = if pose.item.is_some_and(Form::plumbed) {
                    BRASS
                } else {
                    INK
                };
                self.part(Solid::Bevel, base, [0.151, 0.063, 0.083], finish);
                self.part(
                    Solid::Bevel,
                    base + Vec3::Y * 0.031,
                    [0.159, 0.014, 0.09],
                    CHROME.shade(0.87),
                );
                for i in -2..=2 {
                    let x = i as f32 * 0.016;
                    self.part(
                        Solid::Box,
                        base + vec3(x, 0., -0.042),
                        [0.007, 0.034, 0.003],
                        BLACK,
                    );
                }
                let tip = base + stroke.tip - at;
                self.part(
                    Solid::Drum,
                    tip - Vec3::Y * 0.006,
                    [0.024, 0.012, 0.024],
                    BRASS,
                );
                self.part(
                    Solid::Drum,
                    base + vec3(-0.052, 0.051, 0.),
                    [0.047, 0.036, 0.047],
                    finish,
                );
                let grip = hand(1);
                let axis = (grip - tip).normalize_or(Vec3::Y);
                let handle = tip + axis * 0.10;
                self.span(Solid::Drum, tip, handle, 0.011, 0.011, CHROME);
                self.span(
                    Solid::Drum,
                    handle,
                    grip + axis * 0.066,
                    0.035,
                    0.035,
                    Paint(0xcb3a24, 4),
                );
                self.span(
                    Solid::Drum,
                    handle,
                    handle + axis * 0.014,
                    0.043,
                    0.043,
                    INK,
                );
                self.span(
                    Solid::Drum,
                    grip + axis * 0.057,
                    grip + axis * 0.069,
                    0.038,
                    0.038,
                    INK,
                );
                for i in 0..5 {
                    let d =
                        stroke.turn * Quat::from_rotation_y(i as f32 * TAU / 5.) * Vec3::X * 0.016;
                    self.span(
                        Solid::Drum,
                        handle + d + axis * 0.024,
                        grip + d + axis * 0.045,
                        0.007,
                        0.007,
                        INK,
                    );
                }
            }
        }
    }

    /// An open cedar planter with a floor, two courses and brass tacks.
    fn planter_box(&mut self, at: Vec3) {
        let start = self.parts.len();
        self.round([0., -0.135, 0.], [0.342, 0.018, 0.165], OAK);
        for s in [-1., 1.] {
            for layer in 0..2 {
                let y = -0.095 + layer as f32 * 0.063;
                let c = OAK.shade(1.21 - layer as f32 * 0.13);
                self.round([0., y, s * 0.0745], [0.342, 0.062, 0.016], c);
                self.round([s * 0.162, y, 0.], [0.017, 0.062, 0.133], c.shade(0.9));
                for x in [-0.154, 0.154] {
                    self.orb([x, y, s * 0.083], [0.008, 0.008, 0.004], BRASS);
                }
            }
            self.round(
                [s * 0.136, -0.063, 0.],
                [0.036, 0.126, 0.135],
                WALNUT.shade(1.13),
            );
        }
        self.tube([0.125, 0.0005, -0.046], [0.011, 0.003, 0.011], BRASS);
        self.transform(start, Vec3::ZERO, Quat::IDENTITY, at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_hands_stay_on_the_work_through_taps_feed_and_turns() {
        let mut failures = vec![];
        for (act, item) in [
            (Act::Craft, Form::Machine),
            (Act::Craft, Form::Workbench),
            (Act::Fix, Form::Fridge),
            (Act::Upgrade, Form::Washer),
        ] {
            let mut maximum = [0f32; 2];
            let mut bend = [0f32; 2];
            let mut worst = [(0, 0, 0); 2];
            for (seed, age, height, build) in [
                (4, 13, 0, 1),
                (12, 15, 47, 51),
                (19, 17, 95, 100),
                (23, 25, 0, 89),
                (30, 42, 100, 0),
                (15, 39, 98, 99),
                (14, 71, 11, 96),
            ] {
                let mut bio = Profile::new(&mut Dice(seed), age);
                bio.look.height = height;
                bio.look.build = build;
                let scale = body_scale(&bio);
                let rest = figure::rest(&bio);
                let mut height_range = [f32::MAX, 0f32];
                for j in 0..128 {
                    let pose = Pose {
                        support: if item == Form::Machine {
                            Support::Chair
                        } else {
                            Support::Feet
                        },
                        item: Some(item),
                        act: Some(act),
                        beat: j as f32 * 0.091,
                        ..Pose::default()
                    };
                    let project = pose.project().unwrap();
                    let stroke = project.stroke(pose.beat, scale.y);
                    let frame = Stance::new(&bio, &rest, pose);
                    if project == Project::Carpentry {
                        let height = stroke.tip.y - project.focus(scale.y).y;
                        height_range[0] = height.min(height_range[0]);
                        height_range[1] = height.max(height_range[1]);
                    }
                    for i in 0..2 {
                        let delta =
                            frame.grip_point(&rest, i, acting::SHAFT) * scale - stroke.grips[i];
                        let axis = rest.palm(i).y_axis;
                        let angle = (frame.joints[rig::HAND + i].turn * axis)
                            .angle_between(frame.joints[rig::FORE + i].turn * axis);
                        assert!(angle.is_finite() && delta.is_finite());
                        bend[i] = bend[i].max(angle);
                        if delta.length() > maximum[i] {
                            maximum[i] = delta.length();
                            worst[i] = (age, height, j);
                        }
                    }
                }
                if item == Form::Workbench {
                    assert!((height_range[0] - 0.002).abs() < 0.0001 && height_range[1] > 0.2);
                }
            }
            eprintln!("{item:?}: error {maximum:0.5?} at {worst:?}, wrist bend {bend:0.4?}");
            if maximum.iter().any(|m| *m > 0.003) || bend.iter().any(|&a| a > 1.23) {
                failures.push(item);
            }
        }
        assert!(
            failures.is_empty(),
            "Workshop contact or wrist angle failed for {failures:?}"
        );
    }
}
