//! Exercise interactive streaming. Unlike the art recorder, never wait for
//! a model or portrait when entering a home. Count incomplete frames and
//! keep the first entry in the timing report, including its cold cache.
use super::*;
use crate::life::figure;

const STEPS: [&str; 10] = [
    "open first home",
    "close-up",
    "return to city",
    "resume first home",
    "return to city",
    "open second home",
    "return to city",
    "revisit first home",
    "fit home",
    "return to city",
];
pub(crate) const MIN_FRAMES: u64 = 300 * STEPS.len() as u64;

#[derive(Serialize)]
pub(crate) struct Crossings {
    lots: [usize; 2],
    events: Vec<EventTiming>,
}

#[derive(Serialize, Default)]
struct EventTiming {
    action: &'static str,
    first: usize,
    frames: usize,
    household: Option<Id>,
    residents: usize,
    first_frame_ms: f64,
    residents_ready_ms: Option<f64>,
    portraits_ready_ms: Option<f64>,
    first_live_ms: Option<f64>,
    preparing_frames: usize,
    incomplete_frames: usize,
    blank_portrait_frames: usize,
    #[serde(skip)]
    elapsed: f64,
}

fn phase(frame: usize, frames: usize) -> Option<usize> {
    let step = frame * STEPS.len() / frames;
    (frame == 0 || step != (frame - 1) * STEPS.len() / frames).then_some(step)
}

impl Crossings {
    pub fn new(g: &mut Game, opts: &Options) -> Self {
        figure::never_wait();
        assert!(
            !g.life.playing() && g.life.world.is_none(),
            "Start with a fresh --town or --spread"
        );
        g.settings.perspective |= opts.perspective;
        g.clean = false;
        g.set_speed(0);
        let first = g
            .preview_lot(opts.house.as_deref().unwrap_or("house"))
            .expect("No suitable first home");
        let second = g
            .preview_lot("flat")
            .filter(|i| *i != first)
            .or_else(|| {
                g.city
                    .lots
                    .iter()
                    .enumerate()
                    .filter(|(i, l)| *i != first && Address::units(l) > 0)
                    .max_by_key(|(_, l)| l.occupied)
                    .map(|(i, _)| i)
            })
            .expect("No suitable second home");
        Self {
            lots: [first, second],
            events: Vec::with_capacity(STEPS.len()),
        }
    }

    pub fn control(&mut self, g: &mut Game, frame: usize, frames: usize) {
        let Some(k) = phase(frame, frames) else {
            return;
        };
        let [a, b] = self.lots;
        match k {
            0 | 5 => {
                assert!(!g.life.playing());
                g.enter_home(if k == 5 { b } else { a }, 0).unwrap();
            }
            7 => g.revisit(self.events[0].household.unwrap()),
            1 | 8 => g.key(KeyCode::KeyZ),
            _ => g.key(KeyCode::F1),
        }
        let live = matches!(k, 0 | 1 | 3 | 5 | 7 | 8);
        assert_eq!(g.life.playing(), live, "{}", STEPS[k]);
        if live {
            let f = g.life.family().unwrap();
            if k == 3 || k == 7 {
                assert_eq!(Some(f.id), self.events[0].household);
            }
            if k == 5 {
                assert_ne!(Some(f.id), self.events[0].household);
            }
            g.set_speed(1);
        }
        self.events.push(EventTiming {
            action: STEPS[k],
            first: frame,
            household: g.life.family().map(|f| f.id),
            residents: g.life.family().map_or(0, |f| f.members.len()),
            ..Default::default()
        });
    }
    pub fn measure(&mut self, g: &Game, ms: f64) {
        let event = self.events.last_mut().unwrap();
        if event.frames == 0 {
            event.first_frame_ms = ms;
        }
        event.frames += 1;
        event.elapsed += ms;
        if let Some(f) = g.life.family() {
            let waiting = g.life.arriving;
            if waiting {
                event.preparing_frames += 1;
            } else {
                event.first_live_ms.get_or_insert(event.elapsed);
            }
            if g.life.view.missing > 0 {
                event.incomplete_frames += usize::from(!waiting);
            } else {
                event.residents_ready_ms.get_or_insert(event.elapsed);
            }
            if f.members
                .iter()
                .any(|p| !g.life.desk.images.portrait_ready(p.id))
            {
                event.blank_portrait_frames += usize::from(!waiting);
            } else {
                event.portraits_ready_ms.get_or_insert(event.elapsed);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn every_transition_is_measured_exactly_once() {
    for count in [MIN_FRAMES as usize, 1021, 1800, 2499] {
        let phases = (0..count)
            .filter_map(|f| phase(f, count))
            .collect::<Vec<_>>();
        assert!(phases.into_iter().eq(0..STEPS.len()));
    }
}

impl Session {
    pub(super) fn check_arrival(&mut self) {
        self.key(KeyCode::F1);
        self.city();
        let w = self.g.life.world.as_ref().unwrap();
        let from = (w.clock.now, w.clock.fraction);
        let (i, _) = self
            .g
            .city
            .lots
            .iter()
            .enumerate()
            .filter(|(_, l)| Address::units(l) > 0 && w.at(Address::of(l, 0)).is_none())
            .max_by_key(|(_, l)| Address::of(l, 0).residents(l))
            .expect("Another home");
        figure::never_wait();
        self.g.enter_home(i, 0).unwrap();
        let key = self.g.life.family().unwrap().id;
        self.g.set_speed(1);
        self.g.tick(0.051);
        self.record_frame("43-arriving");
        assert!(self.g.life.arriving);
        self.visible(
            &["Return to city   ·   Esc"],
            &["Roads", "Build", "Edit people", "Buy"],
        );
        // Loading is cancellable, and neither a click nor a keyboard shortcut
        // may fall through to the resident's task queue or the plan editor.
        self.g.key(KeyCode::KeyB);
        assert!(self.g.life.build.is_none());
        self.key(KeyCode::Escape);
        self.city();
        self.g.key(KeyCode::F1);
        let start = std::time::Instant::now();
        while self.g.life.arriving {
            assert!(start.elapsed().as_secs() < 60, "Home did not open");
            self.g.tick(0.02);
            self.frame();
        }
        self.live();
        let w = self.g.life.world.as_ref().unwrap();
        assert_eq!((w.clock.now, w.clock.fraction), from);
        let f = w.live().unwrap();
        assert_eq!(f.id, key);
        assert_eq!(self.g.life.view.missing, 0);
        assert!(
            f.members
                .iter()
                .all(|p| self.g.life.desk.images.portrait_ready(p.id))
        );
        self.record("44-arrived");
        self.key(KeyCode::F1);
        self.city();
        self.g.key(KeyCode::F1);
        self.frame();
        assert!(!self.g.life.arriving, "Already prepared home started over");
        self.live();
    }
}
