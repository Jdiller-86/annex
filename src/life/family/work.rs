//! Choices made during a shift affect the minutes actually spent on them.
//! Commuting, waiting for a shift and catching an early bus home do not
//! count. Work and school can introduce real, callable contacts.
use super::*;

options!(Approach{
    Steady=>"Steady pace", Push=>"Give it my all", Study=>"Learn on the job",
    Meet=>"Get to know people", Recover=>"Take it easy"
});
impl Approach {
    pub fn title(self, student: bool) -> &'static str {
        if student {
            match self {
                Self::Study => "Ask for extra help",
                Self::Meet => "Meet classmates",
                Self::Push => "Aim for top marks",
                _ => self.name(),
            }
        } else {
            self.name()
        }
    }
    pub fn help(self) -> &'static str {
        match self {
            Self::Steady => "A normal day with time for coffee or a chat.",
            Self::Push => {
                "Gain performance faster. Uses extra energy and leaves little time for fun."
            }
            Self::Study => "Practise the main skill twice as fast at a small cost to performance.",
            Self::Meet => "Spend an hour with others to make a contact. Less time for work.",
            Self::Recover => "Restore energy and fun at the cost of performance and training.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workday {
    pub choice: Approach,
    pub minutes: [u16; 5],
    pub delta: i16,
    pub paid: i64,
    pub partner: Option<Id>,
}
impl Default for Workday {
    fn default() -> Self {
        Self {
            choice: Approach::Steady,
            minutes: [0; 5],
            delta: 0,
            paid: 0,
            partner: None,
        }
    }
}
impl Workday {
    pub fn total(&self) -> u32 {
        self.minutes.iter().copied().map(u32::from).sum()
    }
    pub fn valid(&self) -> bool {
        self.total() <= 1800
            && self.delta.unsigned_abs() <= 200
            && (0..=1_000_000).contains(&self.paid)
    }
    fn fraction(&self, a: Approach) -> f32 {
        f32::from(self.minutes[a as usize]) / self.total().max(1) as f32
    }
    pub(super) fn score(&self) -> i16 {
        use Approach::*;
        (self.fraction(Push) * 12.
            - self.fraction(Study) * 5.
            - self.fraction(Meet) * 8.
            - self.fraction(Recover) * 16.)
            .round() as i16
    }
    pub(super) fn xp(&self) -> u32 {
        let weighted = 1. + self.fraction(Approach::Study)
            - self.fraction(Approach::Recover) * 0.8
            - self.fraction(Approach::Meet) * 0.5;
        (64. * weighted).round() as u32
    }
}
impl Person {
    pub(super) fn attend(&mut self) {
        use Approach::*;
        let day = &mut self.work.day;
        let i = day.choice as usize;
        day.minutes[i] = day.minutes[i].saturating_add(1);
        match day.choice {
            Steady => self.satisfy(Need::Company, 0.044),
            Push => {
                self.satisfy(Need::Rest, -0.038);
                self.satisfy(Need::Fun, -0.053);
            }
            Study => {
                self.satisfy(Need::Rest, -0.018);
                self.satisfy(Need::Company, 0.024);
            }
            Meet => {
                self.satisfy(Need::Company, 0.18);
                self.satisfy(Need::Fun, 0.038);
            }
            Recover => {
                self.satisfy(Need::Rest, 0.09);
                self.satisfy(Need::Fun, 0.11);
            }
        }
    }
}
impl Household {
    pub(super) fn make_contact(&mut self, i: usize, now: u64, next: &mut Id) {
        let p = &self.members[i];
        let minutes = p.work.day.minutes[Approach::Meet as usize];
        if minutes < 60 {
            return;
        }
        let trade = p.work.trade;
        let student = trade == Trade::Student;
        let day = p.work.days;
        let peer = |c: &&Visitor| {
            c.person.work.trade == trade && (!student || c.person.bio.age.abs_diff(p.bio.age) <= 2)
        };
        let mut matches = self.contacts.iter().enumerate().filter(|(_, c)| peer(c));
        let count = matches.clone().count();
        let partner = if count == 0 || count < 3 && day.is_multiple_of(3) {
            None
        } else {
            matches
                .find(|(_, c)| c.person.id == p.work.day.partner.unwrap_or(0))
                .map(|(k, _)| k)
                .filter(|_| day % 3 == 1)
                .or_else(|| {
                    self.contacts
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| peer(c))
                        .min_by_key(|(_, c)| p.bond(c.person.id).map_or(0, |b| b.last_met))
                        .map(|(k, _)| k)
                })
        };
        let k = if let Some(k) = partner {
            k
        } else if self.contacts.len() < 24 {
            let id = allocate(next);
            let mut dice = Dice(hash(id as u32 ^ 0x5a715140));
            let age = if student {
                p.bio.age
            } else {
                19 + dice.roll(40) as u8
            };
            let mut profile = Profile::new(&mut dice, age);
            // A classroom can have two people with the same first name,
            // but avoid identical phone-book entries.
            for _ in 0..20 {
                if !self
                    .members
                    .iter()
                    .chain(self.contacts.iter().map(|c| &c.person))
                    .any(|q| q.bio.first == profile.first && q.bio.last == profile.last)
                {
                    break;
                }
                profile = Profile::new(&mut dice, age);
            }
            let mut q = Person::new(id, profile, self.house.front(), trade, now);
            for m in &mut self.members {
                m.bonds.push(Bond::new(id, Kin::Stranger));
                q.bonds.push(Bond::new(m.id, Kin::Stranger));
            }
            self.contacts.push(Visitor {
                person: q,
                until: 0,
            });
            self.contacts.len() - 1
        } else {
            return;
        };
        let p = &mut self.members[i];
        let q = &mut self.contacts[k].person;
        p.work.day.partner = Some(q.id);
        let added = 8 + (minutes / 35).min(13) as i16;
        let new = p.bond(q.id).is_none_or(|b| b.last_met == 0);
        p.bond_mut(q.id).adjust(added, added / 2, 0, now);
        q.bond_mut(p.id).adjust(added, added / 2, 0, now);
        let venue = trade
            .shift()
            .and_then(|s| s.place)
            .map_or(Venue::Home, Venue::Town);
        let where_ = if student { "school" } else { "work" };
        let what = if new { "met" } else { "caught up with" };
        let msg = format!("{} {what} {} at {where_}", p.bio.first, q.bio.name());
        p.record(now, msg.clone(), 6, Cause::Colleague, Some(q.id), venue);
        q.record(now, msg.clone(), 6, Cause::Colleague, Some(p.id), venue);
        p.learn(Talent::Social, u32::from(minutes).min(240) / 3, now);
        self.note(now, msg);
    }
}
