//! Direction boards on the last full road section. Every marking is made
//! from ordinary boxes, including the little seven-row destination type.
use super::Region;
use crate::{
    camera::View,
    city::City,
    construction::deck_level,
    land::{Land, world},
    mesh::{Batches, Instance, Shape},
};
use glam::{Vec3, Vec3Swizzles, vec3};

fn letter(c: u8) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [15, 16, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 21, 21, 19, 17, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 10, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'^' => [4, 14, 31, 4, 4, 4, 4],
        _ => [0; 7],
    }
}

impl Region {
    pub fn signs(&self, city: &City, land: &Land, view: &View, out: &mut Batches) {
        if self.districts.is_empty() {
            return;
        }
        for b in &self.borders {
            for &gate in &b.gates {
                let at = city.roads.nodes[gate.node];
                let anchor = land.ground(at);
                let distance = view.lens.distance(anchor);
                if distance > 750. || !view.visible(anchor, 35.) {
                    continue;
                }
                let road = city.roads.edges[gate.edge];
                let [a, z] = city.roads.ends(road);
                let len = a.distance(z);
                if len < 34. {
                    continue;
                }
                let width = road.kind.width();
                let dir = gate.outward(city);
                let right = dir.perp();
                let yaw = right.to_angle();
                let p = at - dir * (len / (len / 19.).ceil());
                let deck = deck_level(land, p, right * width * 0.5);
                let mut part =
                    |x: f32, y: f32, front: f32, size: Vec3, tint: Vec3, material: f32| {
                        let mut data = Instance::new(
                            world(p + right * x - dir * front, deck + y),
                            size,
                            yaw,
                            material,
                            tint,
                            0.,
                        );
                        data.lod_end = 720.;
                        out.add(Shape::Box, data);
                    };
                let steel = vec3(0.44, 0.50, 0.53);
                let white = vec3(0.91, 0.95, 0.90);
                let light = if b.report.bill.costs > 0 && self.districts[gate.component].plots > 0 {
                    vec3(0.21, 0.86, 0.51)
                } else {
                    vec3(0.99, 0.65, 0.13)
                };
                let reach = width * 0.5 - 0.5;
                for x in [-reach, reach] {
                    part(x, -0.1, 0., vec3(0.68, 1.38, 0.84), steel, 0.);
                    part(x, 1.2, 0., vec3(0.27, 6.6, 0.32), steel, 4.);
                    part(x, 7.8, 0., vec3(0.31, 0.27, 0.36), light, 12.);
                }
                for y in [6.1, 7.28] {
                    part(0., y, 0., vec3(width - 0.94, 0.23, 0.29), steel, 4.);
                }
                let length = (width - 2.).min(11.);
                for y in [5.83, 7.67] {
                    part(0., y, 0.3, vec3(length, 0.08, 0.26), white, 0.);
                }
                for side in [-1., 1.] {
                    part(
                        side * (length * 0.5 - 0.04),
                        5.91,
                        0.3,
                        vec3(0.08, 1.76, 0.26),
                        white,
                        0.,
                    );
                }
                let green = vec3(0.045, 0.36, 0.29);
                let area = length - 0.16;
                if distance > 220. || (view.eye.xz() - p).dot(dir) > 0. {
                    part(0., 5.91, 0.3, vec3(area, 1.76, 0.22), green, 0.);
                    continue;
                }
                // Inlay the lettering. At the edge of a 10 km map layered
                // plates would flicker through the type at street level.
                for y in [5.91, 7.35] {
                    part(0., y, 0.3, vec3(area, 0.32, 0.22), green, 0.);
                }
                let columns = b.market.name.len() as f32 * 6. + 11.;
                let pitch = ((length - 0.86) / columns).min(0.17);
                for row in 0..7 {
                    let mut edge = area * 0.5;
                    let mut strip = |left: f32, tint: Vec3, material| {
                        part(
                            (left + edge) * 0.5,
                            6.23 + (6 - row) as f32 * 0.16,
                            0.3,
                            vec3(edge - left, 0.16, 0.22),
                            tint,
                            material,
                        );
                        edge = left;
                    };
                    let mut right = columns * pitch * 0.5;
                    for c in b.market.name.bytes().chain(*b" ^").rev() {
                        let mut bits = letter(c)[row];
                        while bits != 0 {
                            let end = bits.trailing_zeros();
                            let run = (bits >> end).trailing_ones();
                            strip(right - end as f32 * pitch, green, 0.);
                            strip(right - (end + run) as f32 * pitch, white, 12.);
                            bits &= !(((1 << run) - 1) << end);
                        }
                        right -= 6. * pitch;
                    }
                    strip(-area * 0.5, green, 0.);
                }
            }
        }
    }
}
