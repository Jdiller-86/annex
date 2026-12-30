//! Small things people wear and hold, joined to the bones they follow.
use super::*;
use rig::Rest;

impl Model {
    fn fix(&mut self, from: usize, joint: &Joint) {
        for p in &mut self.parts[from..] {
            p.at = joint.at(p.at);
            p.rot = joint.turn * p.rot;
        }
    }
    /// Jewellery, measured in the resting pose.
    pub(super) fn worn(&mut self, look: &Outfit, rest: &Rest, stance: &Stance, pose: Pose) {
        let hs = rest.head_scale;
        let from = self.parts.len();
        if look.earrings && pose.detail {
            for s in [-1., 1.] {
                // Through the lobe, which the top of the hoop has to reach.
                self.ring(
                    [
                        s * rest.piercing.x,
                        rest.piercing.y - 0.0086,
                        rest.piercing.z,
                    ],
                    [0.017, 0.0022, 0.019],
                    BRASS,
                )
                .pitch(QUARTER)
                .turn(QUARTER);
            }
        }
        for p in &mut self.parts[from..] {
            p.at = rest.head + p.at * hs;
            p.size *= hs;
        }
        self.fix(from, &stance.joints[rig::HEAD]);
        let from = self.parts.len();
        if look.necklace
            && pose.detail
            && matches!(look.top, Shirt::Tee | Shirt::Dress | Shirt::Stripe)
        {
            for s in [-1., 1.] {
                self.rod([s * 0.052, 1.452, 0.035], [0., 1.368, 0.107], 0.0026, BRASS);
            }
            self.orb([0., 1.362, 0.109], [0.012, 0.016, 0.007], BRASS);
        }
        self.fix(from, &stance.joints[rig::CHEST]);
        if look.watch && pose.detail {
            let from = self.parts.len();
            let (w, e) = (rest.wrist[0], rest.elbow[0]);
            self.span(
                Solid::Drum,
                w.lerp(e, 0.04),
                w.lerp(e, 0.115),
                0.057,
                0.066,
                INK,
            );
            let up = (e - w).normalize();
            let normal = (-Vec3::X + up * up.x).normalize();
            let at = w.lerp(e, 0.078) + normal * 0.029;
            self.span(
                Solid::Drum,
                at - normal * 0.004,
                at + normal * 0.005,
                0.034,
                0.034,
                BRASS,
            );
            self.span(
                Solid::Drum,
                at + normal * 0.005,
                at + normal * 0.006,
                0.028,
                0.028,
                Paint(0xe5d8bf, 2),
            );
            let mid = at + normal * 0.0066;
            for dir in [
                (up - normal.cross(up) * 0.4) * 0.009,
                normal.cross(up) * 0.011,
            ] {
                self.rod(mid.to_array(), (mid + dir).to_array(), 0.0015, INK);
            }
            self.fix(from, &stance.joints[rig::FORE]);
        }
    }
    pub(super) fn held(&mut self, look: &Outfit, rest: &Rest, stance: &Stance, pose: Pose) {
        if pose.walk > 0. || pose.service.is_some() || pose.canvas.is_some() {
            return;
        }
        let palms = [0, 1].map(|i| stance.palm(rest, i));
        let trim = Paint::from_rgb(look.accent, 2);
        if let Some(hold) = pose.carry(rest, stance.joints[rig::HEAD], stance.joints[rig::CHEST]) {
            self.carry_item(hold, pose, stance, rest, trim);
            return;
        }
        let mid = (palms[0].0 + palms[1].0) * 0.5;
        match pose.act {
            Some(Act::Read | Act::Learn | Act::Homework) => self.volume(pose, stance),
            Some(Act::Meal | Act::Serve | Act::Bake | Act::Craft | Act::Fix | Act::Paint) => {
                let (at, _) = palms[1];
                let tip = at + vec3(-0.02, -0.035, 0.155);
                self.rod(
                    (at - Vec3::Z * 0.045).to_array(),
                    tip.to_array(),
                    0.0115,
                    OAK,
                );
                let end = if pose.act == Some(Act::Paint) {
                    trim
                } else {
                    CHROME
                };
                self.orb(tip.to_array(), [0.026, 0.02, 0.042], end);
            }
            Some(Act::Gift) => {
                self.round((mid + Vec3::Y * 0.05).to_array(), [0.2, 0.14, 0.17], trim);
                self.round(
                    (mid + Vec3::Y * 0.05).to_array(),
                    [0.032, 0.146, 0.175],
                    WHITE,
                );
            }
            Some(Act::Propose) => {
                self.round(
                    (mid + Vec3::Y * 0.045).to_array(),
                    [0.05, 0.036, 0.05],
                    Paint(0x542032, 6),
                );
                self.orb(
                    (mid + Vec3::Y * 0.068).to_array(),
                    [0.012, 0.012, 0.012],
                    CHROME,
                );
            }
            _ => {}
        }
    }
}
