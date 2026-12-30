//! Small things people wear and hold, joined to the bones they follow.
use super::*;
use rig::{Rest, side};

impl Model {
    fn fix(&mut self, from: usize, joint: &Joint) {
        for p in &mut self.parts[from..] {
            p.at = joint.at(p.at);
            p.rot = joint.turn * p.rot;
        }
    }
    /// Glasses and jewellery, measured in the resting pose.
    pub(super) fn worn(
        &mut self,
        bio: &Profile,
        look: &Outfit,
        rest: &Rest,
        stance: &Stance,
        pose: Pose,
    ) {
        let a = &bio.look;
        let hs = rest.head_scale;
        let from = self.parts.len();
        if a.glasses != Glasses::None {
            let ink = if a.glasses == Glasses::Round {
                BRASS
            } else {
                INK
            };
            let gap = 0.0315 + 0.005 * offset(a.eye_gap);
            let front = 0.0885 + 0.0032 * offset(a.features().bridge);
            for s in [-1., 1.] {
                let at = [s * (gap + 0.001), -0.001, front];
                match a.glasses {
                    Glasses::Round => {
                        self.ring(at, [0.043, 0.003, 0.041], ink)
                            .pitch(QUARTER)
                            .turn(-s * 0.2);
                    }
                    _ => {
                        for v in [-1., 1.] {
                            self.rod(
                                [at[0] - 0.022, at[1] + v * 0.0145, at[2] + s * 0.004],
                                [at[0] + 0.022, at[1] + v * 0.0145, at[2] - s * 0.004],
                                0.0036,
                                ink,
                            );
                            self.rod(
                                [at[0] + v * 0.022, at[1] - 0.0145, at[2] - s * v * 0.004],
                                [at[0] + v * 0.022, at[1] + 0.0145, at[2] - s * v * 0.004],
                                0.0036,
                                ink,
                            );
                        }
                    }
                }
                if a.glasses == Glasses::Sun {
                    self.round(at, [0.044, 0.03, 0.002], Paint(0x2a2730, 4))
                        .turn(-s * 0.18);
                }
                self.rod(
                    [s * (gap + 0.0225), 0.004, front - 0.004],
                    [s * 0.070, 0.007, 0.060],
                    0.003,
                    ink,
                );
                self.rod(
                    [s * 0.070, 0.007, 0.060],
                    [s * 0.078, 0.005, -0.016],
                    0.003,
                    ink,
                );
            }
            self.rod(
                [-gap + 0.02, 0.004, front + 0.004],
                [gap - 0.02, 0.004, front + 0.004],
                0.003,
                ink,
            );
        }
        if look.earrings && pose.detail {
            for s in [-1., 1.] {
                // Through the lobe, which the top of the hoop has to reach.
                self.ring(
                    [s * 0.0790, -0.0355, -0.0085],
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
        if pose.walk > 0. || pose.service.is_some() {
            return;
        }
        let palms = [0, 1].map(|i| stance.palm(rest, i));
        let trim = Paint::from_rgb(look.accent, 2);
        let mid = (palms[0].0 + palms[1].0) * 0.5;
        match pose.act {
            Some(Act::Read | Act::Learn | Act::Homework) => {
                for i in 0..2 {
                    let s = side(i);
                    let p = mid + vec3(s * 0.073, 0.045, 0.012);
                    self.round(p.to_array(), [0.15, 0.205, 0.013], Paint(0x385852, 1))
                        .turn(-s * 0.3)
                        .pitch(-0.65);
                    self.round(
                        (p + vec3(0., 0.008, -0.009)).to_array(),
                        [0.137, 0.19, 0.013],
                        WHITE,
                    )
                    .turn(-s * 0.3)
                    .pitch(-0.65);
                }
            }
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
            Some(Act::Drink) => {
                let (at, _) = palms[1];
                self.tube(
                    (at + vec3(0., 0.012, 0.03)).to_array(),
                    [0.076, 0.094, 0.076],
                    CHINA,
                );
                self.ring(
                    (at + vec3(0.043, 0.012, 0.03)).to_array(),
                    [0.05, 0.011, 0.056],
                    CHINA,
                )
                .pitch(QUARTER);
            }
            Some(Act::Snack | Act::Eat | Act::Takeaway | Act::Share) => {
                let (at, _) = palms[0];
                self.tube(
                    (at + Vec3::Y * 0.022).to_array(),
                    [0.21, 0.013, 0.21],
                    CHINA,
                );
                self.orb(
                    (at + Vec3::Y * 0.036).to_array(),
                    [0.125, 0.045, 0.115],
                    Paint(0xc8792c, 0),
                );
                self.orb(
                    (at + vec3(0.05, 0.04, 0.03)).to_array(),
                    [0.05, 0.03, 0.05],
                    LEAF,
                );
            }
            Some(Act::Call) => {
                let (at, dir) = palms[1];
                let end = at + dir * 0.045;
                self.span(Solid::Bevel, at - dir * 0.075, end, 0.012, 0.066, BLACK);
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
