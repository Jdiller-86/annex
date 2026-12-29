//! A low-frequency approximation of indirect light from buildings at night.
//! Splat occupied footprints into two channels (warm and cool sources). Reuse
//! this map while the camera moves, including when light sources leave view.
use super::*;
use crate::{
    city::{City, Zone},
    land::{HALF, SIZE},
    simulation::Simulation,
};
use glam::{Vec2, vec2};

const N: usize = 160;
const CELL: f32 = SIZE / N as f32;
// Continue the spatial map with a dense table of lights by parcel ID.
// Only upload as many rows as this city actually uses.
const OFFSET: usize = N * N;
const HEIGHT: usize = N + (crate::overlay::ROADS as usize).div_ceil(N);
pub(super) struct Glow {
    pub texture: Texture,
    pub revision: Option<(u64, u64)>,
    light: Vec<Vec2>,
    bytes: Vec<[u8; 2]>,
}
impl Glow {
    pub fn new(d: &Device) -> Self {
        Self {
            texture: image(
                d,
                "district irradiance",
                [N as u32, HEIGHT as u32],
                TextureFormat::Rg8Unorm,
                TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            ),
            revision: None,
            light: vec![Vec2::ZERO; N * N],
            bytes: vec![[0; 2]; N * N],
        }
    }
    pub fn update(&mut self, queue: &Queue, scene: u64, city: &City, sim: &Simulation) {
        // Loading on the same terrain rebuilds the scene but resets the simulation counter.
        let revision = (scene, sim.revision);
        if self.revision == Some(revision) {
            return;
        }
        project(city, sim, &mut self.light);
        for (v, dst) in self.light.iter().zip(&mut self.bytes) {
            let flux = *v / (0.97 + 0.79 * v.element_sum());
            *dst = (flux * 255.).to_array().map(|x| x as u8);
        }
        let rows = city.lots.len().div_ceil(N);
        self.bytes.resize(OFFSET + rows * N, [0; 2]);
        for ((dst, lot), c) in self.bytes[OFFSET..]
            .iter_mut()
            .zip(&city.lots)
            .zip(&sim.conditions)
        {
            // Street lights and moving traffic have an independent circuit.
            *dst = if lot.occupied > 0 {
                [(c.supply[0] * 255.).round() as u8, 0]
            } else {
                [0; 2]
            };
        }
        queue.write_texture(
            self.texture.as_image_copy(),
            bytemuck::cast_slice(&self.bytes),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(2 * N as u32),
                rows_per_image: None,
            },
            Extent3d {
                height: (N + rows) as u32,
                ..self.texture.size()
            },
        );
        self.revision = Some(revision);
    }
    pub fn parcel(&self, tag: u32) -> f32 {
        if (crate::overlay::LOTS..crate::overlay::ROADS).contains(&tag) {
            return self.bytes[OFFSET + (tag - crate::overlay::LOTS) as usize][0] as f32 / 255.;
        }
        1.
    }
}

fn project(city: &City, sim: &Simulation, light: &mut [Vec2]) {
    light.fill(Vec2::ZERO);
    let mut deposit = |p: Vec2, power: Vec2| {
        let pos = (p + HALF) / CELL - 0.5;
        let anchor = pos.round().as_ivec2();
        for z in (anchor.y - 1).max(0)..=(anchor.y + 1).min(N as i32 - 1) {
            for x in (anchor.x - 1).max(0)..=(anchor.x + 1).min(N as i32 - 1) {
                let r2 = pos.distance_squared(vec2(x as f32, z as f32));
                let f = (1. - r2 / 2.25).max(0.);
                light[z as usize * N + x as usize] += power * (f * f);
            }
        }
    };
    for (lot, condition) in city.lots.iter().zip(&sim.conditions) {
        if lot.stage == 0 || lot.occupied == 0 {
            continue;
        }
        let color = match lot.zone {
            Zone::Housing => vec2(0.8, 0.2),
            Zone::Office => vec2(0.11, 0.8),
            Zone::Commerce => vec2(0.24, 0.93),
            Zone::Industry => vec2(0.97, 0.38),
            Zone::Farm => vec2(0.51, 0.03),
        };
        let flux = [0., 0.135, 0.286, 0.5][lot.stage as usize];
        deposit(lot.parcel.pos, color * (flux * condition.supply[0]));
    }
    for site in &city.sites {
        if site.kind == crate::city::Service::Park {
            continue;
        }
        deposit(site.parcel.pos, vec2(0.074, 0.11));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vacant_sites_and_unbuilt_land_emit_no_light() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let mut city = crate::play::starter(&land).unwrap();
        let mut map = vec![Vec2::ZERO; N * N];
        let mut sim = Simulation::new(&city, &land);
        project(&city, &sim, &mut map);
        assert!(map.iter().any(|v| v.x > 0.2));
        assert_eq!(map[0], Vec2::ZERO);
        let original = city.clone();
        city.sites.clear();
        sim.edit(&city, &original, &land);
        project(&city, &sim, &mut map);
        assert!(map.iter().all(|v| v.length_squared() == 0.));
        for lot in &mut city.lots {
            lot.occupied = 0;
        }
        for condition in &mut sim.conditions {
            condition.supply[0] = 1.;
        }
        project(&city, &sim, &mut map);
        assert!(map.iter().all(|v| v.length_squared() == 0.));
    }
}
