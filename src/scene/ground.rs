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
        for (z, &mask) in self.construction.iter().enumerate() {
            if mask == u16::MAX {
                continue;
            }
            let mut empty = !mask;
            while empty != 0 {
                let x = empty.trailing_zeros() as usize;
                empty &= empty - 1;
                let mid = origin + (vec2(x as f32, z as f32) + 0.5) * STEP;
                let d2 = mid.distance_squared(eye);
                if d2 > 505. * 505. {
                    continue;
                }
                let [h, nx, nz, wet] = land.sample(mid);
                let center = world(mid, h);
                if h < -2.1 || (d2 > 54. * 54. && !view.visible(center, 35.)) {
                    continue;
                }
                let distance = center.distance(view.eye);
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
                // Use the same height samples as the placement tools. Sink the
                // base into slopes so stones never sit on an exposed pivot.
                if (gravel && s(13) < 0.68) || (!gravel && s(13) < 0.019) {
                    let base = if bank {
                        1.52
                    } else if gravel {
                        4.7
                    } else {
                        0.80
                    };
                    for i in 0..(2 + (s(12) * 5.) as u32) {
                        let v = |j| random(seed ^ (4398 * i + j));
                        let p = anchor + vec2(v(36) - 0.5, v(37) - 0.5) * 6.;
                        let height = land.height(p);
                        let radius = base * (0.16 + v(41).powi(2) * 1.27);
                        let limit = 120. + (radius * 132.).min(355.);
                        if distance > limit + 24. || height < -radius * 0.4 {
                            continue;
                        }
                        let size = vec3(
                            radius * 1.53,
                            radius * (0.41 + v(42) * 0.61),
                            radius * (0.59 + v(43) * 0.83),
                        );
                        let col = vec3(0.35, 0.365, 0.37).lerp(vec3(0.61, 0.57, 0.52), v(32));
                        let mut inst = Instance::new(
                            world(p, height - size.y * 0.33),
                            size,
                            v(29) * TAU,
                            1.7,
                            col,
                            v(18),
                        );
                        inst.lod_end = limit;
                        out.add(Shape::Outcrop, inst);
                    }
                }
                if h > 405. || slope > 0.48 {
                    continue;
                }
                if (grove + wet * 0.21 > 0.672 || (bank && s(52) > 0.38)) && distance < 417. {
                    for i in 0..1 + (s(53) * 5.) as u32 {
                        let v = |j| random(seed ^ (719 * i + j));
                        let p = anchor + vec2(v(104) - 0.5, v(105) - 0.5) * 8.;
                        let height = land.height(p);
                        if height < 0.47 {
                            continue;
                        }
                        let size = 1.3 + 2.6 * v(142);
                        let col = vec3(0.217, 0.33, 0.14)
                            .lerp(vec3(0.57, 0.59, 0.24), v(131) * 0.67 + (1. - wet) * 0.32);
                        let mut inst = Instance::new(
                            world(p, height - 0.16),
                            vec3(size, size * (0.38 + v(164) * 0.4), size * 0.76),
                            v(195) * TAU,
                            1.8,
                            col,
                            v(256),
                        );
                        inst.lod_end = 238. + v(142) * 155.;
                        out.add(Shape::Scrub, inst);
                    }
                }
                // Tussocks, reeds and scattered meadow grasses. A denser inner
                // ring fades out independently of the distant clumps.
                let outer = if bank { 280. } else { 172. };
                if distance > outer + 26. {
                    continue;
                }
                let inner =
                    if distance < 108. { 99 } else { 0 } + if distance < 55. { 254 } else { 0 };
                let count = if bank {
                    47
                } else {
                    (grove * 26.).round() as u32 + 7
                };
                for i in 0..count + inner {
                    let v = |j| random(seed ^ (i * 179 + j));
                    let p = mid + vec2(v(84) - 0.5, v(85) - 0.5) * STEP;
                    let height = land.height(p);
                    let reed = height < 2.1;
                    if height < -0.24 || (reed && grove < 0.31) {
                        continue;
                    }
                    let extent = if i >= count + 99 {
                        34.
                    } else if i >= count {
                        79.
                    } else {
                        outer
                    } * (0.64 + v(87) * 0.36);
                    if distance > extent + 23. {
                        continue;
                    }
                    let q = if reed { 1.28 } else { 0.26 + 0.39 * grove };
                    let w = if i >= count { 0.88 } else { 1.68 };
                    let size = vec3(w, q * (0.63 + 0.67 * v(89)), w * 0.81);
                    let col = vec3(0.68, 0.56, 0.29).lerp(
                        vec3(0.24, 0.39, 0.115),
                        (wet + 0.34 * v(98) - 0.09).clamp(0., 1.),
                    );
                    let mut inst = Instance::new(
                        world(p, height - 0.065),
                        size,
                        v(91) * TAU,
                        1.6,
                        col * (0.82 + v(126) * 0.33),
                        v(126),
                    );
                    inst.lod_end = extent;
                    out.add(Shape::Grass, inst);
                }
            }
        }
    }
}
