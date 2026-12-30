//! Food stays on the surface. Only the utensil and one bite move with
//! the hand. Service coordinates are relative to the resident, in metres.
use super::{rig::Rest, *};

impl Pose {
    pub(super) fn spoon_tip(self, at: Vec3, head: Joint, rest: &Rest, scale: Vec3) -> Vec3 {
        if self.act == Some(Act::Eat) {
            let lift = self.bite();
            let mouth = head.at(rest.head + vec3(0.002, -0.057, 0.127) * rest.head_scale) * scale;
            let bite = at + vec3(0.025, 0.043, -0.012);
            bite.lerp(mouth, lift) + Vec3::Y * (lift * (1. - lift) * 0.18)
        } else {
            let t = self.beat;
            at + vec3(
                0.071 * t.sin(),
                0.092 + 0.013 * (t * 2.).sin(),
                0.069 * t.cos(),
            )
        }
    }
}

impl Model {
    pub(super) fn service(&mut self, rest: &Rest, stance: &Stance, pose: Pose, scale: Vec3) {
        let Some(at) = pose.service else {
            return;
        };
        let t = pose.beat;
        let wrist = stance.grip_point(rest, 1, acting::SHAFT) * scale;
        let end = pose.spoon_tip(at, stance.joints[rig::HEAD], rest, scale);
        let spoon = if matches!(pose.act, Some(Act::Eat)) {
            self.supper(at);
            let lift = pose.bite();
            if lift > 0.06 && (t * 0.8).cos() >= 0. {
                self.orb(
                    (end + Vec3::Y * 0.007).to_array(),
                    [0.023, 0.016, 0.026],
                    Paint(0xda813b, 0),
                );
            }
            CHROME
        } else {
            self.stew(at, t);
            OAK
        };
        let tip = end;
        let dir = (tip - wrist).normalize_or(Vec3::Z);
        let wood = spoon.1 == OAK.1;
        self.rod(
            (wrist - dir * if wood { 0.081 } else { 0.046 }).to_array(),
            tip.to_array(),
            if wood { 0.011 } else { 0.006 },
            spoon,
        );
        self.orb(
            tip.to_array(),
            if wood {
                [0.04, 0.014, 0.043]
            } else {
                [0.023, 0.009, 0.032]
            },
            spoon,
        );
    }
    fn supper(&mut self, at: Vec3) {
        self.tube(
            (at + Vec3::Y * 0.006).to_array(),
            [0.241, 0.012, 0.241],
            CHINA,
        );
        self.ring(
            (at + Vec3::Y * 0.012).to_array(),
            [0.232, 0.009, 0.232],
            Paint(0x496584, 4),
        );
        self.orb(
            (at + vec3(0.022, 0.022, 0.)).to_array(),
            [0.147, 0.029, 0.143],
            Paint(0xcc853f, 0),
        );
        for j in 0..17 {
            let t = j as f32 * 2.4;
            let r = 0.016 * (j as f32).sqrt();
            let c = [0xeabe69, 0xce5420, 0xe2a03b, 0x7ba844][j % 4];
            self.round(
                (at + vec3(0.022 + r * t.sin(), 0.032, r * t.cos())).to_array(),
                [0.024, 0.018, 0.024],
                Paint(c, 0),
            )
            .turn(t);
        }
        for j in 0..6 {
            let p = at
                + vec3(
                    -0.064 + 0.024 * (j as f32 * 4.).cos(),
                    0.026,
                    0.02 * (j as f32 - 2.5),
                );
            self.orb(
                p.to_array(),
                [0.034, 0.028, 0.034],
                if j % 3 == 0 { Paint(0xbb482f, 0) } else { LEAF },
            );
        }
    }
    fn stew(&mut self, at: Vec3, t: f32) {
        let pan = Paint(0x334b54, 3);
        self.tube(
            (at + Vec3::Y * 0.056).to_array(),
            [0.271, 0.111, 0.271],
            pan,
        );
        self.ring(
            (at + Vec3::Y * 0.115).to_array(),
            [0.268, 0.011, 0.268],
            CHROME,
        );
        self.tube(
            (at + Vec3::Y * 0.113).to_array(),
            [0.252, 0.005, 0.252],
            Paint(0xad4d24, 0),
        );
        for s in [-1., 1.] {
            self.round(
                (at + vec3(s * 0.168, 0.083, 0.)).to_array(),
                [0.084, 0.028, 0.042],
                INK,
            );
            self.round(
                (at + vec3(s * 0.135, 0.083, 0.)).to_array(),
                [0.029, 0.042, 0.051],
                CHROME,
            );
        }
        for j in 0..25 {
            let r = 0.022 * (j as f32).sqrt();
            let a = t * 0.38 + j as f32 * 2.4;
            let p = at + vec3(r * a.sin(), 0.116 + 0.004 * (a * 7. + t).cos(), r * a.cos());
            self.round(
                p.to_array(),
                [0.031, 0.014, 0.022],
                Paint([0xe9b960, 0xc5672a, 0x64854a, 0x9b4126][j % 4], 0),
            )
            .turn(a);
        }
    }
}
