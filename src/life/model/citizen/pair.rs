//! Joint activities have one stage mark and one clock. Each person sees the
//! other at +Z, so hands on opposite sides use the same point in the room.
use super::*;
use crate::land::smooth;
use rig::side;

#[derive(Clone, Copy)]
pub(in crate::life) struct Pair {
    pub action: Act,
    pub initiating: bool,
    pub phase: f32,
    pub height: f32,
    pub other: f32,
    pub gap: f32,
}

impl Pair {
    pub fn spacing(action: Act, distance: f32, height: f32, other: f32) -> f32 {
        let both = height + other;
        let mark = match action {
            Act::Gift => 0.401 * both,
            Act::Hug => 0.165 * both,
            _ => distance,
        };
        if action == Act::Gift {
            return mark;
        }
        mark.clamp((distance - 0.31).max(0.21), distance + 0.092)
    }

    /// A taller person comes down to the child's level.
    pub(super) fn dip(self) -> f32 {
        let ratio = 1. - self.other / self.height;
        (ratio * 0.91).clamp(0., 0.39) * smooth(0.083, 0.217, ratio)
    }
    pub(super) fn presenting(self) -> f32 {
        let progress = self.handoff();
        smooth(0.12, 0.42, progress) * (1. - smooth(0.59, 0.87, progress))
    }
    /// The taller person reaches over the shoulders, the shorter one
    /// around the waist. Equal-height partners use who started the hug.
    pub(super) fn shoulders(self) -> bool {
        if (self.height - self.other).abs() < 0.022 {
            self.initiating
        } else {
            self.height > self.other
        }
    }
    fn size(self) -> f32 {
        self.height.min(self.other).clamp(0.63, 1.04)
    }
    fn handoff(self) -> f32 {
        if self.initiating {
            self.phase
        } else {
            1. - self.phase
        }
    }
    pub(super) fn touching(self) -> f32 {
        if self.action != Act::Gift {
            return 1.;
        }
        1. - smooth(0.54, 0.81, self.handoff())
    }
    /// A visible shared prop. The recipient takes ownership halfway through
    /// the handoff. No second box appears as the hands overlap.
    pub fn parcel(self) -> Option<Vec3> {
        match self.action {
            Act::Gift => {
                let u = self.handoff();
                let gap = self.gap;
                let near = |k: f32| (0.328 * k).min(gap * k / (self.height + self.other));
                let start = near(self.height);
                let end = gap - near(self.other);
                let join = gap * self.height / (self.height + self.other);
                let low = self.height.min(self.other);
                let high = self.height.max(self.other);
                let shared = low * 1.054 + 0.135 * high;
                let a = smooth(0.16, 0.455, u);
                let b = smooth(0.545, 0.84, u);
                let mid = vec3(0., shared, join);
                let here = vec3(0., self.height * 1.133, start);
                let there = vec3(0., self.other * 1.133, end);
                Some(here.lerp(mid, a).lerp(there, b))
            }
            Act::Propose => {
                let k = if self.initiating {
                    self.height
                } else {
                    self.other
                };
                let lift = smooth(0.02, 0.135, self.phase);
                let z = (0.326 + 0.117 * lift) * k;
                Some(vec3(
                    0.,
                    (0.907 + 0.078 * lift) * k,
                    if self.initiating { z } else { self.gap - z },
                ))
            }
            _ => None,
        }
    }

    /// The recipient wraps both hands around the sides of the box.
    /// Keep the knot and ribbon on top clear of foreground clutter.
    pub fn focus(self) -> Option<Vec3> {
        let parcel = self.parcel()?;
        let lift = if self.action == Act::Gift {
            0.057 * self.size()
        } else {
            0.
        };
        Some(parcel + Vec3::Y * lift)
    }

    /// Position of the shaft point in each palm, in metres.
    pub(super) fn grips(self) -> [Vec3; 2] {
        let s = self.size();
        if self.action == Act::Hug {
            let shoulder = self.height * (1.37 - self.dip());
            let middle = if self.shoulders() {
                1.421 * self.other
            } else {
                1.128 * self.height
            };
            let pulse = (self.phase * std::f32::consts::TAU).sin();
            let y = middle.clamp(shoulder - 0.25 * self.height, shoulder + 0.18 * self.height)
                + 0.012 * s * pulse;
            return [0, 1].map(|i| {
                vec3(
                    ((if self.shoulders() { 0.134 } else { 0.111 }) * side(i) - 0.034) * self.other,
                    y + 0.011 * side(i) * s,
                    (self.gap + if self.shoulders() { 0.092 } else { 0.121 } * self.other)
                        .min(0.485 * self.height),
                )
            });
        }
        let mid = self.parcel().unwrap();
        [0, 1].map(|i| {
            let sign = side(i);
            let offset = if self.action == Act::Propose {
                vec3(sign * 0.035, -0.026, -0.023) * self.height
            } else if self.initiating {
                vec3(sign * 0.059, -0.067, -0.025) * s
            } else {
                vec3(sign * 0.103, 0.001, -0.026) * s
            };
            mid + offset
        })
    }
}

impl Model {
    pub(super) fn offer(&mut self, pair: Pair) {
        let Some(at) = pair.parcel() else { return };
        let start = self.parts.len();
        let k = if pair.action == Act::Gift {
            if pair.initiating != (pair.phase < 0.5) {
                return;
            }
            // Paper-wrapped box, contrasting band and crossed satin bow.
            let paper = Paint(0x198575, 4);
            let ribbon = Paint(0xffc956, 6);
            self.round([0., -0.006, 0.], [0.202, 0.12, 0.171], paper);
            self.round([0., 0.052, 0.], [0.211, 0.026, 0.18], paper.shade(1.14));
            self.round([0., 0., 0.], [0.028, 0.135, 0.183], ribbon);
            self.round([0., 0., 0.], [0.214, 0.135, 0.024], ribbon);
            for s in [-1., 1.] {
                self.ring([0.027 * s, 0.083, 0.], [0.06, 0.016, 0.032], ribbon)
                    .pitch(QUARTER)
                    .tilt(0.32 * s);
                self.round(
                    [0.034 * s, 0.07, 0.027],
                    [0.021, 0.006, 0.081],
                    ribbon.shade(0.94),
                )
                .turn(0.64 * s);
            }
            self.orb([0., 0.085, 0.], [0.027, 0.024, 0.025], ribbon);
            pair.size()
        } else {
            if !pair.initiating {
                return;
            }
            let velvet = Paint(0x972343, 6);
            let cream = Paint(0xffe9c9, 6);
            self.round([0., -0.006, 0.], [0.1, 0.043, 0.087], velvet);
            self.round([0., 0.014, 0.], [0.086, 0.011, 0.072], cream);
            let lid = self.parts.len();
            self.round([0., 0.04, -0.006], [0.1, 0.087, 0.025], velvet);
            self.round([0., 0.04, 0.006], [0.083, 0.07, 0.008], cream);
            self.transform(
                lid,
                Vec3::ZERO,
                Quat::from_rotation_x(-0.27),
                vec3(0., 0.014, -0.035),
            );
            self.ring([0., 0.037, 0.008], [0.036, 0.006, 0.036], BRASS.shade(1.2))
                .pitch(QUARTER);
            self.part(
                Solid::Cone,
                [0., 0.054, 0.008],
                [0.019, 0.016, 0.019],
                Paint(0xcaf3ff, 10),
            )
            .tilt(PI);
            self.orb([0., 0.061, 0.008], [0.018, 0.008, 0.018], WHITE);
            self.round([0., -0.002, 0.045], [0.019, 0.012, 0.006], BRASS);
            pair.height
        };
        for part in &mut self.parts[start..] {
            part.at = part.at * k + at;
            part.size *= k;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleeves_do_not_cross_in_an_embrace() {
        let mut worst = f32::MAX;
        let mut clear = f32::MAX;
        let mut torso = (0, 0, 0, 0, 0);
        let mut case = (0, 0, 0, 0);
        for h in [0, 37, 53, 91, 100] {
            for k in [0, 23, 53, 89, 100] {
                let mut a = Profile::new(&mut Dice(201), 27);
                a.look.height = h;
                let mut b = Profile::new(&mut Dice(32), 32);
                b.look.height = k;
                let gap = Pair::spacing(Act::Hug, 0.5, stature(&a), stature(&b));
                for step in 0..8 {
                    let phase = step as f32 / 8.;
                    let arms = |bio: &Profile, other: &Profile, init: bool| {
                        let pair = Pair {
                            action: Act::Hug,
                            initiating: init,
                            phase,
                            height: stature(bio),
                            other: stature(other),
                            gap,
                        };
                        let r = figure::rest(bio);
                        let p = Pose {
                            act: Some(Act::Hug),
                            pair: Some(pair),
                            beat: phase * 9.,
                            ..Pose::default()
                        };
                        let frame = Stance::new(bio, &r, p);
                        let limb = |i: usize| {
                            let at = |n: usize, q: Vec3| {
                                let v = frame.joints[n + i].at(q) * body_scale(bio);
                                if init { v } else { vec3(-v.x, v.y, gap - v.z) }
                            };
                            let upper = at(rig::ARM, r.shoulder[i]);
                            let elbow = at(rig::FORE, r.elbow[i]);
                            let wrist = at(rig::HAND, r.wrist[i]);
                            std::array::from_fn::<_, 21, _>(|n| {
                                let t = n as f32 / 10.;
                                if n < 10 {
                                    upper.lerp(elbow, t)
                                } else {
                                    elbow.lerp(wrist, t - 1.)
                                }
                            })
                        };
                        let center = |j: usize, at: Vec3| {
                            let v = frame.joints[j].at(at) * body_scale(bio);
                            if init { v } else { vec3(-v.x, v.y, gap - v.z) }
                        };
                        (
                            [limb(0), limb(1)],
                            center(rig::HIPS, r.hip),
                            center(rig::CHEST, r.chest),
                            figure::build(bio),
                            stature(bio),
                        )
                    };
                    let left = arms(&a, &b, true);
                    let right = arms(&b, &a, false);
                    let (mine, theirs) = (&left.0, &right.0);
                    for (own, other) in [(&left, &right), (&right, &left)] {
                        let (_, hip, chest, build, factor) = other;
                        let span = *chest - *hip;
                        let along = span / span.length_squared();
                        for (i, points) in own.0.iter().enumerate() {
                            for (j, &point) in points.iter().enumerate() {
                                let u = (point - *hip).dot(along);
                                if !(-0.20..1.55).contains(&u) {
                                    continue;
                                }
                                let arm = if j < 10 { 0.041 } else { 0.032 };
                                let scale = 0.21 + 0.79 * factor;
                                let relative = point - (*hip + span * u);
                                let width = 0.139
                                    * scale
                                    * (build.hips + (build.breadth - build.hips) * u.clamp(0., 1.));
                                let depth = 0.106 * scale * build.weight;
                                let gap =
                                    (relative.x / (width + arm)).hypot(relative.z / (depth + arm));
                                if gap < clear {
                                    clear = gap;
                                    torso = (h, k, i, j, usize::from(own.4 > other.4));
                                }
                            }
                        }
                    }
                    for i in 0..2 {
                        for (j, p) in mine[i].iter().enumerate() {
                            for (l, q) in theirs[1 - i].iter().enumerate() {
                                let d = p.distance(*q);
                                if d < worst {
                                    worst = d;
                                    case = (h, k, j, l);
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!(
            "Sleeve separation {worst:0.4} at {case:?}, torso clearance {clear:0.4} at {torso:?}"
        );
        assert!(worst > 0.106 && clear > 1.0);
    }
    #[test]
    fn hands_and_eyes_share_one_exchange_without_a_duplicate_prop() {
        let mut errors = vec![];
        for action in [Act::Gift, Act::Hug, Act::Propose] {
            let mut worst = [0f32; 2];
            let mut bend = [0f32; 2];
            let mut where_ = [(0, 0, false, 0, 0); 2];
            for (a, h, b, k) in [
                (19, 100, 1, 1),
                (2, 24, 34, 100),
                (5, 45, 7, 95),
                (3, 1, 4, 98),
                (11, 6, 22, 94),
                (35, 21, 40, 95),
                (80, 97, 34, 5),
                (29, 54, 26, 49),
                (32, 100, 6, 12),
                (21, 96, 2, 61),
                (19, 3, 71, 100),
            ] {
                if b < 18 && action == Act::Propose {
                    continue;
                }
                let mut one = Profile::new(&mut Dice(28), a);
                one.look.height = h;
                let mut two = Profile::new(&mut Dice(31), b);
                two.look.height = k;
                let seen = [&one, &two];
                for d in [0.46, 0.56, 0.953, 1.079] {
                    if action == Act::Hug && d > 0.6 {
                        continue;
                    }
                    let gap = Pair::spacing(action, d, stature(&one), stature(&two));
                    for i in 0..=40 {
                        let phase = i as f32 / 40.;
                        let mut marks = vec![];
                        let mut owners = 0;
                        for (at, &bio) in seen.iter().enumerate() {
                            let pair = Pair {
                                action,
                                initiating: at == 0,
                                phase,
                                height: stature(bio),
                                other: stature(seen[1 - at]),
                                gap,
                            };
                            let scale = body_scale(bio);
                            let pose = Pose {
                                act: Some(action),
                                pair: Some(pair),
                                beat: phase * 25.,
                                ..Pose::default()
                            };
                            let mut m = Model::default();
                            m.offer(pair);
                            owners += usize::from(!m.parts.is_empty());
                            if let Some(p) = pair.parcel() {
                                marks.push(if at == 0 {
                                    p
                                } else {
                                    vec3(-p.x, p.y, gap - p.z)
                                });
                            }
                            let r = figure::rest(bio);
                            let frame = Stance::new(bio, &r, pose);
                            if pair.touching() < 0.999 || (action == Act::Propose && at == 1) {
                                continue;
                            }
                            for j in 0..2 {
                                let error = (frame.grip_point(&r, j, acting::SHAFT) * scale
                                    - pair.grips()[j])
                                    .length();
                                let axis = r.palm(j).y_axis;
                                let turn = (frame.joints[rig::HAND + j].turn * axis)
                                    .angle_between(frame.joints[rig::FORE + j].turn * axis);
                                assert!(error.is_finite() && turn.is_finite());
                                if error > worst[j] {
                                    worst[j] = error;
                                    where_[j] = (a, b, at == 0, (d * 100.) as usize, i);
                                }
                                bend[j] = bend[j].max(turn);
                            }
                        }
                        if action != Act::Hug {
                            assert_eq!(owners, 1);
                            assert!(marks[0].distance(marks[1]) < 0.0001);
                        }
                    }
                }
            }
            eprintln!("Exchange {action:?} error {worst:0.4?} at {where_:?} bend {bend:0.3?}");
            if worst.into_iter().any(|x| x >= 0.003) || bend.into_iter().any(|x| x >= 1.23) {
                errors.push(action)
            }
        }
        assert!(
            errors.is_empty(),
            "Missing hand contact or excessive wrist flexion for {errors:?}"
        );
    }
}
