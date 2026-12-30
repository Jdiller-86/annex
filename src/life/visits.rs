//! One person can be invited across town. The appointment lives on the
//! traveller's task, alongside the walk to their front door. The host sees
//! a temporary pose, never a second resident or a second set of needs.
use super::*;
use action::{Act, Order, Task};
use family::Visitor;
use house::{Spot, Why};
use neighborhood::{Journey, Place};
use people::{Cause, Need, Person, Stage, Venue};
use std::mem::swap;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Meeting {
    pub host: Id,
    pub contact: Id,
    pub here: Option<Spot>,
    pub facing: u8,
    pub by_bus: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Link {
    from: usize,
    to: usize,
    guest: Id,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Connect {
    Call,
    Invite,
    Visit,
}

/// Borrow two *different* households without moving either one in the register.
fn pair(list: &mut [Household], a: usize, b: usize) -> (&mut Household, &mut Household) {
    let [left, right] = list
        .get_disjoint_mut([a, b])
        .expect("two separate addresses");
    (left, right)
}

fn proxy(p: &Person, meeting: Meeting) -> Visitor {
    let mut copy = p.clone();
    copy.task = None;
    copy.queue.clear();
    copy.at = meeting.here.unwrap();
    copy.facing = meeting.facing;
    Visitor {
        person: copy,
        until: u64::MAX,
    }
}

impl World {
    pub fn validate_visits(&self) -> Result<(), String> {
        let mut invitations = vec![0; self.families.len()];
        for f in &self.families {
            for p in &f.members {
                let Some(t) = &p.task else {
                    continue;
                };
                let Some(v) = t.meeting else {
                    continue;
                };
                let i = self.index(v.host).ok_or("The host has moved away")?;
                let h = &self.families[i];
                invitations[i] += 1;
                let here = t.started && t.elapsed >= t.travel && t.elapsed + t.travel < t.minutes;
                if f.id == h.id
                    || h.index(v.contact).is_none()
                    || v.facing > 3
                    || t.scheduled
                    || invitations[i] > 8
                    || t.order.target != action::Target::None
                    || match t.order.act {
                        Act::Call => v.here.is_some() || t.travel != 0 || t.place.is_some(),
                        Act::Visit => {
                            t.travel == 0
                                || t.place != Some(Place::Neighbour)
                                || v.here.is_some() != here
                                || v.here.is_some_and(|at| !Routes::new(&h.house).reached(at))
                        }
                        _ => true,
                    }
                {
                    return Err("Invalid invitation or visit".into());
                }
            }
        }
        Ok(())
    }
    pub fn restore_visits(&mut self) {
        let mut links = Vec::new();
        for (from, f) in self.families.iter().enumerate() {
            for p in &f.members {
                if let Some(v) = p.task.as_ref().and_then(|t| t.meeting)
                    && let Some(to) = self.index(v.host)
                    && from != to
                {
                    links.push(Link {
                        from,
                        to,
                        guest: p.id,
                    });
                }
            }
        }
        self.links = links;
        for f in &mut self.families {
            f.guests.clear();
        }
        for &link in &self.links {
            let (source, host) = pair(&mut self.families, link.from, link.to);
            let p = source.person(link.guest).unwrap();
            let v = p.task.as_ref().unwrap().meeting.unwrap();
            if v.here.is_some() {
                host.guests.push(proxy(p, v));
            }
        }
    }
    /// While the host acts, temporarily give it the real guest. The
    /// original front-door location, queue and travel clock stay at home.
    /// Run once before and once after a host's minute, without allocations.
    pub fn exchange_guests(&mut self, h: usize) {
        if self.families[h].guests.is_empty() {
            return;
        }
        for link in self.links.iter().filter(|link| link.to == h) {
            let (source, host) = pair(&mut self.families, link.from, h);
            let Some(k) = source.index(link.guest) else {
                continue;
            };
            let Some(view) = host.guests.iter_mut().find(|g| g.person.id == link.guest) else {
                continue;
            };
            let (p, q) = (&mut source.members[k], &mut view.person);
            swap(p, q);
            swap(&mut p.at, &mut q.at);
            swap(&mut p.facing, &mut q.facing);
            swap(&mut p.task, &mut q.task);
            swap(&mut p.queue, &mut q.queue);
        }
    }
    /// Refresh only presentation data for the address that's on screen.
    pub fn refresh_guests(&mut self) {
        if self.links.is_empty() {
            return;
        }
        let Some(h) = self.active.as_ref().and_then(|s| self.index(s.family)) else {
            return;
        };
        for link in self.links.iter().filter(|link| link.to == h) {
            let (source, host) = pair(&mut self.families, link.from, h);
            let Some(p) = source.person(link.guest) else {
                continue;
            };
            if let Some(v) = p.task.as_ref().and_then(|t| t.meeting)
                && v.here.is_some()
                && let Some(display) = host.guests.iter_mut().find(|g| g.person.id == p.id)
            {
                *display = proxy(p, v);
            }
        }
    }
    pub fn meetings(&mut self, now: u64) {
        self.links.retain(|link| {
            let (source, host) = pair(&mut self.families, link.from, link.to);
            if attend(source, host, link.guest, now) {
                return true;
            }
            host.guests.retain(|v| v.person.id != link.guest);
            false
        });
    }

    pub fn end_visits(&mut self, family: Id) {
        let Some(i) = self.index(family) else { return };
        for link in &self.links {
            if link.from == i || link.to == i {
                let f = &mut self.families[link.from];
                if let Some(k) = f.index(link.guest) {
                    f.cancel(k, self.clock.now);
                }
            }
        }
        self.meetings(self.clock.now);
    }
}

fn greet(from: &mut Household, at: &mut Household, k: usize, j: usize, now: u64, call: bool) {
    let p = &mut from.members[k];
    if !call {
        for m in &mut at.members {
            p.bond_mut(m.id);
            m.bond_mut(p.id);
        }
    }
    let q = &mut at.members[j];
    let label = if call {
        format!("{} called {}", p.bio.first, q.bio.first)
    } else {
        format!("{} came to see {}", p.bio.first, q.bio.first)
    };
    let why = Cause::Moment(if call { Act::Call } else { Act::Visit });
    let (a, b) = (p.id, q.id);
    for (m, id) in [(p, b), (q, a)] {
        m.bond_mut(id).adjust(6, 3, 0, now);
        m.record(
            now,
            label.clone(),
            5,
            why,
            Some(id),
            Venue::Address(at.address),
        );
        m.satisfy(Need::Company, 14.);
    }
    from.note(now, label.clone());
    at.note(now, label);
}

fn attend(from: &mut Household, host: &mut Household, id: Id, now: u64) -> bool {
    let Some(k) = from.index(id) else {
        return false;
    };
    let Some(t) = &from.members[k].task else {
        return false;
    };
    let Some(v) = t.meeting else { return false };
    if v.host != host.id {
        return false;
    }
    let Some(j) = host.index(v.contact) else {
        from.cancel(k, now);
        return false;
    };
    if !t.started {
        return true;
    }
    if t.order.act == Act::Call {
        // Connect on the last minute, before the normal completion grants
        // skill and ambition progress. Consume the link exactly once.
        if t.elapsed + 1 >= t.minutes {
            greet(from, host, k, j, now, true);
            let task = from.members[k].task.as_mut().unwrap();
            task.minutes = task.elapsed + 1;
            task.order = Order::person(Act::Call, v.contact);
            task.meeting = None;
            return false;
        }
        return true;
    }
    if t.elapsed < t.travel {
        return true;
    }
    let leaving = t.elapsed + t.travel >= t.minutes;
    let old = host.guests.iter().position(|g| g.person.id == id);
    if leaving || old.is_some_and(|k| host.guests[k].until == 0) {
        let t = from.members[k].task.as_mut().unwrap();
        t.elapsed = t.elapsed.max(t.minutes - t.travel);
        t.meeting.as_mut().unwrap().here = None;
        if let Some(i) = old {
            let g = host.guests.remove(i);
            host.note(now, format!("{} headed home", g.person.bio.first));
        }
        return true;
    }
    if let Some(i) = old {
        let q = &mut host.guests[i].person;
        q.at = host.nav.closest(q.at).unwrap_or(host.house.front());
        let trip = from.members[k]
            .task
            .as_mut()
            .unwrap()
            .meeting
            .as_mut()
            .unwrap();
        trip.here = Some(q.at);
        trip.facing = q.facing;
        return true;
    }
    let spot = host.arrival(now);
    let trip = from.members[k]
        .task
        .as_mut()
        .unwrap()
        .meeting
        .as_mut()
        .unwrap();
    trip.here = Some(spot);
    let here = *trip;
    greet(from, host, k, j, now, false);
    host.guests.push(proxy(&from.members[k], here));
    true
}

impl World {
    fn participants(
        &self,
        house: Id,
        id: Id,
        mode: Connect,
    ) -> Result<(usize, usize, usize, usize), &'static str> {
        let own = self
            .active
            .as_ref()
            .and_then(|s| self.index(s.family))
            .ok_or("Enter a home first")?;
        let other = self
            .index(house)
            .filter(|&x| x != own)
            .ok_or("Choose someone at a different address")?;
        let me = self.families[own].selected_index();
        let them = self.families[other]
            .index(id)
            .ok_or("This resident has moved away")?;
        Ok(if mode == Connect::Invite {
            (other, them, own, me)
        } else {
            (own, me, other, them)
        })
    }
    pub fn can_connect(&self, house: Id, id: Id, mode: Connect) -> Why {
        let (a, i, b, j) = self.participants(house, id, mode)?;
        let (from, to) = (&self.families[a], &self.families[b]);
        let (p, q) = (&from.members[i], &to.members[j]);
        let call = mode == Connect::Call;
        if Act::Call.after_hours(self.clock.now) {
            return Err("Call or visit between 07:00 and 22:00");
        }
        if p.bio.stage() == Stage::Toddler || q.bio.stage() == Stage::Toddler {
            return Err("Ask an older resident");
        }
        if !call
            && !(matches!(p.bio.stage(), Stage::Teen | Stage::Adult | Stage::Elder)
                && to
                    .members
                    .iter()
                    .any(|m| m.bio.stage().adult() && to.at_home(m.id, self.clock.now)))
        {
            return Err("An adult must be home to welcome a teen or adult visitor");
        }
        if !call
            && (p.bond(q.id).is_some_and(|b| b.warmth <= 0)
                || q.bond(p.id).is_some_and(|b| b.warmth <= 0))
        {
            return Err("Call first to make peace");
        }
        if p.bonds.len() + to.members.len() > 2048
            || to.members.iter().any(|m| m.bonds.len() >= 2048)
        {
            return Err("This address book is full");
        }
        if from.partner(p.id).is_some()
            || p.task.as_ref().is_some_and(|t| {
                !t.order.automatic
                    || t.away()
                    || t.scheduled
                    || t.order.act.private()
                    || t.order.act == Act::Sleep
            })
            || !p.queue.is_empty()
        {
            return Err("The caller or visitor has another commitment");
        }
        if !to.at_home(q.id, self.clock.now)
            || q.task.as_ref().is_some_and(|t| {
                t.scheduled
                    || t.meeting.is_some()
                    || t.order.act.private()
                    || t.order.act == Act::Sleep
            })
        {
            return Err("The other resident is unavailable");
        }
        if self.links.iter().filter(|l| l.to == b).count() >= 8 {
            return Err("This home is full of visitors");
        }
        if self.links.iter().any(|link| {
            self.families[link.from]
                .person(link.guest)
                .and_then(|m| m.task.as_ref())
                .and_then(|t| t.meeting)
                .is_some_and(|v| v.contact == p.id)
        }) {
            return Err("A visitor is on the way to see you");
        }
        if !call
            && mode == Connect::Invite
            && let Some((_, start, end)) = from.obligation(i, self.clock.now)
            && ((start as u64).saturating_sub(90)..(end as u64))
                .contains(&(self.clock.now % clock::DAY))
        {
            return Err("They have work or school soon. Try after their shift");
        }
        Ok(())
    }
}

impl Game {
    pub(super) fn connect(
        &mut self,
        house: Id,
        id: Id,
        mode: Connect,
    ) -> Result<String, &'static str> {
        let w = self.life.world.as_mut().ok_or("Choose a household")?;
        w.can_connect(house, id, mode)?;
        let (from, i, to, j) = w.participants(house, id, mode)?;
        let now = w.clock.now;
        let (source, host) = pair(&mut w.families, from, to);
        let p = &source.members[i];
        let q = &host.members[j];
        let (act, travel, by_bus, minutes, path) = if mode == Connect::Call {
            (Act::Call, 0, false, Act::Call.time(p), Vec::new())
        } else {
            let route = Journey::plan(
                &self.city,
                &self.simulation,
                source.address,
                host.address.at,
            )
            .ok_or("Connect the two homes by road before visiting")?;
            let walk = source
                .nav
                .path(p.at, &[source.house.front()])
                .ok_or("Clear a route to the front door")?;
            let time_left = (23 * 60 - now % clock::DAY) as u16;
            let travel = route.minutes;
            let available = time_left.saturating_sub(travel * 2 + walk.len() as u16 / 2);
            if available < 25 {
                return Err("It’s too late for a visit this far away");
            }
            (
                Act::Visit,
                travel,
                route.by_bus,
                available.min(180) + travel * 2,
                walk,
            )
        };
        let reason = if act == Act::Call {
            format!("Calling {}", q.bio.first)
        } else {
            format!("Visiting {}", q.bio.first)
        };
        let message = if act == Act::Call {
            format!("{} is calling {}", p.bio.first, q.bio.first)
        } else {
            format!(
                "{} is going to see {}  ·  {} min {}",
                p.bio.first,
                q.bio.first,
                travel,
                if by_bus { "by bus" } else { "away" }
            )
        };
        let guest = p.id;
        source.cancel(i, now);
        source.members[i].task = Some(Task {
            seat: None,
            meeting: Some(Meeting {
                host: host.id,
                contact: q.id,
                here: None,
                facing: 0,
                by_bus,
            }),
            order: Order::new(act),
            scheduled: false,
            started: false,
            minutes,
            elapsed: 0,
            travel,
            place: (act == Act::Visit).then_some(Place::Neighbour),
            path: path.into(),
            reason,
            paid: 0,
            stair_step: 0,
            benefit: 2,
            slot: 0,
            began: now,
        });
        w.links.push(Link { from, to, guest });
        self.life.touch();
        Ok(message)
    }
}
