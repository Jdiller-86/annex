//! A small view-independent index of the opposite side of the street.
//! The grid only selects a candidate. The ray meets its true oriented
//! walls in the shader, so a reflection isn't snapped to a grid edge.
//! Refit from committed geometry, never from a future growth buffer.
use super::*;
use crate::land::{HALF, chunk_index};
use std::sync::Arc;

pub(crate) const SIDE: usize = 24;
const PITCH: f32 = CHUNK / SIDE as f32;
pub(crate) type Tile = Arc<[[u32; 4]]>;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Front {
    pos: Vec2,
    half: Vec2,
    along: Vec2,
    pixel: [u32; 4],
}

fn pair(a: u32, b: u32) -> u32 {
    a | b << 16
}
fn level(y: f32) -> u32 {
    ((y + 48.) * 2.).round().clamp(0., 2047.) as u32
}

impl Front {
    fn from_site(parts: &[Piece]) -> Option<Self> {
        // A single substantial mass at this address. Exclude signs,
        // projecting ribs and rooftop railings from the silhouette.
        let mut best = 0.;
        let mut main = None;
        let mut base = f32::MAX;
        for piece in parts {
            let [w, h, d, k] = piece.data.scale;
            if !(3.0..4.).contains(&k) || w.min(d) < 3.5 || h < 2.1 {
                continue;
            }
            let y = piece.data.origin[1];
            base = base.min(y);
            let weight = w * d * h;
            if weight > best {
                best = weight;
                main = Some(&piece.data);
            }
        }
        let mass = main?;
        let [x, y, z, yaw] = mass.origin;
        let [w, h, d, kind] = mass.scale;
        let along = Vec2::from_angle(yaw);
        let pack_pos = |v: f32| ((v + HALF) * 6.25).round().clamp(0., 65535.) as u32;
        let axis = |v: f32| (v * 32767.).round() as i16 as u16 as u32;
        let side = |v: f32| (v * 4.).round().min(255.) as u32;
        let tint = |v: f32| (v * 127.).round().clamp(0., 127.) as u32;
        let [r, g, b, _] = mass.color;
        let glass = u32::from(matches!(kind, 3.4 | 3.9));
        // XZ in 16 cm increments. Plan width/depth in 25 cm and
        // elevations in 50 cm. Signed yaw vector and 7 bits of RGB.
        let pixel = [
            pair(pack_pos(x), pack_pos(z)),
            side(w) | side(d) << 8 | level(base) << 16 | glass << 27,
            pair(axis(along.x), axis(along.y)),
            level(y + h) | tint(r) << 11 | tint(g) << 18 | tint(b) << 25,
        ];
        Some(Self {
            pos: vec2(x, z),
            half: vec2(w, d) * 0.5,
            along,
            pixel,
        })
    }

    fn extent(&self) -> Vec2 {
        self.along.abs() * self.half.x + self.along.perp().abs() * self.half.y + PITCH * 0.5
    }

    fn paint(&self, origin: Vec2, best: &mut [f32], pixels: &mut [[u32; 4]]) {
        let extent = self.extent();
        let rel = self.pos - origin;
        if (rel + extent).min_element() < 0. || (rel - extent).max_element() > CHUNK {
            return;
        }
        let first = ((rel - extent) / PITCH).as_uvec2();
        let last = ((rel + extent) / PITCH)
            .min(Vec2::splat(SIDE as f32 - 1.))
            .as_uvec2();
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                let at = (vec2(x as f32, y as f32) + 0.5) * PITCH - rel;
                let offset = vec2(at.dot(self.along), at.dot(self.along.perp())).abs() - self.half;
                let dist = offset.max_element();
                if dist > PITCH * 0.61 {
                    continue;
                }
                let index = y as usize * SIDE + x as usize;
                // Prefer a genuine overlap to a near miss. A close tie
                // at a shared edge goes to the taller frontage.
                let rank = dist - (self.pixel[3] & 2047) as f32 * 0.003;
                if rank < best[index] {
                    best[index] = rank;
                    pixels[index] = self.pixel;
                }
            }
        }
    }
}

fn neighbours(k: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (k % COUNT, k / COUNT);
    (y.saturating_sub(1)..=(y + 1).min(COUNT - 1)).flat_map(move |z| {
        (x.saturating_sub(1)..=(x + 1).min(COUNT - 1)).map(move |a| z * COUNT + a)
    })
}

fn collect(buildings: &[Piece], out: &mut Vec<Front>) {
    out.clear();
    out.extend(
        buildings
            .chunk_by(|a, b| a.data.tag == b.data.tag)
            .filter_map(Front::from_site),
    );
}

// Swap the geometry and its index together. A moved silhouette can
// invalidate pixels in the next chunk, including those it just vacated.
fn install(current: &mut Vec<Front>, next: &mut Vec<Front>, affected: &mut [bool]) {
    if current == next {
        return;
    }
    for f in current.iter().chain(next.iter()) {
        let extent = f.extent();
        let a = chunk_index(f.pos - extent);
        let b = chunk_index(f.pos + extent);
        for z in a / COUNT..=b / COUNT {
            affected[z * COUNT + a % COUNT..=z * COUNT + b % COUNT].fill(true);
        }
    }
    std::mem::swap(current, next);
}

impl NewBuildings {
    // Run on the same worker as the mesher while the pieces are warm.
    // The renderer keeps using the old fronts until the city publishes.
    pub(crate) fn prepare_fronts(&mut self) {
        collect(&self.pieces, &mut self.fronts);
    }

    pub(crate) fn commit_fronts(&mut self, c: &mut Chunk, affected: &mut [bool]) {
        install(&mut c.fronts, &mut self.fronts, affected);
    }
}

impl Scene {
    pub(crate) fn update_fronts(&mut self, dirty: &[bool]) {
        let mut affected = [false; COUNT * COUNT];
        let mut next = Vec::new();
        for (c, &changed) in self.chunks.iter_mut().zip(dirty) {
            if changed {
                collect(&c.buildings, &mut next);
                install(&mut c.fronts, &mut next, &mut affected);
            }
        }
        self.reflect(&affected);
    }

    pub(crate) fn reflect(&mut self, affected: &[bool]) {
        use rayon::prelude::*;
        let paint = |k: usize| {
            let origin = chunk_center(k) - 0.5 * CHUNK;
            let mut pixels = [[0; 4]; SIDE * SIDE];
            let mut best = [f32::MAX; SIDE * SIDE];
            for j in neighbours(k) {
                for front in &self.chunks[j].fronts {
                    front.paint(origin, &mut best, &mut pixels);
                }
            }
            let next = pixels
                .iter()
                .any(|p| p[1] != 0)
                .then_some(pixels.as_slice());
            (self.chunks[k].reflection.as_deref() != next).then(|| (k, next.map(Arc::from)))
        };
        let work = (0..affected.len()).filter(|&k| affected[k]);
        let changes: Vec<_> = if work.clone().take(12).count() >= 12 {
            crate::jobs::pool().install(|| {
                (0..affected.len())
                    .into_par_iter()
                    .filter(|&k| affected[k])
                    .filter_map(paint)
                    .collect()
            })
        } else {
            work.filter_map(paint).collect()
        };
        for (k, next) in changes {
            self.chunks[k].reflection = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visible_front_straddles_four_chunks_and_removes_cleanly() {
        let land = Land::generate(1764);
        let mut scene = Scene::grow(&land);
        let k = chunk_index(Vec2::ZERO);
        let mut dirty = [false; COUNT * COUNT];
        dirty[k] = true;
        let piece = |y: f32, height: f32, w: f32| {
            Piece::new(
                Shape::Box,
                Instance::new(
                    vec3(0.6, y, 1.34),
                    vec3(w, height, 17.),
                    0.686,
                    3.4,
                    vec3(0.4, 0.65, 0.721),
                    2.241,
                ),
                crate::construction::FAR,
            )
        };
        scene.chunks[k].buildings.extend([
            piece(3., 7., 25.),
            piece(10., 91., 20.),
            piece(101., 4., 4.),
        ]);
        scene.update_fronts(&dirty);
        let touched = |s: &Scene| s.chunks.iter().filter(|c| c.reflection.is_some()).count();
        assert_eq!(touched(&scene), 4);
        let tile = scene.chunks[k - 1].reflection.clone().unwrap();
        let [pos, size, r, finish] = *tile.iter().find(|a| a[1] != 0).unwrap();
        assert_eq!(pos & 65535, 32004);
        assert_eq!((size & 255, size >> 8 & 255), (80, 68));
        assert_eq!((size >> 16 & 2047, finish & 2047), (102, 298));
        assert_eq!(size >> 27, 1);
        assert_eq!(finish >> 25, 92);
        assert!((r as i16 as f32 / 32767. - 0.686f32.cos()).abs() < 0.0001);
        scene.update_fronts(&dirty);
        assert!(Arc::ptr_eq(
            &tile,
            scene.chunks[k - 1].reflection.as_ref().unwrap()
        ));
        scene.chunks[k].buildings.clear();
        scene.update_fronts(&dirty);
        assert_eq!(touched(&scene), 0);
    }
}
