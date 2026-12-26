//! A single rigged mesh for passers-by. Bone numbers live in the length of
//! each unit normal. Its direction stays available for lighting.
use super::*;

impl Geometry {
    fn body_part(&mut self, bone: u8, x: f32, profile: &[(f32, f32, f32, f32)], sides: u32) {
        // Share the rings so the shader only has to pose each joint vertex
        // once. Include the profile slope in the lighting at shoulders, jaw
        // and toes instead of lighting every part as a straight cylinder.
        let point = |j: usize, s: f32, c: f32| {
            let (y, z, w, d) = profile[j];
            vec3(x + w * s, y, z + d * c)
        };
        let first = self.vertices.len() as u32;
        let last = profile.len() - 1;
        for (j, &(_, _, w, d)) in profile.iter().enumerate() {
            for k in 0..sides {
                let (s, c) = (k as f32 * TAU / sides as f32).sin_cos();
                let up = point((j + 1).min(last), s, c) - point(j.saturating_sub(1), s, c);
                let n = vec3(w * c, 0., -d * s).cross(up).normalize();
                self.vertices.push(Vertex {
                    position: point(j, s, c).to_array(),
                    normal: (n * bone as f32).to_array(),
                });
                if j < last {
                    let row = first + j as u32 * sides;
                    let a = row + k;
                    let b = row + (k + 1) % sides;
                    self.indices
                        .extend([a, b, a + sides, b, b + sides, a + sides]);
                }
            }
        }
        for (j, sign) in [(0, -1.), (last, 1.)] {
            let cap = self.vertices.len() as u32;
            for k in 0..sides {
                let rim = first + j as u32 * sides + if j == 0 { sides - 1 - k } else { k };
                self.vertices.push(Vertex {
                    position: self.vertices[rim as usize].position,
                    normal: [0., bone as f32 * sign, 0.],
                });
                if k >= 2 {
                    self.indices.extend([cap, cap + k - 1, cap + k]);
                }
            }
        }
    }
    pub(super) fn pedestrian(&mut self) {
        self.body_part(
            1,
            0.,
            &[
                (0.917, 0., 0.175, 0.129),
                (0.933, 0., 0.185, 0.138),
                (1.088, -0.005, 0.158, 0.119),
                (1.294, -0.023, 0.189, 0.139),
                (1.373, -0.022, 0.201, 0.128),
                (1.420, -0.025, 0.189, 0.097),
                (1.461, -0.031, 0.092, 0.081),
                (1.485, -0.034, 0.083, 0.075),
            ],
            10,
        );
        self.body_part(
            2,
            0.,
            &[
                (1.465, -0.034, 0.06, 0.062),
                (1.519, -0.047, 0.056, 0.060),
                (1.539, -0.090, 0.048, 0.075),
                (1.567, -0.074, 0.072, 0.098),
                (1.608, -0.066, 0.090, 0.110),
                (1.646, -0.064, 0.092, 0.109),
                (1.702, -0.059, 0.086, 0.102),
            ],
            12,
        );
        self.body_part(
            2,
            0.,
            &[
                (1.595, -0.170, 0.013, 0.011),
                (1.604, -0.177, 0.017, 0.021),
                (1.642, -0.166, 0.009, 0.010),
            ],
            6,
        );
        self.body_part(
            3,
            0.,
            &[
                (1.574, 0.003, 0.071, 0.056),
                (1.626, -0.012, 0.094, 0.080),
                (1.660, -0.033, 0.100, 0.103),
                (1.680, -0.055, 0.104, 0.129),
                (1.721, -0.056, 0.097, 0.116),
                (1.756, -0.053, 0.066, 0.073),
                (1.766, -0.051, 0.026, 0.032),
            ],
            10,
        );
        self.body_part(
            4,
            0.,
            &[
                (0.819, 0.015, 0.147, 0.103),
                (0.919, 0., 0.169, 0.124),
                (1.02, 0., 0.151, 0.106),
            ],
            8,
        );
        for k in 0..2 {
            let s = if k == 0 { -1. } else { 1. };
            let x = 0.088 * s;
            self.body_part(
                2,
                x,
                &[
                    (1.591, -0.043, 0.007, 0.011),
                    (1.617, -0.043, 0.015, 0.020),
                    (1.640, -0.045, 0.010, 0.014),
                ],
                6,
            );
            self.body_part(
                5 + k,
                x,
                &[
                    (0.472, 0., 0.06, 0.064),
                    (0.816, 0.018, 0.085, 0.103),
                    (0.981, 0., 0.082, 0.087),
                ],
                6,
            );
            self.body_part(
                7 + k,
                x,
                &[
                    (0.073, 0., 0.054, 0.066),
                    (0.124, 0., 0.055, 0.065),
                    (0.218, 0.009, 0.050, 0.059),
                    (0.359, 0.018, 0.064, 0.079),
                    (0.557, 0., 0.062, 0.067),
                ],
                6,
            );
            self.body_part(
                9 + k,
                x,
                &[
                    (0.002, -0.060, 0.060, 0.132),
                    (0.021, -0.064, 0.067, 0.146),
                    (0.050, -0.064, 0.065, 0.140),
                    (0.077, -0.042, 0.061, 0.108),
                    (0.111, 0., 0.059, 0.077),
                ],
                8,
            );
            // The elbow stays flexed even at the back of the swing.
            // Tuck the top of the forearm into the wider sleeve so bare
            // skin doesn't poke through the cuff on short-sleeved walkers.
            self.body_part(
                11 + k,
                s * 0.194,
                &[
                    (1.069, 0., 0.062, 0.067),
                    (1.244, -0.017, 0.061, 0.072),
                    (1.352, -0.023, 0.067, 0.082),
                    (1.395, -0.026, 0.060, 0.071),
                    (1.423, -0.028, 0.027, 0.034),
                ],
                8,
            );
            self.body_part(
                13 + k,
                s * 0.199,
                &[
                    (0.844, 0., 0.042, 0.047),
                    (0.866, 0., 0.044, 0.048),
                    (1.019, -0.008, 0.057, 0.063),
                    (1.125, 0., 0.043, 0.039),
                ],
                6,
            );
            self.body_part(
                15 + k,
                s * 0.199,
                &[
                    (0.738, 0.007, 0.017, 0.023),
                    (0.769, 0.001, 0.030, 0.046),
                    (0.805, -0.008, 0.035, 0.050),
                    (0.868, 0., 0.027, 0.038),
                ],
                6,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_rigid_bone_per_triangle() {
        let mesh = Meshes::make();
        let span = &mesh.spans[Shape::Pedestrian as usize];
        let mut present = 0u32;
        for t in mesh.indices[span.start as usize..span.end as usize]
            .as_chunks::<3>()
            .0
        {
            let bones = t.map(|id| Vec3::from_array(mesh.vertices[id as usize].normal).length());
            for id in bones {
                assert!(id > 0.99 && id < 16.01 && (id - bones[0].round()).abs() < 1e-4);
                present |= 1 << id.round() as u32;
            }
        }
        assert_eq!(present, 0x1fffe);
    }
}
