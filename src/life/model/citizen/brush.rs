//! The tip, brush grip and camera target all belong to the same physical
//! sheet of paper or canvas. Authored positions are in metres.
use super::*;

#[derive(Clone, Copy)]
pub(in crate::life) struct Canvas {
    pub center: Vec3,
    pub table: bool,
    pub width: f32,
    pub progress: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Painting {
    pub grips: [Vec3; 2],
    tip: Vec3,
    dye: Paint,
}
impl Canvas {
    /// Placement and tilt must agree with the woodwork in furniture::study
    /// and the children's sheet in furniture::tables.
    pub fn surface(table: bool, scale: Vec3) -> Vec3 {
        if table {
            return vec3(0.02, 0.568, 0.1) * scale;
        }
        let pitch = Quat::from_rotation_x(-0.14);
        let center = vec3(0., 0.74, 0.12) + pitch * vec3(0., 0.45, 0.013);
        center * scale + pitch * Vec3::Z * (0.004 * scale.z)
    }
    pub fn posture(table: bool, scale: Vec3, height: f32, progress: f32) -> Self {
        let center = Self::surface(table, scale);
        let x = if table { 0.1 } else { 0.067 };
        let reach = if table {
            0.53 * height + 0.026
        } else {
            0.459 * height + 0.069
        };
        Self {
            center: vec3(x * height, center.y, reach),
            table,
            width: scale.x,
            progress,
        }
    }

    pub fn aim(self, k: f32) -> Vec3 {
        if self.table {
            return self.center;
        }
        let y = (1.208 * k).clamp(0.917, 1.336);
        let dy = y - self.center.y;
        self.center + vec3(0., dy, dy * 0.14f32.tan())
    }

    pub(super) fn stroke(self, t: f32, strong: Vec3) -> Painting {
        let k = strong.y;
        let tap = 0.5 + 0.5 * (t * 1.63).cos();
        let sweep = (t * 0.41).sin();
        let sway = (t * 0.37).cos();
        let off = 0.013 * tap.powi(4);
        let lift = self.aim(k);
        let stroke = if self.table {
            vec3(
                (0.047 * sweep + 0.026 * (1.84 * t).cos()) * self.width,
                off,
                0.037 * sway + 0.017 * (t * 2.).sin(),
            )
        } else {
            let high = (0.085 * sway + 0.033 * (t * 1.73).sin()) * k;
            vec3(
                (0.083 * sweep + 0.045 * (1.82 * t).cos()) * self.width,
                high,
                high * 0.14f32.tan() - off,
            )
        };
        let tip = lift + stroke;
        let axis = if self.table {
            vec3(-0.21 + 0.14 * tap, -0.89, 0.43)
        } else {
            vec3(-0.39 + 0.17 * sweep, 0.42 + 0.13 * sway, 0.87)
        };
        let brush = tip - axis.normalize() * if self.table { 0.101 * k } else { 0.156 * k };
        let palette = if self.table {
            vec3(
                -0.158 * k,
                self.center.y + 0.037 * k,
                self.center.z - 0.097 * k,
            )
        } else {
            vec3(-0.139, 1.112 + 0.012 * (0.67 * t).cos(), 0.301) * strong
        };
        let dye = finish([27, 25, 4, 10, 28, 24][((self.progress * 36.) as usize) % 6]);
        Painting {
            tip,
            dye,
            grips: [palette, brush],
        }
    }
}

impl Model {
    pub(super) fn painting(&mut self, rest: &rig::Rest, stance: &Stance, pose: Pose, scale: Vec3) {
        let Some(canvas) = pose.canvas else { return };
        let stroke = canvas.stroke(pose.beat, scale);
        let k = scale.x;
        let grip = |i| stance.grip_point(rest, i, acting::SHAFT) * scale;
        if !canvas.table {
            // Oval beech palette. The thumb sits on the near edge.
            let center = grip(0) + vec3(-0.058, 0.002, 0.034) * k;
            self.part(Solid::Drum, center, [0.242 * k, 0.011 * k, 0.173 * k], OAK);
            for (j, colour) in [27, 25, 4, 10, 28, 24].into_iter().enumerate() {
                let a = 1.28 + j as f32 * 0.69;
                let at = center + vec3(0.090 * a.cos(), 0.008, 0.059 * a.sin()) * k;
                self.part(
                    Solid::Orb,
                    at,
                    [0.029 * k, 0.01 * k, 0.019 * k],
                    finish(colour).kind(4),
                );
                self.part(
                    Solid::Orb,
                    at + vec3(0.007, 0.001, 0.005) * k,
                    [0.016 * k, 0.012 * k, 0.011 * k],
                    finish(colour).kind(4),
                );
            }
        }
        let tip = stroke.tip;
        let hand = grip(1);
        let direction = (hand - tip).normalize_or(-Vec3::Z);
        if canvas.table {
            let end = hand + direction * 0.053 * k;
            self.span(
                Solid::Drum,
                tip + direction * 0.009 * k,
                end,
                0.014 * k,
                0.014 * k,
                stroke.dye,
            );
            self.span(
                Solid::Limb,
                tip,
                tip + direction * 0.014 * k,
                0.011 * k,
                0.011 * k,
                stroke.dye,
            );
            self.span(
                Solid::Drum,
                end - direction * 0.034 * k,
                end - direction * 0.018 * k,
                0.0147 * k,
                0.0147 * k,
                WHITE,
            );
        } else {
            let at = |d: f32| tip + direction * (d * k);
            self.span(
                Solid::Drum,
                at(0.039),
                hand + direction * 0.081 * k,
                0.012 * k,
                0.012 * k,
                WALNUT,
            );
            self.span(
                Solid::Drum,
                at(0.023),
                at(0.058),
                0.017 * k,
                0.017 * k,
                CHROME,
            );
            self.span(
                Solid::Limb,
                tip,
                at(0.03),
                0.019 * k,
                0.013 * k,
                Paint(0xd9a363, 0),
            );
            self.span(
                Solid::Drum,
                tip,
                at(0.011),
                0.016 * k,
                0.012 * k,
                stroke.dye.kind(4),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stroke_lands_on_the_page_and_both_grips_fit_the_painter() {
        let mut failures = vec![];
        for table in [false, true] {
            let mut worst = [0f32; 2];
            let mut turn = [0f32; 2];
            let mut witness = [(0, 0, 0); 2];
            let mut count = 0;
            for (seed, age, height) in [
                (1, 6, 16),
                (2, 8, 61),
                (3, 14, 85),
                (4, 22, 94),
                (5, 35, 34),
                (6, 67, 10),
            ] {
                let mut p = Profile::new(&mut Dice(seed), age);
                p.look.height = height;
                let r = figure::rest(&p);
                let scale = body_scale(&p);
                for (width, depth) in [(80, 106), (100, 100), (127, 90)] {
                    let frame = vec3(width as f32 * 0.01, 1., depth as f32 * 0.01);
                    let paper = Canvas::posture(table, frame, scale.y, 0.71);
                    for tick in 0..172 {
                        let pose = Pose {
                            item: Some(if table { Form::Drawing } else { Form::Easel }),
                            canvas: Some(paper),
                            act: Some(Act::Paint),
                            beat: tick as f32 * 0.167,
                            ..Default::default()
                        };
                        let s = Stance::new(&p, &r, pose);
                        let art = paper.stroke(pose.beat, scale);
                        let delta = art.tip - paper.center;
                        let clearance = if table {
                            assert!(
                                delta.x.abs() <= 0.10 * frame.x && delta.z.abs() <= 0.085 * frame.z
                            );
                            delta.y
                        } else {
                            assert!(delta.x.abs() <= 0.327 * frame.x && delta.y.abs() < 0.434);
                            delta.y * 0.14f32.tan() - delta.z
                        };
                        assert!((-0.0001..=0.014).contains(&clearance));
                        count += usize::from(clearance < 0.0005);
                        for hand in 0..2 {
                            let miss = (s.grip_point(&r, hand, acting::SHAFT) * scale
                                - art.grips[hand])
                                .length();
                            let axis = r.palm(hand).y_axis;
                            let bend = (s.joints[rig::HAND + hand].turn * axis)
                                .angle_between(s.joints[rig::FORE + hand].turn * axis);
                            assert!(bend.is_finite() && miss.is_finite());
                            turn[hand] = turn[hand].max(bend);
                            if miss > worst[hand] {
                                worst[hand] = miss;
                                witness[hand] = (age, width, tick);
                            }
                        }
                    }
                }
            }
            eprintln!(
                "Drawing table {table} worst {worst:0.4?} bend {turn:0.3?} at {witness:?} strokes {count}"
            );
            if count < 1000 || worst.iter().any(|m| *m > 0.003) || turn.iter().any(|a| *a > 1.23) {
                failures.push(table);
            }
        }
        assert!(failures.is_empty(), "Grip at tabletop={failures:?}");
    }
}
