//! Household stories have real deadlines. City speed can pause for a
//! favourite household or let residents decide using their own priorities.
use super::*;

options!(Story{
    Recital=>"The school concert",Cover=>"Can you cover?",Garden=>"The empty garden bed",Job=>"A step up",Sale=>"A stall on market day",Repair=>"The leak under the sink",Loan=>"A friend in need",Care=>"Somebody to lean on",Fair=>"An evening together"
});

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Choice {
    pub story: Story,
    pub lead: Id,
    pub other: Id,
    pub due: u64,
}

impl Choice {
    pub(super) fn late_shift(self, h: &Household) -> bool {
        let evening = self.due.saturating_sub(300) / DAY * DAY + 18 * 60;
        h.person(self.lead).is_some_and(|p| {
            p.task.as_ref().is_some_and(|t| {
                t.order.act == Act::Shift && t.started && t.began + u64::from(t.minutes) > evening
            })
        })
    }
    pub fn prompt(self, h: &Household) -> String {
        let first = |id| h.person(id).map_or("A neighbour", |p| p.bio.first.as_str());
        let (p, q) = (first(self.lead), first(self.other));
        match self.story {
            Story::Recital if self.late_shift(h) => format!(
                "{q} is on stage at six. {p} is working late and promised to be there. Who should go?"
            ),
            Story::Recital => format!(
                "The school concert starts at six. {q} has been practising all week and saved a seat for {p}. Who will be in the audience?"
            ),
            Story::Cover => format!(
                "Someone called in sick. {p} could cover an extra shift at the expense of a quiet evening."
            ),
            Story::Garden => format!(
                "{p} has a chance to take on a garden plot with {q}. Seeds and tools cost $45. The harvest would stock the pantry."
            ),
            Story::Job => format!(
                "{p} can mentor the next intake at work. Choose between extra responsibility or more time at home."
            ),
            Story::Sale => format!(
                "{p} has been invited to sell work at the market. A stall costs $40. Better craft skills draw more interest."
            ),
            Story::Repair => format!(
                "{p} found a leak. A plumber can make a lasting repair today for $75. A home repair costs time and could fail."
            ),
            Story::Loan
                if h.person(self.lead)
                    .and_then(|p| p.shared(self.other))
                    .is_some_and(|m| m.cause == Cause::Repaid) =>
            {
                format!(
                    "{q} repaid the last loan on time. Could {p} lend another $85 until Friday morning?"
                )
            }
            Story::Loan => format!(
                "{q} needs $85 until payday on Friday morning. {p} could lend the money or offer practical help."
            ),
            Story::Care => format!(
                "{p} is under the weather. {q} has offered to help. A clinic has better treatment if you can get there."
            ),
            Story::Fair
                if h.person(self.lead)
                    .and_then(|p| p.shared(self.other))
                    .is_some_and(|m| m.cause == Cause::Dispute) =>
            {
                format!(
                    "{p} and {q} parted on bad terms. Both have a free evening. How should they clear the air?"
                )
            }
            Story::Fair => format!(
                "{p} and {q} have a free evening. A street gathering would be a good way to know each other better."
            ),
        }
    }
    pub fn options(self, h: &Household) -> [&'static str; 3] {
        match self.story {
            Story::Recital => [
                if self.late_shift(h) {
                    "Leave work early"
                } else {
                    "Attend the concert"
                },
                "Ask a trusted friend",
                "Miss the concert",
            ],
            Story::Cover => [
                "Work late · +$95",
                "Ask a friend to cover",
                "Keep the evening",
            ],
            Story::Garden => [
                "Plant together · $45",
                "Volunteer for one day",
                "Pass this season",
            ],
            Story::Job => ["Mentor the team", "Take a $75 bonus", "Take extra leave"],
            Story::Sale => ["Rent the stall · $40", "Share a table", "Keep the work"],
            Story::Repair => ["Call a plumber · $75", "Try a repair", "Shut it off"],
            Story::Loan => ["Lend $85", "Cook something together", "Decline"],
            Story::Care => ["Go to clinic · $35", "Accept some help", "Take a long rest"],
            Story::Fair => ["Host supper · $30", "Take a walk", "Stay in and talk"],
        }
    }
}

impl Household {
    pub fn option_reason(&self, c: Choice, option: usize) -> Why {
        if option > 2 {
            return Err("Choose one of these options");
        }
        let cost = c.cost(option);
        if let Some(path) = c.destination(self, option)
            && self.district.travel(path).is_none()
            && !(c.story == Story::Recital && option == 2)
        {
            return Err("Restore a route to the venue");
        }
        if self.cash < cost && cost > 0 {
            return Err("Not enough household funds");
        }
        if option == 0 && c.story == Story::Care && self.district.at(Place::Clinic).is_none() {
            return Err("No accessible clinic");
        }
        if option == 1
            && matches!(c.story, Story::Recital | Story::Cover)
            && !self.contacts.iter().any(|v| {
                v.person
                    .bond(c.lead)
                    .is_some_and(|b| b.trust >= 32 && b.favors <= 0)
            })
        {
            return Err("Build trust or return a favour first");
        }
        if option == 1 && c.story == Story::Fair && self.district.travel(Place::Park).is_none() {
            return Err("No reachable park");
        }
        if option == 1 && c.story == Story::Loan && self.pantry.fresh == 0 {
            return Err("No fresh ingredients");
        }
        Ok(())
    }
    pub(super) fn outcome(&mut self, c: Choice, option: usize, now: u64, place: Option<Place>) {
        let Some(i) = self.index(c.lead) else {
            return;
        };
        let venue = place.map_or(Venue::Address(self.address), Venue::Town);
        let mut cause = Cause::Daily;
        let mut who = Some(c.other);
        let p = &mut self.members[i];

        let mut amount = 0;
        let mut mood: i8 = 6;
        let mut trust = 0;
        let result = match (c.story, option) {
            (Story::Recital, 0) => {
                cause = Cause::Attended;
                trust = 15;
                mood = 18;
                "Made it in time for the first song"
            }
            (Story::Cover, 1) | (Story::Recital, 1) => {
                cause = Cause::Covered;
                if let Some(v) = self.contacts.iter_mut().find(|v| {
                    v.person
                        .bond(c.lead)
                        .is_some_and(|b| b.trust >= 32 && b.favors <= 0)
                }) {
                    who = Some(v.person.id);
                    v.person.record(
                        now,
                        "Came through for a friend",
                        8,
                        Cause::Helped,
                        Some(c.lead),
                        venue,
                    );
                    v.person.bond_mut(c.lead).favors += 1;
                    let b = p.bond_mut(v.person.id);
                    b.favors = (b.favors - 1).max(-20);
                }
                "A friend helped out. They will remember the favour"
            }
            (Story::Recital, _) => {
                cause = Cause::Absent;
                mood = -12;
                trust = -13;
                "An empty seat at the school concert"
            }
            (Story::Cover, 0) => {
                p.satisfy(Need::Rest, -38.);
                p.work.score = (p.work.score + 15).min(100);
                amount = 95;
                "Helped out at work"
            }
            (Story::Cover, _) => {
                p.satisfy(Need::Rest, 18.);
                "Took a quiet evening"
            }
            (Story::Garden, 0) => {
                trust = 8;
                cause = Cause::Helped;
                self.pantry.fresh = (self.pantry.fresh + 36).min(150);
                p.learn(Talent::Garden, 180, now);
                "Shared a harvest with friends"
            }
            (Story::Garden, 1) => {
                p.learn(Talent::Garden, 62, now);
                p.satisfy(Need::Fun, 17.);
                "Spent the day outside"
            }
            (Story::Garden, _) => {
                trust = 0;
                "Saved the money for another season"
            }
            (Story::Job, 0) => {
                p.satisfy(Need::Rest, -22.);
                p.work.score = (p.work.score + 24).min(100);
                p.learn(Talent::Care, 54, now);
                "Helped a new colleague"
            }
            (Story::Job, 1) => {
                amount = 75;
                "Accepted the performance bonus"
            }
            (Story::Job, _) => {
                p.work.leave = (p.work.leave + 2).min(5);
                "Made time for family"
            }
            (Story::Sale, 0) => {
                amount = 38 * p.level(Talent::Craft).max(p.level(Talent::Art)) as i64 + 15;
                p.learn(Talent::Social, 70, now);
                "Sold work at the weekend market"
            }
            (Story::Sale, 1) => {
                amount = 24;
                trust = 12;
                "Shared a table with a neighbour"
            }
            (Story::Sale, _) => {
                p.learn(Talent::Art, 32, now);
                "Spent the afternoon in the studio"
            }
            (Story::Repair, o) => {
                let skilled = p.level(Talent::Craft) >= 2 || p.has(Trait::Maker);
                let fixed = o == 0 || o == 1 && skilled;
                if let Some(item) = self
                    .house
                    .items
                    .iter_mut()
                    .find(|i| i.form().plumbed() && i.at.is_some())
                {
                    item.condition = if fixed { 100 } else { 0 };
                }
                if o == 0 {
                    "The plumber stopped the leak"
                } else if o == 1 {
                    p.learn(Talent::Craft, 95, now);
                    if skilled {
                        "Fixed the leak at home"
                    } else {
                        mood = -5;
                        "Still leaking. The fixture needs repair"
                    }
                } else {
                    "The fixture is off until it can be repaired"
                }
            }
            (Story::Loan, 0) => {
                let mut day = now / DAY + 1;
                while day % 7 != 4 {
                    day += 1;
                }
                self.promises.push(Promise {
                    lead: c.lead,
                    borrower: c.other,
                    payday: day * DAY + 9 * 60,
                });
                cause = Cause::Lent;
                trust = 17;
                if let Some(b) = p.bonds.iter_mut().find(|b| b.other == c.other) {
                    b.favors = (b.favors + 1).min(20);
                }
                "Helped out a friend"
            }
            (Story::Loan, 1) => {
                cause = Cause::Helped;
                trust = 8;
                self.pantry.fresh = self.pantry.fresh.saturating_sub(1);
                p.satisfy(Need::Food, 36.);
                "Shared what was in the cupboard"
            }
            (Story::Loan, _) => {
                cause = Cause::Declined;
                mood = -2;
                trust = -4;
                "Had to say no this time"
            }
            (Story::Care, 0) => {
                p.satisfy(Need::Health, 58.);
                p.sick = false;
                "Received treatment at the clinic"
            }
            (Story::Care, 1) => {
                cause = Cause::Helped;
                self.pantry.mess = self.pantry.mess.saturating_sub(4);
                p.satisfy(Need::Health, 24.);
                trust = 12;
                "A friend helped with the housework"
            }
            (Story::Care, _) => {
                p.satisfy(Need::Rest, 42.);
                p.satisfy(Need::Health, 12.);
                "Caught up on sleep"
            }
            (Story::Fair, 0) => {
                cause = Cause::Celebration;
                trust = 13;
                p.satisfy(Need::Food, 54.);
                "Hosted a neighbourhood supper"
            }
            (Story::Fair, 1) => {
                trust = 8;
                p.satisfy(Need::Health, 10.);
                p.satisfy(Need::Fun, 30.);
                "Explored the park together"
            }
            (Story::Fair, _) => {
                trust = 7;
                p.satisfy(Need::Company, 26.);
                "A long conversation at home"
            }
        };
        if matches!(
            c.story,
            Story::Job | Story::Cover | Story::Repair | Story::Sale
        ) && cause != Cause::Covered
            && trust == 0
        {
            who = None;
        }
        if c.story == Story::Recital && p.has(Trait::Caring)
            || c.story == Story::Job && p.has(Trait::Driven)
            || c.story == Story::Garden && p.has(Trait::Outdoors)
        {
            mood += mood.signum() * 5;
        }
        p.record(
            now,
            result,
            mood,
            cause,
            who.filter(|id| *id != c.lead),
            venue,
        );
        let lead = p.id;
        let name = p.bio.first.clone();
        if lead != c.other && (trust != 0 || c.story == Story::Recital) {
            if trust != 0 {
                p.bond_mut(c.other).adjust(trust, trust / 2, 0, now);
            }
            if let Some(q) = self.person_mut(c.other) {
                q.bond_mut(lead).adjust(trust, trust, 0, now);
                q.record(now, result, mood, cause, Some(lead), venue);
                match c.story {
                    Story::Fair | Story::Garden => {
                        q.satisfy(Need::Fun, 29.);
                        q.satisfy(Need::Company, 32.);
                    }
                    Story::Recital => {
                        q.learn(Talent::Music, 72, now);
                    }
                    Story::Loan if option == 1 => q.satisfy(Need::Food, 40.),
                    _ => {}
                }
            }
        }
        if amount != 0 {
            self.money(now, amount, result);
        }
        self.note(now, format!("{name} · {result}"));
    }

    pub(super) fn story(&mut self, now: u64) {
        if self.decision.is_some() || now.saturating_sub(self.last_story) < DAY {
            return;
        }
        // The clock offers a decision every second day. Walk a complete
        // cycle of story slots, and skip ineligible events rather than
        // accumulating their probability on one generic evening.
        let day = now / DAY;
        let slot = (day / 2) as usize;
        let seed = hash(self.id as u32) as usize;
        let adults: Vec<_> = self
            .members
            .iter()
            .filter(|p| p.bio.stage().adult())
            .collect();
        let children: Vec<_> = self
            .members
            .iter()
            .filter(|p| p.bio.stage().student())
            .collect();
        let workers: Vec<_> = adults
            .iter()
            .copied()
            .filter(|p| p.work.trade.shift().is_some())
            .collect();
        let pick = |len: usize| (slot + seed + slot / Story::ALL.len()) % len.max(1);
        let Some(&adult) = adults.get(pick(adults.len())) else {
            return;
        };
        let sick = self.members.iter().find(|p| p.sick);
        let child = children.get(pick(children.len())).copied();
        let worker = workers.get(pick(workers.len())).copied();
        let friend = self
            .contacts
            .get(pick(self.contacts.len()))
            .map(|v| v.person.id)
            .or_else(|| self.members.iter().find(|p| p.id != adult.id).map(|p| p.id));
        let first = (slot * 5 + seed) % Story::ALL.len();
        let next = (0..Story::ALL.len())
            .map(|n| Story::ALL[(first + n * 4) % Story::ALL.len()])
            .find(|s| match s {
                Story::Recital => {
                    child.is_some() && day % 7 < 5 && self.district.travel(Place::School).is_some()
                }
                Story::Care => sick.is_some() && friend.is_some(),
                Story::Cover | Story::Job => worker.is_some(),
                Story::Loan => {
                    !self.contacts.is_empty()
                        && !self
                            .promises
                            .iter()
                            .any(|loan| Some(loan.borrower) == friend)
                }
                Story::Sale => self.district.travel(Place::Shop).is_some(),
                Story::Garden => friend.is_some() && self.district.travel(Place::Garden).is_some(),
                Story::Fair => friend.is_some(),
                _ => true,
            })
            .unwrap_or(Story::Repair);
        let lead = match next {
            Story::Cover | Story::Job => worker.unwrap_or(adult),
            Story::Care => sick.unwrap_or(adult),
            _ => adult,
        };
        let other = match next {
            Story::Recital => child.unwrap().id,
            _ => friend.filter(|id| *id != lead.id).unwrap_or(adult.id),
        };
        self.decision = Some(Choice {
            story: next,
            lead: lead.id,
            other,
            due: now + if next == Story::Recital { 60 } else { 300 },
        });
        self.last_story = now;
    }
}
