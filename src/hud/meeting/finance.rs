use super::*;

impl Game {
    pub(super) fn tax_page(&mut self, ui: &mut Ui, m: &mut Meeting, x: f32, y: f32) {
        let p = ui.painter().clone();
        label(&p, x, y + 11., "Tax rates by wealth", 19., PAPER);
        label(
            &p,
            x,
            y + 39.,
            "The base moves all three rates. Adjust a group by up to four points. Farms pay the industry rate.",
            14.,
            SOFT,
        );
        for (i, caption) in ["Base rate", CLASSES[0], CLASSES[1], CLASSES[2]]
            .iter()
            .enumerate()
        {
            centered(
                &p,
                x + 213. + i as f32 * 156.,
                y + 75.,
                caption,
                14.,
                if i == 0 { GOLD } else { PAPER },
            );
        }
        right(&p, x + 940., y + 75., "Monthly tax", 14., PAPER);
        let mut changed = false;
        for (sector, name) in SECTOR_NAMES.iter().enumerate() {
            let at = y + 120. + sector as f32 * 73.;
            well(&p, rect(x, at - 31., 960., 66.));
            let zone = [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Office][sector];
            label(&p, x + 18., at, *name, 16., zone_color(zone));
            let base = self.city.base_rate(sector);
            let diff = stepper(
                ui,
                x + 213.,
                at,
                format!("{base}%"),
                base > 0,
                base < council::TOP_RATE,
                GOLD,
            );
            if diff != 0 {
                *self.city.base_rate_mut(sector) = base.saturating_add_signed(diff);
                changed = true;
            }
            for class in 0..3 {
                let rate = self.city.rate(sector, class);
                let adjust = self.city.council.shades[sector][class];
                let cx = x + 369. + class as f32 * 156.;
                let diff = stepper(
                    ui,
                    cx,
                    at - 7.,
                    format!("{rate}%"),
                    rate > 0 && adjust > -council::SHADE,
                    rate < council::TOP_RATE && adjust < council::SHADE,
                    if rate > 9 { AMBER } else { PAPER },
                );
                if diff != 0 {
                    // Keep an adjustment at the edge of a capped rate responsive.
                    self.city.council.shades[sector][class] =
                        (rate as i8 + diff - base as i8).clamp(-council::SHADE, council::SHADE);
                    changed = true;
                }
                let bid = self.simulation.stats.market.bids[sector][class];
                centered(&p, cx, at + 19., demand_text(bid), 12., demand_color(bid));
            }
            let s = &self.simulation.stats;
            right(
                &p,
                x + 941.,
                at - 6.,
                money(s.ledger.receipts[sector]),
                16.,
                PAPER,
            );
            let gain = s.tax_yield(&self.city, sector, 1) - s.ledger.receipts[sector];
            right(
                &p,
                x + 941.,
                at + 17.,
                format!("+1 pt  {}{}", if gain >= 0 { "+" } else { "" }, money(gain)),
                12.,
                SOFT,
            );
        }
        if changed {
            self.recalculate(m);
        }
        label(&p, x, y + 411., "What changes when rates rise?", 16., GOLD);
        label(
            &p,
            x,
            y + 441.,
            "Demand below each rate reflects the jobs, skills and customers in your city. Rates over 9% also reduce occupancy.",
            14.,
            PAPER,
        );
        label(
            &p,
            x,
            y + 468.,
            "The +1 point estimate uses today's occupied space. Actual receipts change as residents and employers move.",
            14.,
            SOFT,
        );
    }
    pub(super) fn demand_page(&mut self, ui: &mut Ui, m: &mut Meeting, x: f32, y: f32) {
        let p = ui.painter().clone();
        let s = &self.simulation.stats;
        let market = &s.market;
        label(&p, x, y + 12., "Who wants to move in?", 19., PAPER);
        if button(
            ui,
            rect(x + 788., y, 172., 30.),
            "Adjust tax rates",
            false,
            GOLD,
        ) {
            m.page = Taxes;
        }
        label(
            &p,
            x,
            y + 42.,
            "Demand by wealth. Positive values favour construction. A negative value means more space than buyers.",
            14.,
            SOFT,
        );
        for (i, name) in CLASSES.into_iter().enumerate() {
            centered(&p, x + 344. + 242. * i as f32, y + 76., name, 14., SOFT);
        }
        for (i, z) in [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Office]
            .into_iter()
            .enumerate()
        {
            let at = y + 107. + 44. * i as f32;
            well(&p, rect(x, at - 18., 960., 40.));
            label(&p, x + 14., at, z.name(), 15., zone_color(z));
            let count = s.occupied[z.index()]
                + if z == Zone::Industry {
                    s.occupied[Zone::Farm.index()]
                } else {
                    0
                };
            right(&p, x + 192., at, number(count), 14., PAPER);
            for (j, &v) in market.bids[i].iter().enumerate() {
                let start = x + 308. + j as f32 * 242.;
                let tint = demand_color(v);
                let bar = rect(start - 73., at - 4., 146., 11.);
                p.rect_filled(bar, 0, FACE);
                p.rect_filled(
                    rect(start + 73. * v.min(0.), at - 4., 73. * v.abs(), 11.),
                    0,
                    tint,
                );
                line(&p, pos2(start, at - 8.), pos2(start, at + 11.), PAPER);
                right(
                    &p,
                    start + 138.,
                    at + 1.,
                    format!("{:+.0}%", 100. * v),
                    14.,
                    tint,
                );
            }
        }
        let gap = market.jobs_gap;
        let metrics = [
            (
                "Labour market",
                if gap > 0 {
                    format!("{} jobs needed", number(gap as u32))
                } else {
                    format!("{} extra jobs", number(gap.unsigned_abs()))
                },
                format!(
                    "{} jobs for {} residents",
                    number(s.jobs()),
                    number(s.population())
                ),
            ),
            (
                "Local goods",
                format!(
                    "{} made   /   {} ordered",
                    number(market.goods),
                    number(market.orders)
                ),
                if market.goods >= market.orders {
                    "Supply supports local shopping."
                } else {
                    "Shops must bring in extra stock."
                }
                .to_owned(),
            ),
            (
                "Workforce skills",
                format!(
                    "{}   ·   {} trained workers",
                    percent(s.skill),
                    number(market.professionals)
                ),
                "Offices grow at 12%, 30%, then 58%.".into(),
            ),
            (
                "Visitors",
                format!(
                    "{} visits   ·   {} earned",
                    number(s.visitors),
                    money(s.ledger.tourism)
                ),
                "Two visitors per shop job can spend.".into(),
            ),
            (
                "Household wealth",
                s.residents_by_class.map(number).join("   /   "),
                "Modest, middle and wealthy residents".into(),
            ),
            (
                "Living conditions",
                format!(
                    "{} healthy   ·   {} crime risk",
                    percent(s.health),
                    percent(s.crime)
                ),
                format!("{} average approval", percent(s.approval)),
            ),
        ];
        for (i, (key, value, note)) in metrics.into_iter().enumerate() {
            let x = x + (i % 3) as f32 * 324.;
            let y = y + 284. + (i / 3) as f32 * 105.;
            well(&p, rect(x, y, 312., 96.));
            label(&p, x + 15., y + 19., key, 14., GOLD);
            label(&p, x + 15., y + 46., value, 16., PAPER);
            label(&p, x + 15., y + 73., note, 13., SOFT);
        }
    }
    pub(super) fn loans_page(&mut self, ui: &mut Ui, m: &mut Meeting, x: f32, y: f32) {
        let p = ui.painter().clone();
        label(&p, x, y + 12., "Loans and bonds", 19., PAPER);
        label(
            &p,
            x,
            y + 42.,
            "Borrow for lasting improvements. Payments start next month. Pay early to save half the remaining interest.",
            14.,
            SOFT,
        );
        let mut transaction = None;
        for (i, offer) in OFFERS.iter().enumerate() {
            let at = y + 69. + i as f32 * 126.;
            well(&p, rect(x, at, 960., 117.));
            label(&p, x + 18., at + 23., offer.name, 17., GOLD);
            let loan = self.city.council.loan(i);
            let months = loan.map_or(offer.months, |l| l.left);
            let total = i64::from(months) * offer.payment;
            label(
                &p,
                x + 18.,
                at + 54.,
                if loan.is_some() {
                    format!("{} left in scheduled payments", money(total))
                } else {
                    format!(
                        "Borrow {}   ·   Total interest {}",
                        money(offer.amount),
                        money(total - offer.amount)
                    )
                },
                16.,
                PAPER,
            );
            label(
                &p,
                x + 18.,
                at + 86.,
                format!("{}/month for {} months", money(offer.payment), months),
                14.,
                SOFT,
            );
            let confirming = m.confirm == Some(i);
            let cash = loan.map_or(offer.amount, |l| -l.settlement());
            let balance = self.simulation.stats.ledger.net()
                + if loan.is_some() {
                    offer.payment
                } else {
                    -offer.payment
                };
            label(&p, x + 401., at + 24., "After this decision", 13., SOFT);
            label(
                &p,
                x + 401.,
                at + 54.,
                format!("Treasury   {}", money(self.city.cash + cash)),
                15.,
                PAPER,
            );
            label(
                &p,
                x + 401.,
                at + 86.,
                format!("Balance   {}/month", money(balance)),
                14.,
                sign(balance),
            );
            if let Some(lock) = self.city.lock(offer.level) {
                centered(&p, x + 800., at + 56., lock, 13., SOFT);
            } else if loan.is_some() && self.city.cash + cash < 0 {
                centered(
                    &p,
                    x + 800.,
                    at + 44.,
                    format!("{} to pay off", money(-cash)),
                    14.,
                    AMBER,
                );
                centered(&p, x + 800., at + 70., "Not enough cash", 14., SOFT);
            } else {
                let verb = if loan.is_some() { "Repay" } else { "Borrow" };
                let caption = if confirming {
                    format!("Confirm   ·   {}", money(cash.abs()))
                } else {
                    format!("{verb}   {}", money(cash.abs()))
                };
                if button(
                    ui,
                    rect(x + 684., at + if confirming { 17. } else { 37. }, 244., 40.),
                    &caption,
                    confirming,
                    GOLD,
                ) {
                    if confirming {
                        transaction = Some((i, loan.is_some()));
                    } else {
                        m.confirm = Some(i);
                    }
                }
                if confirming
                    && button(
                        ui,
                        rect(x + 684., at + 64., 244., 32.),
                        "Cancel",
                        false,
                        GOLD,
                    )
                {
                    m.confirm = None;
                }
            }
        }
        if let Some((i, pay)) = transaction {
            let result = if pay {
                self.city.repay(i)
            } else {
                self.city.borrow(i)
            };
            match result {
                Ok(()) => self.recalculate(m),
                Err(reason) => m.feedback = reason.into(),
            }
        }
        let owed = self.city.council.repayments();
        label(
            &p,
            x,
            y + 473.,
            format!("Current payments   {}/month", money(owed)),
            16.,
            if owed > 0 { AMBER } else { PAPER },
        );
    }
}
fn demand_color(v: f32) -> Color {
    if v < 0. {
        RED
    } else if v > 0.035 {
        GOOD
    } else {
        SOFT
    }
}
fn demand_text(v: f32) -> String {
    format!("Demand {:+.0}%", 100. * v)
}
