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
        data.origin[1] += data.scale[1] + 0.54;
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

pub(super) fn lift(offset: f32) -> f32 {
    // Leave the first 48 m beside each ramp at grade. The central 32 m
    // clears even a six-lane lower road; no piers in that reservation.
    let t = (144. - offset).clamp(0., 128.);
    // Two short vertical curves ease into a steady 8.26% climb.
    let transition = |x: f32| x * x / 32.;
    (match t {
        d if d < 16. => transition(d),
        d if d > 112. => 112. - transition(128. - d),
        d => d - 8.,
    }) * (9.25 / 112.)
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

    pub(super) fn ramp_lines(&mut self, active: &Affected, deck: Instance) {
        let [x, base, z, yaw] = deck.origin;
        let [len, depth, width, _] = deck.scale;
        let axis = Vec2::from_angle(yaw);
        let [a, b] = [deck.color[0], deck.color[1]].map(|d| (d + 0.2).max(0.));
        let run = len - a - b;
        if run < 0.2 {
            return;
        }
        let slope = deck.color[3];
        let mid = vec2(x, z) + axis * (a - b) * 0.5;
        let y = base + depth + (a - b) * 0.5 * slope;
        for side in [-1., 1.] {
            let p = mid + axis.perp() * (width * 0.5 - 1.09) * side;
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
