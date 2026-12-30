use super::*;

fn effect(kind: family::Project) -> String {
    let impact = kind.impact();
    format!(
        "Local {}   +{} pts   ·   45 days",
        impact.title(),
        impact.strength()
    )
}

impl Desk {
    pub(super) fn projects(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let p = ui.painter();
        let i = f.selected_index();
        let m = &f.members[i];
        let board = &m.projects;
        let wide = r.width();
        if let Some(c) = board.current {
            let kind = c.kind;
            let left = c.end.saturating_sub(now);
            fit_text(p, inset(r, 3., 0., wide - 6., 26.), kind.name(), 18., GOLD);
            txt(
                p,
                r.left() + 3.,
                r.top() + 45.,
                format!("{}d {}h {}m left", left / DAY, left % DAY / 60, left % 60),
                14.,
                PAPER,
            );
            tail(
                p,
                r.right() - 4.,
                r.top() + 45.,
                format!("{}   +35 points", money(kind.grant())),
                14.,
                FOAM,
            );
            wrap(
                p,
                inset(r, 3., 67., wide - 6., 53.),
                kind.pitch(),
                14.,
                SOFT,
            );
            for (k, step) in kind.steps().into_iter().enumerate() {
                let b = inset(r, 0., 125. + 41. * k as f32, wide, 38.);
                well(p, b);
                let done = k < c.completed as usize;
                let current = k == c.completed as usize;
                let color = if done {
                    GRASS
                } else if current {
                    FOAM
                } else {
                    SOFT
                };
                if done {
                    glyph(p, Icon::Check, b.left_center() + v(21., 0.), 20., color);
                } else {
                    mid(
                        p,
                        inset(b, 4., 0., 32., b.height()),
                        (k + 1).to_string(),
                        15.,
                        color,
                    );
                }
                txt(p, b.left() + 41., b.center().y, step.name(), 14., color);
                if current {
                    tail(p, b.right() - 9., b.center().y, "Next", 13., color);
                }
            }
            let plan = inset(r, 0., 256., wide, 34.);
            let busy = m
                .task
                .as_ref()
                .is_some_and(|t| t.order.act == c.next() && t.began >= c.started)
                || m.queue.iter().any(|o| o.act == c.next());
            let d = match f.suggest(i, c.next(), now) {
                _ if busy => {
                    mid(p, plan, "In your plan", 14., FOAM);
                    "Finish the current step to continue.".to_string()
                }
                Ok(o) => {
                    if action(ui, plan, "Plan next step", FOAM) {
                        self.send(Command::Do(o));
                    }
                    let where_ = o
                        .with()
                        .and_then(|id| f.person(id))
                        .map(|p| p.bio.first.as_str())
                        .or_else(|| {
                            o.on()
                                .and_then(|id| f.house.item(id))
                                .map(|v| v.product.spec().name)
                        })
                        .or_else(|| o.act.place(m).map(|k| k.name()))
                        .unwrap_or("At home");
                    format!(
                        "{where_}   ·   {} min   ·   {}",
                        o.act.time(m),
                        money(o.act.price(m))
                    )
                }
                Err(why) => {
                    disabled(ui, plan, "Plan next step", why);
                    why.to_string()
                }
            };
            wrap(p, inset(r, 3., 301., wide - 6., 40.), d, 13.5, PAPER);
            txt(p, r.left() + 4., r.top() + 361., effect(kind), 14., FOAM);
            wrap(
                p,
                inset(r, 4., 381., wide - 8., 44.),
                "Benefits nearby residents within 275 m of the final venue or the host's home.",
                13.5,
                SOFT,
            );
            if button(
                ui,
                rect(r.left(), r.bottom() - 31., wide, 31.),
                "Withdraw and wait until tomorrow",
                false,
            ) {
                self.send(Command::Project(None));
            }
            return;
        }
        txt(
            p,
            r.left() + 4.,
            r.top() + 13.,
            "Community board",
            15.,
            GOLD,
        );
        tail(
            p,
            r.right() - 4.,
            r.top() + 13.,
            format!("{} completed", board.finished),
            13.,
            SOFT,
        );
        let options = f.offers(i, now);
        if options.is_empty() {
            wrap(
                p,
                inset(r, 5., 46., wide - 10., 92.),
                if board.next > now {
                    "The next set of projects arrives tomorrow."
                } else {
                    "No matches today. Make connections, add equipment at home or connect to more places."
                },
                14.,
                PAPER,
            );
        } else {
            let step = ((r.height() - 85.) / 3.).min(148.);
            for (k, kind) in options.iter().copied().enumerate() {
                let b = inset(r, 0., 31. + step * k as f32, wide, step - 5.);
                well(p, b);
                fit_text(
                    p,
                    inset(b, 9., 6., wide - 87., 21.),
                    kind.name(),
                    15.5,
                    PAPER,
                );
                tail(
                    p,
                    b.right() - 9.,
                    b.top() + 17.,
                    money(kind.grant()),
                    14.,
                    GOLD,
                );
                wrap(
                    p,
                    inset(b, 9., 31., wide - 18., 41.),
                    kind.pitch(),
                    13.5,
                    SOFT,
                );
                let y = b.height() - 37.;
                fit_text(
                    p,
                    inset(b, 9., y, wide - 119., 30.),
                    effect(kind),
                    12.5,
                    FOAM,
                );
                let choose = plate(ui, inset(b, wide - 104., y, 97., 30.), false);
                mid(p, choose.rect, "Take project", 13.5, PAPER);
                let summary = kind.steps().map(|a| a.name()).join("  →  ");
                if choose.on_hover_text(summary).clicked() {
                    self.send(Command::Project(Some(kind)));
                }
            }
        }
        let current = f.projects.iter().filter(|v| v.end > now).count();
        let footer = if current > 0 {
            format!(
                "{current} local projects in effect. Finish a new one within five days to earn 35 points."
            )
        } else {
            "Finish three steps in five days. Earn 35 points and help nearby residents.".into()
        };
        wrap(
            p,
            rect(r.left() + 4., r.bottom() - 47., wide - 8., 45.),
            footer,
            13.5,
            SOFT,
        );
    }
}
