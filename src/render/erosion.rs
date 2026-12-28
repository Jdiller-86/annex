//! Gullies and spurs too fine for the terrain lattice. The pattern follows
//! the fall of each slope, so flat building land keeps its plain surface.
//! It changes only the shading: heights, water and grading are untouched.
use crate::land::{HALF, Land, SIZE, pair, random, smooth};
use glam::{IVec2, Vec2, ivec2, vec2};

pub const WIDTH: usize = 2048;
pub const LEVELS: u32 = 12;
/// Lean of the surface, in metres per metre, at the limits of the map.
pub const LEAN: f32 = 1.4;

/// One scale of parallel furrows running down `fall`: height and slope.
fn furrows(p: Vec2, fall: Vec2) -> [f32; 3] {
    let base = p.floor();
    let f = p - base;
    let base = base.as_ivec2();
    let across = fall.perp() * std::f32::consts::TAU;
    let mut sum = [0f32; 3];
    let mut total = 0.;
    for y in -1..=2 {
        for x in -1..=2 {
            let c: IVec2 = base + ivec2(x, y);
            let id = pair(c.x, c.y);
            let at =
                f - vec2(x as f32, y as f32) + 0.5 - vec2(random(id), random(id ^ 0x7a1)) * 0.9;
            let w = (-2.2 * at.length_squared()).exp();
            let (sin, cos) = at.dot(across).sin_cos();
            sum[0] += cos * w;
            sum[1] -= sin * w * across.x;
            sum[2] -= sin * w * across.y;
            total += w;
        }
    }
    sum.map(|v| v / total)
}

/// Slope added to the terrain, and whether the point is a crest or a gully.
fn carve(land: &Land, p: Vec2) -> [f32; 3] {
    let [h, nx, nz, _] = land.sample(p);
    let up = (1. - nx * nx - nz * nz).max(0.04).sqrt();
    let slope = -vec2(nx, nz) / up;
    let steep = slope.length();
    // Beaches and gentle meadows stay smooth. Real slopes erode quickly.
    let strength = smooth(0.09, 0.42, steep) * smooth(2., 22., h);
    if strength <= 0. {
        return [0.; 3];
    }
    let mut lean = Vec2::ZERO;
    let mut height = 0.;
    let mut size = 118.;
    let mut amp = 1.;
    let fall = slope / steep.max(0.2) * 0.95;
    for _ in 0..4 {
        // Smaller channels drain into the sides of the larger ones.
        let along = fall + lean * 0.62;
        let along = along / along.length().max(1.);
        let [v, x, z] = furrows(p / size + land.seed as f32 * 0.013, along);
        height += amp * v;
        lean += vec2(x, z) * amp * 0.085;
        size *= 0.49;
        amp *= 0.66;
    }
    let cut = strength * (0.55 + 0.75 * steep.min(1.));
    [lean.x * cut, lean.y * cut, height * 0.42 * strength]
}

/// Lean in x and z, crest or gully, and how strongly the ground is eroded.
pub fn atlas(land: &Land) -> Vec<[u8; 4]> {
    let n = WIDTH;
    let mut data = Vec::with_capacity(n * n * 4 / 3 + 16);
    data.resize(n * n, [128u8; 4]);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(16));
    // Mountains fill some bands and miss others, so hand out small ones.
    let bands: Vec<_> = data.chunks_mut(n * 16).enumerate().collect();
    let queue = std::sync::Mutex::new(bands);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some((band, part)) = queue.lock().unwrap().pop() else {
                        break;
                    };
                    for (i, out) in part.iter_mut().enumerate() {
                        let cell = vec2((i % n) as f32, (band * 16 + i / n) as f32) + 0.5;
                        let [x, z, crest] = carve(land, cell * (SIZE / n as f32) - HALF);
                        let byte = |v: f32| ((0.5 + 0.5 * v).clamp(0., 1.) * 255. + 0.5) as u8;
                        *out = [byte(x / LEAN), byte(z / LEAN), byte(crest), 0];
                    }
                }
            });
        }
    });
    let mut start = 0;
    let mut w = n;
    while w > 1 {
        for y in 0..w / 2 {
            for x in 0..w / 2 {
                let k = start + 2 * (x + y * w);
                let taps = [data[k], data[k + 1], data[k + w], data[k + w + 1]];
                data.push(std::array::from_fn(|c| {
                    (taps.iter().map(|t| t[c] as u32).sum::<u32>().div_ceil(4)) as u8
                }));
            }
        }
        start += w * w;
        w /= 2;
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slopes_erode_and_building_land_stays_plain() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        assert_eq!(carve(&land, Vec2::ZERO), [0.; 3]);
        let mut steep = 0;
        let mut rough = 0;
        for i in 0..4000u32 {
            let p = (vec2(random(i), random(i ^ 919)) - 0.5) * SIZE * 0.99;
            let [h, nx, nz, _] = land.sample(p);
            let cut = carve(&land, p);
            assert!(cut.iter().all(|v| v.is_finite()));
            if h < 2. || nx.hypot(nz) < 0.08 {
                assert_eq!(cut, [0.; 3], "{p}");
            } else if nx.hypot(nz) > 0.35 {
                steep += 1;
                rough += usize::from(cut[0].hypot(cut[1]) > 0.05);
            }
        }
        assert!(steep > 50 && rough * 10 > steep * 6, "{rough} of {steep}");
    }
}
