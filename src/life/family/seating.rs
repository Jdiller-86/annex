//! A seat belongs to an activity for its entire duration. A chair placed
//! against a table is still useful even if its front is not walkable.
use super::*;
use crate::life::house::direction;
use action::Seat;

fn wants_seat(form: Form, act: Act) -> bool {
    use Form::*;
    match form {
        Television | Projector => matches!(act, Act::Watch | Act::Game),
        Table | RoundTable | Desk | Console | Computer | Laptop | Piano | Chess | Cards => {
            matches!(
                act,
                Act::Eat
                    | Act::Read
                    | Act::Write
                    | Act::Learn
                    | Act::Homework
                    | Act::Think
                    | Act::Code
                    | Act::Contract
                    | Act::Game
                    | Act::Practice
            )
        }
        _ => false,
    }
}

pub(in crate::life) fn fits_seat(target: Item, chair: Item, act: Act, nav: &Routes) -> bool {
    let (Some(a), Some(b)) = (target.at, chair.at) else {
        return false;
    };
    if !wants_seat(target.form(), act)
        || !chair.form().seat()
        || chair.condition == 0
        || a.level != b.level
        || nav.spaces.at(a) != nav.spaces.at(b)
        || nav.near(chair.id).is_empty()
    {
        return false;
    }
    let [dx, dz] = direction(chair.turn);
    let facing = glam::vec2(dx as f32, dz as f32);
    let delta = target.center() - chair.center();
    let along = facing.dot(delta);
    let across = facing.perp_dot(delta).abs();
    if matches!(target.form(), Form::Television | Form::Projector) {
        (1.1..6.).contains(&along) && across < along * 0.73 && (chair.turn + 2) % 4 == target.turn
    } else {
        let [w, d] = target.size();
        let (depth, width) = if dx == 0 { (d, w) } else { (w, d) };
        let gap = along - depth as f32 * 0.25;
        let half = chair.product.spec().size[1] as f32 * 0.25;
        (half - 0.01..=half + 0.28).contains(&gap)
            && across <= width as f32 * 0.25
            && matches!(chair.form(), Form::Chair | Form::Stool)
            && (!matches!(
                target.form(),
                Form::Computer | Form::Laptop | Form::Desk | Form::Piano
            ) || (chair.turn + 2) % 4 == target.turn)
    }
}

impl Household {
    pub(super) fn seating(&self, idx: usize, target: Item, act: Act) -> Option<Seat> {
        if !wants_seat(target.form(), act) {
            return None;
        }
        let from = self.members[idx].at;
        self.house
            .items
            .iter()
            .filter(|&&item| fits_seat(target, item, act, &self.nav))
            .filter_map(|&item| {
                let slot = self.free_slot(idx, item)?;
                let walk = self
                    .nav
                    .near(item.id)
                    .iter()
                    .map(|s| from.distance(*s))
                    .min()?;
                let score = (walk, item.id);
                Some((score, Seat { id: item.id, slot }))
            })
            .min_by_key(|a| a.0)
            .map(|a| a.1)
    }
}
