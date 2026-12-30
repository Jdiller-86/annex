use super::*;

impl Household {
    pub fn opening(&self, p: &Person, act: Act) -> Result<(Option<Place>, u16), &'static str> {
        if let Some(place) = act.place(p) {
            let d = self.district.travel(place).ok_or(match place {
                Place::Clinic => "There is no working clinic on this road network",
                Place::Shop => "Connect an occupied shop by road",
                Place::School | Place::High => "Build or connect a school",
                Place::Library => "Connect a library or college",
                Place::Neighbour => "Connect another home on this street network",
                Place::Park | Place::Garden => "Open a park or a public garden nearby",
                Place::Stadium => "Build a sports field or connect a park",
                Place::Museum => "This city needs an open museum",
                Place::Bus => "Connect a bus or metro stop",
                Place::College => "Connect a college",
                _ => "No reachable workplace in this sector",
            })?;
            return Ok((Some(d.kind), d.travel));
        }
        Ok((None, 0))
    }

    pub(super) fn free_slot(&self, idx: usize, item: Item) -> Option<u8> {
        (0..action::slots(item)).find(|&slot| {
            !self.members.iter().enumerate().any(|(j, other)| {
                j != idx
                    && other
                        .task
                        .as_ref()
                        .is_some_and(|task| task.occupies(item.id) == Some(slot))
            })
        })
    }
    pub fn in_use(&self, id: u32) -> Option<&str> {
        self.members
            .iter()
            .find(|p| p.task.as_ref().is_some_and(|t| t.occupies(id).is_some()))
            .map(|p| p.bio.first.as_str())
    }
    pub fn social(&self, idx: usize, id: Id, act: Act, now: u64) -> Why {
        use Act::*;
        let p = &self.members[idx];
        let other = self.person(id).ok_or("This person has moved away")?;
        if p.id == id {
            return Err("Choose somebody else");
        }
        let member = self.index(id).is_some();
        let home = self.at_home(id, now);
        if act == Invite {
            if home || member {
                return Err("They're already here or live with you");
            }
            if self.district.at(Place::Neighbour).is_none() {
                return Err("Reconnect this household to another neighbourhood");
            }
        } else if !matches!(act, Call | Favor) {
            if !home {
                return Err("They're away from home");
            }
            if self.partner(id).is_some_and(|host| host.id != p.id)
                || other.task.as_ref().is_some_and(|t| {
                    !t.order.automatic
                        || t.away()
                        || t.order.together().is_some()
                        || !matches!(
                            t.order.act,
                            Read | Watch | Admire | Music | Stretch | Think | Rest | Dance | Game
                        )
                })
            {
                return Err("They're busy. Give them a little time");
            }
        }
        if act == Join && self.guests.iter().any(|v| v.person.id == id) {
            return Err("Use Other homes to arrange a move between households");
        }
        if matches!(act, Join | Goodbye) && member {
            return Err("Already part of this household");
        }
        if act == Teach && !other.bio.stage().student() {
            return Err("Help a child or teen with schoolwork");
        }
        if act == Care && other.bio.stage().adult() && !other.sick && other.need(Need::Health) > 65.
        {
            return Err("Offer care to a child or someone who is unwell");
        }
        let bond = p.bond(id).ok_or("Introduce yourselves first")?;
        let reverse = other.bond(p.id).ok_or("Introduce yourselves first")?;
        if matches!(act, Flirt | Date | Propose | Marry | Split) {
            if !p.bio.stage().adult()
                || !other.bio.stage().adult()
                || bond.relation.family()
                || reverse.relation.family()
            {
                return Err("Only unrelated adults can date");
            }
            if act != Split
                && (p.bonds.iter().any(|r| r.other != id && r.relation.couple())
                    || other
                        .bonds
                        .iter()
                        .any(|r| r.other != p.id && r.relation.couple()))
            {
                return Err("One of you is already in a relationship");
            }
            match act {
                Flirt if reverse.warmth < 25 => return Err("Build a friendship first"),
                Date if reverse.romance < 12 || reverse.trust < 20 => {
                    return Err("Get to know each other and flirt first");
                }
                Propose if bond.relation.couple() || reverse.romance < 48 || reverse.trust < 45 => {
                    return Err("Spend more time dating before becoming partners");
                }
                Marry if bond.relation != Kin::Partner || reverse.romance < 70 => {
                    return Err("Become close partners first");
                }
                Split if !bond.relation.couple() => return Err("You aren't a couple"),
                _ => {}
            }
        }
        if act == Hug && reverse.warmth < 25 {
            return Err("Build a little more trust first");
        }
        if act == Favor
            && (reverse.trust < 36
                || reverse.favors > 0
                || p.work.trade.shift().is_none()
                || p.work.last_shift == Some(now / DAY))
        {
            return Err("Needs a shift today and a trusted friend with no outstanding favour");
        }
        if act == Join && reverse.trust < 55 {
            return Err("Build trust to 55 before moving in");
        }
        if act == Invite && reverse.warmth <= 0 {
            return Err("Make peace by phone first");
        }
        Ok(())
    }
    fn equipment(&self, idx: usize, item: Item, act: Act) -> Why {
        use Act::*;
        if item.at.is_none() {
            return Err("Put this item back in the house first");
        }
        if self.nav.near(item.id).is_empty() && act != Toggle {
            if matches!(item.form(), Form::Easel | Form::Drawing) {
                return Err("Leave space to stand in front of the canvas");
            }
            return Err(item
                .work_space()
                .unwrap_or("Blocked. Leave a free working space beside the object"));
        }
        self.privacy(idx, item, act)?;
        if !action::uses(item.form()).contains(&act)
            && !matches!(act, Clean | Fix | Upgrade | Toggle)
        {
            return Err("This item cannot do that");
        }
        if act == Fix && item.condition > 75 {
            return Err("This is in good repair");
        }
        if act == Upgrade && item.improved {
            return Err("Already upgraded");
        }
        if act == Clean && item.dirt == 0 {
            return Err("Already clean");
        }
        if act.needs_operator() {
            if item.condition == 0 {
                return Err("Repair the item first");
            }
            if item.form().powered() && (!item.on || !self.district.power()) {
                return Err(if !item.on {
                    "Switch this appliance on first"
                } else {
                    "Power is out. Check the city's electricity supply"
                });
            }
            if item.form().plumbed() && !self.district.water() {
                return Err("The water supply is too low");
            }
        }
        if act == Plant && item.growth > 0 {
            return Err("There are already plants growing here");
        }
        if act == Harvest && item.growth < 100 {
            return Err("Care for this crop until it reaches 100%");
        }
        if !self.may_share(idx, item) {
            return Err("Only partners share a double bed. Try a single or bunk");
        }
        if self.free_slot(idx, item).is_none() {
            return Err("Someone is using this. Choose another object");
        }
        if matches!(act, Fix | Clean | Upgrade | Toggle)
            && self.members.iter().enumerate().any(|(j, p)| {
                j != idx
                    && p.task
                        .as_ref()
                        .is_some_and(|t| t.occupies(item.id).is_some())
            })
        {
            return Err("Wait until everyone has finished using this item");
        }
        Ok(())
    }
    pub fn available(&self, idx: usize, o: Order, now: u64) -> Why {
        use Act::*;
        let p = &self.members[idx];
        let act = o.act;
        if o.keep
            && (self.house.items.len() >= crate::life::house::MAX_ITEMS
                || self.house.next >= 99_999_999)
        {
            return Err("Storage is full. Sell a piece or choose a project to sell");
        }
        if !o.coherent() {
            return Err("Choose someone to talk with");
        }
        if o.topic.is_some()
            && (p.bio.age < 6
                || o.with()
                    .and_then(|id| self.person(id))
                    .is_none_or(|q| q.bio.age < 6))
        {
            return Err("Try a simple chat with a younger child");
        }
        if !act.allowed_for(p) {
            return Err("This activity isn't available at this life stage");
        }
        if act.after_hours(now) {
            return Err("Closed at this hour. Check the schedule");
        }
        if act.price(p) > self.cash.max(0) {
            return Err("Not enough household funds");
        }
        if act.ingredients() > self.pantry.fresh {
            return Err("Buy groceries, order delivery or use leftovers");
        }
        if act.needs_meal() > self.pantry.meals {
            return Err("Cook a family meal first");
        }
        if matches!(act, Adopt | Join) && (self.extra == 0 || self.members.len() >= LIMIT) {
            return Err("No room for another resident. Move to a larger home");
        }
        if matches!(act, Shift | School | Leave | Favor) {
            let s = p.work.trade.shift().ok_or("Choose a career first")?;
            if !p.work.trade.weekday(now / DAY) {
                return Err("Today is a day off");
            }
            if p.work.last_shift == Some(now / DAY) {
                return Err("Today's shift has been handled");
            }
            if act == Leave && p.work.leave == 0 {
                return Err("No personal days left");
            }
            if matches!(act, Shift | School) {
                let t = (now % DAY) as u16;
                if t + 130 < s.start {
                    return Err("It's too early. Set out closer to the start time");
                }
                if t >= s.start + s.hours * 60 - 30 {
                    return Err("It is too late to start today's shift");
                }
                if p.work.trade == Trade::Freelance && !self.district.power() {
                    return Err("Remote work needs power");
                }
            }
        }
        if act == Concert && p.level(Talent::Music) < 3 {
            return Err("Practise music to level 3 first");
        }
        if matches!(act, Deliver | Takeaway) && !self.district.live.access {
            return Err("Delivery needs a street connection");
        }
        self.opening(p, act)?;
        match o.target {
            Target::Item(id) => self.equipment(
                idx,
                *self.house.item(id).ok_or("The object has been sold")?,
                act,
            )?,
            Target::Person(id) => self.social(idx, id, act, now)?,
            Target::Spot(a) => {
                if act==Stretch && (!self.nav.exercise.contains(&a)
                    || self.members.iter().enumerate().any(|(k,m)| k!=idx&&
                        (m.at.distance(a)<2||m.task.as_ref().is_some_and(|t|matches!(t.order.target,Target::Spot(v) if v.distance(a)<2))))){
                    return Err("Clear a little floor space or put down a mat");
                }
                if !self.nav.reached(a) {
                    return Err("There is no clear route to this spot");
                }
            }
            Target::None => {}
        }
        Ok(())
    }
    pub fn preferred(&self, idx: usize, act: Act, now: u64) -> Option<Order> {
        let p = &self.members[idx];
        let mut best = None;
        let mut value = i32::MIN;
        for item in &self.house.items {
            if item.at.is_none() || !action::uses(item.form()).contains(&act) {
                continue;
            }
            let order = Order::item(act, item.id);
            if self.available(idx, order, now).is_err() {
                continue;
            }
            let sweet = if item.form().bed() && matches!(act, Act::Sleep | Act::Nap) {
                self.bed_preference(idx, *item)
            } else if item.owner == Some(p.id) {
                80
            } else if item.owner.is_some() {
                -25
            } else {
                0
            };
            let space = if (matches!(act, Act::Sleep | Act::Nap) || act.concentrates())
                && let Some(room) = self.nav.spaces.at(item.at.unwrap())
            {
                let env = self.atmosphere(room, now, Some(p.id));
                let factor = if act.concentrates() {
                    env.focus(p)
                } else {
                    env.sleep()
                };
                ((factor - 1.) * 80.) as i32
            } else {
                0
            };
            let score = i32::from(item.quality()) * 12 + sweet + space
                - i32::from(p.at.distance(item.at.unwrap()))
                - i32::from(item.dirt / 3);
            if score > value {
                best = Some(order);
                value = score;
            }
        }
        if best.is_none() && act == Act::Stretch {
            let o = self
                .nav
                .exercise
                .iter()
                .copied()
                .filter(|&q| {
                    self.members
                        .iter()
                        .enumerate()
                        .all(|(k, m)| k == idx || m.at.distance(q) >= 2)
                })
                .min_by_key(|q| p.at.distance(*q))
                .map(|q| Order {
                    act,
                    ..Order::walk(q)
                })?;
            self.available(idx, o, now).ok()?;
            return Some(o);
        }
        best
    }
    fn target_positions(
        &self,
        idx: usize,
        order: Order,
        place: Option<Place>,
        now: u64,
    ) -> Result<Vec<Spot>, &'static str> {
        if place.is_some() {
            return Ok(vec![self.house.front()]);
        }
        match order.target {
            Target::Item(id) if order.act != Act::Toggle => Ok(self.nav.near(id).to_vec()),
            Target::Person(id)
                if self.at_home(id, now) && !matches!(order.act, Act::Call | Act::Favor) =>
            {
                let p = self.person(id).ok_or("Person is away")?;
                let mut near = self.nav.adjacent(p.at);
                if !matches!(order.act, Act::Hug | Act::Care | Act::Marry | Act::Gift) {
                    // Leave room for both people's gestures. Require a straight
                    // line of clear floor, so no one talks through a corner.
                    let clear: Vec<_> = near
                        .iter()
                        .filter_map(|&step| {
                            let end = step.plus(step.x - p.at.x, step.z - p.at.z);
                            (self.nav.adjacent(step).contains(&end)
                                && self.members.iter().all(|m| {
                                    ![step, end].contains(&m.at) || m.id == self.members[idx].id
                                }))
                            .then_some(end)
                        })
                        .collect();
                    if !clear.is_empty() {
                        return Ok(clear);
                    }
                }
                if near.is_empty() {
                    near.push(p.at);
                }
                Ok(near)
            }
            Target::Spot(a) => Ok(vec![a]),
            _ => Ok(Vec::new()),
        }
    }
    pub fn begin(&mut self, idx: usize, o: Order, now: u64, reason: &str) -> Why {
        self.available(idx, o, now)?;
        let p = &self.members[idx];
        let (place, travel) = self.opening(p, o.act)?;
        let item = o.on().and_then(|id| self.house.item(id)).copied();
        let slot = item.and_then(|i| self.free_slot(idx, i)).unwrap_or(0);
        let benefit = item.map_or(if o.act == Act::Stretch { 0 } else { 2 }, |i| i.quality());
        let seat = item.and_then(|i| self.seating(idx, i, o.act));
        let mut goals = if let Some(s) = seat {
            self.nav.near(s.id).to_vec()
        } else {
            self.target_positions(idx, o, place, now)?
        };
        if let Some(bed) = item
            && matches!(o.act, Act::Sleep | Act::Nap)
        {
            self.bedside(bed, slot, &mut goals);
        }
        let path = if goals.is_empty() {
            Vec::new()
        } else {
            if goals.len() > 1 {
                let empty = goals
                    .iter()
                    .copied()
                    .filter(|&t| self.members.iter().all(|m| m.id == p.id || m.at != t))
                    .collect::<Vec<_>>();
                if !empty.is_empty() {
                    goals = empty;
                }
            }
            self.nav
                .path(p.at, &goals)
                .ok_or("Clear a path to get there")?
        };
        let mut o = o;
        if o.automatic
            && o.act == Act::Chat
            && o.topic.is_none()
            && let Some(id) = o.with()
        {
            o.topic = self.conversation(idx, id, now);
        }
        let minutes = o.duration(p) + travel * 2;
        let task = Task {
            seat,
            meeting: None,
            scheduled: false,
            order: o,
            path: path.into(),
            stair_step: 0,
            started: false,
            minutes,
            elapsed: 0,
            travel,
            paid: 0,
            place,
            benefit,
            slot,
            began: now,
            reason: reason.into(),
        };
        if let Some(k) = o.together().and_then(|id| self.index(id))
            && self.members[k].task.is_some()
        {
            // Only a passive activity can be put aside. Reserve both
            // positions during the walk so the target can't drift away.
            self.cancel(k, now);
        }
        self.members[idx].task = Some(task);
        Ok(())
    }
    pub fn queue(&mut self, idx: usize, o: Order, now: u64) -> Why {
        if self.partner(self.members[idx].id).is_some() {
            if self.members[idx].queue.len() >= 8 {
                return Err("The queue is full");
            }
            self.members[idx].queue.push_back(o);
            return Ok(());
        }
        if self.members[idx].queue.len() >= 8 {
            return Err("The queue is full. Remove a later activity first");
        }
        if self.members[idx]
            .task
            .as_ref()
            .is_none_or(|t| t.order.automatic && !t.away())
        {
            self.available(idx, o, now)?;
            if self.members[idx].task.is_some() {
                self.cancel(idx, now);
            }
            return self.begin(idx, o, now, "Your plan");
        }
        if !o.act.allowed_for(&self.members[idx]) {
            return Err("Check the life stage for this activity");
        }
        self.members[idx].queue.push_back(o);
        Ok(())
    }
    pub fn cancel(&mut self, idx: usize, now: u64) {
        if self.members[idx].task.as_ref().is_some_and(|t| t.scheduled) {
            self.unplan(0, now);
            return;
        }
        let p = &mut self.members[idx];
        if let Some(t) = p.task.take() {
            // Costs accrue at the start of use, never while walking.
            if t.started && matches!(t.order.act, Act::Shift | Act::School) {
                p.work.score = (p.work.score - 12).max(-100);
                p.remember(now, "Left early", -5);
            }
            if t.away() {
                p.at = self.house.front();
            }
            p.last_idle = now;
        }
    }
}
