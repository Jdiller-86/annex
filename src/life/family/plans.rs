//! An accepted plan reserves time and money, but benefits only arrive when
//! the participants get there. Occupied roads and closed services matter.
use super::{decisions::Story, *};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Promise {
    pub lead: Id,
    pub borrower: Id,
    pub payday: u64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub c: Choice,
    pub option: u8,
    pub start: u64,
    pub finish: Option<u64>,
    pub prepaid: i64,
    pub place: Option<Place>,
    pub actor: Id,
    pub alongside: Option<Id>,
}

impl Plan {
    fn duration(self) -> u16 {
        match self.c.story {
            Story::Recital => 65,
            Story::Cover => 144,
            Story::Garden => 93,
            Story::Job => 86,
            Story::Sale => 117,
            Story::Repair => 49,
            Story::Loan => 36,
            Story::Care => {
                if self.option == 2 {
                    112
                } else {
                    44
                }
            }
            Story::Fair => {
                if self.option == 0 {
                    88
                } else {
                    52
                }
            }
        }
    }
    fn action(self, id: Id) -> Act {
        match (self.c.story, self.option) {
            (Story::Recital, _) if id == self.c.other => Act::Practice,
            (Story::Recital, _) => Act::Show,
            (Story::Cover, _) => Act::Shift,
            (Story::Garden, _) => Act::Volunteer,
            (Story::Job, _) => Act::Teach,
            (Story::Sale, _) => Act::Craft,
            (Story::Repair, _) => Act::Fix,
            (Story::Loan, _) => Act::Meal,
            (Story::Care, 0) => Act::Hospital,
            (Story::Care, 1) => Act::Care,
            (Story::Care, _) => Act::Nap,
            (Story::Fair, 0) => Act::Party,
            (Story::Fair, 1) => Act::WalkPark,
            (Story::Fair, _) => Act::Chat,
        }
    }
    pub fn title(self) -> &'static str {
        match (self.c.story, self.option) {
            (Story::Cover, _) => "Extra shift",
            (Story::Garden, 0) => "Community planting day",
            (Story::Garden, _) => "Helping in the garden",
            (Story::Job, _) => "Mentoring colleagues",
            (Story::Sale, _) => "Selling at the market",
            (Story::Repair, _) => "Fixing the leak",
            (Story::Loan, _) => "Cooking for a neighbour",
            (Story::Care, 0) => "Clinic appointment",
            (Story::Care, 1) => "Getting help at home",
            (Story::Care, _) => "Taking time to recover",
            (Story::Fair, 0) => "Neighbourhood supper",
            (Story::Fair, 1) => "A walk together",
            (Story::Fair, _) => "Talking over tea",
            (Story::Recital, _) => "School concert",
        }
    }
    pub fn participants(self) -> impl Iterator<Item = Id> {
        std::iter::once(self.actor).chain(self.alongside)
    }
}

impl Choice {
    pub fn cost(self, option: usize) -> i64 {
        if option == 0 {
            match self.story {
                Story::Garden => 45,
                Story::Sale => 40,
                Story::Repair => 75,
                Story::Loan => 85,
                Story::Care => 35,
                Story::Fair => 30,
                _ => 0,
            }
        } else {
            0
        }
    }
    pub(super) fn destination(self, h: &Household, option: usize) -> Option<Place> {
        match (self.story, option) {
            (Story::Recital, _) => Some(Place::School),
            (Story::Cover | Story::Job, 0) => h.person(self.lead)?.work.trade.shift()?.place,
            (Story::Sale, 0 | 1) => Some(Place::Shop),
            (Story::Care, 0) => Some(Place::Clinic),
            (Story::Garden, 0 | 1) => Some(Place::Garden),
            (Story::Fair, 1) => Some(Place::Park),
            _ => None,
        }
    }
    pub fn suggested(self, h: &Household) -> usize {
        let Some(p) = h.person(self.lead) else {
            return 2;
        };
        let strained = h.cash < h.rent() * 2 || h.due > 0;
        let frugal = p.has(Trait::Thrifty) || strained;
        let caring = p.has(Trait::Caring) || p.bio.dream == Dream::Family;
        let driven = p.has(Trait::Driven) || p.bio.dream == Dream::Career;
        let trusted = p.bond(self.other).is_some_and(|b| b.trust >= 30);
        let tired = p.need(Need::Rest) < 31. || p.sick;
        let prefers = match self.story {
            Story::Recital if caring || !self.late_shift(h) || !driven => [0, 1, 2],
            Story::Recital => [1, 0, 2],
            Story::Cover if (driven || strained) && !tired => [0, 2, 1],
            Story::Cover if caring && !tired => [1, 0, 2],
            Story::Cover => [2, 1, 0],
            Story::Garden if p.has(Trait::Outdoors) || p.bio.dream == Dream::Gardener => [0, 1, 2],
            Story::Garden if frugal => [1, 2, 0],
            Story::Garden => [2, 1, 0],
            Story::Job if driven => [0, 1, 2],
            Story::Job if frugal => [1, 2, 0],
            Story::Job => [2, 0, 1],
            Story::Sale if p.has(Trait::Creative) || p.level(Talent::Craft) >= 2 => [0, 1, 2],
            Story::Sale if p.has(Trait::Shy) => [2, 1, 0],
            Story::Sale => [1, 2, 0],
            Story::Repair if p.has(Trait::Maker) || frugal || p.level(Talent::Craft) >= 2 => {
                [1, 0, 2]
            }
            Story::Repair => [0, 1, 2],
            Story::Loan if (trusted || caring) && !frugal => [0, 1, 2],
            Story::Loan if !trusted && !caring => [2, 1, 0],
            Story::Loan => [1, 2, 0],
            Story::Care if p.need(Need::Health) < 45. || !frugal => [0, 1, 2],
            Story::Care if trusted => [1, 2, 0],
            Story::Care => [2, 1, 0],
            Story::Fair if p.has(Trait::Outdoors) || p.has(Trait::Athletic) => [1, 0, 2],
            Story::Fair if !frugal && (p.has(Trait::Social) || p.has(Trait::Foodie)) => [0, 1, 2],
            Story::Fair => [2, 1, 0],
        };
        prefers
            .into_iter()
            .find(|&i| h.option_reason(self, i).is_ok())
            .unwrap_or(2)
    }
    fn plan(self, h: &Household, o: usize, now: u64) -> Option<Plan> {
        let mut actor = self.lead;
        let mut other = false;
        let place = self.destination(h, o);
        let next_day = now / DAY * DAY + DAY;
        let mut start = now + 1;
        match (self.story, o) {
            (Story::Recital, _) => {
                if o == 0 {
                    other = true;
                } else {
                    actor = self.other;
                }
                let commute = place
                    .and_then(|p| h.district.travel(p))
                    .map_or(0, |v| v.travel);
                start = (now / DAY * DAY + 18 * 60)
                    .saturating_sub(u64::from(commute) + 14)
                    .max(now + 1);
            }
            (Story::Sale, 0 | 1) | (Story::Garden, 0 | 1) => {
                start = next_day + 11 * 60;
                while start / DAY % 7 < 5 {
                    start += DAY;
                }
                other =
                    self.story == Story::Garden && o == 0 || self.story == Story::Sale && o == 1;
            }
            (Story::Cover | Story::Job, 0) | (Story::Repair, 1) => {}
            (Story::Fair, _) | (Story::Loan, 1) => {
                other = true;
            }
            (Story::Care, _) => other = o == 1,
            _ => return None,
        }
        Some(Plan {
            c: self,
            option: o as u8,
            start,
            finish: None,
            prepaid: self.cost(o),
            place,
            actor,
            alongside: other.then_some(self.other),
        })
    }
}

impl Household {
    pub fn decide(&mut self, option: usize, now: u64) -> Why {
        let c = self.decision.ok_or("No pending decision")?;
        self.option_reason(c, option)?;
        self.decision = None;
        if let Some(plan) = c.plan(self, option, now) {
            let when = format!(
                "{} {}",
                crate::life::clock::weekday(plan.start),
                crate::life::clock::hm(plan.start)
            );
            if plan.prepaid > 0 {
                self.money(now, -plan.prepaid, format!("Reserved · {}", plan.title()));
            }
            self.note(now, format!("{} planned for {when}", plan.title()));
            let k = self.plans.partition_point(|e| e.start <= plan.start);
            self.plans.insert(k, plan);
        } else {
            if c.cost(option) > 0 {
                self.money(now, -c.cost(option), c.story.name());
            }
            self.outcome(c, option, now, None);
        }
        Ok(())
    }

    fn end_event(&mut self, plan: Plan, now: u64, reason: Option<&str>) {
        let id = plan.actor;
        for p in &mut self.members {
            if let Some(t) = p.task.as_ref().filter(|t| t.scheduled) {
                if t.away() {
                    p.at = self.house.front();
                }
                p.task = None;
                p.last_idle = now;
            }
        }
        if let Some(why) = reason {
            if plan.prepaid > 0 {
                self.money(now, plan.prepaid, format!("Refund · {}", plan.title()));
            }
            let msg = format!("{} cancelled · {why}", plan.title());
            if let Some(p) = self.person_mut(id) {
                p.remember(now, msg.clone(), -6);
            }
            self.note(now, msg);
            if plan.c.story == Story::Recital
                && self.person(plan.c.lead).is_some()
                && self.person(plan.c.other).is_some()
            {
                let venue = Venue::Town(Place::School);
                self.person_mut(plan.c.other).unwrap().record(
                    now,
                    "The concert fell through",
                    -9,
                    Cause::Absent,
                    Some(plan.c.lead),
                    venue,
                );
            }
        } else {
            self.outcome(plan.c, plan.option as usize, now, plan.place);
        }
    }

    pub fn unplan(&mut self, idx: usize, now: u64) {
        if let Some(plan) = self.plans.get(idx).copied() {
            self.plans.remove(idx);
            if idx == 0 {
                self.end_event(plan, now, Some("Change of plans"));
            } else {
                if plan.prepaid > 0 {
                    self.money(now, plan.prepaid, "Reservation refunded");
                }
                self.note(now, format!("Cancelled · {}", plan.title()));
            }
        }
    }
    pub(super) fn agenda(&mut self, now: u64) {
        let Some(plan) = self.plans.first().copied() else {
            return;
        };
        if now < plan.start {
            return;
        }
        let dest = plan.place.and_then(|p| self.district.travel(p));
        let broken = if plan.place.is_some() && dest.is_none() {
            Some("Route closed")
        } else if self.index(plan.actor).is_none()
            || self.index(plan.c.lead).is_none()
            || self.person(plan.c.other).is_none()
        {
            Some("Someone couldn't come")
        } else if let Some(end) = plan.finish {
            if plan
                .participants()
                .filter_map(|id| self.index(id))
                .any(|i| !self.members[i].task.as_ref().is_some_and(|t| t.scheduled))
            {
                Some("Plans changed")
            } else {
                if now >= end {
                    self.plans.remove(0);
                    self.end_event(plan, now, None);
                }
                return;
            }
        } else if now.saturating_sub(plan.start)
            > if plan.c.story == Story::Recital {
                35
            } else {
                255
            }
        {
            Some("No time left")
        } else {
            None
        };
        if let Some(why) = broken {
            self.plans.remove(0);
            self.end_event(plan, now, Some(why));
            return;
        }
        let people: Vec<_> = plan
            .participants()
            .filter_map(|id| self.index(id))
            .collect();
        for &i in &people {
            let p = &self.members[i];
            if let Some(t) = &p.task {
                let conflict = plan.c.story == Story::Recital
                    && t.order.act == Act::Shift
                    && p.id == plan.actor;
                if !conflict
                    && (t.away()
                        || !t.order.automatic
                        || matches!(
                            t.order.act,
                            Act::Toilet | Act::Shower | Act::Bath | Act::School | Act::Shift
                        ))
                {
                    return;
                }
            }
            if self.partner(p.id).is_some() {
                return;
            }
        }
        let mut meet = vec![];
        // For a trip everyone walks out through the front door. For a
        // get-together, meet at an actual table, stove, bed or sink.
        let fixture = if plan.place.is_some() {
            None
        } else {
            self.house.items.iter().find(|it| {
                it.at.is_some()
                    && !self.nav.near(it.id).is_empty()
                    && match plan.c.story {
                        Story::Repair => it.form().plumbed(),
                        Story::Loan => it.form() == Form::Cooker,
                        Story::Care => it.form() == Form::Bed,
                        _ => matches!(it.form(), Form::Table | Form::RoundTable | Form::Sofa),
                    }
            })
        };
        if let Some(it) = fixture {
            meet.extend_from_slice(self.nav.near(it.id));
        }
        if meet.is_empty() {
            meet.push(self.house.front());
        }
        let travel = dest.map_or(0, |d| d.travel);
        let minutes = plan.duration() + travel * 2;
        let mut walk = 0;
        let mut staged = Vec::new();
        for &idx in &people {
            let p = &self.members[idx];
            let start = if p.task.as_ref().is_some_and(Task::away) {
                self.house.front()
            } else {
                p.at
            };
            let Some(path) = self.nav.path(start, &meet) else {
                return;
            };
            let end = path.last().copied().unwrap_or(start);
            let stairs = path
                .iter()
                .zip(std::iter::once(&start).chain(&path))
                .filter(|(a, b)| a.level != b.level)
                .count();
            walk = walk.max(path.len().div_ceil(2) + stairs * 6);
            if plan.place.is_none() && meet.len() > 1 {
                meet.retain(|s| *s != end);
            }
            staged.push((
                idx,
                Task {
                    seat: None,
                    meeting: None,
                    order: Order::new(plan.action(p.id)),
                    path: path.into(),
                    stair_step: 0,
                    started: false,
                    minutes,
                    elapsed: 0,
                    travel,
                    paid: 0,
                    place: plan.place,
                    benefit: 2,
                    slot: 0,
                    began: now,
                    reason: plan.title().into(),
                    scheduled: true,
                },
            ));
        }
        let end = now + walk as u64 + u64::from(minutes) + 1;
        self.plans[0].finish = Some(end);
        for (idx, t) in staged {
            self.cancel(idx, now);
            self.members[idx].task = Some(t);
        }
        if let Some(guest) = self
            .contacts
            .iter_mut()
            .find(|v| Some(v.person.id) == plan.alongside)
        {
            if plan.place.is_none() {
                guest.until = end + 45;
                guest.person.at = self.house.front();
            } else {
                guest.until = 0;
            }
        }
        if matches!((plan.c.story, plan.option), (Story::Fair, 0)) {
            self.party_until = end;
            for v in &mut self.contacts {
                v.until = end + 20;
                v.person.at = self.house.front();
            }
        }
        self.note(now, format!("Starting · {}", plan.title()));
    }
    pub(super) fn repay_friends(&mut self, now: u64) {
        while let Some(k) = self.promises.iter().position(|loan| loan.payday <= now) {
            let loan = self.promises.remove(k);
            let friend = self
                .person(loan.borrower)
                .map(|p| p.bio.first.as_str())
                .unwrap_or("A friend");
            let message = format!("{friend} sent back the $85 loan");
            self.money(now, 85, message.clone());
            if let Some(p) = self.person_mut(loan.lead) {
                let b = p.bond_mut(loan.borrower);
                b.favors = (b.favors - 1).max(-20);
                b.adjust(3, 8, 0, now);
                p.record(
                    now,
                    message.clone(),
                    11,
                    Cause::Repaid,
                    Some(loan.borrower),
                    Venue::Home,
                );
            }
            if let Some(q) = self.person_mut(loan.borrower) {
                q.record(
                    now,
                    "Paid back a loan",
                    8,
                    Cause::Repaid,
                    Some(loan.lead),
                    Venue::Home,
                );
            }
        }
    }
}
