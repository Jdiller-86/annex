//! Provide an arrival spot for each person and keep visitors out of one
//! another's way. Approach a free seat or wait beside the group.
use super::{routine::facing, *};

impl Household {
    pub fn occupied(&self, now: u64) -> Vec<Spot> {
        self.members
            .iter()
            .filter(|p| !p.task.as_ref().is_some_and(Task::away))
            .map(|p| p.at)
            .chain(
                self.contacts
                    .iter()
                    .chain(&self.guests)
                    .filter(|c| c.until > now)
                    .map(|c| c.person.at),
            )
            .collect()
    }
    pub fn arrival(&self, now: u64) -> Spot {
        self.nav.arrival(self.house.front(), &self.occupied(now))
    }

    pub(super) fn greet_group(&mut self, host: Id, now: u64) {
        let mut occupied = self.occupied(now);
        for c in &mut self.contacts {
            if c.person.bond(host).is_some_and(|b| b.warmth > 14) {
                if c.until <= now {
                    c.person.at = self.nav.arrival(self.house.front(), &occupied);
                    occupied.push(c.person.at);
                }
                c.until = now + 150;
            }
        }
    }

    pub(super) fn seat_guests(&mut self, now: u64) {
        if !now.is_multiple_of(3)
            || !self
                .contacts
                .iter()
                .chain(&self.guests)
                .any(|v| v.until > now)
        {
            return;
        }
        let mut blocked = self.occupied(now);
        for p in &self.members {
            if let Some(goal) = p.task.as_ref().and_then(|t| t.path.back()) {
                blocked.push(*goal);
            }
        }
        let mut spots = Vec::new();
        for item in &self.house.items {
            if !item.form().seat()
                || item.at.is_none()
                || self.members.iter().any(|p| {
                    p.task
                        .as_ref()
                        .is_some_and(|t| t.occupies(item.id).is_some())
                })
            {
                continue;
            }
            if let Some(&a) = self.nav.near(item.id).first() {
                spots.push(a);
            }
        }
        for c in self.contacts.iter_mut().chain(&mut self.guests) {
            let p = &mut c.person;
            if c.until <= now
                || spots.contains(&p.at)
                || self.members.iter().any(|q| {
                    q.task
                        .as_ref()
                        .is_some_and(|t| t.order.together() == Some(p.id))
                })
            {
                continue;
            }
            let Some(&goal) = spots
                .iter()
                .filter(|a| !blocked.contains(a))
                .min_by_key(|a| a.distance(p.at))
            else {
                continue;
            };
            blocked.push(goal);
            if let Some(path) = self.nav.path(p.at, &[goal])
                && let Some(&step) = path.first()
            {
                // A guest may cross a busy hall but may not settle on a
                // spot already taken by someone else.
                if step != goal && blocked.contains(&step) && path.len() == 2 {
                    continue;
                }
                p.facing = facing(p.at, step);
                p.at = step;
                blocked.push(step);
            }
        }
    }
}
