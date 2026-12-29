//! Tiling ground materials, generated once at startup. Terrain layers hold the
//! same four fields: brightness, warmth and the two slopes of its surface.
//! Neutral values sit at one half, so distant mips fade to the ground colour.
use crate::land::{hash, random, smooth};
use glam::{IVec2, Vec2, ivec2, vec2};

pub const WIDTH: usize = 1024;
pub const LEVELS: u32 = 11;
/// Tussocks, soil, rock, woodland litter and individual grass blades.
const MATERIALS: usize = 5;
/// A premultiplied side view of turf follows the surface maps.
pub const LAYERS: usize = MATERIALS + 1;

type Pixel = [u8; 4];

fn lattice(cell: IVec2, period: i32, salt: u32) -> u32 {
    let c = cell.rem_euclid(IVec2::splat(period));
    hash(salt ^ (c.x + c.y * period) as u32)
}

/// Value noise that repeats after `period` cells across the tile.
fn field(uv: Vec2, period: i32, salt: u32) -> f32 {
    let p = uv * period as f32;
    let i = p.floor();
    let f = p - i;
    let s = f * f * (Vec2::splat(3.) - 2. * f);
    let i = i.as_ivec2();
    let at = |x, y| random(lattice(i + ivec2(x, y), period, salt));
    let a = at(0, 0) * (1. - s.x) + at(1, 0) * s.x;
    let b = at(0, 1) * (1. - s.x) + at(1, 1) * s.x;
    a * (1. - s.y) + b * s.y
}

fn octaves(uv: Vec2, period: i32, count: u32, salt: u32) -> f32 {
    let mut sum = 0.;
    let mut total = 0.;
    let mut amp = 1.;
    for k in 0..count {
        sum += amp * field(uv, period << k, salt ^ (k * 977));
        total += amp;
        amp *= 0.58;
    }
    sum / total
}

struct Cell {
    near: f32,
    next: f32,
    id: u32,
    offset: Vec2,
}

/// Scattered points, with distances measured in cells.
fn cells(uv: Vec2, period: i32, salt: u32) -> Cell {
    let p = uv * period as f32;
    let i = p.floor().as_ivec2();
    let mut best = Cell {
        near: 9.,
        next: 9.,
        id: 0,
        offset: Vec2::ZERO,
    };
    for y in -1..=1 {
        for x in -1..=1 {
            let c = i + ivec2(x, y);
            let id = lattice(c, period, salt);
            let point = c.as_vec2() + vec2(random(id), random(id ^ 0x51f3));
            let offset = p - point;
            let d = offset.length();
            if d < best.near {
                best.next = best.near;
                best = Cell {
                    near: d,
                    id,
                    offset,
                    ..best
                };
            } else {
                best.next = best.next.min(d);
            }
        }
    }
    best
}

/// Surface height, brightness and warmth. Height is in fractions of a tile.
fn turf(uv: Vec2) -> [f32; 3] {
    let warp = vec2(field(uv, 23, 11), field(uv, 23, 12)) - 0.5;
    let q = uv + warp * 0.022;
    let mut height = 0.;
    let mut light = 0.42;
    let mut warmth = 0.5;
    // Two overlapping sizes of tussock. Blades fan out from each crown and
    // the gaps between them fall into shade.
    for (period, weight, salt) in [(37, 1.0, 71), (83, 0.62, 72)] {
        let c = cells(q, period, salt);
        let vigour = random(c.id ^ 5);
        let angle = c.offset.y.atan2(c.offset.x);
        let blades = (angle * (9. + (c.id % 7) as f32) + vigour * 40.).sin();
        let dome = (1. - (c.near * (0.98 + 0.18 * blades)).powi(2)).max(0.);
        height += dome * (0.45 + 0.9 * vigour) * weight / period as f32;
        light += weight * (dome * (0.15 + 0.35 * vigour) - 0.10 + 0.035 * blades * dome);
        warmth += weight * 0.34 * (random(c.id ^ 9) - 0.5);
    }
    let bare = smooth(0.60, 0.76, octaves(uv + warp * 0.05, 7, 4, 31));
    let fine = octaves(uv, 171, 2, 41) - 0.5;
    let streak = field(uv + warp * 0.03, 256, 42) - 0.5;
    light += 0.34 * fine + 0.20 * streak + 0.16 * (octaves(uv, 9, 3, 43) - 0.5);
    light = light * (1. - 0.45 * bare) + 0.33 * bare;
    warmth += 0.42 * bare + 0.20 * (octaves(uv, 13, 3, 44) - 0.5);
    [height * (1. - 0.8 * bare) + 0.0018 * fine, light, warmth]
}

fn soil(uv: Vec2) -> [f32; 3] {
    let warp = vec2(field(uv, 17, 111), field(uv, 17, 112)) - 0.5;
    let base = octaves(uv + warp * 0.04, 6, 6, 131);
    let clods = octaves(uv, 59, 3, 141);
    let mut height = 0.034 * base + 0.007 * clods;
    let mut light = 0.10 + 0.52 * base + 0.36 * clods;
    let mut warmth = 0.30 + 0.45 * octaves(uv, 11, 3, 151);
    // Loose stones in two sizes, each lit as a separate rounded lump.
    for (period, keep, salt) in [(47, 0.10, 161), (113, 0.24, 162)] {
        let c = cells(uv + warp * 0.008, period, salt);
        let present = random(c.id ^ 3);
        if present < keep {
            // A few flat sides keep the stones from looking like bubbles.
            let angle = c.offset.y.atan2(c.offset.x) + random(c.id) * 6.;
            let radius = (0.18 + 0.24 * random(c.id ^ 4))
                * (1. + 0.17 * (angle * 2.).sin() + 0.10 * (angle * 5.).sin());
            let dome = 1. - c.near / radius;
            if dome > 0. {
                height += dome.min(0.6) * radius * 0.8 / period as f32;
                light = light * 0.55 + 0.21 + 0.30 * random(c.id ^ 6);
                warmth = warmth * 0.5 + 0.12;
            } else if dome > -0.35 {
                light -= 0.13 * (1. + dome / 0.35);
            }
        }
    }
    // A mesh of fine drying cracks shows only where the ground is smooth.
    let c = cells(uv + warp * 0.03, 29, 171);
    let crack = 1. - smooth(0.0, 0.075, c.next - c.near);
    let dry = smooth(0.52, 0.66, octaves(uv, 5, 2, 172));
    light -= 0.20 * crack * dry;
    height -= 0.004 * crack * dry;
    [height, light, warmth]
}

fn rock(uv: Vec2) -> [f32; 3] {
    // The vertical axis of the tile follows the height of a cliff, so beds
    // run along it and broken faces interrupt them.
    let warp = vec2(octaves(uv, 5, 4, 211), octaves(uv, 5, 4, 212)) - 0.5;
    let q = uv + warp * vec2(0.13, 0.10);
    let mut height = 0.;
    let mut light = 0.;
    // Angular chunks at three sizes. Each is a plane with its own lean, so
    // the sun picks out separate faces instead of a smooth swell.
    for (period, weight, salt) in [(9, 1., 231), (23, 0.62, 232), (61, 0.40, 233)] {
        let c = cells(q * vec2(1., 1.) + warp * 0.02, period, salt);
        let lean = Vec2::from_angle(random(c.id) * std::f32::consts::TAU);
        let plane = c.offset.dot(lean) * (0.35 + 0.65 * random(c.id ^ 2));
        let step = random(c.id ^ 3);
        height += weight * (0.36 * plane + 0.22 * step) / period as f32;
        light += weight * (0.16 * step + 0.10 * plane);
        let open = 1. - smooth(0., 0.09, c.next - c.near);
        light -= weight * 0.10 * open * random(c.id ^ 4);
    }
    // Weathered beds stand proud, and fade in and out along the face.
    let beds = |period: i32, salt: u32| {
        let y = q.y * period as f32 + 0.7 * octaves(uv, 8, 2, salt ^ 9);
        let k = y.floor();
        let id = lattice(ivec2(0, k as i32), period, salt);
        let f = y - k;
        random(id) * smooth(0., 0.2, f) * (1. - smooth(0.7, 1., f))
    };
    let exposed = smooth(0.40, 0.62, octaves(uv, 6, 3, 220));
    let strata = (0.60 * beds(17, 221) + 0.40 * beds(43, 222)) * exposed;
    // Long wandering fractures, dark because they are deep.
    let vein = |period: i32, salt: u32, width: f32| {
        let v = (octaves(q, period, 4, salt) - 0.5).abs();
        1. - smooth(0., width, v)
    };
    let cracks = vein(6, 241, 0.016).max(0.7 * vein(14, 242, 0.022));
    let ridge = 1. - (2. * octaves(q, 7, 6, 243) - 1.).abs() * 1.7;
    let grit = octaves(uv, 127, 3, 251) - 0.5;
    height += 0.018 * strata + 0.045 * ridge - 0.010 * cracks + 0.004 * grit;
    light += 0.24 * strata + 0.24 * ridge - 0.30 * cracks + 0.34 * grit;
    let warmth = 0.30 * octaves(uv, 7, 4, 261) + 0.22 * strata + 0.10 * grit;
    [height, light, warmth]
}

fn litter(uv: Vec2) -> [f32; 3] {
    let warp = vec2(field(uv, 19, 311), field(uv, 19, 312)) - 0.5;
    let base = octaves(uv + warp * 0.05, 8, 5, 331);
    let mut height = 0.020 * base;
    let mut light = 0.10 + 0.52 * base;
    let mut warmth = 0.62 + 0.4 * (octaves(uv, 21, 3, 341) - 0.5);
    // Fallen leaves, then low ferns and saplings standing above them.
    let leaf = cells(uv + warp * 0.01, 151, 351);
    light += 0.17 * random(leaf.id).powi(2) * (1. - smooth(0.25, 0.5, leaf.near));
    let fern = cells(uv + warp * 0.05, 39, 361);
    if random(fern.id ^ 3) < 0.62 {
        let angle = fern.offset.y.atan2(fern.offset.x);
        let fronds = (angle * (5. + (fern.id % 4) as f32) + random(fern.id) * 9.).cos();
        let radius = 0.40 + 0.38 * random(fern.id ^ 4) + 0.09 * fronds;
        let dome = (1. - fern.near / radius).max(0.);
        let cover = smooth(0.02, 0.22, dome);
        height += 0.021 * dome.sqrt() * cover;
        light += cover * (0.24 * dome * (0.6 + 0.4 * fronds) - 0.03);
        warmth += (0.24 - warmth) * cover * 0.8;
    }
    light += 0.24 * (octaves(uv, 201, 2, 371) - 0.5);
    [height, light, warmth]
}

/// Grass filaments are painted in texels, independently of the larger
/// tussocks. A clump shares a bend and a shade, with young shoots catching
/// the light at their tips. Wrap every stroke through the tile edges.
fn blades() -> Vec<[f32; 3]> {
    let n = WIDTH as f32;
    let mut sod = vec![[0., 0.23, 0.46]; WIDTH * WIDTH];
    let wrap = |x: f32| x.floor() as i32 as usize & (WIDTH - 1);
    for clump in 0..16_384u32 {
        let key = hash(clump ^ 0xd721);
        let tuft = |i| random(key ^ i);
        let uv = vec2(tuft(0), tuft(1));
        let flow = std::f32::consts::TAU * field(uv, 6, 42) + 3.87 * tuft(7);
        let warmth = 0.49 * tuft(4);
        let length = 10. + 11. * tuft(5);
        for k in 0..7 {
            let r = |salt: u32| tuft(127 + 23 * k + salt);
            let direction = Vec2::from_angle(flow + (r(1) - 0.5) * 3.27);
            let base = uv * n + Vec2::from_angle(std::f32::consts::TAU * r(7)) * (7. * r(2));
            let bow = 1.27 * (r(5) - 0.5);
            let span = length * (0.55 + 0.75 * r(4));
            let thickness = 0.61 + 0.86 * r(6);
            let green = warmth + 0.49 * r(8);
            let tones = 0.13 + 0.38 * r(10);
            let across = direction.perp();
            let steps = (span * 1.17).ceil() as usize;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let point = base + (direction + across * (t * bow)) * span * t;
                let width = thickness * (1. - 0.86 * t * t);
                let z = (0.62 + 0.61 * tones) * t * (1.8 - 0.91 * t);
                let glow = tones + 0.38 * t;
                for off in -1..=1 {
                    let side = off as f32;
                    let q = point + across * side;
                    let texel = &mut sod[wrap(q.y) * WIDTH + wrap(q.x)];
                    let top = z * (1. - 0.16 * side.abs());
                    if top > texel[0] && side.abs() < width + 0.29 {
                        *texel = [top, glow + side * 0.094, green];
                    }
                }
            }
        }
    }
    for pixel in &mut sod {
        pixel[0] *= 1.64 / n;
    }
    sod
}

/// Sixteen side views of a strip of sod. Sprays share a root but spread
/// in different directions. Pre-multiply by coverage for ordinary filtered
/// sampling on edge, including the finest row of exposed tips.
fn strips() -> Vec<Pixel> {
    let mut image = vec![[0; 4]; WIDTH * WIDTH];
    let side = WIDTH / 16;
    let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
    for strip in 0..16 {
        for root in 0..127u32 {
            let key = hash(741 + strip as u32 * 127 + root);
            let r = |k| random(key ^ k);
            let start = r(0) * WIDTH as f32;
            let reach = 0.57 + 0.34 * r(1);
            let fold = 28. * (r(2) - 0.5);
            let dry = 0.69 * r(3);
            for j in 0..6 {
                let seed = |k: u32| r(5 + 19 * j + k);
                let len = (reach * (0.45 + 0.56 * seed(1)) * side as f32).ceil() as usize;
                let lean = fold + 5. * (j as f32 - 2.5) + 6. * (seed(2) - 0.5);
                let curve = 25. * (seed(5) - 0.5);
                let width = 0.83 + 1.75 * seed(3);
                let x = start + 5. * (seed(4) - 0.5);
                let side_light = 0.32 * seed(6);
                let hue = dry + 0.31 * seed(7);
                for y in 0..len {
                    let t = y as f32 / len as f32;
                    let u = x + t * (lean + t * curve);
                    let radius = width * (0.73 + 0.41 * t - 1.09 * t * t * t);
                    let row = (strip * side + y) * WIDTH;
                    for i in -3..=3 {
                        let offset = u.floor() + i as f32;
                        let dx = offset - u;
                        let alpha = (radius + 0.5 - dx.abs()).clamp(0., 1.);
                        if alpha == 0. {
                            continue;
                        }
                        let cell = &mut image[row + (offset as i32 as usize & (WIDTH - 1))];
                        let key = 0.11 + 0.55 * t + 0.1 * dx + side_light;
                        for (dst, value) in cell.iter_mut().zip([key, hue, t, 1.]) {
                            *dst = byte(
                                alpha * value.clamp(0., 1.) + (1. - alpha) * (*dst as f32 / 255.),
                            );
                        }
                    }
                }
            }
        }
    }
    image
}

fn surface(which: usize) -> Vec<[f32; 3]> {
    if which == 4 {
        return blades();
    }
    let material = [turf, soil, rock, litter][which];
    let n = WIDTH;
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(16));
    let rows = n.div_ceil(threads);
    let mut raw = vec![[0f32; 3]; n * n];
    std::thread::scope(|s| {
        for (band, part) in raw.chunks_mut(rows * n).enumerate() {
            s.spawn(move || {
                for (i, out) in part.iter_mut().enumerate() {
                    let at = vec2((i % n) as f32, (band * rows + i / n) as f32) + 0.5;
                    *out = material(at / n as f32);
                }
            });
        }
    });
    raw
}

fn layer(which: usize) -> Vec<Pixel> {
    if which == MATERIALS {
        return strips();
    }
    // Steepest lean before surface normals saturate.
    let relief = [0.62, 0.72, 0.62, 0.40, 1.57][which];
    let n = WIDTH;
    let mut raw = surface(which);
    // Broad blotches would betray the edges of the tile from the air. The
    // world has its own large variation, so take most of them out here.
    let blocks = 8;
    let side = n / blocks;
    let mut broad = vec![[0f32; 2]; blocks * blocks];
    for (i, v) in raw.iter().enumerate() {
        let b = &mut broad[i % n / side + i / n / side * blocks];
        b[0] += v[1] / (side * side) as f32;
        b[1] += v[2] / (side * side) as f32;
    }
    for (i, v) in raw.iter_mut().enumerate() {
        let p = (vec2((i % n) as f32, (i / n) as f32) + 0.5) / side as f32 - 0.5;
        let f = p - p.floor();
        let c = p.floor().as_ivec2();
        for k in 0..2 {
            let at = |x: i32, y: i32| {
                let q = (c + ivec2(x, y)).rem_euclid(IVec2::splat(blocks as i32));
                broad[q.x as usize + q.y as usize * blocks][k]
            };
            let a = at(0, 0) * (1. - f.x) + at(1, 0) * f.x;
            let b = at(0, 1) * (1. - f.x) + at(1, 1) * f.x;
            v[k + 1] -= 0.85 * (a * (1. - f.y) + b * f.y);
        }
    }
    // Centre brightness and warmth, and give every layer the same spread, so
    // the shader alone decides the colour and contrast of the ground.
    let stat = |c: usize| {
        let mean = raw.iter().map(|v| v[c] as f64).sum::<f64>() / raw.len() as f64;
        let var = raw
            .iter()
            .map(|v| (v[c] as f64 - mean).powi(2))
            .sum::<f64>()
            / raw.len() as f64;
        (mean as f32, var.sqrt() as f32)
    };
    let (light, warm) = (stat(1), stat(2));
    let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
    (0..n * n)
        .map(|i| {
            let (x, y) = (i % n, i / n);
            let h = |dx: usize, dy: usize| raw[(x + dx) % n + (y + dy) % n * n][0];
            let slope = vec2(h(n - 1, 0) - h(1, 0), h(0, n - 1) - h(0, 1)) * n as f32 * 0.5;
            [
                byte(0.5 + (raw[i][1] - light.0) / light.1 * 0.19),
                byte(0.5 + (raw[i][2] - warm.0) / warm.1 * 0.19),
                byte(0.5 + 0.5 * slope.x * relief),
                byte(0.5 + 0.5 * slope.y * relief),
            ]
        })
        .collect()
}

/// All layers with their mips, in the order the device expects them. Smaller
/// levels keep some of the contrast that plain averaging would lose.
pub fn atlas() -> Vec<Pixel> {
    let mut data = Vec::with_capacity(LAYERS * WIDTH * WIDTH * 4 / 3 + 64);
    let layers = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..LAYERS).map(|k| s.spawn(move || layer(k))).collect();
        jobs.into_iter()
            .map(|job| job.join().expect("ground material"))
            .collect::<Vec<_>>()
    });
    for (index, base) in layers.into_iter().enumerate() {
        let mut level = base;
        let mut w = WIDTH;
        loop {
            data.extend_from_slice(&level);
            if w == 1 {
                break;
            }
            let half = w / 2;
            let crisp = if w > 64 && index < MATERIALS {
                1.10
            } else {
                1.
            };
            level = (0..half * half)
                .map(|i| {
                    let k = (i % half + i / half * w) * 2;
                    std::array::from_fn(|c| {
                        let sum: u32 = [k, k + 1, k + w, k + w + 1]
                            .iter()
                            .map(|&j| level[j][c] as u32)
                            .sum();
                        let mean = sum as f32 / 4.;
                        (127.5 + (mean - 127.5) * crisp + 0.5).clamp(0., 255.) as u8
                    })
                })
                .collect();
            w = half;
        }
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn materials_tile_and_average_to_neutral_ground() {
        for material in [turf, soil, rock, litter] {
            for t in [0.03, 0.41, 0.77] {
                for (a, b) in [(vec2(0., t), vec2(1., t)), (vec2(t, 0.), vec2(t, 1.))] {
                    let (a, b) = (material(a), material(b));
                    for c in 0..3 {
                        assert!((a[c] - b[c]).abs() < 0.03, "{a:?} {b:?}");
                    }
                }
            }
        }
        let data = atlas();
        let size: usize = (0..LEVELS).map(|l| (WIDTH >> l).pow(2)).sum();
        assert_eq!(data.len(), size * LAYERS);
        for k in 0..MATERIALS {
            let base = &data[k * size..][..WIDTH * WIDTH];
            for c in 0..4 {
                let mean = base.iter().map(|p| p[c] as f64).sum::<f64>() / base.len() as f64;
                assert!((mean - 127.5).abs() < 7., "layer {k} field {c}: {mean}");
            }
            // The last level is what the horizon sees.
            let far = data[k * size + size - 1];
            assert!(far.iter().all(|v| (108..148).contains(v)), "{far:?}");
        }
    }

    #[test]
    fn grass_profiles_have_distinct_roots_and_tips() {
        let tile = strips();
        for row in tile.as_chunks::<{ WIDTH * WIDTH / 16 }>().0 {
            let band = |start, end| {
                let part = &row[WIDTH * start..WIDTH * end];
                part.iter().map(|p| p[3] as u32).sum::<u32>() as f32 / (255. * part.len() as f32)
            };
            let coverage = [band(4, 16), band(25, 33), band(47, 55)];
            assert!(
                coverage[0] > 0.58
                    && coverage[0] > coverage[1]
                    && coverage[1] > coverage[2]
                    && coverage[2] > 0.005,
                "{coverage:?}"
            );
            assert!(row.iter().all(|p| p[..3].iter().all(|&v| v <= p[3])));
            assert_eq!(band(61, 64), 0.);
        }
    }

    /// Writes the layers for inspection: `cargo test earth_sheet -- --ignored`.
    #[test]
    #[ignore]
    fn earth_sheet() {
        let data = atlas();
        let size: usize = (0..LEVELS).map(|l| (WIDTH >> l).pow(2)).sum();
        let mut sheet = Vec::new();
        for y in 0..WIDTH {
            for k in 0..MATERIALS {
                for x in 0..WIDTH {
                    let p = data[k * size + y * WIDTH + x];
                    let sun = 0.75 * (p[2] as f32 + p[3] as f32 - 255.);
                    sheet.extend_from_slice(&[(p[0] as f32 + sun).clamp(0., 255.) as u8; 3]);
                }
            }
        }
        std::fs::create_dir_all("artifacts/s3").unwrap();
        std::fs::write("artifacts/s3/earth.rgb", sheet).unwrap();
    }
}
