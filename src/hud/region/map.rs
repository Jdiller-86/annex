use super::*;
use crate::land::{HALF, SIZE};
use glam::Vec2;

impl Game {
    fn destination(&self, side: Side) -> Vec2 {
        if side == self.tools.region.side
            && self.tools.pane == Pane::Region
            && let Some(ref plan) = self.tools.region.proposal
        {
            return plan.lines.last().unwrap()[1];
        }
        self.simulation
            .region
            .main_gate(side)
            .map_or(side.normal() * HALF, |g| self.city.roads.nodes[g.node])
    }

    pub(in crate::hud) fn trade_minimap(
        &self,
        p: &Painter,
        r: Rect,
        project: impl Fn(Vec2) -> Pos2,
    ) {
        let open = self.tools.pane == Pane::Region;
        if open && let Some(ref plan) = self.tools.region.proposal {
            for &[a, b] in &plan.lines {
                p.line_segment([project(a), project(b)], Stroke::new(2., AMBER));
            }
        }
        for side in Side::ALL {
            let b = &self.simulation.region.borders[side as usize];
            if !open && b.gates.is_empty() {
                continue;
            }
            let at = r.shrink(2.).clamp(project(self.destination(side)));
            let selected = open && side == self.tools.region.side;
            let tint = if selected {
                AMBER
            } else if b.report.plots > 0 {
                MINT
            } else {
                PAPER
            };
            p.circle_filled(at, if selected { 6. } else { 4.5 }, INK);
            p.circle_filled(at, if selected { 4. } else { 2.5 }, tint);
        }
    }

    /// Draw underneath every card. Use the frame's physical projection for
    /// both the quoted alignment and the actual roads carrying trade.
    pub(in crate::hud) fn trade_routes(&self, p: &Painter, screen: Rect) {
        if self.camera.pitch < 0.6 {
            return;
        }
        let size = (screen.size() * self.tools.pixels).round();
        let view = self.camera.view(&self.land, [size.x as u32, size.y as u32]);
        let project = |v: Vec2| {
            let pt = view.vp * self.land.ground(v).extend(1.);
            (pt.w > view.near)
                .then(|| screen.center() + screen.size() * vec2(pt.x, -pt.y) * (0.5 / pt.w))
        };
        let segment = |a, b, width, tint| {
            if let (Some(a), Some(b)) = (project(a), project(b))
                && screen.intersects(Rect::from_two_pos(a, b))
            {
                p.line_segment(
                    [a, b],
                    Stroke::new(width + 2.5, Color::from_black_alpha(148)),
                );
                p.line_segment([a, b], Stroke::new(width, tint));
            }
        };
        for side in Side::ALL {
            let dir = side.normal();
            let selected = side == self.tools.region.side;
            let mut a = (dir - dir.perp()) * HALF;
            for n in 1..=64 {
                let b = dir * HALF + dir.perp() * (n as f32 * SIZE / 64. - HALF);
                segment(
                    a,
                    b,
                    if selected { 2.5 } else { 1. },
                    if selected {
                        AMBER
                    } else {
                        Color::from_white_alpha(135)
                    },
                );
                a = b;
            }
        }
        if let Some(ref plan) = self.tools.region.proposal {
            for &[a, b] in &plan.lines {
                segment(a, b, 3., AMBER);
            }
            for end in [plan.lines[0][0], plan.lines.last().unwrap()[1]] {
                if let Some(point) = project(end) {
                    p.circle_filled(point, 6., INK);
                    p.circle_filled(point, 4., AMBER);
                }
            }
        } else if self.camera.distance > 1_000. && self.overlay == Layer::None {
            for (i, &trade) in self.simulation.region.load.iter().enumerate() {
                if trade >= 0.015 {
                    let [a, b] = self.city.roads.ends(self.city.roads.edges[i]);
                    let tint = if self.simulation.network.load[i] > 1. {
                        RED
                    } else {
                        MINT
                    };
                    segment(a, b, 1. + 1.5 * trade.min(1.), tint);
                }
            }
        }
    }

    pub(in crate::hud) fn border_signs(&mut self, ui: &mut Ui, screen: Rect) {
        if self.tools.drag.is_some() || self.pan || self.orbit || self.tools.problem.is_some() {
            return;
        }
        let open = self.tools.pane == Pane::Region;
        if !open && (self.tools.pane != Pane::None || self.tools.current != Tool::Inspect) {
            return;
        }
        let p = ui.painter().clone();
        let mut order = Side::ALL;
        order.swap(0, self.tools.region.side as usize);
        for side in order {
            let i = side as usize;
            let b = &self.simulation.region.borders[i];
            if !open && b.gates.is_empty() {
                continue;
            }
            let selected = open && side == self.tools.region.side;
            let surveying = selected && self.tools.region.proposal.is_some();
            let anchor = self.destination(side);
            if anchor.distance(self.camera.focus) > self.camera.distance * 1.6
                || (self.camera.distance < 120. && self.camera.pitch < 0.6)
            {
                continue;
            }
            let spot = |pt| {
                let mark = self.map_point(screen, pt)?;
                let card = pin::pin_rect(screen, &self.tools.blocks, mark, vec2(150., 46.))?;
                Some((mark, card))
            };
            let mut place = spot(anchor);
            // Under a HUD card, label the visible part of the actual
            // approach. Never point at a different road on the same edge.
            if place.is_none() {
                let approach = if surveying {
                    self.tools
                        .region
                        .proposal
                        .as_ref()
                        .and_then(|p| p.lines.last())
                        .map(|line| line[0])
                } else {
                    self.simulation.region.main_gate(side).map(|g| {
                        let e = self.city.roads.edges[g.edge];
                        self.city.roads.nodes[if e.a == g.node { e.b } else { e.a }]
                    })
                };
                if let Some(other) = approach {
                    place = (1..=8).find_map(|n| spot(anchor.lerp(other, n as f32 / 8.)));
                }
            }
            if place.is_none() && !surveying && b.gates.is_empty() {
                // Unbuilt edges have no fixed entrance. Move along the
                // edge if the middle is under a toolbar or an alert.
                place = [0.34, -0.34, 0.65, -0.65, 0.9, -0.9, 0.99, -0.99]
                    .into_iter()
                    .find_map(|f| spot(anchor + side.normal().perp() * (f * HALF)));
            }
            let Some((mark, card)) = place else { continue };
            let (state, tint) = status(b, self.city.trade[i]);
            let sub = if surveying {
                "Surveyed route".into()
            } else if b.gates.is_empty() {
                format!("Buys {}", market_words(b.market).0)
            } else {
                state
            };
            let color = if selected { AMBER } else { tint };
            p.line_segment([mark, card.clamp(mark)], Stroke::new(4., INK));
            p.line_segment([mark, card.clamp(mark)], Stroke::new(1.75, color));
            p.circle_filled(mark, 7., INK);
            p.circle_filled(mark, 4., color);
            panel(&p, card);
            let badge = Rect::from_center_size(card.min + vec2(22., 23.), vec2(26., 27.));
            p.rect_filled(badge, 5, color);
            text(
                &p,
                badge.center(),
                Align2::CENTER_CENTER,
                &side.name()[..1],
                15.,
                INK,
            );
            label(
                &p,
                card.left() + 43.,
                card.top() + 14.,
                b.market.name,
                14.,
                PAPER,
            );
            label(&p, card.left() + 43., card.top() + 31., sub, 12., color);
            self.tools.blocks.push(card);
            let hit = ui.interact(card, ui.scope_id().with(("border-sign", i)), Sense::click());
            show_focus(&p, card, &hit);
            if hit
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Regional trade   J")
                .clicked()
            {
                if !open {
                    self.toggle_pane(Pane::Region);
                }
                if self.tools.region.side != side {
                    self.tools.cancel();
                }
                self.tools.region.side = side;
            }
        }
    }
}
