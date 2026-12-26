//! Plain-language readings from the inspected parcel's simulation values.
use super::*;
use crate::simulation::{ADEQUATE, Conditions, fields::Cell};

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

pub(super) fn coverage(cell: Cell, layer: Layer) -> f32 {
    let service = layer.service().expect("civic or park layer");
    cell.coverage[service.index() - Service::Fire.index()]
}

pub(super) fn weakest_civic(cell: Cell) -> Layer {
    // Prefer schools on a tie, as in the first district guide. A park
    // helps land value but does not contribute to the civic average.
    [Layer::School, Layer::Health, Layer::Fire, Layer::Police]
        .into_iter()
        .min_by(|a, b| coverage(cell, *a).total_cmp(&coverage(cell, *b)))
        .unwrap()
}

pub(super) fn value_advice(c: Conditions, cell: Cell) -> &'static str {
    if !c.access {
        "Reconnect the lot to restore utilities."
    } else if c.supply.iter().any(|&s| s < ADEQUATE) {
        "Restore utilities on these roads."
    } else if c.pollution > 0.32 {
        "Keep factories and power plants away."
    } else if c.traffic > 1. {
        "Ease traffic with transit or an avenue."
    } else if c.value >= 1. {
        "Land value is at its maximum."
    } else if cell.park() < 1. {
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
            Layer::None => {
                "Select a lot   ·   Scroll to zoom   ·   Right drag to orbit   ·   M for map".into()
            }
            Layer::Zoning => "Select a lot to check its zone and density limit".into(),
            Layer::Traffic => format!(
                "Peak load {}   ·   Select a road to check its traffic",
                percent(s.peak_traffic)
            ),
            Layer::Power | Layer::Water | Layer::Waste => {
                let n = s.unmet[self.overlay.service().unwrap().index()];
                let status = if self.city.lots.is_empty() {
                    "No zoned lots".into()
                } else if n == 0 {
                    "All lots supplied".into()
                } else {
                    format!("{} below 97%", counted(n, "lot"))
                };
                format!("{status}   ·   Select a lot to check its road network")
            }
            Layer::Value => {
                "Select a lot to check land value, park access and civic services".into()
            }
            Layer::Pollution => format!(
                "{} near pollution   ·   Keep industry, power and waste away from homes",
                counted(s.polluted_homes, "home")
            ),
            Layer::Transit if !self.city.transit_lines.is_empty() => {
                "Select a lot to check its transit share   ·   T to manage lines".into()
            }
            Layer::Transit => "Pair two bus stops or two metro entrances on connected roads".into(),
            Layer::School | Layer::Health | Layer::Fire | Layer::Police | Layer::Parks => {
                let service = self.overlay.service().unwrap();
                format!(
                    "{} reach {} m   ·   Select a lot for local coverage",
                    service.name(),
                    service.radius()
                )
            }
        }
    }

    pub(super) fn lot_hint(&self, i: usize, cell: Cell) -> String {
        let lot = &self.city.lots[i];
        let c = self.simulation.conditions[i];
        match self.overlay {
            Layer::None | Layer::Zoning => format!(
                "{}   ·   {} density limit   ·   {} m²",
                lot.zone.name(),
                ["", "Low", "Medium", "High"][lot.density as usize],
                (lot.parcel.size.x * lot.parcel.size.y) as u32
            ),
            Layer::Value => format!(
                "Land value {}   ·   Park coverage {}   ·   Civic coverage {}",
                percent(c.value),
                percent(cell.park()),
                percent(c.civic)
            ),
            Layer::Pollution => format!(
                "Pollution {}   ·   Check nearby industry, power and recycling",
                percent(c.pollution)
            ),
            Layer::Traffic if c.access => format!(
                "Street load {}   ·   Select the road to inspect it",
                percent(c.traffic)
            ),
            Layer::Traffic => {
                "No road access   ·   Reconnect this lot to a street or avenue".into()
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
                    "Reconnect this lot to a street"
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
            Layer::School | Layer::Health | Layer::Fire | Layer::Police | Layer::Parks => {
                let service = self.overlay.service().unwrap();
                format!(
                    "{} coverage {}   ·   {} reach {} m",
                    self.overlay.name(),
                    percent(coverage(cell, self.overlay)),
                    service.name(),
                    service.radius()
                )
            }
        }
    }
}
