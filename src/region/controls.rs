//! Player actions. The survey is transient and accepting a proposal uses
//! one ordinary construction transaction, including its entire alignment.
use super::{Agreement, Proposal, Side};
use crate::{
    camera::Camera,
    game::Game,
    hud::money,
    land::HALF,
    overlay::Layer,
    road::{RoadKind, Stroke},
    tools::Tool,
};
use glam::Vec2;

#[derive(Default)]
pub struct Desk {
    pub side: Side,
    pub proposal: Option<Proposal>,
}

impl Game {
    pub(crate) fn region_map(&mut self) {
        self.tools.problem = None;
        self.tools.selected = None;
        self.overlay = Layer::None;
        self.goal = Camera {
            focus: Vec2::new(540., 805.),
            distance: 16_000.,
            ..Camera::map()
        };
    }

    pub(crate) fn visit_border(&mut self) {
        let side = self.tools.region.side;
        let gate = self.simulation.region.main_gate(side);
        let at = gate.map_or(side.normal() * HALF, |g| self.city.roads.nodes[g.node]);
        self.tools.choose(Tool::Inspect);
        self.overlay = Layer::None;
        let dir = gate.map_or(side.normal(), |g| g.outward(&self.city));
        self.goal = Camera {
            focus: at - dir * if gate.is_some() { 24. } else { 180. },
            distance: if gate.is_some() { 42. } else { 820. },
            pitch: if gate.is_some() { 0.26 } else { 1.27 },
            yaw: (-dir.x).atan2(-dir.y),
        };
        self.goal.clamp();
    }

    pub(crate) fn survey_link(&mut self, kind: RoadKind) {
        let side = self.tools.region.side;
        match Proposal::survey(&self.city, &self.land, &self.simulation, side, kind) {
            Ok(proposal) => {
                self.tools.choose(Tool::Inspect);
                self.tools.region.proposal = Some(proposal);
                self.region_map();
                self.tell("Survey only   ·   Review the route and price before building");
            }
            Err(why) => self.tell(why),
        }
    }

    pub(crate) fn build_link(&mut self) {
        let Some(plan) = self.tools.region.proposal.take() else {
            return;
        };
        let old = self.city.clone();
        let result = self.city.road(&self.land, &plan.lines, plan.kind);
        if result.is_ok_and(|price| price != plan.cost) {
            self.city = old;
            self.tell("Road price changed. Survey the link again.");
            return;
        }
        self.finish_edit(
            old,
            result.map(|cost| format!("{} built   −{}", plan.kind.name(), money(cost))),
        );
    }

    pub(crate) fn set_agreement(&mut self, agreement: Agreement) {
        let i = self.tools.region.side as usize;
        if self.city.trade[i] == agreement {
            return;
        }
        if agreement != Agreement::Closed && self.simulation.region.borders[i].report.plots == 0 {
            self.tell("Connect the border to zoned streets first.");
            return;
        }
        self.city.trade[i] = agreement;
        self.simulation.refresh(&self.city);
        self.traffic.refresh(&self.city, &self.simulation);
        let border = &self.simulation.region.borders[i];
        self.tell(format!(
            "{}   ·   Trade {}/mo   ·   City balance {}/mo",
            border.market.name,
            money(border.report.bill.net()),
            money(self.simulation.stats.ledger.net())
        ));
    }

    pub(crate) fn border_feedback(&mut self, before: [usize; 4], msg: &mut String) {
        for side in Side::ALL {
            let i = side as usize;
            let b = &self.simulation.region.borders[i];
            if b.gates.len() > before[i] {
                self.tools.region.side = side;
                msg.push_str(&format!(
                    "   ·   {} reached   ·   J to trade",
                    b.market.name
                ));
                break;
            }
        }
    }

    pub(crate) fn snap_border(&self, p: Vec2) -> Vec2 {
        if self.tools.stroke == Stroke::Blocks {
            return p;
        }
        // A few pixels at map scale, small enough at street scale to draw
        // parallel streets. Only extend an in-bounds pick to the boundary.
        let reach = (self.camera.distance * 0.009).clamp(6., 128.);
        if p.abs().max_element() >= HALF - reach && self.city.roads.closest(p, 18.).is_none() {
            let axis = if p.x.abs() > p.y.abs() {
                Vec2::X
            } else {
                Vec2::Y
            };
            let d = p.dot(axis);
            p + axis * (d.signum() * HALF - d)
        } else {
            p
        }
    }
}
