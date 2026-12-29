//! The tutorial card in the top left corner, the frame around the control it
//! talks about, and its signs over the map.
use super::*;
use crate::tutorial::{Act, Advice, LESSONS};
use dock::Spot;

const WIDTH: f32 = 318.;

impl Game {
    /// The lessons take the place of the ordinary advisor.
    pub(super) fn lesson_card(&mut self, ui: &mut Ui) {
        if !self.tutorial.active() {
            return;
        }
        let lesson = self.tutorial.lesson();
        let number = self.tutorial.number();
        let current = self.tutorial.current();
        // Share the column with the inspector or the map: keep to one step.
        let brief = self.tools.selected.is_some()
            || self.survey.expanded
            || matches!(self.tools.pane, Pane::Districts | Pane::Transit);
        let p = ui.painter().clone();
        let paragraph = |s: &str, size: f32, color: Color, width: f32| {
            p.layout(s.into(), FontId::proportional(size), color, width)
        };
        let why = (!brief).then(|| paragraph(lesson.why, 13.5, PAPER, WIDTH - 36.));
        let rows: Vec<_> = lesson
            .steps
            .iter()
            .enumerate()
            .filter(|(i, _)| !brief || current == Some(*i))
            .map(|(i, step)| {
                let done = self.tutorial.did(i);
                let on = current == Some(i);
                let color = if on {
                    GOLD
                } else if done {
                    GOOD
                } else {
                    SOFT
                };
                let count = self
                    .lesson_count(number, i)
                    .filter(|_| on)
                    .map(|[have, goal]| format!("{} / {goal}", have.min(goal)));
                let room = if count.is_some() { 130. } else { 66. };
                let text = paragraph(step.text, 14.5, color, WIDTH - room);
                let how = on.then(|| paragraph(step.how, 13., PAPER, WIDTH - 66.));
                (i, text, how, count)
            })
            .collect();
        let tall = |text: &std::sync::Arc<egui::Galley>,
                    how: &Option<std::sync::Arc<egui::Galley>>| {
            text.size().y + how.as_ref().map_or(0., |g| g.size().y + 3.) + 11.
        };
        let warning = self
            .lesson_warning()
            .map(|s| paragraph(s, 13., RED, WIDTH - 36.));
        let list: f32 = rows.iter().map(|(_, t, h, _)| tall(t, h)).sum();
        let mut y = 62.;
        let intro = why.as_ref().map_or(0., |g| g.size().y + 10.);
        let alarm = warning.as_ref().map_or(0., |g| g.size().y + 12.);
        let height = y + intro + list + alarm + 48.;
        let frame = rect(0., 0., WIDTH, height);
        self.card(ui, frame);
        title_bar(&p, frame, 31.);
        label(&p, 14., 17., "Tutorial", 14.5, PAPER);
        // One mark for every lesson, filled up to this one.
        for i in 0..LESSONS.len() {
            let r = rect(86. + i as f32 * 14., 12., 10., 10.);
            if i < number {
                tile(&p, r, GOOD);
            } else if i == number {
                tile(&p, r, GOLD);
            } else {
                p.rect_filled(r, 0, INK);
            }
        }
        text(
            &p,
            pos2(WIDTH - 42., 17.),
            Align2::RIGHT_CENTER,
            format!("{} of {}", number + 1, LESSONS.len()),
            12.5,
            SOFT,
        );
        let leave = button_response(ui, rect(WIDTH - 34., 5., 28., 23.), "×", false, GOLD);
        if leave
            .on_hover_text("Leave the tutorial. Help can start it again.")
            .clicked()
        {
            self.end_tutorial();
            return;
        }
        label(&p, 16., 47., lesson.title, 18., GOLD);
        if let Some(why) = why {
            p.galley(pos2(16., y), why, PAPER);
            y += intro;
        }
        if list > 0. {
            well(&p, rect(8., y - 1., WIDTH - 16., list + 1.));
        }
        for (i, text_line, how, count) in rows {
            let height = tall(&text_line, &how);
            let done = self.tutorial.did(i);
            let on = current == Some(i);
            if on {
                p.rect_filled(
                    rect(9., y, WIDTH - 18., height - 1.),
                    0,
                    Color::from_white_alpha(9),
                );
                p.rect_filled(rect(9., y, 3., height - 1.), 0, GOLD);
            }
            let mark = rect(20., y + 7., 15., 15.);
            if done {
                tile(&p, mark, GOOD);
                let c = mark.center();
                p.add(egui::Shape::line(
                    vec![c + vec2(-4., 0.), c + vec2(-1., 3.5), c + vec2(4.5, -3.5)],
                    Stroke::new(2., INK),
                ));
            } else {
                p.rect_stroke(
                    mark,
                    0,
                    Stroke::new(1.5, if on { GOLD } else { SOFT }),
                    StrokeKind::Inside,
                );
            }
            if let Some(count) = count {
                text(
                    &p,
                    pos2(WIDTH - 18., y + 14.),
                    Align2::RIGHT_CENTER,
                    count,
                    14.,
                    PAPER,
                );
            }
            let top = y + 5.;
            let drop = text_line.size().y;
            p.galley(pos2(44., top), text_line, PAPER);
            if let Some(how) = how {
                p.galley(pos2(44., top + drop + 2.), how, PAPER);
            }
            y += height;
        }
        if let Some(warning) = warning {
            p.galley(pos2(16., y + 8.), warning, RED);
        }
        let foot = height - 39.;
        if number > 0 && button(ui, rect(10., foot, 62., 30.), "‹ Back", false, GOLD) {
            self.previous_lesson();
        }
        let finished = current.is_none();
        let last = number + 1 == LESSONS.len();
        if !finished {
            let show = button_response(ui, rect(76., foot, 142., 30.), "Show me", false, GOLD);
            if show
                .on_hover_text("Pick the right tool and fly to a good place for it.")
                .clicked()
            {
                self.show_me();
            }
        }
        let next = match (finished, last) {
            (true, true) => "Finish",
            (true, false) => "Next lesson ›",
            _ => "Skip ›",
        };
        let r = if finished {
            rect(76., foot, WIDTH - 86., 30.)
        } else {
            rect(222., foot, WIDTH - 232., 30.)
        };
        if button(ui, r, next, finished, GOLD) {
            self.next_lesson();
        } else if finished {
            self.pulse(ui, r);
        }
    }

    /// A frame which breathes around a control.
    fn pulse(&self, ui: &Ui, r: Rect) {
        let p = ui.ctx().layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("lesson"),
        ));
        let t = 0.5 + 0.5 * (self.seconds * 4.4).sin();
        p.rect_stroke(
            r.expand(1. + 3. * t),
            0,
            Stroke::new(2.5, GOLD.gamma_multiply(0.55 + 0.45 * t)),
            StrokeKind::Outside,
        );
    }

    /// Point at the next control and name the suggested place on the map.
    pub(super) fn lesson_signs(&mut self, ui: &mut Ui, screen: Rect) {
        if !self.tutorial.active() {
            return;
        }
        let dock = self.dock(ui);
        let career = self.city.rank().is_some();
        let demand = dock.demand(career);
        if let Some(at) = ui.input(|i| i.pointer.hover_pos())
            && demand.iter().any(|r| r.contains(at))
        {
            self.tutorial.note(Act::ReadDemand);
        }
        if let Some(spot) = self.lesson_spot()
            && let Some(r) = self.spot_rect(ui, spot)
        {
            self.pulse(ui, r);
            if !matches!(spot, Spot::Next) {
                // An arrow above the control, moving toward it.
                let p = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::unique("lesson"),
                ));
                let bob = 4. * (self.seconds * 4.4).sin();
                let tip = r.center_top() - vec2(0., 9. - bob);
                p.add(egui::Shape::convex_polygon(
                    vec![tip, tip + vec2(-10., -13.), tip + vec2(10., -13.)],
                    GOLD,
                    Stroke::new(2., INK),
                ));
            }
        }
        if self.tools.drag.is_some() || self.tools.pane != Pane::None {
            return;
        }
        match self.lesson_place() {
            Some(Advice::Drag { from, to }) => {
                self.sign(ui, screen, from, "Press here");
                self.sign(ui, screen, to, "Let go here");
            }
            Some(advice @ Advice::Zone { zone, .. }) => {
                let text = format!("{} here", zone.name());
                self.sign(ui, screen, advice.centre(), &text);
            }
            Some(advice @ Advice::Site { kind, .. }) => {
                let text = format!("{} here", kind.name());
                self.sign(ui, screen, advice.centre(), &text);
            }
            None => {}
        }
    }

    fn spot_rect(&self, ui: &Ui, spot: Spot) -> Option<Rect> {
        let dock = self.dock(ui);
        match spot {
            Spot::Tool(name) => dock.control(name),
            Spot::Card(i) => self.tools.tray.find(0, i),
            Spot::Shape(i) => self.tools.tray.find(1, i),
            Spot::Speed(i) => Some(dock.speed(i)),
            Spot::Demand => {
                let [a, _, c] = dock.demand(self.city.rank().is_some());
                Some(a.union(c))
            }
            Spot::Menu => Some(dock.menu()),
            // The card frames its own button.
            Spot::Next => None,
        }
    }

    /// A small post with a name, standing at a place on the map.
    fn sign(&self, ui: &Ui, screen: Rect, at: glam::Vec2, title: &str) {
        let Some(mark) = self.map_point(screen, at) else {
            return;
        };
        let p = ui.painter();
        let galley = p.layout_no_wrap(title.into(), FontId::proportional(14.), INK);
        let size = galley.size() + vec2(18., 9.);
        let lift = 34. + 3. * (self.seconds * 4.4).sin();
        let r = Rect::from_center_size(mark - vec2(0., lift + size.y * 0.5), size);
        // Never cover a control, nor hide under one.
        if self
            .tools
            .blocks
            .iter()
            .any(|b| b.intersects(r) || b.contains(mark))
        {
            return;
        }
        p.line_segment([mark, r.center_bottom()], Stroke::new(4., INK));
        p.line_segment([mark, r.center_bottom()], Stroke::new(2., GOLD));
        p.circle(mark, 5., GOLD, Stroke::new(2., INK));
        p.rect_filled(r.expand(1.5), 0, INK);
        p.rect_filled(r, 0, GOLD);
        p.galley(r.min + vec2(9., 4.5), galley, INK);
    }
}
