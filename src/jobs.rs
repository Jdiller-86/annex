//! Bounded CPU workers shared by route solving and geometry edits. Reuse
//! the pool across gestures. Nested jobs borrow slices and finish before
//! returning so a save or a second edit always sees a complete transaction.
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::OnceLock;

pub fn pool() -> &'static ThreadPool {
    static POOL: OnceLock<ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        let n = std::thread::available_parallelism().map_or(4, usize::from);
        ThreadPoolBuilder::new()
            .num_threads(n.saturating_sub(2).clamp(1, 10))
            .thread_name(|i| format!("Annex worker {i}"))
            .build()
            .expect("construction workers")
    })
}
