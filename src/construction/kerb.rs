//! The top of a street is planar across its width and linear between
//! survey points. The ground beneath it is neither. Join each private
//! path to the actual pavement at the street end and to grade at home.
use super::*;
use crate::land::{CHUNK, chunk_center};

/// Short runs of kerb beside the lot's chunk, on either side of its seams.
/// Store no road IDs: splitting an unrelated road must leave these unchanged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Section {
    mid: Vec2,
    along: Vec2,
    half: f32,
    edge: f32,
    top: f32,
    rise: f32,
}

impl Section {
    fn new(surface: &Instance) -> Self {
        let [x, y, z, yaw] = surface.origin;
        let [length, height, width, _] = surface.scale;
        Self {
            mid: vec2(x, z),
            along: Vec2::from_angle(yaw),
            half: length * 0.5,
            edge: width * 0.5,
            top: y + height,
            rise: surface.color[3],
        }
    }

    fn height(self, at: Vec2, axis: Vec2) -> Option<f32> {
        let delta = at - self.mid;
        let offset = delta.dot(self.along);
        // Reject another side of a corner or a crossing street entirely.
        // Most aprons overlap by 7.5 cm. At a bend the ends of the walk
        // may sit another 9 cm inside the outer edge of the pavement.
        if offset.abs() > self.half + 0.025
            || !(-0.19..=0.005).contains(&(delta.perp_dot(self.along).abs() - self.edge))
            || axis.dot(self.along).abs() < 0.999
        {
            return None;
        }
        Some(self.top + self.rise * offset)
    }
}

impl Scene {
    /// Refresh only chunks within reach of a changed road. An avenue
    /// along a chunk boundary can serve a school centred in its neighbour.
    pub(super) fn refresh_kerbs(&mut self, active: &Affected, dirty: &mut [bool]) {
        // Covers the largest site, its side parking area, and a half span.
        const RANGE: f32 = CHUNK * 0.5 + 105.;
        let mut nearby = Vec::new();
        for (id, changed) in dirty.iter_mut().enumerate() {
            let center = chunk_center(id);
            if !active.intersects(center, center, RANGE) {
                continue;
            }
            nearby.clear();
            let lo = chunk_index(center - RANGE);
            let hi = chunk_index(center + RANGE);
            for z in lo / COUNT..=hi / COUNT {
                for x in lo % COUNT..=hi % COUNT {
                    for part in &self.chunks[z * COUNT + x].parts {
                        let surface = &part.data;
                        if surface.scale[3] != 7. || surface.scale[2] > RoadKind::Avenue.width() {
                            continue;
                        }
                        let segment = Section::new(surface);
                        if (segment.mid - center).abs().max_element() <= RANGE {
                            nearby.push(segment);
                        }
                    }
                }
            }
            let saved = &mut self.chunks[id].kerbs;
            if saved != &nearby {
                std::mem::swap(saved, &mut nearby);
                *changed = true;
            }
        }
    }
}

mod access;

/// The instanced panel carries four independently measured corner heights.
/// Order and material IDs are shared with place() and object_colour() in world.wgsl.
const JOIN: f32 = 11.125;
const TREAD: f32 = 11.13;
const DRIVE: f32 = 11.14;
const LAP: f32 = 0.003;

#[derive(Clone, Copy)]
struct Entry {
    front: Vec2,
    axis: Vec2,
    y: Vec2,
    width: f32,
    depth: f32,
    top: f32,
    template: Piece,
}

impl Entry {
    fn new(road: &[Section], piece: Piece) -> Option<Self> {
        let data = piece.data;
        let [x, _, z, yaw] = data.origin;
        let [width, _, length, _] = data.scale;
        let axis = Vec2::from_angle(yaw);
        let front = vec2(x, z) - axis.perp() * (length * 0.5);
        let side = axis * (0.5 * width);
        let height = |at| {
            road.iter()
                .filter_map(|s| s.height(at, axis))
                .reduce(f32::max)
        };
        let y = vec2(height(front - side)?, height(front + side)?) + LAP;
        Some(Self {
            front,
            axis,
            y,
            width,
            depth: length - 0.015,
            top: crate::architecture::KERB + data.color[3] * length,
            template: piece,
        })
    }

    fn at(self, x: f32, z: f32) -> Vec2 {
        self.front + self.axis * x + self.axis.perp() * z
    }

    fn local(self, p: &Piece) -> Vec2 {
        let [x, _, z, _] = p.data.origin;
        let delta = vec2(x, z) - self.front;
        vec2(delta.dot(self.axis), delta.dot(self.axis.perp()))
    }

    fn lawn(self, land: &Land, at: f32) -> Vec2 {
        let half = self.width * 0.5;
        vec2(
            land.height(self.at(-half, at)),
            land.height(self.at(half, at)),
        )
    }

    /// Panels reach into the hillside even if the corner of the street is
    /// metres above it. Preserve ordinary bounds for culling and selection.
    fn panel(
        self,
        land: &Land,
        span: std::ops::Range<f32>,
        near: Vec2,
        far: Vec2,
        kind: f32,
    ) -> Piece {
        let mut piece = self.template;
        let data = &mut piece.data;
        let run = span.end - span.start;
        let mid = self.at(0., (span.start + span.end) * 0.5);
        let foot = near
            .min(far)
            .min(self.lawn(land, span.start))
            .min(self.lawn(land, span.end))
            .min_element()
            .min(land.height(mid))
            - 0.185;
        let cap = near.max(far).max_element();
        data.origin = world(mid, foot)
            .extend(self.template.data.origin[3])
            .to_array();
        data.scale = [self.width, cap - foot, run, kind];
        data.color = [near.x - foot, near.y - foot, far.x - foot, far.y - foot];
        piece.set_draped(false);
        piece
    }

    /// When a driveway straddles the top of a hill its ends alone miss
    /// the crest. Split where the two supporting road surfaces meet.
    fn joint(self, road: &[Section]) -> Option<[Vec2; 2]> {
        let half = self.width * 0.5;
        let left = self.at(-half, 0.);
        let right = self.at(half, 0.);
        let a = road.iter().find(|s| s.height(left, self.axis).is_some())?;
        if a.height(right, self.axis).is_some() {
            return None;
        }
        let b = road.iter().find(|s| s.height(right, self.axis).is_some())?;
        let boundary = |s: &Section, sign: f32| {
            let dot = self.axis.dot(s.along);
            ((s.mid - self.front).dot(s.along) + sign * dot.signum() * (s.half - 0.0175)) / dot
        };
        let x0 = boundary(a, 1.);
        let x1 = boundary(b, -1.);
        // On the outside of a bend the two edges diverge. Carry the
        // landing across the corner between the ends of the two slabs.
        if x1 - x0 > 0.043 && x0 > -half + 0.025 && x1 < half - 0.025 {
            let contact = |s: &Section, x: f32| {
                s.height(self.at(x, 0.), self.axis)
                    .map(|y| vec2(x / self.width + 0.5, y + LAP))
            };
            return Some([contact(a, x0)?, contact(b, x1)?]);
        }
        let x = 0.5 * (x0 + x1);
        let at = self.at(x, 0.);
        let t = x / self.width + 0.5;
        let h = a.height(at, self.axis)?.max(b.height(at, self.axis)?) + LAP;
        let deviation = h - (self.y.x + t * (self.y.y - self.y.x));
        (half - x.abs() > 0.02 && deviation.abs() > 0.003).then_some([vec2(t, h); 2])
    }

    /// One face is enough on a straight grade. At a crest the two faces
    /// share a vertex on the existing, unsplit garden edge.
    fn threshold(
        self,
        land: &Land,
        road: &[Section],
        pieces: &mut Vec<Piece>,
        length: f32,
        end: Vec2,
        kind: f32,
    ) -> Piece {
        let Some([a, b]) = self.joint(road) else {
            return self.panel(land, 0.0..length, self.y, end, kind);
        };
        let slice = |lo: Vec2, hi: Vec2| {
            let entry = Entry {
                front: self.at(self.width * ((lo.x + hi.x) * 0.5 - 0.5), 0.),
                width: self.width * (hi.x - lo.x),
                ..self
            };
            let at = |t: f32| end.x + (end.y - end.x) * t;
            entry.panel(
                land,
                0.0..length,
                vec2(lo.y, hi.y),
                vec2(at(lo.x), at(hi.x)),
                kind,
            )
        };
        if a.x < b.x {
            pieces.push(slice(a, b));
        }
        pieces.push(slice(b, vec2(1., self.y.y)));
        slice(vec2(0., self.y.x), a)
    }
}

/// Unbuilt streets, clipped junction corners and approaches left by a
/// demolition retain their terrain-relative finish.
pub(super) fn fit(land: &Land, road: &[Section], parts: &mut Vec<Piece>, first: usize) {
    if road.is_empty() {
        return;
    }
    let end = parts.len();
    for id in first..end {
        let piece = parts[id];
        if piece.data.scale[3] != 11.1 || piece.mount == Mount::Plot {
            continue;
        }
        let Some(entry) = Entry::new(road, piece) else {
            continue;
        };
        parts[id] = entry.fit(land, road, parts, first..end);
    }
}

#[cfg(test)]
mod tests;
