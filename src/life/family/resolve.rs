//! Consequences happen once, at completion. Costs and per-minute physical
//! effects are already accounted for if a task is interrupted.
use super::*;

impl Person {
    pub(in crate::life) fn risky_joke(&self, listener: &Person) -> bool {
        listener.bond(self.id).map_or(0, |b| b.trust) < 40
            && self.level(Talent::Social) < 2
            && !self.has(Trait::Witty)
            && (listener.has(Trait::Shy) || listener.has(Trait::Anxious))
    }
}

impl Household {
    fn social_result(&mut self, i: usize, id: Id, a: Act, now: u64) {
        use Act::*;
        let Some(other) = self.person(id) else {
            return;
        };
        let target = other.bio.first.clone();
        let p = &self.members[i];
        let name = p.bio.first.clone();
        let actor = p.id;
        let charming = p.perk(Perk::Charm) || p.has(Trait::Social);
        let skill = p.level(Talent::Social) as i16;
        let joke = a == Joke && p.risky_joke(other);
        let skilled_care = p.distinction(Talent::Care);
        let friend = p.distinction(Talent::Social);
        let care = p.level(Talent::Care) as f32 * 1.7
            + if skilled_care { 12. } else { 0. }
            + if p.has(Trait::Caring) { 15. } else { 0. };
        let (warm, trust, love) = match a {
            Argue => (-19, -14, -8),
            Sorry if p.has(Trait::Peacemaker) || other.has(Trait::Peacemaker) => (10, 17, 0),
            Sorry => (6, 11, 0),
            Chat if p.has(Trait::Listener) => (9, 10, 0),
            Hug if p.has(Trait::Warm) => (
                13,
                8,
                2 * i16::from(p.bond(id).is_some_and(|b| b.relation.couple())),
            ),
            Hug => (
                9,
                5,
                if p.bond(id).is_some_and(|b| b.relation.couple()) {
                    2
                } else {
                    0
                },
            ),
            Joke if joke => (-4, -1, 0),
            Joke => (10, 2, 0),
            Flirt if p.has(Trait::Romantic) => (7, 3, 17),
            Flirt => (5, 2, 14),
            Date => (10, 8, 18),
            Gift => (12, 4, 0),
            Split => (-20, -24, -100),
            Marry => (18, 24, 24),
            Propose => (12, 12, 12),
            Teach | Care => (10, 13, 0),
            Share | Duet => (12, 9, 0),
            Favor => (3, -2, 0),
            _ => (7, 5, 0),
        };
        let feeling = if warm < 0 {
            -12
        } else if matches!(a, Marry | Propose | Join) {
            21
        } else {
            7
        };
        let change = match a {
            Propose => Some(Kin::Partner),
            Marry => Some(Kin::Spouse),
            Split => Some(Kin::Friend),
            _ => None,
        };
        let cause = match a {
            Argue => Cause::Dispute,
            Sorry => Cause::Mended,
            Favor => Cause::Covered,
            Care if other.sick => Cause::Helped,
            _ => Cause::Moment(a),
        };
        let place = if a == Visit {
            Venue::Town(Place::Neighbour)
        } else {
            Venue::Address(self.address)
        };
        let call_back = p
            .shared(id)
            .filter(|m| now.saturating_sub(m.when) > 120 && now.saturating_sub(m.when) < 21 * DAY)
            .map(|m| m.cause);
        let message = if a == Sorry && call_back == Some(Cause::Dispute) {
            format!("{name} and {target} talked through their disagreement")
        } else if matches!(a, Chat | Invite | Call)
            && !p.repeated(Chat, now, 180)
            && let Some(topic) = call_back
        {
            let subject = match topic {
                Cause::Attended | Cause::Absent => "the school concert",
                Cause::Dispute | Cause::Mended => "what happened last time",
                Cause::Helped | Cause::Covered => "the favour",
                Cause::Lent | Cause::Repaid => "that loan",
                Cause::Moment(Marry) => "their wedding",
                Cause::Moment(Visit) => "their last visit",
                Cause::Moment(Share) => "a meal they shared",
                _ => "the last party",
            };
            format!("{name} and {target} talked about {subject}")
        } else if joke {
            format!("{name} told a joke that landed badly with {target}")
        } else {
            format!("{name} and {target} · {}", a.name())
        };
        let p = &mut self.members[i];
        let bond = p.bond_mut(id);
        bond.adjust(warm, trust, love, now);
        if let Some(state) = change {
            bond.relation = state;
        }
        if a == Favor {
            bond.favors = (bond.favors - 1).max(-20);
            p.work.last_shift = Some(now / DAY);
        }
        if matches!(a, Gift | Teach | Care) {
            p.bond_mut(id).favors = (p.bond(id).unwrap().favors + 1).min(20);
        }
        p.record(now, message.clone(), feeling, cause, Some(id), place);
        p.satisfy(Need::Company, if warm > 0 { 20. } else { -9. });
        if a == Share {
            p.satisfy(Need::Food, 64.);
            p.last_meal = now;
        }
        if matches!(a, Joke | Duet | Date) {
            p.satisfy(Need::Fun, 25.);
        }
        let q = self.person_mut(id).unwrap();
        let bonus = if warm > 0 {
            i16::from(charming) * 3 + skill / 3 + i16::from(friend) * 4
        } else {
            -2
        };
        let bond = q.bond_mut(actor);
        bond.adjust(warm + bonus, trust + bonus / 2, love, now);
        if let Some(state) = change {
            bond.relation = state;
        }
        if a == Favor {
            bond.favors = (bond.favors + 1).min(20);
        }
        if matches!(a, Gift | Teach | Care) {
            bond.favors = (bond.favors - 1).max(-20);
        }
        q.record(now, message.clone(), feeling, cause, Some(actor), place);
        q.satisfy(Need::Company, if warm > 0 { 28. } else { -12. });
        match a {
            Care => {
                q.satisfy(Need::Health, 19. + care);
                if q.need(Need::Health) > 74. {
                    q.sick = false;
                }
                q.satisfy(Need::Clean, 32. + care * 0.5);
                q.satisfy(Need::Food, 38.);
            }
            Teach => {
                q.learn(Talent::Logic, if skilled_care { 123 } else { 72 }, now);
                q.work.score = (q.work.score + 12).min(100);
            }
            Duet => {
                q.learn(Talent::Music, 34, now);
                q.satisfy(Need::Fun, 27.);
            }
            Share => {
                q.satisfy(Need::Food, 65.);
                q.last_meal = now;
            }
            Invite => {
                let at = self.arrival(now);
                if let Some(guest) = self.contacts.iter_mut().find(|c| c.person.id == id) {
                    guest.until = now + 240;
                    guest.person.at = at;
                }
            }
            Goodbye => {
                if let Some(c) = self
                    .contacts
                    .iter_mut()
                    .chain(&mut self.guests)
                    .find(|c| c.person.id == id)
                {
                    c.until = 0;
                }
            }
            Join => {
                if self.extra > 0
                    && self.members.len() < LIMIT
                    && let Some(k) = self.contacts.iter().position(|c| c.person.id == id)
                {
                    let mut arrival = self.contacts.remove(k).person;
                    for m in &mut self.members {
                        if let Some(b) = m.bonds.iter_mut().find(|b| b.other == id)
                            && b.relation == Kin::Stranger
                        {
                            b.relation = Kin::Housemate;
                        }
                        arrival.bond_mut(m.id);
                    }
                    self.members.push(arrival);
                    self.extra -= 1;
                }
            }
            _ => {}
        }
        self.note(now, message);
    }

    fn shift_done(&mut self, i: usize, task: &Task, now: u64) {
        let p = &mut self.members[i];
        let job = p.work.trade;
        let Some(shift) = job.shift() else {
            return;
        };
        let start = task.began % DAY + u64::from(task.travel);
        let delay = start.saturating_sub(shift.start as u64).min(600) as i64;
        let level = p.level(shift.talent);
        let punctual = delay < 12;
        let funded = task
            .place
            .and_then(|d| self.district.at(d))
            .map_or(100, |d| d.funded);
        let quality = if p.sick || p.mood(now) < 40 { -8 } else { 9 };
        let change = quality
            + i16::from(level) * 2
            + p.work.day.score()
            + i16::from(p.has(Trait::Driven)) * 6
            + if punctual {
                4
            } else {
                -(delay.min(80) as i16 / 3)
            }
            + (funded as i16 - 100) / 14;
        p.work.day.delta = (p.work.score + change).clamp(-100, 100) - p.work.score;
        p.work.score = (p.work.score + change).clamp(-100, 100);
        p.work.days = p.work.days.saturating_add(1);
        if p.work.days.is_multiple_of(6) {
            p.work.leave = (p.work.leave + 1).min(5);
        }
        let name = p.bio.first.clone();
        let credit = shift.pay(p.work.grade);
        let pay = credit * (shift.hours as i64 * 60 - delay).max(0) / (shift.hours as i64 * 60);
        p.work.day.paid = pay;
        let promotion = p.work.grade < 10 && p.work.score >= 90 && level + 2 >= p.work.grade;
        if promotion {
            p.work.grade += 1;
            p.work.score = 29;
            p.points = p.points.saturating_add(30);
            p.record(
                now,
                format!("Promoted to {}", shift.title(p.work.grade)),
                18,
                Cause::Promotion,
                None,
                task.place.map_or(Venue::Home, Venue::Town),
            );
        }
        let grade = p.work.grade;
        if job == Trade::Student {
            self.note(
                now,
                format!("{name} finished school today • {}", shift.title(grade)),
            );
        } else {
            self.money(
                now,
                pay,
                format!(
                    "{name} • {}{}",
                    shift.title(grade),
                    if punctual { "" } else { " · arrived late" }
                ),
            );
        }
        if promotion {
            self.note(
                now,
                format!("{name} advanced to {} · grade {grade}", shift.title(grade)),
            );
            if job != Trade::Student {
                self.money(now, 85 * grade as i64, "Promotion bonus");
            }
        }
    }

    pub(super) fn new_child(&mut self, i: usize, now: u64, next: &mut Id) {
        if self.members.len() >= LIMIT || self.extra == 0 {
            return;
        }
        let mut dice = Dice(hash(*next as u32 ^ now as u32));
        let mut profile = Profile::new(&mut dice, 2);
        profile.last = self.members[i].bio.last.clone();
        avoid_clash(&mut profile, &self.members);
        let mut child = Person::new(allocate(next), profile, self.arrival(now), Trade::None, now);
        child.birthday = 0;
        let name = child.bio.name();
        let guardian = self.members[i].id;
        for p in &mut self.members {
            let kin = child_relation(p, guardian);
            p.bonds.push(Bond::new(child.id, kin.opposite()));
            child.bonds.push(Bond::new(p.id, kin));
            p.record(
                now,
                format!("Welcomed {name} into the family"),
                18,
                Cause::Welcome,
                Some(child.id),
                Venue::Address(self.address),
            );
        }
        for c in &mut self.contacts {
            child.bonds.push(Bond::new(c.person.id, Kin::Stranger));
            c.person.bonds.push(Bond::new(child.id, Kin::Stranger));
        }
        self.members.push(child);
        self.extra -= 1;
        self.note(
            now,
            format!("Welcome, {name}! Choose a look and name in People."),
        );
    }
    fn progress(&mut self, i: usize, a: Act, now: u64) {
        let p = &mut self.members[i];
        let dream = p.bio.dream;
        if dream.counts(a) {
            p.aspiration = p.aspiration.saturating_add(1);
        }
        if p.aspiration >= dream.target(p.dreams) {
            p.dreams = p.dreams.saturating_add(1);
            p.points = p.points.saturating_add(100);
            p.aspiration = 0;
            p.last_goal = now;
            let msg = format!(
                "{} fulfilled a goal · {} · +100 points",
                p.bio.first,
                dream.name()
            );
            p.record(
                now,
                msg.clone(),
                22,
                Cause::Dream,
                None,
                Venue::Address(self.address),
            );
            self.note(now, msg);
        }
    }

    pub(super) fn finish(&mut self, i: usize, t: Task, now: u64, next: &mut Id) {
        use Act::*;
        let a = t.order.act;
        if matches!(a, Adopt | Join) && (self.extra == 0 || self.members.len() >= LIMIT) {
            if t.paid > 0 {
                self.money(now, t.paid, "No room left · application refunded");
            }
            self.note(now,"The last place in this building was filled. Make room before welcoming another resident.");
            return;
        }
        self.members[i]
            .recent
            .push_front(ActRecord { act: a, when: now });
        self.members[i].recent.truncate(14);
        let room = if !t.away() && (a.concentrates() || a.private() || matches!(a, Sleep | Nap)) {
            let person = &self.members[i];
            self.space_of(&t, person.at).map(|k| {
                (
                    self.nav.spaces.list[k].private,
                    self.atmosphere(k, now, Some(person.id)),
                )
            })
        } else {
            None
        };
        let mut message = None;
        let p = &mut self.members[i];
        if p.bio.enjoys(a) {
            p.satisfy(Need::Fun, 7.);
        }
        let mut focus = 1.;
        if let Some((private, space)) = room {
            if a.concentrates() {
                focus = space.focus(p);
                if !space.light {
                    p.remember(now, "Strained to see in the dark. A lamp would help.", -4);
                } else if space.noise > 0.6 {
                    p.remember(now, "Too noisy to concentrate", -4);
                } else if focus > 1.06 {
                    p.remember(now, "A lovely spot to concentrate", 4);
                }
            } else if a.private() && space.people > 1 && !private {
                p.remember(
                    now,
                    "Wished for a door and some privacy",
                    if p.has(Trait::Shy) || p.has(Trait::Private) {
                        -8
                    } else {
                        -4
                    },
                );
            } else if matches!(a, Sleep | Nap) && t.elapsed >= 60 {
                if space.noise >= 0.54 {
                    p.remember(now, "Kept waking up to noise", -6);
                } else if space.sleep() >= 1. && space.decorated {
                    p.remember(now, "Slept well in a cosy room", 4);
                }
            }
        }
        let name = p.bio.first.clone();
        if let Some(talent) = a.talent(p) {
            let xp = if matches!(a, Shift | School) {
                p.work.day.xp()
            } else {
                (u32::from(t.minutes - t.travel * 2) * (4 + u32::from(t.benefit)) / 6).max(6)
            };
            if p.learn(talent, (xp as f32 * focus).round() as u32, now) {
                message = Some(format!(
                    "{name} · {} level {}",
                    talent.name(),
                    p.level(talent)
                ));
            }
        }
        if let Some(id) = t.order.on()
            && let Ok(item) = self.house.find_mut(id)
        {
            match a {
                Fix => item.condition = 100,
                Clean => item.dirt = 0,
                Upgrade => {
                    item.improved = true;
                    item.condition = 100;
                }
                Toggle => item.on = !item.on,
                Plant => item.growth = 12,
                Tend if item.growth > 0 => item.growth = (item.growth + 19).min(100),
                Harvest => item.growth = 0,
                _ => {
                    item.dirt = item
                        .dirt
                        .saturating_add(
                            if matches!(a, Meal | Serve | Bake | Shower | Toilet | Bath) {
                                12
                            } else {
                                3
                            },
                        )
                        .min(100);
                    if item.form().powered() || item.form().plumbed() {
                        item.condition =
                            item.condition
                                .saturating_sub(if item.improved { 1 } else { 2 });
                        if item.condition == 0 {
                            message = Some(format!("{} needs repair", item.product.spec().name));
                        }
                    }
                    if a == Sleep && item.owner.is_none() {
                        item.owner = Some(p.id);
                    }
                }
            }
            if item.dirt > 80 {
                p.remember(
                    now,
                    format!("{} needs cleaning", item.product.spec().name),
                    if p.has(Trait::Tidy) || p.has(Trait::Perfectionist) {
                        -8
                    } else {
                        -3
                    },
                );
            }
        }
        if let Some(msg) = message {
            self.note(now, msg);
        }
        let p = &mut self.members[i];
        match a {
            Sleep | Nap => {
                p.satisfy(Need::Health, 3.);
                if a == Sleep {
                    self.beds_made = self.beds_made.saturating_add(1);
                }
            }
            Meal | Serve | Snack | Eat | Bake | Takeaway | Dine => {
                p.satisfy(
                    Need::Food,
                    if a == Snack {
                        38.
                    } else {
                        68. + t.benefit as f32 * 2.
                    },
                );
                p.last_meal = now;
                if a == Serve || a == Bake {
                    self.pantry.meals = (self.pantry.meals
                        + if a == Serve {
                            4 + u16::from(p.distinction(Talent::Cooking)) * 2
                        } else {
                            1
                        })
                    .min(100);
                    self.pantry.cooked = now;
                }
                if p.has(Trait::Foodie) || a == Dine {
                    p.remember(now, "Enjoyed a delicious meal", 9);
                }
                self.pantry.mess = (self.pantry.mess + 1).min(100);
            }
            Drink => {
                p.satisfy(Need::Rest, 22.);
                p.satisfy(Need::Bladder, -16.);
            }
            Clean | Dishes | Laundry => {
                self.pantry.mess = self
                    .pantry
                    .mess
                    .saturating_sub(if a == Dishes { 6 } else { 2 });
                if a == Laundry {
                    for p in &mut self.members {
                        p.satisfy(Need::Clean, 18.);
                    }
                }
            }
            Wardrobe => {
                p.bio.look.wearing =
                    Attire::ALL[(p.bio.look.wearing as usize + 1) % Attire::ALL.len()]
            }
            Makeup => {
                p.satisfy(Need::Clean, 18.);
                p.remember(now, "Ready to go", 7);
            }
            Groceries | Deliver => {
                self.pantry.fresh = (self.pantry.fresh + 24).min(150);
                self.note(now, format!("{name} stocked 24 portions"));
            }
            Harvest => {
                let crops = 6
                    + p.level(Talent::Garden) as u16
                    + u16::from(p.distinction(Talent::Garden)) * 4;
                self.pantry.fresh = (self.pantry.fresh + crops).min(150);
                self.money(now, 6 * crops as i64, "Sold spare produce");
            }
            Hospital => {
                p.satisfy(Need::Health, 62.);
                p.sick = false;
                p.record(
                    now,
                    "Received treatment",
                    10,
                    Cause::Moment(a),
                    None,
                    Venue::Town(Place::Clinic),
                );
            }
            Workout | Stretch | Match | WalkPark | Volunteer => {
                p.satisfy(
                    Need::Health,
                    if a == Stretch {
                        3. + t.benefit as f32
                    } else {
                        9.
                    },
                );
                p.satisfy(Need::Fun, 22.);
                if p.has(Trait::Outdoors) || a == Volunteer {
                    p.record(
                        now,
                        "A day well spent outside",
                        8,
                        Cause::Moment(a),
                        None,
                        t.place.map_or(Venue::Home, Venue::Town),
                    );
                }
            }
            Write | Code | Contract | Paint | Craft | Photo | Concert => {
                let level = p.level(a.talent(p).unwrap());
                let proceeds = if a == Contract {
                    82
                } else if a == Concert {
                    150
                } else {
                    14
                } + i64::from(level) * 13
                    + i64::from(t.benefit) * 4;
                let proceeds = match a {
                    Write | Photo | Paint if p.distinction(Talent::Art) => proceeds * 3 / 2,
                    Code | Contract if p.distinction(Talent::Tech) => proceeds * 135 / 100,
                    Concert if p.distinction(Talent::Music) => proceeds * 2,
                    _ => proceeds,
                };
                let project = match a {
                    Paint => Some((t.painting(p.id), 0, "painted", "hang")),
                    Craft => t.order.project(&self.house).map(|piece| {
                        if piece == crate::life::catalogue::Product::Market {
                            (piece, 8, "built", "place")
                        } else {
                            (piece, 11, "sewed", "place")
                        }
                    }),
                    _ => None,
                };
                if t.order.keep
                    && let Some((product, finish, verb, install)) = project
                    && self.house.items.len() < crate::life::house::MAX_ITEMS
                    && self.house.next < 99_999_999
                {
                    // This is the commission itself, not another purchase.
                    // Keep the earned price for a later sale. Never pay twice.
                    let mut piece = Item::new(self.house.next, product, Spot::default(), 0, finish);
                    piece.at = None;
                    piece.original = Some(crate::life::house::Original {
                        maker: p.id,
                        made: now,
                        appraisal: proceeds as u16,
                    });
                    self.house.next += 1;
                    self.house.items.push(piece);
                    let title = product.spec().name;
                    p.remember(now, format!("Finished {title} for the house"), 6);
                    self.note(now,format!("{name} {verb} {title}. Open Buy › Stored to {install} it or sell it for ${proceeds}."));
                } else {
                    if t.order.keep {
                        // Another family member may have filled the last slot
                        // before this commission was finished.
                        self.note(
                            now,
                            format!("Storage filled up. Sold {name}’s work for ${proceeds}."),
                        );
                    }
                    self.money(
                        now,
                        proceeds,
                        format!(
                            "{name} • {}",
                            match a {
                                Write => "Story royalties",
                                Code => "App sale",
                                Contract => "Commission",
                                Paint => "Painting sold",
                                Craft => "Handmade goods",
                                Photo => "Photo print",
                                _ => "Concert tickets",
                            }
                        ),
                    );
                }
            }
            Research | Class | Read | Show | Shop | Bus | Admire | Fish | Observe => {
                p.satisfy(Need::Fun, 14. + 3. * t.benefit as f32);
                if a == Class {
                    p.work.score = (p.work.score + 9).min(100);
                }
            }
            Homework => {
                p.work.score =
                    (p.work.score + if p.distinction(Talent::Logic) { 15 } else { 9 }).min(100);
                p.satisfy(Need::Fun, -5.);
            }
            Shift | School => {
                self.shift_done(i, &t, now);
                self.make_contact(i, now, next);
            }
            Leave => {
                p.work.leave = p.work.leave.saturating_sub(1);
                p.work.last_shift = Some(now / DAY);
                p.remember(now, "Took a personal day", 8);
            }
            Visit | Call if t.meeting.is_none() && t.order.with().is_none() => {
                let contact = self
                    .contacts
                    .iter()
                    .min_by_key(|c| p.bond(c.person.id).map_or(0, |b| b.last_met))
                    .map(|c| c.person.id);
                if let Some(id) = contact {
                    self.social_result(i, id, a, now);
                }
            }
            Party | Birthday => {
                self.party_until = now + 150;
                let host = p.id;
                if a == Birthday && p.bio.age < 104 {
                    p.birthday = 0;
                    Self::grow(p, now);
                }
                self.greet_group(host, now);
                for q in &mut self.members {
                    q.satisfy(Need::Fun, 56.);
                    q.satisfy(Need::Company, 46.);
                    q.record(
                        now,
                        format!("Celebrated with {name}"),
                        14,
                        if a == Birthday {
                            Cause::Celebration
                        } else {
                            Cause::Moment(a)
                        },
                        Some(host),
                        Venue::Address(self.address),
                    );
                }
                self.note(now, format!("{name} hosted a celebration"));
            }
            Adopt => self.new_child(i, now, next),
            _ => {}
        }
        if let Some(id) = t.order.with() {
            if let Some(topic) = t.order.topic {
                if !self.talk(i, id, topic, now) {
                    return;
                }
            } else {
                self.social_result(i, id, a, now);
            }
        }
        if let Some(title) =
            self.members[i].practise(a, t.minutes.saturating_sub(2 * t.travel), now)
        {
            self.note(
                now,
                format!("{} earned {title} · +40 points", self.members[i].bio.first),
            );
        }
        self.grant_wish(i, t.order, now);
        self.contribute(i, &t, now);
        self.progress(i, a, now);
    }
}

impl Dream {
    pub fn counts(self, a: Act) -> bool {
        use Act::*;
        match self {
            Self::Artist => matches!(a, Paint | Photo | Show | Write),
            Self::Chef => matches!(a, Serve | Meal | Bake),
            Self::Community => matches!(a, Party | Invite | Visit | Volunteer | Joke),
            Self::Family => matches!(a, Care | Share | Hug | Teach | Birthday | Adopt),
            Self::Career => matches!(a, Shift | Contract | School),
            Self::Athlete => matches!(a, Workout | Stretch | Match),
            Self::Scholar => matches!(a, Learn | Homework | Class | Research | Read),
            Self::Musician => matches!(a, Practice | Concert | Duet),
            Self::Builder => matches!(a, Upgrade | Craft | Fix),
            Self::Gardener => matches!(a, Plant | Tend | Harvest | Volunteer),
        }
    }
    pub fn target(self, level: u16) -> u16 {
        (match self {
            Self::Builder | Self::Gardener | Self::Musician => 3,
            _ => 5,
        }) + level.min(10) * 2
    }
    pub fn tip(self) -> &'static str {
        match self {
            Self::Artist => "Paint, write, take photos or visit a museum",
            Self::Chef => "Cook dinner, serve meals or bake",
            Self::Community => "Host friends, visit or volunteer",
            Self::Family => "Share meals, care for family or celebrate",
            Self::Career => "Attend shifts, take commissions or attend school",
            Self::Athlete => "Exercise, stretch or play a match",
            Self::Scholar => "Read, study, take classes or do homework",
            Self::Musician => "Practise, play together or perform",
            Self::Builder => "Craft, repair or improve furnishings",
            Self::Gardener => "Plant, tend, harvest or volunteer at a garden",
        }
    }
}
