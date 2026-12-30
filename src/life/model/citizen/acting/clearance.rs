//! Bent arms must travel around the rib cage. Keep the same wrist
//! destination whenever possible and swing the elbow out of the way.
//! All lengths are unscaled metres relative to the collar in chest space.
use super::*;

pub(super) fn arm(bio: &Profile, rest: &Rest, p: &Plan, i: usize) -> (Vec3, Vec3) {
    let s = side(i);
    let build = figure::build(bio);
    let mut hand = p.hands[i];
    let span = rest.shoulder[1].x;
    let width = 0.159 * build.hips.max(build.breadth) + 0.057;
    let front = 0.134 * build.weight + 0.063;
    // Leave space for the sleeve on the side of the hips during a walk.
    // Reaches across the front follow the ellipse around the waist.
    let low = crate::land::smooth(0.025, 0.19, -hand.y);
    let z = hand.z - p.lean.max(0.) * (-hand.y - 0.12).max(0.) * 0.82;
    let around = crate::land::smooth(0.014, 0.16, z);
    let outside = width * low * (1. - around);
    hand.x += s * (outside - s * hand.x).max(0.) * (1. - around);
    let radial = glam::vec2((hand.x / width).abs(), z.max(0.) / front);
    let delta = (low - radial.length()).max(0.);
    if delta > 0. {
        let direction = radial.normalize_or(glam::Vec2::Y);
        hand.x += hand.x.signum() * width * direction.x * delta;
        hand.z += front * direction.y * delta;
    }
    // An inward reach and a backward elbow pole put the forearm on a
    // chord through the stomach. Rotate the plane towards the flank.
    let across = crate::land::smooth(-0.018, 0.100, span - s * hand.x);
    let bend = crate::land::smooth(0.045, 0.2, hand.z);
    // An embrace already has an explicit elbow path on the outside
    // of the other person. The ordinary inward reach would pull the
    // upper pair of sleeves down through the lower pair.
    let hug = p
        .contact
        .filter(|(pose, _)| pose.pair.is_some_and(|pair| pair.action == Act::Hug))
        .map_or(0., |(_, weight)| weight);
    let factor = across * bend * (1. - hug);
    let mut elbow = p.elbows[i].lerp(vec3(s, -0.43, 0.11), factor);
    // Narrow shoulders and high hip breadth can require extra clearance
    // even on the backward half of a stride or when leaning over a bed.
    let tuck = crate::land::smooth(0.10, 0.32, -hand.y);
    let slack = (0.025 + width - span).max(0.);
    elbow.x += s * slack * 3.4 * tuck;
    (hand, elbow)
}
#[cfg(test)]
mod tests {
    use super::*;
    // Compare the whole lower arm to the *posed* trunk. Only the radius
    // guaranteed to be inside the clothing counts as a hard penetration.
    fn gap(bio: &Profile, rest: &Rest, p: Pose, i: usize) -> f32 {
        let stance = Stance::new(bio, rest, p);
        let j = stance.joints;
        for bone in j {
            assert!(bone.turn.is_normalized() && bone.shift.is_finite());
        }
        let shoulder = j[rig::ARM + i].at(rest.shoulder[i]);
        let elbow = j[rig::FORE + i].at(rest.elbow[i]);
        let wrist = j[rig::HAND + i].at(rest.wrist[i]);
        assert!(j[rig::ARM + i].at(rest.elbow[i]).distance(elbow) < 0.0005);
        assert!(j[rig::FORE + i].at(rest.wrist[i]).distance(wrist) < 0.0005);
        assert!((shoulder.distance(elbow) - UPPER_ARM).abs() < 0.0005);
        assert!((elbow.distance(wrist) - LOWER_ARM).abs() < 0.0005);
        let chest = j[rig::CHEST].at(rest.chest);
        let hips = j[rig::HIPS].at(rest.hip);
        let up = chest - hips;
        let b = figure::build(bio);
        let right = j[rig::CHEST].turn * Vec3::X;
        let front = right.cross(up).normalize();
        let mut min = f32::MAX;
        for k in 0..=16 {
            let q = elbow.lerp(wrist, k as f32 / 16.) - hips;
            let t = q.dot(up) / up.length_squared();
            if !(-0.12..=1.32).contains(&t) {
                continue;
            }
            let q = q - t * up;
            let x =
                q.dot(right) / (0.135 * (b.hips + (b.breadth - b.hips) * t.clamp(0., 1.)) + 0.035);
            let z = q.dot(front) / (0.102 * b.weight + 0.038);
            min = min.min(x.hypot(z));
        }
        min
    }
    #[test]
    fn changes_of_posture_pass_through_a_relaxed_pose() {
        let mut bio = Profile::new(&mut Dice(27994), 27);
        for shape in [(10, 90, 25), (90, 35, 82), (50, 50, 50)] {
            (bio.look.build, bio.look.breadth, bio.look.hips) = shape;
            let rest = figure::rest(&bio);
            for habit in 0..6 {
                let mut previous = None::<[[Vec3; 2]; 2]>;
                for frame in 0..=132 {
                    let beat = (1. + habit as f32) / 0.021 + (frame as f32 - 66.) * (4.78 / 60.);
                    let pose = Pose {
                        beat,
                        ..Default::default()
                    };
                    let s = Stance::new(&bio, &rest, pose);
                    let now = [0, 1].map(|i| {
                        [
                            s.joints[rig::ARM + i].at(rest.elbow[i]),
                            s.joints[rig::FORE + i].at(rest.wrist[i]),
                        ]
                    });
                    for i in 0..2 {
                        let margin = gap(&bio, &rest, pose, i);
                        assert!(
                            margin >= 1.,
                            "Clipped at {habit} frame {frame}, {shape:?} ({margin})"
                        );
                        if let Some(before) = previous {
                            for k in 0..2 {
                                let jump = now[i][k].distance(before[i][k]);
                                assert!(
                                    jump < 0.048,
                                    "Jumped {jump}m at {habit} frame {frame} on arm {i}, joint {k}"
                                );
                            }
                        }
                    }
                    previous = Some(now);
                }
            }
        }
    }
    #[test]
    fn wrists_stay_joined_and_forearms_clear_the_body() {
        let mut failures = std::collections::BTreeMap::new();
        for (age, build, breadth, hips) in [
            (2, 50, 28, 34),
            (9, 72, 55, 60),
            (15, 10, 10, 90),
            (27, 50, 50, 50),
            (38, 95, 85, 75),
            (52, 100, 0, 100),
            (75, 30, 90, 15),
        ] {
            let mut bio = Profile::new(&mut Dice(4237), age);
            bio.look.build = build;
            bio.look.breadth = breadth;
            bio.look.hips = hips;
            let rest = figure::rest(&bio);
            for act in [
                None,
                Some(Walk),
                Some(Meal),
                Some(Hug),
                Some(Read),
                Some(Stretch),
                Some(Watch),
                Some(Chat),
                Some(Call),
                Some(Drink),
                Some(Dance),
                Some(Think),
                Some(Sorry),
                Some(Fix),
                Some(Argue),
                Some(Workout),
                Some(Sleep),
                Some(Rest),
                Some(Birthday),
                Some(Snack),
                Some(Practice),
                Some(Propose),
                Some(Joke),
                Some(Flirt),
                Some(Teach),
                Some(Share),
                Some(Admire),
                Some(Plant),
                Some(Gift),
                Some(Care),
                Some(Learn),
            ] {
                for step in 0..120 {
                    let pose = Pose {
                        act,
                        beat: step as f32 * 0.401,
                        manner: step % 6,
                        energy: if (60..93).contains(&step) { 0.28 } else { 0.76 },
                        walk: if act == Some(Walk) { 1. } else { 0. },
                        item: match act {
                            Some(Practice) => Some(Form::Guitar),
                            Some(Workout) if step % 2 == 0 => Some(Form::Punchbag),
                            _ => None,
                        },
                        support: match act {
                            Some(Read | Watch | Rest) => Support::Chair,
                            Some(Drink | Think | Joke | Snack | Chat | Learn) if step % 4 >= 2 => {
                                Support::Chair
                            }
                            Some(Sleep) => Support::Bed,
                            _ => Support::Feet,
                        },
                        ..Default::default()
                    };
                    for i in 0..2 {
                        let margin = gap(&bio, &rest, pose, i);
                        if margin < 1. {
                            let key = if let Some(a) = act {
                                a.name().to_owned()
                            } else {
                                format!("idle {}", step % 6)
                            };
                            let worst = failures.entry(key).or_insert((1., 0, 0, 0));
                            if margin < worst.0 {
                                *worst = (margin, age, step, i);
                            }
                        }
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "Forearm through torso (relative clearance, age, beat, side): {failures:?}"
        );
    }
}

#[test]
fn resting_forearms_keep_a_separate_layer_when_the_hands_cross() {
    let mut minimum = 1.;
    let mut worst = (0, 0, 0, 0, 0);
    for (age, seed) in [
        (3, 4237),
        (9, 27994),
        (15, 20531),
        (21, 12156),
        (35, 67589),
        (56, 18461),
        (72, 1708),
    ] {
        let mut bio = Profile::new(&mut Dice(seed), age);
        for (shoulder, weight) in [(15, 20), (96, 50), (25, 95), (53, 51)] {
            bio.look.breadth = shoulder;
            bio.look.build = weight;
            let r = figure::rest(&bio);
            for t in 0..800 {
                let pose = Pose {
                    manner: 0,
                    beat: t as f32 * 0.36,
                    energy: 0.75,
                    ..Default::default()
                };
                let stance = Stance::new(&bio, &r, pose);
                let arms = [0, 1].map(|i| {
                    let f = stance.joints[rig::FORE + i];
                    (f.at(r.elbow[i]), f.at(r.wrist[i]))
                });
                for k in 0..=14 {
                    let p = arms[0].0.lerp(arms[0].1, k as f32 / 14.);
                    let (a, b) = arms[1];
                    let u = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                    let gap = p.distance(a.lerp(b, u));
                    if gap < minimum {
                        minimum = gap;
                        worst = (age, shoulder, weight, t, k);
                    }
                }
            }
        }
    }
    assert!(
        minimum >= 0.072,
        "forearm axes only {minimum}m apart at {worst:?}"
    );
}
