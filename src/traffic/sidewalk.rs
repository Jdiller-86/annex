//! Street life is an analytic sample of occupied frontage on each block.
//! There is no roster, schedule, pathfinding, or effect on simulation state.
use super::*;
use glam::{Vec3, vec2};
use std::f32::consts::{PI, TAU};

// The paved strip is 1.55 m wide, with lamp posts 1.436 m in from
// the edge. Keep room for two sets of shoulders and the stride sway.
const RADIUS: f32 = 0.36;
const INSET: f32 = 0.68;
const TURN: f32 = PI * RADIUS;
const RANGE: f32 = 219.;
const DETAIL: f32 = 68.;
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

#[cfg_attr(test, derive(Debug, PartialEq))]
pub(super) struct Sidewalk {
    start: f32,
    run: f32,
    offset: f32,
    seed: u32,
}

impl Sidewalk {
    pub fn new(kind: RoadKind, clearances: [f32; 2], length: f32, seed: u32) -> Option<Self> {
        let [start, end] = clearances.map(|w| w + 6.6);
        let run = length - start - end;
        (kind != RoadKind::Highway && run >= 10.).then_some(Self {
            start,
            run,
            offset: kind.width() * 0.5 - INSET,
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
        let slots = (period / 7.4).floor().max(1.);
        let gap = period / slots;
        let heading = segment.u.to_angle() + FRAC_PI_2;
        for sign in [-1., 1.] {
            let key = hash(self.seed ^ if sign > 0. { 0x35d9 } else { 0x766c });
            // Avoid moving the whole crowd when a new shop opens. Add fewer
            // samples on quieter blocks using a fixed, independently keyed grid.
            let speed = 1.18 + 0.3 * random(key ^ 671);
            let shift = clock * speed + period * random(key ^ 47);
            for i in 0..slots as u32 {
                let id = hash(key ^ i);
                if random(id ^ 0x76) * spacing > gap {
                    continue;
                }
                // Vary each stride speed gently without overtaking or
                // sliding the planted foot. Both the rig and path use d.
                let pace = 0.23 * (clock * 0.47 + TAU * random(id ^ 17)).sin();
                let d = shift + (i as f32 + 0.72 * random(id)) * gap + pace;
                let (xy, angle) = self.sample(d);
                let offset = sign * self.offset + xy.y;
                let p = segment.a + segment.u * xy.x + segment.u.perp() * offset;
                let height = segment.elevation(xy.x).0;
                let origin = world(p, height + 0.015);
                let distance = view.lens.distance_squared(origin);
                if distance > RANGE * RANGE {
                    continue;
                }
                // The close rig can reach above the head with an umbrella.
                let close = distance < DETAIL * DETAIL;
                let (center, radius) = if close { (1.1, 1.25) } else { (0.92, 1.2) };
                if !view.visible(origin + Vec3::Y * center, radius) {
                    continue;
                }
                let scale = 0.895 + 0.205 * random(id ^ 185);
                // When the camera shares the footway, dissolve a walker
                // before the near plane cuts through their head. Reuse
                // the shader's coverage fade for the body and pack.
                let lod_end = if distance < 25. {
                    let head = origin + Vec3::Y * (1.58 * scale);
                    let fade = 3. * (view.lens.distance_squared(head) - 1.75 * 1.75);
                    if fade <= 0. {
                        continue;
                    }
                    fade
                } else {
                    RANGE
                };
                let width = (scale * (0.905 + random(id ^ 186) * 0.225)).min(1.11);
                let coat = rgb(COATS[id as usize % COATS.len()]) * (0.82 + random(id ^ 181) * 0.26);
                let phase = (d / (scale * 1.24) + random(id ^ 179)).rem_euclid(1.);
                let yaw = heading + angle;
                let style = (hash(id ^ 0x3ce1) % 256) as f32;
                let mut part = Instance::new(
                    origin,
                    vec3(width, scale, scale),
                    yaw,
                    18.,
                    coat,
                    style + phase.min(0.99997),
                );
                part.lod_end = lod_end;
                if close {
                    // Walkers have no parcel ID. Share one distance fade across
                    // the hand, canopy, clothing and their moving shadow.
                    part.tag = smooth(DETAIL * DETAIL, 46. * 46., distance).to_bits();
                }
                out.add(Shape::Pedestrian, part);
                if distance < 55. * 55. && random(id ^ 0xe25) < 0.24 {
                    Self::pack(&part, id, out);
                }
            }
        }
    }

    // Close-up daypacks share the box batch. Match the rig's torso sway
    // and bob in world.wgsl so the straps stay on the shoulders.
    fn pack(person: &Instance, id: u32, out: &mut Batches) {
        let [x, y, z, yaw] = person.origin;
        let [w, h, _, _] = person.scale;
        let right = Vec2::from_angle(yaw);
        let swing = (TAU * person.color[3].fract()).sin();
        let bob = 0.052 * swing * swing - 0.072;
        let cloth =
            rgb([[55, 66, 76], [129, 80, 47], [62, 82, 73], [72, 50, 62]][(id >> 9) as usize % 4]);
        let mut piece = |p: Vec3, size: Vec3, light: f32| {
            let q = right * ((p.x + 0.016 * swing * (p.y - 0.28)) * w) + right.perp() * (p.z * h);
            let mut part = Instance::new(
                vec3(x + q.x, y + (p.y + bob) * h, z + q.y),
                size * vec3(w, h, h),
                yaw,
                0.,
                cloth * light,
                0.,
            );
            part.lod_end = person.lod_end.min(55.);
            out.add(Shape::Box, part);
        };
        piece(vec3(0., 1.025, 0.131), vec3(0.269, 0.348, 0.161), 1.);
        piece(vec3(0., 1.057, 0.226), vec3(0.218, 0.136, 0.048), 0.86);
        piece(vec3(0., 1.321, 0.15), vec3(0.278, 0.054, 0.141), 1.18);
        for side in [-0.112, 0.112] {
            piece(vec3(side, 1.367, 0.066), vec3(0.038, 0.081, 0.077), 0.72);
            piece(vec3(side, 1.432, -0.032), vec3(0.038, 0.026, 0.183), 0.72);
            piece(vec3(side, 1.153, -0.12), vec3(0.038, 0.293, 0.033), 0.72);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        architecture,
        city::{Brush, Zone},
    };

    #[test]
    fn sloped_frontages_meet_the_deck_but_leave_both_walking_lanes_clear() {
        let land = Land::generate(1764);
        let center = vec2(-704., -288.);
        for (kind, angle) in [(RoadKind::Avenue, 0.), (RoadKind::Street, 0.61)] {
            let axis = Vec2::from_angle(angle);
            let mut city = City::empty(land.seed);
            city.road(&land, &[[center - axis * 64., center + axis * 64.]], kind)
                .unwrap();
            let edge = kind.width() * 0.5;
            let walk = Sidewalk::new(kind, [edge; 2], 128., 1).unwrap();
            // The widest shoe reaches (0.088 + 0.067) * 1.11 m from the walker.
            let shoes = walk.offset + RADIUS + 0.18;
            for (side, service, zone) in [
                (-1., Service::Bus, Zone::Commerce),
                (1., Service::Metro, Zone::Industry),
            ] {
                let normal = axis.perp() * side;
                let front = center - axis * 16.;
                city.place(&land, front + normal * 3., service).unwrap();
                let at = front + normal * (edge + 9.);
                city.zone(&land, Brush { a: at, b: at }, zone, 2).unwrap();
                let lot = city.lots.last_mut().unwrap();
                lot.stage = 2;
                let mut parts = Vec::new();
                architecture::develop(&land, lot, &mut parts);
                let pad = parts[0].data;
                let apron = parts.iter().find(|p| p.data.scale[3] == 11.1).unwrap().data;
                let [x, y, z, _] = apron.origin;
                let [_, h, depth, _] = apron.scale;
                let start = (vec2(x, z) - front).dot(normal) - depth * 0.5;
                let end = lot.parcel.pos.distance(lot.parcel.front) - lot.parcel.size.y * 0.5;
                assert!(
                    start > shoes && start < edge,
                    "{kind:?} {side}: {start} vs {shoes}..{edge}"
                );
                assert!(start + depth > end);
                let rise = apron.color[3] * depth * 0.5;
                let front_height = y + h - rise;
                let curb = crate::road::grade(&land, lot.parcel.front);
                assert!((front_height - curb).abs() < 0.035);
                assert!((y + h + rise - pad.origin[1] - pad.scale[1]).abs() < 0.02);

                // The front of the raised landing must sit in the sloping fill.
                parts.clear();
                let site = city.sites.last().unwrap();
                architecture::facility(&land, site, &mut parts);
                let slab = parts[0].data;
                let [x, base, z, _] = slab.origin;
                let lip = (vec2(x, z) - front).dot(normal) - slab.scale[2] * 0.5;
                let landing = base + slab.scale[1];
                let support = front_height + (lip - start) * apron.color[3];
                assert!(lip >= edge && lip + slab.scale[2] < start + depth);
                assert!(base < support && support < landing);
                let boarding_height = crate::road::grade(&land, site.parcel.front) + 0.09;
                assert!(landing >= boarding_height - 0.001);
            }
        }
    }

    #[test]
    fn wide_verges_and_driveways_reach_the_downhill_sidewalk() {
        // The last farm on the far bank has a drop of over a metre along its frontage.
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        let a = vec2(1664., 1152.);
        city.road(&land, &[[a, a + Vec2::X * 608.]], RoadKind::Street)
            .unwrap();
        let p = vec2(2228., 1112.);
        city.zone(&land, Brush { a: p, b: p }, Zone::Farm, 3)
            .unwrap();
        city.lots[0].stage = 3;
        let traffic = Traffic::new(&city, &land, &Simulation::new(&city, &land));
        let segment = &traffic.lines[0].segments[0];
        let mut parts = Vec::new();
        architecture::develop(&land, &city.lots[0], &mut parts);
        for material in [10.1, 11.1] {
            let ramp = parts
                .iter()
                .find(|p| p.data.scale[3] == material)
                .unwrap()
                .data;
            let [x, y, z, _] = ramp.origin;
            let [width, _, depth, _] = ramp.scale;
            let bottom = y - ramp.color[3] * depth * 0.5;
            for side in [-0.5, 0.5] {
                let corner = vec2(x + side * width, z);
                let (deck, _) = segment.elevation((corner - segment.a).dot(segment.u));
                assert!(bottom < deck, "gap under {material}: {}", bottom - deck);
            }
        }
    }

    #[test]
    fn pavement_flow_is_continuous_at_both_corners() {
        assert!(Sidewalk::new(RoadKind::Highway, [5., 13.], 120., 1).is_none());
        for kind in [RoadKind::Street, RoadKind::Avenue] {
            let walk = Sidewalk::new(kind, [5., 9.], 96., 4).unwrap();
            let mut previous = walk.sample(0.).0;
            for i in 1..32000 {
                let (p, yaw) = walk.sample(0.01 * i as f32);
                assert!(p.x > 10. && p.x < 81.);
                assert!(p.y.abs() <= RADIUS);
                let delta = p - previous;
                assert!(delta.length() < 0.0101);
                assert!(delta.dot(Vec2::from_angle(yaw)) > 0.0099);
                previous = p;
            }
        }
    }
}
