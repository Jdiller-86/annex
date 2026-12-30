//! Plain-language readings from the inspected parcel's simulation values.
use super::*;
use crate::simulation::{ADEQUATE, Conditions};

pub(super) fn counted(n: usize, noun: &str) -> String {
    let suffix = if n == 1 { "" } else { "s" };
    format!("{} {noun}{suffix}", number(n as u32))
}

pub(super) fn percent(x: f32) -> String {
    format!("{}%", (x * 100.).round() as i32)
}

// A rationed network must never appear to meet the legend's 97% cutoff.
pub(super) fn supply_percent(x: f32) -> String {
    if x < ADEQUATE && (x * 100.).round() >= ADEQUATE * 100. {
        format!("<{}", percent(ADEQUATE))
    } else {
        percent(x)
    }
}

pub(super) fn coverage(cell: Conditions, layer: Layer) -> f32 {
    let service = layer.service().expect("civic or park layer");
    cell.reach(service)
}

pub(super) fn weakest_civic(cell: Conditions) -> Layer {
    // Prefer schools on a tie, as in the first district guide. A park
    // helps land value but does not contribute to the civic average.
    [Layer::School, Layer::Health, Layer::Fire, Layer::Police]
        .into_iter()
        .min_by(|a, b| coverage(cell, *a).total_cmp(&coverage(cell, *b)))
        .unwrap()
}

pub(super) fn value_advice(c: Conditions) -> &'static str {
    if !c.access {
        "Reconnect the plot to restore utilities."
    } else if c.supply.iter().any(|&s| s < ADEQUATE) {
        "Restore utilities on these roads."
    } else if c.pollution > 0.32 {
        "Keep factories and power plants away."
    } else if c.traffic > 1. {
        "Ease traffic with transit or an avenue."
    } else if c.value >= 1. {
        "Land value is at its maximum."
    } else if c.coverage[4] < 1. {
        "A nearby park raises land value."
    } else if c.civic < 1. {
        "Improve the weakest civic service."
    } else {
        "Parks and civic services at full reach."
    }
}

impl Game {
    /// Replace generic camera controls with a way to read the chosen map.
    pub(super) fn inspect_hint(&self) -> String {
        let s = &self.simulation.stats;
        match self.overlay {
            Layer::None => "Click a building, plot or road to see how it is doing".into(),
            Layer::Zoning => "Select a plot to check its zone and density limit".into(),
            Layer::Work => {
                "Link homes to workplaces   ·   Times estimate travel to job centres on clear roads"
                    .into()
            }
            Layer::Growth => {
                "Green plots are ready   ·   Select any plot to see what it needs next".into()
            }
            Layer::Traffic => format!(
                "Peak load {}   ·   Select a road to check its traffic",
                percent(s.peak_traffic)
            ),
            Layer::Power | Layer::Water | Layer::Waste => {
                let n = s.unmet[self.overlay.service().unwrap().index()];
                let status = if self.city.lots.is_empty() {
                    "No zoned plots".into()
                } else if n == 0 {
                    "All plots supplied".into()
                } else {
                    format!("{} below 97%", counted(n, "plot"))
                };
                format!("{status}   ·   Select a plot to check its road network")
            }
            Layer::Value => {
                "Select a plot to check land value, park access and civic services".into()
            }
            Layer::Pollution => format!(
                "{} near pollution   ·   Keep industry, power and waste away from homes",
                counted(s.polluted_homes, "home")
            ),
            Layer::Approval => {
                "Select a home to see how services, taxes and living conditions affect residents"
                    .into()
            }
            Layer::Crime => {
                "Check policing, noise and the balance between jobs and residents".into()
            }
            Layer::Noise => {
                "Traffic, works and pollution create noise. Try quiet hours or transit.".into()
            }
            Layer::Wellbeing => {
                "Clinics and parks help. Pollution, noise and utility cuts hurt health.".into()
            }
            Layer::Skills => {
                "Schools teach over time. High schools and colleges train professionals.".into()
            }
            Layer::Transit if !self.city.transit_lines.is_empty() => {
                "Select a plot to check its transit share   ·   T to manage lines".into()
            }
            Layer::Transit => "Pair two bus stops or two metro entrances on connected roads".into(),
            Layer::School
            | Layer::Health
            | Layer::Fire
            | Layer::Police
            | Layer::Parks
            | Layer::College
            | Layer::HighSchool
            | Layer::Culture => {
                let service = self.overlay.service().unwrap();
                format!(
                    "{} reach {} m   ·   Select a plot for local coverage",
                    service.name(),
                    service.radius()
                )
            }
        }
    }

    pub(super) fn lot_hint(&self, i: usize) -> String {
        let lot = &self.city.lots[i];
        let c = self.simulation.conditions[i];
        match self.overlay {
            Layer::None | Layer::Zoning => format!(
                "{}   ·   {} density limit   ·   {} m²",
                lot.zone.name(),
                ["", "Low", "Medium", "High"][lot.density as usize],
                (lot.parcel.size.x * lot.parcel.size.y) as u32
            ),
            Layer::Growth => self.simulation.development_hint(&self.city, i).into(),
            Layer::Work => {
                let network = &self.simulation.network;
                let Some(access) = network.lots[i] else {
                    return "Reconnect this plot to a street or avenue".into();
                };
                let area = network.work.areas[access.component];
                let action = if c.work.separated > 0. {
                    if lot.zone == Zone::Housing {
                        "Link to jobs".to_owned()
                    } else {
                        "Link to homes".to_owned()
                    }
                } else if lot.zone == Zone::Housing {
                    format!("{} jobs within 5 min", number(c.work.nearby))
                } else {
                    let gap = area.jobs as i64 - area.workers() as i64;
                    if gap > 0 {
                        format!("{} more workers needed", number(gap as u32))
                    } else {
                        "Local workforce available".into()
                    }
                };
                format!(
                    "These roads   ·   {} workers   ·   {} jobs   ·   {action}",
                    number(area.workers()),
                    number(area.jobs)
                )
            }
            Layer::Value => format!(
                "Land value {}   ·   Park coverage {}   ·   Civic coverage {}",
                percent(c.value),
                percent(c.coverage[4]),
                percent(c.civic)
            ),
            Layer::Pollution => format!(
                "Pollution {}   ·   Check nearby industry, power and recycling",
                percent(c.pollution)
            ),
            Layer::Approval | Layer::Skills | Layer::Wellbeing
                if lot.zone != Zone::Housing || lot.occupied == 0 =>
            {
                "Select an occupied home to see its residents' results".into()
            }
            #[cfg(feature = "households")]
            Layer::Approval if lot.projects[2] > 0 => format!(
                "Approval {}   ·   Local projects +{} pts   ·   Safety {}",
                percent(c.approval),
                lot.projects[2],
                percent(c.safety)
            ),
            #[cfg(feature = "households")]
            Layer::Skills if lot.projects[1] > 0 => format!(
                "Skills {}%   ·   Training {}   ·   Local projects +{} pts",
                lot.skill,
                percent(c.training),
                lot.projects[1]
            ),
            #[cfg(feature = "households")]
            Layer::Wellbeing if lot.projects[0] > 0 => format!(
                "Health {}   ·   Local projects +{} pts   ·   Clinic coverage {}",
                percent(c.health),
                lot.projects[0],
                percent(c.coverage[2])
            ),
            Layer::Approval => format!(
                "Approval {}   ·   Health {}   ·   Fire safety {}   ·   Noise {}",
                percent(c.approval),
                percent(c.health),
                percent(c.safety),
                percent(c.noise)
            ),
            Layer::Crime => format!(
                "Crime risk {}   ·   Police coverage {}",
                percent(c.crime),
                percent(c.coverage[1])
            ),
            Layer::Noise => format!(
                "Noise {}   ·   Street load {}   ·   Pollution {}",
                percent(c.noise),
                percent(c.traffic),
                percent(c.pollution)
            ),
            Layer::Wellbeing => format!(
                "Health {}   ·   Clinic coverage {}   ·   Pollution {}",
                percent(c.health),
                percent(c.coverage[2]),
                percent(c.pollution)
            ),
            Layer::Skills => format!(
                "Skills {}%   ·   Local training {}   ·   High school {}   ·   College {}",
                lot.skill,
                percent(c.training),
                percent(c.coverage[5]),
                percent(c.coverage[6])
            ),
            Layer::Traffic if c.access => format!(
                "Street load {}   ·   Select the road to inspect it",
                percent(c.traffic)
            ),
            Layer::Traffic => {
                "No road access   ·   Reconnect this plot to a street or avenue".into()
            }
            Layer::Transit if !self.city.transit_lines.is_empty() => format!(
                "Transit share {}   ·   T to inspect nearby lines",
                percent(c.transit)
            ),
            Layer::Transit => format!(
                "Transit share {}   ·   Pair stops of the same kind on connected roads",
                percent(c.transit)
            ),
            Layer::Power | Layer::Water | Layer::Waste => {
                let i = self.overlay.service().unwrap().index();
                let ratio = c.supply[i];
                let action = if !c.access {
                    "Reconnect this plot to a street"
                } else if ratio < ADEQUATE {
                    "Add capacity on this road network"
                } else {
                    "This road network has enough capacity"
                };
                format!(
                    "{}   ·   {} supplied   ·   {action}",
                    self.overlay.name(),
                    supply_percent(ratio)
                )
            }
            Layer::School
            | Layer::Health
            | Layer::Fire
            | Layer::Police
            | Layer::Parks
            | Layer::College
            | Layer::HighSchool
            | Layer::Culture => {
                let service = self.overlay.service().unwrap();
                format!(
                    "{} coverage {}   ·   {} reach {} m",
                    self.overlay.name(),
                    percent(coverage(c, self.overlay)),
                    service.name(),
                    service.radius()
                )
            }
        }
    }
}
