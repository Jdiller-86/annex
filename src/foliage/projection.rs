//! View-dependent trees. Project the same scaffold that the branch mesh
//! uses. Each species gets eight azimuths by four elevations. Store the
//! outermost leaves and measure the relief of whole limbs around them.
use super::{ROW, Species, TAU, TreeBuilder, mips};
use crate::land::{hash, noise, random, smooth};
use glam::{Vec3, vec2, vec3};

const N: usize = ROW / 8;
type Pixel = [u8; 4];

struct Bud {
    at: Vec3,
    radius: f32,
    light: u8,
    wood: u8,
}
struct Crown {
    buds: Vec<Bud>,
    species: Species,
    rng: u32,
}

impl Crown {
    fn next(&mut self) -> f32 {
        self.rng = hash(self.rng.wrapping_add(11));
        random(self.rng)
    }
    fn paint(&mut self, p: Vec3, r: f32, light: f32, wood: bool) {
        self.buds.push(Bud {
            at: p - Vec3::Y * 0.5,
            radius: (r * N as f32).max(0.63),
            light: (light * 209.) as u8,
            wood: if wood { 255 } else { 0 },
        });
    }

    fn project(&self, tile: &mut [Pixel], azimuth: usize, elevation: usize) {
        let (s, c) = (azimuth as f32 * TAU / 8.).sin_cos();
        let (h, d) = (elevation as f32 * TAU / 12.).sin_cos();
        let right = vec3(c, 0., -s);
        let up = vec3(-s * h, d, -c * h);
        let look = vec3(s * d, h, c * d);
        for bud in &self.buds {
            let u = bud.at.dot(right);
            let v = bud.at.dot(up);
            let depth = ((bud.at.dot(look) + 0.5) * 255.).clamp(1., 255.) as u8;
            let p = (vec2(u, v) + 0.5) * N as f32 - 0.5;
            let radius = bud.radius;
            let lo = (p - radius).ceil().max(vec2(2., 2.)).as_ivec2();
            let hi = (p + radius)
                .floor()
                .min(vec2(1., 1.) * (N - 3) as f32)
                .as_ivec2();
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    if p.distance_squared(vec2(x as f32, y as f32)) > radius * radius {
                        continue;
                    }
                    let cell = &mut tile[y as usize * N + x as usize];
                    if cell[2] <= depth {
                        *cell = [bud.light, bud.wood, depth, 255];
                    }
                }
            }
        }
    }
}

impl TreeBuilder for Crown {
    fn limb(&mut self, nodes: &[(Vec3, f32)], _: u32) {
        for &[(a, radius), (b, tip)] in nodes.array_windows() {
            let steps = (a.distance(b) * 740.).ceil() as u32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                self.paint(a.lerp(b, t), radius + (tip - radius) * t, 0.58, true);
            }
        }
    }

    fn spray(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32, tapered: bool) {
        // Grow alternating lateral sprays in the local plane of the shoot.
        // A fir's needles sit in flatter ranks. The side and overhead views
        // see the same openings and the same sunlit tips.
        let flat = if self.species.conifer() { 0.12 } else { 0.25 };
        let depth = u.cross(v).normalize() * u.length() * flat;
        for j in 0..11 {
            let f = (j as f32 + self.next()) / 11.;
            let edge = if tapered {
                1. - f
            } else {
                (4. * f * (1. - f)).sqrt()
            };
            let side = if j % 2 == 0 { -1. } else { 1. };
            let base = o + v * ((f - 0.5) * 0.77 - 0.053) + u * (side * 0.051);
            let shoot =
                u * (side * edge * (0.20 + self.next() * 0.22)) + v * (0.062 + self.next() * 0.10);
            let light = shade * (0.44 + 0.23 * base.y + 0.24 * self.next());
            for k in 0..21 {
                let t = (k as f32 + self.next()) / 21.;
                let jitter = vec3(self.next() - 0.5, self.next() - 0.5, self.next() - 0.5);
                let offset = u * (jitter.x * 0.17) + v * (jitter.y * 0.225) + depth * jitter.z;
                let p = base + shoot * t + offset * (1. - 0.47 * t * t);
                let size = 0.0019 + 0.0037 * self.next();
                let l = (light + 0.116 * t) * (0.76 + 0.44 * self.next());
                self.paint(p, size, l, false);
            }
        }
    }
}

/// Mean depth of the leaves within `radius` texels, from a summed table.
fn spread(tile: &[[u8; 4]], radius: usize) -> Vec<f32> {
    let side = N + 1;
    let mut table = vec![[0f32; 2]; side * side];
    for y in 0..N {
        let mut row = [0f32; 2];
        for x in 0..N {
            let p = tile[y * N + x];
            let a = f32::from(p[3]) / 255.;
            row[0] += a * f32::from(p[2]) / 255.;
            row[1] += a;
            let above = table[y * side + x + 1];
            table[(y + 1) * side + x + 1] = [above[0] + row[0], above[1] + row[1]];
        }
    }
    (0..N * N)
        .map(|i| {
            let (x, y) = (i % N, i / N);
            let (x0, y0) = (x.saturating_sub(radius), y.saturating_sub(radius));
            let (x1, y1) = ((x + radius + 1).min(N), (y + radius + 1).min(N));
            let sum = |c: usize| {
                table[y1 * side + x1][c] + table[y0 * side + x0][c]
                    - table[y1 * side + x0][c]
                    - table[y0 * side + x1][c]
            };
            sum(0) / sum(1).max(0.01)
        })
        .collect()
}

/// Round every bough by the depth of its leaves: which way it faces, and
/// whether it stands out into the light or lies in a hollow of the crown.
fn sculpt(view: &[Pixel]) -> Vec<Pixel> {
    let mut form = vec![[0; 4]; N * N];
    let near = spread(view, 4);
    let bough = spread(view, 13);
    let whole = spread(view, 45);
    for (i, leaf) in view.iter().enumerate() {
        let (x, y) = (i % N, i / N);
        let slope = |field: &[f32], step: usize| {
            let at = |x: usize, y: usize| field[y * N + x];
            let k = N as f32 / (2 * step) as f32;
            vec2(
                at(x.saturating_sub(step), y) - at((x + step).min(N - 1), y),
                at(x, y.saturating_sub(step)) - at(x, (y + step).min(N - 1)),
            ) * k
        };
        let lean = slope(&near, 3) * 0.15 + slope(&bough, 6) * 0.25;
        // The outline of the crown curves away on every side.
        let round = (vec2(x as f32, y as f32) / N as f32 - 0.5) * 1.15;
        let n = (lean + round).clamp_length_max(0.96);
        let depth = f32::from(leaf[2]) / 255.;
        let proud = 0.52 + 2.1 * (depth - bough[i]) + 1.15 * (bough[i] - whole[i]);
        let byte = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
        form[i] = [
            byte(0.5 + 0.5 * n.x),
            byte(0.5 + 0.5 * n.y),
            byte(proud),
            leaf[3],
        ];
    }
    form
}
/// Each output is premultiplied after mip generation. Empty space between
/// branches then has no colour or normal when the GPU filters between views.
pub(super) fn build(species: Species) -> [Vec<Pixel>; 2] {
    let mut model = Crown {
        buds: Vec::with_capacity(70_000),
        species,
        rng: 765 + species as u32 * 3769,
    };
    model.grow(species);
    let mut leaves = vec![[0; 4]; ROW * N * 4];
    let mut normals = vec![[0; 4]; ROW * N * 4];
    let mut view = vec![[0; 4]; N * N];
    for y in 0..4 {
        for x in 0..8 {
            view.fill([0; 4]);
            model.project(&mut view, x, y);
            let form = sculpt(&view);
            let start = x * N + y * N * ROW;
            for (i, mut p) in view.iter().copied().enumerate() {
                if p[3] == 0 {
                    continue;
                }
                let k = start + i % N + i / N * ROW;
                if p[1] == 0 {
                    // Keep a few openings between the densest branches.
                    let q = vec2((k % ROW) as f32, (k / ROW) as f32);
                    let patch = 0.46 * noise(q / 10., 692)
                        + 0.31 * noise(q / 3.6, 938)
                        + 0.23 * noise(q / 1.45, 914);
                    p[0] = (p[0] as f32 * (0.52 + 0.93 * patch)) as u8;
                    p[3] = (255. * smooth(0.24, 0.51, patch)) as u8;
                }
                leaves[k] = p;
                normals[k] = form[i];
                normals[k][3] = p[3];
            }
        }
    }
    [leaves, normals].map(|p| {
        let mut levels = mips(p);
        for [r, g, b, a] in &mut levels {
            if *a == 255 {
                continue;
            }
            for c in [r, g, b] {
                *c = ((u32::from(*c) * u32::from(*a) + 127) / 255) as u8;
            }
        }
        levels
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distant_crowns_keep_coverage_across_view_angles_and_mips() {
        for species in Species::ALL {
            let [leaves, form] = build(species);
            let mut offset = 0;
            for level in 0..super::super::LEVELS {
                let n = N >> level;
                let pitch = 8 * n;
                if (2..=5).contains(&level) {
                    // Front, half way to the top view, and top. Also
                    // measure every adjacent pair during a full orbit.
                    let compare = |a: usize, b: usize| {
                        let mut count = [0usize; 3];
                        for i in 0..n * n {
                            let k = offset + (i / n) * pitch + i % n;
                            let near = leaves[k + a][3] as usize;
                            let far = leaves[k + b][3] as usize;
                            for (j, alpha) in [near, (near + far) / 2, far].into_iter().enumerate()
                            {
                                count[j] += usize::from(alpha >= 108);
                            }
                        }
                        let c = count.map(|k| k as f32 / (n * n) as f32);
                        let [left, mixed, right] = c;
                        assert!(
                            (0.25..0.51).contains(&mixed)
                                && (left - mixed).abs() < 0.10
                                && (right - mixed).abs() < 0.10,
                            "{species:?} level {level}, {a} to {b}: {c:?}"
                        );
                    };
                    compare(0, 3 * n * pitch);
                    for angle in 0..8 {
                        for y in 0..4 {
                            let first = n * (angle + y * pitch);
                            compare(first, n * ((angle + 1) % 8 + y * pitch));
                            if y < 3 {
                                compare(first, first + n * pitch);
                            }
                        }
                    }
                }
                offset += pitch * 4 * n;
            }
            assert_eq!(offset, leaves.len());
            assert_eq!(leaves.len(), form.len());
            assert!(leaves.iter().zip(&form).all(|(a, b)| a[3] == b[3]));
        }
    }

    /// Inspect eight directions at each height, one row per species.
    #[test]
    #[ignore]
    fn crown_sheet() {
        let mut sheet = Vec::new();
        for species in Species::ALL {
            let [leaves, form] = build(species);
            for y in (0..4 * N).rev() {
                for x in 0..ROW {
                    let i = y * ROW + x;
                    let (a, b) = (leaves[i], form[i]);
                    let alpha = f32::from(a[3]).max(1.);
                    let sun = (f32::from(b[0]) - 0.5 * alpha) * 0.006
                        + (f32::from(b[1]) - 0.5 * alpha) * 0.007
                        + 0.6;
                    let v = f32::from(a[0]) * sun.max(0.1) * (0.4 + f32::from(b[2]) / 180.);
                    let v = if a[3] > 108 { v.min(255.) as u8 } else { 235 };
                    sheet.extend_from_slice(&[v; 3]);
                }
            }
        }
        std::fs::create_dir_all("artifacts/s3").unwrap();
        std::fs::write("artifacts/s3/crowns.rgb", sheet).unwrap();
    }
}
