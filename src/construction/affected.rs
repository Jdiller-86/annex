//! Conservative chunk coverage of a construction edit. Each row is 40 bits.
//! Geography and growth are immutable inputs during a rebuild.
use super::*;
use crate::{land::CHUNK, overlay::ROADS, road::Roads, scene::Chunk};
use std::collections::HashMap;

pub(super) struct Affected([u64; COUNT]);
const _: () = assert!(COUNT <= u64::BITS as usize);
impl Affected {
    pub const ALL: Self = Self([u64::MAX; COUNT]);

    pub fn contains(&self, chunk: usize) -> bool {
        self.0[chunk / COUNT] & (1 << (chunk % COUNT)) != 0
    }
    fn area(a: Vec2, b: Vec2, margin: f32) -> (std::ops::RangeInclusive<usize>, u64) {
        let lo = chunk_index(a.min(b) - margin);
        let hi = chunk_index(a.max(b) + margin);
        let mask = (u64::MAX << (lo % COUNT)) & (u64::MAX >> (63 - hi % COUNT));
        (lo / COUNT..=hi / COUNT, mask)
    }
    fn mark(&mut self, a: Vec2, b: Vec2, margin: f32) {
        let (rows, mask) = Self::area(a, b, margin);
        for y in rows {
            self.0[y] |= mask;
        }
    }
    pub fn intersects(&self, a: Vec2, b: Vec2, margin: f32) -> bool {
        let (mut rows, mask) = Self::area(a, b, margin);
        rows.any(|y| self.0[y] & mask != 0)
    }
    pub fn parcel(&mut self, p: Parcel) {
        // Includes trees, ground cells, and the garden behind an urban site.
        self.mark(p.pos, p.pos, p.size.length() * 0.5 + 24.);
    }
    pub fn any(&self) -> bool {
        self.0.iter().any(|&r| r != 0)
    }

    pub fn roads(old: &Roads, new: &Roads, chunks: &mut [Chunk]) -> Self {
        let mut edit = Self([0; COUNT]);
        if old == new {
            return edit;
        }
        // A split or removal shifts all subsequent overlay indices. Match
        // surviving edges in draw order so distant chunks need only a retag.
        let first = old
            .edges
            .iter()
            .zip(&new.edges)
            .take_while(|&(&a, &b)| a == b && old.ends(a) == new.ends(b))
            .count();
        let ids: HashMap<_, _> = new
            .edges
            .iter()
            .enumerate()
            .skip(first)
            .map(|(id, edge)| ((edge.a, edge.b), id))
            .collect();
        let mut tags = Vec::with_capacity(old.edges.len() - first);
        let mut shifted = false;
        let mut changed = vec![false; old.nodes.len().max(new.nodes.len())];
        let mut mark = |e: &crate::road::Edge| {
            changed[e.a] = true;
            changed[e.b] = true;
        };
        let mut next = first;
        for (i, &edge) in old.edges.iter().enumerate().skip(first) {
            if let Some(&id) = ids.get(&(edge.a, edge.b))
                && edge == new.edges[id]
                && old.ends(edge) == new.ends(edge)
            {
                if id < next {
                    // Reordering also changes draw order and tie-breaking
                    // between equally wide approaches at a shared node.
                    return Self::ALL;
                }
                new.edges[next..id].iter().for_each(&mut mark);
                next = id + 1;
                tags.push(ROADS + id as u32);
                shifted |= id != i;
            } else {
                mark(&edge);
                tags.push(0);
            }
        }
        new.edges[next..].iter().for_each(mark);
        // Adjacent streets can change signals, crossing positions and turning
        // bulbs. Bound long diagonals by a strip instead of an entire region.
        for graph in [old, new] {
            for &e in &graph.edges {
                if changed[e.a] || changed[e.b] {
                    let [a, b] = graph.ends(e);
                    let steps = ((b - a).abs().min_element() / CHUNK).ceil().max(1.) as usize;
                    let mut start = a;
                    for i in 1..=steps {
                        let end = a.lerp(b, i as f32 / steps as f32);
                        edit.mark(start, end, 44.);
                        start = end;
                    }
                }
            }
        }
        if shifted {
            let base = ROADS + first as u32;
            for (id, chunk) in chunks.iter_mut().enumerate() {
                if edit.contains(id) {
                    continue;
                }
                for piece in &mut chunk.parts {
                    if let Some(i) = piece.data.tag.checked_sub(base)
                        && let Some(&tag) = tags.get(i as usize)
                    {
                        debug_assert_ne!(tag, 0);
                        piece.data.tag = tag;
                    }
                }
            }
        }
        edit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renumbering_does_not_rebuild_unrelated_chunks_inside_a_diagonals_bounds() {
        let mut old = Roads::default();
        let far = vec2(3400., -3400.);
        old.build(
            &[
                [Vec2::splat(-4200.), Vec2::splat(4200.)],
                [far, far + Vec2::X * 500.],
            ],
            RoadKind::Street,
        );
        let mut new = old.clone();
        new.edges.remove(0);
        for (a, b) in [(&old, &new), (&new, &old)] {
            let affected = Affected::roads(a, b, &mut []);
            assert!(!affected.contains(chunk_index(far)));
            for i in -4200..=4200 {
                let point = Vec2::splat(i as f32);
                for offset in [Vec2::ZERO, vec2(-42., 42.), vec2(42., -42.)] {
                    assert!(affected.contains(chunk_index(point + offset)));
                }
            }
        }
    }
}
