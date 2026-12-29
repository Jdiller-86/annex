//! The council book freezes time while the mayor reviews alternatives.
//! A decision updates the same accounts as a normal paid month. Controls
//! never modify the finished history or manufacture simulated residents.
use super::*;
use crate::{
    city::FAMILIES,
    council::{self, ACTS, CLASSES, DEPARTMENTS, OFFERS, SECTOR_NAMES},
    simulation::{Remedy, Saving},
};
mod advice;
mod comparison;
mod departments;
mod finance;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum Page {
    Advisor,
    Taxes,
    Funding,
    Policy,
    Loans,
    Demand,
}
use Page::*;
const PAGES: [Page; 6] = [Advisor, Demand, Taxes, Funding, Policy, Loans];
impl Page {
    fn label(self) -> &'static str {
        match self {
            Advisor => "Advisor",
            Taxes => "Taxes",
            Funding => "Departments",
            Policy => "Policies",
            Loans => "Loans",
            Demand => "Demand",
        }
    }
    pub fn from_flag(s: &str) -> Option<Page> {
        PAGES
            .into_iter()
            .find(|p| p.label().eq_ignore_ascii_case(s))
    }
}

pub(crate) struct Meeting {
    pub page: Page,
    first: usize,
    confirm: Option<usize>,
    plans: Vec<advice::Proposal>,
    comparison: Option<comparison::Review>,
    feedback: String,
}

impl Meeting {
    /// The GPU replay checks the rows that the mayor actually sees.
    pub(crate) fn outlook(&self) -> Option<&crate::simulation::Outlook> {
        self.comparison.as_ref()?.outlook.as_ref()
    }
}

fn right(p: &Painter, x: f32, y: f32, label: impl ToString, size: f32, tint: Color) {
    text(p, pos2(x, y), Align2::RIGHT_CENTER, label, size, tint);
}
fn centered(p: &Painter, x: f32, y: f32, label: impl ToString, size: f32, tint: Color) {
    text(p, pos2(x, y), Align2::CENTER_CENTER, label, size, tint);
}
fn sign(value: i64) -> Color {
    if value < 0 { RED } else { GOOD }
}
fn stepper(ui: &mut Ui, x: f32, y: f32, value: String, down: bool, up: bool, tint: Color) -> i8 {
    let mut change = 0;
    for (dx, caption, on, step) in [(-60., "−", down, -1), (30., "+", up, 1)] {
        let r = rect(x + dx, y - 15., 30., 30.);
        if on {
            if button(ui, r, caption, false, GOLD) {
                change = step;
            }
        } else {
            blank(ui.painter(), r);
            centered(ui.painter(), r.center().x, y, caption, 14., LINE);
        }
    }
    centered(ui.painter(), x, y, value, 16., tint);
    change
}

impl Game {
    pub(crate) fn open_meeting(&mut self, page: Page) {
        self.tools.cancel();
        self.keys.clear();
        self.pan = false;
        self.orbit = false;
        self.slots.meeting = Some(Meeting {
            page,
            first: 0,
            confirm: None,
            feedback: String::new(),
            plans: self.proposals(),
            comparison: None,
        });
    }
    fn recalculate(&mut self, meeting: &mut Meeting) {
        let previous = self.simulation.stats.ledger.net();
        self.simulation.council_changed(&self.city);
        self.traffic.refresh(&self.city, &self.simulation);
        self.uploaded = None;
        let diff = self.simulation.stats.ledger.net() - previous;
        meeting.plans = self.proposals();
        meeting.comparison = None;
        meeting.first = 0;
        meeting.confirm = None;
        meeting.feedback = format!(
            "Change to monthly balance   {}{}   at current occupancy",
            if diff > 0 { "+" } else { "" },
            money(diff)
        );
    }

    pub(super) fn council_screen(&mut self, ui: &mut Ui, screen: Rect) {
        let mut m = self.slots.meeting.take().unwrap();
        let p = ui.painter().clone();
        self.tools.blocks.push(screen);
        p.rect_filled(screen, 0, Color::from_black_alpha(156));
        let outer = Rect::from_center_size(screen.center().round(), vec2(1000., 686.));
        panel(&p, outer);
        title_bar(&p, outer, outer.top() + 56.);
        let x = outer.left() + 20.;
        let y = outer.top();
        label(&p, x, y + 28., "City council", 22., PAPER);
        let stats = &self.simulation.stats;
        for (i, (key, amount, tint)) in [
            ("TREASURY", money(self.city.cash), PAPER),
            (
                "MONTHLY BALANCE",
                money(stats.ledger.net()),
                sign(stats.ledger.net()),
            ),
            ("RESIDENTS", number(stats.population()), PAPER),
            (
                "APPROVAL",
                if stats.population() == 0 {
                    "—".into()
                } else {
                    percent(stats.approval)
                },
                GOLD,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let right_at = x + 333. + i as f32 * 171.;
            right(&p, right_at, y + 15., key, 11.5, SOFT);
            right(&p, right_at, y + 37., amount, 17., tint);
        }
        if button(ui, rect(x + 925., y + 11., 35., 33.), "×", false, GOLD) {
            return;
        }
        for (i, page) in PAGES.into_iter().enumerate() {
            if button(
                ui,
                rect(x + i as f32 * 161., y + 68., 155., 36.),
                page.label(),
                m.page == page,
                GOLD,
            ) {
                m.page = page;
                m.first = 0;
                m.comparison = None;
                m.feedback.clear();
                m.confirm = None;
            }
        }
        let top = y + 121.;
        match m.page {
            Advisor => {
                if self.advice_page(ui, &mut m, x, top) {
                    return;
                }
            }
            Taxes => self.tax_page(ui, &mut m, x, top),
            Demand => self.demand_page(ui, &mut m, x, top),
            Funding => {
                if self.departments_page(ui, &mut m, x, top) {
                    return;
                }
            }
            Policy => self.policy_page(ui, &mut m, x, top),
            Loans => self.loans_page(ui, &mut m, x, top),
        }
        line(&p, pos2(x, y + 627.), pos2(x + 960., y + 627.), LINE);
        let hint = if m.feedback.is_empty() {
            "Time is paused. Changes take effect now and settle at the end of the month."
        } else {
            &m.feedback
        };
        label(&p, x, y + 655., hint, 14., SOFT);
        if button(
            ui,
            rect(x + 760., y + 639., 200., 33.),
            "Return to city   ·   Esc",
            false,
            GOLD,
        ) {
            return;
        }
        self.slots.meeting = Some(m);
    }
}
