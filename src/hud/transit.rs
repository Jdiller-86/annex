//! A non-modal planner. A draft never alters the city, its budget or its map
//! layers until the player applies it. The normal camera remains available.
mod editor;
mod map;
#[cfg(test)]
mod tests;

use super::*;
use crate::transit::{COLORS, Level, Line, MAX_LINES, Mode, Path};

const WIDTH: f32 = 344.;
const ROWS: usize = 4;

#[derive(Default)]
pub(crate) struct LineEditor {
    selected: Option<usize>,
    draft: Option<Draft>,
    page: usize,
    stop: usize,
    confirm: bool,
    pub typing: bool,
}

struct Draft {
    line: Line,
    path: Result<Path, &'static str>,
}

fn color(line: &Line) -> Color {
    let [r, g, b] = line.color_rgb();
    Color::from_rgb(r, g, b)
}

fn length(m: f32) -> String {
    if m < 1000. {
        format!("{m:.0} m")
    } else {
        format!("{:.2} km", m / 1000.)
    }
}

fn name(p: &Painter, r: Rect, title: &str, size: f32) {
    let mut job = egui::text::LayoutJob::simple_singleline(
        title.to_owned(),
        FontId::proportional(size),
        PAPER,
    );
    job.wrap.max_width = r.width();
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let label = p.layout_job(job);
    p.galley(
        r.left_center() - vec2(0., label.size().y * 0.5),
        label,
        PAPER,
    );
}

// Keep the navigation marks visible when the HUD is scaled below one pixel per point.
fn arrow(ui: &mut Ui, r: Rect, next: bool, hint: &str) -> bool {
    let hit = button_response(ui, r, "", false, MINT);
    let dx = if next { 2.5 } else { -2.5 };
    let center = r.center();
    let stroke = Stroke::new(2., if hit.hovered() { PAPER } else { SOFT });
    for dy in [-5., 5.] {
        ui.painter()
            .line_segment([center + vec2(-dx, dy), center + vec2(dx, 0.)], stroke);
    }
    hit.on_hover_text(hint).clicked()
}

fn metrics(p: &Painter, x: f32, y: f32, items: [(&str, String, Color); 3]) {
    p.rect_filled(rect(x, y, 312., 54.), 7, BACK);
    for (i, (title, value, color)) in items.into_iter().enumerate() {
        let start = x + i as f32 * 104.;
        if i != 0 {
            line(p, pos2(start, y + 9.), pos2(start, y + 45.), LINE);
        }
        label(p, start + 10., y + 16., title, 11.5, SOFT);
        label(
            p,
            start + 10.,
            y + 36.,
            &value,
            if value.len() > 9 { 13. } else { 16. },
            color,
        );
    }
}

fn badge(p: &Painter, center: Pos2, mode: Mode, color: Color) {
    marker(p, center, mode, color, false);
}

fn marker(p: &Painter, center: Pos2, mode: Mode, color: Color, outlined: bool) {
    let (bg, fg, edge) = if outlined {
        (INK, color, Stroke::new(1.5, color))
    } else {
        (color, INK, Stroke::NONE)
    };
    match mode {
        Mode::Bus => {
            p.circle(center, 11., bg, edge);
        }
        Mode::Metro => {
            p.rect(
                Rect::from_center_size(center, vec2(22., 22.)),
                5,
                bg,
                edge,
                StrokeKind::Middle,
            );
        }
    }
    text(
        p,
        center,
        Align2::CENTER_CENTER,
        if mode == Mode::Bus { "B" } else { "M" },
        14.,
        fg,
    );
}

impl Game {
    /// Prioritize broken routes, then the largest group left at the stops.
    /// A deliberately paused service should never demand the player's attention.
    pub(super) fn line_alert(&self) -> Option<(usize, String, &'static str, Color)> {
        let runs = &self.simulation.network.lines.runs;
        let (id, run) = runs
            .iter()
            .enumerate()
            .filter(|(i, run)| {
                self.city.transit_lines[*i].level != Level::Paused
                    && (run.path.is_err() || run.left >= 0.5)
            })
            .max_by_key(|(_, run)| (run.path.is_err(), run.left.round() as u32))?;
        let route = &self.city.transit_lines[id];
        let mode = route.mode.name();
        if run.path.is_err() {
            return Some((
                id,
                format!("{mode} route interrupted"),
                "Find the missing connection.",
                RED,
            ));
        }
        let hint = if route.level == Level::Frequent {
            "Consider a parallel line."
        } else {
            "Try more frequent departures."
        };
        Some((
            id,
            format!(
                "{mode}   ·   {} left behind",
                number(run.left.round() as u32)
            ),
            hint,
            AMBER,
        ))
    }

    pub(super) fn focus_line_alert(&mut self, id: usize) {
        self.toggle_pane(Pane::Transit);
        let mut editor = LineEditor::default();
        editor.select(id);
        editor.fit_line(self);
        self.tools.lines = editor;
    }

    pub(super) fn inspect_stop(&mut self, ui: &mut Ui, site: usize) {
        let p = ui.painter().clone();
        let net = &self.simulation.network;
        let mut lines = self
            .city
            .transit_lines
            .iter()
            .enumerate()
            .filter_map(|(id, line)| line.stops.iter().position(|&s| s == site).map(|n| (id, n)));
        let first = lines.next();
        let linked = net.sites[site].is_some();
        line(&p, pos2(34., 264.), pos2(286., 264.), LINE);
        let paired = net.site_active(site);
        let title = if let Some((id, n)) = first {
            let route = &self.city.transit_lines[id];
            let run = &net.lines.runs[id];
            badge(&p, pos2(45., 286.), route.mode, color(route));
            let title = rect(64., 275., 126., 22.);
            name(&p, title, &route.name, 15.);
            ui.interact(title, ui.scope_id().with("stop-line"), Sense::hover())
                .on_hover_text(&route.name);
            let others = lines.count();
            let status = if run.path.is_err() {
                "Interrupted".into()
            } else if others > 0 {
                format!("{} lines at stop", others + 1)
            } else if run.cost == 0 {
                "Paused".into()
            } else {
                format!("{} board/h", number(run.calls[n].board.round() as u32))
            };
            label(
                &p,
                34.,
                312.,
                format!("Stop {}  ·  {status}", n + 1),
                13.,
                SOFT,
            );
            "View line"
        } else {
            let (status, tip) = if paired {
                ("Automatic service", "Paired stops")
            } else if linked {
                ("No service", "Add a second stop")
            } else {
                ("No service", "Restore road access")
            };
            label(&p, 34., 285., status, 15., PAPER);
            label(&p, 34., 310., tip, 13., SOFT);
            if paired {
                "Plan line"
            } else if linked {
                "Add stop"
            } else {
                "All lines"
            }
        };
        if button(ui, rect(196., 277., 90., 39.), title, false, MINT) {
            if first.is_none() && linked && !paired {
                self.tools.choose(Tool::Place(self.city.sites[site].kind));
                self.tools.pane = Pane::None;
                self.tell("Add a second stop on the same network   ·   T for lines");
                return;
            }
            self.toggle_pane(Pane::Transit);
            let mut editor = LineEditor::default();
            if let Some((id, n)) = first {
                editor.select(id);
                editor.stop = n;
                editor.fit_line(self, ui);
            } else if linked {
                let mode = if self.city.sites[site].kind == Service::Bus {
                    Mode::Bus
                } else {
                    Mode::Metro
                };
                editor.start(self, mode);
                editor.add_stop(self, site);
                editor.fit_stops(self, ui);
            }
            self.tools.lines = editor;
        }
    }

    pub(super) fn transit_panel(&mut self, ui: &mut Ui, w: f32, y: f32) -> String {
        let mut editor = std::mem::take(&mut self.tools.lines);
        let x = w - WIDTH;
        self.card(ui, rect(x - 16., y, WIDTH, 426.));
        editor.show(self, ui, x, y);
        if self.tools.pane != Pane::Transit {
            return self.inspect_hint();
        }
        let hint = if let Some(d) = &editor.draft {
            if d.line.mode == Mode::Bus {
                "Click B stops in order   ·   Buses take the fastest route".into()
            } else {
                "Click M entrances in order   ·   Metro runs direct".into()
            }
        } else if self.overlay == Layer::Traffic {
            format!(
                "Mean {}   ·   Peak {}   ·   Red streets exceed capacity",
                percent(self.simulation.stats.average_traffic),
                percent(self.simulation.stats.peak_traffic)
            )
        } else if self.overlay == Layer::Transit {
            "Green shows strong coverage   ·   Red shows gaps".into()
        } else if editor.selected.is_some() {
            "Select a numbered stop   ·   Esc to return to all lines".into()
        } else {
            "Select a line or click a stop to start planning   ·   T to close".into()
        };
        self.tools.lines = editor;
        hint
    }
}

impl LineEditor {
    pub fn back(&mut self) -> bool {
        self.typing = false;
        if std::mem::take(&mut self.confirm) {
            return true;
        }
        self.stop = 0;
        self.draft.take().is_some() || self.selected.take().is_some()
    }

    fn select(&mut self, id: usize) {
        self.selected = Some(id);
        self.confirm = false;
        self.stop = 0;
        self.page = id / ROWS;
    }

    fn show(&mut self, game: &mut Game, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        let title = match &self.draft {
            Some(d) => format!(
                "{} {} line",
                if self.selected.is_some() {
                    "Edit"
                } else {
                    "New"
                },
                if d.line.mode == Mode::Bus {
                    "bus"
                } else {
                    "metro"
                }
            ),
            None => "Transit lines".into(),
        };
        label(&p, x, y + 25., title, 18., PAPER);
        let detail = self.selected.is_some() && self.draft.is_none();
        let action = if detail {
            "‹  All lines"
        } else if self.draft.is_some() {
            "Fit stops"
        } else {
            "Find stops"
        };
        if button(ui, rect(x + 182., y + 10., 91., 29.), action, false, MINT) {
            if detail {
                self.selected = None;
                self.confirm = false;
            } else {
                self.fit_stops(game, ui);
            }
        }
        if button(ui, rect(x + 280., y + 10., 32., 29.), "×", false, MINT) {
            game.toggle_pane(Pane::Transit);
            return;
        }
        for (i, (title, layer)) in [
            ("City", Layer::None),
            ("Coverage", Layer::Transit),
            ("Traffic", Layer::Traffic),
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                ui,
                rect(x + 106. * i as f32, y + 47., 100., 30.),
                title,
                game.overlay == layer,
                MINT,
            ) {
                game.overlay = layer;
            }
        }
        self.typing = false;
        if self.draft.is_some() {
            self.edit(game, ui, x, y);
        } else if let Some(id) = self.selected {
            self.detail(game, ui, x, y, id);
        } else {
            self.list(game, ui, x, y);
        }
    }

    fn list(&mut self, game: &mut Game, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        let net = &game.simulation.network;
        let runs = &net.lines.runs;
        let total = runs.len();
        let mut built = 0;
        let mut upkeep = 0;
        let mut connected = [0; 2];
        let mut auto = [0; 2];
        for (i, site) in game.city.sites.iter().enumerate() {
            if site.kind.transit() {
                let mode = usize::from(site.kind == Service::Metro);
                built += 1;
                upkeep += site.kind.upkeep();
                connected[mode] += usize::from(net.sites[i].is_some());
                auto[mode] += usize::from(net.site_active(i) && !net.lines.claimed(i));
            }
        }
        if total == 0 {
            let linked = connected[0] + connected[1];
            metrics(
                &p,
                x,
                y + 88.,
                [
                    ("STOPS BUILT", number(built), PAPER),
                    (
                        "CONNECTED",
                        linked.to_string(),
                        if linked == built as usize {
                            MINT
                        } else {
                            AMBER
                        },
                    ),
                    ("UPKEEP / MO", money(upkeep), PAPER),
                ],
            );
            label(&p, x, y + 164., "Automatic service", 16., PAPER);
            for (i, mode) in [Mode::Bus, Mode::Metro].into_iter().enumerate() {
                let row = y + 198. + 37. * i as f32;
                badge(&p, pos2(x + 12., row), mode, map::mode_color(mode));
                label(
                    &p,
                    x + 35.,
                    row,
                    format!(
                        "{} stops   ·   {} m walk",
                        mode.name(),
                        mode.service().radius()
                    ),
                    14.,
                    PAPER,
                );
                text(
                    &p,
                    pos2(x + 311., row),
                    Align2::RIGHT_CENTER,
                    format!("{} active", auto[i]),
                    14.,
                    MINT,
                );
            }
            line(&p, pos2(x, y + 259.), pos2(x + 312., y + 259.), LINE);
            for (i, note) in [
                "Pairs on connected roads run automatically.",
                "Plan a line between homes and jobs to choose",
                "the stop order and how often vehicles run.",
            ]
            .into_iter()
            .enumerate()
            {
                label(&p, x, y + 281. + 20. * i as f32, note, 14., SOFT);
            }
        } else {
            let active = runs.iter().filter(|r| r.cost > 0).count();
            let riders: f32 = runs.iter().map(|r| r.riders).sum();
            metrics(
                &p,
                x,
                y + 88.,
                [
                    ("RUNNING", format!("{active} / {total}"), PAPER),
                    ("PEAK RIDERS", number(riders.round() as u32), MINT),
                    ("LINES / MO", money(net.lines.cost()), PAPER),
                ],
            );
            let pages = total.div_ceil(ROWS);
            self.page = self.page.min(pages - 1);
            let heading = if pages > 1 {
                format!("YOUR LINES    {}/{}", self.page + 1, pages)
            } else {
                "YOUR LINES".into()
            };
            label(&p, x, y + 160., heading, 12., SOFT);
            if pages > 1 {
                for (n, hint) in ["Previous page", "Next page"].into_iter().enumerate() {
                    if arrow(
                        ui,
                        rect(x + 241. + 37. * n as f32, y + 147., 34., 25.),
                        n == 1,
                        hint,
                    ) {
                        self.page = (self.page + if n == 0 { pages - 1 } else { 1 }) % pages;
                    }
                }
            }
            let first = self.page * ROWS;
            for (i, run) in runs.iter().enumerate().skip(first).take(ROWS) {
                let line = &game.city.transit_lines[i];
                let at = y + 176. + (i - first) as f32 * 43.;
                let r = rect(x, at, 312., 40.);
                let hit = ui.interact(r, ui.scope_id().with(("line", i)), Sense::click());
                p.rect_filled(r, 6, if hit.hovered() { LINE } else { BACK });
                badge(&p, pos2(x + 19., at + 20.), line.mode, color(line));
                name(&p, rect(x + 40., at + 2., 170., 18.), &line.name, 14.);
                label(
                    &p,
                    x + 40.,
                    at + 29.,
                    format!("{} stops   ·   {}", line.stops.len(), line.level.label()),
                    12.,
                    SOFT,
                );
                let crowded = run.left >= 0.5;
                let (status, tint) = if run.path.is_err() {
                    ("No route".into(), RED)
                } else if run.cost == 0 {
                    ("Paused".into(), SOFT)
                } else {
                    (
                        format!("{}/h", number(run.riders.round() as u32)),
                        if crowded { AMBER } else { MINT },
                    )
                };
                text(
                    &p,
                    pos2(x + 286., at + if crowded { 11. } else { 20. }),
                    Align2::RIGHT_CENTER,
                    status,
                    14.,
                    tint,
                );
                if crowded {
                    text(
                        &p,
                        pos2(x + 286., at + 29.),
                        Align2::RIGHT_CENTER,
                        "Crowded",
                        12.,
                        AMBER,
                    );
                }
                label(&p, x + 296., at + 19., "›", 17., SOFT);
                show_focus(&p, r, &hit);
                if hit
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(&line.name)
                    .clicked()
                {
                    self.select(i);
                    self.fit_line(game, ui);
                    return;
                }
            }
        }
        if total >= MAX_LINES {
            label(
                &p,
                x,
                y + 370.,
                "32 lines planned. Remove one to add more.",
                14.,
                AMBER,
            );
        } else {
            for (i, mode) in [Mode::Bus, Mode::Metro].into_iter().enumerate() {
                let title = match (mode, connected[i] < 2) {
                    (Mode::Bus, true) => "Build bus stops",
                    (Mode::Metro, true) => "Build metro",
                    (Mode::Bus, false) => "+ Bus line",
                    (Mode::Metro, false) => "+ Metro line",
                };
                if button(
                    ui,
                    rect(x + i as f32 * 160., y + 353., 152., 34.),
                    title,
                    true,
                    MINT,
                ) {
                    if connected[i] < 2 {
                        game.tools.choose(Tool::Place(mode.service()));
                        game.tell("Build two stops on connected roads   ·   T to plan service");
                    } else {
                        self.start(game, mode);
                        self.fit_stops(game, ui);
                    }
                    return;
                }
            }
        }
        label(
            &p,
            x,
            y + 405.,
            if total == 0 {
                "Your lines take over only the stops you select.".into()
            } else {
                format!(
                    "Automatic stops   ·   {} bus   ·   {} metro",
                    auto[0], auto[1]
                )
            },
            13.,
            SOFT,
        );
    }
}

#[test]
fn service_alert_opens_the_route_in_need_and_respects_pauses() {
    use crate::{game::Options, play::Start};
    let mut game = Game::new(&Options {
        preset: Start::Crossroads,
        ..Options::parse()
    });
    let (id, title, _, _) = game.line_alert().unwrap();
    assert_eq!(game.city.transit_lines[id].name, "Market Line");
    assert!(title.contains("Metro"));
    game.focus_line_alert(id);
    assert_eq!(game.tools.lines.selected, Some(id));
    assert_eq!(game.tools.pane, Pane::Transit);

    // An unserved route takes priority over a capacity warning.
    game.simulation.network.lines.runs[2].path = Err("Street disconnected");
    assert_eq!(game.line_alert().unwrap().0, 2);
    game.city.transit_lines[2].level = Level::Paused;
    assert_eq!(game.line_alert().unwrap().0, id);
    for run in &mut game.simulation.network.lines.runs {
        run.left = 0.3;
    }
    assert!(game.line_alert().is_none());
}
