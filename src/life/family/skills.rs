//! A log describes what a resident actually practised. Going to work earns
//! ordinary experience, but a practical distinction requires more than ten
//! repetitions of a shift. Rewards remain attached to the resident.
use super::*;

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Practice {
    pub count: u32,
    pub minutes: u32,
    pub kinds: Vec<Act>,
    pub last: Option<u64>,
}
pub struct Badge {
    pub title: &'static str,
    pub benefit: &'static str,
    pub examples: &'static [Act],
    pub target: u32,
    pub variety: usize,
}
impl Talent {
    pub fn badge(self) -> Badge {
        use Act::*;
        let (title, benefit, target, variety, examples): (_, _, _, _, &[Act]) = match self {
            Self::Cooking => (
                "The long table",
                "Serve two more portions when cooking for everyone.",
                12,
                3,
                &[Meal, Serve, Bake, Drink, Dine],
            ),
            Self::Craft => (
                "Repair café",
                "Appliance upgrades cost half price.",
                8,
                2,
                &[Craft, Fix, Upgrade],
            ),
            Self::Art => (
                "First edition",
                "Earn 50% more on art, prints and stories.",
                10,
                3,
                &[Paint, Write, Photo, Show],
            ),
            Self::Music => (
                "Encore",
                "Earn double from concerts.",
                12,
                2,
                &[Practice, Music, Duet, Concert],
            ),
            Self::Sport => (
                "Second wind",
                "Tire half as fast during workouts and dancing.",
                12,
                3,
                &[Workout, Stretch, Dance, Match, WalkPark],
            ),
            Self::Garden => (
                "Seed keeper",
                "Each harvest yields four extra portions.",
                10,
                3,
                &[Plant, Tend, Harvest, Volunteer, Fish],
            ),
            Self::Social => (
                "Good company",
                "Build extra trust and closeness in friendly conversations.",
                16,
                4,
                &[
                    Chat, Joke, Hug, Gift, Call, Visit, Share, Date, Flirt, Party,
                ],
            ),
            Self::Logic => (
                "Open mind",
                "Courses are half price. Earn more performance from homework.",
                12,
                4,
                &[Read, Learn, Game, Research, Homework, Observe, Class],
            ),
            Self::Tech => (
                "Studio launch",
                "Earn 35% more from apps and commissions.",
                9,
                2,
                &[Code, Contract],
            ),
            Self::Care => (
                "Helping hands",
                "Give more effective care and tutoring.",
                6,
                2,
                &[Care, Teach, Adopt],
            ),
        };
        Badge {
            title,
            benefit,
            target,
            variety,
            examples,
        }
    }
}
impl Practice {
    pub fn valid(&self, skill: Talent, now: u64) -> bool {
        let badge = skill.badge();
        self.last.is_none_or(|t| t <= now)
            && self.kinds.len() <= badge.examples.len()
            && self.count >= self.kinds.len() as u32
            && self
                .kinds
                .iter()
                .enumerate()
                .all(|(k, a)| badge.examples.contains(a) && !self.kinds[..k].contains(a))
    }
}
impl Person {
    pub fn distinction(&self, skill: Talent) -> bool {
        let book = &self.practice[skill as usize];
        let badge = skill.badge();
        book.count >= badge.target && book.kinds.len() >= badge.variety
    }
    pub(super) fn practise(&mut self, a: Act, minutes: u16, now: u64) -> Option<&'static str> {
        let skill = a.talent(self)?;
        let badge = skill.badge();
        if !badge.examples.contains(&a) {
            return None;
        }
        let had = self.distinction(skill);
        let log = &mut self.practice[skill as usize];
        log.last = Some(now);
        log.count = log.count.saturating_add(1);
        log.minutes = log.minutes.saturating_add(u32::from(minutes));
        if !log.kinds.contains(&a) {
            log.kinds.push(a);
        }
        if !had && self.distinction(skill) {
            self.points = self.points.saturating_add(40);
            self.record(
                now,
                format!("Earned {} · +40 points", badge.title),
                14,
                Cause::Badge(skill),
                None,
                a.place(self).map_or(Venue::Home, Venue::Town),
            );
            return Some(badge.title);
        }
        None
    }
}

impl Household {
    /// Propose a concrete plan for a skill or opportunity. Use the same
    /// validation, owners, schedules and relationships as an ordinary click.
    pub fn suggest(&self, i: usize, a: Act, now: u64) -> Result<Order, &'static str> {
        use Act::*;
        let p = &self.members[i];
        if !a.allowed_for(p) {
            return Err("Not available at this age");
        }
        if matches!(a, Call | Invite) || action::SOCIAL.contains(&a) {
            let mut why = "No one is available";
            let mut best = None;
            let mut weight = i32::MIN;
            for q in self
                .members
                .iter()
                .chain(self.contacts.iter().chain(&self.guests).map(|v| &v.person))
            {
                if q.id == p.id {
                    continue;
                }
                let o = Order::person(a, q.id);
                if let Err(msg) = self.available(i, o, now) {
                    why = msg;
                    continue;
                }
                let rank = p
                    .bond(q.id)
                    .map_or(0, |b| i32::from(b.warmth) + i32::from(b.trust))
                    + if a == Call && !self.at_home(q.id, now) || a == Care && q.sick {
                        300
                    } else {
                        0
                    };
                if rank > weight {
                    best = Some(o);
                    weight = rank;
                }
            }
            return best.ok_or(why);
        }
        if action::OUTINGS.contains(&a)
            || matches!(a, Dine | Think | Party | Shift | School | Birthday | Adopt)
        {
            let o = Order::new(a);
            self.available(i, o, now)?;
            return Ok(o);
        }
        if let Some(o) = self.preferred(i, a, now) {
            return Ok(o);
        }
        let mut why = "Place the right furniture first";
        for it in self.house.items.iter().filter(|it| {
            it.at.is_some()
                && (action::uses(it.form()).contains(&a)
                    || matches!(a, Fix | Clean)
                    || a == Upgrade && it.form().powered())
        }) {
            let o = Order::item(a, it.id);
            match self.available(i, o, now) {
                Ok(()) => return Ok(o),
                Err(msg) => why = msg,
            }
        }
        Err(why)
    }
}
