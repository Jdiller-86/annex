//! Read the map in the same units the simulation uses. The legend stays
//! visible when the selector is closed or a building invokes its own view.
use super::*;
use crate::overlay::{PROVIDER, scale};

fn color([r, g, b, _]: [u8; 4]) -> Color {
    Color::from_rgb(r, g, b)
}

impl Game {
    pub(super) fn legend(&self, p: &Painter, x: f32, y: f32) {
        use Layer::*;
        let s = &self.simulation.stats;
        let layer = self.overlay;
        let title = |caption: &str, value: String, tint| {
            label(p, x, y + 10., caption, 14., PAPER);
            text(
                p,
                pos2(x + 254., y + 10.),
                Align2::RIGHT_CENTER,
                value,
                14.,
                tint,
            );
        };
        let note = |dy, caption: &str| label(p, x, y + dy, caption, 13., SOFT);
        let swatch = |dy, tint, name: &str| {
            tile(p, rect(x, y + dy - 6., 14., 12.), tint);
            label(p, x + 23., y + dy, name, 13., PAPER);
        };
        if layer == None {
            title("Natural colours", "View off".into(), SOFT);
            note(38., "Choose a topic to colour the map.");
            note(59., "Click a plot for the local reading.");
            note(89., "Close this panel to keep the map on.");
            note(111., "Choose Natural to return to the city.");
            return;
        }
        if layer == Zoning {
            title(
                "Developed plots",
                format!(
                    "{} / {}",
                    number(s.developed as u32),
                    number(self.city.lots.len() as u32)
                ),
                GOOD,
            );
            for (i, z) in ZONES.into_iter().enumerate() {
                let x = x + (i % 2) as f32 * 128.;
                let y = y + 38. + (i / 2) as f32 * 23.;
                tile(p, rect(x, y - 6., 14., 12.), zone_color(z));
                label(p, x + 23., y, z.name(), 13., PAPER);
            }
            note(115., "Select a plot to check its density limit.");
            return;
        }
        if let Some(i) = layer.service().and_then(Service::utility) {
            let used = s.supply.demand_units(i);
            let supply = s.supply.capacity[i] as u32;
            let short = s.unmet[i];
            let tint = if short > 0 { RED } else { GOOD };
            title(
                "Need / supply",
                format!("{} / {}", number(used), number(supply)),
                tint,
            );
            gauge(
                p,
                rect(x, y + 22., 254., 5.),
                used as f32 / supply.max(1) as f32,
                tint,
            );
            let status = if short == 0 {
                "No plots are short".into()
            } else {
                format!("{} short on local roads", counted(short, "plot"))
            };
            label(p, x, y + 40., status, 13., tint);
            swatch(60., color(scale(1.)), "Enough for growth (97–100%)");
            swatch(79., color(scale(0.5)), "Partial supply, growth limited");
            swatch(98., color(scale(0.)), "No supply or no road access");
            swatch(
                117.,
                color(PROVIDER),
                ["Generating station", "Water source", "Waste facility"][i],
            );
            return;
        }
        if let Some(channel) = layer.service().and_then(Service::channel) {
            let count = s.low_reach[channel];
            title(
                "Residents with poor access",
                number(count),
                if count > 0 { AMBER } else { GOOD },
            );
            note(33., "Road links and capacity affect cover.");
            swatch(55., color(scale(1.)), "Strong coverage nearby");
            swatch(75., color(scale(0.5)), "Partial coverage");
            swatch(95., color(scale(0.)), "Little or no cover (under 30%)");
            swatch(115., color(PROVIDER), "Connected service building");
            return;
        }
        let (stat, value, good, mid, bad, help) = match layer {
            Traffic => (
                "Busiest road",
                percent(s.peak_traffic),
                "Free flow · up to 50% load",
                "Filling up · about 75%",
                "At or over road capacity",
                "Select a red road to check upgrades.",
            ),
            Value => (
                "Residential value",
                percent(s.value),
                "High · premium building sites",
                "Average land value",
                "Low · harder to attract investment",
                "Services and parks improve value.",
            ),
            Pollution => (
                "Polluted homes",
                number(s.polluted_homes as u32),
                "Clean air",
                "Around the 32% warning level",
                "Heavy smoke near homes",
                "Move dirty works or clean up industry.",
            ),
            Transit => (
                "Resident transit share",
                percent(s.transit_share),
                "Frequent use · 45% or more",
                "Some use · about 22%",
                "No transit trips",
                "Blue marks stops. Press T for lines.",
            ),
            Crime => (
                "Average crime risk",
                percent(s.crime),
                "Low risk",
                "Elevated risk · around 28%",
                "High risk · 55% or more",
                "Jobs and police lower local risk.",
            ),
            Noise => (
                "Noise at homes",
                percent(s.noise),
                "Quiet streets",
                "Busy streets · around 36%",
                "Loud roads or industry",
                "Try quiet hours or reduce traffic.",
            ),
            Wellbeing => (
                "Resident health",
                percent(s.health),
                "Healthy households",
                "At risk · around 50%",
                "Poor health",
                "Check water, smoke and clinic reach.",
            ),
            Skills => (
                "Workforce skills",
                percent(s.skill),
                "Advanced training",
                "Secondary education",
                "Little formal training",
                "Schools build skills over time.",
            ),
            Approval => (
                "City approval",
                percent(s.approval),
                "Satisfied residents",
                "Mixed views · around 50%",
                "Unhappy residents",
                "Check services, taxes and jobs.",
            ),
            _ => unreachable!(),
        };
        title(stat, value, GOLD);
        for i in 0..64 {
            p.rect_filled(
                rect(x + i as f32 * 4., y + 25., 4., 6.),
                0,
                color(scale(1. - i as f32 / 63.)),
            );
        }
        swatch(48., color(scale(1.)), good);
        swatch(69., color(scale(0.5)), mid);
        swatch(90., color(scale(0.)), bad);
        note(116., help);
    }
}
