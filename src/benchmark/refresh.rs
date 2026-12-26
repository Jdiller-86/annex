//! Count DXGI refreshes separately from application loop timings. A poll can
//! return the same frame twice or catch two frames at once. Neither alone
//! establishes a missed refresh. Preserve both deltas in the raw trace.
use super::Sample;
use serde::Serialize;

#[derive(Default, Debug, Serialize)]
pub(super) struct Refresh {
    polls: usize,
    presents: u64,
    refreshes: u64,
    single: usize,
    repeated: usize,
    batched: usize,
    extra_refreshes: u64,
    extra_presents: u64,
    gaps: usize,
}
impl Refresh {
    pub(super) fn measure(samples: &[Sample]) -> Option<Self> {
        let mut stats = Self::default();
        for pair in samples.windows(2) {
            let (Some([p0, v0]), Some([p1, v1])) = (pair[0].display, pair[1].display) else {
                stats.gaps += 1;
                continue;
            };
            let p = p1.wrapping_sub(p0);
            let v = v1.wrapping_sub(v0);
            if p > i32::MAX as u32 || v > i32::MAX as u32 {
                stats.gaps += 1;
                continue;
            }
            stats.polls += 1;
            stats.presents += u64::from(p);
            stats.refreshes += u64::from(v);
            stats.extra_refreshes += u64::from(v.saturating_sub(p));
            stats.extra_presents += u64::from(p.saturating_sub(v));
            match (p, v) {
                (0, 0) => stats.repeated += 1,
                (1, 1) => stats.single += 1,
                (p, v) if p == v => stats.batched += 1,
                _ => {}
            }
        }
        (stats.presents > 0 && stats.refreshes > 0).then_some(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(p: u32, v: u32) -> Sample {
        Sample {
            display: Some([p, v]),
            ..Default::default()
        }
    }
    #[test]
    fn dxgi_does_not_label_late_polls_as_missed_refreshes() {
        let samples = [
            read(46, 96),
            read(46, 96),
            read(48, 98),
            read(49, 99),
            read(50, 101),
        ];
        let s = Refresh::measure(&samples).unwrap();
        assert_eq!((s.presents, s.refreshes), (4, 5));
        assert_eq!((s.repeated, s.batched, s.single), (1, 1, 1));
        assert_eq!((s.extra_presents, s.extra_refreshes), (0, 1));
    }
    #[test]
    fn dxgi_invalid_counter_samples_are_not_evidence_of_a_lock() {
        assert!(Refresh::measure(&[Sample::default(); 12]).is_none());
        assert!(Refresh::measure(&[read(0, 0); 12]).is_none());
        let s = Refresh::measure(&[
            read(u32::MAX, 70),
            read(0, 71),
            Sample::default(),
            read(2, 1),
            read(0, 0),
        ])
        .unwrap();
        assert_eq!((s.presents, s.refreshes, s.gaps), (1, 1, 3));
    }
}
