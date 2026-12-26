//! Conservative chunk coverage of a construction edit. Each row is 40 bits.
//! Geography and growth are immutable inputs during a rebuild.
use super::*;
use crate::road::Roads;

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

    pub fn roads(old: &Roads, new: &Roads) -> Self {
        let mut edit = Self([0; COUNT]);
        if old == new {
            return edit;
        }
        // Adjacent streets can change signals, crossing positions and turning
        // bulbs. Also repaint a renumbered edge for correct overlay lookup.
        let mut changed = vec![false; old.nodes.len().max(new.nodes.len())];
        for i in 0..old.edges.len().max(new.edges.len()) {
            let (a, b) = (old.edges.get(i), new.edges.get(i));
            if let (Some(&a), Some(&b)) = (a, b)
                && a == b
                && old.ends(a) == new.ends(b)
            {
                continue;
            }
            for e in [a, b].into_iter().flatten() {
                changed[e.a] = true;
                changed[e.b] = true;
            }
        }
        for graph in [old, new] {
            for &e in &graph.edges {
                if changed[e.a] || changed[e.b] {
                    let [a, b] = graph.ends(e);
                    edit.mark(a, b, 44.);
                }
            }
        }
        edit
    }
}
