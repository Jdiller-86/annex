//! Small periodic material atlas, entirely generated at startup. Cracked
//! asphalt, cast concrete, scattered blades of grass and original sign strokes
//! occupy separate channels. The alpha channel contains 40 wordmarks.
mod windows;
use crate::land::{hash, random};
use glam::{Vec2, vec2};
pub const WIDTH: usize = 1024;
pub const LAYERS: u32 = 1 + windows::LAYERS.len() as u32;

const LABELS: [&str; 40] = [
    "MARKET",
    "BAKERY",
    "STUDIO",
    "HOTEL",
    "GALLERY",
    "CAFE",
    "ARCADE",
    "FLOWERS",
    "BOOKS",
    "CINEMA",
    "DINER",
    "OPTIC",
    "NOODLES",
    "BISTRO",
    "BANK",
    "PHARMACY",
    "SCHOOL",
    "CLINIC",
    "FIRE",
    "POLICE",
    "BUS",
    "M",
    "MILL",
    "DEPOT",
    "YARD",
    "FOUNDRY",
    "POWER",
    "RECYCLE",
    "DOCKS",
    "PARK",
    "PLAZA",
    "OFFICE",
    "HOSPITAL",
    "COLLEGE",
    "LIBRARY",
    "STADIUM",
    "TOWER",
    "GARDENS",
    "TOWN HALL",
    "MUSEUM",
];

pub(crate) fn wordmark(name: &str) -> usize {
    LABELS
        .iter()
        .position(|&s| s == name)
        .expect("missing sign")
}

// Preserve the 512 by 64 retail cells. Civic signs use the lower half
// of the same channel, with three narrower panels per row.
fn sign_columns(index: usize) -> (usize, usize) {
    if index < 16 {
        (2, index)
    } else {
        (3, index - 16 + 8 * 3)
    }
}

// A compact original single-stroke alphabet on a 4 by 6 drafting grid.
fn strokes(c: char) -> &'static str {
    match c {
        'A' => "06 20 46/14 34",
        'B' => "06 00 30 41 42 33 03/33 44 45 36 06",
        'C' => "41 30 10 01 05 16 36 45",
        'D' => "00 20 41 45 26 06 00",
        'E' => "40 00 06 46/03 33",
        'F' => "06 00 40/03 33",
        'G' => "41 30 10 01 05 16 36 45 43 23",
        'H' => "00 06/03 43/40 46",
        'I' => "10 30/20 26/16 36",
        'J' => "10 40 45 36 16 05",
        'K' => "00 06/40 04/22 46",
        'L' => "00 06 46",
        'M' => "06 00 23 40 46",
        'N' => "06 00 46 40",
        'O' => "01 10 30 41 45 36 16 05 01",
        'P' => "06 00 30 41 42 33 03",
        'Q' => "01 10 30 41 45 36 16 05 01/24 46",
        'R' => "06 00 30 41 42 33 03/23 46",
        'S' => "41 30 10 01 02 13 33 44 45 36 16 05",
        'T' => "00 40/20 26",
        'U' => "00 05 16 36 45 40",
        'V' => "00 26 40",
        'W' => "00 16 23 36 40",
        'X' => "00 46/40 06",
        'Y' => "00 23 40/23 26",
        'Z' => "00 40 06 46",
        _ => unreachable!(),
    }
}
fn label(atlas: &mut [[u8; 4]], idx: usize, name: &str) {
    let (columns, cell) = sign_columns(idx);
    let center = vec2(
        (cell % columns) as f32 * 512. + 256.,
        (cell / columns) as f32 * 64. + 32.,
    );
    let raster = vec2(2. / columns as f32, 1.);
    let unit = vec2(7.1, 6.9);
    let weight = if idx.is_multiple_of(3) { 3.4 } else { 2.8 };
    for (j, ch) in name.chars().enumerate() {
        if ch == ' ' {
            continue;
        }
        let base = center + unit * vec2((j as f32 + 0.5 - name.len() as f32 / 2.) * 6.6 - 2., -3.);
        for pen in strokes(ch).split('/') {
            let mut points = pen.split_whitespace().map(|pair| {
                let d = pair.as_bytes();
                base + unit * vec2((d[0] - b'0') as f32, (d[1] - b'0') as f32)
            });
            let mut a = points.next().unwrap();
            for b in points {
                let low = ((a.min(b) - 5.) * raster).as_uvec2();
                let high = ((a.max(b) + 5.) * raster).as_uvec2();
                for y in low.y..=high.y {
                    for x in low.x..=high.x {
                        let dist = crate::road::distance(
                            vec2(x as f32 + 0.5, y as f32 + 0.5) / raster,
                            a,
                            b,
                        );
                        let alpha = ((weight + 0.65 - dist) * 255.).clamp(0., 255.) as u8;
                        let ink = &mut atlas[x as usize + y as usize * WIDTH][3];
                        *ink = (*ink).max(alpha);
                    }
                }
                a = b;
            }
        }
    }
}

fn pavement(x: usize, y: usize) -> [u8; 4] {
    let i = (y * WIDTH + x) as u32;
    let grit = random(9281 ^ i);
    let p = vec2(x as f32, y as f32);
    let f = std::f32::consts::TAU / WIDTH as f32;
    let q = p
        + vec2(
            (p.y * 23. * f).sin() + (p.x * 43. * f).sin(),
            (p.x * 24. * f).sin() + (p.y * 38. * f).sin(),
        ) * 1.7
        + Vec2::splat(grit);
    let cell = 128.;
    let base = (q / cell).floor().as_ivec2();
    let (mut a, mut b, mut salt) = (1e9f32, 1e9f32, 0);
    for j in -1..=1 {
        for k in -1..=1 {
            let x = base.x + k;
            let y = base.y + j;
            let id = hash(((x & 7) + 8 * (y & 7)) as u32);
            let point = vec2(
                x as f32 + 0.09 + 0.82 * random(id),
                y as f32 + 0.09 + 0.82 * random(id ^ 478),
            ) * cell;
            let dist = point.distance_squared(q);
            if dist < a {
                b = a;
                a = dist;
                salt = id;
            } else {
                b = b.min(dist);
            }
        }
    }
    let border = b.sqrt() - a.sqrt();
    let fault = (1. - (border / (2.8 + grit * 2.9)).min(1.)).powi(2);
    // Most panels are sound. A few show a hairline fault on one side.
    let spall = if random(salt ^ 355) > 0.86 {
        0.34
    } else {
        0.05
    };
    let asphalt = 0.49 + 0.31 * grit + 0.073 * random(salt ^ 875) - fault * spall;
    let concrete = 0.74 + 0.146 * grit - 0.049 * random(salt ^ 531) - fault * spall * 0.5;
    let leaf = 0.43 + 0.18 * random(i ^ 513);
    [asphalt, concrete, leaf, 0.].map(|v| (v * 255.) as u8)
}

pub fn atlas() -> Vec<[u8; 4]> {
    let mut data = vec![[0; 4]; WIDTH * WIDTH];
    std::thread::scope(|s| {
        for (j, rows) in data.chunks_mut(WIDTH * 128).enumerate() {
            s.spawn(move || {
                for (i, pixel) in rows.iter_mut().enumerate() {
                    *pixel = pavement(i % WIDTH, j * 128 + i / WIDTH);
                }
            });
        }
    });
    for i in 0..63000 {
        let salt = hash(i);
        let pos = vec2(random(salt), random(salt ^ 50)) * WIDTH as f32;
        let v = Vec2::from_angle(random(salt ^ 68) * std::f32::consts::TAU);
        let n = 3 + (random(salt ^ 48) * 12.) as usize;
        for j in 0..n {
            let p = (pos + v * j as f32).as_ivec2();
            let index = (p.x as usize & (WIDTH - 1)) + (p.y as usize & (WIDTH - 1)) * WIDTH;
            data[index][2] = (56. + random(salt ^ 429) * 133. + j as f32 * 3.) as u8;
        }
    }
    for (i, name) in LABELS.into_iter().enumerate() {
        label(&mut data, i, name);
    }
    mips(&mut data, 0);
    // Displays, entrance halls and rooms share a filter and 128 px bays. Each
    // layer has its own mip chain in the order expected by the uploader.
    for layer in windows::LAYERS {
        let start = data.len();
        data.resize(start + WIDTH * WIDTH, [0; 4]);
        windows::paint(&mut data[start..], layer);
        mips(&mut data, start);
    }
    data
}

fn mips(data: &mut Vec<[u8; 4]>, mut offset: usize) {
    for level in 0..10 {
        let w = WIDTH >> level;
        for y in 0..w / 2 {
            for x in 0..w / 2 {
                let i = offset + (x + w * y) * 2;
                let pixel = std::array::from_fn(|c| {
                    ((data[i][c] as u32
                        + data[i + 1][c] as u32
                        + data[i + w][c] as u32
                        + data[i + w + 1][c] as u32
                        + 2)
                        / 4) as u8
                });
                data.push(pixel);
            }
        }
        offset += w * w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sign_ink_stays_inside_the_atlas_cells() {
        let mut data = vec![[0; 4]; WIDTH * WIDTH];
        for (i, name) in LABELS.into_iter().enumerate() {
            label(&mut data, i, name);
        }
        let mut ink = [0; LABELS.len()];
        for (i, px) in data.iter().enumerate() {
            if px[3] == 0 {
                continue;
            }
            let x = i % WIDTH;
            let y = i / WIDTH;
            let (columns, first) = if y < 512 {
                (2, y / 64 * 2)
            } else {
                (3, 16 + (y - 512) / 64 * 3)
            };
            let u = x * columns;
            assert!((3..61).contains(&(y % 64)) && (14..1010).contains(&(u % WIDTH)));
            ink[first + u / WIDTH] += 1;
        }
        assert!(ink.iter().all(|v| *v > 500));
    }
}
