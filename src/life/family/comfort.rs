//! Walls, windows and furnishings change how a home works. These are the
//! same calculations shown in the Rooms tab, so lighting and a closed
//! doorway are useful alternatives to buying a more expensive desk or bed.
use super::*;

pub struct Comfort {
    pub noise: f32,
    pub light: bool,
    pub switched: bool,
    pub daylit: bool,
    pub dirty: bool,
    pub decorated: bool,
    pub people: usize,
}
impl Comfort {
    pub fn sleep(&self) -> f32 {
        (1.06
            - self.noise * 0.49
            - if self.switched { 0.08 } else { 0. }
            - if self.dirty { 0.08 } else { 0. })
        .clamp(0.53, 1.06)
    }
    pub fn focus(&self, p: &Person) -> f32 {
        let needs_quiet = p.has(Trait::Bookish) || p.has(Trait::Shy) || p.has(Trait::QuietTech);
        let quiet = self.noise * if needs_quiet { 0.4 } else { 0.25 };
        let art = if self.decorated {
            if p.has(Trait::Creative) || p.has(Trait::ArtLover) {
                0.17
            } else {
                0.09
            }
        } else {
            0.
        };
        let dark = if self.light { 0. } else { 0.29 };
        let mess = if self.dirty {
            if p.has(Trait::Tidy) || p.has(Trait::Perfectionist) {
                0.2
            } else {
                0.09
            }
        } else {
            0.
        };
        (1. + art - quiet - dark - mess).clamp(0.5, 1.2)
    }
}

impl Act {
    fn volume(self) -> f32 {
        use Act::*;
        match self {
            Practice | Duet | Argue | Party | Dance => 0.85,
            Music | Watch | Game | Fix | Laundry | Workout | Craft | Upgrade => 0.64,
            Clean | Dishes | Meal | Serve | Bake | Chat | Call | Joke | Toy => 0.37,
            _ => 0.,
        }
    }
    pub fn private(self) -> bool {
        matches!(self, Self::Toilet | Self::Bath | Self::Shower)
    }
    pub fn concentrates(self) -> bool {
        matches!(
            self,
            Self::Homework
                | Self::Read
                | Self::Code
                | Self::Learn
                | Self::Write
                | Self::Contract
                | Self::Paint
                | Self::Craft
        )
    }
}

impl Household {
    pub fn space_of(&self, t: &Task, at: Spot) -> Option<usize> {
        let pos = t
            .order
            .on()
            .and_then(|id| self.house.item(id))
            .and_then(|i| i.at)
            .unwrap_or(at);
        self.nav.spaces.at(pos)
    }

    pub fn atmosphere(&self, room: usize, now: u64, ignore: Option<Id>) -> Comfort {
        let nav = &self.nav.spaces;
        let space = &nav.list[room];
        let mut noise =
            self.district.live.noise.clamp(0., 1.) * if space.windows == 0 { 0.3 } else { 0.65 };
        let switched = self.district.power()
            && space.lamps.iter().any(|&i| {
                self.house
                    .items
                    .get(i)
                    .is_some_and(|lamp| lamp.on && lamp.condition > 0)
            });
        let daylit = (385..1140).contains(&(now % DAY)) && space.windows > 0;
        let mut people = 0;
        for m in &self.members {
            let task = m.task.as_ref().filter(|t| t.started);
            if task.is_some_and(Task::away) {
                continue;
            }
            if nav.at(m.at) == Some(room) {
                people += 1;
            }
            let Some(t) = task else { continue };
            let volume = t.order.act.volume();
            if volume <= 0. || ignore == Some(m.id) {
                continue;
            }
            if let Some(here) = self.space_of(t, m.at) {
                noise += volume
                    * if room == here {
                        1.
                    } else {
                        space.transmission(here)
                    };
            }
        }
        people += self
            .contacts
            .iter()
            .chain(&self.guests)
            .filter(|v| v.until > now && nav.at(v.person.at) == Some(room))
            .count();
        let dirty = space
            .furnishings
            .iter()
            .any(|&k| self.house.items.get(k).is_some_and(|v| v.dirt >= 80));
        Comfort {
            noise: noise.min(1.),
            light: switched || daylit,
            switched,
            daylit,
            people,
            dirty,
            decorated: space.decor >= ((space.area / 12) as u16).clamp(2, 7),
        }
    }

    pub fn privacy(&self, idx: usize, item: Item, act: Act) -> Why {
        let Some(room) = item.at.and_then(|at| self.nav.spaces.at(at)) else {
            return Ok(());
        };
        let space = &self.nav.spaces.list[room];
        // Reserve a dedicated bathroom from the moment someone sets off.
        // In an open-plan studio only the fixtures require privacy.
        let bath = space.name == "Bath" && space.private;
        if self.members.iter().enumerate().any(|(k, p)| {
            k != idx
                && p.task.as_ref().is_some_and(|t| {
                    let other = t.order.act;
                    !t.away()
                        && (act.private() && other.private()
                            || bath && (act.private() || other.private()) && t.order.on().is_some())
                        && self.space_of(t, p.at) == Some(room)
                })
        }) {
            return Err("Bathroom occupied. Wait for privacy or use another one");
        }
        Ok(())
    }

    pub fn light_room(&mut self, id: usize) -> Why {
        let room = self.nav.spaces.list.get(id).ok_or("Select a room")?;
        if !self.district.power() {
            return Err("The power is out");
        }
        let working = || {
            room.lamps
                .iter()
                .filter(|&&k| self.house.items[k].condition > 0)
        };
        if working().next().is_none() {
            return Err("Add or repair a light in this room");
        }
        let on = !working().any(|&k| self.house.items[k].on);
        for &k in &room.lamps {
            let lamp = &mut self.house.items[k];
            if lamp.condition > 0 {
                lamp.on = on;
            }
        }
        Ok(())
    }
}
