//! Regional exchange. Compare all four neighbors without losing the
//! selected market, the map, or access to the normal construction tools.
use super::*;
use crate::region::{Agreement, Border, FEE, Market, Side};
mod map;
#[cfg(test)]
mod tests;

fn market_words(m: Market) -> (&'static str, &'static str, &'static str) {
    let (goods, source) = match m.buyer {
        Zone::Housing => ("labor", "residents"),
        Zone::Commerce => ("services", "shop jobs"),
        Zone::Industry => ("goods", "factory jobs"),
        Zone::Farm => ("produce", "farm job"),
    };
    let utility = ["power", "water", "recycling"][m.utility.index()];
    (goods, source, utility)
}

fn status(b: &Border, deal: Agreement) -> (String, Color) {
    if b.report.plots > 0 {
        return if deal == Agreement::Closed {
            ("Ready".into(), MINT)
        } else {
            let amount = b.report.bill.net();
            (
                format!("{}/mo", money(amount)),
                if amount < 0 { AMBER } else { MINT },
            )
        };
    }
    if deal != Agreement::Closed {
        ("Suspended".into(), AMBER)
    } else if b.gates.is_empty() {
        ("No road".into(), SOFT)
    } else {
        ("No plots".into(), AMBER)
    }
}

impl Game {
    pub(super) fn regional_trade(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        let total = self.simulation.stats.ledger.trade.net();
        let right = |at, s: String, color| {
            text(
                &p,
                pos2(x + 272., y + at),
                Align2::RIGHT_CENTER,
                s,
                13.5,
                color,
            );
        };
        text(
            &p,
            pos2(x + 234., y + 25.),
            Align2::RIGHT_CENTER,
            format!("{}/mo", money(total)),
            13.,
            if total < 0 { AMBER } else { MINT },
        );
        for side in Side::ALL {
            let i = side as usize;
            let b = &self.simulation.region.borders[i];
            let (state, tint) = status(b, self.city.trade[i]);
            let (goods, _, service) = market_words(b.market);
            let active = self.tools.region.side == side;
            let top = y + 46. + i as f32 * 42.;
            let r = rect(x + 11., top, 268., 39.);
            let hit = ui.interact(r, ui.scope_id().with(("neighbor", i)), Sense::click());
            p.rect_filled(r, 6, if hit.hovered() { LINE } else { BACK });
            if active {
                p.rect_stroke(r, 6, Stroke::new(1.25, MINT), StrokeKind::Inside);
            }
            let badge = rect(x + 18., top + 6., 27., 27.);
            p.rect_filled(badge, 5, if active { MINT } else { INK });
            text(
                &p,
                badge.center(),
                Align2::CENTER_CENTER,
                &side.name()[..1],
                15.,
                if active { INK } else { SOFT },
            );
            label(&p, x + 54., top + 11.5, b.market.name, 14.5, PAPER);
            text(
                &p,
                pos2(x + 270., top + 11.5),
                Align2::RIGHT_CENTER,
                state,
                12.5,
                tint,
            );
            label(
                &p,
                x + 54.,
                top + 27.5,
                format!("Buys {goods}   ·   Offers {service}"),
                12.5,
                SOFT,
            );
            show_focus(&p, r, &hit);
            if hit
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
                && !active
            {
                self.tools.cancel();
                self.tools.region.side = side;
            }
        }

        let side = self.tools.region.side;
        let i = side as usize;
        let b = &self.simulation.region.borders[i];
        let m = b.market;
        let plan = self.tools.region.proposal.as_ref();
        let r = plan.map_or(b.report, |p| p.estimate);
        let (goods, source, service) = market_words(m);
        let gates = b.gates.len();
        let deal = self.city.trade[i];
        let linked = r.plots > 0;
        let sale = if linked {
            format!("{} / {} orders", r.orders, m.quota)
        } else {
            format!("Up to {} orders", m.quota)
        };
        let supply = ["Power", "Water", "Recycling"][m.utility.index()];
        let purchase = if linked {
            format!("{supply}  {} / {}", number(r.units), number(m.limit))
        } else {
            format!("{supply}  up to {}", number(m.limit))
        };
        label(&p, x + 18., y + 229., sale, 14., PAPER);
        right(229., format!("{} each", money(m.bid.into())), MINT);
        label(&p, x + 18., y + 250., purchase, 14., PAPER);
        right(
            250.,
            format!("{} / 100", money(m.per_hundred.into())),
            AMBER,
        );
        if let Some(plan) = plan {
            let load = plan.export_load();
            let estimate = if r.plots == 0 {
                "No plots to serve".into()
            } else if r.orders == 0 {
                "No export orders".into()
            } else {
                format!("Est. export {}/mo", money(r.bill.net()))
            };
            label(
                &p,
                x + 18.,
                y + 271.,
                estimate,
                13.,
                if r.bill.net() > 0 { MINT } else { AMBER },
            );
            right(
                271.,
                format!("{} load", percent(load)),
                if load > 1. { RED } else { SOFT },
            );
        } else {
            label(
                &p,
                x + 18.,
                y + 271.,
                format!("{} {source} per order", m.per_order()),
                13.,
                SOFT,
            );
            right(271., format!("{} fee/mo", money(FEE.into())), SOFT);
        }
        let explain = if plan.is_some() {
            "Survey estimate from the starting network. Export income includes the fee.\nLoad is for exports alone. Road upkeep and city operations are separate."
        } else if linked {
            "These are available orders and imports on the connected streets."
        } else {
            "Connect zoned streets to the edge. A survey estimates available orders."
        };
        ui.interact(rect(x + 13., y + 218., 264., 63.), ui.scope_id().with("terms"), Sense::hover())
            .on_hover_text(format!(
                "{explain}\nEach order of {goods} needs {} {source}. {} available.\nImport {service} only to cover shortages. Lower rates fill first.\nPotential sales {}   ·   Imports {}   ·   Fee {}/mo even if idle.",
                m.per_order(), number(r.workers), money(m.sale(r.orders)), money(m.purchase(r.units)), money(FEE.into())
            ));
        line(&p, pos2(x + 17., y + 286.), pos2(x + 273., y + 286.), LINE);
        if self.tools.region.proposal.is_some() {
            self.proposal_controls(ui, x, y);
            return;
        }
        if linked {
            for (col, (label, choice)) in [
                ("Off", Agreement::Closed),
                ("Export", Agreement::Export),
                ("Import", Agreement::Import),
                ("Both", Agreement::Both),
            ]
            .into_iter()
            .enumerate()
            {
                if button(
                    ui,
                    rect(x + 13. + 67. * col as f32, y + 296., 63., 31.),
                    label,
                    deal == choice,
                    MINT,
                ) {
                    self.set_agreement(choice);
                }
            }
            let r = self.simulation.region.borders[i].report;
            let idle = r.trips == 0 && r.bill.costs > 0;
            let activity = if idle {
                match self.city.trade[i] {
                    Agreement::Import => "No shortage",
                    Agreement::Export => "No orders",
                    _ => "No shipments",
                }
                .into()
            } else {
                counted(gates, "crossing")
            };
            label(&p, x + 18., y + 343., activity, 13., SOFT);
            if idle {
                right(343., "Fee still applies".into(), AMBER);
            } else if r.bill.costs == 0 && r.orders > 0 {
                right(
                    343.,
                    format!("Export {}/mo", money(m.sale(r.orders) - i64::from(FEE))),
                    PAPER,
                );
            } else {
                right(343., counted(r.trips as usize, "peak trip"), PAPER);
            }
        } else {
            let advice = if gates == 0 {
                format!(
                    "Reach any point on the {} edge.",
                    side.name().to_lowercase()
                )
            } else {
                "Link the crossing to zoned streets.".into()
            };
            label(&p, x + 18., y + 305., advice, 14., PAPER);
            if button(
                ui,
                rect(x + 13., y + 322., 156., 31.),
                "Survey a road",
                true,
                MINT,
            ) {
                self.survey_link(RoadKind::Street);
            }
            if button(
                ui,
                rect(x + 174., y + 322., 103., 31.),
                "Draw road",
                false,
                MINT,
            ) {
                self.tools.choose(Tool::Road(RoadKind::Street));
                self.tools.stroke = Mode::Line;
                self.region_map();
                self.tell(if self.tools.grid {
                    "Drag to the marked edge   ·   The grid snaps to the boundary"
                } else {
                    "Drag to the marked edge   ·   Press G for grid and border snapping"
                });
            }
        }
        if button(ui, rect(x + 13., y + 359., 76., 30.), "Map", false, MINT) {
            self.region_map();
        }
        if button(
            ui,
            rect(x + 94., y + 359., 76., 30.),
            if gates == 0 { "Edge" } else { "Gate" },
            false,
            MINT,
        ) {
            self.visit_border();
        }
        let at = rect(x + 175., y + 359., 102., 30.);
        if !linked && deal != Agreement::Closed {
            if button(ui, at, "End deal", false, RED) {
                self.set_agreement(Agreement::Closed);
            }
        } else if let Some(edge) = self.simulation.region.borders[i].report.busiest {
            let load = self.simulation.network.load[edge];
            if button(
                ui,
                at,
                &format!("Load {}", percent(load)),
                false,
                if load > 1. { RED } else { MINT },
            ) {
                let [a, b] = self.city.roads.ends(self.city.roads.edges[edge]);
                self.tools.choose(Tool::Inspect);
                self.overlay = Layer::Traffic;
                self.goal.focus = (a + b) * 0.5;
                self.goal.distance = 430.;
                self.goal.pitch = 1.14;
                self.tools.selected = Some(self.goal.focus);
            }
        } else if button(ui, at, "Budget", false, MINT) {
            self.toggle_pane(Pane::Budget);
        }
    }

    fn proposal_controls(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let plan = self.tools.region.proposal.as_ref().unwrap();
        let (kind, metres, cost) = (plan.kind, plan.metres(), plan.cost);
        for (i, road) in [RoadKind::Street, RoadKind::Avenue, RoadKind::Highway]
            .into_iter()
            .enumerate()
        {
            if button(
                ui,
                rect(x + 13. + 90. * i as f32, y + 296., 84., 31.),
                road.name(),
                kind == road,
                MINT,
            ) && road != kind
            {
                self.survey_link(road);
                return;
            }
        }
        let budget = self.city.cash >= cost;
        let note = if budget {
            format!(
                "{:.2} km   ·   About {}/mo upkeep",
                metres / 1000.,
                money(kind.upkeep(metres).round() as i64)
            )
        } else {
            format!("Short by {} for this road", money(cost - self.city.cash))
        };
        label(
            ui.painter(),
            x + 18.,
            y + 343.,
            note,
            13.,
            if budget { PAPER } else { RED },
        );
        let title = format!("Build   {}", money(cost));
        let build = rect(x + 13., y + 358., 173., 31.);
        if budget {
            if button(ui, build, &title, true, MINT) {
                self.build_link();
            }
        } else {
            ui.painter().rect_filled(build, 7, BACK);
            text(
                ui.painter(),
                build.center(),
                Align2::CENTER_CENTER,
                money(cost),
                14.,
                SOFT,
            );
        }
        if button(
            ui,
            rect(x + 191., y + 358., 86., 31.),
            "Cancel",
            false,
            MINT,
        ) {
            self.tools.cancel();
        }
    }
}
