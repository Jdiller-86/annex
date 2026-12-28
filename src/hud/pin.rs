//! An alert points to the specific frontage or road behind its statistic.
//! Use egui points for the label and the same projection as the picker.
use super::*;
use crate::{
    simulation::{ADEQUATE, fields},
    tools::Problem,
};

fn clear_marker(screen: Rect, blocks: &[Rect], mark: Pos2) -> bool {
    let marker = Rect::from_center_size(mark, vec2(24., 24.));
    screen.contains_rect(marker) && !blocks.iter().any(|r| r.intersects(marker))
}

// Prefer the original position above the marker. Near an edge, slide the
// card along that edge or put it on a different side of the same parcel.
pub(super) fn pin_rect(
    screen: Rect,
    blocks: &[Rect],
    mark: Pos2,
    size: egui::Vec2,
) -> Option<Rect> {
    let available = screen.shrink(8.);
    if !clear_marker(screen, blocks, mark) {
        return None;
    }
    let centers = available.shrink2(size * 0.5);
    if !centers.is_positive() {
        return None;
    }
    let vertical = vec2(0., size.y * 0.5 + 39.5);
    let horizontal = vec2(size.x * 0.5 + 32., 0.);
    // A narrow strip between a panel and the screen edge can fit the
    // leader but not the card. Let it sit just beside that panel.
    let beside_panel = blocks
        .iter()
        .filter(|r| r.expand(size.y).contains(mark))
        .flat_map(|r| {
            let dx = size.x * 0.5 + 8.;
            [pos2(r.left() - dx, mark.y), pos2(r.right() + dx, mark.y)]
        });
    // A wide toolbar can leave only a shallow strip above or below it.
    // Slide a horizontal callout along its edge while keeping its leader
    // and the original map position clear of every control.
    let beside_bar = blocks
        .iter()
        .filter(|r| r.expand2(size).contains(mark))
        .flat_map(|r| {
            let dy = size.y * 0.5 + 8.;
            [r.top() - dy, r.bottom() + dy]
                .into_iter()
                .flat_map(move |y| {
                    [
                        pos2(mark.x - horizontal.x, y),
                        pos2(mark.x + horizontal.x, y),
                    ]
                })
        });
    [-vertical, vertical, horizontal, -horizontal]
        .into_iter()
        .map(|offset| mark + offset)
        .chain(beside_panel)
        .chain(beside_bar)
        .map(|center| Rect::from_center_size(centers.clamp(center), size))
        .find(|card| {
            let leader = Rect::from_two_pos(card.clamp(mark), mark);
            !card.expand(22.).contains(mark)
                && !blocks
                    .iter()
                    .any(|r| r.expand(5.).intersects(*card) || r.intersects(leader))
        })
}

impl Game {
    pub(super) fn map_point(&self, screen: Rect, anchor: glam::Vec2) -> Option<Pos2> {
        let size = (screen.size() * self.tools.pixels).round();
        let view = self.view([size.x as u32, size.y as u32]);
        let ground = self.land.ground(anchor);
        if !view.visible(ground, 0.) {
            return None;
        }
        let ndc = view.vp.project_point3(ground);
        Some(screen.center() + screen.size() * vec2(ndc.x, -ndc.y) * 0.5)
    }

    pub(super) fn problem_pin(&mut self, ui: &mut Ui, screen: Rect) {
        if self.tools.drag.is_some() || self.pan || self.orbit {
            return;
        }
        let Some(problem) = self.tools.problem else {
            // The world preview is hidden while pointing at the map controls.
            // Keep the location of the inspected lot visible across layers.
            if self.overlay != Layer::None
                && let Some(anchor) = self.tools.selected
                && let Some(mark) = self.map_point(screen, anchor)
                && clear_marker(screen, &self.tools.blocks, mark)
            {
                for (width, color) in [(5., INK), (2., PAPER)] {
                    ui.painter()
                        .circle_stroke(mark, 8., Stroke::new(width, color));
                }
            }
            return;
        };
        let sim = &self.simulation;
        let mut network = None;
        let (anchor, title, note, action) = match problem {
            Problem::Link {
                index,
                upgrade_cost,
            } if self.overlay == Layer::Traffic => {
                let road = self.city.roads.edges[index];
                let [a, b] = self.city.roads.ends(road);
                let usage = sim.network.load[index];
                let title = format!("{}   ·   {:.0}% load", road.kind.name(), usage * 100.);
                let note = upgrade_cost.map_or_else(
                    || "Add transit or a parallel road".into(),
                    |cost| format!("Widen to avenue   ·   {}", money(cost)),
                );
                (
                    (a + b) * 0.5,
                    title,
                    note,
                    upgrade_cost.map(|cost| ([a, b], cost, usage)),
                )
            }
            Problem::Parcel(layer, i) if layer == self.overlay => {
                let c = sim.conditions[i];
                let (title, note) = match layer {
                    Layer::Traffic => (
                        "No road access".to_owned(),
                        "Reconnect this frontage".to_owned(),
                    ),
                    Layer::Pollution => (
                        format!("{:.0}% pollution", 100. * c.pollution),
                        "Check industry, power and waste".into(),
                    ),
                    Layer::School | Layer::Health | Layer::Fire | Layer::Police => {
                        let cell = sim.fields.cells[fields::index(self.city.lots[i].parcel.pos)];
                        let service = layer.service().unwrap();
                        let facility = match service {
                            Service::Police => "police station".to_owned(),
                            _ => service.name().to_lowercase(),
                        };
                        (
                            format!(
                                "{} {}   ·   Civic avg. {}",
                                layer.name(),
                                percent(diagnostics::coverage(cell, layer)),
                                percent(c.civic)
                            ),
                            format!("Build a {facility} within {} m", service.radius()),
                        )
                    }
                    Layer::Power | Layer::Water | Layer::Waste => {
                        let service = layer.service().unwrap();
                        let ratio = c.supply[service.index()];
                        network = sim.network_usage(i, service.index());
                        let note = match (network, service.capacity()) {
                            _ if ratio >= ADEQUATE => "Supply restored on these roads".into(),
                            (Some((need, capacity)), Some(units)) => {
                                let required = need.saturating_sub(capacity).div_ceil(units);
                                let noun = match (service, required) {
                                    (Service::Water, 1) => "water tower",
                                    (Service::Water, _) => "water towers",
                                    (Service::Power, 1) => "power plant",
                                    (Service::Power, _) => "power plants",
                                    (_, 1) => "recycling site",
                                    _ => "recycling sites",
                                };
                                format!("Add {required} {noun} on this network")
                            }
                            _ => "Reconnect this frontage".into(),
                        };
                        (
                            format!(
                                "{}   ·   {} supplied",
                                layer.name(),
                                diagnostics::supply_percent(ratio)
                            ),
                            note,
                        )
                    }
                    _ => return,
                };
                (self.city.lots[i].parcel.pos, title, note, None)
            }
            _ => return,
        };

        let Some(mark) = self.map_point(screen, anchor) else {
            return;
        };
        let extra = if network.is_some() { 20. } else { 0. };
        let width = if matches!(problem, Problem::Parcel(..)) {
            282.
        } else {
            238.
        };
        let Some(card) = pin_rect(screen, &self.tools.blocks, mark, vec2(width, 75. + extra))
        else {
            return;
        };
        let p = ui.painter().clone();
        for (width, color) in [(4., INK), (2., PAPER)] {
            p.line_segment([card.clamp(mark), mark], Stroke::new(width, color));
        }
        self.card(ui, card);
        title_bar(&p, card, card.top() + 34.);
        for (size, color) in [(20., INK), (16., PAPER), (11., INK), (9., AMBER)] {
            p.rect_filled(Rect::from_center_size(mark, vec2(size, size)), 0, color);
        }
        text(
            &p,
            card.min + vec2(18., 19.),
            Align2::LEFT_CENTER,
            title,
            15.,
            PAPER,
        );
        if button(
            ui,
            rect(card.right() - 35., card.top() + 6., 28., 25.),
            "×",
            false,
            GOLD,
        ) {
            self.tools.problem = None;
            return;
        }
        if let Some((need, capacity)) = network {
            text(
                &p,
                card.min + vec2(14., 45.),
                Align2::LEFT_CENTER,
                format!("Need {}   ·   Have {}", number(need), number(capacity)),
                13.,
                SOFT,
            );
        }
        let sub = card.min + vec2(8., 37. + extra);
        let area = Rect::from_min_size(sub, vec2(card.width() - 16., 31.));
        if let Some((edge, quoted, before)) = action {
            if button(ui, area, &note, true, GOLD) {
                // The offer belongs to this exact edge, even if the player has
                // begun a curve or switched to block drawing since opening it.
                self.tools.cancel();
                let old = self.city.clone();
                let cash = old.cash;
                let result = self.city.road(&self.land, &[edge], RoadKind::Avenue);
                if result.is_ok_and(|cost| cost != quoted) {
                    self.city = old;
                    self.tools.problem = None;
                    self.tell("Road price changed. Check congestion for a new quote.");
                    return;
                }
                self.finish_edit(
                    old,
                    result.map(|cost| format!("Avenue built   ·   {}", money(cost))),
                );
                if self.city.cash < cash
                    && let Some((edge, _)) = self.city.roads.closest(anchor, 0.45)
                {
                    self.tell(format!(
                        "Avenue built   ·   {}   ·   Road load {:.0}% to {:.0}%",
                        money(cash - self.city.cash),
                        100. * before,
                        100. * self.simulation.network.load[edge]
                    ));
                }
            }
        } else {
            text(&p, area.center(), Align2::CENTER_CENTER, note, 13., GOOD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_clears_the_edges_and_panels_without_covering_the_target() {
        let screen = rect(0., 0., 1130., 755.);
        let size = vec2(282., 95.);
        let panels = [rect(16., 143., 274., 56.), rect(824., 90., 290., 340.)];
        for mark in [
            pos2(15., 15.),
            pos2(1114., 16.),
            pos2(15., 740.),
            pos2(1115., 740.),
            pos2(313., 231.),
            pos2(799., 311.),
        ] {
            let card = pin_rect(screen, &panels, mark, size).unwrap_or_else(|| panic!("{mark:?}"));
            assert!(screen.contains_rect(card));
            assert!(!card.expand(12.).contains(mark));
            for r in panels {
                assert!(!card.intersects(r));
                assert!(!r.intersects(Rect::from_two_pos(card.clamp(mark), mark)));
            }
        }
        assert!(pin_rect(screen, &panels, panels[1].center(), size).is_none());
        assert!(pin_rect(screen, &panels, pos2(-4., 440.), size).is_none());
    }
}
