//! Read the map in the same units the simulation uses. The legend stays
//! visible when the selector is closed or a building invokes its own view.
use super::*;
use crate::overlay::{PROVIDER, scale};

fn color([r, g, b, _]: [u8; 4]) -> Color {
    Color::from_rgb(r, g, b)
}

impl Game {
    /// A provider is easy to lose against the area it serves, especially a
    /// small school on a whole-town view. Only mark the service in focus.
    pub(super) fn provider_markers(&mut self, ui: &mut Ui, screen: Rect) {
        use problems::Trouble;
        let layer = self.overlay;
        let Some(service) = layer.service() else {
            return;
        };
        if layer == Layer::Transit
            || !matches!(self.tools.pane, Pane::None | Pane::Data)
            || !matches!(self.tools.current, Tool::Inspect | Tool::Place(_))
        {
            return;
        }
        let icon = match layer {
            Layer::Power => Some(Trouble::Power),
            Layer::Water => Some(Trouble::Water),
            Layer::Waste => Some(Trouble::Waste),
            Layer::Fire => Some(Trouble::Fire),
            Layer::Police => Some(Trouble::Police),
            Layer::Health => Some(Trouble::Health),
            Layer::School | Layer::HighSchool | Layer::College => Some(Trouble::School),
            _ => None,
        };
        let inspect = self.tools.current == Tool::Inspect;
        let size = (screen.size() * self.tools.pixels).round();
        let view = self.view([size.x as u32, size.y as u32]);
        let p = ui.painter().clone();
        let mut taken = Vec::<Rect>::new();
        let mut sites: Vec<_> = self
            .city
            .sites
            .iter()
            .enumerate()
            .filter(|&(i, s)| layer.provider(s.kind) && self.tools.moving != Some(i))
            .filter_map(|(i, s)| {
                let at = self.land.ground(s.parcel.pos);
                if at.distance(view.target) > self.camera.distance * 1.9 {
                    return None;
                }
                let tip = problems::project(view.vp, view.near, screen, at)?;
                let load = self.simulation.civic.loads[i];
                let offline = self.simulation.network.sites[i].is_none();
                let full = load.capacity > 0 && load.people > load.capacity as f32;
                let selected = self
                    .tools
                    .selected
                    .is_some_and(|p| s.parcel.contains(p, 1.5));
                Some((i, tip, selected, offline, full))
            })
            .collect();
        // Keep a problem or the current selection on top of a tight group.
        sites.sort_by_key(|&(_, _, chosen, off, full)| (!chosen, !off, !full));
        for (i, center, selected, offline, full) in sites {
            let site = &self.city.sites[i];
            let load = self.simulation.civic.loads[i];
            // Keep the hit target over the provider, never one row of homes
            // up the map. Scale to the projected plot at district zoom.
            let width = site.kind.footprint().min_element() * screen.height()
                / (self.camera.distance * 2. * 24.5f32.to_radians().tan());
            let r = (width * 0.35).clamp(6.5, if inspect { 13. } else { 9. });
            let plate = Rect::from_center_size(center, vec2(2., 2.) * (r + 1.5));
            let free = |a: Rect| {
                screen.contains_rect(a)
                    && self
                        .tools
                        .blocks
                        .iter()
                        .chain(&taken)
                        .all(|b| !b.intersects(a))
            };
            if !free(plate) {
                continue;
            }
            let response = inspect
                .then(|| ui.interact(plate, ui.scope_id().with(("provider", i)), Sense::click()));
            let hot = response.as_ref().is_some_and(|r| r.hovered());
            let tint = if offline {
                RED
            } else if full {
                AMBER
            } else {
                color(PROVIDER)
            };
            p.circle_filled(center, r + 1.5, INK);
            p.circle_filled(center, r, if hot || selected { PAPER } else { tint });
            if let Some(kind) = icon {
                problems::glyph(&p, center, kind, r / 13., INK);
            } else if layer == Layer::Parks {
                p.line_segment([center, center + vec2(0., 0.65 * r)], Stroke::new(2., INK));
                p.circle_filled(center - vec2(0., 0.18 * r), 0.45 * r, INK);
            } else {
                // Open book for libraries and museums.
                for side in [-1., 1.] {
                    p.rect_filled(
                        Rect::from_center_size(
                            center + vec2(0.32 * r * side, 0.),
                            vec2(0.54 * r, 0.83 * r),
                        ),
                        1.,
                        INK,
                    );
                }
            }
            let Some(response) = response else {
                taken.push(plate);
                continue;
            };
            let reading = if offline {
                "No road".to_string()
            } else if let Some(k) = service.utility() {
                format!(
                    "{} units",
                    number(self.city.council.yield_for(site.kind)[k])
                )
            } else if load.capacity > 0 {
                let use_rate = load.people / load.capacity as f32;
                if full {
                    format!(
                        "{} over capacity",
                        number((load.people - load.capacity as f32).ceil() as u32)
                    )
                } else {
                    format!("{} full", percent(use_rate))
                }
            } else {
                format!("{} m", site.kind.radius())
            };
            let caption = if !selected && !hot && !offline && !full {
                None
            } else {
                Some(p.layout_no_wrap(reading.clone(), FontId::proportional(12.), PAPER))
            };
            if let Some(g) = caption {
                let label =
                    Rect::from_center_size(center - vec2(0., r + 12.), g.size() + vec2(12., 5.));
                if free(label) {
                    p.rect_filled(label, 3., tint);
                    p.rect_filled(label.shrink(1.), 2., INK);
                    p.galley(label.center() - g.size() * 0.5, g, PAPER);
                    taken.push(label);
                }
            }
            self.tools.blocks.push(plate);
            if response.clicked() {
                self.tools.problem = None;
                self.problems.open = None;
                self.tools.selected = Some(site.parcel.pos);
            }
            let metric = if offline {
                "Reconnect the road to restore service".to_string()
            } else if load.capacity > 0 {
                format!(
                    "Serving {} residents with capacity for {}",
                    number(load.people.round() as u32),
                    number(load.capacity)
                )
            } else if service.utility().is_some() {
                format!("{} supplied   {reading}", layer.name())
            } else {
                format!("Reach   {reading}")
            };
            response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!(
                    "{}    {}/mo\n{}\nClick to inspect or move",
                    site.kind.name(),
                    money(self.city.council.upkeep(site.kind)),
                    metric
                ));
        }
    }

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
        if layer == Traffic
            && let Some(q) = &self.tools.trace
        {
            use crate::overlay::{CORRIDOR, DESTINATION, ORIGIN, SELECTED};
            title(
                "Peak commutes",
                format!("{} / h", number(q.trips.commute.round() as u32)),
                PAPER,
            );
            note(
                33.,
                if q.trips.commute < 0.5 {
                    "No commuter route uses this link."
                } else {
                    "Routes end at employment hubs."
                },
            );
            swatch(55., color(SELECTED), "Selected road segment");
            swatch(75., color(CORRIDOR), "Routes through this segment");
            swatch(95., color(ORIGIN), "Homes sending commuters");
            swatch(115., color(DESTINATION), "Job areas receiving commuters");
            return;
        }
        if layer == Growth {
            use crate::simulation::Potential;
            let ready = (0..self.city.lots.len())
                .filter(|&i| self.simulation.development(&self.city, i).0 == Potential::Ready)
                .count();
            title("Plots ready to grow", number(ready as u32), GOOD);
            note(33., "Select a plot for its next step.");
            swatch(55., color(scale(1.)), "Ready to build or upgrade");
            swatch(75., color(scale(0.5)), "Building or recently completed");
            swatch(95., color(PROVIDER), "At the zoning limit");
            swatch(115., color(scale(0.)), "Blocked · select for the cause");
            return;
        }
        if layer == Work {
            let lost = self.simulation.network.work.separated;
            title(
                "Jobs cut off by roads",
                number(lost),
                if lost > 0 { RED } else { GOOD },
            );
            note(33., "Join red and blue areas by road.");
            swatch(55., color(scale(0.)), "Homes need a link to jobs");
            swatch(75., color(PROVIDER), "Jobs need a link to homes");
            swatch(95., color(scale(0.5)), "Long trips or a local shortage");
            swatch(115., color(scale(1.)), "Good job and worker access");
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
                if used == 0 && supply == 0 {
                    "No current demand or supply".into()
                } else {
                    format!(
                        "{} units to spare citywide",
                        number(supply.saturating_sub(used))
                    )
                }
            } else {
                if supply >= used {
                    format!("{} short · check road links", counted(short, "plot"))
                } else {
                    format!(
                        "{} short · add {} units",
                        counted(short, "plot"),
                        number(used - supply)
                    )
                }
            };
            label(p, x, y + 40., status, 13., tint);
            swatch(60., color(scale(1.)), "Enough for growth (97–100%)");
            swatch(79., color(scale(0.5)), "Partial supply, growth limited");
            swatch(98., color(scale(0.)), "No supply or no road access");
            swatch(
                117.,
                color(PROVIDER),
                [
                    "Power plant · click for output",
                    "Water source · click for output",
                    "Waste site · click for output",
                ][i],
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
            let (people, seats) = self
                .city
                .sites
                .iter()
                .enumerate()
                .filter(|&(i, s)| {
                    layer.provider(s.kind) && self.simulation.network.sites[i].is_some()
                })
                .map(|(i, _)| self.simulation.civic.loads[i])
                .fold((0f32, 0u64), |(people, cap), l| {
                    (people + l.people, cap + u64::from(l.capacity))
                });
            if seats > 0 {
                note(
                    33.,
                    &format!(
                        "Serving {} · capacity {}",
                        number(people.round() as u32),
                        number(seats.min(u64::from(u32::MAX)) as u32)
                    ),
                );
            } else {
                note(33., "Road access and distance affect reach.");
            }
            swatch(55., color(scale(1.)), "Strong coverage nearby");
            swatch(75., color(scale(0.5)), "Partial coverage");
            swatch(95., color(scale(0.)), "Little or no cover (under 30%)");
            swatch(
                115.,
                color(PROVIDER),
                "Blue pin · select a service building",
            );
            return;
        }
        let (stat, value, good, mid, bad, help) = match layer {
            Traffic => (
                "Busiest road",
                percent(s.peak_traffic),
                "Free flow · up to 50% load",
                "Filling up · about 75%",
                "At or over road capacity",
                "Select a road and trace its trips.",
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
