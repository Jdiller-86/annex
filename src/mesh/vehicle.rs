//! Shared coachwork for kerbside parking and analytic traffic streams.
//! The only per-car data are dimensions, paint, road grade and transform.
use super::*;

impl Shape {
    pub const VEHICLES: [Self; 4] = [Self::Sedan, Self::Estate, Self::Delivery, Self::Coach];
    pub fn car(style: f32, variation: f32) -> (Self, Vec3) {
        if style < 0.51 {
            (
                Self::Sedan,
                vec3(1.79, 1.39 + 0.15 * variation, 3.83 + 0.87 * variation),
            )
        } else if style < 0.905 {
            (
                Self::Estate,
                vec3(1.91, 1.62 + 0.22 * variation, 4.14 + 0.74 * variation),
            )
        } else {
            (
                Self::Delivery,
                vec3(2.01, 2.18 + 0.4 * variation, 4.84 + 0.63 * variation),
            )
        }
    }
}

impl Geometry {
    pub(super) fn vehicle(&mut self, shape: Shape) {
        // Stations give the length, roof height, half roof width and half track.
        // The slightly bowed roof catches the sky along the edge of the cabin.
        let sections: &[(f32, f32, f32, f32)] = match shape {
            Shape::Sedan => &[
                (-0.50, 0.423, 0.335, 0.395),
                (-0.476, 0.506, 0.422, 0.470),
                (-0.41, 0.554, 0.442, 0.482),
                (-0.232, 0.609, 0.449, 0.49),
                (-0.075, 0.927, 0.37, 0.49),
                (-0.015, 0.98, 0.369, 0.49),
                (0.135, 0.962, 0.368, 0.49),
                (0.305, 0.639, 0.453, 0.485),
                (0.45, 0.578, 0.435, 0.475),
                (0.494, 0.493, 0.422, 0.455),
                (0.5, 0.433, 0.398, 0.421),
            ],
            Shape::Estate => &[
                (-0.50, 0.45, 0.346, 0.427),
                (-0.464, 0.531, 0.426, 0.479),
                (-0.385, 0.56, 0.457, 0.49),
                (-0.248, 0.597, 0.456, 0.49),
                (-0.115, 0.918, 0.392, 0.49),
                (-0.076, 0.974, 0.392, 0.49),
                (0.34, 0.967, 0.402, 0.49),
                (0.408, 0.942, 0.398, 0.485),
                (0.475, 0.63, 0.434, 0.482),
                (0.495, 0.565, 0.436, 0.461),
                (0.5, 0.453, 0.423, 0.45),
            ],
            Shape::Delivery => &[
                (-0.5, 0.339, 0.393, 0.421),
                (-0.456, 0.396, 0.434, 0.487),
                (-0.337, 0.459, 0.443, 0.49),
                (-0.226, 0.801, 0.413, 0.49),
                (-0.18, 0.858, 0.423, 0.49),
                (-0.108, 0.96, 0.431, 0.49),
                (-0.071, 0.978, 0.435, 0.49),
                (0.442, 0.971, 0.435, 0.49),
                (0.489, 0.951, 0.427, 0.472),
                (0.5, 0.914, 0.417, 0.455),
            ],
            Shape::Coach => &[
                (-0.5, 0.882, 0.389, 0.435),
                (-0.494, 0.929, 0.434, 0.469),
                (-0.478, 0.963, 0.448, 0.49),
                (-0.46, 0.977, 0.448, 0.49),
                (0.466, 0.977, 0.448, 0.49),
                (0.492, 0.956, 0.44, 0.477),
                (0.5, 0.905, 0.421, 0.465),
            ],
            _ => unreachable!(),
        };
        let bus = shape == Shape::Coach;
        let van = shape == Shape::Delivery;
        let (axle, radius, depth) = if bus {
            (0.32, 0.138, 0.042)
        } else if van {
            (0.311, 0.154, 0.069)
        } else {
            (0.313, 0.211, 0.071)
        };
        let ring = |(z, h, w, side): (f32, f32, f32, f32)| {
            let belt = h.min(if bus || van { 0.435 } else { 0.571 }) - 0.069;
            let base = radius * 0.56 + ((z.abs() - 0.43) * 0.67).max(0.);
            [
                vec3(-side + 0.049, base, z),
                vec3(-side, base + 0.055, z),
                vec3(-side, belt, z),
                vec3(-side + 0.022, belt + 0.03, z),
                vec3(-w, h - 0.032, z),
                vec3(-w + 0.052, h, z),
                vec3(0., h + 0.018, z),
                vec3(w - 0.052, h, z),
                vec3(w, h - 0.032, z),
                vec3(side - 0.022, belt + 0.03, z),
                vec3(side, belt, z),
                vec3(side, base + 0.055, z),
                vec3(side - 0.049, base, z),
            ]
        };
        for ends in sections.windows(2) {
            let (a, b) = (ring(ends[0]), ring(ends[1]));
            for i in 0..a.len() {
                let j = (i + 1) % a.len();
                let hint = match i {
                    0..=3 => -Vec3::X,
                    4..=7 => Vec3::Y,
                    8..=11 => Vec3::X,
                    _ => -Vec3::Y,
                };
                self.face(&[a[i], a[j], b[j], b[i]], hint);
            }
        }
        for (end, dir) in [
            (sections[0], -Vec3::Z),
            (*sections.last().unwrap(), Vec3::Z),
        ] {
            let r = ring(end);
            for (i, &a) in r.iter().enumerate() {
                self.tri(
                    [vec3(0., end.1 * 0.55, end.0), a, r[(i + 1) % r.len()]],
                    [dir; 3],
                );
            }
        }
        for side in [-1., 1.] {
            // Mirrors are attached at the base of the A pillar.
            let mirror = if bus {
                (-0.49, 0.698)
            } else if van {
                (-0.30, 0.495)
            } else {
                (-0.197, 0.596)
            };
            self.crown(
                vec3(side * 0.508, mirror.1, mirror.0),
                vec3(
                    0.066,
                    if bus { 0.059 } else { 0.032 },
                    if bus { 0.008 } else { 0.018 },
                ),
                2,
                5,
                17,
            );
            for end in [-axle, axle] {
                let hub = vec3(side * 0.503, radius, end);
                for j in 0..14 {
                    let spoke = |idx| {
                        let a = TAU * idx as f32 / 14.;
                        vec3(0., a.sin() * radius, a.cos() * depth)
                    };
                    let a = hub + spoke(j);
                    let b = hub + spoke(j + 1);
                    let offset = Vec3::X * side * 0.108;
                    self.face(&[a, b, b - offset, a - offset], (a + b) * 0.5 - hub);
                    self.face(&[hub, a, b], Vec3::X * side);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fleet_has_finite_normals_and_grounded_wheels() {
        let mesh = Meshes::make();
        for shape in Shape::VEHICLES {
            let span = &mesh.spans[shape as usize];
            let mut bottom = 1.0_f32;
            for &index in &mesh.indices[span.start as usize..span.end as usize] {
                let v = mesh.vertices[index as usize];
                let pos = Vec3::from_array(v.position);
                assert!(pos.is_finite() && Vec3::from_array(v.normal).is_finite());
                assert!(pos.x.abs() < 0.61 && pos.z.abs() <= 0.51 && pos.y <= 1.01);
                bottom = bottom.min(pos.y);
            }
            assert!((0.0..0.008).contains(&bottom));
        }
    }
}
