//! Short-term wishes come from the people and objects at the current
//! address. A wish does not reserve an item or start a task. Only a
//! successful completion, by choice or by habit, earns its points.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Spark {
    Dream,
    Trait(Trait),
    Together,
    School,
    Care,
    Dispute,
    Explore,
    Home,
    Treat,
    NewSkill,
}

impl Spark {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dream => "Life ambition",
            Self::Trait(t) => t.name(),
            Self::Together => "Time together",
            Self::School => "School",
            Self::Care => "Someone needs help",
            Self::Dispute => "Make peace",
            Self::Explore => "In the neighbourhood",
            Self::Home => "Around the house",
            Self::Treat => "A little fun",
            Self::NewSkill => "Try a new skill",
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Wish {
    pub act: Act,
    pub who: Option<Id>,
    pub spark: Spark,
    pub until: u64,
    pub kept: bool,
}

impl Wish {
    pub fn prize(self) -> u16 {
        match self.spark {
            Spark::Care | Spark::Dispute | Spark::Explore => 15,
            Spark::Dream | Spark::Trait(_) | Spark::Together | Spark::NewSkill => 12,
            _ => 8,
        }
    }
    pub fn matches(self, o: Order) -> bool {
        self.act == o.act && self.who == o.with()
    }
    pub fn title(self, h: &Household) -> String {
        let name = self
            .who
            .and_then(|id| h.person(id))
            .map(|p| p.bio.first.as_str());
        if let Some(name) = name {
            use Act::*;
            return match self.act {
                Hug => format!("Give {name} a hug"),
                Teach => format!("Help {name} with homework"),
                Chat => format!("Catch up with {name}"),
                Joke => format!("Make {name} laugh"),
                Call => format!("Give {name} a call"),
                Invite => format!("Invite {name} over"),
                Share => format!("Share dinner with {name}"),
                Care => format!("Take care of {name}"),
                Duet => format!("Play with {name}"),
                Sorry => format!("Apologise to {name}"),
                Gift => format!("Give {name} a gift"),
                _ => format!("{} · {name}", self.act.name()),
            };
        }
        self.act.name().to_string()
    }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Wishes {
    pub list: Vec<Wish>,
    pub next: u64,
    pub fulfilled: u32,
}

impl Wishes {
    pub fn valid(&self, now: u64) -> bool {
        self.list.len() <= 3
            && self.next <= now.saturating_add(DAY)
            && self.list.iter().enumerate().all(|(i, w)| {
                w.until <= now.saturating_add(4 * DAY)
                    && !self.list[..i].iter().any(|a| a.act == w.act)
                    && eligible(w.act, w.who.is_some())
            })
    }
    pub fn keep(&mut self, slot: usize, now: u64) -> Why {
        let w = self.list.get_mut(slot).ok_or("This wish has changed")?;
        if !w.kept {
            w.until = now + 3 * DAY;
            w.kept = true;
        }
        Ok(())
    }
    pub fn pass(&mut self, slot: usize) {
        if slot < self.list.len() {
            self.list.remove(slot);
        }
    }
}

fn eligible(a: Act, social: bool) -> bool {
    use Act::*;
    if social {
        matches!(
            a,
            Hug | Teach | Chat | Joke | Call | Invite | Share | Care | Duet | Sorry | Gift
        )
    } else {
        matches!(
            a,
            Serve
                | Meal
                | Bake
                | Eat
                | Drink
                | Bath
                | Makeup
                | Laundry
                | Dishes
                | Fix
                | Clean
                | Upgrade
                | Read
                | Learn
                | Write
                | Code
                | Contract
                | Homework
                | Practice
                | Paint
                | Craft
                | Photo
                | Observe
                | Plant
                | Tend
                | Harvest
                | Watch
                | Music
                | Game
                | Toy
                | Workout
                | Stretch
                | Dance
                | Fish
                | Admire
                | Think
                | WalkPark
                | Visit
                | Research
                | Class
                | Match
                | Show
                | Bus
                | Dine
                | Shop
                | Concert
                | Volunteer
                | Groceries
        )
    }
}

impl Household {
    // Pick again at the time of the click. Replacing a sofa should not
    // invalidate a wish to read, nor should it allow reading a sold sofa.
    pub fn wish_order(&self, idx: usize, w: Wish, now: u64) -> Result<Order, &'static str> {
        if w.until <= now {
            return Err("This wish has passed");
        }
        let o = if let Some(id) = w.who {
            Order::person(w.act, id)
        } else if action::OUTINGS.contains(&w.act) || matches!(w.act, Act::Think | Act::Dine) {
            Order::new(w.act)
        } else if matches!(w.act, Act::Fix | Act::Clean | Act::Upgrade) {
            self.house
                .items
                .iter()
                .filter(|it| it.at.is_some() && (w.act != Act::Upgrade || it.form().powered()))
                .map(|it| Order::item(w.act, it.id))
                .find(|o| self.available(idx, *o, now).is_ok())
                .ok_or("There is nothing left to work on")?
        } else {
            self.preferred(idx, w.act, now)
                .ok_or("No available item. Check the room, supplies and utilities")?
        };
        self.available(idx, o, now)?;
        Ok(o)
    }
    fn new_wishes(&self, idx: usize, now: u64, book: &mut Vec<Wish>) {
        use Act::*;
        let p = &self.members[idx];
        let mut choices = Vec::new();
        let seed = hash((p.id as u32).wrapping_mul(7927) ^ (now / 360) as u32);
        let mut add = |o: Order, weight: i32, motive: Spark| {
            let a = o.act;
            if !eligible(a, o.with().is_some())
                || !a.allowed_for(p)
                || book.iter().any(|w| w.act == a)
                || self.available(idx, o, now).is_err()
            {
                return;
            }
            let mut score = weight
                + (hash(seed ^ (a as u32).wrapping_mul(157) ^ o.with().unwrap_or(0) as u32) % 39)
                    as i32;
            if p.repeated(a, now, 360) {
                score -= 49;
            }
            let spark = if matches!(motive, Spark::Care | Spark::Dispute | Spark::School) {
                motive
            } else if let Some(t) = p.bio.personality().find(|t| t.interests().contains(&a)) {
                score += 40;
                Spark::Trait(t)
            } else if p.bio.dream.counts(a) {
                score += 33;
                Spark::Dream
            } else if a.talent(p).is_some_and(|v| p.level(v) == 0) && o.with().is_none() {
                score += 8;
                Spark::NewSkill
            } else {
                motive
            };
            let w = Wish {
                act: a,
                who: o.with(),
                spark,
                until: now + DAY,
                kept: false,
            };
            choices.push((score, w));
        };
        for q in self
            .members
            .iter()
            .chain(self.contacts.iter().map(|c| &c.person))
        {
            if q.id == p.id {
                continue;
            }
            if !self.at_home(q.id, now) {
                add(Order::person(Call, q.id), 22, Spark::Together);
                add(Order::person(Invite, q.id), 17, Spark::Together);
                continue;
            }
            let offer = |a| Order::person(a, q.id);
            if p.shared(q.id).is_some_and(|m| m.cause == Cause::Dispute) {
                add(offer(Sorry), 104, Spark::Dispute);
            }
            if q.sick || q.need(Need::Health) < 42. {
                add(offer(Care), 99, Spark::Care);
            }
            for a in [Hug, Chat, Joke, Teach, Share, Duet, Gift] {
                let weight = if a == Teach && q.bio.stage().student() {
                    34
                } else if p.need(Need::Company) < 40. {
                    53
                } else {
                    18
                };
                add(offer(a), weight, Spark::Together);
            }
        }
        for it in self.house.items.iter().filter(|i| i.at.is_some()) {
            let offer = |a| Order::item(a, it.id);
            if it.condition < 30 {
                add(offer(Fix), 58, Spark::Home);
            }
            if it.dirt > 65 {
                add(offer(Clean), 31, Spark::Home);
            }
            if !it.improved && it.form().powered() && p.bio.dream == Dream::Builder {
                add(offer(Upgrade), 27, Spark::Home);
            }
            for &a in action::uses(it.form()) {
                let (score, why) = match a {
                    Homework if p.bio.stage().student() && !p.repeated(a, now, DAY) => {
                        (66, Spark::School)
                    }
                    Meal | Eat | Serve if p.need(Need::Food) < 48. => (55, Spark::Home),
                    Eat | Serve | Meal | Dishes | Laundry => (7, Spark::Home),
                    _ => (20, Spark::Treat),
                };
                add(offer(a), score, why);
            }
        }
        for &a in action::OUTINGS.iter().chain([&Dine]) {
            if p.bio.age >= 13 {
                add(Order::new(a), 17, Spark::Explore);
            }
        }
        add(Order::new(Think), 3, Spark::Treat);
        choices.sort_unstable_by_key(|(score, _)| std::cmp::Reverse(*score));
        for distinct in [true, false] {
            for &(_, w) in &choices {
                if book.len() >= 3 {
                    return;
                }
                if book.iter().all(|v| {
                    v.act != w.act
                        && (!distinct || v.spark != w.spark && (w.who.is_none() || v.who.is_none()))
                }) {
                    book.push(w);
                }
            }
        }
    }

    pub fn refresh_wishes(&mut self, now: u64) {
        for idx in 0..self.members.len() {
            let p = &self.members[idx];
            if p.wishes.next > now && p.wishes.list.iter().all(|w| w.until > now) {
                continue;
            }
            let mut wishes = std::mem::take(&mut self.members[idx].wishes);
            wishes
                .list
                .retain(|w| w.until > now && w.who.is_none_or(|k| self.person(k).is_some()));
            if wishes.next <= now {
                if wishes.list.len() < 3 {
                    self.new_wishes(idx, now, &mut wishes.list);
                }
                wishes.next = (now / 360 + 1) * 360;
            }
            self.members[idx].wishes = wishes;
        }
    }

    pub(super) fn grant_wish(&mut self, i: usize, o: Order, now: u64) {
        let Some(k) = self.members[i]
            .wishes
            .list
            .iter()
            .position(|v| v.until > now && v.matches(o))
        else {
            return;
        };
        let w = self.members[i].wishes.list.remove(k);
        let title = w.title(self);
        let p = &mut self.members[i];
        p.points = p.points.saturating_add(w.prize());
        p.wishes.fulfilled = p.wishes.fulfilled.saturating_add(1);
        p.record(
            now,
            format!("A wish came true · {title}"),
            5,
            Cause::Wish,
            w.who,
            w.act.place(p).map_or(Venue::Home, Venue::Town),
        );
        if w.kept || !o.automatic {
            let name = p.bio.first.clone();
            self.note(now, format!("{name} · {title} · +{} points", w.prize()));
        }
    }
}
