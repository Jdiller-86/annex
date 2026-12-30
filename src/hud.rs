//! Screen-space controls. Every opaque panel also blocks construction input.
mod angles;
mod career;
mod climate;
mod diagnostics;
mod districts;
pub(crate) mod dock;
mod icons;
mod interchange;
mod lessons;
mod maps;
pub(crate) mod meeting;
mod panels;
mod pin;
pub(crate) mod problems;
mod region;
mod shell;
mod survey;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod theme;
mod transit;
mod trends;
use crate::{
    city::{SERVICES, Service},
    city::{ZONES, Zone},
    game::Game,
    overlay::Layer,
    road::{RoadKind, Stroke as Mode},
    tools::Pane,
    tools::Sweep,
    tools::Tool,
};
use diagnostics::{counted, percent};
use dock::SIDE;
use egui::{
    Align2, Color32 as Color, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};
use icons::{Icon, tab};
pub use shell::{Menu, Shell};
pub use survey::Survey;
use theme::*;
pub(crate) use transit::LineEditor;
pub(crate) use trends::Chart;

/// The player's interface size, stored beside egui's own state.
pub const INTERFACE: &str = "annex-interface";

/// Keep the stacked inspector and construction tools on screen even on
/// high-DPI desktops and in a small window. Mouse projection stays physical.
pub fn fit(ctx: &egui::Context, size: [u32; 2], native: f32) -> f32 {
    let [w, h] = size.map(|s| s.max(1) as f32);
    let available = (w / 1130.).min(h / 755.);
    let preferred = native.max((h / 1200.).clamp(1., 2.));
    let choice: f32 = ctx
        .data(|d| d.get_temp(egui::Id::unique(INTERFACE)))
        .unwrap_or(1.);
    let pixels = (preferred * choice).min(available).max(0.4);
    ctx.options_mut(|opt| {
        opt.zoom_with_keyboard = false;
        opt.zoom_factor = pixels / native;
    });
    pixels
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn text(p: &Painter, at: Pos2, align: Align2, s: impl ToString, size: f32, color: Color) {
    p.text(at, align, s.to_string(), FontId::proportional(size), color);
}
fn label(p: &Painter, x: f32, y: f32, s: impl ToString, size: f32, color: Color) {
    text(p, pos2(x, y), Align2::LEFT_CENTER, s, size, color);
}
fn zone_color(z: Zone) -> Color {
    let [r, g, b] = z.color();
    Color::from_rgb(r, g, b)
}
fn line(p: &Painter, a: Pos2, b: Pos2, color: Color) {
    p.line_segment([a, b], Stroke::new(1., color));
}

fn show_focus(p: &Painter, r: Rect, response: &egui::Response) {
    if response.has_focus() {
        p.rect_stroke(r.expand(1.), 0, Stroke::new(2., PAPER), StrokeKind::Outside);
    }
}

fn button(ui: &mut Ui, r: Rect, title: &str, active: bool, tint: Color) -> bool {
    button_response(ui, r, title, active, tint).clicked()
}

fn button_response(ui: &mut Ui, r: Rect, title: &str, active: bool, tint: Color) -> egui::Response {
    let res = ui.interact(
        r,
        ui.scope_id().with((title, r.min.x as i32, r.min.y as i32)),
        Sense::click(),
    );
    let hovered = res.hovered();
    let (face, fg) = if active {
        (tint, INK)
    } else if tint == RED {
        (if hovered { HOVER } else { FACE }, RED)
    } else {
        (if hovered { HOVER } else { FACE }, PAPER)
    };
    let p = ui.painter();
    plate(p, r, face, active || res.is_pointer_button_down_on());
    text(p, r.center(), Align2::CENTER_CENTER, title, 14., fg);
    show_focus(p, r, &res);
    res.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn number(value: u32) -> String {
    money(value as i64)[1..].into()
}

pub fn money(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut s = String::from(if value < 0 { "−$" } else { "$" });
    for (i, c) in digits.chars().enumerate() {
        if i != 0 && (digits.len() - i).is_multiple_of(3) {
            s.push(',');
        }
        s.push(c);
    }
    s
}

// Leave room for Population even in a long-running city. The Treasury
// tooltip always includes the exact figure.
fn treasury(value: i64) -> String {
    let amount = value.unsigned_abs();
    for (unit, suffix) in [
        (1_000_000_000_000_u64, "T"),
        (1_000_000_000, "B"),
        (1_000_000, "M"),
    ] {
        if amount >= unit.max(100_000_000) {
            let sign = if value < 0 { "−" } else { "" };
            return format!("{sign}${:.2}{suffix}", amount as f64 / unit as f64);
        }
    }
    money(value)
}

/// "1 plot for homes" or "12 plots for homes", for messages about zoning.
pub fn plots(count: usize, kind: &str) -> String {
    let s = if count == 1 { "" } else { "s" };
    format!("{count} plot{s} for {}", kind.to_lowercase())
}

impl Game {
    fn card(&mut self, ui: &Ui, r: Rect) {
        self.tools.blocks.push(r);
        panel(ui.painter(), r);
    }
    pub(crate) fn date(&self) -> String {
        let calendar = self.calendar();
        let month = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ][crate::climate::month(calendar.index)];
        format!("{} {month}  Y{}", calendar.day(), calendar.year())
    }
    pub fn interface(&mut self, ui: &mut Ui) {
        install(ui.ctx());
        let screen = ui.max_rect();
        let (w, h) = (screen.width(), screen.height());
        self.tools.blocks.clear();
        self.tools.pixels = ui.ctx().pixels_per_point();
        if self.slots.exit != crate::save::ExitState::Playing {
            self.close_dialog(ui, screen);
            return;
        }
        if self.slots.replacement.is_some() {
            self.replace_dialog(ui, screen);
            return;
        }
        if self.slots.draft.is_some() {
            self.map_setup(ui, screen);
            return;
        }
        if let Some(level) = self.slots.award {
            self.celebrate(ui, screen, level);
            return;
        }
        if self.slots.meeting.is_some() {
            self.council_screen(ui, screen);
            return;
        }
        if self.slots.menu.is_some() {
            self.menu(ui, screen);
            return;
        }
        #[cfg(feature = "households")]
        if self.household_interface(ui) {
            return;
        }
        if self.tools.pane == Pane::Transit
            || (self.overlay == Layer::Transit && !self.city.transit_lines.is_empty())
        {
            self.transit_map(ui, screen);
        }
        let p = ui.painter().clone();
        if self.tools.pane == Pane::Region {
            self.trade_routes(&p, screen);
        }
        self.dock_bar(ui);
        if self.hud {
            self.card(ui, rect(w - SIDE, 0., SIDE, 78.));
            well(&p, rect(w - 284., 6., 278., 66.));
            text(
                &p,
                pos2(w - 14., 21.),
                Align2::RIGHT_CENTER,
                format!("F4  {}", self.counts.pacing.label()),
                12.,
                SOFT,
            );
            label(
                &p,
                w - 273.,
                21.,
                format!("{:.0} FPS     {:.2} ms", self.fps, 1000. / self.fps.max(1.)),
                17.,
                GOOD,
            );
            label(
                &p,
                w - 273.,
                44.,
                format!(
                    "{} draws    {} active chunks",
                    self.counts.draws, self.counts.chunks
                ),
                13.,
                PAPER,
            );
            label(
                &p,
                w - 273.,
                62.,
                format!(
                    "{} instances    {} triangles",
                    self.counts.instances, self.counts.triangles
                ),
                13.,
                SOFT,
            );
        }

        let inspection = self.panels(ui, w, h);
        self.mini_map(ui, h);
        if self.tools.pane == Pane::Districts {
            self.district_labels(ui);
        }
        let tool = self.tools.current;
        let dock = self.dock(ui);
        let mut bottom = dock.top();
        match tool {
            Tool::Road(_) | Tool::Junction(_) => self.road_menu(ui, tool),
            Tool::Zone(_) | Tool::Unzone => self.zone_menu(ui, tool),
            Tool::Place(k) => self.service_menu(ui, k),
            Tool::Remove | Tool::Inspect => {}
        }
        let menu = !matches!(tool, Tool::Remove | Tool::Inspect);
        if menu {
            bottom -= dock::TRAY;
        }
        let hint = match tool {
            Tool::Remove => "Click a building, plot or road to remove it".into(),
            _ if menu => String::new(),
            // The lesson already says what to do.
            _ if self.tutorial.active() && self.overlay == Layer::None => {
                inspection.unwrap_or_default()
            }
            _ => inspection.unwrap_or_else(|| self.inspect_hint()),
        };
        let fresh = self.seconds < self.tools.message_until;
        let message = fresh
            && (self.tools.drag.is_none() || self.tools.pane == Pane::Transit)
            && self.tools.curve.is_none();
        let file_error = self.tools.file_error && fresh;
        // A build tool reports beside the cursor, where the player looks.
        let tagged = self.cursor != glam::Vec2::NEG_ONE
            && (menu || tool == Tool::Remove)
            && self.tools.pane != Pane::Transit
            && self.tools.pane != Pane::Districts
            && !self.tools.blocks_world(self.cursor);
        if tagged {
            self.angle_guides(ui);
            self.cursor_tag(ui);
        }
        let (hint, color) = if file_error {
            (self.tools.message.as_str(), RED)
        } else if message {
            (self.tools.message.as_str(), GOOD)
        } else {
            match &self.tools.feedback {
                Some(_) if tagged => (hint.as_str(), PAPER),
                Some(Err(msg)) => (*msg, RED),
                Some(Ok(text)) => (text.as_str(), GOOD),
                None => (hint.as_str(), PAPER),
            }
        };
        let mut job = egui::text::LayoutJob::default();
        job.append(
            hint,
            0.,
            egui::TextFormat::simple(FontId::proportional(14.), color),
        );
        // The message sits on the bar, between the map and any open panel.
        let lo = 8.
            + if self.tools.selected.is_some() {
                dock::ADVISOR
            } else if self.tools.pane == Pane::Districts && !self.city.districts.is_empty() {
                districts::LIST
            } else if self.survey.expanded {
                dock::MAP.x
            } else {
                0.
            };
        let hi = w - self.side() - 8.;
        job.wrap.max_width = (hi - lo - 28.).clamp(100., 800.);
        job.wrap.max_rows = 2;
        if !hint.is_empty() {
            self.slip_line(ui, job, [lo, hi], dock.centre(), bottom);
        }
        self.lesson_signs(ui, screen);
        self.notice(ui, w);
        self.problem_pin(ui, screen);
        self.border_signs(ui, screen);
        self.provider_markers(ui, screen);
        self.problem_markers(ui, screen);
    }

    /// The line of text which sits on the bar or on the open menu.
    fn slip_line(
        &mut self,
        ui: &mut Ui,
        job: egui::text::LayoutJob,
        [lo, hi]: [f32; 2],
        centre: f32,
        bottom: f32,
    ) {
        let p = ui.painter().clone();
        let galley = p.layout_job(job);
        let size = galley.size() + vec2(28., 12.);
        let x = (centre - size.x * 0.5).clamp(lo, (hi - size.x).max(lo));
        let r = Rect::from_min_max(
            pos2(x, bottom - size.y).round(),
            pos2((x + size.x).round(), bottom),
        );
        self.tools.blocks.push(r);
        if galley.elided {
            ui.interact(r, ui.scope_id().with("full-hint"), Sense::hover())
                .on_hover_text(galley.text());
        }
        slip(&p, r);
        p.galley(r.min + vec2(14., 6.), galley, PAPER);
    }

    /// Price, size or the reason why not, on a tag beside the cursor.
    fn cursor_tag(&self, ui: &Ui) {
        let Some(feedback) = &self.tools.feedback else {
            return;
        };
        let (text, color) = match feedback {
            Ok(text) => (text.as_str(), PAPER),
            Err(text) => (*text, RED),
        };
        let mut job = egui::text::LayoutJob::default();
        for (i, part) in text.split("   ·   ").enumerate() {
            let money = part.starts_with('$');
            let format = egui::TextFormat::simple(
                FontId::proportional(if i == 0 { 15. } else { 13.5 }),
                match i {
                    _ if money => GOLD,
                    _ if part.starts_with("Lose cover") || part.starts_with("Leaves the old") => {
                        RED
                    }
                    _ if part.starts_with("Gain cover") => GOOD,
                    0 => color,
                    _ => SOFT,
                },
            );
            if i > 0 {
                job.append("\n", 0., format.clone());
            }
            job.append(part, 0., format);
        }
        job.wrap.max_width = 250.;
        let p = ui.ctx().layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("cursor-tag"),
        ));
        let galley = p.layout_job(job);
        let size = galley.size() + vec2(20., 12.);
        let at = pos2(
            self.cursor.x / self.tools.pixels,
            self.cursor.y / self.tools.pixels,
        );
        let screen = ui.max_rect();
        let floor = screen.bottom() - dock::DOCK - dock::TRAY - 4.;
        // Below and to the right, or on the other side near an edge.
        let x = if at.x + 22. + size.x > screen.right() - self.side() {
            at.x - 16. - size.x
        } else {
            at.x + 22.
        };
        let y = (at.y + 18.).min(floor - size.y).max(4.);
        let r = Rect::from_min_size(pos2(x, y).round(), size);
        slip(&p, r);
        p.rect_filled(
            rect(r.left(), r.top(), 3., r.height()),
            0,
            if feedback.is_ok() { GOLD } else { RED },
        );
        p.galley(r.min + vec2(11., 6.), galley, PAPER);
    }
}
