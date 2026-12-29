//! Shared coachwork for kerbside parking and analytic traffic streams.
//! The only per-car data are dimensions, paint, road grade and transform.
use super::*;

impl Shape {
    pub const VEHICLES: [Self; 8] = [
        Self::Sedan,
        Self::Estate,
        Self::Delivery,
        Self::Coach,
        Self::FarSedan,
        Self::FarEstate,
        Self::FarDelivery,
        Self::FarCoach,
    ];

    /// Body without mirrors or modelled wheels for rows of distant cars.
    pub(crate) fn at_distance(self, squared: f32) -> Self {
        // A car covers barely thirty pixels here.
        if squared < 235. * 235. {
            return self;
        }
        match self {
            Self::Sedan => Self::FarSedan,
            Self::Estate => Self::FarEstate,
            Self::Delivery => Self::FarDelivery,
            Self::Coach if squared > 420. * 420. => Self::FarCoach,
            _ => self,
        }
    }

    // Short city buses can pass each other around a tight two-lane bend.
    // Keep the same body for the whole route, including straight blocks.
    pub(crate) fn coach_extent(kind: crate::road::RoadKind) -> Vec3 {
        if kind == crate::road::RoadKind::Street {
            vec3(2.10, 2.68, 8.14)
        } else {
            vec3(2.47, 3.17, 10.4)
        }
    }

    pub(crate) fn axle(self) -> f32 {
        match self {
            Self::Coach => 0.32,
            Self::Delivery => 0.311,
            _ => 0.313,
        }
    }

    pub fn car(style: f32, variation: f32) -> (Self, Vec3) {
        // Height selects glazing and wheel masks in world.wgsl. Within
        // each band, vary the footprint separately from the roofline.
        if style < 0.51 {
            (
                Self::Sedan,
                vec3(
                    1.68 + 0.19 * variation,
                    1.35 + 0.21 * variation + 0.08 * style,
                    3.78 + 0.99 * variation,
                ),
            )
        } else if style < 0.905 {
            (
                Self::Estate,
                vec3(
                    1.74 + 0.21 * variation,
                    1.615 + 0.17 * variation + 0.19 * (style - 0.51),
                    3.97 + 0.97 * variation,
                ),
            )
        } else {
            (
                Self::Delivery,
                vec3(
                    1.90 + 0.14 * variation,
                    2.09 + 0.47 * variation,
                    4.71 + 0.84 * variation,
                ),
            )
        }
    }
}

impl Geometry {
    pub(super) fn vehicle(&mut self, shape: Shape, far: bool) {
        // Stations give the length, roof height, half roof width and half track.
        // The slightly bowed roof catches the sky along the edge of the cabin.
        let sections: &[(f32, f32, f32, f32)] = match shape {
            Shape::Sedan => &[
                (-0.50, 0.429, 0.321, 0.384),
                (-0.465, 0.515, 0.405, 0.456),
                (-0.41, 0.563, 0.437, 0.484),
                (-0.232, 0.609, 0.449, 0.49),
                (-0.075, 0.927, 0.37, 0.49),
                (-0.015, 0.98, 0.369, 0.49),
                (0.135, 0.962, 0.368, 0.49),
                (0.305, 0.639, 0.453, 0.485),
                (0.45, 0.578, 0.435, 0.475),
                (0.494, 0.493, 0.422, 0.455),
                (0.5, 0.433, 0.372, 0.421),
            ],
            Shape::Estate => &[
                (-0.50, 0.458, 0.347, 0.411),
                (-0.468, 0.532, 0.42, 0.468),
                (-0.385, 0.56, 0.457, 0.49),
                (-0.248, 0.597, 0.456, 0.49),
                (-0.115, 0.918, 0.392, 0.49),
                (-0.076, 0.974, 0.392, 0.49),
                (0.34, 0.967, 0.402, 0.49),
                (0.408, 0.942, 0.398, 0.485),
                (0.475, 0.63, 0.434, 0.482),
                (0.495, 0.565, 0.436, 0.461),
                (0.5, 0.453, 0.401, 0.45),
            ],
            Shape::Delivery => &[
                (-0.5, 0.35, 0.369, 0.414),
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
        if far {
            // Keep the outline and the same window coordinates. The thin
            // rolls around the arches are subpixel from a planning view.
            let stations: &[usize] = match shape {
                Shape::Sedan => &[0, 2, 3, 4, 6, 7, 8, 10],
                Shape::Estate => &[0, 2, 3, 5, 7, 8, 10],
                Shape::Delivery => &[0, 2, 3, 5, 7, 9],
                Shape::Coach => &[0, 3, 4, 6],
                _ => unreachable!(),
            };
            let ring = |index: usize| {
                let (z, h, roof, track) = sections[index];
                [
                    vec3(-track, 0.02, z),
                    vec3(-roof, h, z),
                    vec3(roof, h, z),
                    vec3(track, 0.02, z),
                ]
            };
            let mut front = ring(0);
            self.face(&front, -Vec3::Z);
            for &station in &stations[1..] {
                let rear = ring(station);
                for (i, normal) in [-Vec3::X, Vec3::Y, Vec3::X, -Vec3::Y]
                    .into_iter()
                    .enumerate()
                {
                    let j = (i + 1) % 4;
                    self.face(&[front[i], front[j], rear[j], rear[i]], normal);
                }
                front = rear;
            }
            self.face(&front, Vec3::Z);
            return;
        }
        let bus = shape == Shape::Coach;
        let van = shape == Shape::Delivery;
        let axle = shape.axle();
        let (radius, depth) = if bus {
            (0.138, 0.042)
        } else if van {
            (0.154, 0.069)
        } else {
            (0.211, 0.071)
        };
        // Bend the existing stations in plan view. A coach needs less
        // setback in unit space because of its much longer wheelbase.
        let sweep = if bus {
            0.12
        } else if van {
            0.21
        } else {
            0.31
        };
        let rim_normal = |p: Vec3, i: usize| {
            let outward = (p.x.abs() - 0.11).max(0.) * p.x.signum();
            let rise = match i {
                0 | 12 => -0.09,
                1 | 11 => -0.035,
                2 | 10 => 0.,
                3 | 9 => 0.042,
                _ if bus => 0.055,
                _ => 0.21,
            };
            vec3(3.2 * sweep * outward, rise, p.z.signum()).normalize()
        };
        let ring = |(z, h, w, side): (f32, f32, f32, f32)| {
            let belt = h.min(if bus || van { 0.435 } else { 0.571 }) - 0.069;
            let base = radius * 0.56 + ((z.abs() - 0.43) * 0.67).max(0.);
            let mut r = [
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
            ];
            // Keep the plate flat between two posts and carry the wrap
            // through adjoining stations. Applying the same curve at every
            // height avoids creases running diagonally through the lenses.
            let end = ((z.abs() - 0.35) / 0.15).max(0.).powi(2);
            let post = if bus || van { 0.26 } else { 0.208 };
            for i in [0, 5, 7, 12] {
                let x = r[i].x;
                r[i].x += (x.signum() * post - x) * end * end;
            }
            for p in &mut r {
                let x = (p.x.abs() - post).max(0.);
                p.z += z.signum() * end * (0.004 - sweep * x * (0.2 + x));
            }
            r
        };
        // One indexed strip per panel. Smooth along the length of the car,
        // retaining the crease between sill, doors, glazing and roof.
        let rings: Vec<_> = sections.iter().copied().map(ring).collect();
        let last = rings.len() - 1;
        for i in 0..rings[0].len() {
            let j = (i + 1) % rings[0].len();
            for (k, r) in rings.iter().enumerate() {
                let base = self.vertices.len() as u32;
                for p in [i, j] {
                    let back = (r[p] - rings[k.saturating_sub(1)][p]).normalize_or_zero();
                    let front = (rings[(k + 1).min(last)][p] - r[p]).normalize_or_zero();
                    let edge = if (4..=7).contains(&i) {
                        r[p + 1] - r[p - 1]
                    } else {
                        r[j] - r[i]
                    };
                    // The side panes are flat glass. Keeping a common
                    // normal along the window avoids diagonal sky streaks
                    // between the windscreen and the rear pillar.
                    let mut normal = if matches!(i, 3 | 9) && r[6].y > 0.59 {
                        let lean = if bus {
                            0.04
                        } else if van {
                            0.09
                        } else {
                            0.22
                        };
                        vec3(r[p].x.signum(), lean, 0.).normalize()
                    } else {
                        (back + front).cross(edge).normalize()
                    };
                    if k == 0 || k == last {
                        normal = (normal + rim_normal(r[p], p)).normalize();
                    }
                    self.vertices.push(Vertex {
                        position: r[p].to_array(),
                        normal: normal.to_array(),
                    });
                }
                if k < last {
                    self.indices
                        .extend([base, base + 2, base + 3, base, base + 3, base + 1]);
                }
            }
        }
        // Keep the grille and plate on a shallow centre section. Running a
        // fan all the way to the outside corners folds the plate into a V.
        for (k, dir) in [(0, -Vec3::Z), (last, Vec3::Z)] {
            let end = sections[k];
            let start = self.vertices.len() as u32;
            for (i, &p) in rings[k].iter().enumerate() {
                self.vertices.push(Vertex {
                    position: p.to_array(),
                    normal: rim_normal(p, i).to_array(),
                });
            }
            self.vertices.push(Vertex {
                position: [0., end.1 * 0.62, end.0 * 1.012],
                normal: dir.to_array(),
            });
            // Rim 0..12 runs clockwise from the left sill. 13 is the hub.
            let mut panel = |a: u32, b: u32, c: u32| {
                let tri = if k == 0 { [a, b, c] } else { [c, b, a] };
                self.indices.extend(tri.map(|i| start + i));
            };
            panel(5, 6, 7);
            panel(0, 5, 13);
            panel(5, 7, 13);
            panel(7, 12, 13);
            panel(12, 0, 13);
            for [a, b, c] in [[0, 1, 3], [1, 2, 3], [0, 3, 4], [0, 4, 5]] {
                panel(a, b, c);
                panel(12 - c, 12 - b, 12 - a);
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
            // A swept housing with a flat rear lens, joined to the body at
            // its narrow end. The coach has a tall, portrait-shaped mirror.
            let h = if bus { 0.065 } else { 0.037 };
            let d = if bus { 0.007 } else { 0.015 };
            let mount = |x: f32, y: f32, z: f32| vec3(x * side, mirror.1 + y * h, mirror.0 + z * d);
            let a = mount(0.435, -0.7, 0.8);
            let b = mount(0.435, 0.1, 0.8);
            let c = mount(0.566, 0.91, 1.);
            let e = mount(0.566, -0.65, 1.);
            let f = mount(0.539, 0.65, -0.95);
            let g = mount(0.539, -0.36, -0.95);
            self.face(&[a, b, c, e], Vec3::Z);
            self.face(&[b, c, f], Vec3::Y);
            self.face(&[a, e, g], -Vec3::Y);
            self.face(&[c, e, g, f], Vec3::X * side);
            self.face(&[a, b, f, g], -Vec3::Z);
            for end in [-axle, axle] {
                // Recess the hub inside the sidewall and round the tread.
                // A multiple of four puts a contact vertex on the ground.
                const N: u32 = 12;
                let hub = self.vertices.len() as u32;
                self.vertices.push(Vertex {
                    position: [side * 0.498, radius, end],
                    normal: [side, 0., 0.],
                });
                for (x, r, radial) in [(0.509, 0.79, 0.17), (0.492, 1., 0.88), (0.397, 1., 1.)] {
                    let row = self.vertices.len() as u32;
                    for j in 0..N {
                        let (s, c) = (-side * TAU * j as f32 / N as f32).sin_cos();
                        let n = vec3(
                            side * (1. - radial),
                            radial * s,
                            radial * c * radius / depth,
                        );
                        self.vertices.push(Vertex {
                            position: [side * x, radius * (1. + r * s), end + depth * r * c],
                            normal: n.normalize().to_array(),
                        });
                        let a = row + j;
                        let b = row + (j + 1) % N;
                        if row == hub + 1 {
                            self.indices.extend([hub, a, b]);
                        } else {
                            self.indices.extend([a - N, a, b, a - N, b, b - N]);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distant_traffic_uses_the_same_roofline_in_sixty_triangles_or_less() {
        let mesh = Meshes::make();
        for &shape in &Shape::VEHICLES[..4] {
            let far = shape.at_distance(700. * 700.);
            assert!(Shape::VEHICLES[4..].contains(&far));
            let span = &mesh.spans[far as usize];
            assert!(span.len() <= 60 * 3);
            let points = |s: Shape| {
                let span = &mesh.spans[s as usize];
                mesh.indices[span.start as usize..span.end as usize]
                    .iter()
                    .map(|&index| Vec3::from_array(mesh.vertices[index as usize].position))
            };
            for v in points(far) {
                assert!(v.x.abs() <= 0.5 && v.z.abs() <= 0.5 && v.y > 0. && v.y <= 1.);
                if v.y > 0.1 {
                    assert!(
                        points(shape).any(|p| (p.z - v.z).abs() < 0.04 && (p.y - v.y).abs() < 0.04)
                    );
                }
            }
        }
    }

    #[test]
    fn fleet_has_finite_normals_and_grounded_wheels() {
        let mesh = Meshes::make();
        for shape in Shape::VEHICLES.into_iter().take(4) {
            let span = &mesh.spans[shape as usize];
            let mut bottom = 1.0_f32;
            let indices = &mesh.indices[span.start as usize..span.end as usize];
            // Traffic uses a 1.132-wide mirror span and 1.012-long body
            // for clearance. Keep the original triangle budgets too.
            let budget = match shape {
                Shape::Coach => 438,
                Shape::Delivery => 516,
                _ => 542,
            };
            assert!(indices.len() <= budget * 3, "{shape:?}");
            let mut contacts = [false; 4];
            for &index in indices {
                let v = mesh.vertices[index as usize];
                let pos = Vec3::from_array(v.position);
                assert!(pos.is_finite() && Vec3::from_array(v.normal).is_normalized());
                assert!(pos.x.abs() <= 0.566 && pos.z.abs() <= 0.506 && pos.y <= 1.);
                if pos.y < 0.0001 {
                    assert!((pos.z.abs() - shape.axle()).abs() < 0.0001);
                    contacts[usize::from(pos.x > 0.) * 2 + usize::from(pos.z > 0.)] = true;
                }
                bottom = bottom.min(pos.y);
            }
            assert!((0.0..0.008).contains(&bottom));
            assert!(contacts.into_iter().all(|v| v));
            for tri in indices.as_chunks::<3>().0 {
                let vertices = tri.map(|i| mesh.vertices[i as usize]);
                let [a, b, c] = vertices.map(|v| Vec3::from_array(v.position));
                let normal: Vec3 = vertices.iter().map(|v| Vec3::from_array(v.normal)).sum();
                assert!((b - a).cross(c - a).dot(normal) > 0., "{shape:?} {tri:?}");
            }
        }
    }
}
