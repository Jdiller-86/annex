//! A short prestressed viaduct with retaining walls on the approaches.
//! Dimensions are in the local frame of a 16 m deck section.
use super::*;
use crate::road::{Roads, interchange::Layout};

const STEEL: Vec3 = vec3(0.27, 0.345, 0.37);
const FASCIA: Vec3 = vec3(0.74, 0.73, 0.68);
const WHITE: Vec3 = vec3(0.87, 0.85, 0.78);
const AMBER: Vec3 = vec3(1., 0.68, 0.12);

// Keep the preview on the exact profile used at checkout. Bright edge
// lines keep the two levels legible, especially over existing pavement.
fn trace(out: &mut Batches, land: &Land, roads: &Roads, edge: Edge, tint: Vec3, fill: bool) {
    let [a, b] = roads.ends(edge);
    let side = (b - a).normalize().perp();
    link_sections(land, a, b, edge, |mut data, _, _| {
        data.scale[3] = 13.;
        // Bias the ramp down at a fork to keep the through route readable.
        let ramp = edge.part() == Some(Part::Ramp);
        data.origin[1] += data.scale[1] + if fill && ramp { 0.28 } else { 0.7 };
        data.scale[1] = 0.32;
        data.color[..3].copy_from_slice(&(tint * 0.66).to_array());
        if fill {
            out.add(Shape::Box, data);
        }
        let offset = side * (data.scale[2] * 0.5 - 0.66);
        for sign in [-1., 1.] {
            let mut line = data;
            line.origin[0] += offset.x * sign;
            line.origin[1] += 0.23;
            line.origin[2] += offset.y * sign;
            line.scale[2] = if fill { 1.32 } else { 1.6 };
            line.color[..3].copy_from_slice(&tint.to_array());
            out.add(Shape::Box, line);
        }
    });
}

pub(crate) fn preview_junction(out: &mut Batches, land: &Land, layout: &Layout, valid: bool) {
    let red = vec3(1., 0.36, 0.22);
    for &e in &layout.graph.edges {
        let tint = if !valid {
            red
        } else if e.part() == Some(Part::Ramp) {
            AMBER
        } else {
            PREVIEW
        };
        trace(out, land, &layout.graph, e, tint, true);
    }
    for tip in layout.ports() {
        let h = grade(land, tip);
        for (size, y, color) in [
            (16., h + 1.08, if valid { PREVIEW } else { red }),
            (8., h + 1.6, WHITE),
        ] {
            out.add(
                Shape::Tube,
                Instance::new(world(tip, y), vec3(size, 0.6, size), 0., 13., color, 0.),
            );
        }
    }
}

pub(crate) fn highlight_junction(
    out: &mut Batches,
    land: &Land,
    roads: &Roads,
    anchor: usize,
    color: Vec3,
) {
    for &edge in &roads.edges {
        if edge.junction.is_some_and(|m| m.anchor == anchor) {
            trace(out, land, roads, edge, color, false);
        }
    }
}

impl Scene {
    pub(super) fn flyover(&mut self, active: &Affected, land: &Land, deck: Instance, offset: f32) {
        if offset >= 144. {
            return;
        }
        let [x, base, z, yaw] = deck.origin;
        let [len, depth, width, _] = deck.scale;
        let center = vec2(x, z);
        let dir = Vec2::from_angle(yaw);
        let face = dir.perp();
        let y = base + depth;
        let slope = deck.color[3];
        let mut beam = |at: f32, bottom: f32, h: f32, w: f32, color, lod| {
            let mut data = Instance::new(
                world(center + face * at, y + bottom),
                vec3(len, h, w),
                yaw,
                7.1,
                color,
                slope,
            );
            data.tag = deck.tag;
            self.push(active, Shape::Box, data, lod);
        };
        if offset > 96. {
            // Bury the base of this wall below the lower end of the unit.
            beam(0., -6., 5.33, width - 1.04, CONCRETE, FAR);
        } else {
            for v in [-10., -4., 4., 10.] {
                beam(v, -1.51, 0.9, 0.46, STEEL, FAR);
                beam(v, -1.57, 0.16, 1.12, STEEL * 0.76, 1250.);
            }
        }
        for sign in [-1., 1.] {
            let edge = sign * (width * 0.5 - 0.16);
            beam(edge, -0.73, 1.61, 0.32, FASCIA, FAR);
            beam(edge, 0.88, 0.095, 0.42, STEEL, 1500.);
            beam(edge + sign * 0.16, -0.52, 0.16, 0.065, STEEL, 1000.);
        }
        let mut detail = |shape, at, height, scale, material, color, lod| {
            let mut data = Instance::new(
                world(center + face * at, height),
                scale,
                yaw,
                material,
                color,
                0.,
            );
            data.tag = deck.tag;
            self.push(active, shape, data, lod);
        };
        if offset < 16. {
            // Underslung fixtures sit directly below the inner beams and
            // leave the same headroom across the whole lower carriageway.
            for side in [-4., 4.] {
                detail(
                    Shape::Box,
                    side,
                    y - 1.71,
                    vec3(0.46, 0.17, 1.94),
                    0.,
                    STEEL,
                    750.,
                );
                detail(
                    Shape::Box,
                    side,
                    y - 1.76,
                    vec3(0.32, 0.06, 1.72),
                    12.,
                    WHITE,
                    750.,
                );
            }
        }
        if [24., 56., 88.].iter().any(|&d| (offset - d).abs() < 1.) {
            let top = y - 2.53;
            // A bent carries all four beams. Hold the two columns clear
            // of the street below and sink each footing into its own bank.
            detail(
                Shape::Box,
                0.,
                top,
                vec3(2.96, 1.19, 22.78),
                0.,
                CONCRETE,
                FAR,
            );
            for side in [-6.85, 6.85] {
                let ground = land.height(center + face * side) - 0.53;
                detail(
                    Shape::Tube,
                    side,
                    ground,
                    vec3(2.21, (top - ground + 0.15).max(0.2), 2.21),
                    0.,
                    FASCIA,
                    FAR,
                );
                detail(
                    Shape::Box,
                    side,
                    ground,
                    vec3(2.92, 0.92, 2.92),
                    0.,
                    CONCRETE,
                    1350.,
                );
                detail(
                    Shape::Box,
                    side,
                    top - 0.36,
                    vec3(2.45, 0.4, 3.57),
                    0.,
                    CONCRETE,
                    1500.,
                );
                for across in [-1.1, 1.1] {
                    detail(
                        Shape::Box,
                        side + across,
                        ground + 1.02,
                        vec3(0.32, 0.54, 0.047),
                        0.,
                        AMBER,
                        450.,
                    );
                }
            }
        }
        for sign in [-1., 1.] {
            detail(
                Shape::Box,
                sign * (width * 0.5 - 0.32),
                y + 0.56,
                vec3(0.18, 0.13, 0.05),
                0.,
                AMBER,
                500.,
            );
        }
        if [24., 88., 136.].iter().any(|&d| (offset - d).abs() < 1.) {
            // Twin lamps grow from the protected central barrier.
            detail(
                Shape::Tube,
                0.,
                y + 0.32,
                vec3(0.19, 9.12, 0.19),
                0.,
                STEEL,
                1350.,
            );
            detail(
                Shape::Box,
                0.,
                y + 9.21,
                vec3(0.18, 0.16, 6.91),
                0.,
                STEEL,
                1250.,
            );
            for sign in [-1., 1.] {
                detail(
                    Shape::Box,
                    sign * 3.41,
                    y + 9.08,
                    vec3(0.38, 0.25, 1.86),
                    0.,
                    STEEL,
                    1100.,
                );
                detail(
                    Shape::Box,
                    sign * 3.41,
                    y + 9.03,
                    vec3(0.33, 0.07, 1.69),
                    12.,
                    vec3(1., 0.91, 0.73),
                    1100.,
                );
            }
        }
    }

    pub(super) fn exit_sign(
        &mut self,
        active: &Affected,
        land: &Land,
        a: Vec2,
        b: Vec2,
        arms: &[(usize, usize)],
        roads: &Roads,
    ) {
        // The 64 m approach has four 16 m sections. Put the cantilever
        // over incoming lanes, 24 m before the ramp and clear of trucks.
        let forward = (a - b).normalize();
        let across = forward.perp();
        let p = a - forward * 24.;
        let height = |d| deck_level(land, p + forward * d, across * 13.);
        let h = (height(-8.) + height(8.)) * 0.5;
        let mast = p + across * 14.25;
        let foot = land.height(mast) - 0.53;
        let yaw = across.to_angle();
        self.push(
            active,
            Shape::Tube,
            Instance::new(
                world(mast, foot),
                vec3(0.44, h + 9.19 - foot, 0.44),
                yaw,
                0.,
                STEEL,
                0.,
            ),
            1200.,
        );
        let mut beam = |offset: f32, y: f32, depth: f32, size, color, slope| {
            self.push(
                active,
                Shape::Box,
                Instance::new(
                    world(p + across * offset - forward * depth, h + y),
                    size,
                    yaw,
                    7.1,
                    color,
                    slope,
                ),
                970.,
            );
        };
        beam(14.25, foot - h, 0., vec3(0.87, 1.23, 0.87), CONCRETE, 0.);
        for y in [7.13, 8.84] {
            beam(8.36, y, 0., vec3(12., 0.23, 0.28), STEEL, 0.);
        }
        beam(6.9, 6.57, 0.21, vec3(9., 3., 0.19), WHITE, 0.);
        beam(
            6.9,
            6.71,
            0.32,
            vec3(8.74, 2.73, 0.095),
            vec3(0.026, 0.38, 0.255),
            0.,
        );
        // Slope the strokes in the sign's own vertical plane. A one-sided
        // pair can have a left exit when approached from the opposite end.
        let right_exit = arms.iter().any(|&(i, id)| {
            roads.edges[id].part() == Some(Part::Ramp) && across.dot(roads.nodes[i] - a) > 0.
        });
        let side = if right_exit { 1. } else { -1. };
        let through = 6.9 - 1.87 * side;
        let turn = 6.9 + 1.64 * side;
        beam(through, 7.12, 0.4, vec3(0.23, 1.69, 0.075), WHITE, 0.);
        for sign in [-1., 1.] {
            beam(
                through + 0.36 * sign,
                8.43,
                0.4,
                vec3(0.81, 0.31, 0.075),
                WHITE,
                -sign,
            );
        }
        beam(turn, 7.83, 0.4, vec3(1.7, 0.325, 0.075), WHITE, side * 0.83);
        beam(
            turn + 0.46 * side,
            8.57,
            0.4,
            vec3(1.17, 0.23, 0.075),
            WHITE,
            0.,
        );
        beam(
            turn + 0.93 * side,
            7.58,
            0.4,
            vec3(0.23, 1.13, 0.075),
            WHITE,
            0.,
        );
        beam(turn, 6.63, 0.4, vec3(3.58, 0.26, 0.075), AMBER, 0.);
        beam(6.9, 9.55, 0.49, vec3(9.2, 0.1, 0.82), STEEL, 0.);
        for lane in [through, turn] {
            self.push(
                active,
                Shape::Box,
                Instance::new(
                    world(p + across * lane - forward * 0.72, h + 9.43),
                    vec3(0.32, 0.12, 1.8),
                    forward.to_angle(),
                    12.,
                    WHITE,
                    0.,
                ),
                920.,
            );
        }
    }

    // Ramps are ordered from the highway to the local road. Space lamps by
    // distance along the curve instead of restarting the pattern per chord.
    pub(super) fn ramp_lamps(
        &mut self,
        active: &Affected,
        land: &Land,
        roads: &Roads,
        first: usize,
        side: f32,
    ) {
        let mut to_lamp = 50.;
        for &e in &roads.edges[roads.section(first)] {
            let [a, b] = roads.ends(e);
            let len = a.distance(b);
            while to_lamp <= len {
                let u = (b - a) / len;
                let outward = u.perp() * side;
                let p = a + u * to_lamp;
                to_lamp += 43.;
                if !active.intersects(p, p, 9.) {
                    continue;
                }
                let post = p + outward * 6.12;
                let base = land.height(post) - 0.45;
                let top = grade(land, p) + 7.61;
                let yaw = u.to_angle();
                for (at, y, size, material, color) in [
                    (post, base, vec3(0.145, top - base, 0.145), 0., STEEL),
                    (
                        post - outward * 1.28,
                        top - 0.14,
                        vec3(0.15, 0.15, 2.72),
                        0.,
                        STEEL,
                    ),
                    (
                        post - outward * 2.27,
                        top - 0.26,
                        vec3(0.35, 0.18, 1.51),
                        12.,
                        WHITE,
                    ),
                ] {
                    self.push(
                        active,
                        Shape::Box,
                        Instance::new(world(at, y), size, yaw, material, color, 0.),
                        870.,
                    );
                }
            }
            to_lamp -= len;
        }
    }

    pub(super) fn ramp_detail(
        &mut self,
        active: &Affected,
        deck: &mut Instance,
        ends: &[roads::Approach; 2],
        distance: [f32; 2],
        outside: Option<f32>,
    ) {
        // Both kerbs are cut past the end of the section. Keep the lane
        // paint, including the crossing at the street end of each slip.
        deck.color[2] = ((deck.color[2] as u32 & !0x7fff8) | (126 << 3) | (126 << 11)) as f32;
        if outside.is_some() {
            // Set the slip just under the mainline at the overlap so that
            // neither its median nor the through markings are overwritten.
            // The ramp traffic starts beyond that overlap.
            let down = |d: f32| 0.11 * ((42. - d) / 18.).clamp(0., 1.);
            let left = down(distance[0]);
            let right = down(distance[0] + deck.scale[0]);
            deck.origin[1] -= (left + right) * 0.5;
            deck.color[3] += (left - right) / deck.scale[0];
        }
        let [x, base, z, yaw] = deck.origin;
        let [len, depth, width, _] = deck.scale;
        let axis = Vec2::from_angle(yaw);
        let slope = deck.color[3];
        let inset = width * 0.5 - 1.09;
        if let Some(side) = outside {
            // Diagonal bars in the triangular shoulder where the slip
            // emerges from the highway. Follow the same 52 by 24 m taper
            // and shear each stripe by its projection onto the deck.
            let outward = axis.perp() * side;
            let across = (outward + axis * 0.52).normalize();
            let throat = 52f32.hypot(24.);
            for d in [33., 35.5, 38., 40.5] {
                let local = d - distance[0];
                if !(0. ..len - 0.035).contains(&local) {
                    continue;
                }
                let start = (13.3 * throat - 24. * d) / 52.;
                let run = (d - 30.) * 0.31;
                let x_offset = local - len * 0.5 + 0.26 * run;
                let pos = vec2(x, z) + axis * x_offset + outward * (start + 0.5 * run);
                let h = base + depth + slope * x_offset;
                let mut stripe = Instance::new(
                    world(pos, h + 0.012),
                    vec3(run, 0.018, 0.26),
                    across.to_angle(),
                    7.1,
                    WHITE,
                    slope * across.dot(axis),
                );
                stripe.tag = deck.tag;
                self.push(active, Shape::Box, stripe, 660.);
            }
        }
        for side in [-1., 1.] {
            // Miter both edge stripes at the same bisector as the road
            // corner. A chord's outside stripe must run past its endpoint.
            let [a, b] = [0, 1].map(|i| {
                if i == 0 && outside == Some(side) {
                    // The outside stripe separates from the highway well
                    // before the inner stripe reaches the point of the fork.
                    (22.6 - distance[i]).max(0.)
                } else if distance[i] < 0. && ends[i].paint < 0. {
                    let [left, right] = ends[i].corners;
                    (right - left) * side * inset / (width * 0.5)
                } else {
                    (deck.color[i] + 0.2).max(0.)
                }
            });
            let run = len - a - b;
            if run < 0.2 {
                continue;
            }
            let mid = vec2(x, z) + axis * (a - b) * 0.5;
            let y = base + depth + (a - b) * 0.5 * slope;
            let p = mid + axis.perp() * inset * side;
            let mut paint = Instance::new(
                world(p, y + 0.009),
                vec3(run + 0.08, 0.014, 0.165),
                yaw,
                7.1,
                WHITE,
                slope,
            );
            paint.tag = deck.tag;
            self.push(active, Shape::Box, paint, 720.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::road::interchange::{Design, Layout};

    #[test]
    fn interchange_girders_and_piers_clear_the_full_width_of_the_lower_highway() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        for dir in [Vec2::X, Vec2::Y] {
            city.road(&land, &[[-dir * 300., dir * 300.]], RoadKind::Highway)
                .unwrap();
        }
        let baseline = city.clone();
        let mut scene = Scene::grow(&land);
        scene.rebuild(&baseline, &land);
        let layout = Layout::at(&city.roads, Design::Overpass, Vec2::ZERO, Vec2::ZERO, true);
        layout.build(&mut city, &land).unwrap();
        scene.edit(&city, &land, &baseline);
        let id = |part| {
            crate::overlay::ROADS
                + city
                    .roads
                    .edges
                    .iter()
                    .position(|e| e.part() == Some(part))
                    .unwrap() as u32
        };
        let lower = id(Part::Lower);
        let upper = id(Part::Main(Design::Overpass));
        let mut roadway = f32::NEG_INFINITY;
        let mut bottom = f32::INFINITY;
        let mut columns = 0;
        let mut median = 0;
        for p in scene.chunks.iter().flat_map(|c| &c.parts) {
            let [x, y, z, _] = p.data.origin;
            let [len, h, w, k] = p.data.scale;
            let rise = p.data.color[3].abs() * len * 0.5;
            if p.data.tag == lower && k == 7. && z.abs() - len * 0.5 < 13. {
                roadway = roadway.max(y + h + rise);
            }
            if p.data.tag != upper {
                continue;
            }
            if p.shape == Shape::Tube && w > 1. {
                assert!(x.abs() - len * 0.5 > 18.);
                columns += 1;
            }
            if k == 7.1 && w == 0.46 && z.abs() < 0.01 {
                median += 1;
            }
            if x.abs() - len * 0.5 < 13. {
                bottom = bottom.min(y - if k == 7.1 || k == 7. { rise } else { 0. });
            }
        }
        assert_eq!(columns, 12);
        assert!(median >= 18);
        assert!(
            (6.2..8.7).contains(&(bottom - roadway)),
            "clearance {}",
            bottom - roadway
        );
        scene.edit(&baseline, &land, &city);
        assert!(
            !scene
                .chunks
                .iter()
                .flat_map(|c| &c.parts)
                .any(|p| p.shape == Shape::Tube && p.data.scale[0] == 2.21)
        );
    }
}
