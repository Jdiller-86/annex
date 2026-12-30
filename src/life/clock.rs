//! One calendar for both views. Local life advances on integer minutes. A
//! city's first visit may be halfway through a day on the old daylight clock.
//! Preserve both that time and the current ledger tick, distributing the
//! remaining fraction of this month's accounts over its remaining minutes.
use crate::{
    climate::Calendar,
    simulation::{MONTH, STEP},
};
use serde::{Deserialize, Serialize};

pub const DAY: u64 = 24 * 60;

pub fn weekday(minute: u64) -> &'static str {
    [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ][(minute / DAY % 7) as usize]
}

pub fn hm(minute: u64) -> String {
    format!("{:02}:{:02}", minute / 60 % 24, minute % 60)
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Clock {
    pub now: u64,
    pub fraction: f64,
    pub month_start: u64,
    pub planning: bool,
}

fn first_day(cal: Calendar) -> u64 {
    // 1 July, year 1 = game day zero.
    let y = cal.year() - 1;
    let year_start = 365 * y + y / 4 - y / 100 + y / 400;
    let m = crate::climate::month(cal.index);
    let year = cal.year();
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let extra = u64::from(m > 1 && leap);
    year_start + [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][m] + extra - 181
}

impl Clock {
    pub fn start(cal: Calendar, hour: f64) -> Self {
        let month_start = first_day(cal) * DAY;
        let t = (hour * 60.).min(DAY as f64 - 1e-8);
        Self {
            now: month_start + (cal.day() as u64 - 1) * DAY + t as u64,
            fraction: t.fract(),
            month_start,
            planning: false,
        }
    }

    pub fn hour(self) -> f64 {
        ((self.now % DAY) as f64 + self.fraction) / 60.
    }

    pub fn calendar(self, tick: u64) -> Calendar {
        let mut cal = Calendar::at(tick, 0.);
        let day_minutes = (self.now - self.month_start) as f64 + self.fraction;
        cal.phase = (day_minutes / (cal.days_in_month() as f64 * DAY as f64)) as f32;
        cal
    }

    pub fn valid(self, tick: u64, hour: f64) -> bool {
        let cal = Calendar::at(tick, 0.);
        self.month_start == first_day(cal) * DAY
            && self.now >= self.month_start
            && self.now - self.month_start < DAY * cal.days_in_month() as u64
            && (0.0..1.).contains(&self.fraction)
            && (self.hour() - hour).abs() < 1e-6
    }

    /// Consume at most one fixed simulation step and report the exact
    /// number of whole local minutes due. Both clocks reach the boundary
    /// before the municipal ledger is settled, even under fast-forward.
    pub fn slice(&mut self, tick: u64, acc: &mut f64, remaining: &mut f64) -> (u64, bool) {
        let ticks = MONTH - tick % MONTH;
        let seconds_left = STEP * ticks as f64 - *acc;
        let to_tick = STEP - *acc;
        let end = self.month_start + Calendar::at(tick, 0.).days_in_month() as u64 * DAY;
        let left = (end - self.now) as f64 - self.fraction;
        let rate = left / seconds_left;
        let tick_time = if self.planning {
            to_tick / crate::game::CLOCK
        } else {
            to_tick * rate
        };
        let due = *remaining + 1e-9 >= tick_time;
        let time = remaining.min(tick_time);
        *remaining = (*remaining - time).max(0.);
        let city = if due {
            to_tick
        } else if self.planning {
            time * crate::game::CLOCK
        } else {
            time / rate
        };
        *acc = if due { 0. } else { *acc + city };
        let before = self.now;
        if due && ticks == 1 {
            self.now = end;
            self.month_start = end;
            self.fraction = 0.;
        } else {
            let part = self.fraction + city * rate;
            let n = ((part + 1e-8) as u64).min(end - self.now - 1);
            self.now += n;
            self.fraction = (part - n as f64).clamp(0., 1. - 1e-12);
        }
        (self.now - before, due)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn july_and_a_century_of_months_close_once() {
        let mut c = Clock::start(Calendar::at(0, 0.), 14.5);
        assert_eq!(c.now, 870);
        c.planning = true;
        let mut acc = 0.;
        for tick in 0..2400 * MONTH {
            let mut left = STEP / crate::game::CLOCK;
            assert!(c.slice(tick, &mut acc, &mut left).1);
            assert!(c.valid(tick + 1, c.hour()), "tick {tick} {c:?}");
            if (tick + 1) % MONTH == 0 {
                assert_eq!(c.now, c.month_start);
            }
        }
    }
    #[test]
    fn slow_clock_has_one_minute_seconds_across_frame_rates() {
        for fps in [1, 37, 60, 165, 240] {
            let mut acc = 0.046;
            let mut tick = 351;
            let mut c = Clock::start(Calendar::at(tick, acc), 23.75);
            let start = c.now;
            for _ in 0..fps * 600 {
                let mut time = 1. / fps as f64;
                while time > 1e-12 {
                    if c.slice(tick, &mut acc, &mut time).1 {
                        tick += 1;
                    }
                }
            }
            assert_eq!(c.now, start + 600);
            assert!(c.valid(tick, c.hour()));
        }
    }
}
