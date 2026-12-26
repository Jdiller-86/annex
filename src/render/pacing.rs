//! A presentation deadline is independent of simulation time and the panel.
//! Submit first so that the GPU can execute while the host waits.
use std::time::{Duration, Instant};
use wgpu::PresentMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pacing {
    #[default]
    Vsync,
    Limited(u32),
    Unlimited,
}

impl Pacing {
    pub fn limit(self) -> Option<u32> {
        match self {
            Self::Limited(n) => Some(n),
            _ => None,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Vsync => "VSync".into(),
            Self::Limited(n) => format!("{n} cap"),
            Self::Unlimited => "Uncapped".into(),
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Vsync => Self::Limited(165),
            Self::Limited(_) => Self::Unlimited,
            Self::Unlimited => Self::Vsync,
        }
    }
}

#[derive(Default)]
pub(super) struct Pacer {
    unlocked: Option<PresentMode>,
    mailbox: bool,
    pacing: Pacing,
    deadline: Option<Instant>,
}

impl Pacer {
    pub(super) fn configure(&mut self, modes: &[PresentMode], vsync: bool) -> PresentMode {
        self.mailbox = modes.contains(&PresentMode::Mailbox);
        self.unlocked = [PresentMode::Immediate, PresentMode::Mailbox]
            .into_iter()
            .find(|mode| modes.contains(mode));
        self.select(if vsync {
            Pacing::Vsync
        } else {
            Pacing::Unlimited
        })
    }

    fn select(&mut self, pacing: Pacing) -> PresentMode {
        self.deadline = None;
        if let Some(mode) = self.unlocked
            && pacing != Pacing::Vsync
        {
            self.pacing = pacing;
            // Mailbox can discard a superseded frame without tearing. Leave
            // the native uncapped path in Immediate when it is available.
            if self.mailbox && pacing.limit().is_some() {
                PresentMode::Mailbox
            } else {
                mode
            }
        } else {
            self.pacing = Pacing::Vsync;
            PresentMode::Fifo
        }
    }

    fn advance(&mut self, now: Instant, period: Duration) {
        // Keep small scheduler jitter from lengthening every subsequent
        // period. Never try to catch up after a stall or a minimised window.
        let prior = self.deadline.unwrap_or(now);
        let base = if now.saturating_duration_since(prior) < period / 2 {
            prior
        } else {
            now
        };
        self.deadline = Some(base + period);
    }

    pub(super) fn wait(&mut self) {
        let Some(fps) = self.pacing.limit() else {
            return;
        };
        if let Some(end) = self.deadline {
            // Long sleeps at high refresh can overshoot a complete frame.
            // Yield the render thread to runnable work, then cover just
            // the last few microseconds with the processor pause hint.
            let tail = Duration::from_micros(120);
            let left = end.saturating_duration_since(Instant::now());
            let coarse = Duration::from_millis(6);
            if left > coarse {
                std::thread::sleep(left - coarse);
            }
            while end.saturating_duration_since(Instant::now()) > tail {
                std::thread::yield_now();
            }
            while Instant::now() < end {
                std::hint::spin_loop();
            }
        }
        self.advance(Instant::now(), Duration::from_secs_f64(1. / f64::from(fps)));
    }
}

impl super::Renderer {
    pub fn pacing(&self) -> Pacing {
        self.pacer.pacing
    }

    pub fn set_limit(&mut self, limit: u32) {
        self.set_pacing(Pacing::Limited(limit));
    }

    pub fn cycle_pacing(&mut self) -> String {
        if self.pacer.unlocked.is_none() {
            return "This display supports VSync only".into();
        }
        self.set_pacing(self.pacing().next());
        match self.pacing() {
            Pacing::Limited(fps) => format!("Frame limit set to {fps} FPS"),
            Pacing::Vsync => "VSync enabled".into(),
            Pacing::Unlimited => "Frame limit off".into(),
        }
    }

    fn set_pacing(&mut self, requested: Pacing) {
        if let Some((s, config)) = &mut self.surface {
            let next = self.pacer.select(requested);
            if config.present_mode != next {
                config.present_mode = next;
                s.configure(&self.device, config);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_fallback_cannot_claim_a_software_limit() {
        use PresentMode::*;
        for (modes, expected) in [
            (&[Fifo][..], None),
            (&[Fifo, Mailbox][..], Some(Mailbox)),
            (&[Fifo, Mailbox, Immediate][..], Some(Immediate)),
        ] {
            let mut p = Pacer::default();
            assert_eq!(p.configure(modes, false), expected.unwrap_or(Fifo));
            assert_eq!(p.configure(modes, true), Fifo);
            assert_eq!(p.pacing, Pacing::Vsync);
            let limited = if modes.contains(&Mailbox) {
                Mailbox
            } else {
                expected.unwrap_or(Fifo)
            };
            assert_eq!(p.select(Pacing::Limited(165)), limited);
            assert_eq!(p.pacing.limit(), expected.map(|_| 165));
            assert_eq!(p.select(Pacing::Unlimited), expected.unwrap_or(Fifo));
            assert_eq!(p.select(Pacing::Vsync), Fifo);
        }
    }

    #[test]
    fn limiter_keeps_phase_and_discards_stale_deadlines() {
        let mut p = Pacer::default();
        p.configure(&[PresentMode::Immediate, PresentMode::Fifo], true);
        p.select(p.pacing.next());
        assert_eq!(p.pacing, Pacing::Limited(165));
        let period = Duration::from_secs_f64(1. / 165.);
        let begin = Instant::now();
        p.advance(begin, period);
        for i in 1..165 {
            p.advance(begin + period * i + Duration::from_micros(40), period);
        }
        assert!(
            p.deadline
                .unwrap()
                .duration_since(begin)
                .abs_diff(Duration::from_secs(1))
                < Duration::from_micros(1)
        );
        let restored = begin + Duration::from_secs(20);
        p.advance(restored, period);
        assert_eq!(p.deadline, Some(restored + period));
        p.select(p.pacing.next());
        assert_eq!(p.pacing, Pacing::Unlimited);
        assert!(p.deadline.is_none());
        p.select(p.pacing.next());
        assert_eq!(p.pacing, Pacing::Vsync);
    }
}
