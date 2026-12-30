//! One mattress may have two sides. Bunks have two independent mattresses.
//! Both are reserved at dispatch, so walking upstairs counts as a claim.
use super::*;
use crate::life::house::direction;

fn partners(p: &Person, other: Id) -> bool {
    p.bond(other).is_some_and(|b| b.relation.couple())
}

fn double(i: Item) -> bool {
    i.form() == Form::Bed && action::slots(i) == 2
}
impl Household {
    /// Choose an initial room once, after the player confirms the roster.
    /// These are the same preferences the player can change on an object.
    pub(in crate::life) fn choose_beds(&mut self) {
        let mut residents = self.members.iter().collect::<Vec<_>>();
        for i in self
            .house
            .items
            .iter_mut()
            .filter(|i| i.at.is_some() && i.form().bed())
        {
            if residents.is_empty() {
                break;
            }
            let pair = double(*i)
                .then(|| {
                    residents.iter().enumerate().find_map(|(n, p)| {
                        let m = residents.iter().rposition(|q| partners(p, q.id))?;
                        (m > n).then_some((n, m))
                    })
                })
                .flatten();
            let owner = if let Some((n, m)) = pair {
                residents.remove(m);
                residents.remove(n)
            } else {
                if i.form() == Form::Bunk && residents.len() > 1 {
                    residents.remove(1);
                }
                residents.remove(0)
            };
            i.owner = Some(owner.id);
        }
    }

    pub(super) fn may_share(&self, idx: usize, item: Item) -> bool {
        if !double(item) {
            return true;
        }
        let p = &self.members[idx];
        self.members.iter().all(|other| {
            other.id == p.id
                || other
                    .task
                    .as_ref()
                    .is_none_or(|t| t.occupies(item.id).is_none() || partners(p, other.id))
        })
    }
    pub(super) fn bed_preference(&self, idx: usize, i: Item) -> i32 {
        let p = &self.members[idx];
        if i.owner == Some(p.id) || double(i) && i.owner.is_some_and(|other| partners(p, other)) {
            return 160;
        }
        if i.form() == Form::Bunk && i.owner.is_some() {
            return 18;
        }
        if i.owner.is_some() {
            return -65;
        }
        if double(i) && self.members.iter().any(|q| partners(p, q.id)) {
            return 52;
        }
        0
    }

    /// Approach from the open side beside the pillow, instead of both
    /// partners converging on the foot and climbing through each other.
    /// A wall against one side still permits entry from the end.
    pub(super) fn bedside(&self, bed: Item, slot: u8, goals: &mut Vec<Spot>) {
        if !double(bed) {
            return;
        }
        let [dx, dz] = direction(bed.turn);
        let dir = glam::vec2(dx as f32, dz as f32);
        let side = glam::vec2(dir.y, -dir.x) * if slot == 0 { -1. } else { 1. };
        let at = bed.center();
        let distance = bed.product.spec().size[0] as f32 * 0.25;
        let score = |p: Spot| {
            let v = p.point() - at;
            let along = v.dot(dir);
            let across = v.dot(side);
            if across >= distance {
                0
            } else if across >= 0. && along > 0. {
                1
            } else if along > 0. {
                2
            } else {
                3
            }
        };
        if let Some(priority) = goals.iter().copied().map(score).min() {
            goals.retain(|&p| score(p) == priority);
        }
    }
}
