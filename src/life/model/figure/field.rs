//! Smooth volumes and the surface through them. Every shape is a signed
//! distance in metres, negative inside. Blends round off where two shapes
//! meet, so a shoulder flows into an arm and a cheek into a jaw.
use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Join two shapes with a fillet about `k` wide.
pub fn join(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}
/// Keep only what lies in both shapes, with a rounded edge.
pub fn both(a: f32, b: f32, k: f32) -> f32 {
    -join(-a, -b, k)
}
/// Remove `cut` from `a`, with a rounded edge.
pub fn carve(a: f32, cut: f32, k: f32) -> f32 {
    -join(-a, cut, k)
}
pub fn ball(p: Vec3, at: Vec3, r: f32) -> f32 {
    p.distance(at) - r
}
pub fn egg(p: Vec3, at: Vec3, r: Vec3) -> f32 {
    let q = p - at;
    let a = (q / r).length();
    let b = (q / (r * r)).length();
    if b < 1e-6 {
        -r.min_element()
    } else {
        a * (a - 1.) / b
    }
}
/// A tapered limb between two joints.
pub fn cone(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let t = (pa.dot(ba) / ba.length_squared().max(1e-9)).clamp(0., 1.);
    (pa - ba * t).length() - (ra + (rb - ra) * t)
}
/// The same limb, wider or narrower along one axis of the body.
pub fn oval(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32, squash: Vec3) -> f32 {
    cone(p / squash, a / squash, b / squash, ra, rb) * squash.min_element()
}
pub fn slab(p: Vec3, at: Vec3, half: Vec3, r: f32) -> f32 {
    let q = (p - at).abs() - half + r;
    q.max(Vec3::ZERO).length() + q.max_element().min(0.) - r
}
pub fn hoop(p: Vec3, at: Vec3, radii: Vec2, r: f32) -> f32 {
    let q = p - at;
    let flat = vec2(q.x, q.z);
    let ring = ((flat / radii).length() - 1.) * radii.min_element();
    vec2(ring, q.y).length() - r
}

pub type Field<'a> = dyn Fn(Vec3) -> f32 + Sync + 'a;

pub struct Surface {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
}

/// Trace the zero surface with one vertex in every crossed cell, then slide
/// each vertex onto the exact shape. Empty blocks are skipped as a whole.
pub fn trace(field: &Field<'_>, lo: Vec3, hi: Vec3, cell: f32) -> Surface {
    const B: usize = 6;
    let blocks = ((hi - lo) / (cell * B as f32))
        .ceil()
        .as_uvec3()
        .max(glam::UVec3::ONE);
    let [bx, by, bz] = blocks.to_array().map(|v| v as usize);
    let n = [bx * B + 1, by * B + 1, bz * B + 1];
    let at = |x: usize, y: usize, z: usize| lo + vec3(x as f32, y as f32, z as f32) * cell;
    let reach = cell * B as f32 * 0.5 * 3f32.sqrt() * 1.55 + cell * 2.;
    // One slab of blocks per task. A slab owns its samples, except for the
    // last layer, which belongs to the one above.
    let slabs: Vec<Vec<f32>> = (0..by)
        .into_par_iter()
        .map(|j| {
            let rows = B + usize::from(j + 1 == by);
            let mut out = vec![1f32; n[0] * n[2] * rows];
            for k in 0..bz {
                for i in 0..bx {
                    let mid = lo + (vec3(i as f32, j as f32, k as f32) + 0.5) * (B as f32 * cell);
                    let d = field(mid);
                    let far = d.abs() > reach;
                    let last = |v: usize, count: usize| B + usize::from(v + 1 == count);
                    for y in 0..rows {
                        for z in 0..last(k, bz) {
                            for x in 0..last(i, bx) {
                                let (gx, gz) = (i * B + x, k * B + z);
                                out[(y * n[2] + gz) * n[0] + gx] =
                                    if far { d } else { field(at(gx, j * B + y, gz)) };
                            }
                        }
                    }
                }
            }
            out
        })
        .collect();
    let grid: Vec<f32> = slabs.concat();
    let index = |x: usize, y: usize, z: usize| (y * n[2] + z) * n[0] + x;
    let cells = [n[0] - 1, n[1] - 1, n[2] - 1];
    let slot = |x: usize, y: usize, z: usize| (y * cells[2] + z) * cells[0] + x;
    let rows: Vec<Vec<(usize, Vec3)>> = (0..cells[1])
        .into_par_iter()
        .map(|y| {
            let mut out = Vec::new();
            for z in 0..cells[2] {
                for x in 0..cells[0] {
                    let corner = |i: usize| {
                        let (a, b, c) = (i & 1, i >> 1 & 1, i >> 2 & 1);
                        (
                            vec3(a as f32, b as f32, c as f32),
                            grid[index(x + a, y + b, z + c)],
                        )
                    };
                    let v: [(Vec3, f32); 8] = std::array::from_fn(corner);
                    let inside = v.iter().filter(|c| c.1 < 0.).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let mut sum = Vec3::ZERO;
                    let mut count = 0.;
                    for a in 0..8usize {
                        for bit in [1, 2, 4] {
                            let b = a | bit;
                            if b != a && (v[a].1 < 0.) != (v[b].1 < 0.) {
                                let t = v[a].1 / (v[a].1 - v[b].1);
                                sum += v[a].0.lerp(v[b].0, t);
                                count += 1.;
                            }
                        }
                    }
                    let p = lo + (vec3(x as f32, y as f32, z as f32) + sum / count) * cell;
                    out.push((slot(x, y, z), p));
                }
            }
            out
        })
        .collect();
    let found: Vec<(usize, Vec3)> = rows.concat();
    let mut lookup = vec![u32::MAX; cells[0] * cells[1] * cells[2]];
    for (i, v) in found.iter().enumerate() {
        lookup[v.0] = i as u32;
    }
    let slope = |p: Vec3, e: f32| {
        vec3(
            field(p + Vec3::X * e) - field(p - Vec3::X * e),
            field(p + Vec3::Y * e) - field(p - Vec3::Y * e),
            field(p + Vec3::Z * e) - field(p - Vec3::Z * e),
        ) / (2. * e)
    };
    let shaped: Vec<(Vec3, Vec3)> = found
        .par_iter()
        .map(|&(_, p)| {
            let g = slope(p, cell * 0.4);
            let step = g * (field(p) / g.length_squared().max(0.2));
            let p = p - step.clamp_length_max(cell * 0.6);
            (
                p,
                slope(p, cell * if cell > 0.005 { 0.95 } else { 0.5 }).normalize_or(Vec3::Y),
            )
        })
        .collect();
    let mut indices = Vec::with_capacity(found.len() * 6);
    for y in 1..cells[1] {
        for z in 1..cells[2] {
            for x in 1..cells[0] {
                let here = grid[index(x, y, z)] < 0.;
                // The four cells around each grid edge which leaves this corner.
                let sides = [
                    (
                        grid[index(x + 1, y, z)],
                        [[0, 1, 1], [0, 0, 1], [0, 0, 0], [0, 1, 0]],
                    ),
                    (
                        grid[index(x, y + 1, z)],
                        [[1, 0, 1], [1, 0, 0], [0, 0, 0], [0, 0, 1]],
                    ),
                    (
                        grid[index(x, y, z + 1)],
                        [[1, 1, 0], [0, 1, 0], [0, 0, 0], [1, 0, 0]],
                    ),
                ];
                for (next, around) in sides {
                    if here == (next < 0.) {
                        continue;
                    }
                    let q = around.map(|[a, b, c]| lookup[slot(x - a, y - b, z - c)]);
                    if q.contains(&u32::MAX) {
                        continue;
                    }
                    let order = if here {
                        [0, 1, 2, 0, 2, 3]
                    } else {
                        [0, 2, 1, 0, 3, 2]
                    };
                    let mut face = order.map(|i: usize| q[i]);
                    // Agree with the normal whichever way the cells were met.
                    let [a, b, c] = [face[0], face[1], face[2]].map(|i| shaped[i as usize]);
                    if (b.0 - a.0).cross(c.0 - a.0).dot(a.1 + b.1 + c.1) < 0. {
                        face.swap(1, 2);
                        face.swap(4, 5);
                    }
                    indices.extend(face);
                }
            }
        }
    }
    let (points, normals) = shaped.into_iter().unzip();
    Surface {
        points,
        normals,
        indices,
    }
}
