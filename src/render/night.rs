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
        let rows = city.lots.len().div_ceil(N);
        self.bytes.resize(OFFSET + rows * N, [0; 2]);
        let (districts, addresses) = self.bytes.split_at_mut(OFFSET);
        project(city, sim, &mut self.light, addresses);
        for (v, dst) in self.light.iter().zip(districts) {
            let flux = *v / (0.97 + 0.79 * v.element_sum());
            *dst = (flux * 255.).to_array().map(|x| x as u8);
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

fn project(city: &City, sim: &Simulation, light: &mut [Vec2], addresses: &mut [[u8; 2]]) {
    light.fill(Vec2::ZERO);
    addresses.fill([0; 2]);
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
    for (id, (lot, condition)) in city.lots.iter().zip(&sim.conditions).enumerate() {
        if lot.stage == 0 || lot.occupied == 0 {
            continue;
        }
        // R controls the circuit, including porch lights. Pack the activity
        // type and 5-bit occupied fraction into G. The panel of rooms on a
        // facade can follow the clock without uploading a new map each frame.
        let occupied = sim.occupancy(id, lot);
        addresses[id] = [
            (condition.supply[0] * 255.).round() as u8,
            ((lot.zone.index() as u8) << 5) | (occupied * 31.).round() as u8,
        ];
        let color = match lot.zone {
            Zone::Housing => vec2(0.8, 0.2),
            Zone::Office => vec2(0.11, 0.8),
            Zone::Commerce => vec2(0.24, 0.93),
            Zone::Industry => vec2(0.97, 0.38),
            Zone::Farm => vec2(0.51, 0.03),
        };
        let flux = [0., 0.135, 0.286, 0.5][lot.stage as usize];
        deposit(
            lot.parcel.pos,
            color * (flux * condition.supply[0] * occupied),
        );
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
    fn light_follows_the_occupied_share_and_supply_of_each_address() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let mut city = crate::play::starter(&land).unwrap();
        let mut sim = Simulation::new(&city, &land);
        let mut map = vec![Vec2::ZERO; N * N];
        let mut addresses = vec![[255; 2]; city.lots.len() + 1];
        // Cover both the initial frame (no cached capacity) and a month of
        // development. The texture must never carry an old resident forward.
        for month in 0..2 {
            if month == 1 {
                for _ in 0..10 {
                    sim.step(&mut city);
                }
            }
            let mut partial = 0;
            for (id, lot) in city.lots.iter_mut().enumerate() {
                let capacity = lot.capacity();
                if capacity > 1 && id % 3 == 0 {
                    lot.occupied = capacity / 2;
                    partial += 1;
                } else {
                    lot.occupied = capacity;
                }
                sim.conditions[id].supply[0] = [1., 0.5, 0., 0.75][id % 4];
            }
            assert!(partial > 0);
            project(&city, &sim, &mut map, &mut addresses);
            for (id, lot) in city.lots.iter().enumerate() {
                let [circuit, activity] = addresses[id];
                if lot.occupied == 0 {
                    assert_eq!([circuit, activity], [0; 2]);
                } else {
                    assert_eq!(circuit, [255, 128, 0, 191][id % 4]);
                    assert_eq!(activity >> 5, lot.zone.index() as u8);
                    let share = lot.occupied as f32 / lot.capacity() as f32;
                    assert!((f32::from(activity & 31) / 31. - share).abs() <= 0.5 / 31.);
                }
            }
            assert_eq!(addresses.last(), Some(&[0, 0]));
        }
    }

    #[test]
    fn vacant_sites_and_unbuilt_land_emit_no_light() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let mut city = crate::play::starter(&land).unwrap();
        let mut map = vec![Vec2::ZERO; N * N];
        let mut sim = Simulation::new(&city, &land);
        let mut addresses = vec![[0; 2]; city.lots.len()];
        project(&city, &sim, &mut map, &mut addresses);
        assert!(map.iter().any(|v| v.x > 0.2));
        assert_eq!(map[0], Vec2::ZERO);
        let original = city.clone();
        city.sites.clear();
        sim.edit(&city, &original, &land);
        project(&city, &sim, &mut map, &mut addresses);
        assert!(map.iter().all(|v| v.length_squared() == 0.));
        for lot in &mut city.lots {
            lot.occupied = 0;
        }
        for condition in &mut sim.conditions {
            condition.supply[0] = 1.;
        }
        project(&city, &sim, &mut map, &mut addresses);
        assert!(map.iter().all(|v| v.length_squared() == 0.));
        assert!(addresses.iter().all(|&entry| entry == [0, 0]));
    }
}
