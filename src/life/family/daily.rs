use super::*;

impl Household {
    pub(super) fn grow(p: &mut Person, now: u64) {
        let before = p.bio.stage();
        p.bio.age = (p.bio.age + 1).min(105);
        let after = p.bio.stage();
        if before != after {
            if after.student() && !before.student() {
                p.work = Career::new(Trade::Student);
            }
            if after == Stage::Adult {
                let experience = (p.work.grade as u32) * 110;
                p.learn(Talent::Logic, experience, now);
                p.work = Career::new(Trade::Freelance);
            }
            if after == Stage::Elder {
                p.bio.look.hair_tint = HAIR[6];
            }
            p.record(
                now,
                format!("Entered a new life stage · {}", after.name()),
                16,
                Cause::Grow,
                None,
                Venue::Home,
            );
        }
    }
    fn aging(&mut self, now: u64) {
        if self.lifespan == 0 {
            return;
        }
        for v in &mut self.contacts {
            let p = &mut v.person;
            p.birthday = p.birthday.saturating_add(1);
            if p.birthday >= self.lifespan {
                p.birthday = 0;
                Self::grow(p, now);
            }
        }
        let mut exits = vec![];
        let mut adults = self
            .members
            .iter()
            .filter(|p| p.bio.stage().adult())
            .count();
        for (idx, p) in self.members.iter_mut().enumerate() {
            p.birthday = p.birthday.saturating_add(1);
            if p.birthday < self.lifespan {
                continue;
            }
            p.birthday = 0;
            let was = p.bio.stage();
            Self::grow(p, now);
            let target = 88 + hash(p.id as u32) % 17;
            if u32::from(p.bio.age) >= target && adults > 1 {
                exits.push(idx);
                adults -= 1;
            } else if p.bio.stage() != was {
                self.journal.push_front(Entry {
                    time: now,
                    message: format!(
                        "{} is now {} · {}",
                        p.bio.first,
                        p.bio.age,
                        p.bio.stage().name()
                    ),
                    amount: 0,
                });
                self.journal.truncate(70);
            }
        }
        for i in exits.into_iter().rev() {
            let p = self.members.remove(i);
            let message = format!("Remembering {} · {} years", p.bio.name(), p.bio.age);
            for q in &mut self.members {
                q.record(
                    now,
                    message.clone(),
                    -20,
                    Cause::Loss,
                    Some(p.id),
                    Venue::Address(self.address),
                );
                q.queue.retain(|o| o.with() != Some(p.id));
                if q.task
                    .as_ref()
                    .is_some_and(|t| t.order.with() == Some(p.id))
                {
                    q.task = None;
                }
            }
            if self.selected == p.id {
                self.selected = self.members[0].id;
            }
            for item in &mut self.house.items {
                if item.owner == Some(p.id) {
                    item.owner = None;
                }
            }
            self.remembered.push(Keepsake {
                id: p.id,
                bio: p.bio,
                day: now,
                memories: p.history,
            });
            self.note(now, message);
            if self
                .decision
                .is_some_and(|c| c.lead == p.id || c.other == p.id)
            {
                self.decision = None;
            }
        }
    }
    fn books(&mut self, now: u64) {
        if now >= self.next_rent {
            self.next_rent += 7 * DAY;
            let rent = self.rent();
            let share = self.house.consumption(self.members.len() as u32);
            let utilities = 19 + 7 * self.members.len() as i64 + i64::from(share[0] + share[1]) / 8;
            let loan = self.loan.min(200);
            self.loan -= loan;
            let bill = rent + utilities + loan;
            let paid = self.cash.max(0).min(bill);
            self.money(
                now,
                -paid,
                format!("Home ${rent} · utilities ${utilities} · loan ${loan}"),
            );
            self.due += bill - paid;
            if self.due > 0 {
                self.note(
                    now,
                    format!("Housing arrears ${} · earn or sell to catch up", self.due),
                );
                for p in &mut self.members {
                    p.remember(now, "Unpaid bills", -16);
                }
            }
        }
        if self.due > 0 && self.cash > 350 {
            self.pay_due(now);
        }
    }
    pub fn monthly(&mut self, now: u64) {
        // This is their share of the city's existing aggregate receipt.
        // Do not pay it to the treasury a second time.
        let tax = self.district.tax(self.members.len());
        let paid = tax.min(self.cash.max(0));
        self.due += tax - paid;
        self.money(
            now,
            -paid,
            format!("Residential tax · {}%", self.district.rate),
        );
    }
    pub(super) fn hourly(&mut self, now: u64) {
        let hour = now % DAY / 60;
        self.repay_friends(now);
        if hour == 0 {
            self.aging(now);
            self.books(now);
            for c in &mut self.contacts {
                if c.until != 0 && c.until < now {
                    c.until = 0;
                }
            }
            for p in &mut self.members {
                for bond in &mut p.bonds {
                    if now.saturating_sub(bond.last_met) > DAY * 7
                        && !bond.relation.family()
                        && !bond.relation.couple()
                    {
                        bond.warmth -= bond.warmth.signum();
                    }
                }
            }
        }
        if hour == 7 {
            let pension = 45
                * self
                    .members
                    .iter()
                    .filter(|p| p.work.trade == Trade::Retired)
                    .count() as i64;
            if pension > 0 {
                self.money(now, pension, "Pension");
            }
        }
        if hour == 16 && (now / DAY).is_multiple_of(2) {
            self.story(now);
        }
        if let Some(c) = self.decision
            && (c.due <= now || !self.alert)
        {
            let preferred = c.suggested(self);
            if self.decide(preferred, now).is_err() {
                let _ = self.decide(2, now);
            }
        }
        for i in 0..self.members.len() {
            if let Some((a, _, end)) = self.obligation(i, now)
                && hour * 60 >= u64::from(end)
            {
                let unreachable = self.opening(&self.members[i], a).is_err();
                let p = &mut self.members[i];
                p.work.missed = p.work.missed.saturating_add(1);
                p.work.last_shift = Some(now / DAY);
                p.work.score = (p.work.score - 15).max(-100);
                let reason = if unreachable {
                    "route or service unavailable"
                } else {
                    "did not leave in time"
                };
                let mut message = format!(
                    "{} missed {} · {reason}",
                    p.bio.first,
                    if a == Act::School { "school" } else { "work" }
                );
                if a == Act::Shift && p.work.score < -40 {
                    p.work = Career::new(Trade::None);
                    message = format!("{} lost a job after repeated absences", p.bio.first);
                }
                p.remember(now, message.clone(), -13);
                self.note(now, message);
            }
        }
        let cold = self.district.power()
            && self
                .house
                .items
                .iter()
                .any(|o| o.at.is_some() && o.on && o.condition > 0 && o.form() == Form::Fridge);
        self.pantry.unpowered = if cold {
            0
        } else {
            self.pantry.unpowered.saturating_add(1)
        };
        if self.pantry.unpowered >= 5 || now.saturating_sub(self.pantry.cooked) >= DAY * 2 {
            if self.pantry.meals > 0 {
                self.pantry.meals = 0;
                self.note(
                    now,
                    if cold {
                        "Old leftovers were thrown out"
                    } else {
                        "Five hours without refrigeration spoiled the leftovers"
                    },
                );
            }
            if !cold && hour.is_multiple_of(4) {
                self.pantry.fresh = self.pantry.fresh.saturating_sub(1);
            }
        }
        if self.pantry.fresh == 0 && self.pantry.meals == 0 && self.cash < 30 && hour == 7 {
            self.pantry.fresh = 6;
            self.note(now, "Neighbours dropped off a grocery bag");
        }
        if hour == 11 && !self.district.refuse() {
            self.pantry.mess = (self.pantry.mess + 4).min(100);
        }
        if hour.is_multiple_of(6) {
            for i in &mut self.house.items {
                if i.at.is_some() && i.growth > 0 && self.district.water() {
                    i.growth = (i.growth + 8).min(100);
                }
            }
            if self.pantry.mess > 12 {
                for p in &mut self.members {
                    p.satisfy(Need::Clean, -6.);
                    p.satisfy(Need::Fun, -3.);
                }
            }
        }
    }
}
