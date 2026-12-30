//! Look at the face, the other person or the thing being made.
//! When Close-up starts during a walk, wait until arrival before reframing.
use super::*;
use crate::{camera::Camera, life::draw::Subject};

/// Keep looking the same way through gestures and route corners.
/// Each new activity can set one new angle, unless the user took over.
#[derive(Clone, Copy)]
pub(super) struct Shot {
    mark: Option<(Id, u64, Act)>,
    current: Vec2,
    target: Vec2,
}

impl Shot {
    pub(super) fn resume(camera: Camera) -> Self {
        let current = vec2(camera.yaw, camera.pitch);
        Self {
            mark: None,
            current,
            target: current,
        }
    }
    fn mark(p: &Person, q: Option<Subject>) -> Option<(Id, u64, Act)> {
        let t = p.task.as_ref()?;
        (t.started
            && !t.away()
            && t.elapsed > 0
            && q.is_some_and(|v| v.id == p.id && v.engaged >= 0.999))
        .then_some((p.id, t.began, t.order.act))
    }
    pub fn start(f: &Household, subject: Option<Subject>) -> Self {
        let p = f.active();
        let aim = subject.filter(|q| q.id == p.id);
        let front = aim.map_or(
            -f.house.frame.yaw - p.facing as f32 * std::f32::consts::FRAC_PI_2,
            |q| q.front,
        );
        let doing = p.task.as_ref().filter(|t| t.started).map(|t| t.order);
        let speaking =
            f.companion(p.id).is_some() || doing.is_some_and(|order| order.together().is_some());
        let (yaw, pitch) = if aim.is_some_and(|q| q.lying) {
            (1.05, 0.91)
        } else if speaking {
            let scene = doing
                .map(|o| o.act)
                .or_else(|| f.companion(p.id)?.task.as_ref().map(|t| t.order.act));
            match scene {
                Some(Act::Propose) => (1.68, 0.215),
                Some(Act::Hug) => (1.16, 0.474),
                Some(Act::Gift) => (1.19, 0.30),
                _ => (1.40, 0.11),
            }
        } else {
            match doing.map(|v| v.act) {
                Some(Act::Paint) => (2.25, 0.38),
                Some(Act::Craft)
                    if doing
                        .and_then(|o| o.on())
                        .and_then(|id| f.house.item(id))
                        .is_some_and(|v| v.form() == catalogue::Form::Machine) =>
                {
                    (2.39, 0.83)
                }
                Some(Act::Craft) => (1.84, 0.57),
                Some(Act::Call) => (1.02, 0.29),
                Some(Act::Drink) => (-0.42, 0.29),
                Some(Act::Snack | Act::Takeaway | Act::Share) => (0.53, 0.395),
                _ if aim.is_some_and(|q| q.work.is_some()) => (0.53, 0.29),
                _ => (0.19, 0.11),
            }
        };
        let target = vec2(front + yaw, pitch);
        Self {
            target,
            current: target,
            mark: Self::mark(p, subject),
        }
    }
    fn turn(&mut self, dt: f32) {
        let mut step = self.target - self.current;
        step.x = step.x.sin().atan2(step.x.cos());
        // Keep the horizon still while walking and use the short arc
        // when the new direction crosses the north bearing.
        self.current += step.clamp_length_max(dt.clamp(0., 0.1) * 2.15);
    }
    pub fn apply(self, goal: &mut Camera) {
        goal.yaw = self.current.x;
        goal.pitch = self.current.y;
    }
}
impl Game {
    pub(crate) fn follow_activity(&mut self, dt: f32) {
        let Some(mut shot) = self.life.desk.shot.take() else {
            return;
        };
        if !self.life.desk.follow
            || self.life.view.roof
            || self.orbit
            || self.goal.distance > 4.5
            || shot.current != vec2(self.goal.yaw, self.goal.pitch)
        {
            // Wheel, orbit or keyboard input belongs to the player.
            return;
        }
        let Some(f) = self.life.family() else { return };
        let q = self.life.view.subject;
        let mark = Shot::mark(f.active(), q);
        if mark != shot.mark {
            shot.mark = mark;
            if mark.is_some() {
                shot.target = Shot::start(f, q).target;
            } else {
                shot.target = shot.current;
            }
        }
        shot.turn(dt);
        shot.apply(&mut self.goal);
        self.life.desk.shot = Some(shot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_view_uses_short_arc_and_respects_the_players_orbit() {
        let mut shot = Shot {
            mark: None,
            current: vec2(3.05, 0.25),
            target: vec2(-3.05, 0.79),
        };
        let start = shot.current;
        shot.turn(1. / 60.);
        assert!(shot.current.x > start.x && shot.current.distance(start) < 0.036);
        for _ in 0..60 {
            shot.turn(1. / 60.);
        }
        assert!((shot.current.x - 3.233185).abs() < 0.0001);
        assert_eq!(shot.current.y, 0.79);
        let mut g = crate::life::tests::town();
        let mut d = Desk::default();
        d.run(&mut g, Command::Portrait).unwrap();
        let angle = g.goal.yaw + 0.4;
        g.life.desk = d;
        g.goal.yaw = angle;
        g.follow_activity(1. / 60.);
        assert!(g.life.desk.shot.is_none());
        assert!(g.life.desk.follow);
        assert_eq!(g.goal.yaw, angle);
    }
}
