//! Cloth, rugs and pictures, painted once into textures. The room shader and
//! the catalogue read the same sheets, so a thumbnail always tells the truth.
use glam::{Vec2, Vec3, Vec4, vec2, vec3, vec4};
use rayon::prelude::*;
use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

/// Pixels along one side of a cloth tile, and its real size in metres.
pub const CLOTH: usize = 256;
pub const TILE: f32 = 0.24;
pub const CLOTHS: usize = 28;
/// The last four are stone, whose veins need a wider sheet.
pub const STONES: usize = 24;
pub const SLAB: f32 = 0.84;
/// Pixels along one side of a rug or a picture.
pub const ART: usize = 512;
pub const RUGS: usize = 18;
pub const ARTS: usize = RUGS + 22;

/// Tone (half is the plain dye, less is deeper, more is paler), relief,
/// contrast colour and sheen.
pub static CLOTH_SHEETS: LazyLock<Vec<[u8; 4]>> =
    LazyLock::new(|| paint(CLOTH, CLOTHS, |n, p, _| cloth(n, p)));
/// Colour, and how far the chosen finish takes its place.
pub static ART_SHEETS: LazyLock<Vec<[u8; 4]>> = LazyLock::new(|| {
    paint(ART, ARTS, |n, p, _| {
        if n < RUGS {
            rug(n, p)
        } else {
            picture(n - RUGS, p)
        }
    })
});

/// Plain threads, not the shared pool: a worker of the pool which waited here
/// for the sheets could be the very one needed to finish them.
fn paint(size: usize, layers: usize, f: impl Fn(usize, Vec2, f32) -> Vec4 + Sync) -> Vec<[u8; 4]> {
    let mut out = vec![[0; 4]; size * size * layers];
    let crew = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(12);
    let rows = (size * layers).div_ceil(crew);
    std::thread::scope(|s| {
        for (j, part) in out.chunks_mut(rows * size).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, pixel) in part.iter_mut().enumerate() {
                    let i = j * rows * size + i;
                    let (n, y, x) = (i / size / size, i / size % size, i % size);
                    let p = (vec2(x as f32, y as f32) + 0.5) / size as f32;
                    let c = f(n, p, 1. / size as f32).clamp(Vec4::ZERO, Vec4::ONE) * 255.;
                    *pixel = c.to_array().map(|v| (v + 0.5) as u8);
                }
            });
        }
    });
    out
}
/// Every layer with its smaller copies, as a device expects an array of them.
pub fn with_mips(sheet: &[[u8; 4]], size: usize) -> Vec<u8> {
    let layers = sheet.len() / (size * size);
    let parts: Vec<Vec<u8>> = (0..layers)
        .into_par_iter()
        .map(|n| {
            let mut level = sheet[n * size * size..(n + 1) * size * size].to_vec();
            let mut side = size;
            let mut out = bytemuck::cast_slice::<_, u8>(&level).to_vec();
            while side > 1 {
                let half = side / 2;
                level = (0..half * half)
                    .map(|i| {
                        let (x, y) = (i % half * 2, i / half * 2);
                        let four = [0, 1, side, side + 1].map(|d| level[y * side + x + d]);
                        std::array::from_fn(|c| {
                            ((four.iter().map(|p| p[c] as u32).sum::<u32>() + 2) >> 2) as u8
                        })
                    })
                    .collect();
                side = half;
                out.extend_from_slice(bytemuck::cast_slice(&level));
            }
            out
        })
        .collect();
    parts.concat()
}
fn read(sheet: &[[u8; 4]], size: usize, layer: usize, uv: Vec2) -> Vec4 {
    let p = uv * size as f32 - 0.5;
    let (cell, t) = (p.floor(), p - p.floor());
    let at = |x: i32, y: i32| {
        let s = size as i32;
        let (x, y) = (x.rem_euclid(s) as usize, y.rem_euclid(s) as usize);
        Vec4::from(sheet[(layer * size + y) * size + x].map(f32::from)) / 255.
    };
    let (x, y) = (cell.x as i32, cell.y as i32);
    let top = at(x, y).lerp(at(x + 1, y), t.x);
    top.lerp(at(x, y + 1).lerp(at(x + 1, y + 1), t.x), t.y)
}
/// The colour of cloth at a spot in metres, as `fabric` in room.wgsl.
pub fn fabric(base: Vec3, layer: u8, at: Vec2) -> Vec3 {
    let layer = layer as usize % CLOTHS;
    let tile = if layer < STONES { TILE } else { SLAB };
    let s = read(&CLOTH_SHEETS, CLOTH, layer, at / tile);
    let pale = base.lerp(vec3(0.98, 0.94, 0.86), 0.46);
    let deep = base * vec3(0.58, 0.55, 0.58);
    let c = deep.lerp(base, (s.x * 2.).min(1.));
    let c = c.lerp(pale, (s.x * 2. - 1.).max(0.));
    let green = if layer < STONES {
        vec3(0.40, 0.52, 0.34)
    } else {
        vec3(0.66, 0.38, 0.27)
    };
    let green = green.lerp(base, 0.25);
    c.lerp(green, s.z) * (0.5 + s.y)
}
/// A rug or a picture. `uv` runs over the whole piece from its corner.
pub fn art(base: Vec3, layer: usize, uv: Vec2) -> Vec3 {
    let c = read(
        &ART_SHEETS,
        ART,
        layer % ARTS,
        uv.clamp(vec2(0.001, 0.001), vec2(0.999, 0.999)),
    );
    let own = c.truncate();
    let tone = own.dot(vec3(0.3, 0.55, 0.15)) * 1.8;
    own.lerp((base * tone).min(Vec3::ONE), c.w)
}

// Small tools -------------------------------------------------------------
fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// One inside a shape, falling to nothing over a pixel or two.
fn ink(d: f32, soft: f32) -> f32 {
    1. - step(-soft, soft, d)
}
fn fold(v: f32) -> f32 {
    (v.rem_euclid(1.) - 0.5).abs()
}
fn hash(p: Vec2) -> f32 {
    let q = (p.x * 127.1 + p.y * 311.7).sin() * 43758.547;
    q - q.floor()
}
/// Noise which repeats every `period` cells.
fn noise(p: Vec2, period: f32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (3. - 2. * f);
    let at = |dx: f32, dy: f32| {
        let c = vec2((i.x + dx).rem_euclid(period), (i.y + dy).rem_euclid(period));
        hash(c)
    };
    let a = at(0., 0.) + (at(1., 0.) - at(0., 0.)) * f.x;
    let b = at(0., 1.) + (at(1., 1.) - at(0., 1.)) * f.x;
    a + (b - a) * f.y
}
fn cloud(p: Vec2, cells: f32) -> f32 {
    let mut sum = 0.;
    let mut k = 0.5;
    let mut c = cells;
    for _ in 0..4 {
        sum += k * noise(p * c, c);
        k *= 0.5;
        c *= 2.;
    }
    sum / 0.9375
}
/// The offset from the nearest centre of a half-drop repeat, and which one.
fn drop(p: Vec2, across: f32, down: f32) -> (Vec2, Vec2) {
    let row = (p.y * down).floor();
    let x = p.x * across + 0.5 * (row.rem_euclid(2.));
    let cell = vec2(x.floor(), row);
    let q = vec2(x - x.floor() - 0.5, p.y * down - row - 0.5);
    (q / vec2(across, down), vec2(cell.x.rem_euclid(across), row))
}
fn petals(q: Vec2, n: f32, r: f32, deep: f32, turn: f32) -> f32 {
    q.length() - r * (1. - deep + deep * (q.y.atan2(q.x) * n + turn).cos())
}
fn star(q: Vec2, r: f32) -> f32 {
    let t = 2. * fold((q.y.atan2(q.x) / TAU - 0.25) * 5. + 0.5);
    q.length() - r * (1. - 0.60 * t.sqrt())
}
fn blade(q: Vec2, angle: f32, long: f32, wide: f32) -> f32 {
    let q = Vec2::from_angle(-angle).rotate(q);
    let t = (q.x / long).clamp(0., 1.);
    let half = wide * (PI * t.powf(0.8)).sin().max(0.);
    let over = (q.x - long).max(-q.x).max(0.);
    q.y.abs() - half + over
}

/// Marble, terrazzo, concrete and granite.
fn stone(n: usize, p: Vec2) -> Vec4 {
    let s = 1.2 / CLOTH as f32;
    let soft = cloud(p, 4.) - 0.5;
    let fine = cloud(p, 32.) - 0.5;
    let (mut tone, mut relief, mut contrast) = (0.5, 0.5, 0.);
    match n {
        0 => {
            // Veins follow the creases of a slow cloud.
            let bend = vec2(cloud(p + 0.37, 3.), cloud(p + 0.71, 3.)) - 0.5;
            for (cells, wide, deep) in [(2., 0.026, 0.40), (3., 0.016, 0.26), (5., 0.012, 0.14)] {
                let v = noise(p * cells + bend * 1.3, cells) - 0.5;
                let line = 1. - step(0., wide * (1. + 3. * (soft + 0.5)), v.abs());
                tone -= deep * line * (0.45 + 0.55 * noise(p * 6. + cells, 6.));
            }
            tone += 0.13 + 0.16 * soft;
        }
        1 => {
            // Chips of three sizes, set close.
            for (cells, r) in [(9., 0.40), (17., 0.33), (31., 0.30)] {
                let i = (p * cells).floor();
                for k in 0..9 {
                    let c = i + vec2((k % 3) as f32 - 1., (k / 3) as f32 - 1.);
                    let id = vec2(c.x.rem_euclid(cells), c.y.rem_euclid(cells)) + cells;
                    if hash(id + 5.) < 0.35 {
                        continue;
                    }
                    let q = p * cells - c - 0.25 - 0.5 * vec2(hash(id), hash(id + 9.));
                    let angle = hash(id + 2.) * TAU;
                    let q = Vec2::from_angle(angle).rotate(q) * vec2(1., 1.5);
                    let d = q.x.abs().max(q.y.abs()).max((q.x + q.y).abs() * 0.75)
                        - r * (0.5 + 0.5 * hash(id + 7.));
                    let chip = ink(d / cells, s);
                    let pick = hash(id + 11.);
                    let to = if pick < 0.4 { 0.12 } else { 0.95 };
                    tone += (to - tone) * chip;
                    contrast += (f32::from(pick > 0.8) * 0.8 - contrast) * chip;
                }
            }
        }
        2 => {
            tone += 0.30 * soft + 0.10 * fine;
            for cells in [13., 29.] {
                let i = (p * cells).floor();
                let id = vec2(i.x.rem_euclid(cells), i.y.rem_euclid(cells));
                if hash(id) > 0.86 {
                    let q = p * cells - i - 0.5;
                    let hole = ink(q.length() / cells - 0.16 / cells, s);
                    tone -= 0.24 * hole;
                    relief -= 0.10 * hole;
                }
            }
        }
        _ => {
            let a = noise(p * 110., 110.);
            let b = noise(p * 64. + 7., 64.);
            tone += 0.55 * (a - 0.5) + 0.36 * (b - 0.5) + 0.22 * soft;
            tone -= 0.34 * step(0.74, 0.82, b);
        }
    }
    relief += 0.03 * fine;
    vec4(tone, relief, contrast, 0.5)
}
fn cloth(n: usize, p: Vec2) -> Vec4 {
    if n >= STONES {
        return stone(n - STONES, p);
    }
    let s = 1.4 / CLOTH as f32;
    // Threads over and under, on every cloth.
    let thread = |k: f32| (p.x * TAU * k).sin() * (p.y * TAU * k).sin();
    let slub = cloud(p * vec2(1., 1.), 8.) - 0.5;
    let mut tone = 0.5 + 0.07 * slub;
    let mut relief = 0.5 + 0.045 * thread(64.) + 0.05 * slub;
    let mut green = 0.;
    let mut sheen = 0.1;
    match n {
        0 => {
            let a = noise(vec2(p.x * 6., p.y * 96.), 96.) - 0.5;
            let b = noise(vec2(p.x * 96., p.y * 6.), 96.) - 0.5;
            tone += 0.13 * (a + b);
            relief += 0.06 * (a + b);
        }
        1 => {
            let zig = p.x * 16. + 2. * fold(p.y * 8.) * 2.;
            let d = step(0.18, 0.30, fold(zig));
            tone += 0.17 * (d - 0.5);
            relief += 0.05 * (d - 0.5);
        }
        2 => {
            let d = fold(p.x * 3.) / 3.;
            tone += 0.44 * ink(d - 0.05, s) - 0.30 * ink((d - 0.095).abs() - 0.008, s);
        }
        3 => {
            let (q, id) = drop(p, 2., 2.);
            let turn = hash(id) * TAU;
            for i in 0..3 {
                let a = turn + i as f32 * 2.2 + 0.5;
                green = f32::max(green, ink(blade(q, a, 0.20, 0.035), s) * 0.9);
            }
            let wob = petals(q, 6., 0.125, 0.22, turn);
            let bloom = ink(wob, s);
            tone += (0.46 - tone + 0.5) * bloom;
            tone -= bloom * 0.35 * step(0.13, 0.02, q.length());
            tone -= bloom * 0.18 * (q.y.atan2(q.x) * 6. + turn).cos().min(0.).abs();
            green *= 1. - bloom;
            let (q, id) = drop(p + vec2(0.25, 0.13), 4., 4.);
            if hash(id + 3.) > 0.45 {
                let bud = ink(petals(q, 5., 0.032, 0.25, 0.), s);
                tone += 0.35 * bud * (1. - bloom);
            }
        }
        4 => {
            let line = |v: f32| ink(fold(v * 2. + 0.5) / 2. - 0.012, s);
            let thin = |v: f32| ink((fold(v * 2. + 0.5) / 2. - 0.03).abs() - 0.003, s);
            tone += 0.40 * line(p.x).max(line(p.y)) + 0.22 * thin(p.x).max(thin(p.y));
        }
        5 => {
            let (q, _) = drop(p, 6., 6.);
            tone += 0.46 * ink(q.length() - 0.036, s);
        }
        6 => {
            let nap = cloud(p + vec2(0.3 * slub, 0.), 4.) - 0.5;
            tone = 0.47 + 0.10 * nap;
            relief = 0.5 + 0.10 * nap;
            sheen = 1.;
        }
        7 => {
            let rib = (p.x * TAU * 28.).cos();
            tone = 0.46 + 0.10 * rib + 0.05 * slub;
            relief = 0.48 + 0.13 * rib + 0.03 * (p.y * TAU * 50.).sin();
            sheen = 0.7;
        }
        8 => {
            let band = |v: f32| if fold(v * 8.) < 0.25 { 1. } else { 0. };
            let twill = 0.5 + 0.5 * ((p.x + p.y) * TAU * 64.).sin().signum();
            let (a, b): (f32, f32) = (band(p.x), band(p.y));
            tone = 0.98 - 0.24 * (a + b) - 0.06 * twill * (a - b).abs();
        }
        9 => {
            let (q, _) = drop(p, 1., 2.);
            let q = vec2(q.x.abs(), q.y);
            let mut d = petals(q - vec2(0., 0.02), 8., 0.10, 0.18, PI);
            for (a, y, l) in [
                (1.05, -0.17, 0.20),
                (0.25, -0.10, 0.26),
                (-0.55, 0.12, 0.20),
                (1.35, 0.09, 0.15),
            ] {
                d = d.min(blade(q - vec2(0.04, y), a, l, 0.038));
            }
            let ogee = (q.x - 0.27 - 0.14 * (q.y * TAU * 2.).cos()).abs() - 0.013;
            d = d.min(ogee);
            let motif = ink(d, s);
            tone += 0.22 * motif;
            relief += 0.05 * motif;
            sheen = 0.25 + 0.7 * motif;
        }
        10 => {
            let v = p.y * 6. + 2. * fold(p.x * 3.);
            let band = v.rem_euclid(1.);
            tone = if band < 0.33 {
                0.93
            } else if band < 0.52 {
                0.28
            } else {
                0.5
            };
        }
        11 => {
            let g = p * 4.;
            let odd = (g.x.floor() + g.y.floor()).rem_euclid(2.);
            let f = g - g.floor();
            let f = if odd > 0.5 { vec2(1. - f.x, f.y) } else { f };
            tone = if f.x > f.y { 0.88 } else { 0.30 };
            let line = (f.x - f.y)
                .abs()
                .min(f.x.min(1. - f.x))
                .min(f.y.min(1. - f.y));
            tone += (0.5 - tone) * ink(line - 0.05, 0.012);
        }
        12 => {
            let (q, id) = drop(p, 4., 4.);
            let r = 0.030 + 0.030 * hash(id);
            tone += 0.45 * ink(star(q, r), s);
        }
        13 => {
            for (shift, k) in [(0., 0.34), (0.5, -0.20)] {
                let q = vec2((p.x * 2. + shift).rem_euclid(1.) - 0.5, p.y);
                let bend = 0.10 * (q.y * TAU + shift * 7.).sin();
                let x = q.x - bend;
                let mut d = x.abs() - 0.012;
                for side in [-1., 1.] {
                    let y = (q.y * 6. + 0.25 * side).rem_euclid(1.) - 0.2;
                    let lobe = blade(vec2(x * side, (y - x.abs() * 0.9) / 3.), 0.12, 0.34, 0.05);
                    d = d.min(lobe);
                }
                tone += k
                    * ink(d, s * 2.)
                    * if k < 0. {
                        1. - ink(tone * 0. + d + 1., s)
                    } else {
                        1.
                    };
            }
        }
        14 => {
            let set = |v: f32| {
                let d = fold(v);
                let wide = ink(d - 0.15, s);
                let fine = ink((d - 0.30).abs() - 0.012, s);
                (wide, fine)
            };
            let ((a, b), (c, d)) = (set(p.x), set(p.y));
            let twill = ((p.x + p.y) * TAU * 64.).sin() * 0.03;
            tone = 0.5 - 0.20 * (a + c) + 0.42 * (b + d).min(1.) + twill;
            green = 0.28 * (a * c);
        }
        15 => {
            let curl = |k: f32, o: f32| {
                let w = vec2(noise(p * k + o, k), noise(p.yx() * k + o + 5., k));
                ((w.x * 9.).sin() * (w.y * 9.).cos()).abs()
            };
            let c = curl(24., 0.).max(curl(32., 9.) * 0.9);
            tone = 0.62 + 0.20 * (c - 0.5);
            relief = 0.42 + 0.17 * c;
        }
        16 => {
            let x = p.x * 12.;
            let side = x.rem_euclid(1.) - 0.5;
            let y = (p.y * 16. + 1.4 * side.abs()).rem_euclid(1.);
            let puff = (1. - (2. * y - 1.).powi(2)).max(0.)
                * (1. - (4. * side.abs() - 1.).powi(2)).max(0.);
            tone = 0.42 + 0.20 * puff;
            relief = 0.34 + 0.24 * puff.sqrt();
        }
        17 => tone = if fold(p.x * 2.) < 0.25 { 0.96 } else { 0.5 } + 0.05 * slub,
        18 => {
            let feather = (noise(vec2(p.x * 96., p.y * 6.), 96.) - 0.5) * 0.07;
            let (q, _) = drop(vec2(p.x, p.y + feather), 2., 2.);
            let d = q.x.abs() * 1.1 + q.y.abs();
            tone = 0.5;
            for (r, v) in [(0.24, 0.92), (0.17, 0.26), (0.115, 0.92), (0.05, 0.40)] {
                tone += (v - tone) * ink(d - r, 0.012);
            }
        }
        19 => {
            let (a, b) = ((p.x + p.y) * 3., (p.x - p.y) * 3.);
            let d = fold(a + 0.5).min(fold(b + 0.5));
            let puff = step(0., 0.36, d);
            tone += 0.10 * (puff - 0.6);
            relief = 0.34 + 0.20 * puff;
            sheen = 0.4;
        }
        20 => {
            let warp = vec2(cloud(p, 6.), cloud(p + 0.37, 6.)) - 0.5;
            let mut near = (9f32, Vec2::ZERO, Vec2::ZERO);
            let g = p * 7.;
            for j in -1..=1 {
                for i in -1..=1 {
                    let c = g.floor() + vec2(i as f32, j as f32);
                    let w = vec2(c.x.rem_euclid(7.), c.y.rem_euclid(7.));
                    let q = g - c - vec2(0.25 + 0.5 * hash(w), 0.25 + 0.5 * hash(w + 9.));
                    let q = q + warp * 0.5;
                    if q.length() < near.0 {
                        near = (q.length(), q, w);
                    }
                }
            }
            let (d, q, w) = near;
            let r = 0.27 + 0.10 * hash(w + 3.);
            let gap = (q.y.atan2(q.x) * 2. + hash(w + 5.) * TAU).cos();
            tone = 0.62 - 0.20 * ink(d - r * 0.6, 0.08);
            if gap < 0.72 {
                tone -= 0.60 * ink((d - r).abs() - 0.075, 0.04);
            }
        }
        21 => {
            let g = p * 8.;
            let f = g - g.floor();
            let (a, b) = (f.x < 0.5, f.y < 0.5);
            let stripe = ((f.x + f.y) * 4.).rem_euclid(2.) < 1.;
            let dark = if a && b {
                true
            } else if !a && !b {
                false
            } else {
                stripe
            };
            tone = if dark { 0.10 } else { 0.96 };
        }
        22 => {
            // Caning: pairs of strands both ways, tied on the diagonal.
            let pair = |v: f32| ink((fold(v * 10.) - 0.13).abs() - 0.055, 0.03);
            let over = |v: f32| ink(fold(v * 10. + 0.5) - 0.09, 0.03);
            let net = pair(p.x)
                .max(pair(p.y))
                .max(over(p.x + p.y))
                .max(over(p.x - p.y));
            tone = 0.08 + 0.55 * net;
            relief = 0.26 + 0.30 * net;
        }
        _ => {
            let g = p * vec2(8., 16.);
            let odd = g.x.floor().rem_euclid(2.);
            let y = (g.y + 0.5 * odd).rem_euclid(1.) - 0.5;
            let x = g.x.rem_euclid(1.) - 0.5;
            let bulge = (1. - (2. * y).powi(2)).max(0.) * (0.55 + 0.45 * (x * PI).cos());
            tone = 0.30 + 0.32 * bulge + 0.1 * slub;
            relief = 0.24 + 0.34 * bulge.sqrt();
        }
    }
    Vec4::new(tone, relief, green, sheen)
}

// Rugs --------------------------------------------------------------------
const CREAM: Vec3 = vec3(0.90, 0.85, 0.74);
const INKY: Vec3 = vec3(0.16, 0.17, 0.22);
const RUST: Vec3 = vec3(0.66, 0.31, 0.21);
const GOLD: Vec3 = vec3(0.83, 0.62, 0.30);
const TEAL: Vec3 = vec3(0.20, 0.42, 0.43);
const MOSS: Vec3 = vec3(0.40, 0.48, 0.30);

struct Canvas(Vec3, f32);
impl Canvas {
    fn lay(&mut self, c: Vec3, cover: f32) {
        self.0 = self.0.lerp(c, cover);
        self.1 *= 1. - cover;
    }
    /// Paint which takes the colour of the chosen finish, at some brightness.
    fn dye(&mut self, tone: f32, cover: f32) {
        self.0 = self.0.lerp(Vec3::splat(tone * 0.555), cover);
        self.1 += (1. - self.1) * cover;
    }
}

fn rug(n: usize, p: Vec2) -> Vec4 {
    let mut q = p - 0.5;
    let edge = 0.5 - q.abs().max_element();
    let s = 0.0035;
    let wear = 0.90 + 0.16 * cloud(p, 6.) + 0.05 * (hash((p * 512.).floor()) - 0.5);
    let mut c = Canvas(Vec3::splat(0.555), 1.);
    match n {
        0 => {
            // Plain, bound with a darker tape.
            c.dye(1., 1.);
            c.dye(0.66, ink(edge - 0.035, s));
        }
        1 => {
            c.lay(CREAM, if fold(p.x * 7.) < 0.25 { 1. } else { 0. });
            c.dye(0.7, ink((fold(p.x * 7.) - 0.25).abs() - 0.03, 0.01));
        }
        2 | 3 => {
            // A knotted carpet: borders, a field of flowers and a medallion.
            let deep = if n == 2 { 0.95 } else { 0.55 };
            c.dye(deep, 1.);
            let (f, id) = drop(p, 14., 14.);
            let tint = [GOLD, CREAM, TEAL][(hash(id) * 2.99) as usize];
            c.lay(
                tint,
                ink(petals(f, 5., 0.017, 0.3, hash(id) * 6.), s) * 0.85,
            );
            let m = vec2(q.x.abs() * 1.0, q.y.abs());
            let star = m.x * 1.25 + m.y * 0.95 - 0.03 * ((m.x - m.y) * 60.).cos().abs();
            for (r, k) in [
                (0.30, 0),
                (0.285, 1),
                (0.20, 2),
                (0.19, 0),
                (0.10, 1),
                (0.05, 2),
            ] {
                let cover = ink(star - r, s);
                match k {
                    0 => c.lay(CREAM, cover),
                    1 => c.lay(INKY, cover),
                    _ => c.dye(1.05, cover),
                }
            }
            let ring = petals(q, 12., 0.155, 0.12, 0.);
            c.lay(GOLD, ink(ring.abs() - 0.006, s));
            let corner = (m - vec2(0.5, 0.5)).abs();
            let spandrel = corner.x + corner.y - 0.30 - 0.02 * ((corner.x - corner.y) * 70.).cos();
            c.lay(INKY, ink(spandrel, s));
            c.lay(GOLD, ink(spandrel.abs() - 0.005, s));
            for (r, k) in [(0.115, 0), (0.108, 1), (0.036, 0), (0.028, 2)] {
                let cover = ink(edge - r, s);
                match k {
                    0 => c.lay(CREAM, cover),
                    1 => c.lay(INKY, cover),
                    _ => c.dye(0.9, cover),
                }
            }
            let along = if q.x.abs() > q.y.abs() { p.y } else { p.x };
            let b = vec2(
                along * 14. - (along * 14.).floor() - 0.5,
                (edge - 0.072) * 14.,
            ) / 14.;
            let odd = (along * 14.).floor().rem_euclid(2.) > 0.5;
            let bloom = ink(petals(b, if odd { 8. } else { 4. }, 0.026, 0.3, 0.), s);
            if edge < 0.108 && edge > 0.036 {
                c.lay(if odd { CREAM } else { GOLD }, bloom);
                c.lay(RUST, ink(b.length() - 0.008, s));
            }
        }
        4 => {
            // Kilim bands of stepped diamonds.
            let bands = 8.;
            let row = (p.y * bands).floor();
            let y = p.y * bands - row - 0.5;
            let field = [RUST, INKY, GOLD, TEAL, CREAM][(hash(vec2(row, 4.)) * 4.99) as usize];
            c.lay(field, 1.);
            if row.rem_euclid(2.) < 0.5 {
                c.dye(1., 1.);
            }
            let x = fold(p.x * 6. + 0.5 * row) * 2.;
            let steps = |v: f32| (v * 8.).round() / 8.;
            let d = steps(x) + steps(y.abs() * 2.);
            c.lay(CREAM, if d < 0.80 { 1. } else { 0. });
            c.lay(INKY, if d < 0.55 { 1. } else { 0. });
            c.lay(GOLD, if d < 0.28 { 1. } else { 0. });
            c.lay(CREAM, ink(0.5 - y.abs() - 0.04, 0.02));
        }
        5 => {
            // Shaggy cream with a loose dark trellis.
            c.lay(CREAM, 1.);
            let wob = 0.02 * (cloud(p, 5.) - 0.5);
            let (a, b) = ((p.x + p.y) * 4. + wob * 8., (p.x - p.y) * 4. + wob * 8.);
            let d = (0.5 - fold(a)).min(0.5 - fold(b)).min(1.);
            let line = fold(a + 0.5).min(fold(b + 0.5));
            let _ = d;
            c.dye(0.34, ink(line - 0.035, 0.03));
        }
        6 => {
            let g = (p * 6.).floor();
            c.dye(0.60, 1.);
            c.lay(
                CREAM,
                if (g.x + g.y).rem_euclid(2.) < 0.5 {
                    1.
                } else {
                    0.
                },
            );
        }
        7 => {
            // Rings, for round rugs.
            let r = q.length() * 2.;
            let i = (r * 7.).floor();
            c.dye(0.55 + 0.17 * (i % 4.), 1.);
            c.lay(CREAM, if (i as i32) % 3 == 1 { 0.85 } else { 0. });
        }
        8 => {
            // Large overlapping cut-outs.
            c.lay(CREAM, 1.);
            let blob = |at: Vec2, r: f32, k: f32| petals(q - at, 3., r, 0.18, k);
            c.dye(1., ink(blob(vec2(-0.20, -0.13), 0.27, 0.4), s));
            c.lay(INKY, ink(blob(vec2(0.24, 0.17), 0.19, 2.), s));
            c.lay(GOLD, ink(blob(vec2(0.22, -0.27), 0.13, 1.), s));
            c.dye(0.62, ink(blob(vec2(-0.22, 0.30), 0.16, 3.), s));
            c.lay(
                RUST,
                ink((blob(vec2(0.02, 0.06), 0.24, 5.)).abs() - 0.007, s),
            );
        }
        9 => {
            c.dye(
                1.25 - 0.85 * step(0.05, 0.95, p.y + 0.10 * (cloud(p, 8.) - 0.5)),
                1.,
            );
            c.lay(CREAM, 0.7 * step(0.45, 0.0, p.y));
        }
        10 => {
            let v = p.y * 9. + 2. * fold(p.x * 5.);
            let i = v.floor().rem_euclid(3.) as i32;
            c.lay([CREAM, CREAM, INKY][i as usize], [0., 1., 0.85][i as usize]);
        }
        11 => {
            // One long braid wound into a round.
            let (r, a) = (q.length() * 2., q.y.atan2(q.x) / TAU);
            let turn = r * 11. + a;
            let i = turn.floor();
            let along = (i + a) * (3. + i * 1.4);
            // New rags are plaited in a little at a time as the braid runs on.
            let run = (i - a) * 0.8;
            let (j, mix) = (run.floor(), step(0.86, 1., run - run.floor()));
            let rag = |j: f32| {
                let own = Vec3::splat(0.555 * (0.72 + 0.28 * hash(vec2(j, 2.))));
                let dyed = f32::from(hash(vec2(j, 5.)) > 0.55) * 0.8;
                let c = [CREAM, GOLD, RUST][(hash(vec2(j, 8.)) * 2.99) as usize];
                (own.lerp(c, dyed), 1. - dyed)
            };
            let (from, to) = (rag(j), rag(j + 1.));
            c = Canvas(from.0.lerp(to.0, mix), from.1 + (to.1 - from.1) * mix);
            let strand = ((along * 6.).sin() * 0.5 + 0.5) * 0.12;
            let groove = ink(0.5 - fold(turn) - 0.40, 0.08);
            c.0 *= 1. - strand - 0.30 * (1. - groove);
        }
        12 => {
            // A meadow with a pond and a winding path.
            c.lay(vec3(0.52, 0.68, 0.38), 1.);
            let pond = petals(q - vec2(0.22, 0.18), 3., 0.16, 0.12, 1.);
            c.lay(vec3(0.88, 0.80, 0.58), ink(pond - 0.02, s));
            c.lay(vec3(0.42, 0.68, 0.80), ink(pond, s));
            let path = (q.y + 0.18 + 0.12 * (q.x * 8.).sin()).abs() - 0.045;
            c.lay(vec3(0.88, 0.80, 0.58), ink(path, s));
            let (f, id) = drop(p, 9., 9.);
            if hash(id) > 0.45 && pond > 0.05 && path > 0.03 {
                c.lay(CREAM, ink(petals(f, 5., 0.026, 0.3, 0.), s));
                c.lay(GOLD, ink(f.length() - 0.009, s));
            }
            c.dye(1., ink(edge - 0.03, s));
        }
        13 => {
            // Streets for toy cars.
            c.lay(vec3(0.50, 0.66, 0.42), 1.);
            let lane = |v: f32| fold(v * 3.) / 3.;
            let d = lane(p.x).min(lane(p.y));
            let block = (p * 3. - 0.5).floor();
            let h = hash(block);
            let inner = 0.166 - vec2(fold(p.x * 3. + 0.5), fold(p.y * 3. + 0.5)).max_element() / 3.;
            let _ = inner;
            let roof = vec2(fold(p.x * 3. + 0.5), fold(p.y * 3. + 0.5)).max_element();
            c.lay(
                [RUST, TEAL, GOLD][(h * 2.99) as usize],
                ink(roof - 0.17, 0.01),
            );
            c.lay(vec3(0.36, 0.38, 0.42), ink(d - 0.035, s));
            let dash = if fold((p.x + p.y) * 14.) < 0.25 {
                1.
            } else {
                0.
            };
            c.lay(CREAM, ink(d - 0.004, s) * dash);
            c.dye(1., ink(edge - 0.02, s));
        }
        14 => {
            // Rag weave.
            let i = (p.y * 34.).floor();
            let tint = [CREAM, RUST, TEAL, GOLD, INKY, CREAM][(hash(vec2(i, 1.)) * 5.99) as usize];
            c.lay(tint, if hash(vec2(i, 7.)) > 0.4 { 0.9 } else { 0. });
            c.0 *= 0.9 + 0.2 * noise(vec2(p.x * 60., i), 64.);
            c.0 *= 1. - 0.35 * step(0.36, 0.5, fold(p.y * 34. + 0.5) * 1.0);
        }
        15 => {
            // Cabbage roses on a dark ground.
            c.dye(0.42, 1.);
            let (f, id) = drop(p, 5., 5.);
            for i in 0..4 {
                let a = hash(id) * 6. + i as f32 * 1.6;
                c.lay(MOSS, ink(blade(f, a, 0.10, 0.022), s));
            }
            let r = f.length();
            let bloom = ink(petals(f, 7., 0.062, 0.12, 0.), s);
            c.lay(CREAM, bloom);
            c.dye(
                1.35,
                bloom
                    * step(
                        0.06,
                        0.0,
                        r + 0.012 * (f.y.atan2(f.x) * 3. + r * 160.).sin(),
                    ),
            );
            c.lay(CREAM, ink((edge - 0.03).abs() - 0.006, s));
        }
        16 => {
            // Coir with a border.
            c.lay(vec3(0.62, 0.47, 0.30), 1.);
            c.0 *= 0.80 + 0.40 * hash((p * vec2(220., 110.)).floor());
            c.dye(0.42, 0.85 * ink((edge - 0.075).abs() - 0.016, s));
            c.dye(
                0.42,
                0.85 * ink(petals(q * vec2(1., 0.6), 8., 0.10, 0.4, 0.), s),
            );
        }
        _ => {
            // Arches in warm layers.
            c.lay(CREAM, 1.);
            q.y = -q.y;
            for (i, r) in [0.43, 0.34, 0.25, 0.16].into_iter().enumerate() {
                let d = vec2(q.x, (q.y + 0.12).min(0.)).length() - r;
                let cover = ink(d, s) * if q.y > 0.36 { 0. } else { 1. };
                c.lay([RUST, GOLD, CREAM, TEAL][i], cover);
                if i == 0 || i == 3 {
                    c.dye(0.95, cover);
                }
                c.lay(
                    CREAM,
                    ink(d.abs() - 0.012, s) * if q.y > 0.36 { 0. } else { 1. },
                );
            }
        }
    }
    (c.0 * wear).extend(c.1)
}

// Pictures. Up is towards y = 0 on the sheet's far side: `v` grows upwards.
fn picture(n: usize, p: Vec2) -> Vec4 {
    let (u, v) = (p.x, p.y);
    let s = 0.003;
    let brush = cloud(vec2(u * 0.7, v), 12.) - 0.5;
    let mut c = Canvas(CREAM, 0.);
    let ridge = |k: f32, a: f32, o: f32| {
        a * ((u * k + o).sin() * 0.5
            + (u * k * 2.3 + o * 3.).sin() * 0.25
            + (cloud(vec2(u, o * 0.1), 8.) - 0.5))
    };
    match n {
        0 => {
            // Hills at dusk.
            c.0 =
                vec3(1., 0.66, 0.42).lerp(vec3(0.42, 0.47, 0.66), step(0.3, 1., v + 0.12 * brush));
            c.dye(1.35, 0.35 * step(0.55, 1., v));
            let sun = vec2(u - 0.67, v - 0.62).length();
            c.lay(vec3(1., 0.93, 0.70), ink(sun - 0.06, s));
            c.lay(vec3(1., 0.80, 0.55), 0.5 * step(0.22, 0.05, sun));
            for (h, k, a, o, tint) in [
                (0.44, 6., 0.10, 0.3, vec3(0.52, 0.44, 0.55)),
                (0.33, 8., 0.09, 2.1, vec3(0.36, 0.42, 0.45)),
                (0.21, 7., 0.08, 4.2, vec3(0.20, 0.33, 0.32)),
                (0.09, 9., 0.07, 5.5, vec3(0.11, 0.20, 0.20)),
            ] {
                c.lay(tint * (1. + 0.3 * brush), ink(v - h - ridge(k, a, o), s));
            }
        }
        1 => {
            // Open sea with one sail.
            c.0 = vec3(0.93, 0.90, 0.82).lerp(vec3(0.46, 0.66, 0.80), step(0.4, 1., v));
            c.lay(
                Vec3::ONE,
                0.7 * step(0.52, 0.70, cloud(vec2(u, v * 2.), 5.)) * step(0.45, 0.6, v),
            );
            let sea = vec3(0.12, 0.36, 0.46).lerp(vec3(0.42, 0.67, 0.68), step(0., 0.42, v));
            let glint = noise(vec2(u * 18., v * 90.), 128.);
            let water = ink(v - 0.42, s);
            c.lay(sea, water);
            c.dye(1.1, water * 0.14);
            c.lay(
                vec3(0.93, 0.96, 0.92),
                water * step(0.74, 0.90, glint) * 0.75,
            );
            let b = vec2(u - 0.62, v - 0.42);
            let sail = (b.x.abs() * 2.2 + b.y - 0.23)
                .max(-b.y + 0.02)
                .max(-b.x - 0.05);
            c.lay(vec3(0.99, 0.97, 0.91), ink(sail, s));
            c.lay(
                vec3(0.35, 0.18, 0.12),
                ink((b.x.abs() - 0.09).max((b.y + 0.005).abs() - 0.016), s),
            );
        }
        2 => {
            // Snow peaks over a lake.
            c.0 = vec3(0.80, 0.87, 0.92).lerp(vec3(0.34, 0.52, 0.72), step(0.4, 1., v));
            let v2 = if v < 0.30 { 0.60 - v } else { v };
            for (x, h, w, tint) in [
                (0.27, 0.80, 1.5, vec3(0.47, 0.54, 0.64)),
                (0.68, 0.88, 1.3, vec3(0.38, 0.45, 0.57)),
                (0.93, 0.66, 1.4, vec3(0.32, 0.40, 0.50)),
            ] {
                let jag =
                    0.05 * (cloud(vec2(u, x), 16.) - 0.5) + 0.03 * ((u * 60. + x * 9.).sin()) * 0.4;
                let top = h - (u - x).abs() * w + jag;
                let cover = ink(v2 - top, s);
                let lit = if u < x { 0.80 } else { 1.12 };
                c.lay(tint * lit, cover);
                let snow = ink(h - 0.16 + 0.06 * ((u * 70.).sin()) - v2, s);
                c.lay(vec3(0.96, 0.98, 1.) * lit.min(1.), cover * snow);
            }
            let wood = v2 - 0.36 - 0.05 * fold(u * 24.) - 0.02 * hash(vec2((u * 24.).floor(), 1.));
            c.lay(vec3(0.13, 0.25, 0.23), ink(wood, s));
            if v < 0.30 {
                c.0 = c.0.lerp(
                    vec3(0.24, 0.42, 0.50),
                    0.35 + 0.2 * noise(vec2(u * 6., v * 90.), 128.),
                );
                c.dye(1., 0.25);
            }
        }
        3 => {
            // Two breathing fields of colour.
            c.dye(1.05 + 0.25 * brush, 1.);
            let field = |lo: f32, hi: f32| {
                let d = (u - 0.5).abs() - 0.40;
                let d = d.max((v - (lo + hi) * 0.5).abs() - (hi - lo) * 0.5);
                ink(d + 0.03 * brush, 0.03)
            };
            c.lay(
                vec3(0.93, 0.78, 0.50) * (1. + 0.2 * brush),
                field(0.52, 0.92) * 0.9,
            );
            c.lay(
                vec3(0.42, 0.13, 0.13) * (1. + 0.4 * brush),
                field(0.08, 0.46) * 0.9,
            );
        }
        4 => {
            // Circle, square and triangle.
            c.lay(CREAM * (1. + 0.05 * brush), 1.);
            c.dye(1., ink(vec2(u - 0.42, v - 0.56).length() - 0.27, s));
            let t = (u - 0.60).abs() * 1.7 + (v - 0.12) - 0.50;
            c.lay(TEAL, ink(t.max(0.12 - v), s) * 0.92);
            c.lay(GOLD, ink((u - 0.30).abs().max((v - 0.27).abs()) - 0.12, s));
            c.lay(INKY, ink((v - 0.12).abs() - 0.004, s));
        }
        5 => {
            // A pressed fern.
            c.lay(vec3(0.95, 0.93, 0.86), 1.);
            let x = u - 0.5 - 0.10 * (v * 2.4 - 0.6).sin();
            let green = MOSS.lerp(vec3(0.20, 0.34, 0.26), brush + 0.5);
            c.lay(green, ink((x.abs() - 0.006).max(0.08 - v).max(v - 0.92), s));
            for side in [-1., 1.] {
                let i = (v * 15. - 0.4 * side).floor();
                let base = (i + 0.4 * side) / 15.;
                for k in -1..=1 {
                    let y0 = base + k as f32 / 15.;
                    if (0.14..0.90).contains(&y0) {
                        let long = 0.36 * (PI * ((y0 - 0.08) / 0.86)).sin().max(0.05);
                        let q = vec2(x * side, v - y0);
                        c.lay(green, ink(blade(q, 0.42, long, 0.026), s));
                        c.lay(CREAM, 0.4 * ink(blade(q, 0.42, long, 0.002), s));
                    }
                }
            }
            c.dye(
                0.9,
                ink(0.5 - (u - 0.5).abs().max((v - 0.5).abs()) - 0.035, s),
            );
        }
        6 => {
            // The city by night.
            c.0 = vec3(0.86, 0.48, 0.42).lerp(vec3(0.10, 0.12, 0.27), step(0.15, 0.9, v));
            c.dye(0.9, 0.35);
            c.lay(CREAM, ink(vec2(u - 0.77, v - 0.82).length() - 0.05, s));
            for (k, h, tint) in [
                (11., 0.62, vec3(0.25, 0.22, 0.40)),
                (8., 0.46, vec3(0.10, 0.10, 0.20)),
            ] {
                let i = (u * k).floor();
                let top = h * (0.55 + 0.45 * hash(vec2(i, k)));
                c.lay(tint, ink(v - top, s));
                let w = vec2(u * k * 4., v * 34.);
                let f = w - w.floor();
                let lit = hash(w.floor() + k) > 0.62;
                if lit && v < top - 0.03 && f.x > 0.25 && f.x < 0.75 && f.y > 0.3 && f.y < 0.8 {
                    c.lay(vec3(1., 0.83, 0.48), 0.95);
                }
            }
        }
        7 => {
            // Rainbow arches.
            c.lay(vec3(0.95, 0.91, 0.83), 1.);
            for (i, r) in [0.40, 0.31, 0.22, 0.13].into_iter().enumerate() {
                let d = vec2(u - 0.5, (v - 0.42).max(0.)).length() - r + 0.012 * brush;
                let cover = ink(d.max(0.14 - v), s);
                c.lay([RUST, GOLD, TEAL, CREAM][i], cover);
                if i == 0 {
                    c.dye(1., cover);
                }
                c.lay(
                    vec3(0.95, 0.91, 0.83),
                    ink((d.abs() - 0.013).max(0.14 - v), s),
                );
            }
        }
        8 => {
            // Folded paper triangles.
            let g = vec2(u * 5. - v * 2.5, v * 5.);
            let f = g - g.floor();
            let id = g.floor() * 2. + if f.x + f.y > 1. { 1. } else { 0. };
            let h = hash(id);
            c.dye(0.55 + 0.9 * h, 1.);
            c.lay(
                [CREAM, GOLD, TEAL, INKY][(hash(id + 4.) * 3.99) as usize],
                if h > 0.62 { 0.9 } else { 0. },
            );
        }
        9 => {
            // The moon over still water.
            c.0 = vec3(0.07, 0.10, 0.20).lerp(vec3(0.24, 0.32, 0.50), step(1., 0.35, v));
            c.dye(0.65, 0.4);
            let star = hash((p * 60.).floor());
            c.lay(CREAM, if star > 0.985 && v > 0.4 { 0.9 } else { 0. });
            let m = vec2(u - 0.5, v - 0.70).length();
            c.lay(vec3(0.62, 0.66, 0.72), 0.4 * step(0.30, 0.1, m));
            c.lay(
                vec3(0.96, 0.94, 0.84) * (0.9 + 0.3 * brush),
                ink(m - 0.13, s),
            );
            if v < 0.34 {
                c.lay(vec3(0.05, 0.09, 0.16), 0.8);
                let w = 0.04 + 0.12 * (0.34 - v) + 0.05 * (noise(vec2(3., v * 80.), 128.) - 0.5);
                c.lay(
                    CREAM,
                    0.8 * ink((u - 0.5).abs() - w, 0.01)
                        * if fold(v * 34.) < 0.3 { 1. } else { 0.15 },
                );
            }
        }
        10 => {
            // Fast paint.
            c.lay(vec3(0.94, 0.92, 0.87), 1.);
            for i in 0..26 {
                let h = |k: f32| hash(vec2(i as f32, k));
                let a = vec2(h(1.), h(2.));
                let q = Vec2::from_angle(-h(3.) * PI).rotate(p - a);
                let bend = q.y - 0.10 * (q.x * (4. + 6. * h(4.)) + h(5.) * 6.).sin();
                let long = 0.12 + 0.26 * h(6.);
                let w = (0.003 + 0.016 * h(7.)) * (1. - (q.x / long).powi(2)).max(0.);
                let cover = ink(bend.abs() - w, s) * if q.x.abs() < long { 1. } else { 0. };
                c.lay([INKY, RUST, GOLD, TEAL][i % 4], cover);
                if i % 5 == 0 {
                    c.dye(1., cover);
                }
            }
            let dots = (p * 34.).floor();
            let r = 0.4 * hash(dots + 7.).powi(6);
            c.lay(INKY, ink(((p * 34.) - dots - 0.5).length() - r, 0.05));
        }
        11 => {
            // Fruit and a jug.
            c.0 = vec3(0.35, 0.30, 0.27) * (1. + 0.7 * brush);
            c.dye(0.7, 0.45);
            c.lay(
                vec3(0.60, 0.44, 0.30) * (1. + 0.4 * brush),
                ink(v - 0.30, s),
            );
            let round = |x: f32, y: f32, r: f32| vec2(u - x, v - y).length() - r;
            let jug = (vec2((u - 0.36) * 1.35, v - 0.45).length() - 0.19)
                .min(((u - 0.36).abs() - 0.065).max((v - 0.66).abs() - 0.10));
            c.lay(
                vec3(0.87, 0.86, 0.80) * (1.05 - 1.6 * (u - 0.30).max(0.)),
                ink(jug, s),
            );
            c.dye(1.1, 0.8 * ink((v - 0.47).abs() - 0.02, s) * ink(jug, s));
            for (x, y, r, tint) in [
                (0.60, 0.34, 0.085, vec3(0.80, 0.28, 0.18)),
                (0.74, 0.32, 0.075, vec3(0.92, 0.62, 0.18)),
                (0.67, 0.29, 0.060, vec3(0.62, 0.70, 0.26)),
            ] {
                let d = round(x, y, r);
                let shade = 1.15 - 2.6 * (u - x + 0.03).max(0.) - 2. * (y - v).max(0.);
                c.lay(tint * shade * (1. + 0.3 * brush), ink(d, s));
                c.lay(
                    CREAM,
                    0.6 * ink(round(x - r * 0.35, y + r * 0.4, r * 0.14), 0.008),
                );
            }
        }
        12 => {
            // Blocks between heavy lines.
            c.lay(vec3(0.95, 0.94, 0.90), 1.);
            let (x, y) = (u, v);
            c.dye(1., if x < 0.34 && y > 0.56 { 1. } else { 0. });
            c.lay(GOLD, if x > 0.80 && y < 0.20 { 1. } else { 0. });
            c.lay(
                vec3(0.18, 0.31, 0.58),
                if x < 0.34 && y < 0.20 { 1. } else { 0. },
            );
            c.lay(
                RUST,
                if (0.34..0.80).contains(&x) && (0.20..0.34).contains(&y) {
                    1.
                } else {
                    0.
                },
            );
            for (a, lo, hi, k) in [
                (x - 0.34, 0., 1., y),
                (x - 0.80, 0., 1., y),
                (y - 0.56, 0., 0.80, x),
                (y - 0.20, 0., 1., x),
                (y - 0.34, 0.34, 1., x),
                (y - 0.80, 0.34, 1., x),
            ] {
                if (lo..hi).contains(&k) {
                    c.lay(INKY, ink(a.abs() - 0.013, s));
                }
            }
        }
        13 => {
            // Great curling waves.
            c.lay(vec3(0.94, 0.90, 0.80), 1.);
            for i in 0..5 {
                let y = 0.66 - i as f32 * 0.14;
                let crest = y + 0.07 * (u * 9. + i as f32 * 1.7).sin().abs().sqrt() - 0.03;
                let cover = ink(v - crest, s);
                c.dye([1.1, 0.9, 0.72, 0.55, 0.42][i], cover);
                let lines = fold((v - crest) * 22.);
                c.lay(
                    CREAM,
                    cover * ink(lines - 0.10, 0.03) * step(-0.14, -0.02, v - crest),
                );
            }
            c.lay(RUST, ink(vec2(u - 0.76, v - 0.84).length() - 0.075, s));
        }
        14 => {
            // A sitter in profile against a halo.
            c.dye(0.95 + 0.2 * brush, 1.);
            c.lay(GOLD, ink(vec2(u - 0.5, v - 0.60).length() - 0.31, s));
            let q = vec2(u - 0.5, v);
            let head = vec2(q.x * 1.18, q.y - 0.60).length() - 0.165;
            let nose = blade(q - vec2(0.10, 0.60), -0.25, 0.115, 0.03);
            let neck = (q.x.abs() - 0.075).max((q.y - 0.42).abs() - 0.10);
            let body = vec2(q.x * 0.72, q.y - 0.10).length() - 0.24;
            c.lay(INKY, ink(body, s));
            c.lay(vec3(0.76, 0.51, 0.38), ink(head.min(neck).min(nose), s));
            let hair = (vec2((q.x + 0.035) * 1.05, q.y - 0.655).length() - 0.175)
                .max(0.60 - q.y - q.x * -0.9 - 0.02);
            let bun = vec2(q.x + 0.19, q.y - 0.66).length() - 0.07;
            c.lay(vec3(0.20, 0.12, 0.10), ink(hair.min(bun), s));
            c.lay(RUST, ink(vec2(q.x - 0.02, q.y - 0.545).length() - 0.016, s));
        }
        15 => {
            // A bold poster sun.
            c.dye(1., 1.);
            let q = vec2(u - 0.5, v - 0.40);
            let ray = fold(q.y.atan2(q.x) / TAU * 26.);
            c.lay(
                CREAM,
                if ray < 0.25 && q.length() > 0.26 {
                    0.92
                } else {
                    0.
                },
            );
            c.lay(GOLD, ink(q.length() - 0.23, s));
            c.lay(INKY, ink(v - 0.20 - 0.05 * (u * 9.).sin(), s));
            for i in 0..3 {
                let y = 0.13 - i as f32 * 0.035;
                c.lay(
                    CREAM,
                    ink(
                        ((u - 0.5).abs() - 0.32 + 0.07 * i as f32).max((v - y).abs() - 0.010),
                        s,
                    ),
                );
            }
        }
        16 => {
            // An old chart.
            c.0 = vec3(0.86, 0.77, 0.59) * (1. + 0.18 * brush);
            let land = cloud(p + vec2(0.13, 0.), 4.) - 0.53;
            c.lay(vec3(0.70, 0.76, 0.66), 0.75 * ink(land, 0.004));
            c.lay(vec3(0.38, 0.26, 0.16), ink(land.abs() - 0.006, 0.004));
            for a in [p.x, p.y] {
                c.lay(
                    vec3(0.45, 0.33, 0.22),
                    0.35 * ink(0.5 - fold(a * 8.) - 0.012, 0.01),
                );
            }
            let q = vec2(u - 0.80, v - 0.20);
            c.lay(RUST, ink(petals(q, 4., 0.075, 0.72, 0.), s));
            c.dye(
                0.6,
                ink(
                    (0.5 - (u - 0.5).abs().max((v - 0.5).abs()) - 0.03).abs() - 0.006,
                    s,
                ),
            );
        }
        17 => {
            // Poppies in tall grass.
            c.0 = vec3(0.80, 0.88, 0.86).lerp(vec3(0.95, 0.88, 0.72), step(0.9, 0.3, v));
            for i in 0..46 {
                let h = |k: f32| hash(vec2(i as f32, k + 20.));
                let top = 0.22 + 0.50 * h(2.);
                let x = h(1.) + 0.07 * (v * 5. + h(3.) * 6.).sin() * v;
                let d = ((u - x).abs() - 0.0045 * (1.3 - v / top)).max(v - top);
                c.lay(MOSS * (0.6 + 0.8 * h(4.)), ink(d, s));
                if i % 3 == 0 {
                    let q = vec2(
                        u - h(1.) - 0.07 * (top * 5. + h(3.) * 6.).sin() * top,
                        (v - top) * 1.25,
                    );
                    let bloom = ink(petals(q, 4., 0.038 + 0.025 * h(5.), 0.16, h(6.) * 6.), s);
                    c.lay(vec3(0.86, 0.26, 0.17) * (1. - 5. * (-q.y).max(0.)), bloom);
                    if i % 6 == 0 {
                        c.dye(1.2, bloom);
                    }
                    c.lay(INKY, ink(q.length() - 0.011, s));
                }
            }
        }
        18 => {
            // One line, never lifted: a sleeping cat.
            c.lay(vec3(0.95, 0.92, 0.85), 1.);
            c.dye(
                1.,
                0.9 * ink(vec2((u - 0.52) * 0.8, v - 0.40).length() - 0.24, s),
            );
            let line = |d: f32| ink(d.abs() - 0.007, s);
            let back = vec2((u - 0.54) * 0.72, v - 0.36).length() - 0.20;
            let head = vec2(u - 0.27, v - 0.37).length() - 0.105;
            let ear = |x: f32| ((u - x).abs() * 1.6 + v - 0.55).max(0.44 - v);
            c.lay(INKY, line(back.min(head)));
            c.lay(INKY, ink(ear(0.225).min(ear(0.320)), s));
            let tail = vec2((u - 0.62) * 0.8, v - 0.25).length() - 0.13;
            c.lay(
                INKY,
                line(tail) * if v < 0.24 && u > 0.36 { 1. } else { 0. },
            );
            for x in [0.235, 0.305] {
                c.lay(
                    INKY,
                    line(vec2(u - x, v - 0.385).length() - 0.022) * if v < 0.383 { 1. } else { 0. },
                );
            }
        }
        19 => {
            // Family photograph: three figures at the beach, soft and warm.
            c.0 = vec3(0.98, 0.86, 0.70).lerp(vec3(0.62, 0.76, 0.84), step(0.35, 0.95, v));
            c.lay(vec3(0.45, 0.63, 0.68), ink(v - 0.40, s));
            c.lay(vec3(0.86, 0.75, 0.56), ink(v - 0.24, 0.01));
            for (x, h, tint) in [(0.34, 0.62, TEAL), (0.52, 0.40, GOLD), (0.68, 0.66, RUST)] {
                let q = vec2(u - x, v - 0.12);
                let k = h / 0.62;
                let torso = vec2(q.x * 1.9, (q.y - 0.24 * k) * 0.62).length() - 0.155 * k;
                c.lay(tint, ink(torso, s));
                c.lay(
                    vec3(0.84, 0.62, 0.48),
                    ink(vec2(q.x, q.y - 0.50 * k).length() - 0.062 * k.sqrt(), s),
                );
                c.lay(
                    vec3(0.27, 0.17, 0.12),
                    ink(
                        (vec2(q.x, q.y - 0.525 * k).length() - 0.066 * k.sqrt())
                            .max(0.52 * k - q.y),
                        s,
                    ),
                );
            }
            c.lay(
                Vec3::ONE,
                ink(0.5 - (u - 0.5).abs().max((v - 0.5).abs()) - 0.05, s),
            );
        }
        20 => {
            // What is on television: a kitchen show in warm light.
            c.0 = vec3(0.92, 0.72, 0.46).lerp(vec3(0.98, 0.88, 0.70), v);
            for i in 0..5 {
                let x = 0.12 + i as f32 * 0.19;
                c.lay(
                    [TEAL, CREAM, RUST, GOLD, MOSS][i],
                    ink((u - x).abs().max((v - 0.74).abs() * 0.7) - 0.055, s),
                );
            }
            c.lay(vec3(0.42, 0.27, 0.20), ink((v - 0.66).abs() - 0.008, s));
            let q = vec2(u - 0.5, v);
            c.lay(CREAM, ink(vec2(q.x * 0.9, q.y - 0.22).length() - 0.24, s));
            c.lay(
                vec3(0.72, 0.46, 0.33),
                ink(vec2(q.x * 1.15, q.y - 0.55).length() - 0.105, s),
            );
            c.lay(
                CREAM,
                ink((q.x.abs() - 0.10).max((q.y - 0.67).abs() - 0.05), 0.02),
            );
            c.lay(vec3(0.35, 0.24, 0.20), ink(v - 0.17, s));
            c.lay(
                vec3(0.75, 0.80, 0.82),
                ink((u - 0.77).abs().max((v - 0.23).abs()) - 0.075, s),
            );
        }
        _ => {
            // A desktop: a few windows over a calm ground.
            c.0 = vec3(0.16, 0.31, 0.45)
                .lerp(vec3(0.45, 0.63, 0.66), step(0., 1., u * 0.5 + v * 0.5));
            for (x, y, w, h, tint) in [
                (0.33, 0.56, 0.25, 0.28, vec3(0.93, 0.95, 0.95)),
                (0.72, 0.42, 0.20, 0.22, vec3(0.14, 0.17, 0.22)),
            ] {
                let d = ((u - x).abs() - w).max((v - y).abs() - h);
                c.lay(tint, ink(d, s));
                c.lay(TEAL, ink(d, s) * ink(y + h - 0.045 - v, s));
                let i = ((y + h - 0.08 - v) * 22.).floor();
                let long = w * 2. * (0.35 + 0.6 * hash(vec2(i, x)));
                if d < -0.03
                    && v < y + h - 0.08
                    && fold(v * 22. + 0.1) < 0.22
                    && u - x + w - 0.03 < long
                {
                    c.lay(
                        [GOLD, TEAL, RUST, MOSS][(hash(vec2(i, 9.)) * 3.99) as usize],
                        0.75,
                    );
                }
            }
            c.lay(INKY, 0.6 * ink(v - 0.045, s));
        }
    }
    c.0.extend(c.1)
}
trait Swizzle {
    fn yx(self) -> Vec2;
}
impl Swizzle for Vec2 {
    fn yx(self) -> Vec2 {
        vec2(self.y, self.x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cloth_repeats_without_a_seam() {
        for n in 0..CLOTHS {
            let mut jump = 0f32;
            let mut usual = 0f32;
            // A pattern may turn right at the edge, as at any other place.
            let mut most = 0f32;
            for j in 0..CLOTH - 1 {
                let row = |x: usize| {
                    let t = |i: usize| CLOTH_SHEETS[(n * CLOTH + i) * CLOTH + x][0] as f32;
                    (0..CLOTH)
                        .map(|i| {
                            (t(i) - CLOTH_SHEETS[(n * CLOTH + i) * CLOTH + x + 1][0] as f32).abs()
                        })
                        .sum::<f32>()
                };
                most = most.max(row(j));
            }
            for i in 0..CLOTH {
                let at = |x: usize, y: usize| CLOTH_SHEETS[(n * CLOTH + y) * CLOTH + x][0] as f32;
                jump += (at(0, i) - at(CLOTH - 1, i)).abs() + (at(i, 0) - at(i, CLOTH - 1)).abs();
                let m = 31 + 7 * (i % 27);
                usual += (at(m + 1, i) - at(m, i)).abs() + (at(i, m + 1) - at(i, m)).abs();
            }
            assert!(
                jump <= (usual * 3. + 2600.).max(most * 2.2),
                "cloth {n}: {jump} against {usual}"
            );
        }
    }
}
