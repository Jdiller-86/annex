//! Rasterise original branch and leaf volumes into front and overhead canopy tiles.
//! R is leaf brightness, G is branch mask, B is relative depth, A is coverage.
use crate::land::{hash, random};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;
const N: usize = 512;
pub const WIDTH: u32 = (2 * N) as u32;

struct Crown {
    atlas: Vec<[u8; 4]>,
    rng: u32,
    pine: bool,
}
impl Crown {
    fn next(&mut self) -> f32 {
        self.rng = hash(self.rng.wrapping_add(11));
        random(self.rng)
    }
    fn paint(&mut self, p: Vec3, r: f32, light: f32, wood: bool) {
        for top in [false, true] {
            let (x, y, z) = if top {
                (p.x, p.z + 0.5, p.y)
            } else {
                (p.x, p.y, p.z + 0.5)
            };
            let (u, v) = (((x + 0.5) * N as f32) as i32, (y * N as f32) as i32);
            let depth = (z * 255.).clamp(1., 255.) as u8;
            let radius = (r * N as f32).max(0.82);
            let w = radius.ceil() as i32;
            let offset = usize::from(self.pine) * N + usize::from(top) * N * 2 * N;
            for j in (v - w).max(3)..=(v + w).min(N as i32 - 4) {
                for i in (u - w).max(3)..=(u + w).min(N as i32 - 4) {
                    if ((i - u).pow(2) + (j - v).pow(2)) as f32 > radius * radius {
                        continue;
                    }
                    let cell = &mut self.atlas[offset + i as usize + (j as usize) * 2 * N];
                    if cell[2] <= depth {
                        *cell = [(light * 209.) as u8, if wood { 255 } else { 0 }, depth, 255];
                    }
                }
            }
        }
    }

    fn stick(&mut self, a: Vec3, b: Vec3, r: f32) {
        let steps = (a.distance(b) * 740.).ceil() as u32;
        for i in 0..=steps {
            let t = i as f32 / steps.max(1) as f32;
            self.paint(a.lerp(b, t), r * (1. - 0.71 * t), 0.6, true);
        }
    }

    fn leaves(&mut self, center: Vec3, r: Vec3, count: u32) {
        let l = 0.62 + self.next() * 0.36;
        for _ in 0..count {
            let a = self.next() * TAU;
            let y = 2. * self.next() - 1.;
            let s = (1. - y * y).sqrt();
            let p = vec3(s * a.cos(), y, s * a.sin()) * self.next().cbrt();
            let pos = center + p * r;
            let shade = (l + 0.19 * p.y + 0.26 * (pos.y - 0.5)) * (0.72 + 0.48 * self.next());
            let size = 0.0015 + self.next() * 0.0039;
            self.paint(pos, size, shade, false);
        }
    }

    fn grow(&mut self) {
        self.stick(Vec3::ZERO, Vec3::Y * 0.94, 0.021);
        let arms = if self.pine { 76 } else { 21 };
        for k in 0..arms {
            let a = k as f32 * 2.39996 + self.next() * 0.48;
            let u = vec3(a.cos(), 0., a.sin());
            let v = vec3(a.sin(), 0., -a.cos());
            let t = (k as f32 + 0.5) / arms as f32;
            if self.pine {
                let base = Vec3::Y * (0.21 + 0.77 * t);
                let len = (0.37 - 0.34 * t) * (0.78 + self.next() * 0.36);
                let tip = base + u * len - Vec3::Y * (0.085 * (1. - t));
                self.stick(base, tip, 0.004);
                for j in 0..14 {
                    let f = (j as f32 + 1.) / 14.;
                    let p = base.lerp(tip, f)
                        + v * ((self.next() - 0.5) * len * 0.53)
                        + Vec3::Y * (self.next() * 0.054 - 0.028);
                    self.leaves(p, vec3(0.059, 0.024, 0.059) * (1. - t * 0.63), 66);
                }
            } else {
                let base = Vec3::Y * (0.21 + 0.53 * t);
                let tip = base
                    + u * ((0.28 - 0.19 * t * t) * (0.73 + self.next() * 0.36))
                    + Vec3::Y * (0.23 + self.next() * 0.06 - 0.065 * t);
                self.stick(base, tip, 0.012 * (1. - t * 0.62));
                for _ in 0..11 {
                    let p = tip
                        + v * (self.next() - 0.5) * 0.24
                        + u * (self.next() - 0.55) * 0.19
                        + Vec3::Y * ((self.next() - 0.62) * 0.17);
                    self.stick(base.lerp(tip, 0.7), p, 0.0038);
                    for _ in 0..6 {
                        let off = vec3(self.next() - 0.5, self.next() - 0.5, self.next() - 0.5);
                        let r = 0.036 + 0.034 * self.next();
                        self.leaves(p + off * 0.137, Vec3::splat(r), 86);
                    }
                }
            }
        }
    }
}

pub fn generate() -> Vec<[u8; 4]> {
    let mut trees = Crown {
        atlas: vec![[0; 4]; 4 * N * N],
        rng: 765,
        pine: false,
    };
    trees.grow();
    trees.pine = true;
    trees.grow();
    let mut data = trees.atlas;
    let mut start = 0;
    for level in 0..8 {
        let width = (2 * N) >> level;
        for j in 0..width / 2 {
            for i in 0..width / 2 {
                let k = start + (i + width * j) * 2;
                let taps = [data[k], data[k + 1], data[k + width], data[k + 1 + width]];
                let mut sum = [0u32; 4];
                for s in taps {
                    for c in 0..3 {
                        sum[c] += s[c] as u32 * s[3] as u32;
                    }
                    sum[3] += s[3] as u32;
                }
                let mut out = [0; 4];
                for c in 0..3 {
                    out[c] = (sum[c] / sum[3].max(1)) as u8;
                }
                out[3] = ((sum[3] * 29 / 100).min(255)) as u8;
                data.push(out);
            }
        }
        start += width * width;
    }
    data
}
