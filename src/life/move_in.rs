//! Transfers keep one authoritative Person and one occupied bed in the
//! city census. The offer is computed again on confirmation, before either
//! home is changed, so a stale offer cannot evict someone or spend twice.
use super::{
    house::MAX_ITEMS,
    people::{Cause, Kin, Venue},
    *,
};

pub struct Offer {
    pub name: String,
    pub count: usize,
    pub all: bool,
    pub savings: i64,
    pub outstanding: i64,
    from: usize,
    to: usize,
    origin: usize,
    destination: usize,
    member: usize,
}
fn both_known(p: &people::Person, q: &people::Person) -> bool {
    p.bond(q.id).is_some_and(|b| {
        b.relation.family() || b.relation.couple() || (b.trust >= 45 && b.warmth >= 35)
    })
}
impl Game {
    pub(super) fn offer(&self, home: Id, id: Id, everyone: bool) -> Result<Offer, &'static str> {
        let w = self.life.world.as_ref().ok_or("Enter a home first")?;
        let to = w
            .active
            .as_ref()
            .and_then(|a| w.index(a.family))
            .ok_or("Choose a household")?;
        let from = w
            .index(home)
            .filter(|i| *i != to)
            .ok_or("Choose a different household")?;
        let (a, b) = (&w.families[from], &w.families[to]);
        let member = a.index(id).ok_or("This resident has moved away")?;
        let (p, q) = (b.active(), &a.members[member]);
        if !p.bio.stage().adult() || !q.bio.stage().adult() {
            return Err("Ask an adult to arrange a move");
        }
        if !(both_known(p, q) && both_known(q, p)) {
            return Err(
                "Get to know each other first. Both need 45 trust and 35 warmth, or a family tie",
            );
        }
        let all = everyone
            || !a
                .members
                .iter()
                .any(|m| m.id != id && m.bio.stage().adult());
        let count = if all { a.members.len() } else { 1 };
        let origin = a
            .address
            .find(&self.city)
            .ok_or("Previous home unavailable")?;
        let destination = b
            .address
            .find(&self.city)
            .ok_or("Destination unavailable")?;
        let lot = &self.city.lots[destination];
        if b.members.len() + count > family::LIMIT {
            return Err("A household can have up to eight residents");
        }
        if origin != destination && lot.capacity().saturating_sub(lot.residents) < count as u32 {
            return Err("The building has no room for this move. Choose a larger home");
        }
        let moving = |key| all || key == id;
        if a.decision
            .is_some_and(|d| moving(d.lead) || moving(d.other))
            || b.decision.is_some()
        {
            return Err("Resolve the household decision before moving");
        }
        if a.plans.iter().any(|s| s.participants().any(moving)) {
            return Err("Finish or cancel the family's scheduled outing first");
        }
        if a.members.iter().any(|m| {
            moving(m.id)
                && m.task
                    .as_ref()
                    .is_some_and(|t| t.away() && t.meeting.is_none())
        }) {
            return Err("Wait until the moving residents return home");
        }
        if all {
            if a.contacts.len() + b.contacts.len() > 32
                || a.remembered.len() + b.remembered.len() > 2048
            {
                return Err("The combined address book is full");
            }
            if a.projects.len() + b.projects.len() > 32 || a.promises.len() + b.promises.len() > 8 {
                return Err("Wait until there are fewer open commitments");
            }
            if a.house.items.len() + b.house.items.len() > MAX_ITEMS
                || b.house.next as usize + a.house.items.len() >= 100_000_000
            {
                return Err("Sell a few items to make space in storage");
            }
        } else if a.promises.iter().any(|v| v.lead == id || v.borrower == id) {
            return Err("Settle the resident's outstanding favour first");
        }
        if a.members
            .iter()
            .filter(|m| moving(m.id))
            .any(|m| m.bonds.len() + b.members.len() > 2048)
            || b.members.iter().any(|m| m.bonds.len() + count > 2048)
        {
            return Err("A resident's address book is full");
        }
        let outstanding = if all { a.due + a.loan } else { 0 };
        let savings = if all {
            a.cash
        } else {
            (a.cash - a.due - a.loan).max(0) / a.members.len() as i64
        };
        if (b.cash + savings).unsigned_abs() > 1_000_000_000_000
            || b.due + outstanding > 1_000_000_000_000
        {
            return Err("Settle the outstanding bills first");
        }
        Ok(Offer {
            name: q.bio.name(),
            count,
            all,
            savings,
            outstanding,
            from,
            to,
            origin,
            destination,
            member,
        })
    }

    pub(super) fn move_in(
        &mut self,
        home: Id,
        id: Id,
        everyone: bool,
    ) -> Result<String, &'static str> {
        let o = self.offer(home, id, everyone)?;
        let w = self.life.world.as_mut().unwrap();
        let now = w.clock.now;
        w.end_visits(home);
        let [a, b] = w.families.get_disjoint_mut([o.from, o.to]).unwrap();
        let (source, dest) = (a.address, b.address);
        let label = dest.label(&self.city.lots[o.destination]);
        let mut newcomers = if o.all {
            for mut item in a.house.items.iter().copied() {
                item.at = None;
                item.id = b.house.next;
                b.house.next += 1;
                b.house.items.push(item);
            }
            for mut c in a.contacts.drain(..) {
                c.until = 0;
                c.person.at = b.house.front();
                b.contacts.push(c);
            }
            b.nav = Routes::new(&b.house);
            b.due += o.outstanding;
            b.promises.append(&mut a.promises);
            b.projects.append(&mut a.projects);
            b.remembered.append(&mut a.remembered);
            b.pantry.fresh = (a.pantry.fresh + b.pantry.fresh).min(150);
            if a.pantry.meals > 0 {
                b.pantry.cooked = if b.pantry.meals == 0 {
                    a.pantry.cooked
                } else {
                    a.pantry.cooked.min(b.pantry.cooked)
                };
                b.pantry.meals = (b.pantry.meals + a.pantry.meals).min(100);
            }
            std::mem::take(&mut a.members)
        } else {
            a.money(now, -o.savings, format!("{} · moving allowance", o.name));
            let departure = a.members.remove(o.member);
            if a.selected == id {
                a.selected = a.members[0].id;
            }
            for item in &mut a.house.items {
                if item.owner == Some(id) {
                    item.owner = None;
                }
            }
            for m in &mut a.members {
                if m.task.as_ref().is_some_and(|t| t.order.with() == Some(id)) {
                    m.task = None;
                }
                m.queue.retain(|q| q.with() != Some(id));
                m.wishes.next = now;
                m.record(
                    now,
                    format!("{} moved to {label}", o.name),
                    -2,
                    Cause::NewHome,
                    Some(id),
                    Venue::Address(dest),
                );
            }
            a.refresh_wishes(now);
            a.note(now, format!("{} moved to {label}", o.name));
            vec![departure]
        };
        let mut used = b.occupied(now);
        let host = b.selected;
        for q in &mut newcomers {
            q.at = b.nav.arrival(b.house.front(), &used);
            used.push(q.at);
            q.task = None;
            q.queue.clear();
            q.wishes.next = now;
            q.last_idle = now;
            q.record(
                now,
                format!("Moved to {label}"),
                16,
                Cause::NewHome,
                Some(host),
                Venue::Address(dest),
            );
            for m in &mut b.members {
                let other = m.id;
                for bond in [m.bond_mut(q.id), q.bond_mut(other)] {
                    if bond.relation == Kin::Stranger {
                        bond.relation = Kin::Housemate;
                    }
                }
            }
        }
        let msg = if o.count > 1 {
            format!("{} and their family moved in", o.name)
        } else {
            format!("{} moved in", o.name)
        };
        let active = b.selected_index();
        b.members[active].record(
            now,
            msg.clone(),
            14,
            Cause::NewHome,
            Some(id),
            Venue::Address(dest),
        );
        b.money(now, o.savings, format!("{} · shared savings", o.name));
        b.members.append(&mut newcomers);
        b.refresh_wishes(now);
        b.note(now, msg.clone());
        if o.all {
            let former = w.families.remove(o.from);
            w.release(source, self.city.lots[o.origin].stage, former.house);
            w.restore_visits();
        }
        if o.origin != o.destination {
            let lot = &self.city.lots[o.destination];
            let transfer = (o.count as u32).min(lot.capacity().saturating_sub(lot.occupied));
            self.city.lots[o.origin].occupied -= transfer;
            self.city.lots[o.destination].occupied += transfer;
        }
        self.life.remodel();
        self.household_change();
        self.life.stage_entry();
        Ok(msg)
    }
}
