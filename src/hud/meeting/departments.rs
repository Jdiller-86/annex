use super::*;

impl Game {
    pub(super) fn departments_page(
        &mut self,
        ui: &mut Ui,
        m: &mut Meeting,
        x: f32,
        y: f32,
    ) -> bool {
        let p = ui.painter().clone();
        label(&p, x, y + 11., "Department funding", 19., PAPER);
        label(
            &p,
            x,
            y + 39.,
            "Each 5% cut reduces service. Above 100%, an extra 5% buys 3% more output. Transit schedules are managed separately.",
            14.,
            SOFT,
        );
        for (key, dx) in [
            ("Budget", 274.),
            ("Output", 420.),
            ("Monthly cost", 568.),
            ("Current pressure", 728.),
        ] {
            centered(&p, x + dx, y + 70., key, 14., SOFT);
        }
        let mut changed = false;
        for (i, name) in DEPARTMENTS.iter().enumerate() {
            let cy = y + 104. + i as f32 * 48.;
            well(&p, rect(x, cy - 21., 960., 44.));
            label(&p, x + 15., cy, *name, 15., PAPER);
            let old = self.city.council.funding[i];
            let diff = stepper(
                ui,
                x + 274.,
                cy,
                format!("{old}%"),
                old > 50,
                old < 150,
                GOLD,
            );
            if diff != 0 {
                self.city.council.funding[i] = old.saturating_add_signed(diff * 5).clamp(50, 150);
                changed = true;
            }
            let s = &self.simulation.stats;
            centered(
                &p,
                x + 420.,
                cy,
                percent(council::output(old)),
                15.,
                if old < 100 { AMBER } else { PAPER },
            );
            right(&p, x + 607., cy, money(s.departmental[i]), 15., PAPER);
            let layer = Layer::for_service(FAMILIES[i]);
            let (usage, warn) = if i < 3 {
                (
                    format!(
                        "{} / {}",
                        number(s.supply.demand_units(i)),
                        number(s.supply.capacity[i] as u32)
                    ),
                    s.unmet[i] > 0,
                )
            } else {
                let overloaded = self
                    .city
                    .sites
                    .iter()
                    .zip(&self.simulation.civic.loads)
                    .filter(|(site, l)| {
                        site.kind.family() == FAMILIES[i]
                            && l.capacity > 0
                            && l.people > l.capacity as f32
                    })
                    .count();
                if overloaded > 0 {
                    (format!("{overloaded} overloaded"), true)
                } else {
                    let poor = s.low_reach[i - 3];
                    (
                        format!("{} underserved", number(poor)),
                        poor > 0 && poor > s.population() / 4,
                    )
                }
            };
            centered(
                &p,
                x + 728.,
                cy,
                usage,
                14.,
                if warn { AMBER } else { GOOD },
            );
            if button(
                ui,
                rect(x + 848., cy - 15., 98., 30.),
                "View map",
                false,
                GOLD,
            ) {
                self.tools.pane = Pane::Data;
                self.pick_tool(Tool::Inspect);
                self.tools.guide = None;
                self.overlay = layer;
                return true;
            }
        }
        if changed {
            self.recalculate(m);
        }
        label(
            &p,
            x,
            y + 484.,
            "Pressure shows utility need / supply, overloaded buildings or residents with poor access to the basic service.",
            13.,
            SOFT,
        );
        false
    }

    pub(super) fn policy_page(&mut self, ui: &mut Ui, m: &mut Meeting, x: f32, y: f32) {
        let p = ui.painter().clone();
        label(&p, x, y + 11., "Citywide policies", 19., PAPER);
        right(
            &p,
            x + 955.,
            y + 12.,
            format!(
                "Current cost   {}/mo",
                money(self.simulation.stats.ledger.policies)
            ),
            16.,
            GOLD,
        );
        label(
            &p,
            x,
            y + 39.,
            "Monthly cost follows your population and employment. District rules stay in place.",
            14.,
            SOFT,
        );
        for (i, act) in ACTS.into_iter().enumerate() {
            let x = x + (i % 2) as f32 * 484.;
            let at = y + 59. + (i / 2) as f32 * 74.;
            let on = self.city.council.runs(act);
            let lock = self.city.lock(act.level());
            well(&p, rect(x, at, 476., 69.));
            let color = if on {
                GOOD
            } else if lock.is_some() {
                SOFT
            } else {
                PAPER
            };
            label(&p, x + 14., at + 17., act.name(), 15., color);
            right(
                &p,
                x + 336.,
                at + 17.,
                format!("{}/mo", money(act.cost(&self.simulation.stats))),
                13.,
                SOFT,
            );
            let detail = p.layout(act.effect().into(), FontId::proportional(13.), SOFT, 324.);
            p.galley(pos2(x + 14., at + 30.), detail, SOFT);
            let r = rect(x + 349., at + 17., 112., 35.);
            if let Some(help) = lock {
                blank(&p, r);
                centered(
                    &p,
                    r.center().x,
                    r.center().y,
                    crate::career::MILESTONES[act.level() as usize].name,
                    13.,
                    SOFT,
                );
                ui.interact(r, ui.scope_id().with(("lock", i)), Sense::hover())
                    .on_hover_text(help);
            } else if button(ui, r, if on { "On   ·   Stop" } else { "Start" }, on, GOOD) {
                self.city.council.toggle(act);
                self.recalculate(m);
            }
        }
    }
}
