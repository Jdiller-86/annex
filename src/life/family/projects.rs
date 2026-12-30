//! Three-step neighbourhood projects. Each offer needs actual amenities or
//! equipment and the player chooses which one to undertake. Once finished
//! the effect stays with the place where people benefited, even if the host
//! later starts a new life across town.
use super::*;
use glam::Vec2;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Impact {
    Health,
    Education,
    Community,
}
impl Impact {
    pub fn title(self) -> &'static str {
        match self {
            Self::Health => "health",
            Self::Education => "training",
            Self::Community => "approval",
        }
    }
    pub fn strength(self) -> u8 {
        match self {
            Self::Health => 6,
            Self::Education => 8,
            Self::Community => 7,
        }
    }
}

macro_rules! projects {
    ($($id:ident $name:literal $channel:ident $pay:literal [$a:ident $b:ident $c:ident] $line:literal;)*)=>{
        options!(Project{$($id=>$name,)*});
        impl Project{
            pub fn impact(self)->Impact{match self{$(Self::$id=>Impact::$channel,)*}}
            pub fn grant(self)->i64{match self{$(Self::$id=>$pay,)*}}
            pub fn steps(self)->[Act;3]{match self{$(Self::$id=>[Act::$a,Act::$b,Act::$c],)*}}
            pub fn pitch(self)->&'static str{match self{$(Self::$id=>$line,)*}}
        }
    }
}
projects! {
    FirstAid "A meal for every table" Health 105 [Groceries Serve Volunteer] "A community garden needs cooks for a free neighbourhood lunch.";
    Cookies "Market morning" Community 70 [Read Bake Shop] "The local shop has offered a counter to a first-time baker.";
    Pantry "Seed to supper" Health 100 [Plant Harvest Volunteer] "Start a crop at home, let it ripen and take the harvest to a garden.";
    Reading "Story hour" Education 85 [Read Write Research] "Write a new story for the children's section of the library.";
    Classwork "Science fair" Education 40 [Read Homework School] "Research a subject and take a finished project to school.";
    Welcome "Welcome wagon" Community 45 [Call Chat Visit] "Meet a newcomer and introduce them to the neighbourhood.";
    Talent "The local stage" Community 140 [Practice Duet Concert] "Rehearse with a friend and play a benefit concert in town.";
    Outdoors "Walking club" Health 50 [WalkPark Stretch WalkPark] "Scout a route, warm up, then lead a second walk in the park.";
    Matchday "The Sunday league" Health 90 [Workout WalkPark Match] "Put in the training and join the local club for a match.";
    Show "Our streets in pictures" Community 115 [WalkPark Photo Show] "Take a walk and bring a photograph of city life to an exhibition.";
    DayJob "Apprentice exchange" Education 105 [Learn Chat Shift] "Study a skill, talk it over and demonstrate it on the next shift.";
    Code "A free city guide" Education 110 [Research Code Contract] "Work from library archives to publish a local guide.";
    BusRide "Shop along the line" Community 60 [Bus Shop Bus] "Try the bus both ways and report on the local shopping trip.";
    Art "The street gallery" Community 95 [Admire Paint Show] "Pick a subject and paint something to show in town.";
    Kitchen "The recipe exchange" Health 80 [Chat Serve Share] "Talk recipes, make a batch for the house and share a meal.";
    Tutoring "After school" Education 75 [Learn Teach Research] "Tutor a student and assemble reading notes at the library.";
    Exchange "Saturday lessons" Education 90 [Learn Class Chat] "Attend a course and share something new with a friend.";
    Gathering "Open house" Community 115 [Music Invite Party] "Organise an evening for your neighbours and their friends.";
    Evening "A listening ear" Health 40 [Call Chat Hug] "Check in on someone who could use a conversation and a hug.";
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Commitment {
    pub kind: Project,
    pub completed: u8,
    pub started: u64,
    pub end: u64,
    centre: Option<Vec2>,
}
impl Commitment {
    pub fn next(self) -> Act {
        self.kind.steps()[self.completed as usize]
    }
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub current: Option<Commitment>,
    pub finished: u32,
    pub last: Option<Project>,
    pub next: u64,
}
impl Board {
    pub fn valid(&self, now: u64) -> bool {
        self.next <= now.saturating_add(DAY)
            && self.current.is_none_or(|v| {
                v.completed < 3
                    && v.started <= now
                    && v.end == v.started.saturating_add(5 * DAY)
                    && v.centre.is_none_or(Vec2::is_finite)
            })
    }
}
pub const REACH: f32 = 275.;
const TERM: u64 = 45 * DAY;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Contribution {
    pub kind: Project,
    pub centre: Vec2,
    pub end: u64,
}
impl Contribution {
    pub fn valid(self, now: u64) -> bool {
        self.centre.is_finite() && self.end <= now.saturating_add(TERM)
    }
    pub fn affect(self, city: &mut crate::city::City) {
        let benefit = self.kind.impact();
        for l in &mut city.lots {
            let d = l.parcel.pos.distance_squared(self.centre);
            if d >= REACH * REACH || l.zone != crate::city::Zone::Housing {
                continue;
            }
            let effect = (f32::from(benefit.strength()) * (1. - d / (REACH * REACH))).round() as u8;
            // A shared project should benefit the neighbours once, even
            // if several apartments run similar events on the same block.
            let channel = &mut l.projects[benefit as usize];
            *channel = (*channel).max(effect);
        }
    }
}
impl Household {
    pub fn offers(&self, i: usize, now: u64) -> Vec<Project> {
        use Act::*;
        let p = &self.members[i];
        let board = &p.projects;
        if p.bio.stage() == Stage::Toddler || board.current.is_some() || board.next > now {
            return vec![];
        }
        let mut supported = [false; Act::ALL.len()];
        supported[Stretch as usize] = !self.nav.exercise.is_empty();
        let mut has_meals = false;
        for it in self.house.items.iter().filter(|it| it.at.is_some()) {
            for &a in action::uses(it.form()) {
                supported[a as usize] = true;
            }
            has_meals |= it.form() == Form::Fridge;
        }
        let feasible = |a: Act| {
            if !a.allowed_for(p) || self.opening(p, a).is_err() {
                return false;
            }
            match a {
                Concert => p.level(Talent::Music) >= 3,
                Shift | School | Party => true,
                Invite | Visit => !self.contacts.is_empty(),
                Call => !self.contacts.is_empty() || self.members.len() > 1,
                Teach => self
                    .members
                    .iter()
                    .any(|q| p.id != q.id && q.bio.stage().student()),
                Share => has_meals && self.members.len() > 1,
                Chat | Hug | Duet => self.members.len() > 1 || !self.contacts.is_empty(),
                _ => supported[a as usize] || action::OUTINGS.contains(&a),
            }
        };
        let seed = hash(p.id as u32 ^ (now / DAY) as u32);
        let mut candidates = Vec::new();
        for &kind in Project::ALL {
            let steps = kind.steps();
            if !steps.into_iter().all(feasible) {
                continue;
            }
            let weight = steps
                .into_iter()
                .map(|a| {
                    13 * i32::from(p.bio.dream.counts(a))
                        + 11 * i32::from(p.bio.enjoys(a))
                        + 20 * i32::from(a == School)
                })
                .sum::<i32>()
                - 90 * i32::from(board.last == Some(kind));
            let score = weight + (hash(seed ^ (kind as u32).wrapping_mul(397)) % 41) as i32;
            candidates.push((kind, score));
        }
        candidates.sort_by_key(|&(_, s)| std::cmp::Reverse(s));
        candidates.into_iter().take(3).map(|(k, _)| k).collect()
    }
    pub fn project(&mut self, i: usize, kind: Option<Project>, now: u64) -> Why {
        if let Some(kind) = kind {
            if !self.offers(i, now).contains(&kind) {
                return Err("Choose a project from today's list");
            }
            let p = &mut self.members[i];
            p.projects.current = Some(Commitment {
                kind,
                completed: 0,
                started: now,
                end: now + 5 * DAY,
                centre: None,
            });
            let msg = format!("{} took on {} · 5 days to go", p.bio.first, kind.name());
            self.note(now, msg);
        } else {
            let board = &mut self.members[i].projects;
            let goal = board.current.take().ok_or("No project in progress")?;
            board.next = (now / DAY + 1) * DAY;
            self.note(
                now,
                format!("Withdrew from {}. New offers tomorrow.", goal.kind.name()),
            );
        }
        Ok(())
    }
    pub(super) fn deadlines(&mut self, now: u64) {
        self.projects.retain(|c| c.end > now);
        for i in 0..self.members.len() {
            let p = &mut self.members[i];
            if let Some(c) = p.projects.current
                && c.end <= now
            {
                p.projects.current = None;
                let msg = format!("{} ran out of time on {}", p.bio.first, c.kind.name());
                self.note(now, msg);
            }
        }
    }
    pub(super) fn contribute(&mut self, i: usize, task: &Task, now: u64) {
        let p = &mut self.members[i];
        let Some(mut c) = p.projects.current else {
            return;
        };
        if c.end <= now || task.began < c.started || c.next() != task.order.act {
            return;
        }
        if let Some(location) = task.place.and_then(|v| self.district.travel(v)) {
            c.centre = Some(location.at);
        }
        c.completed += 1;
        let title = c.kind.name();
        if c.completed < 3 {
            p.projects.current = Some(c);
            self.note(
                now,
                format!(
                    "{title} · {} of 3 done · Next up, {}",
                    c.completed,
                    c.next().name()
                ),
            );
            return;
        }
        p.projects.current = None;
        p.projects.finished = p.projects.finished.saturating_add(1);
        p.projects.next = (now / DAY + 1) * DAY;
        p.projects.last = Some(c.kind);
        p.points = p.points.saturating_add(35);
        let text = format!("{} completed {title} · +35 points", p.bio.first);
        p.record(
            now,
            text.clone(),
            14,
            Cause::Community,
            task.order.with(),
            task.place.map_or(Venue::Address(self.address), Venue::Town),
        );
        let effect = Contribution {
            kind: c.kind,
            centre: c.centre.unwrap_or(self.address.at),
            end: now + TERM,
        };
        // Renew an event already operating at this venue rather than
        // paying for a second copy of its influence every city tick.
        self.projects
            .retain(|v| v.centre != effect.centre || v.kind.impact() != effect.kind.impact());
        self.projects.push(effect);
        if self.projects.len() > 32 {
            self.projects.remove(0);
        }
        self.money(now, c.kind.grant(), text);
        let benefit = c.kind.impact();
        self.note(
            now,
            format!(
                "{title} · Up to +{}% {} within 275 m for 45 days",
                benefit.strength(),
                benefit.title()
            ),
        );
    }
}
