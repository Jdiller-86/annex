//! Review a whole deficit plan before altering any rate or appropriation.
use super::*;
use crate::simulation::{Market, Outlook, Plan};
mod forecast;
const LABELS: [&str; 3] = ["Hold tax rates", "Combine changes", "Hold funding"];

pub(super) struct Review {
    options: [Option<Plan>; 3],
    selected: usize,
    suggested: usize,
    pub(super) outlook: Option<Outlook>,
    preview: Option<usize>,
}

impl Review {
    pub fn new(game: &Game) -> Option<Self> {
        let options = game.simulation.compare_plans(&game.city);
        let suggested = Plan::preferred(&options)?;
        Some(Self {
            options,
            selected: suggested,
            suggested,
            outlook: None,
            preview: None,
        })
    }
}

impl Game {
    pub(super) fn compare_page(
        &mut self,
        ui: &mut Ui,
        m: &mut Meeting,
        mut review: Review,
        x: f32,
        y: f32,
    ) {
        if let Some(row) = review.preview {
            review.show_forecast(ui, x, y, row, self.calendar().index);
            m.comparison = Some(review);
            return;
        }
        let p = ui.painter().clone();
        let s = &self.simulation.stats;
        let now = s.ledger.net();
        label(
            &p,
            x,
            y + 14.,
            format!("Close the {} monthly gap", money(-now)),
            19.,
            PAPER,
        );
        if button(
            ui,
            rect(x + 810., y, 150., 34.),
            "Back to advice",
            false,
            GOLD,
        ) {
            return;
        }
        if button(
            ui,
            rect(x + 605., y, 195., 34.),
            "Next 3 months",
            false,
            GOLD,
        ) {
            review
                .outlook
                .get_or_insert_with(|| Outlook::start(&self.city, &self.land, &review.options));
            review.preview = Some(review.selected + 1);
        }
        for (i, title) in LABELS.iter().enumerate() {
            let r = rect(x + 324. * i as f32, y + 46., 312., 64.);
            let selected = review.selected == i;
            let Some(plan) = &review.options[i] else {
                well(&p, r);
                centered(&p, r.center().x, r.top() + 18., title, 15., SOFT);
                centered(
                    &p,
                    r.center().x,
                    r.top() + 43.,
                    "No eligible changes",
                    13.,
                    SOFT,
                );
                continue;
            };
            let res = ui
                .interact(
                    r,
                    ui.scope_id().with(("budget comparison", i)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("The advisor first tries to close the gap, then favours smaller changes and protects sectors with weak demand.");
            if res.clicked() {
                review.selected = i;
            }
            plate(
                &p,
                r,
                if selected {
                    GOLD
                } else if res.hovered() {
                    HOVER
                } else {
                    FACE
                },
                selected,
            );
            centered(
                &p,
                r.center().x,
                r.top() + 18.,
                if review.suggested == i {
                    format!("{title}    ·    Suggested")
                } else {
                    title.to_string()
                },
                15.,
                if selected { INK } else { PAPER },
            );
            let net = plan.balance;
            let outcome = if net < 0 {
                format!("{} still to find", money(-net))
            } else {
                format!("{} left each month", money(net))
            };
            centered(
                &p,
                r.center().x,
                r.top() + 42.,
                outcome,
                15.,
                if selected { INK } else { sign(net) },
            );
            show_focus(&p, r, &res);
        }
        let plan = review.options[review.selected].as_ref().unwrap();
        let note = match review.selected {
            0 => {
                "Each affected network keeps at least 10% spare. New development can use up that reserve."
            }
            1 => {
                "Smaller changes across both budgets and taxes. Each affected network keeps at least 10% spare."
            }
            _ => {
                "Raise base rates by at most two points, up to 11%. Wealth adjustments stay in place."
            }
        };
        label(&p, x, y + 132., note, 14., PAPER);
        label(&p, x + 12., y + 165., "Change", 14., SOFT);
        for (col, name) in [(238., "Now"), (342., "Proposed"), (500., "Monthly gain")] {
            right(&p, x + col, y + 165., name, 14., SOFT);
        }
        label(
            &p,
            x + 542.,
            y + 165.,
            "Effect at today’s occupancy",
            14.,
            SOFT,
        );
        for (i, step) in plan.changes.iter().enumerate() {
            let cy = y + 197. + 33. * i as f32;
            well(&p, rect(x, cy - 15., 960., 31.));
            let (title, from, to, effect) = match step.change {
                Remedy::Funding {
                    department: k,
                    percent,
                    capacity,
                } => (
                    format!("{} funding", DEPARTMENTS[k]),
                    self.city.council.funding[k],
                    percent,
                    format!(
                        "{} needed  ·  {} available",
                        number(s.supply.demand_units(k)),
                        number(capacity)
                    ),
                ),
                Remedy::Rate(k, n) => {
                    let zone = [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Office][k];
                    let next = Market::after_rate(s, &self.city, k, n);
                    (
                        format!(
                            "{} tax",
                            ["Residential", "Commercial", "Industrial", "Office"][k]
                        ),
                        self.city.base_rate(k),
                        n,
                        format!(
                            "Demand   {:+.0}%   to   {:+.0}%",
                            s.market.pressure(zone) * 100.,
                            next.pressure(zone) * 100.
                        ),
                    )
                }
                _ => unreachable!(),
            };
            label(&p, x + 12., cy, title, 14., PAPER);
            right(&p, x + 238., cy, format!("{from}%"), 14., SOFT);
            right(&p, x + 342., cy, format!("{to}%"), 14., GOLD);
            right(
                &p,
                x + 500.,
                cy,
                format!("+{}", money(step.monthly)),
                14.,
                GOOD,
            );
            label(&p, x + 542., cy, effect, 14., PAPER);
        }
        line(&p, pos2(x, y + 423.), pos2(x + 960., y + 423.), LINE);
        label(
            &p,
            x,
            y + 449.,
            format!(
                "Projected balance   {}/mo    ·    Improvement   {}/mo",
                money(plan.balance),
                money(plan.balance - now)
            ),
            18.,
            sign(plan.balance),
        );
        label(
            &p,
            x,
            y + 480.,
            "No borrowing. Growth and future tax receipts may change after the next settlement.",
            14.,
            SOFT,
        );
        if button(
            ui,
            rect(x + 744., y + 440., 216., 43.),
            &format!("Apply {}", counted(plan.changes.len(), "change")),
            true,
            GOLD,
        ) {
            for step in &plan.changes {
                self.city
                    .adopt(step.change)
                    .expect("only appropriations and rates");
            }
            self.recalculate(m);
            debug_assert_eq!(self.simulation.stats.ledger.net(), plan.balance);
        } else {
            m.comparison = Some(review);
        }
    }
}
