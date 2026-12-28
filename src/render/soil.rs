//! Bake substrate variations once when a landscape is loaded. A player can
//! clear the trees, but the same soil and surrounding ridges remain.
use crate::land::{GRID, HALF, Land, STEP, Terrain, noise, smooth};
use glam::{Vec2, vec2};

// Horizons are measured in metres per metre. Looking along four opposite
// pairs keeps a simple planar slope neutral in the drainage channel.
fn relief(heights: &[[f32; 4]], x: usize, y: usize) -> (f32, f32) {
    let h = heights[y * GRID + x][0];
    let mut shelter = 0.;
    let mut concavity = 0.;
    for (dx, dy) in [(1isize, 0isize), (0, 1), (1, 1), (1, -1)] {
        let step = if dx * dy == 0 {
            STEP
        } else {
            STEP * std::f32::consts::SQRT_2
        };
        let mut a = 0f32;
        let mut b = 0f32;
        for r in [2, 8, 32] {
            let slope = |s: isize| {
                let ix = x.saturating_add_signed(s * dx).min(GRID - 1);
                let iy = y.saturating_add_signed(s * dy).min(GRID - 1);
                (heights[iy * GRID + ix][0] - h) / (step * r as f32)
            };
            let pos = slope(r);
            let neg = slope(-r);
            a = a.max(pos);
            b = b.max(neg);
            concavity += (pos + neg).clamp(-0.14, 0.14);
        }
        shelter += a.min(1.) + b.min(1.);
    }
    (shelter / 8., (0.5 + concavity * 1.4).clamp(0., 1.))
}

fn pigment(land: &Land, p: Vec2, h: f32) -> f32 {
    // A continuous family of salt marsh, meadow and upland colours.
    let climate = match land.terrain {
        Terrain::Basin => 0.43,
        Terrain::Sound => 0.67,
        Terrain::Highlands => 0.54,
        Terrain::Delta => 0.24,
    };
    let warp = noise(p / 119., land.seed ^ 6004) - 0.5;
    let bed = noise(
        (p + vec2(2.1, -1.65) * h + warp * 76.) / 291.,
        land.seed ^ 61,
    );
    climate + 0.48 * (bed - 0.5) + 0.31 * warp + 0.16 * smooth(90., 400., h)
}

pub fn atlas(land: &Land) -> Vec<[u8; 4]> {
    let mut pixels = vec![[0; 4]; GRID * GRID];
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(12));
    let stride = GRID * GRID.div_ceil(workers);
    std::thread::scope(|scope| {
        for (band, rows) in pixels.chunks_mut(stride).enumerate() {
            scope.spawn(move || {
                for (i, dest) in rows.iter_mut().enumerate() {
                    let index = band * stride + i;
                    let (x, y) = (index % GRID, index / GRID);
                    let p = vec2(x as f32, y as f32) * STEP - HALF;
                    let [h, _, _, wet] = land.samples[index];
                    let woods = (smooth(0.05, 0.92, land.woodland(p, wet)) * 0.92)
                        * smooth(1., 6., h)
                        * (1. - smooth(320., 423., h));
                    let (shelter, drainage) = relief(&land.samples, x, y);
                    *dest = [woods, shelter, drainage, pigment(land, p, h)]
                        .map(|v| (v * 255. + 0.5) as u8);
                }
            });
        }
    });
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slopes_shed_water_and_hollows_hold_it() {
        let mut field = vec![[0.; 4]; GRID * GRID];
        let c = GRID / 2;
        assert_eq!(relief(&field, c, c), (0., 0.5));
        for y in c - 32..=c + 32 {
            for x in c - 32..=c + 32 {
                field[y * GRID + x][0] = (x as f32 - c as f32) * 2.;
            }
        }
        let (blocked, landform) = relief(&field, c, c);
        assert!(blocked > 0.);
        assert_eq!(landform, 0.5);
        field[c * GRID + c][0] = -6.;
        let (shade, basin) = relief(&field, c, c);
        assert!(shade > blocked && basin > 0.9);
        field[c * GRID + c][0] = 6.;
        assert!(relief(&field, c, c).1 < 0.1);
        for y in [0, GRID - 1] {
            for x in [0, GRID - 1] {
                assert_eq!(relief(&field, x, y), (0., 0.5));
            }
        }
    }
}
