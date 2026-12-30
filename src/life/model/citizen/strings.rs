//! A musical instrument is one piece of furniture, including its stand.
//! Keep the parts and the player's joints in the same metric frame. The
//! origin is the tail of the instrument, +Y runs up its neck and +Z
//! points through the sounding board towards the strings.
use super::{rig::Rest, *};
use glam::Mat3;

/// Stand coordinates are in the room during navigation. Only the copy
/// passed to the skeleton is expressed in the player's local metres.
#[derive(Clone, Copy)]
pub(in crate::life) struct Instrument {
    pub id: u32,
    pub electric: bool,
    pub base: Vec3,
    pub turn: Quat,
    pub approach: Vec3,
    pub facing: f32,
    pub held: f32,
}
impl Instrument {
    pub fn relative(&mut self, at: Vec3, rot: Quat, held: f32) {
        let inverse = rot.conjugate();
        self.base = inverse * (self.base - at);
        self.turn = inverse * self.turn;
        self.held = held;
    }
    fn lift(self) -> f32 {
        crate::land::smooth(0.23, 0.565, self.held)
    }
    pub(super) fn reach(self, i: usize, violin: bool) -> f32 {
        if i == 0 && !violin {
            // Take the guitar by the neck. Rest the picking hand on
            // the strings once the body is in front of the player.
            crate::land::smooth(0.405, 0.57, self.held)
        } else {
            crate::land::smooth(0.01, 0.217, self.held)
        }
    }
}

#[derive(Clone, Copy)]
struct Placement {
    at: Vec3,
    rot: Quat,
    scale: f32,
}
impl Placement {
    fn point(self, p: Vec3) -> Vec3 {
        self.at + self.rot * (p * self.scale)
    }
    fn unplace(self, p: Vec3) -> Vec3 {
        self.rot.conjugate() * (p - self.at) / self.scale
    }
    /// Lift by the neck, initially vertical, before settling across the
    /// chest. Keeping a single frame for the whole object protects its
    /// length even when the stand faces across the room.
    fn lift(self, stored: Placement, instrument: Instrument, pivot: Vec3) -> Self {
        let u = instrument.lift();
        if u >= 1. {
            return self;
        }
        let start = stored.turned(instrument.turn, instrument.base, 1.);
        let span = start.scale + (self.scale - start.scale) * u;
        let s = u * u * (3. - 2. * u);
        let rot = start.rot.slerp(self.rot, s);
        let grip =
            start.point(pivot).lerp(self.point(pivot), u) + Vec3::Y * (0.051 * 4. * u * (1. - u));
        Self {
            at: grip - rot * (pivot * span),
            rot,
            scale: span,
        }
    }
    fn turned(self, rot: Quat, at: Vec3, scale: f32) -> Self {
        Self {
            at: at + rot * (self.at * scale),
            rot: rot * self.rot,
            scale: self.scale * scale,
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::life) struct Rack {
    from: usize,
    bow: usize,
}
impl Rack {
    fn resting(self, index: usize) -> Placement {
        Self::mount(index >= self.bow)
    }
    fn mount(bow: bool) -> Placement {
        if !bow {
            Placement {
                at: vec3(0., 0.12, 0.02),
                rot: Quat::from_rotation_x(-0.12),
                scale: 1.,
            }
        } else {
            Placement {
                at: vec3(-0.059, 0.704, -0.008),
                rot: Quat::from_rotation_z(PI + 0.129) * Quat::from_rotation_x(0.123),
                scale: 1.,
            }
        }
    }
}

impl Model {
    pub(in crate::life::model) fn park_strings(&mut self, from: usize, bow: usize) {
        let rack = Rack { from, bow };
        for (i, p) in self.parts.iter_mut().enumerate().skip(from) {
            let pose = rack.resting(i);
            p.at = pose.point(p.at);
            p.rot = pose.rot * p.rot;
        }
        self.rack = Some(rack);
    }
    /// The cached, dyed product is immutable. Move just its played parts
    /// into the player's hands, leaving the feet of the stand on the floor.
    /// Keep all shapes in object space for picking, cutaways and shadows.
    pub(in crate::life) fn playing(&self, player: Performance, at: Vec3, turn: Quat) -> Self {
        let Some(rack) = self.rack else {
            return self.clone();
        };
        let mut m = self.clone();
        let local = turn.conjugate();
        for (index, p) in m.parts.iter_mut().enumerate().skip(rack.from) {
            let original = rack.resting(index);
            let goal = if index < rack.bow {
                player.body
            } else {
                player.bow
            };
            p.at = local * (goal.point(original.unplace(p.at)) - at);
            p.rot = local * goal.rot * original.rot.conjugate() * p.rot;
            p.size *= goal.scale;
        }
        m
    }
}

#[derive(Clone, Copy)]
pub(super) struct Grip {
    pub at: Vec3,
    pub along: Vec3,
    pub thumb: Vec3,
    pub bend: f32,
    pub digit: [f32; 4],
}

#[derive(Clone, Copy)]
pub(in crate::life) struct Performance {
    pub id: u32,
    body: Placement,
    bow: Placement,
    pub(super) hands: [Grip; 2],
    pub(super) sound: Vec3,
}
impl Performance {
    /// The same points are used in the hand solver and in the renderer.
    pub(super) fn play(
        p: Pose,
        rest: &Rest,
        head: Joint,
        chest: Joint,
        size: Vec3,
    ) -> Option<Self> {
        if p.act != Some(Act::Practice) || p.walk > 0. {
            return None;
        }
        let player = p.instrument?;
        let electric = player.electric;
        let violin = match p.item? {
            Form::Violin => true,
            Form::Guitar => false,
            _ => return None,
        };
        let phase = p.beat;
        let sway = (phase * 0.77).sin();
        let change = (phase * 0.57).sin();
        // Shift the left hand between positions and lift individual fingers.
        let fingers = [0., 2., 3., 5.].map(|d| {
            0.09 * (phase * 2.1 + d).cos() - 0.11 * ((phase * 1.47 + d).sin().max(0.)).powi(3)
        });
        let scale = if violin { 0.88 } else { 0.87 };
        let (body, bow, mut hands, sound) = if violin {
            // Under the chin, left shoulder to the scroll. A very small
            // roll toward the audience exposes the bridge to the bow.
            let neck = chest.turn * vec3(0.715, -0.067 + 0.032 * sway, 0.69).normalize();
            let normal = chest.turn * vec3(-0.19, 1., 0.23);
            let cross = neck.cross(normal).normalize();
            let rot = Quat::from_mat3(&Mat3::from_cols(cross, neck, cross.cross(neck)));
            let chin = head.at(rest.head + vec3(0.041, -0.095, 0.060) * rest.head_scale);
            let body = Placement {
                at: chin - rot * (vec3(0.034, 0.045, 0.050) * scale),
                rot,
                scale,
            };
            let bridge = vec3(0., 0.169, 0.054);
            let sound = body.point(bridge);
            let sweep = (phase * 1.12).sin();
            let angle = 0.055 * (phase * 0.37).sin();
            let bow_turn = rot * Quat::from_rotation_y(angle) * Quat::from_rotation_z(QUARTER);
            let bow = Placement {
                at: sound - bow_turn * Vec3::Y * (0.28 + 0.125 * sweep),
                rot: bow_turn,
                scale,
            };
            let play = Grip {
                at: bow.point(vec3(0., 0.053, 0.016)),
                along: rot * vec3(-0.32, 0.88, -0.22),
                thumb: rot * vec3(-1., -0.26, -0.2),
                bend: 0.79,
                digit: [0.; 4],
            };
            let fret = Grip {
                at: body.point(vec3(-0.016, 0.438 + 0.036 * change, 0.012)),
                along: rot * vec3(0.91, 0.04, 0.65),
                thumb: neck,
                bend: 0.67,
                digit: fingers,
            };
            (body, bow, [play, fret], sound)
        } else {
            // Reach over the upper bout. The acoustic box is appreciably
            // deeper than an electric guitar so they sit at different depths.
            let deep = if electric { 0.045 } else { 0.10 };
            let front = deep * 0.5 + 0.018;
            let rot = chest.turn
                * Quat::from_rotation_y(-0.092)
                * Quat::from_rotation_z(-1.275 + 0.024 * sway);
            let center = chest.at(vec3(-0.128, 1.118, 0.163 + deep * 0.5));
            let body = Placement {
                at: center - rot * Vec3::Y * (0.303 * scale),
                rot,
                scale,
            };
            let swing = (phase * 2.36).sin();
            // The bridge stays visible throughout the stroke. The sound
            // hole sits right under the strumming fingers.
            let sound = body.point(vec3(0., 0.15, front));
            let play = Grip {
                at: body.point(vec3(0.075 * swing, 0.33 + 0.017 * sway, front + 0.016)),
                along: rot * vec3(0.84, 0.58, -0.19),
                thumb: rot * vec3(-0.56, 0.83, -0.13),
                bend: 0.64,
                digit: [-0.16, 0.01, 0.07, 0.09],
            };
            let fret = Grip {
                at: body.point(vec3(0.010, 0.815 + 0.073 * change, front - 0.021)),
                along: rot * vec3(-0.94, 0.19, 0.50),
                thumb: rot * vec3(0.11, 1., -0.25),
                bend: 0.63,
                digit: fingers,
            };
            (body, body, [play, fret], sound)
        };
        // Keep the bow and the bridge in one scale, even for a child
        // whose head and limbs grow at different rates. Convert the
        // resulting contact back to skeleton space for the arm solve.
        let fitted = |piece: Placement| {
            piece.turned(Quat::IDENTITY, sound * (size - Vec3::splat(size.x)), size.x)
        };
        let neck = body.unplace(hands[1].at);
        let played = fitted(body).lift(Rack::mount(false), player, neck);
        let drawn = if violin {
            fitted(bow).lift(Rack::mount(true), player, bow.unplace(hands[0].at))
        } else {
            played
        };
        let u = player.lift();
        for (i, (grip, (original, held))) in hands
            .iter_mut()
            .zip([(bow, drawn), (body, played)])
            .enumerate()
        {
            let hand = original.unplace(grip.at);
            // The bow hangs frog up so even the tallest adult need not
            // reach to the floor. Pick the violin up above the fingerboard.
            let start = if i == 0 {
                if violin {
                    hand
                } else {
                    vec3(-0.093, 0.464, -0.002)
                }
            } else {
                vec3(0., if violin { 0.53 } else { 0.838 }, 0.016)
            };
            grip.at = held.point(start.lerp(hand, u)) / size;
            let turn = held.rot * original.rot.conjugate();
            let s = if i == 0 { -1. } else { 1. };
            let grasp = vec3(-0.24 * s, -0.576, 0.79);
            grip.along = grasp.lerp(turn * grip.along, u);
            grip.thumb = vec3(-0.78 * s, 0.75, 0.23).lerp(turn * grip.thumb, u);
        }
        Some(Self {
            id: player.id,
            body: played,
            bow: drawn,
            hands,
            sound: played.point(body.unplace(sound)),
        })
    }

    pub(in crate::life) fn placed(pose: Pose, fig: &Figure, at: Vec3, rot: Quat) -> Option<Self> {
        let mut concert = Self::play(
            pose,
            &fig.sculpture.rest,
            fig.joints[rig::HEAD],
            fig.joints[rig::CHEST],
            fig.scale,
        )?;
        concert.body = concert.body.turned(rot, at, 1.);
        concert.bow = concert.bow.turned(rot, at, 1.);
        concert.sound = at + rot * concert.sound;
        Some(concert)
    }
    pub(in crate::life) fn focus(self) -> Vec3 {
        self.sound
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const INSTRUMENTS: [(Form, bool); 3] = [
        (Form::Guitar, false),
        (Form::Guitar, true),
        (Form::Violin, false),
    ];

    fn practice(form: Form, electric: bool, tick: usize) -> Pose {
        Pose {
            act: Some(Act::Practice),
            instrument: Some(Instrument {
                id: 7,
                electric,
                base: Vec3::ZERO,
                turn: Quat::IDENTITY,
                approach: Vec3::ZERO,
                facing: 0.,
                held: 1.,
            }),
            item: Some(form),
            beat: tick as f32 * 0.113,
            ..Default::default()
        }
    }

    #[test]
    fn taking_the_neck_off_the_stand_keeps_the_sculpted_hand_with_it() {
        let mut all = vec![];
        for (form, electric) in INSTRUMENTS {
            let mut miss = [0f32; 2];
            let mut strain = [0f32; 2];
            let mut trace = [(0, 0, 0); 2];
            for (seed, age) in [(1, 6), (3, 8), (8, 14), (14, 23), (48, 47), (59, 76)] {
                let p = Profile::new(&mut Dice(seed), age);
                let r = figure::rest(&p);
                let size = body_scale(&p);
                for quarter in 0..4 {
                    for tick in 23..=58 {
                        let mut pose = practice(form, electric, tick);
                        let held = tick as f32 * 0.01;
                        let i = pose.instrument.as_mut().unwrap();
                        i.base = vec3(0.071, 0., 0.368) * size.y;
                        i.turn = yaw(quarter as f32 * QUARTER - 0.19);
                        i.held = held;
                        let s = Stance::between(&p, &r, Pose::default(), pose, held);
                        let stage = Performance::play(
                            pose,
                            &r,
                            s.joints[rig::HEAD],
                            s.joints[rig::CHEST],
                            size,
                        )
                        .unwrap();
                        for hand in 0..2 {
                            let delta = (s.grip_point(&r, hand, acting::SHAFT)
                                - stage.hands[hand].at)
                                * size;
                            let holding =
                                pose.instrument.unwrap().reach(hand, form == Form::Violin) >= 1.;
                            if holding && delta.length() > miss[hand] {
                                miss[hand] = delta.length();
                                trace[hand] = (age, quarter, tick);
                            }
                            let axis = r.palm(hand).y_axis;
                            let bend = (s.joints[rig::HAND + hand].turn * axis)
                                .angle_between(s.joints[rig::FORE + hand].turn * axis);
                            assert!(bend.is_finite() && delta.is_finite());
                            strain[hand] = strain[hand].max(bend);
                        }
                    }
                }
            }
            eprintln!(
                "Pickup {form:?} electric {electric}: miss {miss:0.4?} bend {strain:0.3?} at {trace:?}"
            );
            if miss.iter().any(|&m| m > 0.008) || strain.iter().any(|&a| a > 1.23) {
                all.push((form, electric));
            }
        }
        assert!(all.is_empty(), "Lost the neck while lifting {all:?}");
    }

    #[test]
    fn the_same_custom_product_is_on_the_stand_in_hand_and_back_again() {
        use crate::life::{
            catalogue::SHOP,
            style::{Coat, Stuff},
        };
        let p = Profile::new(&mut Dice(14), 23);
        let r = figure::rest(&p);
        let mut tried = 0;
        let mut style = crate::life::style::Look::default();
        style.0[0] = Some(Coat {
            rgb: [84, 165, 90],
            stuff: Stuff::Tartan,
        });
        for &product in SHOP {
            let spec = product.spec();
            if !matches!(spec.form, Form::Violin | Form::Guitar) {
                continue;
            }
            let m = Model::styled(product, 12, &style, true, 100);
            let rack = m.rack.unwrap();
            assert!(rack.from >= 4 && rack.bow > rack.from);
            let at = vec3(6., 0., 9.);
            let turn = yaw(-QUARTER);
            let feet = at + vec3(0.23, 0., -0.42);
            let rot = yaw(1.33);
            let electric = matches!(spec.style, Style::Loft | Style::Studio);
            for tick in [0, 1, 3, 4, 5, 6, 8, 10, 9, 7, 6, 5, 4, 3, 2, 1, 0] {
                let mut pose = practice(spec.form, electric, tick);
                let inst = pose.instrument.as_mut().unwrap();
                inst.base = at;
                inst.turn = turn;
                inst.relative(feet, rot, tick as f32 * 0.1);
                let s = Stance::new(&p, &r, pose);
                let mut stage = Performance::play(
                    pose,
                    &r,
                    s.joints[rig::HEAD],
                    s.joints[rig::CHEST],
                    body_scale(&p),
                )
                .unwrap();
                stage.body = stage.body.turned(rot, feet, 1.);
                stage.bow = stage.bow.turned(rot, feet, 1.);
                let held = m.playing(stage, at, turn);
                assert_eq!(held.parts.len(), m.parts.len());
                for (i, (a, b)) in m.parts.iter().zip(&held.parts).enumerate() {
                    assert_eq!(
                        (a.kind, a.paint.0, a.paint.1, a.extra),
                        (b.kind, b.paint.0, b.paint.1, b.extra)
                    );
                    assert!(b.at.is_finite() && b.rot.is_normalized() && b.size.min_element() > 0.);
                    if i < rack.from || tick <= 2 {
                        assert!(
                            a.at.distance(b.at) < 0.0001
                                && a.size.distance(b.size) < 0.0001
                                && a.rot.dot(b.rot).abs() > 0.99999
                        );
                    } else if tick >= 6 {
                        let goal = if i < rack.bow { stage.body } else { stage.bow };
                        let local = rack.resting(i).unplace(a.at);
                        assert!((at + turn * b.at).distance(goal.point(local)) < 0.0001);
                        assert!((a.size * goal.scale).distance(b.size) < 0.0001);
                    }
                }
            }
            tried += 1;
        }
        assert!(tried >= 7);
    }

    #[test]
    fn both_hands_keep_contact_through_the_stroke() {
        let mut failures = vec![];
        for (form, electric) in INSTRUMENTS {
            let mut miss = [0f32; 2];
            let mut strain = [0f32; 2];
            let mut worst = [(0, 0); 2];
            for (seed, age) in [(3, 8), (8, 14), (14, 23), (48, 47), (59, 76)] {
                let mut p = Profile::new(&mut Dice(seed), age);
                p.look.breadth = if age % 2 == 1 { 95 } else { 5 };
                p.look.build = if age % 2 == 1 { 75 } else { 27 };
                let r = figure::rest(&p);
                for tick in 0..180 {
                    let pose = practice(form, electric, tick);
                    let s = Stance::new(&p, &r, pose);
                    let playing = Performance::play(
                        pose,
                        &r,
                        s.joints[rig::HEAD],
                        s.joints[rig::CHEST],
                        body_scale(&p),
                    )
                    .unwrap();
                    for i in 0..2 {
                        let held = s.grip_point(&r, i, acting::SHAFT);
                        let distance = held.distance(playing.hands[i].at);
                        let axis = r.palm(i).y_axis;
                        let angle = (s.joints[rig::HAND + i].turn * axis)
                            .angle_between(s.joints[rig::FORE + i].turn * axis);
                        assert!(distance.is_finite() && angle.is_finite());
                        miss[i] = miss[i].max(distance);
                        if angle > strain[i] {
                            strain[i] = angle;
                            worst[i] = (age, tick);
                        }
                    }
                }
            }
            eprintln!(
                "Playing {form:?} electric {electric}: miss {miss:0.4?} bend {strain:0.3?} at {worst:?}"
            );
            if miss.iter().any(|v| *v > 0.003) || strain.iter().any(|v| *v > 1.23) {
                failures.push((form, electric));
            }
        }
        assert!(failures.is_empty(), "grip failures {failures:?}");
    }
}
