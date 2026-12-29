//! Show next settlements separately from today's estimate. Returning to
//! a plan only selects it. Applying still requires a deliberate click.
use super::*;

impl Review {
    pub(super) fn show_forecast(&mut self, ui: &mut Ui, x: f32, y: f32, row: usize, first: u64) {
        let p = ui.painter().clone();
        label(&p, x, y + 14., "Next three monthly statements", 19., PAPER);
        if button(
            ui,
            rect(x + 810., y, 150., 34.),
            "Back to plans",
            false,
            GOLD,
        ) {
            self.preview = None;
            return;
        }
        label(
            &p,
            x,
            y + 52.,
            "Each option starts from your city today. Buildings grow, people move and loans run down. No new projects are authorised.",
            14.,
            SOFT,
        );
        let outlook = self.outlook.as_ref().unwrap();
        let Some(rows) = outlook.rows() else {
            let hint = if outlook.failed() {
                "Forecast unavailable. Return to plans to see estimates at today's occupancy."
            } else {
                "Calculating growth, traffic and revenue for each option…"
            };
            centered(&p, x + 480., y + 228., hint, 16., PAPER);
            return;
        };
        label(&p, x + 12., y + 93., "Budget", 14., SOFT);
        let month = |offset| crate::climate::MONTHS[crate::climate::month(first + offset)];
        for (offset, title) in [
            (288., month(0)),
            (396., month(1)),
            (504., month(2)),
            (638., "Total"),
            (748., "Residents"),
            (839., "Jobs"),
            (948., "Utilities"),
        ] {
            right(&p, x + offset, y + 93., title, 14., SOFT);
        }
        for (i, result) in rows.iter().enumerate() {
            let cy = y + 131. + i as f32 * 47.;
            let title = if i == 0 { "No changes" } else { LABELS[i - 1] };
            let r = rect(x, cy - 20., 960., 41.);
            well(&p, r);
            let Some(q) = result else {
                label(&p, x + 12., cy, title, 15., SOFT);
                label(&p, x + 200., cy, "No eligible changes", 14., SOFT);
                continue;
            };
            if button(ui, rect(x + 3., cy - 17., 169., 35.), title, i == row, GOLD) {
                self.preview = Some(i);
            }
            for (j, net) in q.net.iter().enumerate() {
                right(
                    &p,
                    x + 288. + j as f32 * 108.,
                    cy,
                    money(*net),
                    14.,
                    sign(*net),
                );
            }
            right(&p, x + 638., cy, money(q.total()), 15., sign(q.total()));
            right(&p, x + 748., cy, number(q.residents), 14., PAPER);
            right(&p, x + 839., cy, number(q.jobs), 14., PAPER);
            let (word, tint) = if q.shortages == [0; 3] {
                ("Covered", GOOD)
            } else {
                ("Shortage", RED)
            };
            right(&p, x + 948., cy, word, 14., tint);
        }
        let q = rows[row].unwrap();
        let base = rows[0].unwrap();
        let lowest = q.lowest_cash;
        let heading = if row == 0 {
            if q.net[0] < 0 && q.net[2] >= 0 {
                "The gap closes by month three without changing rates or funding.".to_string()
            } else if q.net[2] < 0 {
                "The current budget still runs a deficit in month three.".to_string()
            } else {
                "The current budget covers operations in month three.".to_string()
            }
        } else {
            format!(
                "Against no changes    ·    {} in total    ·    {:+} residents    ·    {:+} jobs",
                money(q.total() - base.total()),
                i64::from(q.residents) - i64::from(base.residents),
                i64::from(q.jobs) - i64::from(base.jobs)
            )
        };
        label(&p, x, y + 323., heading, 17., PAPER);
        let unmet = q.shortages;
        let coverage = if unmet == [0; 3] {
            "No utility shortages at any of the three settlements.".to_string()
        } else {
            format!(
                "Peak plots short of supply    ·    Power {}    ·    Water {}    ·    Waste {}",
                unmet[0], unmet[1], unmet[2]
            )
        };
        label(
            &p,
            x,
            y + 356.,
            coverage,
            15.,
            if unmet == [0; 3] { GOOD } else { RED },
        );
        label(
            &p,
            x,
            y + 389.,
            "The table shows operating balances after loan payments. Cash below also includes one-time grants.",
            14.,
            SOFT,
        );
        line(&p, pos2(x, y + 418.), pos2(x + 960., y + 418.), LINE);
        label(
            &p,
            x,
            y + 447.,
            format!(
                "Lowest cash  {}    ·    Grants  {}    ·    Closing cash  {}",
                money(lowest),
                money(q.grants),
                money(q.closing_cash)
            ),
            17.,
            sign(lowest),
        );
        let repair = q.need_funding.iter().enumerate().find_map(|(i, level)| {
            level.map(|n| {
                format!(
                    "At the forecast demand, {} funding of {n}% would cover all three months.",
                    DEPARTMENTS[i].to_lowercase()
                )
            })
        });
        let hint = if lowest < 0 {
            "The treasury runs dry before the end of this forecast."
        } else if q.relief {
            "The city needs its one-time emergency grant. Revisit the budget before it runs out."
        } else if q.net[2] < 0 {
            "The last month still needs more revenue or lower costs."
        } else if let Some(suggestion) = &repair {
            suggestion.as_str()
        } else if unmet != [0; 3] {
            "Check utility coverage before committing to lower funding."
        } else {
            "All three statements fit within the treasury."
        };
        label(&p, x, y + 479., hint, 14., SOFT);
        if button(
            ui,
            rect(x + 744., y + 440., 216., 43.),
            if row == 0 {
                "Back to comparison"
            } else {
                "Review changes"
            },
            true,
            GOLD,
        ) {
            if row > 0 {
                self.selected = row - 1;
            }
            self.preview = None;
        }
    }
}
