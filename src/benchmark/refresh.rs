//! Match DXGI observations to the application Present that produced them.
//! A successful queue submission is not evidence that it reached the screen.
use super::{Sample, round};
use crate::render::Renderer;
use serde::Serialize;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Present {
    pub submitted: u32,
    pub shown: u32,
    pub refresh: u32,
    pub sync: u32,
    pub qpc: i64,
}

#[derive(Default, Debug, Serialize)]
pub(super) struct Refresh {
    first_id: u32,
    last_id: u32,
    observed_frames: usize,
    missing_frames: usize,
    missing_or_disjoint_polls: usize,
    first_refresh: Option<u32>,
    last_refresh: Option<u32>,
    single: usize,
    extra_refreshes: u64,
    extra_presents: u64,
    qpc_frequency_hz: Option<i64>,
    measured_hz: Option<f64>,
    displayed_1pct_low_fps: Option<f64>,
    every_frame_one_refresh: bool,
}

fn qpc_frequency() -> Option<i64> {
    #[cfg(windows)]
    {
        let mut frequency = 0i64;
        // SAFETY: a valid writable large integer is borrowed only during the call.
        let ok = unsafe {
            windows_sys::Win32::System::Performance::QueryPerformanceFrequency(&mut frequency)
        };
        (ok != 0 && frequency > 0).then_some(frequency)
    }
    #[cfg(not(windows))]
    None
}

impl Refresh {
    /// The last submission may be two frames ahead of actual scan-out.
    /// Read just the remaining IDs *after* timing, without extra presents.
    pub(super) fn align(samples: &mut [Sample], renderer: &Renderer) {
        let Some(last) = samples.last().and_then(|s| s.display) else {
            return;
        };
        let mut tail = Vec::new();
        let start = Instant::now();
        let mut observed = last.shown;
        while last.submitted != observed && start.elapsed() < Duration::from_millis(150) {
            if let Some(next) = renderer.display_counters()
                && next.shown != observed
            {
                observed = next.shown;
                tail.push(next);
            }
            if observed != last.submitted {
                std::thread::sleep(Duration::from_micros(250));
            }
        }
        Self::match_ids(samples, &tail);
    }

    fn match_ids(samples: &mut [Sample], tail: &[Present]) {
        let Some((index, poll)) = samples
            .iter()
            .enumerate()
            .find_map(|(i, s)| Some((i, s.display?)))
        else {
            return;
        };
        let first = poll.submitted.wrapping_sub(index as u32);
        let observe = |samples: &mut [Sample], poll: Present| {
            // Older warm-up presents wrap below zero and are ignored.
            let i = poll.shown.wrapping_sub(first) as usize;
            if let Some(s) = samples.get_mut(i)
                && s.display.is_some_and(|d| d.submitted == poll.shown)
                && s.shown.is_none()
            {
                s.shown = Some(poll);
            }
        };
        for i in 0..samples.len() {
            if let Some(p) = samples[i].display {
                observe(samples, p);
            }
        }
        for &p in tail {
            observe(samples, p);
        }
    }

    pub(super) fn measure(samples: &[Sample]) -> Option<Self> {
        let first = samples.iter().find_map(|s| s.display)?;
        let last = samples.iter().rev().find_map(|s| s.display)?;
        let mut report = Self {
            first_id: first.submitted,
            last_id: last.submitted,
            first_refresh: samples.first()?.shown.map(|s| s.refresh),
            last_refresh: samples.last()?.shown.map(|s| s.refresh),
            observed_frames: samples.iter().filter(|s| s.shown.is_some()).count(),
            qpc_frequency_hz: qpc_frequency(),
            ..Default::default()
        };
        report.missing_frames = samples.len() - report.observed_frames;
        let mut previous = None;
        for sample in samples {
            if let Some(poll) = sample.display {
                if previous.is_some_and(|id| poll.submitted.wrapping_sub(id) != 1) {
                    report.missing_or_disjoint_polls += 1;
                }
                previous = Some(poll.submitted);
            } else {
                report.missing_or_disjoint_polls += 1;
                previous = None;
            }
        }
        for pair in samples.windows(2) {
            let (Some(a), Some(b)) = (pair[0].shown, pair[1].shown) else {
                continue;
            };
            let delta = b.refresh.wrapping_sub(a.refresh);
            match delta {
                1 => report.single += 1,
                0 => report.extra_presents += 1,
                n if n <= i32::MAX as u32 => report.extra_refreshes += u64::from(n - 1),
                _ => report.missing_or_disjoint_polls += 1,
            }
        }
        // SyncQPC and SyncRefresh refer to the same clock reference. They
        // need not identify the Present in this particular observation.
        if let (Some(a), Some(b), Some(hz)) = (
            samples.first()?.shown,
            samples.last()?.shown,
            report.qpc_frequency_hz,
        ) {
            let elapsed = b.sync.wrapping_sub(a.sync);
            if elapsed > 0 && elapsed <= i32::MAX as u32 && b.qpc > a.qpc && a.qpc > 0 {
                report.measured_hz = Some(round(
                    f64::from(elapsed) * hz as f64 / (b.qpc - a.qpc) as f64,
                ));
            }
        }
        report.every_frame_one_refresh = samples.len() > 1
            && report.missing_or_disjoint_polls == 0
            && report.observed_frames == samples.len()
            && report.single + 1 == samples.len();
        if report.missing_or_disjoint_polls == 0
            && let Some(hz) = report.qpc_frequency_hz
        {
            report.displayed_1pct_low_fps = Self::display_low(samples, hz);
        }
        Some(report)
    }

    fn display_low(samples: &[Sample], hz: i64) -> Option<f64> {
        // Only use exact clock matches. Never interpolate missing frames or
        // derive the tail of the distribution from the nominal monitor rate.
        let mut ticks = samples
            .windows(2)
            .map(|pair| {
                let (a, b) = (pair[0].shown?, pair[1].shown?);
                (a.sync == a.refresh && b.sync == b.refresh && a.qpc > 0 && b.qpc > a.qpc)
                    .then(|| b.qpc - a.qpc)
            })
            .collect::<Option<Vec<_>>>()?;
        let n = ticks.len().div_ceil(100);
        if n == 0 {
            return None;
        }
        let last = ticks.len() - n;
        ticks.select_nth_unstable(last);
        Some(round(
            hz as f64 * n as f64 / ticks[last..].iter().sum::<i64>() as f64,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn poll(id: u32, shown: u32, refresh: u32) -> Present {
        Present {
            submitted: id,
            shown,
            refresh,
            ..Default::default()
        }
    }
    fn read(id: u32, shown: u32, refresh: u32) -> Sample {
        Sample {
            display: Some(poll(id, shown, refresh)),
            ..Default::default()
        }
    }
    #[test]
    fn a_queued_present_must_be_observed_even_at_the_end() {
        let mut samples = [
            read(9, 7, 201),
            read(10, 8, 202),
            read(11, 9, 203),
            read(12, 10, 204),
        ];
        Refresh::match_ids(&mut samples, &[]);
        let result = Refresh::measure(&samples).unwrap();
        assert!(!result.every_frame_one_refresh);
        assert_eq!(result.missing_frames, 2);
        Refresh::match_ids(
            &mut samples,
            &[poll(12, 10, 204), poll(12, 11, 205), poll(12, 12, 206)],
        );
        let result = Refresh::measure(&samples).unwrap();
        assert!(result.every_frame_one_refresh);
        assert_eq!(
            (result.first_refresh, result.last_refresh),
            (Some(203), Some(206))
        );
        assert_eq!(result.single, 3);
    }
    #[test]
    fn missed_refresh_repeated_id_or_disjoint_sequence_never_pass() {
        for mut samples in [
            [read(19, 19, 9), read(20, 20, 11), read(21, 21, 12)],
            [read(19, 19, 9), read(20, 19, 9), read(21, 21, 11)],
            [read(19, 19, 9), Sample::default(), read(21, 21, 11)],
            [read(19, 19, 9), read(23, 23, 10), read(24, 24, 11)],
            [read(19, 19, 9), read(20, 20, 10), read(21, 21, 10)],
        ] {
            Refresh::match_ids(&mut samples, &[]);
            assert!(!Refresh::measure(&samples).unwrap().every_frame_one_refresh);
        }
        assert!(Refresh::measure(&[Sample::default(); 3]).is_none());
    }
    #[test]
    fn low_requires_a_clock_match_for_every_displayed_frame() {
        let mut frames = [Sample::default(); 201];
        for (i, s) in frames.iter_mut().enumerate() {
            let t = i as i64 * 6_000 + if i >= 128 { 3_000 } else { 0 } + 1;
            s.shown = Some(Present {
                sync: i as u32,
                refresh: i as u32,
                qpc: t,
                ..Default::default()
            });
        }
        assert_eq!(Refresh::display_low(&frames, 1_000_000), Some(133.333));
        frames[10].shown.as_mut().unwrap().sync += 1;
        assert!(Refresh::display_low(&frames, 1_000_000).is_none());
    }

    #[test]
    fn refresh_and_present_counter_wrap_is_valid() {
        let max = u32::MAX;
        let mut samples = [read(max, max, max), read(0, 0, 0), read(1, 1, 1)];
        Refresh::match_ids(&mut samples, &[]);
        assert!(Refresh::measure(&samples).unwrap().every_frame_one_refresh);
    }
}
