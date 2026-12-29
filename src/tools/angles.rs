//! Show the actual turn at each end of a proposed road. Ground geometry
//! determines the angle, even when looking along the street in perspective.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Angle {
    pub at: Vec2,
    pub base: Vec2,
    pub sweep: f32,
    pub bearing: bool,
}

impl Angle {
    pub fn degrees(self) -> f32 {
        let d = self.sweep.to_degrees();
        if self.bearing {
            d.rem_euclid(360.)
        } else {
            d.abs()
        }
    }
}

fn from_connection(roads: &road::Roads, at: Vec2, line: Vec2) -> Option<Angle> {
    let mut best = None;
    for &edge in &roads.edges {
        let [a, b] = roads.ends(edge);
        if (a.min(b) - at).max_element() > 0.45
            || (at - a.max(b)).max_element() > 0.45
            || road::distance(at, a, b) > 0.45
        {
            continue;
        }
        for arm in [a - at, b - at] {
            if arm.length_squared() < 0.45 * 0.45 {
                continue;
            }
            let base = arm.normalize();
            let sweep = base.angle_to(line);
            if best.is_none_or(|v: Angle| v.sweep.abs() > sweep.abs()) {
                best = Some(Angle {
                    at,
                    base,
                    sweep,
                    bearing: false,
                });
            }
        }
    }
    best
}

impl Game {
    pub(crate) fn road_angles(&self) -> [Option<Angle>; 2] {
        let Tool::Road(kind) = self.tools.current else {
            return [None; 2];
        };
        if self.tools.curve.is_none() && self.tools.drag.is_none() {
            return [None; 2];
        }
        let Some(cursor) = self.target_world(self.window) else {
            return [None; 2];
        };
        let tip = self.snapped(cursor);
        let lines = self.road_lines(self.tools.drag, tip, kind);
        let (Some(&[a, b]), Some(&[c, d])) = (lines.first(), lines.last()) else {
            return [None; 2];
        };
        if self.tools.stroke_for(kind) == Stroke::Blocks {
            return [
                Some(Angle {
                    at: a,
                    base: (b - a).normalize(),
                    sweep: std::f32::consts::FRAC_PI_2,
                    bearing: false,
                }),
                None,
            ];
        }
        let direction = (b - a).normalize_or_zero();
        let start = from_connection(&self.city.roads, a, direction).unwrap_or(Angle {
            at: a,
            base: -Vec2::Y,
            sweep: (-Vec2::Y).angle_to(direction),
            bearing: true,
        });
        let end = from_connection(&self.city.roads, d, c - d);
        [Some(start), end]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grades_are_measured_against_real_arms_and_reversed_curves() {
        let mut roads = road::Roads::default();
        let origin = vec2(16., 32.);
        for angle in [0., 0.83, -1.17] {
            let axis = Vec2::from_angle(angle);
            roads.build(&[[origin - axis * 100., origin]], RoadKind::Street);
            for turn in [30., 45., 90., 125., 180.] {
                let outgoing = (-axis).rotate(Vec2::from_angle(f32::to_radians(turn)));
                let read = from_connection(&roads, origin, outgoing).unwrap();
                assert!((read.degrees() - turn).abs() < 0.01, "{read:?}");
            }
            let tee = from_connection(&roads, origin - axis * 30., axis.perp()).unwrap();
            assert!((tee.degrees() - 90.).abs() < 0.001);
            assert!(from_connection(&roads, origin + axis.perp() * 4., axis).is_none());
            roads = Default::default();
        }
    }
}
