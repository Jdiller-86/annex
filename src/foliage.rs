//! One branching pattern for the near geometry and its two distant projections.
//! R is leaf brightness, G is branch mask, B is relative depth, A is coverage.
use crate::land::{hash, noise, random, smooth};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::TAU;
const N: usize = 512;
pub const WIDTH: u32 = (2 * N) as u32;

// A spray grows along v, with u across it. All variation is in tree space so
// that existing instance yaw and aspect ratios expose different silhouettes.
pub(crate) trait TreeBuilder: Sized {
    const TRUNK_SIDES: u32 = 12;
    fn limb(&mut self, nodes: &[(Vec3, f32)], sides: u32);
    fn spray(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32, tapered: bool);

    fn branch(&mut self, a: Vec3, b: Vec3, radius: f32, tip: f32, sides: u32) {
        self.limb(&[(a, radius), (b, tip)], sides);
    }

    fn grow(&mut self, pine: bool) {
        // Keep the root flare visible both on level planting beds and where
        // the terrain sinks the foot of a wild tree into a hillside.
        let trunk = if pine {
            [
                (vec3(0., -0.055, 0.), 0.071),
                (vec3(0., 0.035, 0.), 0.036),
                (vec3(-0.005, 0.118, 0.004), 0.023),
                (vec3(0.007, 0.27, 0.006), 0.019),
                (vec3(0.012, 0.48, -0.007), 0.014),
                (vec3(0.004, 0.76, -0.009), 0.007),
                (vec3(0.014, 0.99, 0.007), 0.0018),
            ]
        } else {
            [
                (vec3(0., -0.055, 0.), 0.075),
                (vec3(0., 0.029, 0.), 0.039),
                (vec3(0.009, 0.135, -0.003), 0.025),
                (vec3(0.005, 0.26, -0.016), 0.020),
                (vec3(-0.024, 0.463, 0.012), 0.014),
                (vec3(0.014, 0.657, 0.029), 0.008),
                (vec3(0.038, 0.848, 0.002), 0.0018),
            ]
        };
        self.limb(&trunk, Self::TRUNK_SIDES);
        // Sample the actual piecewise-linear stem at each fork.
        let stem = |h: f32| {
            let i = trunk.partition_point(|(p, _)| p.y < h);
            let a = trunk[i - 1].0;
            let b = trunk[i].0;
            a.lerp(b, (h - a.y) / (b.y - a.y))
        };
        if pine {
            fir(self, stem);
        } else {
            oak(self, stem);
        }
    }
}

fn horizontal(angle: f32) -> Vec3 {
    vec3(angle.cos(), 0., angle.sin())
}

fn fir(tree: &mut impl TreeBuilder, stem: impl Fn(f32) -> Vec3) {
    // Interrupted whorls. Old boughs sag, while the leader and the last
    // shoots on a bough turn back up toward the light.
    let up = Vec3::Y;
    let whorls = [4, 5, 5, 4, 4, 4, 4, 4, 3, 3, 3];
    for (level, count) in whorls.into_iter().enumerate() {
        let age = level as f32 / (whorls.len() - 1) as f32;
        let t = age * (1.20 - 0.20 * age);
        let phase = random(712 + level as u32) * TAU;
        let taper = 1. - t * (0.75 + 0.15 * t * t);
        let height = 0.235 + 0.70 * t + 0.042 * (random(967 + level as u32) - 0.5) * taper;
        // Dense inner shoots connect the whorls, especially near the leader.
        for k in 0..if level % 3 == 0 { 1 } else { 2 } {
            let dir = horizontal(phase + k as f32 * 1.67);
            tree.spray(
                stem(height - 0.015),
                dir * (0.081 + 0.355 * taper),
                (up + dir.cross(up) * 0.46) * (0.129 + 0.096 * taper),
                0.90 + t * 0.16,
                false,
            );
        }
        for i in 0..count {
            let r = |k| random(851 + level as u32 * 677 + 91 * i + k);
            let along = horizontal(phase + TAU * (i as f32 + 0.46 * r(0)) / count as f32);
            let side = along.cross(up);
            let root = stem(height + 0.050 * (r(1) - 0.5));
            let scale = taper * (0.65 + 0.44 * r(2));
            let end =
                root + along * (0.353 * scale) - up * (0.046 + 0.065 * r(3) - 0.071 * t) * scale;
            let radius = 0.0055 * scale + 0.0007;
            let mut bend = root.lerp(end, 0.53);
            if t < 0.53 {
                bend += (side * (r(4) - 0.5) * 0.074 - up * (0.026 + 0.036 * r(5))) * scale;
                tree.branch(root, bend, radius, 0.65 * radius, 3);
                tree.branch(bend, end, 0.65 * radius, 0.13 * radius, 3);
            } else {
                tree.branch(root, end, radius, 0.13 * radius, 3);
            }
            let anchors = [root.lerp(bend, 0.41), bend, bend.lerp(end, 0.53)];
            for (j, anchor) in anchors.into_iter().enumerate() {
                for (k, sign) in [-1., 1.].into_iter().enumerate() {
                    let rand = |n| r(7 + 9 * (j * 2 + k) as u32 + n);
                    let s = (scale + 0.158) * (1. - j as f32 * 0.145) * (0.85 + rand(0) * 0.31);
                    let axis = (along * (0.119 + rand(1) * 0.054)
                        + side * sign * (0.086 + rand(2) * 0.063)
                        - up * (0.027 + rand(3) * 0.102 - 0.057 * t))
                        * s;
                    let across = (side * 0.171 - along * sign * 0.119
                        + up * sign * (0.266 * rand(4) - 0.113))
                        * s;
                    tree.spray(
                        anchor + axis * 0.33,
                        across,
                        axis * 1.48,
                        0.97 + 0.22 * rand(5) + j as f32 * 0.054,
                        j > 0 || k == 1,
                    );
                }
            }
            let shoot = (along * 0.137 + up * (0.031 + 0.058 * r(75))) * (scale + 0.083);
            tree.spray(
                end - shoot * 0.19,
                (up * 0.139 + side * 0.122) * (scale + 0.083),
                shoot,
                1.11 + 0.15 * r(76),
                true,
            );
        }
    }
    for i in 0..3 {
        tree.spray(
            stem(0.955),
            horizontal(i as f32 * 2.4) * 0.064,
            up * 0.085,
            1.19,
            true,
        );
    }
}

fn oak(tree: &mut impl TreeBuilder, stem: impl Fn(f32) -> Vec3) {
    let up = Vec3::Y;
    for k in 0u32..12 {
        let r = |n| random(2481 + k * 387 + n);
        let t = k as f32 / 11.;
        let along = horizontal(k as f32 * 2.39996 + r(0) * 0.97);
        let side = along.cross(up);
        let root = stem(0.183 + t * 0.474 + r(1) * 0.052);
        // Old limbs reach sideways under their own weight. Younger forks
        // rise into the light and fill out the shoulders of the crown.
        let reach = (0.247 + 0.095 * t - 0.228 * t.powi(4)) * (0.73 + 0.31 * r(3));
        let crown = stem(0.437 + t * 0.352 + (r(2) - 0.5) * 0.113) + along * reach;
        let elbow = root.lerp(crown, 0.42 + 0.19 * r(6)) + side * ((r(4) - 0.5) * 0.117)
            - up * ((0.022 + 0.051 * r(5)) * (1. - t));
        let bow = (up * (0.012 + 0.018 * r(7)) + side * (r(341) - 0.5) * 0.039) * (1. - t);
        let collar = root.lerp(elbow, 0.27) + bow * 0.75;
        let knuckle = root.lerp(elbow, 0.62) + bow * 0.86;
        let radius = 0.012 * (1. - 0.69 * t);
        tree.limb(
            &[
                (root, radius * 1.21),
                (collar, radius * 0.94),
                (knuckle, radius * 0.79),
                (elbow, radius * 0.52),
            ],
            5,
        );
        for lobe in 0u32..3 {
            let rand = |n| r(8 + lobe * 110 + n);
            let lateral = lobe as f32 - 1.;
            let center = crown
                + side * (lateral * (0.074 + 0.057 * rand(0)))
                + along * ((rand(1) - 0.5) * 0.113)
                + up * ((rand(2) - 0.42) * 0.114 - 0.048 * lateral.abs());
            // Stagger the junctions along the scaffold. A leading shoot
            // climbs past the two shorter laterals, with drooping outer tips.
            let start = elbow.lerp(knuckle, lateral.abs() * (0.13 + 0.55 * rand(93)));
            let fork = start.lerp(center, 0.54) + side * (0.068 * (rand(3) - 0.5))
                - up * (0.039 * rand(94));
            tree.branch(start, fork, radius * 0.62, radius * 0.33, 3);
            let light = 0.88 + 0.18 * rand(4) + 0.097 * t;
            for j in 0u32..2 {
                let q = |n| rand(6 + j * 32 + n);
                let out = horizontal(TAU * rand(5) + j as f32 * 2.72);
                let twig = center + out * (0.037 + q(0) * 0.037) + up * ((q(1) - 0.45) * 0.111);
                tree.branch(fork, twig, radius * 0.28, radius * 0.064, 3);
                let size = 0.159 + 0.087 * q(2);
                // Turn the pair across one another so both sprays cannot
                // appear edge-on at once when looking up through a crown.
                for m in 0..2 {
                    let across = horizontal(TAU * q(3) + m as f32 * 1.46);
                    let pitch = if m == 0 {
                        -0.82 + 1.49 * q(4)
                    } else {
                        0.37 + 0.69 * q(5)
                    };
                    let axis = up * pitch.cos() + across.cross(up) * pitch.sin();
                    tree.spray(
                        twig + axis * 0.008,
                        across * size,
                        axis * size * (0.80 + 0.16 * q(10 + m)),
                        light * (0.94 + 0.17 * q(7 + m)),
                        false,
                    );
                }
            }
            // Shade the inner leaves where the two sprays meet the wood.
            tree.spray(
                fork.lerp(center, 0.59),
                along * 0.225,
                (up + side * (rand(96) - 0.5)) * 0.208,
                light * 0.91,
                false,
            );
            tree.spray(
                center,
                side * 0.215,
                (along + up * (rand(97) - 0.37)) * 0.198,
                light,
                false,
            );
        }
    }
}

struct Crown {
    atlas: Vec<[u8; 4]>,
    rng: u32,
    pine: bool,
}
impl Crown {
    // Small openings break up the dense projected centres when used as
    // leaf cards. They average out in the overhead view from map height.
    fn gaps(&mut self) {
        for (k, pixel) in self.atlas.iter_mut().enumerate() {
            if pixel[3] == 0 || pixel[1] != 0 {
                continue;
            }
            let p = vec2((k % (N * 2)) as f32, (k / (N * 2)) as f32);
            let patch =
                0.39 * noise(p / 20., 692) + 0.36 * noise(p / 7., 938) + 0.25 * noise(p / 2.5, 914);
            pixel[0] = (pixel[0] as f32 * (0.51 + patch * 0.93)) as u8;
            pixel[3] = (255. * smooth(0.306, 0.545, patch)) as u8;
        }
    }

    fn next(&mut self) -> f32 {
        self.rng = hash(self.rng.wrapping_add(11));
        random(self.rng)
    }
    fn paint(&mut self, p: Vec3, r: f32, light: f32, wood: bool) {
        for top in [false, true] {
            let (x, y, z) = if top {
                (p.x, p.z + 0.5, p.y)
            } else {
                (p.x, p.y, p.z + 0.5)
            };
            let (u, v) = (((x + 0.5) * N as f32) as i32, (y * N as f32) as i32);
            let depth = (z * 255.).clamp(1., 255.) as u8;
            let radius = (r * N as f32).max(0.82);
            let w = radius.ceil() as i32;
            let offset = usize::from(self.pine) * N + usize::from(top) * N * 2 * N;
            for j in (v - w).max(3)..=(v + w).min(N as i32 - 4) {
                for i in (u - w).max(3)..=(u + w).min(N as i32 - 4) {
                    if ((i - u).pow(2) + (j - v).pow(2)) as f32 > radius * radius {
                        continue;
                    }
                    let cell = &mut self.atlas[offset + i as usize + (j as usize) * 2 * N];
                    if cell[2] <= depth {
                        *cell = [(light * 209.) as u8, if wood { 255 } else { 0 }, depth, 255];
                    }
                }
            }
        }
    }
}

impl TreeBuilder for Crown {
    fn limb(&mut self, nodes: &[(Vec3, f32)], _: u32) {
        for &[(a, radius), (b, tip)] in nodes.array_windows() {
            let steps = (a.distance(b) * 740.).ceil() as u32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                self.paint(a.lerp(b, t), radius + (tip - radius) * t, 0.58, true);
            }
        }
    }

    fn spray(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32, tapered: bool) {
        // Grow alternating lateral sprays in the local plane of the shoot.
        // A fir's needles sit in flatter ranks. The side and overhead views
        // see the same openings and the same sunlit tips.
        let depth = u.cross(v).normalize() * u.length() * if self.pine { 0.12 } else { 0.25 };
        for j in 0..11 {
            let f = (j as f32 + self.next()) / 11.;
            let edge = if tapered {
                1. - f
            } else {
                (4. * f * (1. - f)).sqrt()
            };
            let side = if j % 2 == 0 { -1. } else { 1. };
            let base = o + v * ((f - 0.5) * 0.77 - 0.053) + u * (side * 0.051);
            let shoot =
                u * (side * edge * (0.20 + self.next() * 0.22)) + v * (0.062 + self.next() * 0.10);
            let light = shade * (0.44 + 0.23 * base.y + 0.24 * self.next());
            for k in 0..21 {
                let t = (k as f32 + self.next()) / 21.;
                let jitter = vec3(self.next() - 0.5, self.next() - 0.5, self.next() - 0.5);
                let offset = u * (jitter.x * 0.17) + v * (jitter.y * 0.225) + depth * jitter.z;
                let p = base + shoot * t + offset * (1. - 0.47 * t * t);
                let size = 0.0019 + 0.0037 * self.next();
                let l = (light + 0.116 * t) * (0.76 + 0.44 * self.next());
                self.paint(p, size, l, false);
            }
        }
    }
}

pub fn generate() -> Vec<[u8; 4]> {
    // The base and all of its mip levels fit in 4/3 of the base area.
    let mut atlas = Vec::with_capacity(4 * N * N * 4 / 3);
    atlas.resize(4 * N * N, [0; 4]);
    let mut trees = Crown {
        atlas,
        rng: 765,
        pine: false,
    };
    trees.grow(false);
    trees.pine = true;
    trees.grow(true);
    trees.gaps();
    let mut data = trees.atlas;
    let mut start = 0;
    for level in 0..8 {
        let width = (2 * N) >> level;
        for j in 0..width / 2 {
            for i in 0..width / 2 {
                let k = start + (i + width * j) * 2;
                let taps = [data[k], data[k + 1], data[k + width], data[k + 1 + width]];
                let mut sum = [0u32; 4];
                for s in taps {
                    for c in 0..3 {
                        sum[c] += s[c] as u32 * s[3] as u32;
                    }
                    sum[3] += s[3] as u32;
                }
                let mut out = [0; 4];
                for c in 0..3 {
                    out[c] = (sum[c] / sum[3].max(1)) as u8;
                }
                // Small gains replace lost tips without sealing the gaps between boughs.
                let gain = if level < 3 { 104 } else { 109 };
                out[3] = (sum[3] * gain / 400).min(255) as u8;
                data.push(out);
            }
        }
        start += width * width;
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distant_crowns_keep_coverage_across_view_angles_and_mips() {
        let atlas = generate();
        let mut start = 0;
        for level in 0..9 {
            let n = N >> level;
            let end = start + 4 * n * n;
            // These levels span the switch to the billboard and the regional view.
            if (3..=6).contains(&level) {
                for species in 0..2 {
                    let mut count = [0usize; 3];
                    for y in 0..n {
                        for x in 0..n {
                            let k = start + y * 2 * n + species * n + x;
                            let front = atlas[k][3] as usize;
                            let top = atlas[k + 2 * n * n][3] as usize;
                            for (i, alpha) in
                                [front, (front + top) / 2, top].into_iter().enumerate()
                            {
                                count[i] += usize::from(alpha >= 108);
                            }
                        }
                    }
                    let coverage = count.map(|c| c as f32 / (n * n) as f32);
                    let [front, mixed, top] = coverage;
                    assert!((0.25..0.51).contains(&mixed), "level {level}: {coverage:?}");
                    assert!(
                        (front - mixed).abs() < 0.10 && (top - mixed).abs() < 0.10,
                        "level {level}: {coverage:?}"
                    );
                }
            }
            start = end;
        }
        assert_eq!(start, atlas.len());
    }
}
