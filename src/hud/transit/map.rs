//! Screen-space strokes stay legible above buildings and use the same
//! physical-pixel camera projection for drawing and picking.
use super::*;
use crate::{
    camera::{Camera, View},
    land::world,
    road::grade,
};
use glam::{Vec2, Vec4};

pub(super) fn mode_color(mode: Mode) -> Color {
    let [r, g, b] = COLORS[if mode == Mode::Bus { 0 } else { 2 }];
    Color::from_rgb(r, g, b)
}

// Illustrative shuttles follow the path using the traffic clock. A whole
// number of round trips per clock cycle keeps the wrap continuous.
pub(super) fn shuttles(line: &Line, length: f32, clock: f32) -> impl Iterator<Item = (f32, f32)> {
    let count = line.level.departures() / 3;
    let speed = if line.mode == Mode::Bus { 15. } else { 29. };
    let cycle = (2. * length / speed).clamp(16., 320.);
    let phase = clock * (1280. / cycle).round() / 1280.;
    (0..count).map(move |i| {
        let t = (phase + i as f32 / count as f32 + 0.11).fract() * 2.;
        (
            (1. - (t - 1.).abs()) * length,
            if t < 1. { 1. } else { -1. },
        )
    })
}

struct Map {
    view: View,
    screen: Rect,
}

impl Map {
    fn new(game: &Game, screen: Rect) -> Self {
        let size = (screen.size() * game.tools.pixels).round();
        Self {
            view: game.camera.view(&game.land, [size.x as u32, size.y as u32]),
            screen,
        }
    }

    fn clip_space(&self, game: &Game, p: Vec2) -> Vec4 {
        self.view.vp * world(p, grade(&game.land, p)).extend(1.)
    }

    fn project(&self, q: Vec4) -> Pos2 {
        self.screen.center() + self.screen.size() * vec2(q.x, -q.y) / (2. * q.w)
    }

    fn point(&self, game: &Game, p: Vec2) -> Option<Pos2> {
        let q = self.clip_space(game, p);
        (q.w > self.view.near).then(|| self.project(q))
    }

    // At street level a long line can cross the entire viewport with one
    // endpoint behind the camera. Clip the same segments for paint and pick.
    fn segment(&self, mut a: Vec4, mut b: Vec4) -> Option<[Pos2; 2]> {
        let near = self.view.near;
        match (a.w > near, b.w > near) {
            (false, false) => return None,
            (false, true) => a = a.lerp(b, (near - a.w) / (b.w - a.w)),
            (true, false) => b = b.lerp(a, (near - b.w) / (a.w - b.w)),
            (true, true) => {}
        }
        Some([self.project(a), self.project(b)])
    }

    fn marker(&self, game: &Game, i: usize) -> Option<Pos2> {
        let site = &game.city.sites[i];
        if !site.kind.transit()
            || game
                .tools
                .lines
                .draft
                .as_ref()
                .is_some_and(|d| d.line.mode.service() != site.kind)
        {
            return None;
        }
        self.point(game, site.parcel.pos)
            .filter(|p| self.screen.expand(14.).contains(*p))
    }

    fn entrance(&self, game: &Game, p: &Painter, i: usize, marker: Pos2, tint: Color) {
        // The line follows the road, while the stop is on one of its kerbs.
        if let Some(front) = self.point(game, game.city.sites[i].parcel.front)
            && front.distance_sq(marker) > 10_f32.powi(2)
        {
            p.line_segment([front, marker], Stroke::new(5., INK));
            p.line_segment([front, marker], Stroke::new(2.5, tint));
            p.circle(front, 3., tint, Stroke::new(1.5, INK));
        }
    }

    // A broken route has no drivable path. Show only the missing links
    // between stops so the player can locate the break without ghost buses.
    fn gaps(&self, game: &Game, p: &Painter, line: &Line) {
        let access = &game.simulation.network.sites;
        for pair in line.stops.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            if let (Some(a), Some(b)) = (access[from], access[to])
                && a.component == b.component
            {
                continue;
            }
            let at = |i: usize| self.clip_space(game, game.city.sites[i].parcel.pos);
            let Some([a, b]) = self.segment(at(from), at(to)) else {
                continue;
            };
            if !Rect::from_two_pos(a, b).intersects(self.screen) {
                continue;
            }
            let count = (a.distance(b) / 15.).ceil().clamp(1., 128.) as usize;
            let step = (b - a) / count as f32;
            for i in 0..count {
                let start = a + step * (i as f32 + 0.2);
                let ends = [start, start + step * 0.6];
                p.line_segment(ends, Stroke::new(6., INK));
                p.line_segment(ends, Stroke::new(3., RED));
            }
        }
    }

    fn pick_stop(&self, game: &Game, pos: Pos2) -> Option<usize> {
        let mut best = 16_f32.powi(2);
        let mut nearest = None;
        for i in 0..game.city.sites.len() {
            if let Some(p) = self.marker(game, i)
                && p.distance_sq(pos) < best
            {
                nearest = Some(i);
                best = p.distance_sq(pos);
            }
        }
        nearest
    }

    fn pick_line(&self, game: &Game, pos: Pos2) -> Option<usize> {
        let mut nearest = None;
        let mut best = 8.;
        for (i, run) in game.simulation.network.lines.runs.iter().enumerate() {
            let Ok(path) = &run.path else { continue };
            for pair in path.points.windows(2) {
                let Some([a, b]) = self.segment(
                    self.clip_space(game, pair[0]),
                    self.clip_space(game, pair[1]),
                ) else {
                    continue;
                };
                let t = ((pos - a).dot(b - a) / (b - a).length_sq().max(0.001)).clamp(0., 1.);
                let d = (a + (b - a) * t).distance(pos);
                if d <= best {
                    best = d;
                    nearest = Some(i);
                }
            }
        }
        nearest
    }

    fn stroke(
        &self,
        game: &Game,
        p: &Painter,
        points: impl Iterator<Item = Vec2>,
        width: f32,
        tint: Color,
    ) {
        let mut strip = Vec::new();
        let mut previous = None;
        let flush = |strip: &mut Vec<Pos2>| {
            if strip.len() > 1 {
                let points = std::mem::take(strip);
                p.add(egui::Shape::line(
                    points.clone(),
                    Stroke::new(width + 3., INK.gamma_multiply(0.9)),
                ));
                p.add(egui::Shape::line(points, Stroke::new(width, tint)));
            }
        };
        for point in points {
            let next = self.clip_space(game, point);
            if let Some([a, b]) = previous.and_then(|v| self.segment(v, next))
                && Rect::from_two_pos(a, b).intersects(self.screen.expand(6.))
            {
                if strip.is_empty() {
                    strip.push(a);
                }
                strip.push(b);
                if next.w <= self.view.near {
                    flush(&mut strip);
                }
            } else {
                flush(&mut strip);
            }
            previous = Some(next);
        }
        flush(&mut strip);
    }

    fn route(&self, game: &Game, p: &Painter, line: &Line, path: &Path, dim: bool, draft: bool) {
        let tint = if line.level == Level::Paused {
            SOFT
        } else {
            color(line)
        };
        let width = if dim {
            2.5
        } else if line.mode == Mode::Metro {
            6.
        } else {
            4.5
        };
        self.stroke(
            game,
            p,
            path.points.iter().copied(),
            width,
            if dim { tint.gamma_multiply(0.68) } else { tint },
        );
        if dim || draft {
            return;
        }
        for (d, direction) in shuttles(line, path.length(), game.traffic.clock) {
            let Some(center) = self
                .point(game, path.at(d))
                .filter(|q| self.screen.contains(*q))
            else {
                continue;
            };
            let [Some(a), Some(b)] = [d - 2., d + 2.].map(|s| self.point(game, path.at(s))) else {
                continue;
            };
            let dir = (b - a).normalized() * direction;
            let half = if line.mode == Mode::Bus { 6. } else { 9. };
            let ends = [center - dir * half, center + dir * half];
            p.line_segment(ends, Stroke::new(11., INK));
            p.line_segment(ends, Stroke::new(8., PAPER));
            p.line_segment([ends[0] + dir, ends[1] - dir * 3.], Stroke::new(4., tint));
            p.circle_filled(ends[1] - dir * 1.2, 1.6, INK);
        }
    }
}

impl Game {
    pub(crate) fn transit_mouse(&mut self, pressed: bool, size: [u32; 2]) {
        if pressed {
            self.tools.drag = Some(self.cursor);
            return;
        }
        let pixels = self.tools.pixels;
        if self
            .tools
            .drag
            .take()
            .is_none_or(|p| p.distance(self.cursor) > 7. * pixels)
        {
            return;
        }
        let map = Map::new(
            self,
            rect(0., 0., size[0] as f32 / pixels, size[1] as f32 / pixels),
        );
        let pos = pos2(self.cursor.x / pixels, self.cursor.y / pixels);
        let stop = map.pick_stop(self, pos);
        let mut editor = std::mem::take(&mut self.tools.lines);
        editor.confirm = false;
        if let Some(i) = stop {
            if editor.draft.is_some() {
                editor.add_stop(self, i);
            } else if let Some((id, ordinal)) = self
                .city
                .transit_lines
                .iter()
                .enumerate()
                .filter_map(|(id, l)| l.stops.iter().position(|&s| s == i).map(|n| (id, n)))
                .min_by_key(|&(id, _)| Some(id) != editor.selected)
            {
                editor.select(id);
                editor.stop = ordinal;
            } else if self.simulation.network.sites[i].is_some() {
                let mode = if self.city.sites[i].kind == Service::Bus {
                    Mode::Bus
                } else {
                    Mode::Metro
                };
                editor.start(self, mode);
                editor.add_stop(self, i);
            } else {
                self.tell("Connect this stop to a street first");
            }
        } else if editor.draft.is_none()
            && let Some(id) = map.pick_line(self, pos)
        {
            editor.select(id);
        }
        self.tools.lines = editor;
    }

    pub(in crate::hud) fn transit_map(&self, ui: &Ui, screen: Rect) {
        let map = Map::new(self, screen);
        let p = ui.painter();
        let editor = &self.tools.lines;
        let planning = self.tools.pane == Pane::Transit;
        let active = planning.then_some(editor.selected).flatten();
        let draft = planning.then_some(editor.draft.as_ref()).flatten();
        let spotlight = draft
            .map(|d| &d.line)
            .or_else(|| active.and_then(|id| self.city.transit_lines.get(id)));
        let routes = &self.simulation.network.lines;
        for (id, (line, run)) in self.city.transit_lines.iter().zip(&routes.runs).enumerate() {
            if Some(id) != active
                && let Ok(path) = &run.path
            {
                map.route(self, p, line, path, spotlight.is_some(), false);
            }
        }
        if let Some(line) = spotlight {
            if let Some(i) = line.stops.get(editor.stop)
                && planning
                && self.overlay == Layer::Transit
            {
                let pos = self.city.sites[*i].parcel.pos;
                let radius = line.mode.service().radius();
                let ring = (0..=64).map(|n| {
                    pos + radius * Vec2::from_angle(n as f32 * std::f32::consts::TAU / 64.)
                });
                map.stroke(self, p, ring, 1.6, PAPER);
            }
            let path = draft
                .map(|d| &d.path)
                .or_else(|| active.map(|i| &routes.runs[i].path));
            match path {
                Some(Ok(path)) => map.route(self, p, line, path, false, draft.is_some()),
                Some(Err(_)) => map.gaps(self, p, line),
                None => {}
            }
        }
        let net = &self.simulation.network;
        let cursor = pos2(
            self.cursor.x / self.tools.pixels,
            self.cursor.y / self.tools.pixels,
        );
        for (i, site) in self.city.sites.iter().enumerate() {
            if !planning && !routes.claimed(i) {
                continue;
            }
            let Some(pt) = map.marker(self, i) else {
                continue;
            };
            if spotlight.is_some_and(|line| line.stops.contains(&i)) {
                continue;
            }
            let mode = if site.kind == Service::Bus {
                Mode::Bus
            } else {
                Mode::Metro
            };
            let tint = if net.sites[i].is_none() {
                RED
            } else if let Some(id) = routes.first_line(i) {
                color(&self.city.transit_lines[id])
            } else {
                mode_color(mode)
            };
            if routes.claimed(i) {
                map.entrance(self, p, i, pt, tint);
            }
            let hot = planning && pt.distance_sq(cursor) <= 16_f32.powi(2);
            if hot {
                p.circle_stroke(pt, 16., Stroke::new(2., PAPER));
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if !planning || (spotlight.is_some() && draft.is_none() && !hot) {
                p.circle(pt, 5., tint, Stroke::new(2., INK));
            } else {
                if mode == Mode::Bus {
                    p.circle_filled(pt, 13., INK);
                } else {
                    p.rect_filled(Rect::from_center_size(pt, vec2(26., 26.)), 7, INK);
                }
                let available =
                    !hot && !routes.runs.is_empty() && !routes.claimed(i) && draft.is_none();
                marker(p, pt, mode, tint, available);
            }
        }
        if let Some(line) = spotlight {
            for (n, &i) in line.stops.iter().enumerate() {
                let Some(pt) = map.marker(self, i) else {
                    continue;
                };
                let tint = if net.sites[i].is_some() {
                    color(line)
                } else {
                    RED
                };
                map.entrance(self, p, i, pt, tint);
                p.circle(pt, 12.5, PAPER, Stroke::new(2.5, INK));
                p.circle_stroke(pt, 10., Stroke::new(3., tint));
                text(p, pt, Align2::CENTER_CENTER, n + 1, 13., INK);
                let hot = pt.distance_sq(cursor) <= 16_f32.powi(2);
                if hot {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if n == editor.stop || hot {
                    p.circle_stroke(pt, 16., Stroke::new(4., INK));
                    p.circle_stroke(pt, 16., Stroke::new(2., AMBER));
                }
            }
        }
    }
}

impl LineEditor {
    fn frame(
        goal: &mut Camera,
        ui: &Ui,
        minimap: bool,
        points: impl Iterator<Item = Vec2>,
    ) -> bool {
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = -lo;
        for p in points {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        if !lo.is_finite() {
            return false;
        }
        // Frame the usable map between the shortcuts, editor and bottom HUD.
        // Leave a margin for the numbered markers and their selection rings.
        let screen = ui.max_rect().size();
        let bottom = if minimap { 235. } else { 156. };
        let area = Rect::from_min_max(
            pos2(0., 132.),
            pos2(screen.x - WIDTH - 16., screen.y - bottom),
        )
        .shrink(32.);
        *goal = Camera {
            focus: (lo + hi) * 0.5,
            yaw: 0.,
            pitch: 1.38,
            distance: 390.,
        };
        // At this pitch the lower edge spans the least ground. Use its
        // horizontal limits for the entire route, even on tall windows.
        let size = [screen.x.round() as u32, screen.y.round() as u32];
        let offset = |p: Pos2| goal.pointer_offset(Vec2::new(p.x, p.y), size);
        let min = offset(area.left_bottom());
        let max = Vec2::new(offset(area.right_bottom()).x, offset(area.left_top()).y);
        goal.distance = goal.distance.max(((hi - lo) / (max - min)).max_element());
        goal.clamp();
        goal.pan(-(min + max) * 0.5 * goal.distance);
        true
    }

    pub(super) fn fit_stops(&self, game: &mut Game, ui: &Ui) {
        let points = game
            .city
            .sites
            .iter()
            .filter(|s| {
                s.kind.transit()
                    && self
                        .draft
                        .as_ref()
                        .is_none_or(|d| d.line.mode.service() == s.kind)
            })
            .map(|s| s.parcel.pos);
        if !Self::frame(&mut game.goal, ui, game.survey.expanded, points) {
            game.tell("Place bus stops or metro entrances along your roads");
        }
    }

    pub(super) fn fit_line(&self, game: &mut Game, ui: &Ui) {
        let Some(i) = self.selected else { return };
        let stops = game.city.transit_lines[i]
            .stops
            .iter()
            .map(|&i| game.city.sites[i].parcel.pos);
        let path = game.simulation.network.lines.runs[i]
            .path
            .iter()
            .flat_map(|p| p.points.iter().copied());
        Self::frame(&mut game.goal, ui, game.survey.expanded, stops.chain(path));
    }

    pub(super) fn locate(game: &mut Game, ui: &Ui, i: usize) {
        let p = game.city.sites[i].parcel.pos;
        Self::frame(&mut game.goal, ui, game.survey.expanded, std::iter::once(p));
    }
}
