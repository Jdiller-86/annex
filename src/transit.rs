//! Only line orders and service choices belong to the city. Paths, catchments
//! and the peak-hour assignment are derived from the current street network.
mod edits;
mod path;
mod service;
#[cfg(test)]
mod tests;
pub use path::Path;
pub use service::Lines;

use crate::city::{City, Service};
use serde::{Deserialize, Serialize};

pub const MAX_LINES: usize = 32;
pub const MAX_STOPS: usize = 32;
pub const NAME_LIMIT: usize = 28;
pub const COLORS: [[u8; 3]; 8] = [
    [54, 205, 243],
    [255, 134, 86],
    [182, 150, 255],
    [251, 204, 76],
    [88, 224, 174],
    [255, 126, 178],
    [158, 223, 87],
    [113, 159, 255],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Bus,
    Metro,
}

impl Mode {
    pub fn service(self) -> Service {
        match self {
            Self::Bus => Service::Bus,
            Self::Metro => Service::Metro,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Bus => "Bus",
            Self::Metro => "Metro",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    Paused,
    Limited,
    Regular,
    Frequent,
}

impl Level {
    /// Departures per direction in the model's peak hour.
    pub fn departures(self) -> u32 {
        match self {
            Self::Paused => 0,
            Self::Limited => 3,
            Self::Regular => 6,
            Self::Frequent => 12,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Paused => "Paused",
            Self::Limited => "20 min",
            Self::Regular => "10 min",
            Self::Frequent => "5 min",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub name: String,
    pub mode: Mode,
    pub color: u8,
    pub level: Level,
    /// Ordered indices into City::sites. Runs in both directions.
    pub stops: Vec<usize>,
}

impl Line {
    pub fn validate(&self, city: &City) -> Result<(), &'static str> {
        if self.name.trim().is_empty()
            || self.name.chars().count() > NAME_LIMIT
            || self.name.chars().any(char::is_control)
        {
            return Err("Enter a line name of 1 to 28 characters");
        }
        if self.color as usize >= COLORS.len() {
            return Err("Choose a line colour");
        }
        self.check_stops(city)
    }

    fn check_stops(&self, city: &City) -> Result<(), &'static str> {
        if !(2..=MAX_STOPS).contains(&self.stops.len()) {
            return Err("Choose 2 to 32 stops");
        }
        for (n, &i) in self.stops.iter().enumerate() {
            let site = city.sites.get(i).ok_or("Missing transit stop")?;
            if site.kind != self.mode.service() {
                return Err("Use stops of the same kind");
            }
            // Opposite kerbs at the same frontage are a single destination.
            // Check all pairs so deleting an intermediate stop stays valid.
            if self.stops[..n].iter().any(|&j| {
                site.parcel
                    .front
                    .distance_squared(city.sites[j].parcel.front)
                    < 1.
            }) {
                return Err("Choose distinct stops on the line");
            }
        }
        Ok(())
    }

    pub fn color_rgb(&self) -> [u8; 3] {
        COLORS[self.color as usize]
    }

    pub fn capacity(&self) -> f32 {
        let seats = match self.mode {
            Mode::Bus => 80,
            Mode::Metro => 650,
        };
        (seats * self.level.departures()) as f32
    }

    /// Stop upkeep is already on the facilities ledger. Charge the line for
    /// running both ways, including turnarounds and dwell time.
    pub fn operating_cost(&self, path: &Path) -> i64 {
        let km = path.length() / 1000.;
        let stops = self.stops.len() as f32;
        let run = match self.mode {
            Mode::Bus => 3. + stops * 1.5 + km * 12.,
            Mode::Metro => 12. + stops * 6. + km * 42.,
        };
        (run * self.level.departures() as f32).round() as i64
    }
}

impl City {
    /// A street can legitimately be missing after a demolition. In that
    /// case the order remains valid and service waits for a repair.
    pub fn validate_lines(&self) -> Result<(), &'static str> {
        if self.transit_lines.len() > MAX_LINES {
            return Err("Too many transit lines");
        }
        for line in &self.transit_lines {
            line.validate(self)?;
        }
        Ok(())
    }

    /// Called immediately after sites.swap_remove, even for a non-transit
    /// facility. The last site may have moved into its slot.
    pub(crate) fn reindex_lines(&mut self, removed: usize) -> &'static str {
        let last = self.sites.len();
        let count = self.transit_lines.len();
        let mut changed = false;
        self.transit_lines.retain_mut(|line| {
            line.stops.retain_mut(|stop| {
                if *stop == removed {
                    changed = true;
                    return false;
                }
                if *stop == last {
                    *stop = removed;
                }
                true
            });
            line.stops.len() >= 2
        });
        match count - self.transit_lines.len() {
            0 if changed => "Stop removed   ·   Lines rerouted",
            0 => "Facility removed",
            1 => "Stop removed   ·   One line closed",
            _ => "Stop removed   ·   Short lines closed",
        }
    }
}
