//! The calendar is a view of the city's monthly clock. No extra ticks, random
//! stream or per-lot state are needed to reconstruct it when loading a save.
use crate::{
    land::{hash, random, smooth},
    simulation::{MONTH, STEP},
};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub const ALL: [Self; 4] = [Self::Spring, Self::Summer, Self::Autumn, Self::Winter];

    pub fn name(self) -> &'static str {
        match self {
            Self::Spring => "Spring",
            Self::Summer => "Summer",
            Self::Autumn => "Autumn",
            Self::Winter => "Winter",
        }
    }

    fn weights(self) -> Vec3 {
        match self {
            Self::Spring => Vec3::X,
            Self::Summer => Vec3::ZERO,
            Self::Autumn => Vec3::Y,
            Self::Winter => Vec3::Z,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weather {
    Clear,
    Cloudy,
    Fog,
    Rain,
    Storm,
    Snow,
}

impl Weather {
    pub const ALL: [Self; 6] = [
        Self::Clear,
        Self::Cloudy,
        Self::Fog,
        Self::Rain,
        Self::Storm,
        Self::Snow,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Cloudy => "Cloudy",
            Self::Fog => "Fog",
            Self::Rain => "Rain",
            Self::Storm => "Storm",
            Self::Snow => "Snow",
        }
    }

    pub fn conditions(self) -> Conditions {
        // Additional cloud, liquid and solid precipitation, squall, ground mist.
        let (cloud, rain, snow, storm, fog) = match self {
            Self::Clear => (0., 0., 0., 0., 0.),
            Self::Cloudy => (0.59, 0., 0., 0., 0.055),
            Self::Fog => (0.69, 0., 0., 0., 1.),
            Self::Rain => (0.84, 0.65, 0., 0., 0.16),
            Self::Storm => (1., 1., 0., 1., 0.26),
            Self::Snow => (0.81, 0., 1., 0., 0.32),
        };
        Conditions {
            season: Vec3::ZERO,
            cloud,
            rain,
            snow,
            storm,
            fog,
            wet: (rain * 1.35_f32).min(1.),
            pack: snow,
        }
    }
}

/// Only explicit overrides are stored in v1. Each axis can follow independently.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Season>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weather: Option<Weather>,
}

impl Settings {
    pub fn automatic(&self) -> bool {
        *self == Self::default()
    }

    pub fn forecast(self, seed: u32, index: u64) -> (Season, Weather) {
        let season = self.season.unwrap_or_else(|| calendar_season(month(index)));
        let weather = self.weather.unwrap_or_else(|| {
            if index == 0 {
                return Weather::Clear;
            }
            // One reproducible prevailing front per fiscal month, including
            // the high bits of the tick count in very old save files.
            let key = hash(index as u32) ^ (index >> 32) as u32;
            let roll = random(seed ^ key ^ 0x48cd_2b3b);
            let cutoffs = match season {
                Season::Spring => [0.31, 0.53, 0.62, 0.94],
                Season::Summer => [0.56, 0.76, 0.80, 0.92],
                Season::Autumn => [0.29, 0.52, 0.68, 0.92],
                Season::Winter => [0.25, 0.46, 0.56, 1.],
            };
            match cutoffs.partition_point(|&p| p <= roll) {
                0 => Weather::Clear,
                1 => Weather::Cloudy,
                2 => Weather::Fog,
                _ if season == Season::Winter => Weather::Snow,
                3 => Weather::Rain,
                _ => Weather::Storm,
            }
        });
        (season, weather)
    }

    fn sample(self, seed: u32, date: Calendar) -> Conditions {
        // Interpolate between the two nearest mid-month samples. Terrain
        // colours turn slowly. The leading edge of a front moves faster.
        let (a, t) = if date.phase < 0.5 && date.index > 0 {
            (date.index - 1, date.phase)
        } else {
            (date.index, date.phase - 1.)
        };
        let (sa, wa) = self.forecast(seed, a);
        let (sb, wb) = self.forecast(seed, a + 1);
        let left = wa.conditions();
        let right = wb.conditions();
        let mut sky = left.lerp(right, smooth(-0.23, 0.23, t));
        sky.season = sa.weights().lerp(sb.weights(), smooth(-0.5, 0.5, t));
        // Rain beads on the road before it pools, then takes longer to dry.
        let dry = if left.wet > right.wet { 0.5 } else { 0.26 };
        sky.wet = left.wet + (right.wet - left.wet) * smooth(-0.16, dry, t);
        let snow = left.snow + (right.snow - left.snow) * smooth(-0.08, 0.47, t);
        sky.pack = snow.max(0.84 * smooth(0.08, 0.94, sky.season.z));
        sky
    }
}

// An omitted CLI option preserves the loaded preference. Explicit "auto"
// clears a saved pin. Captures and benchmarks start with the original look.
#[derive(Clone, Copy)]
pub struct Overrides {
    season: Option<Option<Season>>,
    weather: Option<Option<Weather>>,
}

impl Overrides {
    pub fn parse(args: &[String], reference: bool) -> Result<Self, &'static str> {
        let mut result = Self {
            season: reference.then_some(Some(Season::Summer)),
            weather: reference.then_some(Some(Weather::Clear)),
        };
        for (i, arg) in args.iter().enumerate() {
            let value = || args.get(i + 1).map(|s| s.to_ascii_lowercase());
            match arg.as_str() {
                "--season" => {
                    result.season = Some(match value().as_deref() {
                        Some("auto") => None,
                        Some("spring") => Some(Season::Spring),
                        Some("summer") => Some(Season::Summer),
                        Some("autumn" | "fall") => Some(Season::Autumn),
                        Some("winter") => Some(Season::Winter),
                        _ => return Err("Choose --season auto, spring, summer, autumn or winter."),
                    });
                }
                "--weather" => {
                    result.weather = Some(match value().as_deref() {
                        Some("auto") => None,
                        Some("clear") => Some(Weather::Clear),
                        Some("cloudy") => Some(Weather::Cloudy),
                        Some("fog") => Some(Weather::Fog),
                        Some("rain") => Some(Weather::Rain),
                        Some("storm") => Some(Weather::Storm),
                        Some("snow") => Some(Weather::Snow),
                        _ => {
                            return Err(
                                "Choose --weather auto, clear, cloudy, fog, rain, storm or snow.",
                            );
                        }
                    });
                }
                _ => {}
            }
        }
        Ok(result)
    }

    pub fn apply(self, saved: Settings) -> Climate {
        Climate::new(Settings {
            season: self.season.unwrap_or(saved.season),
            weather: self.weather.unwrap_or(saved.weather),
        })
    }
}

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

// The first settlement opens on 1 July, at the height of summer. The
// municipal accounts still count from month 1 and settle every MONTH ticks.
pub fn month(index: u64) -> usize {
    ((index + 6) % 12) as usize
}

pub fn calendar_season(month: usize) -> Season {
    match month {
        2..=4 => Season::Spring,
        5..=7 => Season::Summer,
        8..=10 => Season::Autumn,
        _ => Season::Winter,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Calendar {
    pub index: u64,
    pub phase: f32,
}

impl Calendar {
    pub fn at(tick: u64, fraction: f64) -> Self {
        Self {
            index: tick / MONTH,
            phase: (((tick % MONTH) as f64 + fraction / STEP) / MONTH as f64) as f32,
        }
    }

    pub fn year(self) -> u64 {
        (self.index + 6) / 12 + 1
    }

    pub fn days_in_month(self) -> u32 {
        let year = self.year();
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        match month(self.index) {
            1 => {
                if leap {
                    29
                } else {
                    28
                }
            }
            3 | 5 | 8 | 10 => 30,
            _ => 31,
        }
    }

    pub fn day(self) -> u32 {
        let days = self.days_in_month();
        (1 + (self.phase * days as f32) as u32).min(days)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conditions {
    /// Spring, autumn and winter weights. The remainder is summer.
    pub season: Vec3,
    pub cloud: f32,
    pub rain: f32,
    pub snow: f32,
    pub storm: f32,
    pub fog: f32,
    pub wet: f32,
    pub pack: f32,
}

impl Conditions {
    fn lerp(self, other: Self, t: f32) -> Self {
        let mix = |a, b| a + (b - a) * t;
        Self {
            season: self.season.lerp(other.season, t),
            cloud: mix(self.cloud, other.cloud),
            rain: mix(self.rain, other.rain),
            snow: mix(self.snow, other.snow),
            storm: mix(self.storm, other.storm),
            fog: mix(self.fog, other.fog),
            wet: mix(self.wet, other.wet),
            pack: mix(self.pack, other.pack),
        }
    }

    pub fn temperature(self, hour: f64) -> i32 {
        let afternoon = ((hour - 15.) * std::f64::consts::TAU / 24.).cos() as f32;
        let clear = 21. - self.season.dot(Vec3::new(10., 12., 24.));
        let mild = clear + afternoon * (5. - self.cloud * 3.) - self.cloud * 2.6;
        let cold = mild.min(-1. + afternoon);
        let air = mild + self.snow * (cold - mild);
        (air + smooth(0., 0.65, self.rain) * (air.max(3.) - air)).round() as i32
    }
}

pub struct Climate {
    pub settings: Settings,
    // Manual changes also work while paused. Never serialize a partial fade.
    fade: Option<(Conditions, f32)>,
}

impl Climate {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            fade: None,
        }
    }

    pub fn select(&mut self, settings: Settings, seed: u32, date: Calendar) {
        if settings != self.settings {
            self.fade = Some((self.conditions(seed, date), 0.));
            self.settings = settings;
        }
    }

    pub fn tick(&mut self, seconds: f32) {
        if let Some((_, elapsed)) = &mut self.fade {
            *elapsed += seconds;
            if *elapsed >= 3. {
                self.fade = None;
            }
        }
    }

    pub fn conditions(&self, seed: u32, date: Calendar) -> Conditions {
        let target = self.settings.sample(seed, date);
        let Some((from, elapsed)) = self.fade else {
            return target;
        };
        let mut sky = from.lerp(target, smooth(0., 1.8, elapsed));
        let settled = smooth(0., 3., elapsed);
        sky.wet = from.wet + (target.wet - from.wet) * settled;
        sky.pack = from.pack + (target.pack - from.pack) * settled;
        sky
    }
}

#[cfg(test)]
mod offscreen;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::DEFAULT_SEED;

    #[test]
    fn calendar_tracks_month_rollovers_fractional_ticks_and_leap_years() {
        let start = Calendar::at(0, 0.);
        assert_eq!((start.year(), month(start.index), start.day()), (1, 6, 1));
        let new_year = Calendar::at(6 * MONTH, 0.);
        assert_eq!(
            (new_year.year(), month(new_year.index), new_year.day()),
            (2, 0, 1)
        );
        let february = |year| Calendar::at((year * 12 - 16) * MONTH - 1, STEP * 0.999);
        for (year, days) in [(2, 28), (4, 29), (100, 28), (400, 29)] {
            let d = february(year);
            assert_eq!((d.year(), month(d.index), d.day()), (year, 1, days));
        }
        assert_eq!(Calendar::at(4, 0.05).phase, 0.045);
        assert_eq!(Calendar::at(1_000_000_000_000, 0.05).phase, 0.005);
    }

    #[test]
    fn forecast_follows_the_seed_and_the_selected_season() {
        let forecast = |seed| {
            (0..120)
                .map(|m| Settings::default().forecast(seed, m))
                .collect::<Vec<_>>()
        };
        let original = forecast(DEFAULT_SEED);
        assert_eq!(original, forecast(DEFAULT_SEED));
        assert_ne!(original, forecast(DEFAULT_SEED + 1));
        assert_eq!(original[0], (Season::Summer, Weather::Clear));
        for w in Weather::ALL {
            assert!(original.iter().any(|&(_, v)| v == w), "{w:?}");
        }
        for (season, weather) in original {
            match weather {
                Weather::Snow => assert_eq!(season, Season::Winter),
                Weather::Rain | Weather::Storm => assert_ne!(season, Season::Winter),
                _ => {}
            }
        }
        let summer = Settings {
            season: Some(Season::Summer),
            weather: None,
        };
        assert!((0..120).all(|m| summer.forecast(0, m).1 != Weather::Snow));
    }

    #[test]
    fn weather_and_ground_are_continuous_at_fronts_and_calendar_boundaries() {
        let settings = Settings::default();
        let sample = |index, phase| settings.sample(DEFAULT_SEED, Calendar { index, phase });
        for i in 0..200 {
            assert_eq!(sample(i, 1.), sample(i + 1, 0.));
            let left = sample(i, 0.49999);
            let right = sample(i, 0.5);
            assert!(left.season.distance(right.season) < 0.00001);
            assert!((left.cloud - right.cloud).abs() < 0.00001);
            assert!((left.wet - right.wet).abs() < 0.00001);
            assert!((left.pack - right.pack).abs() < 0.00001);
            let (season, weather) = settings.forecast(DEFAULT_SEED, i);
            assert_eq!(right.season, season.weights());
            assert_eq!(right.cloud, weather.conditions().cloud);
        }
    }

    #[test]
    fn interrupted_switches_start_where_the_previous_fade_left_off() {
        let mut c = Climate::new(Settings::default());
        let date = Calendar::at(0, 0.);
        let at = |climate: &Climate| climate.conditions(42, date);
        let snow = Settings {
            season: Some(Season::Winter),
            weather: Some(Weather::Snow),
        };
        c.select(snow, 42, date);
        assert_eq!(at(&c), Weather::Clear.conditions());
        c.tick(1.);
        let part = at(&c);
        assert!(part.snow > part.pack && part.pack > 0.);
        c.select(Settings::default(), 42, date);
        assert_eq!(at(&c), part);
        c.tick(3.);
        assert_eq!(at(&c), Weather::Clear.conditions());
    }

    #[test]
    fn cli_preserves_unspecified_pins_and_can_reset_either_axis() {
        let saved = Settings {
            season: Some(Season::Winter),
            weather: Some(Weather::Fog),
        };
        let parse = |arg: &str, reference| {
            let args = arg
                .split_ascii_whitespace()
                .map(String::from)
                .collect::<Vec<_>>();
            Overrides::parse(&args, reference).map(|o| o.apply(saved).settings)
        };
        assert_eq!(parse("", false), Ok(saved));
        assert_eq!(
            parse("", true),
            Ok(Settings {
                season: Some(Season::Summer),
                weather: Some(Weather::Clear)
            })
        );
        assert_eq!(
            parse("--weather AUTO", false),
            Ok(Settings {
                weather: None,
                ..saved
            })
        );
        assert_eq!(
            parse("--season fall --weather storm", true),
            Ok(Settings {
                season: Some(Season::Autumn),
                weather: Some(Weather::Storm)
            })
        );
        assert_eq!(
            parse("--season auto --weather auto", true),
            Ok(Settings::default())
        );
        for bad in [
            "--season",
            "--weather",
            "--weather ice",
            "--season --weather fog",
        ] {
            assert!(parse(bad, false).is_err());
        }
    }
}
