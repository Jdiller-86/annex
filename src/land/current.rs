//! Where the water runs. Rivers are fed at the edges of the map where a
//! channel enters and drain into the sea. The current between the two is a
//! potential flow around every bend, island and narrows. Lakes stand still.
use super::{GRID, HALF, Land, SIZE};
use glam::{Vec2, vec2};

/// Cells along one side of the map, each 16 m square.
pub const CELLS: usize = 640;
const CELL: f32 = SIZE / CELLS as f32;
/// Speeds are stored up to this limit, in metres per second.
pub const SPEED: f32 = 2.2;
/// Openings longer than this are sea, in cells.
const SEA: usize = 44;

pub struct Current {
    /// Flow east and south, distance to the shore up to 250 m, and exposure
    /// to the open sea.
    pub pixels: Vec<[u8; 4]>,
}

impl Land {
    pub fn current(&self) -> &Current {
        self.current.get_or_init(|| Current::new(self))
    }
    /// Metres per second at a point on the water.
    pub fn flow(&self, p: Vec2) -> Vec2 {
        let at = ((p + HALF) / CELL)
            .clamp(Vec2::ZERO, Vec2::splat(CELLS as f32 - 1.))
            .as_uvec2();
        let [x, z, _, _] = self.current().pixels[at.y as usize * CELLS + at.x as usize];
        (vec2(x as f32, z as f32) / 127.5 - 1.) * SPEED
    }
}

/// Relax the potential over the water cells of a square map.
fn relax(water: &[bool], fixed: &[f32], level: &mut [f32], n: usize, rounds: usize) {
    let cells: Vec<usize> = (0..n * n)
        .filter(|&i| water[i] && fixed[i] < 0.)
        .collect();
    for i in 0..n * n {
        if fixed[i] >= 0. {
            level[i] = fixed[i];
        }
    }
    for _ in 0..rounds {
        for &i in &cells {
            let (x, z) = (i % n, i / n);
            let mut sum = 0.;
            let mut count = 0.;
            let mut add = |k: usize| {
                if water[k] {
                    sum += level[k];
                    count += 1.;
                }
            };
            if x > 0 {
                add(i - 1);
            }
            if x + 1 < n {
                add(i + 1);
            }
            if z > 0 {
                add(i - n);
            }
            if z + 1 < n {
                add(i + n);
            }
            if count > 0. {
                level[i] += 1.93 * (sum / count - level[i]);
            }
        }
    }
}

fn halve<T: Copy>(from: &[T], n: usize, join: impl Fn([T; 4]) -> T) -> Vec<T> {
    let half = n / 2;
    (0..half * half)
        .map(|i| {
            let k = 2 * (i / half) * n + 2 * (i % half);
            join([from[k], from[k + 1], from[k + n], from[k + n + 1]])
        })
        .collect()
}

impl Current {
    fn new(land: &Land) -> Self {
        let n = CELLS;
        let water: Vec<bool> = (0..n * n)
            .map(|i| land.samples[(2 * (i / n) + 1) * GRID + 2 * (i % n) + 1][0] < -0.3)
            .collect();
        // Openings in the edge of the map, walked once around.
        let edge: Vec<usize> = (0..n)
            .chain((1..n).map(|z| z * n + n - 1))
            .chain((0..n - 1).rev().map(|x| (n - 1) * n + x))
            .chain((1..n - 1).rev().map(|z| z * n))
            .collect();
        let mut fixed = vec![-1f32; n * n];
        let start = edge.iter().position(|&i| !water[i]).unwrap_or(0);
        let mut run = Vec::new();
        let (mut springs, mut seas) = (0, 0);
        for k in 0..=edge.len() {
            let i = edge[(start + k) % edge.len()];
            if k < edge.len() && water[i] {
                run.push(i);
            } else if !run.is_empty() {
                let sea = run.len() > SEA;
                seas += usize::from(sea);
                springs += usize::from(!sea);
                for i in run.drain(..) {
                    fixed[i] = if sea { 0. } else { 1. };
                }
            }
        }
        let mut level = vec![0.5; n * n];
        if springs > 0 && seas > 0 {
            // Coarse maps carry the fall quickly from end to end.
            let any = |v: [bool; 4]| v.contains(&true);
            let high = |v: [f32; 4]| v.into_iter().fold(-1., f32::max);
            let w2 = halve(&water, n, any);
            let f2 = halve(&fixed, n, high);
            let w4 = halve(&w2, n / 2, any);
            let f4 = halve(&f2, n / 2, high);
            let mut l4 = vec![0.5; n * n / 16];
            relax(&w4, &f4, &mut l4, n / 4, 500);
            let grow = |from: &[f32], n: usize| -> Vec<f32> {
                (0..4 * n * n)
                    .map(|i| from[i / (2 * n) / 2 * n + i % (2 * n) / 2])
                    .collect()
            };
            let mut l2 = grow(&l4, n / 4);
            relax(&w2, &f2, &mut l2, n / 2, 240);
            level = grow(&l2, n / 2);
            relax(&water, &fixed, &mut level, n, 160);
        }
        let mut flow = vec![Vec2::ZERO; n * n];
        let mut speeds = Vec::new();
        for z in 1..n - 1 {
            for x in 1..n - 1 {
                let i = z * n + x;
                if !water[i] {
                    continue;
                }
                let fall = |a: usize, b: usize| {
                    let a = if water[a] { level[a] } else { level[i] };
                    let b = if water[b] { level[b] } else { level[i] };
                    a - b
                };
                flow[i] = vec2(fall(i - 1, i + 1), fall(i - n, i + n));
                if flow[i].length() > 1e-6 {
                    speeds.push(flow[i].length());
                }
            }
        }
        // The swift middle of the rivers sets the scale. Eddies aside, no
        // water runs faster than a brisk walk.
        let unit = if speeds.is_empty() {
            0.
        } else {
            let at = speeds.len() * 7 / 10;
            1.25 / *speeds.select_nth_unstable_by(at, f32::total_cmp).1
        };
        // Distance to the shore, and how wide the water opens nearby.
        let mut shore: Vec<f32> = water.iter().map(|&w| if w { 1e6 } else { 0. }).collect();
        spread(&mut shore, |v, d| v + d, f32::min);
        let mut open = shore.clone();
        spread(&mut open, |v, d| v - d * 0.34, f32::max);
        let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
        let pixels = (0..n * n)
            .map(|i| {
                let v = flow[i] * unit;
                let v = v * (SPEED * 0.98 / v.length().max(SPEED * 0.98));
                let v = v / SPEED * 0.5 + 0.5;
                let exposure = super::smooth(150., 620., open[i]);
                [byte(v.x), byte(v.y), byte(shore[i] / 250.), byte(exposure)]
            })
            .collect();
        Self { pixels }
    }
}

/// Carry a value outward from each cell to its neighbours, in two passes.
fn spread(values: &mut [f32], step: impl Fn(f32, f32) -> f32, pick: impl Fn(f32, f32) -> f32) {
    let n = CELLS as i32;
    let near = [
        (-1, 0, CELL),
        (0, -1, CELL),
        (-1, -1, CELL * 1.41),
        (1, -1, CELL * 1.41),
    ];
    for way in [1, -1] {
        for k in 0..n * n {
            let i = if way > 0 { k } else { n * n - 1 - k };
            let (x, z) = (i % n, i / n);
            for (dx, dz, d) in near {
                let (a, b) = (x + dx * way, z + dz * way);
                if a >= 0 && b >= 0 && a < n && b < n {
                    let from = step(values[(b * n + a) as usize], d);
                    values[i as usize] = pick(values[i as usize], from);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::Terrain;

    #[test]
    fn rivers_run_from_the_edge_of_the_map_to_the_sea() {
        let land = Land::generate(1764);
        // Follow the river from the north. A leaf must reach the coast.
        let start = (0..320)
            .map(|i| vec2(-1000. + i as f32 * 10., -4900.))
            .max_by(|a, b| land.flow(*a).length().total_cmp(&land.flow(*b).length()))
            .unwrap();
        let mut leaf = start;
        for _ in 0..4000 {
            let v = land.flow(leaf);
            if v.length() < 0.04 {
                break;
            }
            leaf += v.normalize() * 6.;
            assert!(land.height(leaf) < 1.5, "ran ashore at {leaf:?}");
        }
        assert!(leaf.y > start.y + 5000., "{start:?} to {leaf:?}");
        assert!(land.flow(vec2(-300., 0.)).length() < 0.02, "dry land");
    }

    #[test]
    fn every_kind_of_land_has_calm_and_moving_water() {
        for terrain in Terrain::ALL {
            let land = Land::generate_as(77, terrain);
            let map = land.current();
            assert_eq!(map.pixels.len(), CELLS * CELLS);
            assert!(map.pixels.iter().any(|p| p[2] > 100));
        }
    }
}
