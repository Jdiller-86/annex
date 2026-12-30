//! Light inside a home. Daylight comes through the windows, lamps fill their
//! own rooms, and both spread through doorways but never through a wall.
//! The volume is baked again when a wall or lamp changes, not every frame.
use super::*;
use crate::life::house::Wall;
use rayon::prelude::*;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Half precision, which every graphics card can filter.
pub type Half = [u16; 4];
/// Samples along each side of a tile, and from the floor to the ceiling.
pub const FINE: usize = 2;
pub const TALL: usize = 4;
const MARGIN: usize = 2;
pub const LAMPS: usize = 32;

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub strength: f32,
    pub room: u8,
}
#[derive(Default)]
pub struct Indoors {
    pub key: u64,
    /// The corner of the volume on the floor being shown.
    pub origin: Vec3,
    pub yaw: f32,
    /// Metres per tile.
    pub scale: Vec2,
    pub rise: f32,
    /// Tiles covered, with a margin of garden.
    pub size: [usize; 2],
    pub center: Vec3,
    pub radius: f32,
    /// Direction the light comes from, and its amount.
    pub day: Vec<Half>,
    pub glow: Vec<Half>,
    /// Which room each tile belongs to. Zero is outdoors.
    pub rooms: Vec<u8>,
    pub lamps: Vec<Lamp>,
}

fn half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = (bits >> 16 & 0x8000) as u16;
    let e = (bits >> 23 & 0xff) as i32 - 112;
    if e <= 0 {
        sign
    } else if e >= 31 {
        sign | 0x7bff
    } else {
        sign | (e as u16) << 10 | (bits >> 13 & 0x3ff) as u16
    }
}

/// How much light crosses each side of every tile.
struct Plan {
    w: usize,
    d: usize,
    left: Vec<f32>,
    back: Vec<f32>,
    rooms: Vec<u8>,
}
impl Plan {
    fn new(h: &House, level: u8) -> Self {
        let (w, d) = (h.width as usize + 2 * MARGIN, h.depth as usize + 2 * MARGIN);
        let mut p = Self {
            w,
            d,
            left: vec![1.; w * d],
            back: vec![1.; w * d],
            rooms: vec![0; w * d],
        };
        let mut closed = [vec![false; w * d], vec![false; w * d]];
        for wall in &h.levels[level as usize].walls {
            let e = wall.edge;
            let i = (e.z as usize + MARGIN) * w + e.x as usize + MARGIN;
            let outer = h.outer(level, e);
            let pass = match wall.face {
                Face::Low => 0.9,
                Face::Arch => 0.95,
                Face::Door if !outer => 0.5,
                Face::GlassDoor if !outer => 0.75,
                _ => 0.,
            };
            let list = if e.vertical { &mut p.left } else { &mut p.back };
            list[i] = pass;
            closed[usize::from(e.vertical)][i] = !matches!(wall.face, Face::Low | Face::Arch);
        }
        let inside = |i: usize| {
            let (x, z) = (
                (i % w) as i16 - MARGIN as i16,
                (i / w) as i16 - MARGIN as i16,
            );
            h.tile(level, [x, z]) > 0
        };
        let mut next = 0u8;
        let mut stack = Vec::new();
        for start in 0..w * d {
            if p.rooms[start] != 0 || !inside(start) {
                continue;
            }
            next = next.saturating_add(1);
            stack.push(start);
            p.rooms[start] = next;
            while let Some(i) = stack.pop() {
                for (to, side, vertical) in [
                    (i - 1, i, true),
                    (i + 1, i + 1, true),
                    (i - w, i, false),
                    (i + w, i + w, false),
                ] {
                    if !closed[usize::from(vertical)][side] && p.rooms[to] == 0 && inside(to) {
                        p.rooms[to] = next;
                        stack.push(to);
                    }
                }
            }
        }
        p
    }
    fn tile(&self, p: Vec2) -> usize {
        let x = (p.x.max(0.) as usize).min(self.w - 1);
        let z = (p.y.max(0.) as usize).min(self.d - 1);
        z * self.w + x
    }
    /// Light left after crossing every wall between two points.
    fn reach(&self, a: Vec2, b: Vec2) -> f32 {
        let d = b - a;
        let mut left = 1.;
        let mut cross = |from: f32, to: f32, vertical: bool| {
            let (lo, hi) = (from.min(to), from.max(to));
            for line in (lo.floor() as i32 + 1)..=(hi.ceil() as i32 - 1) {
                let t = (line as f32 - from) / (to - from);
                let q = a + d * t;
                let (x, z) = if vertical {
                    (line as f32, q.y)
                } else {
                    (q.x, line as f32)
                };
                let i = self.tile(vec2(x + 0.001, z + 0.001));
                left *= if vertical { self.left[i] } else { self.back[i] };
            }
        };
        cross(a.x, b.x, true);
        cross(a.y, b.y, false);
        left
    }
    /// Light which has bounced around the furniture and through the doors.
    fn spread(&self, source: &[f32], keep: f32, gain: f32) -> Vec<f32> {
        let (w, d) = (self.w, self.d);
        let mut now = vec![0f32; w * d];
        let mut next = now.clone();
        for _ in 0..56 {
            for z in 1..d - 1 {
                for x in 1..w - 1 {
                    let i = z * w + x;
                    if self.rooms[i] == 0 {
                        continue;
                    }
                    let mut sum = 0.;
                    for (to, pass) in [
                        (i - 1, self.left[i]),
                        (i + 1, self.left[i + 1]),
                        (i - w, self.back[i]),
                        (i + w, self.back[i + w]),
                    ] {
                        let open = if self.rooms[to] == 0 { 0. } else { pass };
                        sum += now[to] * open + now[i] * (1. - open);
                    }
                    next[i] = sum * 0.25 * keep + source[i] * gain;
                }
            }
            std::mem::swap(&mut now, &mut next);
        }
        now
    }
}
struct Opening {
    at: Vec3,
    inward: Vec2,
    area: f32,
}
fn openings(h: &House, level: u8, walls: &[Wall]) -> Vec<Opening> {
    walls
        .iter()
        .filter(|w| h.outer(level, w.edge))
        .filter_map(|w| {
            let (y, area) = match w.face {
                Face::Window => (1.53, 1.2),
                Face::GlassDoor => (1.15, 1.5),
                Face::Arch => (1.05, 2.),
                _ => return None,
            };
            let e = w.edge;
            let sign = if h.tile(level, e.tiles()[1]) > 0 {
                1.
            } else {
                -1.
            };
            let inward = if e.vertical {
                vec2(sign, 0.)
            } else {
                vec2(0., sign)
            };
            let m = e.middle() + MARGIN as f32;
            Some(Opening {
                at: vec3(m.x, y, m.y),
                inward,
                area,
            })
        })
        .collect()
}

/// Changes whenever the light would.
fn stamp(h: &House, level: u8, lamps: &[(Vec3, f32)]) -> u64 {
    let mut s = DefaultHasher::new();
    let f = h.frame;
    (
        level,
        h.width,
        h.depth,
        h.levels[level as usize].floor.len(),
    )
        .hash(&mut s);
    for v in [
        f.origin.x, f.origin.y, f.yaw, f.scale.x, f.scale.y, f.base, f.rise,
    ] {
        v.to_bits().hash(&mut s);
    }
    for &t in &h.levels[level as usize].floor {
        (t > 0).hash(&mut s);
    }
    for w in &h.levels[level as usize].walls {
        (w.edge, w.face as u8).hash(&mut s);
    }
    for (p, v) in lamps {
        [p.x, p.y, p.z, *v].map(|v| (v * 100.) as i64).hash(&mut s);
    }
    s.finish()
}

impl Indoors {
    pub fn refresh(
        old: Option<Arc<Self>>,
        h: &House,
        level: u8,
        lamps: &[(Vec3, f32)],
    ) -> Arc<Self> {
        let key = stamp(h, level, lamps);
        match old {
            Some(v) if v.key == key => v,
            _ => Arc::new(Self::bake(h, level, lamps, key)),
        }
    }
    fn bake(h: &House, level: u8, lamps: &[(Vec3, f32)], key: u64) -> Self {
        let f = h.frame;
        let plan = Plan::new(h, level);
        let floor = f.height(level);
        let metres = vec3(f.scale.x, 1., f.scale.y);
        let lamps: Vec<Lamp> = lamps
            .iter()
            .take(LAMPS)
            .map(|&(at, strength)| {
                let p = f.local(at.xz()) + MARGIN as f32;
                Lamp {
                    at,
                    strength,
                    room: plan.rooms[plan.tile(p)],
                }
            })
            .collect();
        // Everything below is in tiles from the corner of the volume, with
        // the height in metres above this floor.
        let local: Vec<Vec3> = lamps
            .iter()
            .map(|l| {
                let p = f.local(l.at.xz()) + MARGIN as f32;
                vec3(p.x, l.at.y - floor, p.y)
            })
            .collect();
        let windows = openings(h, level, &h.levels[level as usize].walls);
        let (w, d) = (plan.w, plan.d);
        let (nx, nz) = (w * FINE, d * FINE);
        let place = |x: usize, y: usize, z: usize| {
            vec3(
                (x as f32 + 0.5) / FINE as f32,
                (y as f32 + 0.5) * f.rise / TALL as f32,
                (z as f32 + 0.5) / FINE as f32,
            )
        };
        let gather = |i: usize| {
            let (x, z, y) = (i % nx, i / nx % nz, i / (nx * nz));
            let p = place(x, y, z);
            let flat = vec2(p.x, p.z);
            let room = plan.rooms[plan.tile(flat)];
            if room == 0 {
                return [Vec4::new(0., 1., 0., 1.), Vec4::ZERO, Vec4::ZERO];
            }
            let mut day = Vec4::ZERO;
            for o in &windows {
                let to = (o.at - p) * metres;
                let depth = -to.xz().dot(o.inward);
                if depth <= 0.02 {
                    continue;
                }
                let r2 = to.length_squared();
                let seen = plan.reach(flat, vec2(o.at.x, o.at.z) + o.inward * 0.04);
                let amount = o.area * (depth / r2.sqrt()) / (PI * r2 * 0.5 + o.area) * seen;
                day += (to / r2.sqrt() * amount).extend(amount);
            }
            // A lamp lights its own room directly. Elsewhere only the part
            // through a doorway arrives here. The first share is what will
            // bounce, the second is what the eye can see.
            let (mut bounce, mut spill) = (0., Vec4::ZERO);
            for (l, at) in lamps.iter().zip(&local) {
                let to = (*at - p) * metres;
                let r2 = to.length_squared();
                let amount = l.strength / (1. + r2 * 0.6);
                if l.room == room {
                    bounce += amount;
                } else if amount > 0.01 {
                    let part = amount * plan.reach(flat, at.xz());
                    bounce += part;
                    spill += (to / r2.sqrt() * part).extend(part);
                }
            }
            [day, spill, Vec4::splat(bounce)]
        };
        let count = nx * nz * TALL;
        let direct: Vec<[Vec4; 3]> = (0..count).into_par_iter().map(gather).collect();
        let mut sources = [vec![0f32; w * d], vec![0f32; w * d]];
        for (i, v) in direct.iter().enumerate() {
            let tile = (i / nx % nz / FINE) * w + i % nx / FINE;
            sources[0][tile] += v[0].w / (FINE * FINE * TALL) as f32;
            sources[1][tile] += v[2].w / (FINE * FINE * TALL) as f32;
        }
        let day = plan.spread(&sources[0], 0.955, 0.075);
        let glow = plan.spread(&sources[1], 0.93, 0.055);
        let blend = |tiles: &[f32], x: usize, z: usize| {
            // Smooth between tiles of the same room only.
            let p = vec2(
                (x as f32 + 0.5) / FINE as f32,
                (z as f32 + 0.5) / FINE as f32,
            );
            let home = plan.tile(p);
            let side = |v: f32| if v.fract() < 0.5 { -1. } else { 1. };
            let near = |q: Vec2| {
                let i = plan.tile(q);
                if plan.rooms[i] == plan.rooms[home] {
                    tiles[i]
                } else {
                    tiles[home]
                }
            };
            tiles[home] * 0.5
                + near(p + vec2(side(p.x), 0.)) * 0.25
                + near(p + vec2(0., side(p.y))) * 0.25
        };
        let finish = |part: usize, tiles: &[f32]| -> Vec<Half> {
            (0..count)
                .into_par_iter()
                .map(|i| {
                    let mut v = direct[i][part];
                    let (x, z) = (i % nx, i / nx % nz);
                    if plan.rooms[(z / FINE) * w + x / FINE] != 0 {
                        let fill = blend(tiles, x, z);
                        v += Vec4::new(0., 0.3 * fill, 0., fill);
                    }
                    v.to_array().map(half)
                })
                .collect()
        };
        let (day, glow) = (finish(0, &day), finish(1, &glow));
        let span = vec2(h.width as f32, h.depth as f32);
        let corner = f.locate(-Vec2::splat(MARGIN as f32));
        let middle = f.locate(span * 0.5);
        Self {
            key,
            origin: vec3(corner.x, floor, corner.y),
            yaw: f.yaw,
            scale: f.scale,
            rise: f.rise,
            size: [w, d],
            center: vec3(middle.x, floor + f.rise * 0.5, middle.y),
            radius: ((span + 2.) * f.scale * 0.5).length() + f.rise,
            day,
            glow,
            rooms: plan.rooms,
            lamps,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn whole(v: u16) -> f32 {
        let e = (v >> 10 & 31) as i32;
        let m = 1. + (v & 0x3ff) as f32 / 1024.;
        let s = if v >> 15 == 1 { -1. } else { 1. };
        if e == 0 {
            0.
        } else {
            s * m * 2f32.powi(e - 15)
        }
    }
    #[test]
    fn half_floats_keep_their_value() {
        for v in [0., 1., -0.37, 5.25, 0.002] {
            assert!((whole(half(v)) - v).abs() < 0.002, "{v}");
        }
    }
    #[test]
    fn walls_hold_light_and_doorways_pass_it() {
        let mut p = Plan {
            w: 12,
            d: 8,
            left: vec![1.; 96],
            back: vec![1.; 96],
            rooms: vec![1; 96],
        };
        for z in 0..8 {
            p.left[z * 12 + 6] = 0.;
            for x in 6..12 {
                p.rooms[z * 12 + x] = 2;
            }
        }
        let (a, b) = (vec2(3.5, 3.5), vec2(9.5, 3.7));
        assert_eq!(p.reach(a, b), 0.);
        assert_eq!(p.reach(a, vec2(5.9, 6.5)), 1.);
        let mut source = vec![0.; 96];
        source[3 * 12 + 3] = 5.;
        let shut = p.spread(&source, 0.95, 0.1);
        assert_eq!(shut[3 * 12 + 8], 0.);
        assert!(shut[4 * 12 + 4] > 0.);
        p.left[3 * 12 + 6] = 0.5;
        assert_eq!(p.reach(a, b), 0.5);
        assert!(p.spread(&source, 0.95, 0.1)[3 * 12 + 8] > 0.);
    }
}
