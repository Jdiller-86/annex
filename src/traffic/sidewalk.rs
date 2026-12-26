//! Street life is an analytic sample of occupied frontage on each block.
//! There is no roster, schedule, pathfinding, or effect on simulation state.
use super::*;
use glam::vec2;
use std::f32::consts::PI;

const RADIUS: f32 = 0.33;
const TURN: f32 = PI * RADIUS;
const RANGE: f32 = 219.;
const COATS: [[u8; 3]; 14] = [
    [188, 84, 58],
    [32, 74, 94],
    [176, 133, 72],
    [100, 121, 110],
    [76, 89, 133],
    [217, 209, 196],
    [164, 149, 129],
    [73, 74, 78],
    [133, 54, 67],
    [49, 90, 88],
    [77, 104, 116],
    [123, 102, 127],
    [169, 188, 190],
    [42, 52, 68],
];

pub(super) struct Sidewalk {
    start: f32,
    run: f32,
    offset: f32,
    seed: u32,
}

impl Sidewalk {
    pub fn new(kind: RoadKind, widths: [f32; 2], length: f32, seed: u32) -> Option<Self> {
        let [start, end] = widths.map(|w| w * 0.5 + 6.6);
        let run = length - start - end;
        (kind != RoadKind::Highway && run >= 10.).then_some(Self {
            start,
            run,
            offset: kind.width() * 0.5 - 0.74,
            seed,
        })
    }
    // Parallel footways turn back at each corner. No one steps through traffic.
    fn sample(&self, d: f32) -> (Vec2, f32) {
        let half = self.run + TURN;
        let t = d.rem_euclid(half * 2.);
        let (offset, a) = if t < self.run {
            (vec2(t, -RADIUS), 0.)
        } else if t < half {
            let a = (t - self.run) / RADIUS;
            (vec2(self.run + RADIUS * a.sin(), -RADIUS * a.cos()), a)
        } else if t < half + self.run {
            (vec2(half + self.run - t, RADIUS), PI)
        } else {
            let a = (t - half - self.run) / RADIUS;
            (vec2(-RADIUS * a.sin(), RADIUS * a.cos()), PI + a)
        };
        (offset + vec2(self.start, 0.), a)
    }
    pub fn draw(
        &self,
        segment: &Segment,
        clock: f32,
        activity: f32,
        view: &View,
        out: &mut Batches,
    ) {
        if activity < 1. {
            return;
        }
        let spacing = (135. / (activity.sqrt() + 0.8)).clamp(9., 54.);
        let period = 2. * (self.run + TURN);
        for sign in [-1., 1.] {
            let key = hash(self.seed ^ if sign > 0. { 0x35d9 } else { 0x766c });
            // Avoid moving the whole crowd when a new shop opens. Add fewer
            // samples on quieter blocks using a fixed, independently keyed grid.
            let slots = (period / 7.4).floor().max(1.);
            let gap = period / slots;
            let speed = 1.18 + 0.3 * random(key ^ 671);
            let shift = clock * speed + period * random(key ^ 47);
            for i in 0..slots as u32 {
                let id = hash(key ^ i);
                if random(id ^ 0x76) * spacing > gap {
                    continue;
                }
                let d = shift + (i as f32 + 0.76 * random(id)) * gap;
                let (xy, angle) = self.sample(d);
                let offset = sign * self.offset + xy.y;
                let p = segment.a + segment.u * xy.x + segment.u.perp() * offset;
                let height = segment.elevation(xy.x).0;
                let origin = world(p, height + 0.015);
                if view.eye.distance_squared(origin) > RANGE * RANGE || !view.visible(origin, 2.) {
                    continue;
                }
                let scale = 0.91 + 0.17 * random(id ^ 185);
                let width = scale * (0.92 + random(id ^ 186) * 0.18);
                let coat = rgb(COATS[id as usize % COATS.len()]);
                let distance = d / (scale * 1.24) + random(id ^ 179);
                let mut part = Instance::new(
                    origin,
                    vec3(width, scale, scale),
                    segment.u.to_angle() + FRAC_PI_2 + angle,
                    18.,
                    coat,
                    (id % 256) as f32 + distance.fract(),
                );
                part.lod_end = RANGE;
                out.add(Shape::Pedestrian, part);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pavement_flow_is_continuous_at_both_corners() {
        assert!(Sidewalk::new(RoadKind::Highway, [10., 26.], 120., 1).is_none());
        for kind in [RoadKind::Street, RoadKind::Avenue] {
            let walk = Sidewalk::new(kind, [10., 18.], 96., 4).unwrap();
            let mut previous = walk.sample(0.).0;
            for i in 1..32000 {
                let (p, yaw) = walk.sample(0.01 * i as f32);
                assert!(p.x > 10. && p.x < 81.);
                assert!(p.y.abs() < 0.331);
                let delta = p - previous;
                assert!(delta.length() < 0.0101);
                assert!(delta.dot(Vec2::from_angle(yaw)) > 0.0099);
                previous = p;
            }
        }
    }
}
