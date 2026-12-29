//! One branching pattern for the near geometry and all distant views.
//! R is leaf brightness, G is branch mask, B is relative depth, A is coverage.
//! A second layer holds the lean of each bough and how deep it is recessed.
mod projection;
mod sprays;
use crate::land::{hash, random};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;
const N: usize = 512;
const KINDS: usize = 4;
const ROW: usize = KINDS * N;
pub const SIZE: [u32; 2] = [ROW as u32, 2 * N as u32];
pub const LEVELS: u32 = 9;

/// The order matches the atlas, and the material numbers in the shader.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Species {
    Oak,
    Birch,
    Fir,
    Pine,
}
impl Species {
    pub const ALL: [Self; KINDS] = [Self::Oak, Self::Birch, Self::Fir, Self::Pine];
    /// Material of the distant projection. The branched model adds 0.3.
    pub fn material(self) -> f32 {
        1. + self as usize as f32 * 0.05
    }
    pub fn of(material: f32) -> Self {
        Self::ALL[(((material - 1.) * 20.).round() as usize).min(KINDS - 1)]
    }
    pub fn conifer(self) -> bool {
        matches!(self, Self::Fir | Self::Pine)
    }
}

// A spray grows along v, with u across it. All variation is in tree space so
// that existing instance yaw and aspect ratios expose different silhouettes.
pub(crate) trait TreeBuilder: Sized {
    const TRUNK_SIDES: u32 = 12;
    fn limb(&mut self, nodes: &[(Vec3, f32)], sides: u32);
    fn spray(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32, tapered: bool);

    fn branch(&mut self, a: Vec3, b: Vec3, radius: f32, tip: f32, sides: u32) {
        self.limb(&[(a, radius), (b, tip)], sides);
    }

    fn grow(&mut self, species: Species) {
        // Keep the root flare visible both on level planting beds and where
        // the terrain sinks the foot of a wild tree into a hillside.
        let trunk = match species {
            Species::Fir => [
                (vec3(0., -0.055, 0.), 0.071),
                (vec3(0., 0.035, 0.), 0.036),
                (vec3(-0.005, 0.118, 0.004), 0.023),
                (vec3(0.007, 0.27, 0.006), 0.019),
                (vec3(0.012, 0.48, -0.007), 0.014),
                (vec3(0.004, 0.76, -0.009), 0.007),
                (vec3(0.014, 0.99, 0.007), 0.0018),
            ],
            Species::Oak => [
                (vec3(0., -0.055, 0.), 0.075),
                (vec3(0., 0.029, 0.), 0.039),
                (vec3(0.009, 0.135, -0.003), 0.025),
                (vec3(0.005, 0.26, -0.016), 0.020),
                (vec3(-0.024, 0.463, 0.012), 0.014),
                (vec3(0.014, 0.657, 0.029), 0.008),
                (vec3(0.038, 0.848, 0.002), 0.0018),
            ],
            Species::Birch => [
                (vec3(0., -0.055, 0.), 0.058),
                (vec3(0., 0.03, 0.), 0.031),
                (vec3(-0.008, 0.13, 0.006), 0.022),
                (vec3(-0.018, 0.30, -0.004), 0.018),
                (vec3(0.010, 0.52, -0.014), 0.013),
                (vec3(0.024, 0.74, 0.008), 0.007),
                (vec3(0.008, 0.93, 0.012), 0.0018),
            ],
            Species::Pine => [
                (vec3(0., -0.055, 0.), 0.066),
                (vec3(0., 0.03, 0.), 0.035),
                (vec3(0.012, 0.16, -0.004), 0.025),
                (vec3(0.030, 0.36, 0.010), 0.021),
                (vec3(0.012, 0.56, 0.026), 0.016),
                (vec3(-0.018, 0.75, 0.012), 0.010),
                (vec3(-0.006, 0.91, -0.006), 0.0022),
            ],
        };
        self.limb(&trunk, Self::TRUNK_SIDES);
        // Sample the actual piecewise-linear stem at each fork.
        let stem = |h: f32| {
            let i = trunk.partition_point(|(p, _)| p.y < h);
            let a = trunk[i - 1].0;
            let b = trunk[i].0;
            a.lerp(b, (h - a.y) / (b.y - a.y))
        };
        match species {
            Species::Oak => oak(self, stem),
            Species::Birch => birch(self, stem),
            Species::Fir => fir(self, stem),
            Species::Pine => pine(self, stem),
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

/// Fine ascending branches around a straight stem, in a tall loose oval.
fn birch(tree: &mut impl TreeBuilder, stem: impl Fn(f32) -> Vec3) {
    let up = Vec3::Y;
    for k in 0u32..23 {
        let r = |n| random(5209 + k * 419 + n);
        let t = k as f32 / 22.;
        let along = horizontal(k as f32 * 2.39996 + r(0) * 1.1);
        let side = along.cross(up);
        let root = stem(0.17 + 0.665 * t);
        // Widest a third of the way up, with a few boughs breaking the line.
        let girth = (std::f32::consts::PI * (0.17 + 0.80 * t))
            .sin()
            .max(0.)
            .powf(0.7);
        let reach = 0.345 * girth * (0.62 + 0.52 * r(1));
        let rise = 0.050 + 0.075 * r(2) + 0.02 * t;
        let elbow = root + along * reach * 0.52 + up * rise * 0.72 + side * (r(3) - 0.5) * 0.05;
        let tip = root + along * reach + up * rise * 0.86;
        let radius = 0.0072 * (1. - 0.66 * t);
        tree.branch(root, elbow, radius, radius * 0.55, 3);
        tree.branch(elbow, tip, radius * 0.55, radius * 0.12, 3);
        let light = 0.90 + 0.16 * r(4) + 0.10 * t;
        for (j, (at, size)) in [(0.40, 0.86), (0.72, 1.), (1., 0.92)]
            .into_iter()
            .enumerate()
        {
            let q = |n| r(20 + 17 * j as u32 + n);
            let at = root.lerp(tip, at) + side * (q(0) - 0.5) * 0.10 - up * 0.022 * q(1);
            // Outer twigs hang, and expose their leaves edge-on and flat.
            for m in 0..2 {
                let across = horizontal(TAU * q(2) + m as f32 * 1.62);
                let pitch = 0.95 * (q(3 + m) - 0.42);
                let axis = up * pitch.cos() + across.cross(up) * pitch.sin();
                let s = size * (0.142 + 0.070 * q(5 + m)) * (0.72 + 0.34 * girth);
                tree.spray(
                    at,
                    across * s * 1.12,
                    axis * s * 1.10,
                    light * (0.90 + 0.20 * q(7 + m)) * (0.86 + 0.07 * j as f32),
                    false,
                );
            }
        }
    }
    for i in 0..3 {
        let across = horizontal(i as f32 * 2.1 + 0.4);
        tree.spray(stem(0.90), across * 0.13, up * 0.145, 1.16, true);
    }
}

/// A bare leaning bole under flat, separate plates of needles.
fn pine(tree: &mut impl TreeBuilder, stem: impl Fn(f32) -> Vec3) {
    let up = Vec3::Y;
    // Dead stubs mark the whorls that lost their light.
    for k in 0u32..5 {
        let r = |n| random(7741 + k * 53 + n);
        let root = stem(0.24 + 0.055 * k as f32);
        let out = horizontal(TAU * r(0)) * (0.045 + 0.05 * r(1));
        tree.branch(root, root + out - up * 0.012, 0.0042, 0.0012, 3);
    }
    for k in 0u32..15 {
        let r = |n| random(9127 + k * 433 + n);
        let t = k as f32 / 14.;
        let along = horizontal(k as f32 * 2.39996 + 0.9 * r(0));
        let side = along.cross(up);
        let root = stem(0.44 + 0.43 * t);
        let reach = (0.243 - 0.138 * t * t) * (0.66 + 0.44 * r(1));
        let elbow =
            root + along * reach * 0.55 - up * (0.018 - 0.05 * t) + side * (r(2) - 0.5) * 0.07;
        let plate = root + along * reach + up * (0.028 + 0.045 * r(3));
        let radius = 0.0105 * (1. - 0.60 * t);
        tree.branch(root, elbow, radius, radius * 0.66, 4);
        tree.branch(elbow, plate, radius * 0.66, radius * 0.2, 3);
        let light = 0.86 + 0.16 * r(4) + 0.16 * t;
        for j in 0u32..6 {
            let q = |n| r(31 + 23 * j + n);
            let ring = if j == 0 { 0. } else { 0.062 + 0.030 * q(0) };
            let out = horizontal(TAU * (j as f32 / 5. + 0.13 * q(1)));
            let at = plate + out * ring + up * (0.018 * (q(2) - 0.3) - 0.10 * ring);
            let s = 0.140 + 0.050 * q(3);
            let turn = horizontal(TAU * q(4));
            // One tilted spray for the plate and one standing tuft on it.
            tree.spray(
                at,
                turn * s * 1.25 + up * (q(5) - 0.5) * 0.06,
                turn.cross(up) * s * 1.10 + up * (q(6) - 0.5) * 0.07,
                light * (0.94 + 0.16 * q(7)),
                false,
            );
            tree.spray(
                at + up * 0.014,
                turn.cross(up) * s * 1.10,
                up * s * 0.62 + turn * (q(8) - 0.5) * 0.05,
                light * (0.90 + 0.20 * q(9)),
                false,
            );
        }
    }
    for i in 0..4 {
        let across = horizontal(i as f32 * 1.7);
        tree.spray(
            stem(0.885),
            across * 0.20,
            up * 0.13 + across.cross(up) * 0.06,
            1.14,
            false,
        );
    }
}

fn mips(mut data: Vec<[u8; 4]>) -> Vec<[u8; 4]> {
    let mut start = 0;
    for level in 0..LEVELS as usize - 1 {
        let width = ROW >> level;
        let height = (2 * N) >> level;
        for j in 0..height / 2 {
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
        start += width * height;
    }
    data
}

pub const LAYERS: u32 = 2 * KINDS as u32 + 1;

/// A colour and relief pair for each species, then the sprigs close up.
pub fn materials() -> Vec<[u8; 4]> {
    std::thread::scope(|scope| {
        let trees = Species::ALL.map(|species| scope.spawn(move || projection::build(species)));
        let sprigs = mips(sprays::make());
        let mut data = Vec::with_capacity(sprigs.len() * LAYERS as usize);
        for job in trees {
            for layer in job.join().expect("crown projection") {
                data.extend(layer);
            }
        }
        data.extend(sprigs);
        data
    })
}
