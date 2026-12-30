use super::*;

pub(crate) fn facing(a: Spot, b: Spot) -> u8 {
    let (x, z) = (b.x - a.x, b.z - a.z);
    if x.abs() > z.abs() {
        if x < 0 { 1 } else { 3 }
    } else if z < 0 {
        2
    } else {
        0
    }
}

impl Household {
    pub fn obligation(&self, idx: usize, now: u64) -> Option<(Act, u16, u16)> {
        let p = &self.members[idx];
        let job = p.work.trade;
        let shift = job.shift()?;
        if !job.weekday(now / DAY) || p.work.last_shift == Some(now / DAY) {
            return None;
        }
        let act = if job == Trade::Student {
            Act::School
        } else {
            Act::Shift
        };
        let travel = self.opening(p, act).map_or(12, |(_, m)| m);
        Some((
            act,
            shift.start.saturating_sub(travel + 12),
            shift.start + shift.hours * 60,
        ))
    }
    fn decay(&mut self, i: usize, now: u64) {
        let p = &mut self.members[i];
        let condition = self.district.live;
        let activity = p.task.as_ref().filter(|t| t.started).map(|t| t.order.act);
        let sleeping = matches!(activity, Some(Act::Sleep | Act::Nap));
        let away = p.task.as_ref().is_some_and(Task::away);
        let night = now % DAY >= 1200 || now % DAY < 360;
        let at_work = matches!(activity, Some(Act::Shift | Act::School));
        let hunger = if sleeping {
            0.034
        } else if at_work {
            0.067
        } else {
            0.114
        };
        p.satisfy(Need::Food, -hunger);
        if !sleeping {
            let energy = if night && p.has(Trait::Night)
                || (300..660).contains(&(now % DAY)) && p.has(Trait::Morning)
            {
                0.038
            } else if p.sick {
                0.094
            } else if p.has(Trait::Energetic) {
                0.062
            } else {
                0.071
            };
            p.satisfy(Need::Rest, -energy);
        }
        p.satisfy(
            Need::Bladder,
            -if sleeping {
                0.023
            } else if at_work {
                0.036
            } else {
                0.131
            },
        );
        p.satisfy(
            Need::Clean,
            -if sleeping {
                0.012
            } else if away {
                0.039
            } else {
                0.042 + 0.024 * condition.pollution
            },
        );
        if !sleeping {
            let company = if p.has(Trait::Social) {
                0.066
            } else if p.has(Trait::Shy) || p.has(Trait::Independent) {
                0.028
            } else {
                0.042
            };
            let fun = if p.has(Trait::Playful) { 0.078 } else { 0.057 };
            p.satisfy(Need::Company, -company);
            p.satisfy(Need::Fun, -fun);
        }
        if now.is_multiple_of(15) {
            let unwell =
                p.need(Need::Food) < 9. || p.need(Need::Clean) < 8. || p.need(Need::Rest) < 6.;
            let exposure =
                condition.pollution.min(1.) + if self.district.refuse() { 0. } else { 0.22 };
            let harm = if p.perk(Perk::Vital) { 0.16 } else { 0.38 };
            let health = if unwell {
                -0.64
            } else {
                0.065 + 0.085 * condition.health + if sleeping { 0.14 } else { 0. }
            };
            p.satisfy(Need::Health, health - harm * exposure);
            if !p.sick && p.need(Need::Health) < 36. {
                p.sick = true;
                p.remember(
                    now,
                    "Fell ill. Rest, care or a clinic visit would help.",
                    -12,
                );
                let note = format!("{} is unwell", p.bio.first);
                self.note(now, note);
            } else if p.sick && p.need(Need::Health) >= 65. {
                p.sick = false;
                p.remember(now, "Feeling better", 13);
            }
        }
    }

    fn wants(&self, idx: usize, now: u64) -> Option<(Order, &'static str)> {
        use Act::*;
        let p = &self.members[idx];
        let t = (now % DAY) as u16;
        let auto = |order: Order, reason| Some((order.auto(), reason));
        let try_act = |act| self.preferred(idx, act, now);
        let possible = |act| self.available(idx, Order::new(act), now).is_ok();
        if p.autonomy == Policy::Manual {
            return None;
        }
        if let Some((act, start, end)) = self.obligation(idx, now)
            && t >= start
            && t < end.saturating_sub(30)
            && possible(act)
        {
            return auto(Order::new(act), "Leaving in time for the commute");
        }
        if p.need(Need::Bladder) < 32.
            && let Some(o) = try_act(Toilet)
        {
            return auto(o, "Needs a bathroom");
        }
        if let Some(o) = self.supper(idx, now) {
            return auto(o, "Sitting down to a meal together");
        }
        if p.need(Need::Food) < 39. || p.has(Trait::Foodie) && p.need(Need::Food) < 50. {
            if (p.has(Trait::Foodie) || p.has(Trait::Chef))
                && !(p.has(Trait::FrugalCook) && self.pantry.meals > 0)
                && self.pantry.fresh > 0
                && let Some(o) = try_act(if self.members.len() > 1 && self.pantry.meals < 2 {
                    Serve
                } else {
                    Meal
                })
            {
                return auto(o, "Would rather cook from scratch");
            }

            if self.pantry.meals > 0
                && let Some(o) = try_act(Eat)
            {
                return auto(o, "There are portions left from dinner");
            }
            let family = self.members.len() > 1
                && self.pantry.meals == 0
                && self.pantry.fresh >= 4
                && self
                    .members
                    .iter()
                    .all(|p| p.task.as_ref().is_none_or(|t| t.order.act != Serve));
            if family && let Some(o) = try_act(Serve) {
                return auto(o, "Making enough for the household");
            }
            if let Some(o) = try_act(Meal).or_else(|| try_act(Snack)) {
                return auto(o, "Hungry");
            }
            if self.pantry.fresh == 0
                && self.members.iter().all(|p| {
                    p.task
                        .as_ref()
                        .is_none_or(|t| !matches!(t.order.act, Deliver | Groceries))
                })
            {
                if possible(Groceries) {
                    return auto(Order::new(Groceries), "Restocking the kitchen");
                }
                if possible(Deliver) {
                    return auto(Order::new(Deliver), "Ordering groceries");
                }
            }
            if p.need(Need::Food) < 18. && possible(Takeaway) {
                return auto(Order::new(Takeaway), "The kitchen is unavailable");
            }
        }
        let bedtime = if p.bio.age < 13 {
            20 * 60
        } else if p.has(Trait::Night) {
            23 * 60 + 40
        } else if p.has(Trait::Morning) {
            21 * 60
        } else {
            22 * 60
        };
        let tired = p.need(Need::Rest) < 23.;
        if (t >= bedtime || t < 265) && p.need(Need::Rest) < 75. || tired {
            let choose = if t > 400 && t < 1060 && !p.sick {
                Nap
            } else {
                Sleep
            };
            if let Some(o) = try_act(choose).or_else(|| try_act(Nap)) {
                return auto(
                    o,
                    if tired {
                        "Needs to recover"
                    } else {
                        "Settling in for the night"
                    },
                );
            }
        }
        if (p.need(Need::Clean) < 35. || ((360..430).contains(&t) && p.need(Need::Clean) < 60.))
            && let Some(o) = try_act(Shower)
                .or_else(|| try_act(Bath))
                .or_else(|| try_act(Wash))
        {
            return auto(o, "Freshening up");
        }
        if p.autonomy == Policy::Help {
            return None;
        }
        if p.sick && possible(Hospital) {
            return auto(Order::new(Hospital), "Getting medical care");
        }
        if let Some((_, start, end)) = self.obligation(idx, now)
            && t < end
            && t + 50 >= start
        {
            if self.members[idx].work.trade == Trade::Student
                && self.district.travel(Place::School).is_none()
                && let Some(o) = try_act(Homework)
            {
                return auto(o, "Studying at home without a school");
            }
            return None;
        }
        if (t < 345 || t > bedtime) && p.need(Need::Rest) > 70. {
            return None;
        }
        if p.bio.age >= 13
            && let Some(child) = self.members.iter().find(|q| {
                q.bio.stage() == Stage::Toddler && q.id != p.id && q.need(Need::Food) < 42.
            })
        {
            let o = Order::person(Care, child.id);
            if self.available(idx, o, now).is_ok() {
                return auto(o, "Looking after the little one");
            }
        }
        if let Some(o) = self.company(idx, now) {
            return Some(o);
        }
        if p.need(Need::Company) < 29. && possible(Call) {
            return auto(Order::new(Call), "Missing friends");
        }
        if p.bio.stage().student()
            && (955..1030).contains(&t)
            && let Some(o) = try_act(Homework)
        {
            return auto(o, "Finishing homework");
        }
        if p.bio.age >= 13 {
            if self.pantry.mess
                >= if p.has(Trait::Tidy) || p.has(Trait::Methodical) {
                    2
                } else {
                    7
                }
                && let Some(o) = try_act(Dishes)
            {
                return auto(o, "Clearing the kitchen after dinner");
            }
            for i in &self.house.items {
                if i.at.is_none() {
                    continue;
                }
                let act = if i.condition
                    < if p.has(Trait::Maker)
                        || p.has(Trait::Inventor)
                        || p.bio.dream == Dream::Builder
                    {
                        55
                    } else {
                        10
                    } {
                    Fix
                } else if i.dirt
                    > if p.has(Trait::Tidy) || p.has(Trait::Perfectionist) {
                        25
                    } else {
                        73
                    }
                {
                    Clean
                } else if matches!(i.form(), Form::Planter | Form::Greenhouse)
                    && (p.has(Trait::Outdoors)
                        || p.has(Trait::Gardener)
                        || p.has(Trait::FrugalCook))
                    && now.is_multiple_of(35)
                {
                    if i.growth == 0 {
                        Plant
                    } else if i.growth == 100 {
                        Harvest
                    } else {
                        Tend
                    }
                } else {
                    continue;
                };
                let o = Order::item(act, i.id);
                if self.available(idx, o, now).is_ok() {
                    return auto(
                        o,
                        if act == Fix {
                            "Something needs fixing"
                        } else {
                            "Keeping the house in shape"
                        },
                    );
                }
            }
        }
        self.pastime(idx, now)
    }

    pub fn companion(&self, id: Id) -> Option<&Person> {
        self.members.iter().find(|p| {
            p.task.as_ref().is_some_and(|t| {
                t.started
                    && t.order.with() == Some(id)
                    && !matches!(t.order.act, Act::Invite | Act::Call | Act::Favor)
            })
        })
    }
    fn approach(&mut self, i: usize, t: &mut Task) {
        let p = &mut self.members[i];
        for _ in 0..2 {
            let Some(&q) = t.path.front() else {
                break;
            };
            p.facing = facing(p.at, q);
            let stairs = p.at.level != q.level;
            if stairs {
                t.stair_step += 1;
                if t.stair_step < 5 {
                    break;
                }
                t.stair_step = 0;
            }
            p.at = q;
            t.path.pop_front();
            if stairs {
                break;
            }
        }
    }
    fn start_use(&mut self, i: usize, t: &mut Task, now: u64) -> Why {
        use Act::*;
        let o = t.order;
        let a = o.act;
        if t.meeting.is_none() {
            self.available(i, o, now)?;
        }
        t.paid = a.price(&self.members[i]);
        if t.paid > 0 {
            self.money(now, -t.paid, a.name());
        }
        self.pantry.fresh -= a.ingredients();
        self.pantry.meals -= a.needs_meal();
        let mut facing_other = None;
        if let Some(id) = o.with()
            && self.at_home(id, now)
            && !matches!(a, Call | Favor | Invite)
        {
            let at = self.members[i].at;
            if let Some(k) = self.index(id)
                && self.members[k]
                    .task
                    .as_ref()
                    .is_some_and(|t| t.order.automatic && !t.started)
            {
                self.cancel(k, now);
            }
            if let Some(q) = self.person_mut(id) {
                q.facing = facing(q.at, at);
                facing_other = Some(q.at);
            }
        }
        let p = &mut self.members[i];
        if let Some(id) = o.on()
            && let Some(item) = self.house.item(id)
        {
            let c = item.center() * 2.;
            p.facing = if item.form().seat() {
                item.turn
            } else {
                facing(p.at, Spot::new(c.x as i16, c.y as i16, p.at.level))
            };
        } else if let Some(other) = facing_other {
            p.facing = facing(p.at, other);
        }
        if matches!(a, Shift | School) {
            p.work.last_shift = Some(now / DAY);
            p.work.day.minutes = [0; 5];
            p.work.day.delta = 0;
            p.work.day.paid = 0;
            if let Some(s) = p.work.trade.shift() {
                let left = (s.start + s.hours * 60).saturating_sub((now % DAY) as u16);
                t.minutes = left.max(30 + t.travel) + t.travel;
            }
        }
        t.started = true;
        t.began = now;
        Ok(())
    }

    fn interrupt(&self, t: &Task, now: u64) -> Option<&'static str> {
        if let Some(item) = t.order.on().and_then(|id| self.house.item(id))
            && t.order.act.needs_operator()
        {
            if item.form().powered() && (!item.on || !self.district.power()) {
                return Some("The power went out");
            }
            if item.form().plumbed() && !self.district.water() {
                return Some("The taps ran dry");
            }
        }
        if let Some(d) = t.place
            && t.meeting.is_none()
            && self.district.travel(d).is_none()
        {
            return Some("The route closed. Returned home");
        }
        if let Some(id) = t.order.with()
            && !matches!(t.order.act, Act::Call | Act::Invite | Act::Favor)
            && !self.at_home(id, now)
        {
            return Some("Their companion left");
        }
        None
    }

    fn doing(&mut self, i: usize, now: u64, next: &mut Id) {
        use Act::*;
        let Some(mut t) = self.members[i].task.take() else {
            return;
        };
        if t.walking() {
            self.approach(i, &mut t);
            self.members[i].task = Some(t);
            return;
        }
        if t.scheduled {
            if !t.started {
                t.began = now;
                t.started = true;
            }
            t.elapsed = (t.elapsed + 1).min(t.minutes - 1);
            self.members[i].task = Some(t);
            return;
        }
        if !t.started
            && let Err(reason) = self.start_use(i, &mut t, now)
        {
            if !t.order.automatic {
                self.note(now, format!("{} · {reason}", t.order.act.name()));
            }
            return;
        }
        if let Some(reason) = self.interrupt(&t, now) {
            let p = &mut self.members[i];
            p.remember(now, reason, -6);
            self.note(now, reason);
            return;
        }
        let sleep = if matches!(t.order.act, Sleep | Nap) {
            let p = &self.members[i];
            self.space_of(&t, p.at).map_or(1., |id| {
                let room = self.atmosphere(id, now, Some(p.id));
                if p.has(Trait::LightSleeper) {
                    (room.sleep() - room.noise * 0.31).max(0.38)
                } else {
                    room.sleep()
                }
            })
        } else {
            1.
        };
        let p = &mut self.members[i];
        t.elapsed += 1;
        let a = t.order.act;
        let boost = 0.81 + t.benefit as f32 * 0.09;
        let active = !t.away() || (t.elapsed >= t.travel && t.elapsed + t.travel < t.minutes);
        if active {
            match a {
                Sleep | Nap => {
                    let speed = (if p.perk(Perk::Rested) { 0.268 } else { 0.205 }) * boost * sleep;
                    p.satisfy(Need::Rest, speed);
                    p.satisfy(Need::Health, 0.007);
                }
                Rest => p.satisfy(Need::Rest, 0.46 * boost),
                Bath | Shower | Wash => p.satisfy(Need::Clean, if a == Wash { 3.6 } else { 6.8 }),
                Toilet => p.satisfy(Need::Bladder, 18.),
                Shift | School => {
                    if p.work
                        .trade
                        .shift()
                        .is_some_and(|s| (now % DAY) >= s.start as u64)
                    {
                        p.attend();
                    }
                    if t.elapsed == t.minutes / 2 {
                        p.satisfy(Need::Food, 47.);
                        p.satisfy(Need::Bladder, 43.);
                    }
                }
                Game | Watch | Music | Dance | Practice | Toy | Stretch | Read | Duet | Photo
                | Think | Paint | Workout => {
                    p.satisfy(Need::Fun, if a == Think { 0.6 } else { 1.02 * boost });
                    if matches!(a, Workout | Dance) {
                        p.satisfy(Need::Clean, -0.48);
                        p.satisfy(
                            Need::Rest,
                            if p.distinction(Talent::Sport) {
                                -0.105
                            } else {
                                -0.21
                            },
                        );
                    }
                }
                Chat | Hug | Date | Party | Joke | Share | Call | Visit | Flirt | Care | Teach => {
                    p.satisfy(Need::Company, 1.5)
                }
                _ => {}
            }
        }
        if t.order.automatic
            && t.elapsed > 10
            && !t.away()
            && !matches!(a, Shift | School | Meal | Serve | Snack | Toilet | Sleep)
        {
            // Do not let a hobby hold a resident past the bus or a crisis.
            let due = self.obligation(i, now).is_some_and(|(_, from, to)| {
                ((from as u64)..(to as u64 - 30)).contains(&(now % DAY))
            });
            if due || self.members[i].need(Need::Bladder) < 8. {
                return;
            }
        }
        if t.elapsed >= t.minutes || (a == Sleep && self.members[i].need(Need::Rest) >= 99.8) {
            self.finish(i, t, now, next);
        } else {
            self.members[i].task = Some(t);
        }
    }

    pub fn minute(&mut self, now: u64, next: &mut Id) {
        if now.is_multiple_of(60) {
            self.hourly(now);
            self.deadlines(now);
            self.refresh_wishes(now);
        }
        self.agenda(now);
        for c in self.contacts.iter_mut().chain(&mut self.guests) {
            if c.until > now
                && now.is_multiple_of(3)
                && !self.members.iter().any(|p| {
                    p.task
                        .as_ref()
                        .is_some_and(|t| t.order.together() == Some(c.person.id))
                })
            {
                let target = self
                    .house
                    .items
                    .iter()
                    .filter(|i| i.form().seat())
                    .find_map(|i| self.nav.near(i.id).first().copied());
                if let Some(at) = target
                    && let Some(path) = self.nav.path(c.person.at, &[at])
                    && let Some(&next) = path.first()
                {
                    c.person.facing = facing(c.person.at, next);
                    c.person.at = next;
                }
            }
        }
        for idx in 0..self.members.len() {
            self.decay(idx, now);
            if self.members[idx].task.is_some() {
                self.doing(idx, now, next);
                continue;
            }
            if self.partner(self.members[idx].id).is_some() {
                continue;
            }
            if let Some(order) = self.members[idx].queue.pop_front() {
                if let Err(why) = self.begin(idx, order, now, "Your plan") {
                    self.note(now, format!("{} · {why}", order.act.name()));
                }
                continue;
            }
            if now.saturating_sub(self.members[idx].last_idle) >= 6 {
                self.members[idx].last_idle = now;
                if let Some((o, reason)) = self.wants(idx, now) {
                    let _ = self.begin(idx, o, now, reason);
                }
            }
        }
    }
}
