//! The same lattice drives picking, grading, water depth and terrain vertices.
use glam::{Vec2, Vec3, vec2, vec3};
pub(crate) mod current;
pub(crate) mod horizon;
mod terrain;
pub use terrain::{Terrain, Watershed};

pub const CHUNK: f32 = 256.0;
pub const COUNT: usize = 40;
pub const SIZE: f32 = COUNT as f32 * CHUNK;
pub const HALF: f32 = SIZE * 0.5;
pub const STEP: f32 = 8.;
pub const GRID: usize = (SIZE / STEP) as usize + 1;
pub const DEFAULT_SEED: u32 = 1764;

pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}

pub fn random(x: u32) -> f32 {
    (hash(x) >> 8) as f32 * (1. / 16_777_216.)
}

pub fn pair(x: i32, y: i32) -> u32 {
    (x as u32).wrapping_mul(0x9e3779b1) ^ (y as u32).wrapping_mul(0x85ebca77)
}

pub fn noise(p: Vec2, seed: u32) -> f32 {
    let i = p.floor().as_ivec2();
    let r = p - p.floor();
    let s = r * r * (Vec2::splat(3.) - 2. * r);
    let point = |x, z| random(seed ^ pair(x, z));
    let a = point(i.x, i.y);
    let b = point(i.x + 1, i.y);
    let c = point(i.x, i.y + 1);
    let d = point(i.x + 1, i.y + 1);
    (a + (b - a) * s.x) * (1. - s.y) + (c + (d - c) * s.x) * s.y
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn chunk_center(i: usize) -> Vec2 {
    (vec2((i % COUNT) as f32, (i / COUNT) as f32) + 0.5) * CHUNK - HALF
}

pub fn chunk_index(p: Vec2) -> usize {
    let q = ((p + HALF) / CHUNK).clamp(Vec2::ZERO, Vec2::splat(COUNT as f32 - 1.));
    q.x as usize + q.y as usize * COUNT
}

pub fn inside(p: Vec2) -> bool {
    p.abs().max_element() <= HALF
}

pub fn world(p: Vec2, h: f32) -> Vec3 {
    vec3(p.x, h, p.y)
}

pub struct Land {
    pub seed: u32,
    pub terrain: Terrain,
    /// Height, x and z components of the upward normal, and moisture.
    pub samples: Vec<[f32; 4]>,
    pub bounds: Vec<[f32; 2]>,
    current: std::sync::OnceLock<current::Current>,
}

fn geography(seed: u32, p: Vec2) -> [f32; 4] {
    let n = |scale, salt| noise(p * (1.0_f32 / scale), seed ^ salt);
    let phase = random(seed) * 6.2831855;
    let river = 810.
        + 350. * (p.y * 0.00151 + phase).sin()
        + 140. * (p.y * 0.0034 - phase).sin()
        + 165. * (n(660., 12) - 0.5);
    let width = 73. + 65. * n(395., 37) + 260. * smooth(1300., 4200., p.y);
    let fork =
        -2100. + 240. * (p.x * 0.002 + phase).sin() + 0.22 * p.x + (n(460., 87) - 0.5) * 175.;
    let channel =
        ((p.x - river).abs() - width).min((p.y - fork).abs() - 50. + (p.x - river).max(0.));
    let waves = 770. * (n(1500., 4) - 0.5) + 170. * (n(410., 5) - 0.5) + 45. * (n(115., 97) - 0.5);
    let coast = 3920. - p.y - (p.x - 2500.).max(0.) * 0.87 + waves;
    let d = channel.min(coast) + 11. * (n(55., 3) - 0.5);
    let uplift = smooth(
        2200.,
        4750.,
        p.x.abs().max(-p.y) + 640. * (n(1080., 72) - 0.5),
    );
    let ridges = 1. - (2. * n(990., 7) - 1.).abs();
    let rough = n(370., 8) * 0.27 + n(140., 9) * 0.09 + n(55., 10) * 0.04 + n(19., 11) * 0.011;
    let hills = uplift * (90. + 590. * (0.53 * ridges + rough).powi(2));
    let plain = 7. + 22. * n(1450., 14) + 5.5 * n(540., 15) + 1.4 * n(155., 16) + 0.24 * n(45., 17);
    let shelf = d.clamp(-130., 125.) * 0.064 + (n(64., 43) - 0.5) * 0.65;
    let h = shelf + smooth(0., 440., d) * (plain - 8.) + smooth(50., 1100., d) * hills;
    let wet = (0.12
        + 0.56 * n(680., 24)
        + 0.23 * n(155., 25)
        + 0.13 * n(57., 26)
        + 0.21 * (1. - smooth(0., 160., d))
        - 0.0011 * h)
        .clamp(0., 1.);
    [h, 0., 0., wet]
}

impl Land {
    /// Warp the broad forest stands with the hillside drainage. The same
    /// continuous field determines both the floor and its actual trees.
    pub(crate) fn woodland(&self, p: Vec2, wet: f32) -> f32 {
        let field = |v: Vec2, k| noise(v, self.seed ^ k);
        let bend = (vec2(field(p / 147., 73), field(p / 147., 41)) - 0.5) * 74.;
        let q = p + bend;
        let soil =
            0.486 * field(q / 245., 140) + 0.287 * field((p + 0.57 * bend) / 71., 29) + 0.227 * wet;
        let rain = field((q + vec2(0.43, -0.23) * bend) / 167., 364);
        let edge = field(p / 29., 811);
        // Narrow bands join otherwise separate woods. Thin young growth
        // in the grassland preserves clearings between the larger stands.
        let shelter = 1. - smooth(0.017, 0.113, (rain + 0.08 * (edge - 0.5) - 0.49).abs());
        let t = soil + 0.081 * (edge - 0.5);
        let mature = 0.79 * smooth(0.518, 0.602, t);
        let scrub = 0.16 * smooth(0.429, 0.526, t);
        let fringe = 0.37 * shelter * smooth(0.23, 0.53, t + 0.055 * wet);
        (0.018 + scrub + mature + fringe).min(0.996)
    }

    pub fn generate(seed: u32) -> Self {
        Self::generate_as(seed, Terrain::Basin)
    }
    pub fn generate_as(seed: u32, terrain: Terrain) -> Self {
        let shape = &Watershed::new(seed, terrain);
        let mut samples = vec![[0.; 4]; GRID * GRID];
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(12));
        let rows = GRID.div_ceil(workers);
        std::thread::scope(|scope| {
            for (k, strip) in samples.chunks_mut(rows * GRID).enumerate() {
                scope.spawn(move || {
                    for (i, s) in strip.iter_mut().enumerate() {
                        let p = vec2((i % GRID) as f32, (k * rows + i / GRID) as f32) * STEP - HALF;
                        *s = shape.sample(p);
                    }
                });
            }
        });
        let mut bounds = vec![[f32::MAX, f32::MIN]; COUNT * COUNT];
        for j in 0..GRID {
            for i in 0..GRID {
                let k = j * GRID + i;
                let dx =
                    samples[k + usize::from(i + 1 < GRID)][0] - samples[k - usize::from(i > 0)][0];
                let dz = samples[k + GRID * usize::from(j + 1 < GRID)][0]
                    - samples[k - GRID * usize::from(j > 0)][0];
                let normal = vec3(-dx, 2. * STEP, -dz).normalize();
                samples[k][1] = normal.x;
                samples[k][2] = normal.z;
                // A patch shares its outer row and column with the next patch.
                // Account for those vertices on both sides of a cliff or ridge.
                let h = samples[k][0];
                for y in j.saturating_sub(1) / 32..=(j / 32).min(COUNT - 1) {
                    for x in i.saturating_sub(1) / 32..=(i / 32).min(COUNT - 1) {
                        let b = &mut bounds[y * COUNT + x];
                        b[0] = b[0].min(h);
                        b[1] = b[1].max(h);
                    }
                }
            }
        }
        Self {
            seed,
            samples,
            terrain,
            bounds,
            current: Default::default(),
        }
    }

    /// Barycentric interpolation across the same diagonal as the terrain index buffer.
    #[inline]
    pub fn sample(&self, p: Vec2) -> [f32; 4] {
        let v = ((p + HALF) / STEP).clamp(Vec2::ZERO, Vec2::splat((GRID - 1) as f32));
        let i = (v.x as usize).min(GRID - 2);
        let j = (v.y as usize).min(GRID - 2);
        let k = j * GRID + i;
        let a = v.x - i as f32;
        let b = v.y - j as f32;
        let at = |n: usize| self.samples[k + n];
        let (s0, s1, s2, u, v) = if a + b <= 1. {
            (at(0), at(1), at(GRID), a, b)
        } else {
            (at(GRID + 1), at(GRID), at(1), 1. - a, 1. - b)
        };
        std::array::from_fn(|n| s0[n] + (s1[n] - s0[n]) * u + (s2[n] - s0[n]) * v)
    }

    #[inline]
    pub fn height(&self, p: Vec2) -> f32 {
        self.sample(p)[0]
    }
    pub fn ground(&self, p: Vec2) -> Vec3 {
        world(p, self.height(p).max(0.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_watershed_and_edges() {
        let land = Land::generate(DEFAULT_SEED);
        assert_eq!(land.samples.len(), 1281 * 1281);
        for p in [Vec2::ZERO, vec2(-HALF, HALF), vec2(1024., -512.)] {
            assert_eq!(land.height(p), geography(DEFAULT_SEED, p)[0]);
            assert_ne!(land.height(p), geography(128, p)[0]);
        }
        let sea = land.samples.iter().filter(|s| s[0] < 0.).count();
        assert!(sea > 120_000 && sea < 760_000);
        for i in 0..COUNT * COUNT {
            assert_eq!(chunk_index(chunk_center(i)), i);
        }
        assert!(land.height(Vec2::ZERO) > 5.);
        assert!(land.bounds.iter().any(|b| b[1] > 300.));
    }
}
