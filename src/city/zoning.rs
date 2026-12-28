use crate::land::{COUNT, HALF};
use glam::Vec2;

/// Each cell heads a chain in one shared vector. A drag needs only existence
/// checks, so the reverse order within each chain cannot affect lot order.
pub(super) struct Cells<T> {
    origin: Vec2,
    inv_cell: Vec2,
    limit: Vec2,
    stride: usize,
    heads: Vec<usize>,
    entries: Vec<(T, usize)>,
}

impl<T: Copy> Cells<T> {
    pub(super) fn new(low: Vec2, high: Vec2, capacity: usize) -> Self {
        let bounds = |v: Vec2| v.clamp(Vec2::splat(-HALF), Vec2::splat(HALF));
        let origin = bounds(low);
        // Use smaller cells than the region index for local drags, but never
        // put one long diagonal road in more than COUNT * COUNT cells.
        let extent = bounds(high) - origin;
        let inv_cell = (extent / COUNT as f32).max(Vec2::splat(64.)).recip();
        let limit = (extent * inv_cell)
            .floor()
            .min(Vec2::splat((COUNT - 1) as f32));
        let stride = limit.x as usize + 1;
        Self {
            origin,
            inv_cell,
            limit,
            stride,
            heads: vec![usize::MAX; stride * (limit.y as usize + 1)],
            entries: Vec::with_capacity(capacity),
        }
    }

    fn cell(&self, p: Vec2) -> (usize, usize) {
        let q = ((p - self.origin) * self.inv_cell).clamp(Vec2::ZERO, self.limit);
        (q.x as usize, q.y as usize)
    }

    pub(super) fn insert(&mut self, low: Vec2, high: Vec2, item: T) {
        let (x0, y0) = self.cell(low);
        let (x1, y1) = self.cell(high);
        for y in y0..=y1 {
            let row = y * self.stride;
            for head in &mut self.heads[row + x0..=row + x1] {
                self.entries.push((item, *head));
                *head = self.entries.len() - 1;
            }
        }
    }

    /// Pass every item in the cells between two corners, some of them twice.
    pub(super) fn visit(&self, low: Vec2, high: Vec2, mut item: impl FnMut(T)) {
        self.any(low, high, |found| {
            item(found);
            false
        });
    }

    pub(super) fn any(&self, low: Vec2, high: Vec2, mut found: impl FnMut(T) -> bool) -> bool {
        let (x0, y0) = self.cell(low);
        let (x1, y1) = self.cell(high);
        for y in y0..=y1 {
            let row = y * self.stride;
            for &head in &self.heads[row + x0..=row + x1] {
                let mut next = head;
                while let Some(&(item, prev)) = self.entries.get(next) {
                    if found(item) {
                        return true;
                    }
                    next = prev;
                }
            }
        }
        false
    }
}
