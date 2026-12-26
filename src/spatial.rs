//! Transient broad phase shared by transport and the construction tools.
//! Each bucket preserves insertion order so nearest-edge ties at a junction
//! are resolved exactly as in the exhaustive, authoritative road lookup.
use crate::land::{COUNT, chunk_index};
use glam::Vec2;

pub struct Buckets<T>(Vec<Vec<T>>);

impl<T: Copy> Buckets<T> {
    pub fn new() -> Self {
        Self(vec![Vec::new(); COUNT * COUNT])
    }
    pub fn insert(&mut self, lo: Vec2, hi: Vec2, item: T) {
        let a = chunk_index(lo);
        let b = chunk_index(hi);
        for z in a / COUNT..=b / COUNT {
            for x in a % COUNT..=b % COUNT {
                self.0[x + z * COUNT].push(item);
            }
        }
    }
    pub fn at(&self, position: Vec2) -> &[T] {
        &self.0[chunk_index(position)]
    }
}
