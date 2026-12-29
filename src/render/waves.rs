//! Two seamless tiles of water. The first carries wind waves, which run in
//! long broken crests. The second is the churn of a current, without any
//! direction. Slopes are stored rather than heights, together with their
//! mean square, so that distant water keeps its sheen when the crests
//! become too small to see.
use crate::land::{hash, random};
use std::f32::consts::TAU;

pub const WIDTH: usize = 512;
pub const LEVELS: u32 = 10;
pub const LAYERS: usize = 2;
const WAVES: usize = 72;

struct Wave {
    k: [f32; 2],
    slope: [f32; 2],
    phase: f32,
}

fn spectrum(layer: usize) -> Vec<Wave> {
    let r = |i: usize, salt: u32| random(hash((i * 7 + layer * 977) as u32) ^ salt);
    let (low, high): (f32, f32) = [(2., 34.), (4., 40.)][layer];
    let mut waves: Vec<Wave> = (0..WAVES)
        .map(|i| {
            let t = (i as f32 + r(i, 1)) / WAVES as f32;
            let size = low * (high / low).powf(t);
            let turn = if layer == 0 {
                // Most of the energy runs with the wind.
                let side = 2. * r(i, 2) - 1.;
                side * side.abs() * 1.05
            } else {
                r(i, 2) * TAU
            };
            let k = [(size * turn.cos()).round(), (size * turn.sin()).round()];
            let length = k[0].hypot(k[1]).max(1.);
            let steep = length.powf(-0.34) * (0.6 + 0.8 * r(i, 3));
            Wave {
                k,
                slope: k.map(|v| v / length * steep),
                phase: r(i, 4) * TAU,
            }
        })
        .collect();
    let power: f32 = waves
        .iter()
        .map(|w| 0.25 * (w.slope[0].powi(2) + w.slope[1].powi(2)))
        .sum();
    // One axis alone has a root mean square of a quarter of the range.
    let scale = 0.26 / power.sqrt();
    for wave in &mut waves {
        wave.slope = wave.slope.map(|s| s * scale);
    }
    waves
}

/// Slope in x and z, height, and mean square slope.
pub fn atlas() -> Vec<[u8; 4]> {
    let n = WIDTH;
    let mut data = Vec::new();
    for layer in 0..LAYERS {
        let waves = spectrum(layer);
        let mut level = vec![[0f32; 4]; n * n];
        std::thread::scope(|scope| {
            for (band, rows) in level.chunks_mut(n * 64).enumerate() {
                let waves = &waves;
                scope.spawn(move || {
                    for (i, out) in rows.iter_mut().enumerate() {
                        let x = (i % n) as f32 / n as f32 * TAU;
                        let z = (band * 64 + i / n) as f32 / n as f32 * TAU;
                        let mut sum = [0f32; 3];
                        for w in waves {
                            let (sin, cos) = (w.k[0] * x + w.k[1] * z + w.phase).sin_cos();
                            sum[0] += w.slope[0] * cos;
                            sum[1] += w.slope[1] * cos;
                            sum[2] += w.slope[0].hypot(w.slope[1]) * sin;
                        }
                        // Crests are sharper than troughs.
                        let crest = 1. + 0.55 * sum[2];
                        let slope = [sum[0] * crest, sum[1] * crest];
                        let square = slope[0].powi(2) + slope[1].powi(2);
                        *out = [slope[0], slope[1], sum[2] * 0.7, square];
                    }
                });
            }
        });
        let mut w = n;
        loop {
            let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
            data.extend(level.iter().map(|v| {
                [
                    byte(0.5 + 0.5 * v[0]),
                    byte(0.5 + 0.5 * v[1]),
                    byte(0.5 + 0.5 * v[2]),
                    byte(v[3]),
                ]
            }));
            if w == 1 {
                break;
            }
            level = (0..w * w / 4)
                .map(|i| {
                    let k = 2 * (i / (w / 2)) * w + 2 * (i % (w / 2));
                    let taps = [level[k], level[k + 1], level[k + w], level[k + w + 1]];
                    std::array::from_fn(|c| taps.iter().map(|t| t[c]).sum::<f32>() * 0.25)
                })
                .collect();
            w /= 2;
        }
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_repeat_without_a_seam_and_keep_their_energy() {
        let data = atlas();
        let n = WIDTH;
        let layer = data.len() / LAYERS;
        for tile in data.chunks(layer) {
            for i in 0..n {
                let [a, b] = [tile[i * n], tile[i * n + n - 1]];
                assert!(a[0].abs_diff(b[0]) < 70 && a[1].abs_diff(b[1]) < 70);
            }
            // The last level is flat, but remembers how rough the water was.
            let last = tile[layer - 1];
            assert!(last[0].abs_diff(128) < 4 && last[1].abs_diff(128) < 4);
            assert!(last[3] > 20, "{last:?}");
        }
    }
}
