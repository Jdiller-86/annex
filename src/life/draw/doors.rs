//! Draw both the sun shadow and the visible leaf at the same angle. Use the
//! confirmed route, so walking along a wall won't open every door in a hall.
use super::*;

#[derive(Default)]
pub(super) struct Doors {
    house: Option<(Id, u8)>,
    stamp: f64,
    open: HashMap<Edge, f32>,
}
impl Doors {
    pub(super) fn start(&mut self, home: Id, level: u8, time: f64) {
        if self.house != Some((home, level)) || time < self.stamp || time - self.stamp > 2. {
            self.open.clear();
            self.house = Some((home, level));
        }
        let drop = ((time - self.stamp) as f32).max(0.) * 1.45;
        self.stamp = time;
        self.open.retain(|_, v| {
            *v -= drop;
            *v > 0.
        });
    }
    pub(super) fn walk(&mut self, h: &House, p: &Person, l: u8, u: f32) {
        let Some(task) = p.task.as_ref().filter(|t| t.walking() && !t.away()) else {
            return;
        };
        if p.at.level != l {
            return;
        }
        let mut from = p.at;
        for (step, &to) in task.path.iter().take(4).enumerate() {
            if to.level != l {
                break;
            }
            let [x, z] = from.tile();
            let [a, b] = to.tile();
            let edge = if x != a {
                Some(Edge::down(x.max(a), z))
            } else if z != b {
                Some(Edge::across(x, z.max(b)))
            } else {
                None
            };
            if let Some(e) = edge
                && matches!(
                    h.levels[l as usize].face(e),
                    Some(Face::Door | Face::GlassDoor)
                )
            {
                let seconds = (step as f32 + 0.5) * 0.5 - u;
                let phase = ((1.37 - seconds) / 0.84).clamp(0., 1.);
                let v = self.open.entry(e).or_default();
                *v = v.max(phase);
            }
            from = to;
        }
    }
    pub(super) fn angle(&self, e: Edge) -> f32 {
        let x = self.open.get(&e).copied().unwrap_or_default();
        x * x * (3. - 2. * x) * 1.504
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::tests::town;
    #[test]
    fn the_right_door_moves_on_simulation_time_and_waits_while_paused() {
        let game = town();
        let f = game.life.family().unwrap();
        let mut doors = Doors::default();
        let opening = f.house.levels[0]
            .walls
            .iter()
            .find(|w| w.face == Face::Door && !f.house.outer(0, w.edge))
            .unwrap()
            .edge;
        let (a, b) = opening.openings(0)[0];
        let mut family = f.clone();
        family.members[0].at = a;
        family
            .begin(0, crate::life::action::Order::walk(b), 600, "Cross")
            .unwrap();
        let mut person = family.members[0].clone();
        doors.start(f.id, 0, 600.);
        assert_eq!(doors.angle(opening), 0.);
        doors.walk(&f.house, &person, 0, 0.);
        let open = doors.angle(opening);
        assert!(open > 1.49);
        assert_eq!(doors.angle(f.house.entry), 0.);
        person.task = None;
        doors.start(f.id, 0, 600.);
        doors.walk(&f.house, &person, 0, 0.);
        assert_eq!(doors.angle(opening), open);
        doors.start(f.id, 0, 600.33);
        assert!(doors.angle(opening) > 0. && doors.angle(opening) < open);
        doors.start(f.id, 0, 601.);
        assert_eq!(doors.angle(opening), 0.);
    }
}
