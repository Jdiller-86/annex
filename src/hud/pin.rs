//! An alert points to the specific frontage or road behind its statistic.
//! Use egui points for the label and the same projection as the picker.
use super::*;
use crate::tools::Problem;

impl Game {
    pub(super) fn problem_pin(&mut self, ui: &mut Ui, screen: Rect) {
        let Some(problem) = self.tools.problem else {
            return;
        };
        if self.tools.drag.is_some() || self.pan || self.orbit {
            return;
        }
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
                ((a + b) * 0.5, title, note, upgrade_cost.map(|_| usage))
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
                    Layer::School => (
                        format!("{:.0}% civic coverage", 100. * c.civic),
                        "Check school and clinic reach".into(),
                    ),
                    Layer::Power | Layer::Water | Layer::Waste => {
                        let service = layer.service().unwrap();
                        let ratio = c.supply[service.index()];
                        network = sim.network_usage(i, service.index());
                        let note = match (network, service.capacity()) {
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
                            format!("{}   ·   {:.0}% supplied", layer.name(), ratio * 100.),
                            note,
                        )
                    }
                    _ => return,
                };
                (self.city.lots[i].parcel.pos, title, note, None)
            }
            _ => return,
        };

        let size = (screen.size() * self.tools.pixels).round();
        let view = self.camera.view(&self.land, [size.x as u32, size.y as u32]);
        let ground = self.land.ground(anchor);
        if !view.visible(ground, 0.) {
            return;
        }
        let ndc = view.vp.project_point3(ground);
        let mark = screen.center() + screen.size() * vec2(ndc.x, -ndc.y) * 0.5;
        let extra = if network.is_some() { 20. } else { 0. };
        let width = if network.is_some() { 282. } else { 238. };
        let card =
            Rect::from_center_size(mark - vec2(0., 77. + extra * 0.5), vec2(width, 75. + extra));
        let extent = card.union(Rect::from_center_size(mark, vec2(25., 25.)));
        if !screen.contains_rect(extent) || self.tools.blocks.iter().any(|r| r.intersects(extent)) {
            return;
        }
        let p = ui.painter().clone();
        self.card(ui, card);
        for (width, color) in [(4., INK), (2., PAPER)] {
            p.line_segment([card.center_bottom(), mark], Stroke::new(width, color));
        }
        p.circle_filled(mark, 10., INK);
        p.circle_stroke(mark, 8., Stroke::new(2., PAPER));
        p.circle_filled(mark, 4., AMBER);
        text(
            &p,
            card.min + vec2(14., 20.),
            Align2::LEFT_CENTER,
            title,
            15.,
            PAPER,
        );
        if button(
            ui,
            rect(card.right() - 35., card.top() + 6., 28., 26.),
            "×",
            false,
            MINT,
        ) {
            self.tools.problem = None;
            return;
        }
        if let Some((need, capacity)) = network {
            text(
                &p,
                card.min + vec2(14., 42.),
                Align2::LEFT_CENTER,
                format!("Need {}   ·   Have {}", number(need), number(capacity)),
                13.,
                SOFT,
            );
        }
        let sub = card.min + vec2(8., 36. + extra);
        let area = Rect::from_min_size(sub, vec2(card.width() - 16., 31.));
        if let Some(before) = action {
            if button(ui, area, &note, true, MINT) {
                // Use the ordinary transaction so prices, cash limits, setbacks,
                // traffic reassignment and undo match a click on this segment.
                let cash = self.city.cash;
                self.apply_tool(anchor, anchor);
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
            text(&p, area.center(), Align2::CENTER_CENTER, note, 13., MINT);
        }
    }
}
