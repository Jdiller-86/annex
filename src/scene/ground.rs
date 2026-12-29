//! A coarse construction mask per terrain patch keeps rocks and low vegetation
//! off streets and pads. Detail is generated only around the camera.
use super::*;
use crate::land::HALF;
use glam::Vec3Swizzles;
const TILES: usize = 16;
const STEP: f32 = CHUNK / TILES as f32;

impl Scene {
    pub(crate) fn clear_ground(&mut self, p: Vec2, reach: f32) {
        let tile = |v: Vec2| {
            ((v + HALF) / STEP)
                .clamp(Vec2::ZERO, Vec2::splat((TILES * COUNT - 1) as f32))
                .as_uvec2()
        };
        let lo = tile(p - reach);
        let hi = tile(p + reach);
        for z in lo.y as usize..=hi.y as usize {
            for x in lo.x as usize..=hi.x as usize {
                let chunk = &mut self.chunks[z / TILES * COUNT + x / TILES];
                chunk.construction[z % TILES] |= 1 << (x % TILES);
            }
        }
    }
}
impl Chunk {
    pub(super) fn ground_cover(&self, id: usize, land: &Land, view: &View, out: &mut Batches) {
        let origin = chunk_center(id) - CHUNK * 0.5;
        let source = land.seed ^ ((id * TILES * TILES) as u32);
        let eye = view.eye.xz();
        let paved = self.paved_rows();
        for (z, &built) in self.construction.iter().enumerate() {
            let mask = built | paved[z];
            if mask == u16::MAX {
                continue;
            }
            let mut empty = !mask;
            while empty != 0 {
                let x = empty.trailing_zeros() as usize;
                empty &= empty - 1;
                let mid = origin + (vec2(x as f32, z as f32) + 0.5) * STEP;
                if mid.distance_squared(eye) * view.lens.scale.powi(2) > 505. * 505. {
                    continue;
                }
                let [h, nx, nz, wet] = land.sample(mid);
                let center = world(mid, h);
                // The near-field exception protects plants beside the physical
                // camera while turning. Framing distance would admit hundreds
                // of metres of grass behind a high, narrow planning lens.
                let visible = view.visible(center, 35.);
                if h < -2.1 || (!visible && center.distance_squared(view.eye) > 54. * 54.) {
                    continue;
                }
                let distance = view.lens.distance(center);
                if distance > 505. {
                    continue;
                }
                let seed = hash(source ^ (x + z * TILES) as u32);
                let s = |k| random(seed ^ k);
                let bank = h < 3.6;
                let slope = nx * nx + nz * nz;
                let gravel = bank || slope > 0.056 || h > 231.;
                let grove = noise(mid / 43., land.seed ^ 0x15564);
                let anchor = mid + vec2(s(1) - 0.5, s(2) - 0.5) * 10.;
                // Scatter along broken bands of exposed rock with clear
                // stretches of grass even on the steeper slopes.
                let band = if gravel {
                    let ledge = noise(anchor / 58., land.seed ^ 0x8f61);
                    let exposure = crate::land::smooth(0.305, 0.719, ledge + 0.19 * slope);
                    if bank {
                        0.37 + 0.51 * exposure
                    } else {
                        0.069 + 0.79 * exposure
                    }
                } else {
                    0.019
                };
                if s(13) < band {
                    let base = if bank {
                        1.52
                    } else if gravel {
                        4.7
                    } else {
                        0.80
                    };
                    for i in 0..(2 + (s(12) * 5.) as u32) {
                        let v = |j| random(seed ^ (4398 * i + j));
                        let radius = base * (0.16 + v(41).powi(2) * 1.27);
                        // Wild boulders can cross cell boundaries. Near a road
                        // or parcel keep the whole overhang in the clear area.
                        let reach = crate::mesh::STONE_RADIUS * radius * 1.53;
                        let offset = anchor - mid + vec2(v(36) - 0.5, v(37) - 0.5) * 6.;
                        let mut p = mid + offset;
                        let room = 0.5 * STEP - reach;
                        if offset.abs().max_element() > room {
                            let cell = |q: Vec2| ((q - origin) / STEP).floor().as_ivec2();
                            let lo = cell(p - reach);
                            let hi = cell(p + reach);
                            if lo.min_element() < 0
                                || hi.max_element() >= TILES as i32
                                || (lo.y..=hi.y).any(|row| {
                                    let occupied =
                                        self.construction[row as usize] | paved[row as usize];
                                    (lo.x..=hi.x).any(|col| occupied & (1 << col) != 0)
                                })
                            {
                                p = mid + offset * (room / (STEP * 0.5));
                            }
                        }
                        let height = land.height(p);
                        let limit = 120. + (radius * 132.).min(355.);
                        if distance > limit + 24. || height < -radius * 0.4 {
                            continue;
                        }
                        let size = vec3(
                            radius * 1.53,
                            radius * (0.41 + v(42) * 0.61),
                            radius * (0.59 + v(43) * 0.83),
                        );
                        let rounded = v(54)
                            < if bank {
                                0.87
                            } else if slope > 0.056 {
                                0.21
                            } else {
                                0.59
                            };
                        // Fresh breaks parallel to the hillside. Smaller
                        // fragments and water-worn pebbles may turn freely.
                        let yaw = if !rounded && slope > 0.044 && radius > 1.85 {
                            nx.atan2(-nz) + (v(29) - 0.5) * 0.79
                        } else {
                            v(29) * TAU
                        };
                        let buried = (0.29 + 0.27 * v(34) + 0.23 * slope).min(0.586);
                        let col = vec3(0.336, 0.359, 0.351)
                            .lerp(vec3(0.565, 0.516, 0.437), 0.51 * s(31) + 0.49 * v(32));
                        let mut inst = Instance::new(
                            world(p, height - size.y * buried),
                            size,
                            yaw,
                            1.7,
                            col,
                            v(18),
                        );
                        inst.lod_end = limit;
                        out.add(
                            if rounded {
                                Shape::Boulder
                            } else {
                                Shape::Outcrop
                            },
                            inst,
                        );
                    }
                }
                if h > 405. || slope > 0.48 {
                    continue;
                }
                let grade = (slope / (1. - slope)).sqrt();
                if (grove + wet * 0.21 > 0.672 || (bank && s(52) > 0.38)) && distance < 417. {
                    // A thicket shares the local soil colour. Let the canes
                    // spread at the margins and stand taller in the centre.
                    let shelter = (0.69 * wet + 0.31 * grove).clamp(0., 1.);
                    let spread = 4.9 + 3.6 * s(54);
                    for i in 0..1 + (s(53) * 5.) as u32 {
                        let v = |j| random(seed ^ (719 * i + j));
                        let offset = vec2(v(104) - 0.5, v(105) - 0.5);
                        let core = 1. - offset.length_squared() * 2.;
                        let size = 1.16 + 2.38 * v(142) + 0.33 * core;
                        // Fold outlying shoots back inside this unmasked tile.
                        // Clamping their centres would leave a line of bushes.
                        let limit = Vec2::splat((STEP - size) * 0.5);
                        let delta = (anchor - mid) + offset * spread;
                        let p = mid + 2. * delta.clamp(-limit, limit) - delta;
                        let height = land.height(p);
                        if height < 0.47 {
                            continue;
                        }
                        let col = vec3(0.54, 0.51, 0.235)
                            .lerp(vec3(0.208, 0.356, 0.185), 0.63 * shelter + 0.37 * v(131));
                        let rise = size * (0.29 + 0.25 * core + v(164) * 0.26);
                        let mut inst = Instance::new(
                            world(p, height - 0.075 - size * grade * 0.089),
                            vec3(size, rise, size * (0.59 + v(161) * 0.37)),
                            v(195) * TAU,
                            1.8,
                            col * (0.87 + 0.26 * v(256)),
                            v(256),
                        );
                        inst.lod_end = 238. + v(142) * 155.;
                        out.add(Shape::Scrub, inst);
                    }
                }
                // Tussocks, reeds and scattered meadow grasses. A denser inner
                // ring fades out independently of the distant clumps.
                let outer = if bank { 280. } else { 172. };
                // These low clumps never reach into the scene from behind the
                // camera. Keep nearby casters and the full cache motion pad.
                if !visible || distance > outer + 26. {
                    continue;
                }
                // The tile radius is in world metres. On the long lens its
                // contribution to projected range shrinks along with the
                // tile. Retain the full cache margin for the 79 m handover.
                let pad = (9. + 17. * view.lens.scale).min(23.);
                let inner = if distance < 79. + pad { 99 } else { 0 }
                    + if distance < 34. + pad { 254 } else { 0 };
                let count = if bank {
                    47
                } else {
                    (grove * 26.).round() as u32 + 7
                };
                // Tighten the footprint on slopes and bury the downhill
                // roots. Grade is shared by all the blades of this tile.
                let width = 1. - grade * 0.63;
                for i in 0..count + inner {
                    let v = |j| random(seed ^ (i * 179 + j));
                    let extent = if i >= count + 99 {
                        34.
                    } else if i >= count {
                        79.
                    } else {
                        outer
                    } * (0.64 + v(87) * 0.36);
                    let margin = if i < count { 23. } else { pad };
                    if distance > extent + margin {
                        continue;
                    }
                    let p = mid + vec2(v(84) - 0.5, v(85) - 0.5) * STEP;
                    let height = land.height(p);
                    let reed = height < 2.1;
                    if height < -0.24 || (reed && grove < 0.31) {
                        continue;
                    }
                    // Lush grass gathers in pockets near the same sheltered
                    // spots as the scrub, fading into shorter dry margins.
                    let pocket = (1. - p.distance_squared(anchor) / 48.).max(0.);
                    let q = if reed {
                        1.24
                    } else {
                        0.23 + 0.34 * grove + 0.22 * pocket
                    };
                    let w = if i >= count { 0.88 } else { 1.68 } * width;
                    let size = vec3(w, q * (0.62 + 0.77 * v(89)), w * 0.81);
                    let col = vec3(0.611, 0.522, 0.23).lerp(
                        vec3(0.225, 0.362, 0.121),
                        (wet * 0.86 + 0.21 * pocket + 0.46 * v(98) - 0.16).clamp(0., 1.),
                    );
                    let mut inst = Instance::new(
                        world(p, height - 0.032 - w * grade * 0.30),
                        size,
                        v(91) * TAU,
                        1.6,
                        col * (0.82 + v(126) * 0.33),
                        v(126),
                    );
                    inst.lod_end = extent;
                    out.add(Shape::Grass, inst);
                    let short_end = extent.min(58. + v(202) * 12.);
                    if !reed && distance <= short_end + pad {
                        // Short grass grows under taller seed stems. Hide
                        // the roots in the slope and keep both within the
                        // coarse mask, including along diagonal road edges.
                        let span = 1.14 + 0.47 * v(140);
                        let d = p - mid;
                        let limit = Vec2::splat((STEP - span * 1.25) * 0.5);
                        let at = mid + 2. * d.clamp(-limit, limit) - d;
                        let top = land.height(at);
                        if top > 1.55 {
                            let rise =
                                (0.236 + 0.214 * grove + 0.24 * pocket) * (0.61 + 0.54 * v(129));
                            let mut patch = Instance::new(
                                world(at, top - 0.008),
                                vec3(span, rise, span),
                                v(185) * TAU,
                                1.61,
                                col * (0.95 + 0.09 * v(183)),
                                v(187),
                            );
                            patch.lod_end = short_end;
                            out.add(Shape::Meadow, patch);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        camera::Camera,
        land::{DEFAULT_SEED, chunk_index},
    };

    #[test]
    fn scattered_rocks_fit_between_build_sites_and_break_the_surface() {
        let land = Land::generate(DEFAULT_SEED);
        let mut chunk = Chunk::default();
        for (j, mask) in chunk.construction.iter_mut().enumerate() {
            *mask = if j % 2 == 0 { 0xaaaa } else { 0x5555 };
        }
        let mut counts = [0, 0];
        for focus in [vec2(-3500., 2300.), vec2(800., -500.), vec2(-700., -600.)] {
            let id = chunk_index(focus);
            let focus = chunk_center(id);
            let origin = focus - CHUNK * 0.5;
            let view = Camera {
                focus,
                yaw: 0.82,
                pitch: 1.42,
                distance: 145.,
            }
            .view(&land, [1920, 1080]);
            let mut out = Batches::default();
            chunk.ground_cover(id, &land, &view, &mut out);
            for (index, shape) in [Shape::Outcrop, Shape::Boulder].into_iter().enumerate() {
                for stone in &out.groups[shape as usize] {
                    let [x, y, z, _] = stone.origin;
                    let p = vec2(x, z);
                    let h = land.height(p);
                    assert!(y < h && y + stone.scale[1] * 0.9 > h);
                    let tile = ((p - origin) / STEP).floor();
                    let center = origin + (tile + 0.5) * STEP;
                    let blocked = chunk.construction[tile.y as usize] & (1 << tile.x as usize);
                    assert_eq!(blocked, 0);
                    let margin = 0.5 * STEP - (p - center).abs().max_element();
                    assert!(
                        margin + 0.001
                            >= stone.scale[0].max(stone.scale[2]) * crate::mesh::STONE_RADIUS
                    );
                    counts[index] += 1;
                }
            }
        }
        assert!(counts.into_iter().all(|n| n > 3), "{counts:?}");
    }

    #[test]
    fn wild_cover_respects_construction_edges_and_the_terrain_surface() {
        let land = Land::generate(DEFAULT_SEED);
        let id = chunk_index(vec2(800., -500.));
        let focus = chunk_center(id);
        let camera = Camera {
            focus,
            yaw: 0.,
            pitch: 1.4,
            distance: 116.,
        };
        let view = camera.view(&land, [1600, 900]);
        let mut chunk = Chunk::default();
        for (z, mask) in chunk.construction.iter_mut().enumerate() {
            *mask = if z % 2 == 0 { 0xaaaa } else { 0x5555 };
        }
        let mut out = Batches::default();
        chunk.ground_cover(id, &land, &view, &mut out);
        assert!(out.groups[Shape::Meadow as usize].is_empty());
        let close = Camera {
            distance: 28.,
            ..camera
        }
        .view(&land, [1600, 900]);
        chunk.ground_cover(id, &land, &close, &mut out);
        let origin = focus - CHUNK * 0.5;
        for shape in [Shape::Scrub, Shape::Grass, Shape::Meadow] {
            let group = &out.groups[shape as usize];
            assert!(!group.is_empty());
            for inst in group {
                let pos = Vec3::from_slice(&inst.origin);
                let p = pos.xz();
                assert!(pos.y < land.height(p) && inst.scale[1] > 0.);
                let tile = ((p - origin) / STEP).floor();
                assert_eq!(
                    chunk.construction[tile.y as usize] & (1 << tile.x as usize),
                    0
                );
                if shape == Shape::Scrub || shape == Shape::Meadow {
                    let offset = (p - (origin + (tile + 0.5) * STEP)).abs();
                    assert!(offset.max_element() + inst.scale[0] * 0.5 <= STEP * 0.5);
                }
            }
        }
    }
}
