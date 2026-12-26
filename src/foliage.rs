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
    const TRUNK_SIDES: u32 = 8;
    fn branch(&mut self, a: Vec3, b: Vec3, radius: f32, tip: f32, sides: u32);
    fn spray(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32, tapered: bool);

    fn grow(&mut self, pine: bool) {
        let stem = |h: f32| {
            if pine {
                vec3(0.014 * h, h, 0.007 * h)
            } else {
                // A slight dogleg where the main boughs fork.
                let bend = (h - 0.25).clamp(0., 0.23);
                vec3(0.065 * h - 0.19 * bend, h, 0.13 * bend - 0.017 * h)
            }
        };
        let tip = if pine { 0.99 } else { 0.87 };
        self.branch(stem(-0.055), stem(0.104), 0.045, 0.024, Self::TRUNK_SIDES);
        self.branch(stem(0.104), stem(0.25), 0.024, 0.020, Self::TRUNK_SIDES);
        self.branch(stem(0.25), stem(0.48), 0.020, 0.014, Self::TRUNK_SIDES);
        self.branch(stem(0.48), stem(tip), 0.014, 0.0018, Self::TRUNK_SIDES);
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
    let whorls = [5, 5, 5, 4, 5, 4, 4, 4, 3, 3, 3];
    for (level, count) in whorls.into_iter().enumerate() {
        let age = level as f32 / (whorls.len() - 1) as f32;
        let t = age * (1.20 - 0.20 * age);
        let phase = random(712 + level as u32) * TAU;
        let taper = 1. - t * (0.75 + 0.15 * t * t);
        let height = 0.235 + 0.70 * t;
        // Dense inner shoots connect the whorls, especially near the leader.
        for k in 0..2 {
            let dir = horizontal(phase + k as f32 * 1.67);
            tree.spray(
                stem(height - 0.015),
                dir * (0.089 + 0.38 * taper),
                (up + dir.cross(up) * 0.34) * (0.129 + 0.113 * taper),
                0.93 + t * 0.12,
                false,
            );
        }
        for i in 0..count {
            let r = |k| random(851 + level as u32 * 677 + 91 * i + k);
            let along = horizontal(phase + TAU * (i as f32 + 0.46 * r(0)) / count as f32);
            let side = along.cross(up);
            let root = stem(height + 0.050 * (r(1) - 0.5));
            let scale = taper * (0.74 + 0.33 * r(2));
            let end =
                root + along * (0.353 * scale) - up * (0.05 + 0.048 * r(3) - 0.055 * t) * scale;
            let radius = 0.0055 * scale + 0.0007;
            let mut bend = root.lerp(end, 0.53);
            if t < 0.53 {
                bend += (side * (r(4) - 0.5) * 0.074 - up * (0.012 + 0.029 * r(5))) * scale;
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
                        - up * (0.008 + rand(3) * 0.101 - 0.029 * t))
                        * s;
                    let across = (side * 0.171 - along * sign * 0.119
                        + up * sign * (0.266 * rand(4) - 0.113))
                        * s;
                    tree.spray(
                        anchor + axis * 0.33,
                        across,
                        axis * 1.48,
                        0.95 + 0.23 * rand(5) + j as f32 * 0.034,
                        j > 0 && (k == 1 || j == 2),
                    );
                }
            }
            let shoot = (along * 0.145 + up * (0.013 + 0.05 * r(75))) * (scale + 0.083);
            tree.spray(
                end - shoot * 0.19,
                (up * 0.139 + side * 0.122) * (scale + 0.083),
                shoot,
                1.025 + 0.15 * r(76),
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
        let along = horizontal(k as f32 * 2.39996 + r(0) * 0.81);
        let side = along.cross(up);
        let root = stem(0.205 + t * 0.49 + r(1) * 0.045);
        let crown = stem(0.452 + t * 0.365 + (r(2) - 0.5) * 0.071)
            + along * ((0.288 - 0.235 * t * t * t) * (0.78 + 0.27 * r(3)));
        let elbow = root.lerp(crown, 0.36 + 0.21 * r(6)) + side * ((r(4) - 0.5) * 0.104)
            - up * (0.064 * r(5));
        let radius = 0.012 * (1. - 0.66 * t);
        tree.branch(root, elbow, radius, radius * 0.76, 5);
        // Fork each scaffold into a few distinct lobes. Cluster the twigs
        // around these, leaving windows between the lobes and under the crown.
        for lobe in 0u32..3 {
            let rand = |n| r(8 + lobe * 110 + n);
            let center = crown
                + side * ((lobe as f32 - 1.) * 0.098 + 0.046 * (rand(0) - 0.5))
                + along * ((rand(1) - 0.5) * 0.103)
                + up * ((rand(2) - 0.53) * 0.132);
            let fork = elbow.lerp(center, 0.56) + side * (0.049 * (rand(3) - 0.5));
            tree.branch(elbow, fork, radius * 0.63, radius * 0.36, 3);
            let light = 0.91 + 0.224 * rand(4) + 0.072 * t;
            for j in 0u32..3 {
                let q = |n| rand(6 + j * 32 + n);
                let out = horizontal(TAU * (rand(5) + j as f32 / 3.));
                let twig = center + out * (0.034 + q(0) * 0.039) + up * ((q(1) - 0.5) * 0.087);
                tree.branch(fork, twig, radius * 0.29, radius * 0.071, 3);
                let size = 0.17 + 0.089 * q(2);
                for m in 0u32..2 {
                    let across = horizontal(TAU * q(3) + m as f32 * 1.56);
                    let angle = 1.88 * q(4 + m) - 0.75;
                    let axis = up * angle.cos() + across.cross(up) * angle.sin();
                    tree.spray(
                        twig + axis * 0.010,
                        across * size,
                        axis * size * 0.90,
                        light * (0.92 + 0.16 * q(7 + m)),
                        false,
                    );
                }
            }
            tree.spray(
                center,
                side * 0.22,
                (along + up * (rand(97) - 0.5)) * 0.21,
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
                0.47 * noise(p / 18., 692) + 0.34 * noise(p / 6., 938) + 0.19 * noise(p / 2., 914);
            pixel[0] = (pixel[0] as f32 * (0.43 + patch * 1.12)) as u8;
            pixel[3] = (255. * smooth(0.27, 0.51, patch)) as u8;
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
    fn branch(&mut self, a: Vec3, b: Vec3, radius: f32, tip: f32, _: u32) {
        let steps = (a.distance(b) * 740.).ceil() as u32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.paint(a.lerp(b, t), radius + (tip - radius) * t, 0.58, true);
        }
    }

    fn spray(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32, tapered: bool) {
        // Scatter groups of leaves along the shoot instead of filling a
        // bounding ellipsoid. Both views see the same holes and leaf tips.
        // Flatter needle clusters leave gaps between the lower boughs.
        let extent = if tapered { 0.13 } else { 0.179 };
        let radius = u.length() * extent * vec3(1., if self.pine { 0.40 } else { 0.67 }, 1.);
        for j in 0..10 {
            let f = (j as f32 + self.next()) * 0.1;
            let edge = if tapered {
                1. - f
            } else {
                (4. * f * (1. - f)).sqrt()
            };
            let side = if j % 2 == 0 { -1. } else { 1. };
            let center = o + u * side * edge * (0.12 + self.next() * 0.24) + v * (f - 0.5) * 0.81;
            let light = shade * (0.48 + 0.19 * center.y + 0.29 * self.next());
            for _ in 0..23 {
                let p = vec3(self.next() - 0.5, self.next() - 0.5, self.next() - 0.5) * 2.;
                let size = 0.0016 + 0.0038 * self.next();
                let l = (light + 0.14 * p.y) * (0.72 + 0.48 * self.next());
                self.paint(center + p * radius, size, l, false);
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
