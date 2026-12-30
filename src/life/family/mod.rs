//! Household rules and local time. Changes in city services affect the
//! same family at home and while the mayor is looking at another district.
mod comfort;
mod company;
mod daily;
mod decisions;
mod intent;
mod motive;
mod plans;
pub use plans::{Plan, Promise};
mod projects;
mod resolve;
mod routine;
mod seating;
mod sleep;
pub(super) use seating::fits_seat;
mod skills;
pub use projects::{Board, Project};
mod talk;
mod wishes;
mod work;
use super::{
    Address, Id,
    action::{self, Act, Order, Target, Task},
    catalogue::Form,
    clock::DAY,
    house::{House, Item, Routes, Spot, Why},
    neighborhood::{District, Place},
    people::*,
};
use crate::{city::Lot, land::hash};
pub use decisions::Choice;
use serde::{Deserialize, Serialize};
pub use skills::Practice;
use std::collections::VecDeque;
pub use talk::Topic;
pub use wishes::Wishes;
pub use work::{Approach, Workday};
pub const LIMIT: usize = 8;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub time: u64,
    pub message: String,
    pub amount: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Visitor {
    pub person: Person,
    pub until: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Keepsake {
    pub id: Id,
    pub bio: Profile,
    pub day: u64,
    pub memories: VecDeque<Memory>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pantry {
    pub fresh: u16,
    pub meals: u16,
    pub cooked: u64,
    pub unpowered: u16,
    pub mess: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Household {
    pub id: Id,
    pub address: Address,
    pub members: Vec<Person>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projects: Vec<projects::Contribution>,
    pub contacts: Vec<Visitor>,
    /// Local poses for visiting members of other registered households.
    /// The real resident and their appointment are saved at their home.
    #[serde(skip)]
    pub guests: Vec<Visitor>,
    pub remembered: Vec<Keepsake>,
    pub house: House,
    pub cash: i64,
    pub pantry: Pantry,
    pub journal: VecDeque<Entry>,
    pub ledger: VecDeque<Entry>,
    pub selected: Id,
    pub created: u64,
    pub last_played: u64,
    /// A household left in the background remembers where the player was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) bookmark: Option<super::desk::Bookmark>,
    pub decision: Option<Choice>,
    #[serde(default)]
    pub promises: Vec<Promise>,
    #[serde(default)]
    pub plans: Vec<Plan>,
    pub alert: bool,
    pub lifespan: u16,
    pub due: i64,
    pub next_rent: u64,
    pub loan: i64,
    pub paid: u32,
    pub extra: u8,
    pub beds_made: u16,
    pub last_story: u64,
    pub party_until: u64,
    #[serde(skip)]
    pub nav: Routes,
    #[serde(skip)]
    pub district: District,
}
pub fn allocate(next: &mut Id) -> Id {
    let id = *next;
    *next += 1;
    id
}

impl Address {
    // Reproduce the same first roll for the architect and the new residents.
    // Continuing from that roll keeps biographies stable for a given address.
    pub(super) fn starting_family(self, lot: &Lot, count: usize) -> (bool, Dice) {
        let mut dice = Dice(hash(lot.seed ^ self.unit.wrapping_mul(1527)));
        (dice.roll(if count > 2 { 4 } else { 3 }) != 0, dice)
    }
}

impl Household {
    pub fn settle(
        id: Id,
        lot: &Lot,
        address: Address,
        house: House,
        district: District,
        now: u64,
        next: &mut Id,
    ) -> Self {
        let count = address.residents(lot).max(1);
        let (family, mut dice) = address.starting_family(lot, count);
        let nav = Routes::new(&house);
        let mut people: Vec<Person> = Vec::new();
        let available = Trade::ALL
            .iter()
            .copied()
            .filter(|t| *t != Trade::Student && t.available(&district))
            .collect::<Vec<_>>();
        let mut used = Vec::new();
        for n in 0..count {
            let age = if !family {
                20 + dice.roll(37)
            } else {
                match n {
                    0 => 32 + dice.roll(12),
                    1 => 31 + dice.roll(12),
                    2 => 6 + dice.roll(7),
                    3 => 65 + dice.roll(14),
                    4 => 13 + dice.roll(5),
                    _ => 3,
                }
            } as u8;
            let mut profile = Profile::new(&mut dice, age);
            if n > 0 && family {
                profile.last = people[0].bio.last.clone();
                if n >= 2 {
                    profile.look.skin = people[0].bio.look.skin;
                    profile.look.eye = people[1].bio.look.eye;
                }
            }
            avoid_clash(&mut profile, &people);
            let eligible: Vec<_> = house
                .items
                .iter()
                .filter(|i| {
                    i.form().seat()
                        || i.form().bed()
                        || matches!(
                            i.form(),
                            Form::Cooker
                                | Form::Fridge
                                | Form::Bookshelf
                                | Form::Desk
                                | Form::Table
                                | Form::Computer
                        )
                })
                .flat_map(|i| nav.near(i.id).iter().copied())
                .filter(|a| !used.contains(a) && a.level == 0 && house.tile(0, a.tile()) != 0)
                .collect();
            let pos = if let Some(&pos) = eligible.iter().max_by_key(|p| {
                let separation = used
                    .iter()
                    .map(|other| p.distance(*other))
                    .min()
                    .unwrap_or(1)
                    .min(6);
                let centre =
                    (p.point() - glam::vec2(house.width as f32, house.depth as f32) * 0.5).length();
                100 * separation as i32 - (centre * 5.) as i32
            }) {
                pos
            } else {
                house.front()
            };
            used.push(pos);
            let mut p = Person::new(allocate(next), profile, pos, dice.pick(&available), now);
            for (k, other) in people.iter_mut().enumerate() {
                let kin = if family {
                    match (n, k) {
                        (1, 0) => Kin::Partner,
                        (3, 0 | 1) => Kin::Child,
                        (3, _) => Kin::Grandchild,
                        (_, 0 | 1) => Kin::Parent,
                        (_, 3) => Kin::Grand,
                        _ => Kin::Sibling,
                    }
                } else {
                    Kin::Housemate
                };
                p.bonds.push(Bond::new(other.id, kin));
                other.bonds.push(Bond::new(p.id, kin.opposite()));
            }
            // Starting to play in the afternoon cannot retroactively
            // count as skipping the morning's shift.
            if p.work
                .trade
                .shift()
                .is_some_and(|s| now % DAY >= u64::from(s.start))
            {
                p.work.last_shift = Some(now / DAY);
            }
            people.push(p);
        }
        let mut contacts = Vec::new();
        for _ in 0..3 {
            let age = 23 + dice.roll(35) as u8;
            let mut other = Profile::new(&mut dice, age);
            avoid_clash(&mut other, &people);
            let mut visitor = Person::new(
                allocate(next),
                other,
                house.front(),
                dice.pick(&available),
                now,
            );
            for p in &mut people {
                let kin = if contacts.is_empty() {
                    Kin::Friend
                } else {
                    Kin::Stranger
                };
                p.bonds.push(Bond::new(visitor.id, kin));
                visitor.bonds.push(Bond::new(p.id, kin));
            }
            contacts.push(Visitor {
                person: visitor,
                until: 0,
            });
        }
        let mut f = Self {
            id,
            address,
            selected: people[0].id,
            members: people,
            projects: Vec::new(),
            contacts,
            guests: Vec::new(),
            remembered: vec![],
            house,
            nav,
            district,
            cash: 5400 + 3450 * lot.wealth as i64 + 1350 * count as i64,
            pantry: Pantry {
                fresh: 12 + count as u16 * 3,
                meals: count as u16,
                cooked: now,
                unpowered: 0,
                mess: 0,
            },
            journal: VecDeque::new(),
            ledger: VecDeque::new(),
            created: now,
            last_played: now,
            bookmark: None,
            decision: None,
            promises: Vec::new(),
            plans: Vec::new(),
            alert: true,
            lifespan: 28,
            due: 0,
            next_rent: (now / DAY + 7) * DAY,
            loan: 0,
            paid: 0,
            extra: 0,
            beds_made: 0,
            last_story: now,
            party_until: 0,
        };
        f.note(
            now,
            format!(
                "At home in {}. Weekly housing is ${}.",
                address.label(lot),
                f.rent()
            ),
        );
        f
    }
    pub fn index(&self, id: Id) -> Option<usize> {
        self.members.iter().position(|p| p.id == id)
    }
    pub fn person(&self, id: Id) -> Option<&Person> {
        self.members
            .iter()
            .chain(self.contacts.iter().chain(&self.guests).map(|c| &c.person))
            .find(|p| p.id == id)
    }
    fn person_mut(&mut self, id: Id) -> Option<&mut Person> {
        self.members
            .iter_mut()
            .chain(
                self.contacts
                    .iter_mut()
                    .chain(&mut self.guests)
                    .map(|c| &mut c.person),
            )
            .find(|p| p.id == id)
    }
    pub fn selected_index(&self) -> usize {
        self.index(self.selected).unwrap_or(0)
    }
    pub fn active(&self) -> &Person {
        &self.members[self.selected_index()]
    }
    pub fn visiting(&self, id: Id, now: u64) -> bool {
        self.contacts
            .iter()
            .chain(&self.guests)
            .any(|c| c.person.id == id && c.until > now)
    }
    pub fn at_home(&self, id: Id, now: u64) -> bool {
        self.members
            .iter()
            .any(|p| p.id == id && !p.task.as_ref().is_some_and(Task::away))
            || self.visiting(id, now)
    }
    pub fn rent(&self) -> i64 {
        self.district.rent
            + if self.house.frame.flat { 24 } else { 65 }
            + self.house.area() as i64 / 3
    }
    pub fn note(&mut self, now: u64, message: impl Into<String>) {
        let message = message.into();
        if self
            .journal
            .front()
            .is_some_and(|e| e.message == message && now.saturating_sub(e.time) < 90)
        {
            return;
        }
        self.journal.push_front(Entry {
            time: now,
            message,
            amount: 0,
        });
        self.journal.truncate(70);
    }
    pub fn money(&mut self, now: u64, amount: i64, text: impl Into<String>) {
        self.cash = self.cash.saturating_add(amount);
        let entry = Entry {
            time: now,
            message: text.into(),
            amount,
        };
        self.ledger.push_front(entry.clone());
        self.ledger.truncate(100);
        if amount.unsigned_abs() >= 45 {
            self.journal.push_front(entry);
            self.journal.truncate(70);
        }
    }
    pub fn pay_due(&mut self, now: u64) {
        let n = self.due.min(self.cash.max(0));
        if n > 0 {
            self.due -= n;
            self.money(now, -n, "Paid housing arrears");
        }
    }
    pub fn borrow(&mut self, now: u64) -> Why {
        if self.loan != 0 {
            return Err("Repay the current loan first");
        }
        self.loan = 1200;
        self.money(now, 1000, "Community loan · six weekly payments of $200");
        Ok(())
    }
    pub fn reskill(&mut self, now: u64, k: Perk) -> Why {
        let i = self.selected_index();
        let p = &mut self.members[i];
        if p.points < 100 {
            return Err("Earn 100 points through skills and goals first");
        }
        if p.perk(k) {
            return Err("Already earned");
        }
        p.points -= 100;
        p.perks.push(k);
        p.remember(now, format!("Earned {}", k.name()), 15);
        Ok(())
    }
    pub fn hire(&mut self, now: u64, job: Trade) -> Why {
        let i = self.selected_index();
        let p = &mut self.members[i];
        if !p.bio.stage().adult() || job == Trade::Student {
            return Err("Finish school before starting a career");
        }
        if job == Trade::Retired && p.bio.age < 60 {
            return Err("Retirement starts at 60");
        }
        if !matches!(job, Trade::None | Trade::Retired) && !job.available(&self.district) {
            return Err("Connect a workplace in that sector");
        }
        if p.task.as_ref().is_some_and(|t| t.order.act == Act::Shift) {
            return Err("Finish the current shift first");
        }
        if p.work.trade == job {
            return Err("Already in this career");
        }
        let last = p.work.last_shift;
        p.work = Career::new(job);
        p.work.last_shift = last;
        let msg = format!("{} • {}", p.bio.first, job.name());
        p.record(
            now,
            msg.clone(),
            7,
            Cause::Career,
            None,
            job.shift()
                .and_then(|s| s.place)
                .map_or(Venue::Home, Venue::Town),
        );
        self.note(now, msg);
        Ok(())
    }
    pub fn can_relate(&self, a: Id, b: Id, kin: Kin) -> Why {
        if a == b {
            return Err("Choose two different people");
        }
        let x = self.person(a).ok_or("Choose a household member")?;
        let y = self.person(b).ok_or("Choose a household member")?;
        let diff = x.bio.age as i16 - y.bio.age as i16;
        if (kin == Kin::Parent && diff > -16)
            || (kin == Kin::Child && diff < 16)
            || (kin == Kin::Grand && diff > -32)
            || (kin == Kin::Grandchild && diff < 32)
        {
            return Err("Check the age difference between generations");
        }
        if kin.couple()
            && (!x.bio.stage().adult()
                || !y.bio.stage().adult()
                || x.bonds.iter().any(|r| r.other != b && r.relation.couple())
                || y.bonds.iter().any(|r| r.other != a && r.relation.couple()))
        {
            return Err("Choose two single adults");
        }
        Ok(())
    }
    pub fn edit_relationship(&mut self, a: Id, b: Id, kin: Kin) -> Why {
        self.can_relate(a, b, kin)?;
        *self.person_mut(a).unwrap().bond_mut(b) = Bond::new(b, kin);
        *self.person_mut(b).unwrap().bond_mut(a) = Bond::new(a, kin.opposite());
        Ok(())
    }
}

/// How the child of this guardian sees an existing household member.
/// A sibling, grandparent or co-parent is still related after a move.
pub(super) fn child_relation(person: &Person, guardian: Id) -> Kin {
    if person.id == guardian {
        return Kin::Parent;
    }
    match person.bond(guardian).map(|b| b.relation) {
        Some(Kin::Partner | Kin::Spouse) => Kin::Parent,
        Some(Kin::Parent) => Kin::Sibling,
        Some(Kin::Child) => Kin::Grand,
        Some(k) if k.family() => Kin::Relative,
        _ => Kin::Housemate,
    }
}

pub(super) fn avoid_clash(p: &mut Profile, people: &[Person]) {
    if people.iter().any(|x| x.bio.first == p.first)
        && let Some(name) = FIRST
            .iter()
            .find(|&&name| people.iter().all(|x| x.bio.first != name))
    {
        p.first = (*name).into();
    }
}

#[cfg(test)]
mod tests;
