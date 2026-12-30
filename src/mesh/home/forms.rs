//! The shapes a box or a lathe cannot make: arches, curved backs, cushions,
//! curtains and leaves. Each fills the unit cube and is scaled to its part.
use super::*;
use glam::vec2;
use std::f32::consts::FRAC_PI_2;

/// A flat outline with a little thickness and an eased edge.
pub(super) fn slab(out: &mut Vec<Triangle>, outline: &[Vec2]) {
    let n = outline.len();
    let mid = outline.iter().sum::<Vec2>() / n as f32;
    let layers = [(-0.5, 0.965), (-0.38, 1.), (0.38, 1.), (0.5, 0.965)];
    let at = |i: usize, (z, k): (f32, f32)| ((outline[i % n] - mid) * k + mid).extend(z);
    let side = |i: usize| {
        let (a, b, c) = (
            outline[(i + n - 1) % n],
            outline[i % n],
            outline[(i + 1) % n],
        );
        let turn = |d: Vec2| vec2(d.y, -d.x).normalize_or_zero();
        let (u, v) = (turn(b - a), turn(c - b));
        let m = if u.dot(v) > 0.5 {
            [(u + v).normalize(); 2]
        } else {
            [u, v]
        };
        let out = |m: Vec2| if m.dot(b - mid) < 0. { -m } else { m };
        m.map(|m| out(m).extend(0.))
    };
    for i in 0..n {
        let (m, k) = (side(i)[1], side(i + 1)[0]);
        for (j, pair) in layers.windows(2).enumerate() {
            let tip = Vec3::Z * [-0.7, 0., 0.7][j];
            let (m, k) = ((m + tip).normalize(), (k + tip).normalize());
            quad(
                out,
                [
                    at(i, pair[0]),
                    at(i + 1, pair[0]),
                    at(i + 1, pair[1]),
                    at(i, pair[1]),
                ],
                [m, k, k, m],
            );
        }
        for (layer, face) in [(layers[0], -Vec3::Z), (layers[3], Vec3::Z)] {
            let points = [mid.extend(layer.0), at(i, layer), at(i + 1, layer)];
            triangle(out, points, [face; 3]);
        }
    }
}

/// A smooth sheet from a grid of points. `both` closes it from behind.
fn sheet(
    out: &mut Vec<Triangle>,
    cols: usize,
    rows: usize,
    both: bool,
    f: impl Fn(f32, f32) -> Vec3,
) {
    let at = |i: usize, j: usize| f(i as f32 / cols as f32, j as f32 / rows as f32);
    let normal = |i: usize, j: usize| {
        let (u, v) = (i as f32 / cols as f32, j as f32 / rows as f32);
        let e = 0.004;
        let a = f((u + e).min(1.), v) - f((u - e).max(0.), v);
        let b = f(u, (v + e).min(1.)) - f(u, (v - e).max(0.));
        a.cross(b).normalize_or(Vec3::Y)
    };
    for j in 0..rows {
        for i in 0..cols {
            let ids = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let p = ids.map(|(i, j)| at(i, j));
            let n = ids.map(|(i, j)| normal(i, j));
            quad(out, p, n);
            if both {
                quad(out, p, n.map(|n| -n));
            }
        }
    }
}

/// Carry a closed section along a path. Doubled points keep an edge sharp.
fn sweep(
    out: &mut Vec<Triangle>,
    stations: usize,
    section: &[Vec2],
    place: impl Fn(f32, Vec2) -> Vec3,
) {
    let m = section.len();
    let at = |i: usize, j: usize| place(i as f32 / stations as f32, section[j % m]);
    let mid = section.iter().sum::<Vec2>() / m as f32;
    let normal = |i: usize, j: usize| {
        let t = i as f32 / stations as f32;
        let along =
            place((t + 0.01).min(1.), section[j % m]) - place((t - 0.01).max(0.), section[j % m]);
        let around = at(i, j + 1) - at(i, j + m - 1);
        let n = along.cross(around).normalize_or(Vec3::Y);
        if n.dot(at(i, j) - place(t, mid)) < 0. {
            -n
        } else {
            n
        }
    };
    for i in 0..stations {
        for j in 0..m {
            let ids = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            quad(
                out,
                ids.map(|(i, j)| at(i, j)),
                ids.map(|(i, j)| normal(i, j)),
            );
        }
    }
    for (i, inner) in [(0, 0.02), (stations, 0.98)] {
        let c = place(i as f32 / stations as f32, mid);
        let face = (c - place(inner, mid)).normalize_or(Vec3::Y);
        for j in 0..m {
            triangle(out, [c, at(i, j), at(i, j + 1)], [face; 3]);
        }
    }
}

fn circle(n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| Vec2::from_angle(TAU * i as f32 / n as f32))
        .collect()
}

/// A profile turned with ribs, for columns and pleated shades.
fn ribbed(out: &mut Vec<Triangle>, rows: &[(f32, f32)], ribs: usize, depth: f32) {
    let sides = ribs * 4;
    let at = |i: usize, j: usize| {
        let a = TAU * i as f32 / sides as f32;
        let r = rows[j].1 * (1. - depth * [0., 0.5, 1., 0.5][i % 4]);
        vec3(r * a.sin(), rows[j].0, r * a.cos())
    };
    for j in 1..rows.len() {
        for i in 0..sides {
            let q = [at(i, j - 1), at(i + 1, j - 1), at(i + 1, j), at(i, j)];
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
            let away = vec3(q[0].x, 0., q[0].z);
            quad(out, q, [if n.dot(away) < 0. { -n } else { n }; 4]);
        }
    }
    for (j, up) in [(0, -Vec3::Y), (rows.len() - 1, Vec3::Y)] {
        for i in 0..sides {
            triangle(out, [Vec3::Y * rows[j].0, at(i, j), at(i + 1, j)], [up; 3]);
        }
    }
}

fn chance(i: usize, salt: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    x = (x ^ x >> 15).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ x >> 12).wrapping_mul(0x297a_2d39);
    (x ^ x >> 15) as f32 / u32::MAX as f32
}

/// One pointed leaf folded along its rib, seen from both sides.
fn leaf(out: &mut Vec<Triangle>, base: Vec3, along: Vec3, across: Vec3, up: Vec3, round: f32) {
    let (l, r) = (
        base + along * 0.45 - across * 0.5 + up * 0.10,
        base + along * 0.45 + across * 0.5 + up * 0.10,
    );
    let tip = base + along - up * 0.05;
    for (side, sign) in [(l, -1.), (r, 1.)] {
        let n = (up - across.normalize_or_zero() * sign * 0.3).normalize_or(Vec3::Y);
        for (n, flip) in [(n, 1f32), (-n, -1.)] {
            let soft =
                |p: Vec3| (n + p.normalize_or_zero() * round * flip.max(0.2)).normalize_or(n);
            let normals = [soft(base), soft(side), soft(tip)];
            let mut points = [base, side, tip];
            let cross = (points[1] - points[0]).cross(points[2] - points[0]);
            if cross.dot(n) < 0. {
                points.swap(1, 2);
            }
            out.push(Triangle {
                points,
                normals: normals.map(|v| if v.dot(n) < 0.05 { n } else { v }),
            });
        }
    }
}

pub(super) fn arch(steps: usize, spring: f32) -> Vec<Vec2> {
    let mut p = vec![vec2(-0.5, -0.5), vec2(0.5, -0.5)];
    p.extend((0..=steps).map(|i| {
        let t = PI * i as f32 / steps as f32;
        vec2(0.5 * t.cos(), spring + (0.5 - spring) * t.sin())
    }));
    p
}

pub(super) fn form(s: Solid, out: &mut Vec<Triangle>) {
    let lathe = |out: &mut Vec<Triangle>, rows: &[(f32, f32)], sides: usize| {
        let rings: Vec<Ring> = rows.iter().map(|&(y, r)| (y, r, r, 0.)).collect();
        profile(out, &rings, sides);
    };
    match s {
        Solid::Dome => {
            let mut rows = vec![(-0.5, 0.), (-0.5, 0.5)];
            rows.extend((0..=10).map(|i| {
                let t = FRAC_PI_2 * i as f32 / 10.;
                (-0.499 + 0.999 * t.sin(), 0.5 * t.cos())
            }));
            lathe(out, &rows, 28);
        }
        Solid::Cone => lathe(
            out,
            &[
                (-0.5, 0.),
                (-0.5, 0.5),
                (-0.499, 0.5),
                (0.499, 0.03),
                (0.5, 0.),
            ],
            24,
        ),
        Solid::Gourd => lathe(
            out,
            &[
                (-0.5, 0.),
                (-0.5, 0.27),
                (-0.47, 0.30),
                (-0.40, 0.40),
                (-0.27, 0.485),
                (-0.14, 0.5),
                (0., 0.44),
                (0.12, 0.31),
                (0.21, 0.225),
                (0.28, 0.23),
                (0.35, 0.265),
                (0.41, 0.24),
                (0.46, 0.15),
                (0.499, 0.10),
                (0.5, 0.),
            ],
            28,
        ),
        Solid::Urn => lathe(
            out,
            &[
                (-0.5, 0.),
                (-0.5, 0.26),
                (-0.47, 0.27),
                (-0.44, 0.20),
                (-0.40, 0.16),
                (-0.33, 0.24),
                (-0.18, 0.38),
                (0., 0.475),
                (0.13, 0.5),
                (0.24, 0.455),
                (0.32, 0.33),
                (0.38, 0.235),
                (0.44, 0.235),
                (0.49, 0.32),
                (0.5, 0.32),
                (0.5, 0.),
            ],
            28,
        ),
        Solid::Basin => lathe(
            out,
            &[
                (-0.5, 0.),
                (-0.5, 0.30),
                (-0.47, 0.35),
                (-0.33, 0.41),
                (0., 0.462),
                (0.40, 0.488),
                (0.47, 0.5),
                (0.5, 0.485),
                (0.49, 0.455),
                (0.40, 0.44),
                (0., 0.41),
                (-0.27, 0.35),
                (-0.36, 0.26),
                (-0.39, 0.),
            ],
            32,
        ),
        Solid::Bobbin => {
            let mut rows = vec![(-0.5, 0.), (-0.5, 0.3)];
            for i in 0..=48 {
                let t = i as f32 / 48.;
                let bead = (t * 7. * PI).sin().abs().sqrt();
                rows.push((-0.499 + 0.998 * t, 0.24 + 0.26 * bead));
            }
            rows.push((0.5, 0.));
            lathe(out, &rows, 14);
        }
        Solid::Fluted => ribbed(out, &[(-0.5, 0.5), (0.5, 0.5)], 16, 0.09),
        Solid::Pleated => ribbed(out, &[(-0.5, 0.5), (0.5, 0.31)], 28, 0.055),
        Solid::Donut => {
            // Thick enough to sit on.
            let at = |i: usize, j: usize| {
                let (u, v) = (TAU * i as f32 / 28., TAU * j as f32 / 12.);
                let way = vec3(u.cos(), 0., u.sin());
                (
                    way * (0.34 + 0.16 * v.cos()) + Vec3::Y * 0.5 * v.sin(),
                    (way * v.cos() + Vec3::Y * 0.32 * v.sin()).normalize(),
                )
            };
            for i in 0..28 {
                for j in 0..12 {
                    let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                    quad(out, q.map(|p| p.0), q.map(|p| p.1));
                }
            }
        }
        Solid::Barrel => {
            // The wrapped back of a tub chair, open towards +Z.
            let mut edge = vec![vec2(1., -0.5), vec2(0.70, -0.5)];
            edge.extend((0..=8).map(|i| {
                let t = PI * i as f32 / 8.;
                vec2(0.85 - 0.15 * t.cos(), 0.38 + 0.12 * t.sin())
            }));
            sweep(out, 28, &edge, |t, p| {
                let a = PI * t;
                vec3(-0.5 * p.x * a.cos(), p.y, 0.5 - p.x * a.sin())
            });
        }
        Solid::Bow => sweep(out, 24, &circle(8), |t, p| {
            // A hoop on its two feet.
            let a = PI * t;
            let r = 0.94 + 0.06 * p.x;
            vec3(-0.5 * r * a.cos(), -0.5 + r * a.sin(), 0.5 * p.y)
        }),
        Solid::Guitar | Solid::Violin => {
            // The centreline runs from the end pin to the heel. A continuous
            // rim avoids overlapping faces at the waist. The violin has a
            // narrow C bout and corners swept back toward the bridge.
            let guitar = [
                [[0.342, -0.50], [0.50, -0.386], [0.50, -0.205]],
                [[0.50, -0.074], [0.329, -0.024], [0.329, 0.088]],
                [[0.329, 0.16], [0.401, 0.221], [0.401, 0.293]],
                [[0.401, 0.435], [0.205, 0.50], [0., 0.50]],
            ];
            let violin = [
                [[0.338, -0.50], [0.50, -0.413], [0.50, -0.279]],
                [[0.50, -0.225], [0.413, -0.162], [0.431, -0.094]],
                [[0.285, -0.109], [0.259, 0.139], [0.407, 0.143]],
                [[0.353, 0.186], [0.413, 0.258], [0.413, 0.307]],
                [[0.413, 0.437], [0.204, 0.50], [0., 0.50]],
            ];
            let curves = if s == Solid::Violin {
                &violin[..]
            } else {
                &guitar[..]
            };
            let mut edge = vec![vec2(0., -0.5)];
            for &[p, q, end] in curves {
                let start = *edge.last().unwrap();
                for j in 1..=10 {
                    let t = j as f32 / 10.;
                    let u = 1. - t;
                    edge.push(
                        start * u * u * u
                            + Vec2::from(p) * 3. * u * u * t
                            + Vec2::from(q) * 3. * u * t * t
                            + Vec2::from(end) * t * t * t,
                    );
                }
            }
            for j in (1..edge.len() - 1).rev() {
                edge.push(edge[j] * vec2(-1., 1.));
            }
            slab(out, &edge);
        }
        Solid::Arch => slab(out, &arch(20, 0.12)),
        Solid::Wedge => slab(out, &[vec2(-0.5, -0.5), vec2(0.5, -0.5), vec2(0., 0.5)]),
        Solid::Cover => {
            // Run the cloth lengthwise from the shoulders. It bridges the
            // knees, rises over the feet and falls back to the bed at the
            // sides. The quilt's turned edge is rolled over at the chest.
            let surface = |u: f32, v: f32| {
                let x = 1. - 2. * u;
                let bell = |t: f32| (-t * t).exp();
                let belly =
                    0.748 + 0.092 * bell((v - 0.075) / 0.148) - 0.055 * bell((v - 0.69) / 0.14);
                let feet = 0.22 * bell((v - 0.927) / 0.099);
                let fold = 0.071 * bell((v - 0.048) / 0.037) - 0.054 * bell((v - 0.116) / 0.036);
                let slope = (1. - x.powi(4)).max(0.);
                let foot = (1. - v.powi(52)).max(0.);
                let fall = (foot * slope).powf(0.53);
                let hem = 0.028 * (x * 6. + 0.8).sin() + 0.009 * (x * 14.).sin();
                let z = v - 0.5 + (0.032 + hem * 0.7) * (1. - v).powi(7);
                let gathers = (0.016 * (x * 17. + 7. * v).sin()
                    + 0.019 * (x * 8. - 13. * v + 3. * x * x).sin())
                    * (0.5 + x.abs());
                let y = ((belly + feet + fold + gathers) * fall).clamp(0., 1.);
                vec3(x * 0.5, y - 0.5, z)
            };
            sheet(out, 26, 48, false, surface);
            sheet(out, 26, 4, false, |u, v| {
                let top = surface(u, 0.);
                let mut edge = top;
                edge.y = -0.5 + (top.y + 0.5) * v;
                edge.z -= 0.005 * (v * PI).sin();
                edge
            });
        }
        Solid::Pillow => {
            // Corners pinched to points and the middle filled with down.
            for side in [-1., 1.] {
                sheet(out, 12, 12, false, |u, v| {
                    let (x, y) = (2. * u - 1., 2. * v - 1.);
                    let full = ((1. - x.powi(4)) * (1. - y.powi(4))).max(0.).powf(0.62);
                    let dish = 0.09;
                    let p = vec2(
                        x * (1. - dish * (1. - y * y) * x * x),
                        y * (1. - dish * (1. - x * x) * y * y),
                    );
                    // Mirrored in x so that both faces look outwards.
                    vec3(p.x * 0.5 * side, p.y * 0.5, 0.5 * full * side)
                });
            }
        }
        Solid::Shell => {
            // A moulded seat which runs up into the back.
            let ride = |v: f32| {
                let t = (v / 0.52).min(1.);
                if v < 0.52 {
                    vec2(
                        0.5 - 0.80 * t,
                        -0.40 - 0.045 * (t * PI).sin() - 0.035 * (1. - t).powi(3),
                    )
                } else {
                    let t = (v - 0.52) / 0.48;
                    vec2(
                        -0.30 - 0.20 * (1. - (1. - t).powi(2)),
                        -0.40 + 0.90 * t.powf(1.35),
                    )
                }
            };
            for (lift, sign) in [(0.022, 1.), (0., -1.)] {
                sheet(out, 14, 22, false, |u, v| {
                    let x = (2. * u - 1.) * sign;
                    let at = ride(v);
                    let ahead = ride((v + 0.01).min(1.)) - ride((v - 0.01).max(0.));
                    let n = vec2(ahead.y, -ahead.x).normalize_or(Vec2::Y);
                    let taper = 1. - 0.10 * smooth(0.75, 1., v) - 0.07 * smooth(0.12, 0., v);
                    let wing = 0.13 * x.abs().powf(2.6) * smooth(0., 0.25, v);
                    let p = at + n * (wing + lift);
                    let corner = 0.05 * x.abs().powi(4) * smooth(0.85, 1., v);
                    vec3(x * 0.5 * taper, p.y - corner, p.x)
                        .clamp(Vec3::splat(-0.5), Vec3::splat(0.5))
                });
            }
        }
        Solid::Drape => {
            // Gathers which hang closer at the heading.
            sheet(out, 72, 5, true, |u, v| {
                let deep = 0.5 - 0.16 * v;
                let wave = (u * TAU * 6. + 0.7 * (u * 9.).sin()).sin();
                vec3(
                    u - 0.5,
                    v - 0.5,
                    deep * wave * (0.8 + 0.2 * (u * 17.).cos()),
                )
            });
        }
        Solid::Tuft => {
            // Leaves thrown over a ball, thinner inside.
            for i in 0..120 {
                let y = 1. - 2. * (i as f32 + 0.5) / 120.;
                let a = i as f32 * 2.399_963;
                let ring = (1. - y * y).sqrt();
                let way = vec3(ring * a.cos(), y, ring * a.sin());
                let r = 0.17 + 0.20 * chance(i, 1).sqrt();
                let base = way * r;
                let lean = (way
                    + 0.8 * vec3(chance(i, 2) - 0.5, chance(i, 3) - 0.6, chance(i, 4) - 0.5))
                .normalize_or(Vec3::Y);
                let up = (Vec3::Y * 0.8 + way * 0.7).normalize_or(Vec3::X);
                let across = lean.cross(up).normalize_or(Vec3::X);
                let up = across.cross(lean);
                let size = 0.16 + 0.08 * chance(i, 5);
                let long = lean * size.min((0.5 - base.length()).max(0.05) * 1.3);
                leaf(out, base, long, across * size * 0.62, up, 0.9);
            }
        }
        Solid::Frond => {
            // The arching feather of a palm. It grows from its foot to +Z.
            let rib = |t: f32| {
                vec3(
                    0.,
                    -0.42 + 0.86 * (t * 2.1).sin() - 0.10 * t,
                    -0.5 + 0.98 * t,
                )
            };
            for i in 0..19 {
                let t = 0.16 + 0.82 * i as f32 / 18.;
                let p = rib(t);
                let run = (rib(t + 0.02) - rib(t - 0.02)).normalize();
                let long = 0.5 * (PI * (0.12 + 0.86 * t)).sin().max(0.12).powf(0.7);
                for side in [-1., 1.] {
                    let along =
                        (Vec3::X * side * 0.86 + run * 0.5 - Vec3::Y * 0.24).normalize() * long;
                    let along = along * (0.5 / along.x.abs().max(0.001)).min(1.);
                    let up = along.cross(run).normalize_or(Vec3::Y);
                    let up = if up.y < 0. { -up } else { up };
                    leaf(out, p, along, run * 0.055, up, 0.);
                }
            }
            sweep(out, 14, &circle(5), |t, p| {
                rib(t * 0.98 + 0.005) + vec3(p.x, p.y, 0.) * 0.013 * (1.2 - t)
            });
        }
        Solid::Broad => sheet(out, 8, 12, true, |u, v| {
            // A single wide leaf with a sunk rib, growing to +Z.
            let x = 2. * u - 1.;
            let wide = (PI * v.powf(0.72)).sin().max(0.).powf(0.75);
            let y = 0.38 * (v * 2.6).sin() - 0.1 + 0.13 * x.abs() * wide - 0.08 * x * x;
            vec3(0.5 * x * wide, y.clamp(-0.5, 0.5), v - 0.5)
        }),
        Solid::Blades => {
            for i in 0..13 {
                let a = i as f32 * 2.4;
                let lean = 0.08 + 0.34 * chance(i, 7);
                let tall = 0.62 + 0.38 * chance(i, 8);
                let way = vec3(a.cos(), 0., a.sin());
                let side = vec3(-a.sin(), 0., a.cos());
                sheet(out, 2, 6, true, |u, v| {
                    let wide = 0.052 * (1. - v.powi(3)) + 0.002;
                    let mid = way * (0.07 + lean * v * v) + Vec3::Y * (tall * v - 0.5);
                    mid + side * (2. * u - 1.) * wide - way * 0.014 * (2. * u - 1.).abs()
                });
            }
        }
        Solid::Bloom => {
            for i in 0..15 {
                let ring = i % 3;
                let a = i as f32 * 2.4 + ring as f32;
                let (open, long) = [(0.30, 0.40), (0.62, 0.48), (0.95, 0.52)][ring];
                let way = vec3(a.cos(), 0., a.sin());
                let side = vec3(-a.sin(), 0., a.cos());
                sheet(out, 4, 5, true, |u, v| {
                    let x = 2. * u - 1.;
                    let wide = 0.19 * (PI * (0.14 + 0.72 * v)).sin();
                    let tip = v * long;
                    let curl = open * (0.6 + 0.5 * v);
                    way * (tip * curl.sin() - 0.05 * x * x)
                        + side * x * wide
                        + Vec3::Y * (-0.44 + 1.8 * tip * curl.cos())
                });
            }
        }
        _ => unreachable!("built from plainer parts"),
    }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
