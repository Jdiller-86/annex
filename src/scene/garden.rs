//! Plant common ground around built-up blocks without reserving the land or
//! counting it as a civic park. Each bit marks an 8 m square. Frontage edits
//! stamp a halo, then subtract all plots and road sections regardless of order.
use super::*;
use crate::foliage::Species;
use crate::land::HALF;
use std::sync::OnceLock;

pub(super) const TREE_RANGE: f32 = 3870.;
const N: usize = 32;
const STEP: f32 = CHUNK / N as f32;

#[derive(Default)]
pub(super) struct Garden {
    nearby: [u32; N],
    blocked: [u32; N],
    // Terrain is fixed for the life of a scene. Keep one row-ordered set
    // per visited chunk, independent of the camera and district styles.
    plants: OnceLock<Box<[(Shape, Instance)]>>,
}

#[cfg(test)]
impl PartialEq for Garden {
    fn eq(&self, other: &Self) -> bool {
        self.nearby == other.nearby && self.blocked == other.blocked
    }
}

/// Leave growth on idle sites until ground is broken. Use the original
/// tree coordinates even on sloping or skewed sites, clipping each crown
/// inside the frontage so a new neighbour never has to clear this lot.
pub(crate) fn fallow(land: &Land, p: crate::city::Parcel, out: &mut Vec<Piece>) {
    let axis = p.along();
    let span = (axis.abs() * p.size.x + axis.perp().abs() * p.size.y) * 0.5;
    let tile = |v: Vec2| {
        ((v + HALF) * (20. / CHUNK))
            .clamp(Vec2::ZERO, Vec2::splat((COUNT * 20 - 1) as f32))
            .as_uvec2()
    };
    let lo = tile(p.pos - span);
    let hi = tile(p.pos + span);
    for y in lo.y..=hi.y {
        for x in lo.x..=hi.x {
            let (x, y) = (x as usize, y as usize);
            let k = y / 20 * COUNT + x / 20;
            let i = (y % 20) * 20 + x % 20;
            let Some(mut tree) = Tree::sample(land, k, i, Some(p)) else {
                continue;
            };
            let room = (p.size * 0.5 - p.local(tree.at()).abs()).min_element() - 0.27;
            let [w, h, _, kind] = tree.data.scale;
            let size = (room * 2. / w)
                .min((8.34 + tree.data.color[3] * 6.1) / h)
                .min(1.);
            tree.scale(size);
            let shape = if Species::of(kind).conifer() {
                Shape::Pine
            } else {
                Shape::Crown
            };
            out.push(Piece::new(shape, tree.data, TREE_RANGE));
        }
    }
}

impl Scene {
    pub(crate) fn garden_stamp(&mut self, p: Vec2, extent: Vec2, plant: bool) {
        // Bounds cover the widest possible crown. Use contiguous runs of
        // bits, splitting only where the box crosses a chunk boundary.
        let tile = |v: Vec2| {
            ((v + HALF) / STEP)
                .clamp(Vec2::ZERO, Vec2::splat((COUNT * N - 1) as f32))
                .as_uvec2()
        };
        let a = tile(p - extent);
        let b = tile(p + extent);
        for column in a.x as usize / N..=b.x as usize / N {
            let left = (a.x as usize).saturating_sub(column * N);
            let right = (b.x as usize - column * N).min(N - 1);
            let mask = (u32::MAX << left) & (u32::MAX >> (N - 1 - right));
            for row in a.y as usize..=b.y as usize {
                let yard = &mut self.chunks[row / N * COUNT + column].garden;
                let bits = if plant {
                    &mut yard.nearby[row % N]
                } else {
                    &mut yard.blocked[row % N]
                };
                if mask & !*bits != 0 {
                    *bits |= mask;
                    yard.plants.take();
                }
            }
        }
    }
    pub(crate) fn garden_parcel(&mut self, p: crate::city::Parcel) {
        let u = p.along();
        let bounds = u.abs() * p.size.x * 0.5 + u.perp().abs() * p.size.y * 0.5;
        if (18.0..42.).contains(&p.size.x) && p.size.y > 19. {
            self.garden_stamp(p.pos + u.perp() * 8., bounds + 15., true);
        }
        self.garden_stamp(p.pos, bounds + 1.85, false);
    }
}

impl Garden {
    /// Whether a street or a parcel covers this 4 m paving cell.
    /// Expand an 8 m planting row to the 64 columns of the 4 m paving map.
    pub(super) fn barriers(&self, z: usize) -> u64 {
        let mut bits = self.blocked[z / 2] as u64;
        for (n, mask) in [
            (16, 0x0000ffff0000ffff),
            (8, 0x00ff00ff00ff00ff),
            (4, 0x0f0f0f0f0f0f0f0f),
            (2, 0x3333333333333333),
            (1, 0x5555555555555555),
        ] {
            bits = (bits | (bits << n)) & mask;
        }
        bits | bits << 1
    }

    #[cfg(test)]
    pub(super) fn occupied(&self, x: usize, z: usize) -> bool {
        self.blocked[z / 2] & (1 << (x / 2)) != 0
    }

    pub(super) fn replant(&mut self) {
        self.plants.take();
    }

    pub(super) fn draw(&self, k: usize, chunk: &Chunk, land: &Land, eye: Lens, out: &mut Batches) {
        let plants = self.plants.get_or_init(|| self.plant(k, chunk, land));
        for &(shape, mut tree) in plants {
            tree.lod_end = eye.detail_end(tree.lod_end);
            if eye.distance_squared(Vec3::from_slice(&tree.origin)) > (tree.lod_end + 65.).powi(2) {
                continue;
            }
            if shape == Shape::Scrub {
                out.add(shape, tree);
            } else {
                out.tree(shape, tree, eye);
            }
        }
    }

    fn plant(&self, k: usize, chunk: &Chunk, land: &Land) -> Box<[(Shape, Instance)]> {
        let mut plants = Vec::new();
        let origin = chunk_center(k) - CHUNK * 0.5;
        for (row, (&nearby, &blocked)) in self.nearby.iter().zip(&self.blocked).enumerate() {
            let mut cells = nearby & !blocked;
            while cells != 0 {
                let col = cells.trailing_zeros();
                cells &= cells - 1;
                let seed = hash(land.seed ^ (k * 1024 + row * N + col as usize) as u32);
                let r = |salt| random(seed ^ salt);
                let species = r(1);
                if species > 0.78 {
                    continue;
                }
                let point = origin
                    + (vec2(col as f32, row as f32) + 0.5) * STEP
                    + vec2(r(2) - 0.5, r(3) - 0.5) * 4.2;
                if chunk.paved(k, point) {
                    continue;
                }
                let [h, nx, nz, wet] = land.sample(point);
                if h < 1.6 || nx * nx + nz * nz > 0.13 {
                    continue;
                }
                let pos = world(point, h - 0.23);
                let pine = species < 0.108;
                let shrub = species > 0.55;
                let slender = !pine && !shrub && r(10) < 0.34;
                let size = if shrub {
                    1.2 + 1.1 * r(4)
                } else {
                    5.5 + 5.0 * r(4)
                };
                let width = if shrub {
                    size * 1.31
                } else if pine {
                    size * 0.42
                } else if slender {
                    size * 0.50
                } else {
                    size * 0.68
                };
                let leaf = if pine {
                    vec3(0.188, 0.307, 0.202)
                } else if r(5) < 0.072 {
                    vec3(0.53, 0.31, 0.22)
                } else {
                    vec3(0.235, 0.32, 0.17)
                        .lerp(vec3(0.435, 0.48, 0.235), r(6) * 0.76 + (1. - wet) * 0.24)
                };
                let mut tree = Instance::new(
                    pos,
                    vec3(width, size, width),
                    r(7) * TAU,
                    if shrub {
                        1.8
                    } else if pine {
                        Species::Fir.material()
                    } else if slender {
                        Species::Birch.material()
                    } else {
                        Species::Oak.material()
                    },
                    leaf,
                    r(8),
                );
                tree.lod_end = if shrub {
                    430.
                } else {
                    TREE_RANGE - 1270. * r(9)
                };
                let shape = if shrub {
                    Shape::Scrub
                } else if pine {
                    Shape::Pine
                } else {
                    Shape::Crown
                };
                plants.push((shape, tree));
            }
        }
        plants.into_boxed_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{Brush, Zone};
    use crate::land::chunk_index;
    use crate::road::distance;
    use glam::Vec3Swizzles;

    #[test]
    fn idle_frontages_keep_existing_trunks_and_clear_the_next_site() {
        let land = Land::generate(1764);
        let scene = Scene::grow(&land);
        let mut old = 0;
        for yaw in [0., 0.9, 2.65] {
            for i in -20..20 {
                let pos = vec2(i as f32 * 113., -505.);
                let p = crate::city::Parcel {
                    pos,
                    front: pos,
                    size: vec2(35., 45.),
                    yaw,
                };
                let mut parts = Vec::new();
                fallow(&land, p, &mut parts);
                for plant in &parts {
                    let at = Vec3::from_slice(&plant.data.origin).xz();
                    assert!(p.contains(at, -0.5 * plant.data.scale[0]));
                }
                for &corner in &[
                    pos - 32.,
                    pos + 32.,
                    pos + vec2(-32., 32.),
                    pos + vec2(32., -32.),
                ] {
                    for tree in &scene.chunks[chunk_index(corner)].trees {
                        if p.contains(tree.at(), -2.) {
                            old += 1;
                            assert!(
                                parts
                                    .iter()
                                    .any(|part| part.data.origin == tree.data.origin)
                            );
                        }
                    }
                }
            }
        }
        assert!(old > 100);
    }

    #[test]
    fn warmed_gardens_match_fresh_planting_after_zoning_and_undo() {
        let land = Land::generate(1764);
        let original = crate::play::starter(&land).unwrap();
        let mut zoned = original.clone();
        let brush = Brush {
            a: vec2(-640., 0.),
            b: vec2(0., 56.),
        };
        zoned.zone(&land, brush, Zone::Housing, 2).unwrap();
        assert!(zoned.lots.len() > original.lots.len());

        let draw = |scene: &Scene, eye: Vec3| {
            let mut out = Batches::default();
            for (k, chunk) in scene.chunks.iter().enumerate() {
                chunk.garden.draw(k, chunk, &land, eye.into(), &mut out);
            }
            out.groups
                .map(|g| bytemuck::cast_slice::<_, u8>(&g).to_vec())
        };
        let mut scene = Scene::grow(&land);
        scene.rebuild(&original, &land);
        let near = vec3(-310., 38., 54.);
        let before = draw(&scene, near);
        scene.edit(&zoned, &land, &original);
        assert!(before != draw(&scene, near));
        let mut reference = Scene::grow(&land);
        for eye in [near, near + Vec3::Y * 680., near + Vec3::Y * 2260., near] {
            reference.rebuild(&zoned, &land);
            assert!(draw(&scene, eye) == draw(&reference, eye));
        }
        scene.edit(&original, &land, &zoned);
        assert!(draw(&scene, near) == before);
    }

    #[test]
    fn garden_canopies_leave_lots_stops_and_traffic_clear() {
        let land = Land::generate(1764);
        let city = crate::play::grow(&land, 3, false).unwrap();
        let mut scene = Scene::grow(&land);
        scene.rebuild(&city, &land);
        let mut batch = Batches::default();
        let eye = vec3(-600., 400., -100.);
        for (k, c) in scene.chunks.iter().enumerate() {
            c.garden.draw(k, c, &land, eye.into(), &mut batch);
        }
        let mut count = 0;
        for tree in batch.groups.iter().flatten() {
            let pos = Vec3::from_slice(&tree.origin).xz();
            let radius = tree.scale[0] * 0.5;
            assert!(
                scene.chunks[chunk_index(pos)]
                    .garden
                    .nearby
                    .iter()
                    .any(|m| *m != 0)
            );
            assert!(city.lots.iter().all(|l| !l.parcel.contains(pos, radius)));
            assert!(city.sites.iter().all(|s| !s.parcel.contains(pos, radius)));
            assert!(city.roads.edges.iter().all(|&e| {
                let [a, b] = city.roads.ends(e);
                distance(pos, a, b) > radius + e.kind.width() * 0.5
            }));
            count += 1;
        }
        // Lots fill the blocks, so only leftover corners get shared planting.
        assert!(count > 0, "{count}");
    }
}
