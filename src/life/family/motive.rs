//! Ordinary moments are choices made by the same people the player controls.
//! Actor, audience, recent experiences and time all influence an offer. Only
//! the player can make lasting family changes or spend a large sum.
use super::*;

impl Order {
    pub fn together(self) -> Option<Id> {
        self.with()
            .filter(|_| !matches!(self.act, Act::Invite | Act::Call | Act::Favor))
    }
}

impl Household {
    pub fn partner(&self, person: Id) -> Option<&Person> {
        self.members.iter().find(|p| {
            p.task
                .as_ref()
                .is_some_and(|t| t.order.together() == Some(person))
        })
    }

    pub(super) fn can_join(&self, idx: usize, other: &Person, now: u64) -> bool {
        if self.members[idx].id == other.id
            || self.partner(other.id).is_some()
            || !other.queue.is_empty()
            || other.autonomy == Policy::Manual
            || !self.at_home(other.id, now)
        {
            return false;
        }
        if let Some(k) = self.index(other.id)
            && self.obligation(k, now).is_some_and(|(_, from, end)| {
                let t = (now % DAY) as u16;
                t + 25 >= from && t < end
            })
        {
            return false;
        }
        other.task.as_ref().is_none_or(|t| {
            t.order.automatic
                && t.order.together().is_none()
                && !t.away()
                && matches!(
                    t.order.act,
                    Act::Read
                        | Act::Watch
                        | Act::Admire
                        | Act::Music
                        | Act::Stretch
                        | Act::Think
                        | Act::Rest
                        | Act::Dance
                        | Act::Game
                )
        })
    }

    pub(super) fn supper(&self, idx: usize, now: u64) -> Option<Order> {
        let p = &self.members[idx];
        if p.autonomy != Policy::Full || self.pantry.meals < 2 || p.need(Need::Food) > 62. {
            return None;
        }
        self.members
            .iter()
            .chain(self.contacts.iter().map(|v| &v.person))
            .filter(|q| {
                self.can_join(idx, q, now)
                    && p.bond(q.id).is_some_and(|b| b.warmth > 14)
                    && (q.need(Need::Food) < 57. || self.visiting(q.id, now))
            })
            .filter(|q| {
                self.available(idx, Order::person(Act::Share, q.id), now)
                    .is_ok()
            })
            .min_by_key(|q| q.need(Need::Food) as i32)
            .map(|q| Order::person(Act::Share, q.id))
    }

    pub(super) fn company(&self, idx: usize, now: u64) -> Option<(Order, &'static str)> {
        use Act::*;
        let p = &self.members[idx];
        let time = (now % DAY) as u16;
        let social = p.has(Trait::Social) || p.has(Trait::Hospitable);
        let caring = p.has(Trait::Caring)
            || p.has(Trait::Family)
            || p.has(Trait::Mentor)
            || p.bio.dream == Dream::Family;
        let needs = p.need(Need::Company)
            < if social {
                68.
            } else if p.has(Trait::Shy) {
                35.
            } else {
                50.
            };
        let evening = (980..1230).contains(&time);
        let entertaining = self.party_until > now
            || self
                .contacts
                .iter()
                .chain(&self.guests)
                .any(|c| c.until > now);
        let seed = hash((p.id as u32).wrapping_mul(129) ^ (now / 13) as u32);
        let mut best = None;
        let mut high = if entertaining {
            44
        } else if needs {
            16
        } else if social {
            63
        } else if p.has(Trait::Shy) {
            92
        } else {
            78
        };
        if !entertaining && !needs && !caring && !evening && !seed.is_multiple_of(5) {
            return None;
        }
        let tense = p.mood(now) < 47 || self.due > 0;
        for other in self
            .members
            .iter()
            .chain(self.contacts.iter().chain(&self.guests).map(|c| &c.person))
        {
            let id = other.id;
            let Some(b) = p.bond(id) else {
                continue;
            };
            let guest = self.visiting(id, now);
            let draw = hash(seed ^ (id as u32).wrapping_mul(1453));
            let since = now.saturating_sub(b.last_met);
            let remote = self.index(id).is_none() && !guest;
            if !remote && !self.can_join(idx, other, now) {
                continue;
            }
            if remote
                && self
                    .members
                    .iter()
                    .any(|v| v.task.as_ref().is_some_and(|t| t.order.with() == Some(id)))
            {
                continue;
            }
            let latest = p.shared(id);
            let dispute = latest.is_some_and(|e| e.cause == Cause::Dispute);
            let overdue = b.favors < 0;
            let mut offer = |a: Act, weight: i32, reason: &'static str| {
                // Never spam a particular greeting or monopolise someone.
                let score = weight
                    + i32::from(guest) * 26
                    + i32::from(p.bio.enjoys(a)) * 18
                    + i32::from(p.has(Trait::Family) && b.relation.family()) * 20
                    + i32::from(p.has(Trait::Loyal) && since > DAY && b.warmth > 20) * 22
                    + i32::from(p.bio.dream.counts(a)) * 17
                    + if a == Argue {
                        0
                    } else {
                        (b.warmth as i32).clamp(-60, 70) / 5
                    }
                    + (hash(draw ^ (a as u32)) % 22) as i32
                    - i32::from(p.repeated(a, now, 150)) * 60;
                if score > high {
                    let o = Order::person(a, id);
                    if self.available(idx, o, now).is_ok() {
                        high = score;
                        best = Some((o.auto(), reason));
                    }
                }
            };
            if remote {
                if (evening || (now / DAY % 7 >= 5 && time > 600))
                    && !entertaining
                    && since > DAY
                    && !p.repeated(Invite, now, 2 * DAY)
                    && draw.is_multiple_of(13)
                    && p.bio.age >= 13
                {
                    offer(
                        Invite,
                        if social || overdue { 86 } else { 57 },
                        if overdue {
                            "Wants to return a favour"
                        } else {
                            "Would like to see an old friend"
                        },
                    );
                }
                if needs && since > 165 {
                    offer(
                        Call,
                        if social { 29 } else { 17 },
                        "Keeping a friendship alive",
                    );
                }
                continue;
            }
            if since < if guest { 14 } else { 53 } && b.last_met > 0 {
                continue;
            }
            if dispute && since > 80 {
                offer(
                    Sorry,
                    if caring || p.has(Trait::Calm) || p.has(Trait::Peacemaker) {
                        136
                    } else {
                        76
                    },
                    "Wants to put the argument behind them",
                );
            }
            if (other.sick
                || other.need(Need::Health) < 52.
                || other.bio.age < 6 && other.need(Need::Clean) < 33.)
                && !p.repeated(Care, now, 180)
            {
                offer(
                    Care,
                    if caring { 145 } else { 86 },
                    "Worried about someone at home",
                );
            }
            if other.hurting(now) || other.mood(now) < 41 {
                offer(
                    Hug,
                    if caring { 110 } else { 67 },
                    "They look like they could use some comfort",
                );
            }
            let clash = (p.has(Trait::Tidy) && self.pantry.mess > 3 && !other.has(Trait::Tidy))
                || (p.has(Trait::Shy)
                    && other.has(Trait::Social)
                    && other.need(Need::Company) < 40.)
                || (p.has(Trait::Driven) && other.has(Trait::Playful) && p.work.score < 20);
            if (clash || tense || b.trust < 3)
                && !dispute
                && !p.has(Trait::Calm)
                && !p.has(Trait::Peacemaker)
                && p.bio.age > 8
                && other.bio.age > 8
                && draw.is_multiple_of(if tense || p.has(Trait::Outspoken) {
                    5
                } else {
                    11
                })
                && !p.repeated(Argue, now, 2 * DAY)
            {
                offer(
                    Argue,
                    106,
                    if clash {
                        "Different expectations at home"
                    } else {
                        "A bad day is spilling over"
                    },
                );
            }
            if overdue && guest && self.cash > self.rent() + 200 {
                offer(Gift, 108, "A thank-you for helping out");
            }
            if caring && other.bio.stage().student() && evening && !p.repeated(Teach, now, DAY) {
                offer(Teach, 53, "Wants to help with schoolwork");
            }
            if !dispute && b.warmth > 19 {
                if b.relation.couple() && evening && draw.is_multiple_of(5) {
                    offer(Flirt, 66, "Making a little time for each other");
                }
                if p.has(Trait::Playful)
                    || p.has(Trait::Music)
                    || other.bio.age < 14
                    || draw.is_multiple_of(9)
                {
                    offer(
                        Duet,
                        if p.need(Need::Fun) < 60. { 69 } else { 38 },
                        "It's more fun with two",
                    );
                }
                if p.has(Trait::Playful) || p.has(Trait::Witty) || draw.is_multiple_of(3) {
                    offer(
                        Joke,
                        if other.has(Trait::Shy) && b.trust < 20 {
                            22
                        } else {
                            48
                        },
                        "Hoping to make them laugh",
                    );
                }
                if p.has(Trait::Caring)
                    || p.has(Trait::Warm)
                    || b.relation.couple()
                    || draw.is_multiple_of(7)
                {
                    offer(Hug, 41, "Showing affection");
                }
            }
            if !dispute && (needs || guest || draw.is_multiple_of(6)) {
                offer(
                    Chat,
                    if social { 43 } else { 34 },
                    "Catching up on their day",
                );
            }
        }
        best
    }
}

impl Household {
    pub(super) fn pastime(&self, idx: usize, now: u64) -> Option<(Order, &'static str)> {
        use Act::*;
        let p = &self.members[idx];
        let draw = hash(p.id as u32 ^ ((now / 12) as u32).wrapping_mul(313));
        let bored = p.need(Need::Fun) < 54.;
        if !bored && !draw.is_multiple_of(4) {
            return None;
        }
        let t = (now % DAY) as u16;
        let time_left = self
            .obligation(idx, now)
            .and_then(|(_, from, _)| from.checked_sub(t))
            .unwrap_or(1500);
        let mut high = 0;
        let mut best = None;
        let mut consider = |act: Act, weight: i32, why: &'static str| {
            let score = weight + (hash(draw ^ (act as u32).wrapping_mul(419)) % 38) as i32
                - i32::from(p.has(Trait::Homebody) && act.place(p).is_some()) * 30
                + i32::from(
                    (p.has(Trait::Adventurous) || p.has(Trait::Bold)) && !p.repeated(act, now, DAY),
                ) * 12
                - i32::from(p.repeated(act, now, 190)) * 52
                - i32::from(p.repeated(act, now, 65)) * 42;
            if score <= high || act.price(p) > 0 && self.cash < self.rent() + 110 {
                return;
            }
            let outing = act.place(p).is_some();
            if outing
                && (p.bio.age < 13
                    || !(445..=1150).contains(&t)
                    || self
                        .members
                        .iter()
                        .filter(|q| q.bio.stage().adult() && self.at_home(q.id, now))
                        .count()
                        < 2
                        && self.members.iter().any(|q| q.bio.stage() == Stage::Toddler))
            {
                return;
            }
            let order = if outing || act == Think {
                let o = Order::new(act);
                if self.available(idx, o, now).is_err() {
                    return;
                }
                o
            } else if let Some(o) = self.preferred(idx, act, now) {
                o
            } else {
                return;
            };
            if time_left < act.time(p) + self.opening(p, act).map_or(0, |d| d.1 * 2) + 10 {
                return;
            }
            high = score;
            best = Some((order.auto(), why));
        };
        if p.bio.age < 13 {
            consider(Toy, 40, "Play time");
        }
        // Ambitions compete with habits. Missing equipment may leave a
        // public alternative, e.g. a library instead of a desk or PC.
        let goal: &[Act] = match p.bio.dream {
            Dream::Artist => &[Paint, Photo, Write, Show],
            Dream::Chef => &[Serve, Bake, Meal],
            Dream::Community => &[Visit, Volunteer],
            Dream::Family => &[],
            Dream::Career => &[Contract, Homework, Learn],
            Dream::Athlete => &[Workout, Match, Stretch],
            Dream::Scholar => &[Research, Class, Learn, Read],
            Dream::Musician => &[Practice, Concert],
            Dream::Builder => &[Craft],
            Dream::Gardener => &[Harvest, Plant, Tend, Volunteer],
        };
        if (draw >> 4).is_multiple_of(4) || (p.has(Trait::Driven) && (draw >> 9).is_multiple_of(3))
        {
            for &a in goal {
                if matches!(a, Serve | Meal | Bake)
                    && (p.need(Need::Food) > 66. || self.pantry.meals > 4)
                {
                    continue;
                }
                if matches!(a, Plant | Tend | Harvest) && p.repeated(a, now, 90) {
                    continue;
                }
                consider(a, 77, "Working on a personal ambition");
            }
        }
        for interest in p.bio.personality() {
            if interest == Trait::Night && t < 1100 || interest == Trait::Morning && t >= 720 {
                continue;
            }
            for &a in interest.interests() {
                // Social acts and special chores choose their own target elsewhere.
                if action::SOCIAL.contains(&a)
                    || matches!(
                        a,
                        Fix | Clean
                            | Upgrade
                            | Gift
                            | Invite
                            | Hug
                            | Date
                            | Flirt
                            | Argue
                            | Care
                            | Teach
                            | Call
                    )
                {
                    continue;
                }
                if matches!(a, Bake | Meal | Dine | Serve | Eat)
                    && (p.need(Need::Food) > 58. || a != Eat && self.pantry.meals > 3)
                {
                    continue;
                }
                if matches!(a, Tend | Harvest | Plant | Laundry | Dishes) && p.repeated(a, now, 180)
                {
                    continue;
                }
                if matches!(a, Rest | Nap) && p.need(Need::Rest) > 49. {
                    continue;
                }
                consider(a, 43, "A favourite pastime");
            }
        }
        for &a in &[
            Watch, Read, Music, Game, Stretch, Think, Rest, Workout, Dance, Photo, Learn, Toy,
            Practice, WalkPark,
        ] {
            consider(
                a,
                if a == Rest && p.need(Need::Rest) < 43. {
                    45
                } else {
                    19
                },
                "Taking a break",
            );
        }
        best
    }
}
