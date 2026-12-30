//! How the view answers the player's hands. Keys push the camera, which picks
//! up speed and coasts to a stop. The mouse holds the map itself, so a drag is
//! exact, and a map let go while moving glides on for a moment.
use super::*;
use crate::{
    road::Roads,
    settings::Settings,
    tools::{Pane, Tool},
    tutorial::Act,
};
use std::collections::HashSet;
use winit::keyboard::KeyCode;

/// How quickly keys bring the view up to speed, per second.
const PUSH: f32 = 11.;
/// How quickly a map let go comes to rest, per second.
const FRICTION: f32 = 4.6;
/// Mouse travel, in points, which turns a right click into a drag.
const SLACK: f32 = 4.;
/// Width of the strip which scrolls the map, in points.
const EDGE: f32 = 3.;

#[derive(Default)]
pub(crate) struct Motion {
    /// Speed from the keys: right and forward, turn, tilt and zoom.
    push: [f32; 5],
    /// Ground speed of the held map, in metres per second.
    glide: Vec2,
    /// How far the mouse has carried the map since the last frame.
    carried: Vec2,
    /// Travel since the right button went down.
    swing: f32,
    /// The view to return to from the region map.
    before_map: Option<Camera>,
}

impl Motion {
    /// Stop at once, for a cut to another view.
    pub fn halt(&mut self) {
        let before_map = self.before_map;
        *self = Self {
            before_map,
            ..Default::default()
        };
    }
}

fn wish(keys: &HashSet<KeyCode>) -> [f32; 5] {
    use KeyCode::*;
    let key = |list: &[KeyCode]| f32::from(list.iter().any(|k| keys.contains(k)));
    // Letters with Ctrl or Cmd are commands, never movement.
    if key(&[ControlLeft, ControlRight, SuperLeft, SuperRight]) > 0. {
        return [0.; 5];
    }
    let way = vec2(
        key(&[KeyD, ArrowRight]) - key(&[KeyA, ArrowLeft]),
        key(&[KeyW, ArrowUp]) - key(&[KeyS, ArrowDown]),
    )
    .normalize_or_zero()
        * (1. + key(&[ShiftLeft, ShiftRight]) * 1.4);
    [
        way.x,
        way.y,
        key(&[KeyE]) - key(&[KeyQ]),
        key(&[PageUp]) - key(&[PageDown]),
        key(&[Equal, NumpadAdd]) - key(&[Minus, NumpadSubtract]),
    ]
}

/// A close view of the whole town, whatever its shape. Places far outside,
/// such as a lone power plant, do not pull the camera away from it.
fn framing(roads: &Roads, lots: impl Iterator<Item = Vec2>, yaw: f32) -> Option<Camera> {
    let mut points: Vec<Vec2> = lots.collect();
    if points.len() < 4 {
        points = roads.edges.iter().flat_map(|e| roads.ends(*e)).collect();
    }
    if points.is_empty() {
        return None;
    }
    let mut span = |along: Vec2| {
        points.sort_by(|a, b| a.dot(along).total_cmp(&b.dot(along)));
        let cut = points.len() / 25;
        [
            points[cut].dot(along),
            points[points.len() - 1 - cut].dot(along),
        ]
    };
    let (s, c) = yaw.sin_cos();
    let (right, up) = (vec2(c, -s), vec2(s, c));
    let ([west, east], [north, south]) = (span(right), span(up));
    let mut camera = Camera {
        focus: right * (west + east) * 0.5 + up * (north + south) * 0.5,
        yaw,
        pitch: 0.82,
        distance: ((east - west) * 0.72)
            .max((south - north) * 1.05)
            .clamp(360., 9000.)
            + 90.,
    };
    // The bar covers the foot of the window, so sit a little lower.
    camera.focus += up * camera.distance * 0.06;
    camera.clamp();
    Some(camera)
}

impl Game {
    /// Speeds from the settings: moving, turning and zooming.
    fn pace(&self) -> [f32; 3] {
        let Settings {
            move_speed,
            turn_speed,
            zoom_speed,
            ..
        } = self.settings;
        [move_speed, turn_speed, zoom_speed].map(|v| v as f32 / 100.)
    }

    /// Advance the view by one frame. The result only depends on the time
    /// which has passed, not on the number of frames.
    pub(crate) fn steer(&mut self, dt: f32) {
        let [walk, turn, zoom] = self.pace();
        let mut wish = wish(&self.keys);
        if let Some(edge) = self.edge_push() {
            wish[0] += edge.x;
            wish[1] += edge.y;
        }
        let fade = (-PUSH * dt).exp();
        let mut step = [0.; 5];
        for ((speed, wish), step) in self.motion.push.iter_mut().zip(wish).zip(&mut step) {
            // The exact path of a speed which closes in on another.
            *step = wish * dt + (*speed - wish) * (1. - fade) / PUSH;
            *speed = wish + (*speed - wish) * fade;
            if wish == 0. && speed.abs() < 0.002 {
                *speed = 0.;
            }
        }
        let [x, y, yaw, pitch, closer] = step;
        if x != 0. || y != 0. {
            let share = vec2(x, y) * walk;
            self.goal.pan(share * (self.goal.distance * 0.72 + 4.));
            self.tutorial.travelled(share.length());
            self.motion.glide = Vec2::ZERO;
        }
        if yaw != 0. || pitch != 0. {
            self.goal.yaw += yaw * 1.45 * turn;
            self.goal.pitch += pitch * 1.05 * turn;
            if self.motion.push[2].abs().max(self.motion.push[3].abs()) > 0.5 {
                self.tutorial.note(Act::Turned);
            }
        }
        if closer != 0. {
            self.goal.distance *= (-closer * 1.7 * zoom).exp();
            self.tutorial.note(Act::Zoomed);
        }
        self.glide(dt);
        #[cfg(feature = "households")]
        if self.life.playing() {
            self.bound_home(x != 0. || y != 0. || self.pan);
            self.follow_activity(dt);
        }
        self.goal.clamp();
        self.camera.ease(&self.goal, dt);
    }

    fn glide(&mut self, dt: f32) {
        let carried = std::mem::take(&mut self.motion.carried);
        if self.pan {
            // Judge the speed over the last tenth of a second, so that a map
            // held still before it is let go stays where it is.
            let speed = carried / dt.max(0.0001);
            self.motion.glide += (speed - self.motion.glide) * (1. - (-22. * dt).exp());
            return;
        }
        let limit = self.goal.distance * 2.6;
        let speed = self.motion.glide.clamp_length_max(limit);
        if speed.length() < self.goal.distance * 0.012 {
            self.motion.glide = Vec2::ZERO;
            return;
        }
        let fade = (-FRICTION * dt).exp();
        self.shift(speed * (1. - fade) / FRICTION);
        self.motion.glide = speed * fade;
    }

    /// Move the view and its goal together, without any lag between them.
    fn shift(&mut self, by: Vec2) {
        self.goal.focus += by;
        self.camera.focus += by;
        self.goal.clamp();
        self.camera.clamp();
    }

    /// Direction from the edge of the window which the cursor touches.
    fn edge_push(&self) -> Option<Vec2> {
        if !self.settings.edge_scroll || self.cursor == Vec2::NEG_ONE || self.pan || self.orbit {
            return None;
        }
        let size = self.window;
        let margin = EDGE * self.tools.pixels.max(1.);
        let side = |v: f32, size: f32| {
            if v <= margin {
                -1.
            } else if v >= size - 1. - margin {
                1.
            } else {
                0.
            }
        };
        let push = vec2(
            side(self.cursor.x, size[0] as f32),
            -side(self.cursor.y, size[1] as f32),
        );
        (push != Vec2::ZERO).then(|| push.normalize())
    }

    /// The mouse holds the ground under the cursor.
    pub(crate) fn drag_map(&mut self, from: Vec2, to: Vec2, size: [u32; 2]) {
        let grip = |p| self.camera.grip(self, p, size);
        let share = grip(from) - grip(to);
        let before = self.camera.focus;
        let mut moved = self.camera;
        moved.pan(share * self.camera.distance);
        let by = moved.focus - before;
        self.shift(by);
        self.motion.carried += by;
        self.tutorial.travelled(share.length());
    }

    pub(crate) fn swing_view(&mut self, delta: Vec2) {
        let before = self.motion.swing;
        self.motion.swing += delta.length();
        if self.motion.swing < SLACK {
            return;
        }
        // Nothing jumps when the drag passes the threshold.
        let delta = if before < SLACK {
            delta * ((self.motion.swing - SLACK) / delta.length().max(0.001))
        } else {
            delta
        };
        let turn = self.pace()[1];
        for camera in [&mut self.goal, &mut self.camera] {
            camera.yaw -= delta.x * 0.005 * turn;
            camera.pitch += delta.y * 0.004 * turn;
            camera.clamp();
        }
        if self.motion.swing > 40. {
            self.tutorial.note(Act::Turned);
        }
    }

    pub(crate) fn hold_map(&mut self, down: bool) {
        self.pan = down;
        if down {
            self.motion.halt();
        }
    }

    /// The right button turns the view while it moves. A plain click takes
    /// back one thing: the stroke, then the tool, then the selection.
    pub(crate) fn right_button(&mut self, down: bool) {
        if down {
            self.orbit = true;
            self.motion.swing = 0.;
            return;
        }
        if std::mem::take(&mut self.orbit) && self.motion.swing < SLACK {
            self.step_back();
        }
    }

    fn step_back(&mut self) {
        #[cfg(feature = "households")]
        if self.household_back() {
            return;
        }
        if self.tools.drag.is_some() || self.tools.curve.is_some() {
            self.tools.cancel();
        } else if self.tools.pane == Pane::Transit {
            self.tools.lines.back();
        } else if self.tools.current != Tool::Inspect {
            self.pick_tool(Tool::Inspect);
        } else {
            self.tools.selected = None;
            self.tools.problem = None;
            self.problems.open = None;
        }
    }

    /// Show the player's own city, as the Home key does.
    pub(crate) fn go_home(&mut self) {
        self.motion.halt();
        let lots = self
            .city
            .lots
            .iter()
            .map(|l| l.parcel.pos)
            .chain(self.city.sites.iter().map(|s| s.parcel.pos));
        self.goal = framing(&self.city.roads, lots, self.goal.yaw).unwrap_or_default();
    }

    /// Rise to the region map, or return from it to where the player was.
    pub(crate) fn toggle_region(&mut self) {
        self.motion.halt();
        let map = Camera::map();
        if self.goal == map
            && let Some(view) = self.motion.before_map.take()
        {
            self.goal = view;
        } else {
            self.motion.before_map = Some(self.goal);
            self.goal = map;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Options;

    const SIZE: [u32; 2] = [1366, 768];

    fn game() -> Game {
        let mut game = Game::new(&Options::parse());
        game.tools.choose(Tool::Inspect);
        game
    }

    #[test]
    fn keys_pick_up_speed_and_coast_the_same_at_any_frame_rate() {
        let travel = |fps: u32| {
            let mut game = game();
            game.speed = 0;
            let start = game.goal;
            let run = |game: &mut Game, seconds: f32| {
                for _ in 0..(seconds * fps as f32) as u32 {
                    game.tick(1. / fps as f64);
                }
            };
            game.keys.insert(KeyCode::KeyD);
            game.tick(1. / 240.);
            let first = game.goal.focus.distance(start.focus) * 240.;
            run(&mut game, 1.);
            let before = game.goal.focus;
            game.tick(1. / 240.);
            let cruise = game.goal.focus.distance(before) * 240.;
            assert!(first < cruise * 0.1, "{first} {cruise}");
            game.keys.clear();
            let released = game.goal.focus;
            run(&mut game, 1.);
            assert!(game.goal.focus.distance(released) > 1.);
            let rest = game.goal.focus;
            run(&mut game, 0.5);
            assert!(game.goal.focus.distance(rest) < 0.01, "it comes to rest");
            assert!(game.camera.focus.distance(game.goal.focus) < 0.5);
            game.goal.focus.distance(start.focus)
        };
        let (slow, fast) = (travel(30), travel(240));
        assert!((slow / fast - 1.).abs() < 0.02, "{slow} {fast}");
    }

    #[test]
    fn a_dragged_map_stays_under_the_cursor_and_glides_when_let_go() {
        let mut game = game();
        game.goal.pitch = 1.3;
        game.goal.distance = 700.;
        game.camera = game.goal;
        game.motion(vec2(683., 300.), SIZE);
        let hit = game.cursor_world(SIZE).unwrap();
        game.hold_map(true);
        for i in 1..=20 {
            game.motion(vec2(683. + 6. * i as f32, 300. + 2. * i as f32), SIZE);
            game.tick(1. / 120.);
            let now = game.cursor_world(SIZE).unwrap();
            assert!(now.distance(hit) < 12., "{i}: {now} {hit}");
        }
        let free = game.goal.focus;
        game.hold_map(false);
        for _ in 0..240 {
            game.tick(1. / 120.);
        }
        let glide = game.goal.focus.distance(free);
        assert!((10.0..400.).contains(&glide), "{glide}");
        // A map held still for a moment stays where it was put.
        game.hold_map(true);
        game.motion(vec2(500., 300.), SIZE);
        for _ in 0..60 {
            game.tick(1. / 120.);
        }
        let held = game.goal.focus;
        game.hold_map(false);
        game.tick(0.1);
        assert!(game.goal.focus.distance(held) < 1.);
    }

    #[test]
    fn a_right_click_steps_back_and_a_right_drag_only_turns() {
        use crate::{road::RoadKind, tools::Tool::*};
        let mut game = game();
        game.tools.choose(Road(RoadKind::Street));
        game.motion(vec2(600., 300.), SIZE);
        let yaw = game.goal.yaw;
        game.right_button(true);
        game.motion(vec2(700., 300.), SIZE);
        game.right_button(false);
        assert!(game.goal.yaw != yaw);
        assert_eq!(game.tools.current, Road(RoadKind::Street));
        let yaw = game.goal.yaw;
        game.tools.drag = Some(Vec2::ZERO);
        for tool in [Road(RoadKind::Street), Inspect] {
            game.right_button(true);
            game.motion(game.cursor + vec2(1., 0.), SIZE);
            game.right_button(false);
            assert!(game.tools.drag.is_none());
            assert_eq!(game.tools.current, tool);
        }
        assert_eq!(game.goal.yaw, yaw, "a click never nudges the view");
    }

    #[test]
    fn home_frames_the_city_and_the_region_map_leads_back() {
        let mut game = game();
        game.go_home();
        assert_eq!(game.goal, Camera::default());
        game.city = crate::play::starter(&game.land).unwrap();
        game.rebuild();
        for yaw in [0., 0.9, 2.4] {
            game.goal.yaw = yaw;
            game.go_home();
            game.camera = game.goal;
            let view = game.view(SIZE);
            let seen = game
                .city
                .lots
                .iter()
                .filter(|l| view.visible(game.land.ground(l.parcel.pos), 0.))
                .count();
            assert!(seen * 10 >= game.city.lots.len() * 9, "{yaw}: {seen}");
        }
        let home = game.goal;
        game.toggle_region();
        assert_eq!(game.goal, Camera::map());
        game.toggle_region();
        assert_eq!(game.goal, home);
    }

    #[test]
    fn the_window_edge_scrolls_only_when_asked() {
        let mut game = game();
        game.window = SIZE;
        game.cursor = vec2(1., 300.);
        let start = game.goal.focus;
        game.tick(0.2);
        assert_eq!(game.goal.focus, start);
        game.settings.edge_scroll = true;
        game.tick(0.2);
        assert!(game.goal.focus != start);
    }
}
