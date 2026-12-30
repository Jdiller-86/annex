use super::*;
use crate::{
    camera::Camera,
    overlay::Layer,
    simulation::{MONTH, STEP},
    tools::Tool,
};
use clock::DAY;
use house::{House, Why};
use people::{Kin, Person, Profile, Trade};

impl World {
    pub fn index(&self, id: Id) -> Option<usize> {
        self.families.iter().position(|f| f.id == id)
    }
    pub fn live(&self) -> Option<&Household> {
        self.index(self.active.as_ref()?.family)
            .map(|i| &self.families[i])
    }
    pub fn live_mut(&mut self) -> Option<&mut Household> {
        self.index(self.active.as_ref()?.family)
            .map(|i| &mut self.families[i])
    }
    pub fn floor(&self) -> u8 {
        self.active.as_ref().map_or(0, |s| s.floor)
    }
    pub fn at(&self, address: Address) -> Option<usize> {
        self.families.iter().position(|f| f.address == address)
    }
    pub fn asking(&self) -> Option<usize> {
        let key = self.active.as_ref()?.family;
        self.families
            .iter()
            .position(|f| f.id == key && f.alert && f.decision.is_some())
    }
}

impl Life {
    pub fn playing(&self) -> bool {
        self.world.as_ref().is_some_and(|w| w.active.is_some())
    }
    pub(crate) fn defer_award(&mut self, first: u8) -> bool {
        if let Some(w) = self.world.as_mut().filter(|w| w.active.is_some()) {
            w.city_award.get_or_insert(first);
            true
        } else {
            false
        }
    }
    pub(crate) fn city_pace(&self) -> Option<bool> {
        self.world.as_ref().map(|w| w.city_pace)
    }
    pub(crate) fn toggle_pace(&mut self) {
        if let Some(w) = self.world.as_mut().filter(|w| w.active.is_none()) {
            w.city_pace = !w.city_pace;
            w.clock.planning = w.city_pace;
            self.touch();
        }
    }
    pub fn family(&self) -> Option<&Household> {
        self.world.as_ref()?.live()
    }
    pub fn floor(&self) -> u8 {
        self.world.as_ref().map_or(0, World::floor)
    }
    pub fn remodel(&mut self) {
        self.envelope = self.envelope.wrapping_add(1);
    }
    pub fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}

impl Game {
    pub(crate) fn sync_neighborhoods(&mut self) {
        let Some(w) = &mut self.life.world else {
            return;
        };
        if self.life.network_revision == Some(self.simulation.revision) {
            return;
        }
        w.retire(&self.city);
        for f in &mut w.families {
            f.district = District::read(&self.city, &self.simulation, f.address);
            if let Some(i) = f.address.find(&self.city) {
                let lot = &self.city.lots[i];
                f.extra = lot
                    .capacity()
                    .saturating_sub(lot.residents)
                    .min((family::LIMIT - f.members.len()) as u32) as u8;
            }
        }
        self.life.network_revision = Some(self.simulation.revision);
    }
    pub(super) fn household_change(&mut self) {
        if let Some(w) = &mut self.life.world {
            w.meetings(w.clock.now);
            w.refresh_guests();
            w.reserve(&mut self.city);
            for lot in &mut self.city.lots {
                lot.occupied = lot.occupied.max(lot.residents);
            }
            self.simulation.refresh(&self.city);
            self.traffic.refresh(&self.city, &self.simulation);
            self.tools.history.clear();
            self.sync_neighborhoods();
            self.life.touch();
        }
    }

    pub(crate) fn enter_home(&mut self, id: usize, unit: u32) -> Why {
        let lot = self.city.lots.get(id).ok_or("Select a residential lot")?;
        let address = Address::of(lot, unit);
        if let Some(w) = &self.life.world
            && let Some(i) = w.at(address)
        {
            return self.visit_family(w.families[i].id);
        }
        let draft = self.new_roster(id, unit, false)?;
        self.move_into_home(draft)
    }

    /// Creating a household is a draft. No live addresses, ids, residents or
    /// previous city saves change until the player confirms the move.
    pub(super) fn new_roster(
        &self,
        id: usize,
        unit: u32,
        custom: bool,
    ) -> Result<Roster, &'static str> {
        let lot = self.city.lots.get(id).ok_or("Select a residential lot")?;
        let address = Address::of(lot, unit);
        let count = address.residents(lot);
        if Address::units(lot) <= unit || count == 0 {
            return Err("Choose an occupied, completed home");
        }
        let (mut next, now) = if let Some(w) = &self.life.world {
            if w.at(address).is_some() {
                return Err("A played household already lives here");
            }
            if w.families.len() >= 512 {
                return Err("This city already has 512 detailed households");
            }
            (w.next, w.clock.now)
        } else {
            let w = World::new(self.calendar(), self.hour);
            (w.next, w.clock.now)
        };
        let house = self.residence(id, address, count)?;
        let district = District::read(&self.city, &self.simulation, address);
        let key = family::allocate(&mut next);
        let mut draft = Household::settle(key, lot, address, house, district, now, &mut next);
        if custom {
            draft.members.truncate(1);
            let first = draft.members[0].id;
            draft.members[0]
                .bonds
                .retain(|b| draft.contacts.iter().any(|c| c.person.id == b.other));
            for c in &mut draft.contacts {
                c.person.bonds.retain(|b| b.other == first);
            }
        }
        let cap = lot
            .capacity()
            .saturating_sub(lot.residents)
            .min(family::LIMIT as u32);
        draft.extra = cap.saturating_sub(draft.members.len() as u32) as u8;
        Ok(Roster {
            draft,
            next,
            now,
            creating: custom,
        })
    }
    pub(super) fn move_into_home(&mut self, mut roster: Roster) -> Why {
        roster.verify()?;
        let f = &mut roster.draft;
        let address = f.address;
        let key = f.id;
        let i = address.find(&self.city).ok_or("This address changed")?;
        let lot = &self.city.lots[i];
        let n = f.members.len() as u32;
        if n + lot.residents > lot.capacity() || address.unit >= Address::units(lot) {
            return Err("This household needs a larger address");
        }
        // A person added as an adult may have changed life stage in the editor.
        for m in &mut f.members {
            let trade = match m.bio.stage() {
                people::Stage::Toddler => Trade::None,
                people::Stage::Child | people::Stage::Teen => Trade::Student,
                people::Stage::Elder => Trade::Retired,
                _ if matches!(m.work.trade, Trade::Student | Trade::Retired) => Trade::Freelance,
                _ => m.work.trade,
            };
            if trade != m.work.trade {
                m.work = people::Career::new(trade);
            }
            if trade
                .shift()
                .is_some_and(|s| roster.now % DAY >= u64::from(s.start))
            {
                m.work.last_shift = Some(roster.now / DAY);
            }
        }
        f.choose_beds();
        f.cash = 5400 + 3450 * lot.wealth as i64 + 1350 * i64::from(n);
        f.pantry.fresh = 12 + n as u16 * 3;
        f.pantry.meals = n as u16;
        let current = address.residents(lot) as u32;
        let count = lot
            .occupied
            .saturating_sub(current)
            .saturating_add(n)
            .min(lot.capacity());
        let cal = self.calendar();
        if self.life.world.as_ref().map_or_else(
            || key != 1 || World::new(cal, self.hour).clock.now != roster.now,
            |w| {
                w.next != key
                    || w.clock.now != roster.now
                    || w.at(address).is_some()
                    || w.families.len() >= 512
            },
        ) {
            return Err("The household register changed. Choose the home again.");
        }
        let w = self
            .life
            .world
            .get_or_insert_with(|| World::new(cal, self.hour));
        w.next = roster.next;
        self.city.lots[i].occupied = count;
        w.properties.retain(|s| s.address != address);
        w.families.push(roster.draft);
        self.household_change();
        self.visit_family(key)
    }

    pub(crate) fn visit_family(&mut self, key: Id) -> Why {
        let w = self.life.world.as_mut().ok_or("No household selected")?;
        let n = w.index(key).ok_or("Choose a household")?;
        let city_view = w.active.as_ref().map_or(self.camera, |s| s.city_view);
        if let Some(old) = w.active.as_ref().and_then(|s| w.index(s.family)) {
            w.families[old].last_played = w.clock.now;
        }
        w.families[n].refresh_wishes(w.clock.now);
        let f = &w.families[n];
        let floor = f.active().at.level;
        let camera = f.house.overview(floor);
        w.active = Some(Session {
            family: key,
            floor,
            city_view,
            view: None,
        });
        w.last = key;
        w.refresh_guests();
        w.clock.planning = false;
        self.life.interrupted = None;
        self.tools.message_until = 0.;
        self.life.fast = false;
        self.life.view = Default::default();
        self.life.build = None;
        self.keys.clear();
        self.tools.choose(Tool::Inspect);
        self.tools.selected = None;
        self.tools.pane = crate::tools::Pane::None;
        self.problems.open = None;
        self.overlay = Layer::None;
        self.set_speed(0);
        self.reset_resume_speed();
        self.jump_to_view(camera);
        self.life.stage_entry();
        self.life.touch();
        self.sync_neighborhoods();
        Ok(())
    }
    pub(crate) fn leave_home(&mut self) {
        let Some(w) = &mut self.life.world else {
            return;
        };
        if let Some(s) = w.active.take() {
            self.life.arriving = false;
            if let Some(i) = w.index(s.family) {
                w.families[i].last_played = w.clock.now;
            }
            w.clock.planning = w.city_pace;
            if let Some(rank) = w.city_award.take() {
                self.slots.award = Some(rank);
                self.sound.play(crate::sound::Cue::Milestone);
            }
            self.life.interrupted = None;
            self.tools.message_until = 0.;
            self.life.fast = false;
            self.life.view = Default::default();
            self.life.build = None;
            self.life.touch();
            self.keys.clear();
            self.set_speed(0);
            self.reset_resume_speed();
            self.jump_to_view(s.city_view);
        }
    }

    pub(crate) fn advance_life(&mut self, mut seconds: f64) {
        if self.life.arriving || self.life.confirming() {
            return;
        }
        self.sync_neighborhoods();
        if self.life.fast && self.life.playing() {
            seconds *= 15.;
        }
        while seconds > 1e-10 {
            let w = self.life.world.as_mut().unwrap();
            let old = w.clock.now;
            // Only the controlled household can interrupt the player.
            let active = w.active.as_ref().map(|s| s.family);
            let to_hour = (60 - old % 60) as f64 - w.clock.fraction;
            let limit = if w.clock.planning {
                let seconds_left =
                    STEP * (MONTH - self.city.tick % MONTH) as f64 - self.accumulator;
                let end = w.clock.month_start
                    + u64::from(w.clock.calendar(self.city.tick).days_in_month()) * DAY;
                let left = (end - old) as f64 - w.clock.fraction;
                to_hour * seconds_left / left / crate::game::CLOCK
            } else {
                to_hour
            };
            let span = seconds.min(limit.max(1e-9));
            let mut sub = span;
            let (_, due) = w
                .clock
                .slice(self.city.tick, &mut self.accumulator, &mut sub);
            seconds = (seconds - (span - sub)).max(0.);
            self.hour = w.clock.hour();
            let mut changed = false;
            let mut local_changed = false;
            let mut pause = false;
            for now in old + 1..=w.clock.now {
                for index in 0..w.families.len() {
                    w.exchange_guests(index);
                    let f = &mut w.families[index];
                    // A sibling household may have taken the final vacancy
                    // in this apartment building earlier in the same minute.
                    if changed && let Some(i) = f.address.find(&self.city) {
                        let lot = &self.city.lots[i];
                        f.extra = lot
                            .capacity()
                            .saturating_sub(lot.residents)
                            .min((family::LIMIT - f.members.len()) as u32)
                            as u8;
                    }
                    let count = f.members.len();
                    let local = (f.projects.len(), f.projects.last().map(|v| v.end));
                    let story = f.decision.is_some();
                    f.minute(now, &mut w.next);
                    local_changed |= local != (f.projects.len(), f.projects.last().map(|v| v.end));
                    if f.members.len() != count {
                        if let Some(i) = f.address.find(&self.city) {
                            let lot = &mut self.city.lots[i];
                            let diff = f.members.len() as i32 - count as i32;
                            lot.residents = lot.residents.saturating_add_signed(diff);
                            lot.occupied =
                                lot.occupied.saturating_add_signed(diff).min(lot.capacity());
                        }
                        changed = true;
                    }
                    pause |= active == Some(f.id) && f.alert && !story && f.decision.is_some();
                    if now == w.clock.month_start {
                        f.monthly(now);
                    }
                    w.exchange_guests(index);
                }
                w.meetings(now);
            }
            if w.clock.now > old {
                w.refresh_guests();
            }
            if changed {
                self.household_change();
            } else if local_changed && !due {
                w.reserve(&mut self.city);
                self.simulation.refresh(&self.city);
                self.sync_neighborhoods();
                self.life.touch();
            }
            if due {
                // Catch changes such as a refrigerator wearing out or a
                // lamp being switched off at the next municipal reading.
                self.life.world.as_ref().unwrap().reserve(&mut self.city);
                self.city_step();
                self.sync_neighborhoods();
            }
            if pause {
                self.clean = false;
                self.life.interrupted = Some((self.speed, self.life.fast));
                self.set_speed(0);
                self.life.fast = false;
                break;
            }
        }
    }
}

impl House {
    pub fn overview(&self, level: u8) -> Camera {
        let (min, max) = self.extent(level);
        let center = (min + max) * 0.5;
        let distance = ((max.y - min.y).max((max.x - min.x) * 0.8) * 1.25 + 4.).clamp(11., 45.);
        Camera {
            focus: self.frame.locate(center),
            // The corner view shows two papered walls and the tops of the
            // cut ones. It is shallower than a plan and never foreshortened.
            yaw: std::f32::consts::PI - self.frame.yaw - std::f32::consts::FRAC_PI_4,
            pitch: 0.62,
            distance,
        }
    }
}

impl Household {
    pub fn validate(
        &self,
        now: u64,
        next: Id,
        used: &mut std::collections::HashSet<Id>,
    ) -> Result<(), String> {
        if self.cash.unsigned_abs() > 1_000_000_000_000
            || self.due < 0
            || self.due > 1_000_000_000_000
            || !(0..=1200).contains(&self.loan)
            || self.pantry.meals > 100
            || self.pantry.fresh > 150
            || self.pantry.mess > 100
            || self.next_rent > now + 8 * DAY
            || self.contacts.len() > 32
            || self.projects.len() > 32
            || self.projects.iter().any(|v| !v.valid(now))
            || self.remembered.len() > 2048
            || self.journal.len() > 70
            || self.ledger.len() > 100
            || self.index(self.selected).is_none()
            || self.created > now
            || self.last_played > now
            || self.bookmark.is_some_and(|b| !b.valid(self))
            || self.lifespan > 365
            || self.promises.len() > 8
            || self.plans.len() > 8
            || self.promises.iter().any(|d| d.payday > now + 8 * DAY)
            || self.plans.iter().enumerate().any(|(i, p)| {
                p.option > 2
                    || p.start > now + 8 * DAY
                    || p.prepaid != p.c.cost(p.option as usize)
                    || p.finish
                        .is_some_and(|end| i != 0 || end < now || end > now + DAY)
                    || p.c.lead >= next
                    || p.c.other >= next
            })
            || self.decision.is_some_and(|c| {
                c.due > now + DAY || self.index(c.lead).is_none() || self.person(c.other).is_none()
            })
            || self.remembered.iter().any(|k| {
                k.memories.len() > 48
                    || k.memories.iter().any(|m| !m.valid(now))
                    || k.day > now
                    || k.bio.valid().is_err()
            })
        {
            return Err("Invalid household or budget".into());
        }
        self.house.check()?;
        let nav = Routes::new(&self.house);
        nav.inspect(&self.house)?;
        nav.essentials(&self.house)?;
        for p in self
            .members
            .iter()
            .chain(self.contacts.iter().map(|v| &v.person))
        {
            if !p.valid(now)
                || p.id == 0
                || p.id >= next
                || !used.insert(p.id)
                || !nav.reached(p.at)
            {
                return Err(format!("Invalid resident or position: {}", p.bio.first));
            }
            if let Some(t) = &p.task
                && (t.scheduled
                    && !self.plans.first().is_some_and(|e| {
                        e.finish.is_some() && e.participants().any(|id| id == p.id)
                    })
                    || t.path.len() > 18_000
                    || t.path.iter().any(|&p| !nav.reached(p))
                    || t.minutes == 0
                    || t.minutes > 1800
                    || t.elapsed >= t.minutes
                    || t.travel > 120
                    || t.travel * 2 > t.minutes
                    || t.began > now
                    || t.benefit > 6
                    || t.slot > 4
                    || t.seat.is_some_and(|s| {
                        let Some(target) = t.order.on().and_then(|id| self.house.item(id)) else {
                            return true;
                        };
                        self.house.item(s.id).is_none_or(|chair| {
                            !family::fits_seat(*target, *chair, t.order.act, &nav)
                                || s.slot >= action::slots(*chair)
                        })
                    })
                    || t.stair_step >= super::house::CLIMB_MINUTES
                    || t.reason.len() > 128)
            {
                return Err("Invalid task or route".into());
            }
        }
        if self
            .house
            .items
            .iter()
            .filter_map(|i| i.owner)
            .any(|id| self.index(id).is_none())
        {
            return Err("An object has no known owner".into());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct Roster {
    pub creating: bool,
    pub draft: Household,
    pub next: Id,
    pub now: u64,
}

impl Roster {
    pub fn open(w: &World) -> Option<Self> {
        Some(Self {
            draft: w.live()?.clone(),
            creating: false,
            next: w.next,
            now: w.clock.now,
        })
    }
    pub fn add(&mut self, profile: Profile) -> Why {
        profile.valid()?;
        let f = &mut self.draft;
        if f.extra == 0 || f.members.len() >= family::LIMIT {
            return Err("This address has no room for another person");
        }
        let id = family::allocate(&mut self.next);
        let mut new = Person::new(id, profile, f.arrival(self.now), Trade::Freelance, self.now);
        for p in &mut f.members {
            p.bonds.push(people::Bond::new(id, Kin::Housemate));
            new.bonds.push(people::Bond::new(p.id, Kin::Housemate));
        }
        for c in &mut f.contacts {
            c.person.bonds.push(people::Bond::new(id, Kin::Stranger));
            new.bonds
                .push(people::Bond::new(c.person.id, Kin::Stranger));
        }
        f.members.push(new);
        f.selected = id;
        f.extra -= 1;
        Ok(())
    }
    /// Start a child with an editable family resemblance, already linked
    /// to the selected adult. Adding an unrelated resident remains separate.
    pub fn add_child(&mut self, dice: &mut people::Dice) -> Why {
        let f = &self.draft;
        let guardian = f.active();
        if !guardian.bio.stage().adult() {
            return Err("Select an adult to add their child");
        }
        let parents = f
            .members
            .iter()
            .filter(|p| family::child_relation(p, guardian.id) == Kin::Parent)
            .collect::<Vec<_>>();
        let youngest = parents.iter().map(|p| p.bio.age).min().unwrap();
        if youngest < 18 {
            return Err("Check both parents’ ages before adding a child");
        }
        let age = (youngest - 16).min(9);
        if f.members
            .iter()
            .any(|p| family::child_relation(p, guardian.id) == Kin::Grand && p.bio.age < age + 32)
        {
            return Err("Check ages in the family tree");
        }
        let mut profile = Profile::new(dice, age);
        profile.last = guardian.bio.last.clone();
        family::avoid_clash(&mut profile, &f.members);
        let a = &guardian.bio.look;
        let b = &parents
            .iter()
            .find(|p| p.id != guardian.id)
            .unwrap_or(&guardian)
            .bio
            .look;
        let child = &mut profile.look;
        child.skin = dice.pick(&[a.skin, b.skin]);
        child.eye = dice.pick(&[a.eye, b.eye]);
        child.freckles = dice.pick(&[a.freckles, b.freckles, child.freckles]);
        let mut blend = |l: u8, r: u8, own: u8| {
            let (l, r) = if dice.roll(2) == 1 { (l, r) } else { (r, l) };
            ((3 * u16::from(l) + 2 * u16::from(r) + u16::from(own)) / 6) as u8
        };
        child.nose = blend(a.nose, b.nose, child.nose);
        child.jaw = blend(a.jaw, b.jaw, child.jaw);
        child.cheeks = blend(a.cheeks, b.cheeks, child.cheeks);
        child.lips = blend(a.lips, b.lips, child.lips);
        child.eye_gap = blend(a.eye_gap, b.eye_gap, child.eye_gap);
        let ties = f
            .members
            .iter()
            .map(|p| (p.id, family::child_relation(p, guardian.id)))
            .collect::<Vec<_>>();
        self.add(profile)?;
        let f = &mut self.draft;
        for (id, k) in ties {
            f.edit_relationship(f.selected, id, k)?;
        }
        Ok(())
    }
    pub fn remove_draft_member(&mut self) -> Why {
        let f = &mut self.draft;
        if f.members.len() == 1 {
            return Err("Keep at least one person");
        }
        let id = f.selected;
        f.members.retain(|p| p.id != id);
        for m in f
            .members
            .iter_mut()
            .chain(f.contacts.iter_mut().map(|c| &mut c.person))
        {
            m.bonds.retain(|b| b.other != id);
        }
        f.extra += 1;
        f.selected = f.members[0].id;
        Ok(())
    }
    pub fn separate(&mut self) -> Why {
        let f = &mut self.draft;
        if f.members.len() <= 1 {
            return Err("Keep a resident at this address");
        }
        if f.contacts.len() >= 32 {
            return Err("The address book is full");
        }
        let k = f.selected_index();
        if !f
            .members
            .iter()
            .enumerate()
            .any(|(i, p)| i != k && p.bio.stage().adult())
        {
            return Err("Keep an adult at home");
        }
        if f.decision.is_some_and(|c| c.lead == f.members[k].id) {
            return Err("Answer the household decision before moving out");
        }
        if f.members[k]
            .task
            .as_ref()
            .is_some_and(|t| t.scheduled || t.meeting.is_some())
        {
            return Err("Finish or cancel the outing before moving out");
        }
        let mut p = f.members.remove(k);
        p.queue.clear();
        p.task = None;
        p.at = f.house.front();
        for item in &mut f.house.items {
            if item.owner == Some(p.id) {
                item.owner = None;
            }
        }
        f.contacts.push(family::Visitor {
            person: p,
            until: 0,
        });
        f.selected = f.members[0].id;
        f.extra += 1;
        Ok(())
    }
    pub fn verify(&self) -> Why {
        let f = &self.draft;
        if !f.members.iter().any(|p| p.bio.stage().adult()) {
            return Err("A household needs an adult");
        }
        for p in &f.members {
            p.bio.valid()?;
            let partner = p.bonds.iter().filter(|b| b.relation.couple()).count();
            if partner > 1 {
                return Err("Check partners in the relationships tab");
            }
            for b in &p.bonds {
                if let Some(other) = f.person(b.other) {
                    let diff = other.bio.age as i16 - p.bio.age as i16;
                    if b.relation.couple() && (!p.bio.stage().adult() || !other.bio.stage().adult())
                    {
                        return Err("A couple must be two adults");
                    }
                    if matches!(b.relation, Kin::Parent) && diff < 16
                        || matches!(b.relation, Kin::Grand) && diff < 32
                    {
                        return Err("Check ages in the family tree");
                    }
                }
            }
        }
        Ok(())
    }
}

impl Game {
    pub(super) fn commit_people(&mut self, mut r: Roster) -> Why {
        r.verify()?;
        let w = self.life.world.as_mut().ok_or("Enter a home first")?;
        let now = w.clock.now;
        let f = w.live_mut().ok_or("Enter a home first")?;
        if now != r.now || f.id != r.draft.id {
            return Err("This family changed while editing");
        }
        for p in &mut r.draft.members {
            if f.person(p.id).is_none_or(|old| {
                old.bio.stage() != p.bio.stage()
                    || old.bio.dream != p.bio.dream
                    || !old.bio.personality().eq(p.bio.personality())
            }) {
                let mut list = std::mem::take(&mut p.wishes.list);
                list.retain(|w| w.kept && w.act.allowed_for(p));
                p.wishes.list = list;
                p.wishes.next = now;
            }
            if f.person(p.id).map_or_else(
                || !p.bio.stage().adult() || p.bio.stage() == people::Stage::Elder,
                |old| old.bio.stage() != p.bio.stage(),
            ) {
                p.work = people::Career::new(match p.bio.stage() {
                    people::Stage::Child | people::Stage::Teen => Trade::Student,
                    people::Stage::Elder => Trade::Retired,
                    _ => Trade::None,
                });
                p.queue.clear();
                p.task = None;
            }
        }
        let newcomers = r.draft.members.iter().any(|p| f.index(p.id).is_none());
        let old_count = f.members.len();
        let new_count = r.draft.members.len();
        let idx = f.address.find(&self.city).ok_or("Address has changed")?;
        let lot = &mut self.city.lots[idx];
        if new_count > old_count {
            let diff = (new_count - old_count) as u32;
            if lot.residents + diff > lot.capacity() {
                return Err("This household needs a larger address");
            }
            lot.occupied = (lot.occupied + diff).min(lot.capacity());
        } else {
            lot.occupied -= (old_count - new_count) as u32;
        }
        *f = r.draft;
        f.refresh_wishes(now);
        f.note(now, "Household updated");
        w.next = r.next;
        self.household_change();
        if newcomers {
            self.life.stage_entry();
        }
        Ok(())
    }

    pub(super) fn renovate(&mut self, tx: &house::Transaction) -> Why {
        let routes = tx.ready()?;
        let w = self.life.world.as_mut().ok_or("Enter a home first")?;
        let now = w.clock.now;
        let f = w.live_mut().ok_or("Enter a home first")?;
        if tx.cost > f.cash.max(0) || tx.plan.frame != f.house.frame {
            return Err("Check the address and available funds");
        }
        f.money(now, -tx.cost, "Home improvements");
        for p in f
            .members
            .iter_mut()
            .chain(f.contacts.iter_mut().map(|c| &mut c.person))
        {
            p.at = routes.closest(p.at).unwrap_or(tx.plan.front());
            let still_here = |o: action::Order| {
                o.on()
                    .is_none_or(|id| tx.plan.item(id).is_some_and(|i| i.at.is_some()))
            };
            p.queue.retain(|o| still_here(*o));
            if let Some(t) = &p.task {
                let moved = t
                    .order
                    .on()
                    .into_iter()
                    .chain(t.seat.map(|s| s.id))
                    .any(|id| {
                        tx.plan.item(id).map(|i| (i.at, i.turn))
                            != f.house.item(id).map(|i| (i.at, i.turn))
                    });
                if !still_here(t.order) || moved || t.walking() {
                    if still_here(t.order)
                        && !t.started
                        && !t.scheduled
                        && !t.order.automatic
                        && p.queue.len() < 8
                    {
                        p.queue.push_front(t.order);
                    }
                    p.task = None;
                }
            }
        }
        f.house = tx.plan.clone();
        f.bookmark = None;
        f.nav = routes;
        let top = f.house.levels.len() as u8 - 1;
        if let Some(s) = w.active.as_mut() {
            s.floor = s.floor.min(top);
        }
        self.life.remodel();
        self.household_change();
        Ok(())
    }

    pub(super) fn move_family(&mut self, to: Address) -> Why {
        let w = self.life.world.as_ref().ok_or("Choose a family")?;
        if w.at(to).is_some() {
            return Err("A household already lives there");
        }
        let now = w.clock.now;
        let f = w.live().ok_or("Choose a family")?;
        let source = f.address.find(&self.city).ok_or("Address unavailable")?;
        let target = to.find(&self.city).ok_or("Choose an occupied address")?;
        let lot = &self.city.lots[target];
        let count = f.members.len() as u32;
        if Address::units(lot) <= to.unit
            || lot.capacity() - lot.residents < count && target != source
        {
            return Err("Choose a larger home");
        }
        let mut home = self.residence(target, to, count as usize)?;
        let w = self.life.world.as_mut().unwrap();
        let f = w.live_mut().unwrap();
        if home
            .next
            .checked_add(f.house.next)
            .is_none_or(|n| n >= 100_000_000)
            || home.items.len() + f.house.items.len() > house::MAX_ITEMS
        {
            return Err("Sell some stored objects before moving");
        }
        // Keep the local identity of every possession. Charge a refundable
        // second-hand price for the fittings supplied with the new home.
        let cost = home.moving_cost();
        if f.cash < cost {
            return Err("Not enough funds for movers and the furnished home");
        }
        for i in &mut home.items {
            i.id += f.house.next;
        }
        home.next += f.house.next;
        for mut i in f.house.items.iter().copied() {
            i.at = None;
            home.items.push(i);
        }
        let label = to.label(lot);
        if source != target {
            let transfer = count.min(lot.capacity().saturating_sub(lot.occupied));
            self.city.lots[source].occupied -= transfer;
            self.city.lots[target].occupied += transfer;
        }
        let nav = Routes::new(&home);
        let mut occupied = Vec::new();
        for p in &mut f.members {
            p.at = nav.arrival(home.front(), &occupied);
            occupied.push(p.at);
            p.task = None;
            p.queue.clear();
            p.record(
                now,
                format!("Moved to {label}"),
                14,
                people::Cause::NewHome,
                None,
                people::Venue::Address(to),
            );
        }
        for c in &mut f.contacts {
            c.person.at = home.front();
            c.until = 0;
        }
        f.money(now, -cost, "Moving and furnishings");
        let old = f.address;
        let original = std::mem::replace(&mut f.house, home);
        f.address = to;
        f.bookmark = None;
        f.nav = nav;
        f.note(now, "All previous furnishings are in storage");
        let key = f.id;
        w.properties.retain(|s| s.address != to);
        w.release(old, self.city.lots[source].stage, original);
        w.end_visits(key);
        self.life.remodel();
        self.household_change();
        self.visit_family(key)
    }
}
