//! An open hardback. The wrist targets and both boards share the hinge.
//! Local Y is up the page, Z out through the back of the cover.
use super::{rig::side, *};

const EDGE: f32 = 0.144;
const PITCH: f32 = 0.63;
const OPEN: f32 = 0.22;

pub(super) fn leaf(i: usize) -> Quat {
    Quat::from_rotation_x(PITCH) * Quat::from_rotation_y(OPEN * side(i))
}
pub(super) fn wrist(i: usize) -> Vec3 {
    leaf(i) * vec3(side(i) * (EDGE + 0.041), -0.076, 0.025)
}
impl Pose {
    pub fn binding(self, chest: Joint) -> Vec3 {
        chest.at(vec3(0., 1.423 - 0.145 + 0.009 * self.beat.sin(), 0.308))
    }
}
impl Model {
    pub(super) fn volume(&mut self, pose: Pose, stance: &Stance) {
        let chest = stance.joints[rig::CHEST];
        let spine = pose.binding(chest);
        let leather = Paint(
            match pose.act {
                Some(Act::Homework) => 0x763624,
                Some(Act::Learn) => 0x274f7d,
                _ => 0x184949,
            },
            6,
        );
        let foil = Paint(0xe5b964, 3);
        let first = self.parts.len();
        let small = pose.detail;
        self.round([0., 0., -0.005], [0.023, 0.213, 0.023], leather);
        if small {
            for y in [-0.084, -0.078, 0.067, 0.073] {
                self.block([0., y, -0.005], [0.024, 0.002, 0.024], foil);
            }
            self.block([0., 0.017, 0.007], [0.011, 0.048, 0.0015], foil);
            self.block(
                [-0.055, -0.105, -0.013],
                [0.011, 0.037, 0.002],
                Paint(0xc3663e, 6),
            )
            .tilt(0.08);
        }
        self.transform(
            first,
            Vec3::ZERO,
            chest.turn * Quat::from_rotation_x(PITCH),
            spine,
        );
        for i in 0..2 {
            let s = side(i);
            let from = self.parts.len();
            let center = (EDGE + 0.005) * 0.5;
            self.round(
                [s * center, 0., -0.002],
                [EDGE - 0.005, 0.212, 0.004],
                leather,
            );
            self.round(
                [s * center, 0., -0.009],
                [EDGE - 0.014, 0.202, 0.010],
                WHITE,
            );
            if small {
                // Stamped frame and a small winter sun over two hills.
                for y in [-0.094, 0.094] {
                    self.block([s * center, y, 0.0005], [0.118, 0.0016, 0.001], foil);
                }
                for x in [center - 0.059, center + 0.059] {
                    self.block([s * x, 0., 0.0005], [0.0016, 0.189, 0.001], foil);
                }
                if i == 1 {
                    self.orb([center, 0.017, 0.0008], [0.052, 0.052, 0.0016], foil);
                    for (x, y, a, c) in [
                        (0.096, -0.009, -0.75, 0x9ab79a),
                        (0.053, -0.013, 0.68, 0x599488),
                    ] {
                        self.round([x, y, 0.0017], [0.043, 0.043, 0.0019], Paint(c, 0))
                            .tilt(a);
                    }
                    self.block([center, -0.024, 0.0032], [0.099, 0.034, 0.0009], leather);
                    for (y, w) in [
                        (0.065, 0.082),
                        (0.055, 0.06),
                        (-0.061, 0.071),
                        (-0.069, 0.048),
                    ] {
                        self.block([center, y, 0.0005], [w, 0.003, 0.001], foil);
                    }
                } else {
                    for (y, w) in [
                        (0.043, 0.078),
                        (0.032, 0.064),
                        (0.021, 0.07),
                        (0.01, 0.032),
                        (-0.067, 0.042),
                    ] {
                        self.block([-center, y, 0.0005], [w, 0.002, 0.001], foil);
                    }
                }
                for n in 0..16 {
                    let width = [0.106, 0.1, 0.103, 0.109, 0.062][n % 5];
                    self.block(
                        [s * (0.129 - 0.5 * width), 0.08 - 0.01 * n as f32, -0.0144],
                        [width, 0.0024, 0.0009],
                        Paint(0x777470, 0),
                    );
                }
            }
            self.transform(from, Vec3::ZERO, chest.turn * leaf(i), spine);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_fingers_on_the_cover_thumb_on_the_page() {
        let mut high = 0f32;
        let mut low = 1f32;
        let mut bad = Vec3::ZERO;
        for age in [6, 15, 26, 73] {
            let bio = Profile::new(&mut Dice(22284), age);
            let r = figure::rest(&bio);
            for beat in [0., 1., 3., 4.7, 5.9] {
                let p = Pose {
                    act: Some(Act::Read),
                    support: Support::Chair,
                    beat,
                    ..Pose::default()
                };
                let s = Stance::new(&bio, &r, p);
                let chest = s.joints[rig::CHEST];
                for i in 0..2 {
                    let page = chest.turn * leaf(i);
                    let local = |q: Vec3, n: usize| {
                        let at = r.wrist[i] + r.palm(i) * q;
                        let pt = s.joints[rig::finger(i, n) + 1].at(at);
                        page.conjugate() * (pt - p.binding(chest))
                    };
                    for (n, (_, _, tip)) in rig::Rest::fingers().enumerate() {
                        let q = local(tip, n);
                        if q.z < low {
                            low = q.z;
                            bad = q
                        }
                        assert!(
                            q.x.abs() < EDGE && q.y.abs() < 0.11,
                            "Missed the binding {n}: {q}"
                        );
                    }
                    let q = local(rig::Rest::THUMB[2], 4);
                    assert!(q.x.abs() < EDGE, "Missed the page: {q}");
                    high = high.min(q.z);
                    assert!(q.z < -0.014, "Thumb inside paper: {q}");
                }
            }
        }
        eprintln!("Finger gap {low:0.4} at {bad} and thumb {high:0.4}");
        assert!(low > 0.005);
    }
}
