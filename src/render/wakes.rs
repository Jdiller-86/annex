//! Collect intersecting pier wakes on one water plane. A tiled bit mask
//! limits the shader to local piers and keeps their overlaps continuous.
use super::Part;
use crate::camera::Lens;
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec3Swizzles, vec2};

const SIDE: usize = 16;
const MAX: usize = 128;
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Wakes {
    grid: [f32; 4],
    cells: [[u32; 4]; SIDE * SIDE],
    piers: [[[f32; 4]; 2]; MAX],
}

impl Wakes {
    pub fn build(eye: Lens, parts: &mut [Part]) -> Self {
        let mut wakes = Self::zeroed();
        let step = 176. / eye.scale;
        let start = eye.eye.xz() - step * (SIDE as f32 * 0.5);
        wakes.grid = [start.x, start.y, 1. / step, 0.];
        if parts.len() > MAX {
            let distance = |p: &Part| eye.distance_squared(Vec3::from_slice(&p.origin[..3]));
            parts.select_nth_unstable_by(MAX, |a, b| distance(a).total_cmp(&distance(b)));
        }
        for (id, part) in parts.iter().take(MAX).enumerate() {
            let [x, _, z, angle] = part.origin;
            let [length, _, width, _] = part.scale;
            let [along, across, speed, enabled] = part.color;
            let (s, c) = angle.sin_cos();
            let radius = vec2(
                c.abs() * length + s.abs() * width,
                s.abs() * length + c.abs() * width,
            ) * 0.5;
            let center = vec2(x, z) - start;
            let lo = ((center - radius) / step).floor().as_uvec2();
            let hi = ((center + radius) / step).floor().as_uvec2();
            for row in lo.y..=hi.y.min(SIDE as u32 - 1) {
                for col in lo.x..=hi.x.min(SIDE as u32 - 1) {
                    wakes.cells[row as usize * SIDE + col as usize][id / 32] |= 1u32 << (id % 32);
                }
            }
            wakes.piers[id] = [[x, z, c, -s], [along, across, length, speed * enabled]];
        }
        wakes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossing_wakes_cover_both_sides_of_a_cell_line_and_are_bounded() {
        let pier = Part::new(Vec3::ZERO, glam::vec3(48., 1., 26.), 0.8, 2., Vec3::ONE, 1.);
        let mut parts = vec![pier; MAX + 1];
        parts[0].origin[0] = 800.;
        let wakes = Wakes::build(Vec3::ZERO.into(), &mut parts);
        for i in [7, 8] {
            for j in [7, 8] {
                assert_eq!(wakes.cells[i * SIDE + j], [u32::MAX; 4]);
            }
        }
        assert_eq!(wakes.cells.iter().filter(|c| **c != [0; 4]).count(), 4);
        assert_eq!(size_of::<Wakes>(), 8208);
    }
}
