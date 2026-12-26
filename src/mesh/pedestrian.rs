//! A single rigged mesh for passers-by. Bone numbers live in the length of
//! each unit normal. Its direction stays available for lighting.
use super::*;

impl Geometry {
    fn body_part(&mut self, bone: u8, x: f32, profile: &[(f32, f32, f32, f32)], sides: u32) {
        let sample = |(y, z, w, d): (f32, f32, f32, f32), i: u32| {
            let (s, c) = (i as f32 * TAU / sides as f32).sin_cos();
            let p = vec3(x + w * s, y, z + d * c);
            let n = vec3(s / w, 0., c / d).normalize() * bone as f32;
            (p, n)
        };
        for ends in profile.windows(2) {
            for k in 0..sides {
                let (a, an) = sample(ends[0], k);
                let (b, bn) = sample(ends[0], k + 1);
                let (c, cn) = sample(ends[1], k);
                let (d, dn) = sample(ends[1], k + 1);
                self.tri([a, b, c], [an, bn, cn]);
                self.tri([b, c, d], [bn, cn, dn]);
            }
        }
        for (end, sign) in [(profile[0], -1.), (*profile.last().unwrap(), 1.)] {
            for k in 0..sides {
                self.tri(
                    [
                        vec3(x, end.0, end.1),
                        sample(end, k).0,
                        sample(end, k + 1).0,
                    ],
                    [Vec3::Y * (bone as f32 * sign); 3],
                );
            }
        }
    }
    pub(super) fn pedestrian(&mut self) {
        self.body_part(
            1,
            0.,
            &[
                (0.899, 0., 0.184, 0.135),
                (1.141, -0.011, 0.154, 0.113),
                (1.372, -0.023, 0.202, 0.135),
                (1.437, -0.025, 0.174, 0.092),
                (1.483, -0.035, 0.082, 0.078),
            ],
            8,
        );
        self.body_part(
            2,
            0.,
            &[
                (1.465, -0.034, 0.06, 0.062),
                (1.532, -0.051, 0.058, 0.058),
                (1.552, -0.092, 0.068, 0.081),
                (1.638, -0.066, 0.092, 0.113),
                (1.694, -0.061, 0.09, 0.107),
            ],
            8,
        );
        self.body_part(
            3,
            0.,
            &[
                (1.585, -0.005, 0.089, 0.063),
                (1.649, -0.006, 0.103, 0.091),
                (1.674, -0.057, 0.104, 0.122),
                (1.754, -0.053, 0.079, 0.082),
                (1.771, -0.051, 0.031, 0.041),
            ],
            8,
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
                    (0.073, 0., 0.049, 0.065),
                    (0.359, 0.014, 0.062, 0.079),
                    (0.557, 0., 0.062, 0.067),
                ],
                6,
            );
            self.body_part(
                9 + k,
                x,
                &[
                    (0.002, -0.059, 0.062, 0.135),
                    (0.058, -0.064, 0.065, 0.141),
                    (0.111, 0., 0.059, 0.077),
                ],
                8,
            );
            self.body_part(
                11 + k,
                s * 0.2,
                &[
                    (1.069, 0., 0.055, 0.053),
                    (1.369, -0.027, 0.068, 0.083),
                    (1.426, -0.028, 0.047, 0.058),
                ],
                6,
            );
            self.body_part(
                13 + k,
                s * 0.204,
                &[(0.841, 0., 0.045, 0.043), (1.139, 0., 0.056, 0.061)],
                6,
            );
            self.body_part(
                15 + k,
                s * 0.204,
                &[
                    (0.746, 0., 0.027, 0.039),
                    (0.8, -0.006, 0.039, 0.052),
                    (0.875, 0., 0.03, 0.039),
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
