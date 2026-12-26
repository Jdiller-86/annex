//! The concentric square mesh outside the playable map. Distant roads
//! follow these very triangles. Sampling terrain noise at full resolution
//! here would leave the road floating above a coarser valley.
use super::{GRID, HALF, Land, Watershed};
use glam::{Vec2, vec2};
use std::collections::HashMap;

const EDGE: u32 = GRID as u32 - 1;
pub(crate) const RINGS: [(u32, u32, f32); 7] = [
    (EDGE / 2, 5, 16.),
    (EDGE / 4, 8, 32.),
    (EDGE / 4, 86, 64.),
    (EDGE / 8, 16, 128.),
    (EDGE / 16, 16, 256.),
    (EDGE / 16, 16, 512.),
    (EDGE / 16, 22, 1024.),
];

pub(crate) fn perimeter(radius: f32, side: u32, along: u32, n: u32) -> Vec2 {
    let t = radius * (along as f32 * 2. / n as f32 - 1.);
    match side {
        0 => vec2(t, -radius),
        1 => vec2(radius, t),
        2 => vec2(-t, radius),
        _ => vec2(-radius, -t),
    }
}

/// Only sample the narrow strip of terrain that carries the extension.
/// This cache lives for a single alignment and never enters the save.
pub(crate) struct Ground<'a> {
    land: &'a Land,
    terrain: Watershed,
    heights: HashMap<(u32, u32), f32>,
}

impl<'a> Ground<'a> {
    pub fn new(land: &'a Land) -> Self {
        Self {
            land,
            terrain: Watershed::new(land.seed, land.terrain),
            heights: HashMap::new(),
        }
    }

    pub fn height(&mut self, p: Vec2) -> f32 {
        let radius = p.abs().max_element();
        if radius <= HALF {
            return self.land.height(p);
        }
        let (side, along) = if p.x.abs() > p.y.abs() {
            if p.x > 0. { (1, p.y) } else { (3, -p.y) }
        } else if p.y > 0. {
            (2, -p.x)
        } else {
            (0, p.x)
        };
        let mut base = HALF;
        let mut prev = EDGE;
        for (n, count, stride) in RINGS {
            let end = base + stride * count as f32;
            if radius > end {
                base = end;
                prev = n;
                continue;
            }
            let step = ((radius - base) / stride).ceil().max(1.) - 1.;
            let r = base + step * stride;
            let ratio = if step == 0. { prev / n } else { 1 };
            let j = ((((along / radius + 1.) * 0.5) * n as f32) as u32).min(n - 1);
            let mut vertex = |r, offset, scale| {
                let q = perimeter(r, side, j * scale + offset, n * scale);
                let h = *self
                    .heights
                    .entry((q.x.to_bits(), q.y.to_bits()))
                    .or_insert_with(|| {
                        if r == HALF {
                            self.land.height(q)
                        } else {
                            self.terrain.sample(q)[0]
                        }
                    });
                (q, h)
            };
            let a = vertex(r, 0, ratio);
            let b = vertex(r + stride, 0, 1);
            let c = vertex(r, ratio, ratio);
            let d = vertex(r + stride, 1, 1);
            let above = |(u, _): (Vec2, f32), (v, _): (Vec2, f32)| (v - u).perp_dot(p - u) > 0.;
            let tri = if ratio == 2 {
                let mid = vertex(r, 1, 2);
                if !above(mid, b) {
                    [a, mid, b]
                } else if !above(mid, d) {
                    [mid, d, b]
                } else {
                    [mid, c, d]
                }
            } else if !above(c, b) {
                [a, c, b]
            } else {
                [c, d, b]
            };
            let [(x, h), (y, i), (z, k)] = tri;
            let (u, v, q) = (y - x, z - x, p - x);
            return h + ((i - h) * q.perp_dot(v) + (k - h) * u.perp_dot(q)) / u.perp_dot(v);
        }
        self.terrain.sample(p)[0]
    }
}
