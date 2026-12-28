//! Screen-space controls. Every opaque panel also blocks construction input.
mod career;
mod climate;
mod diagnostics;
mod districts;
mod interchange;
mod panels;
mod pin;
pub(crate) mod problems;
mod region;
mod shell;
mod survey;
#[cfg(test)]
mod tests;
mod transit;
mod trends;
use crate::{
    city::{SERVICES, Service},
    city::{ZONES, Zone},
    game::Game,
    overlay::Layer,
    road::{RoadKind, Stroke as Mode},
    tools::Pane,
    tools::Tool,
};
use diagnostics::{counted, percent};
use egui::{
    Align2, Color32 as Color, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};
pub use shell::{Menu, Shell};
pub use survey::Survey;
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

const PAPER: Color = Color::from_rgb(243, 247, 246);
const SOFT: Color = Color::from_rgb(168, 188, 199);
const INK: Color = Color::from_rgb(15, 28, 39);
const MINT: Color = Color::from_rgb(106, 229, 189);
const LINE: Color = Color::from_rgb(55, 73, 87);
const AMBER: Color = Color::from_rgb(252, 191, 94);
const RED: Color = Color::from_rgb(255, 133, 117);
const BACK: Color = Color::from_rgb(23, 38, 51);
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

fn panel(p: &Painter, r: Rect) {
    p.rect_filled(
        r.translate(vec2(0., 3.)).expand(1.),
        13,
        Color::from_black_alpha(42),
    );
    p.rect_filled(r, 12, Color::from_rgba_unmultiplied(15, 28, 39, 245));
    p.rect_stroke(r, 12, Stroke::new(1., LINE), StrokeKind::Inside);
}

fn show_focus(p: &Painter, r: Rect, response: &egui::Response) {
    if response.has_focus() {
        p.rect_stroke(r.expand(1.), 8, Stroke::new(2., AMBER), StrokeKind::Outside);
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
    let (fill, fg) = if active {
        (tint, INK)
    } else if tint == RED {
        (if res.hovered() { LINE } else { BACK }, RED)
    } else if res.hovered() {
        (LINE, PAPER)
    } else {
        (BACK, SOFT)
    };
    let p = ui.painter();
    p.rect_filled(r, 7, fill);
    text(p, r.center(), Align2::CENTER_CENTER, title, 14., fg);
    show_focus(p, r, &res);
    res.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[derive(Clone, Copy)]
enum Icon {
    Inspect,
    Road,
    Zone,
    Utilities,
    Civic,
    Transit,
    Remove,
    Undo,
}

fn icon(p: &Painter, c: Pos2, kind: Icon, fg: Color) {
    let point = |x, y| c + vec2(x, y);
    let stroke = Stroke::new(1.65, fg);
    let seg = |x, y, u, v| {
        p.line_segment([point(x, y), point(u, v)], stroke);
    };
    match kind {
        Icon::Inspect => {
            p.circle_stroke(point(-2., -2.), 6.8, stroke);
            seg(3., 3., 9., 9.);
        }
        Icon::Road => {
            seg(-5., -9., -9., 9.);
            seg(5., -9., 9., 9.);
            for i in [-8., -1., 6.] {
                seg(0., i, 0., i + 3.);
            }
        }
        Icon::Zone => {
            for i in [-9., 1.] {
                for j in [-9., 1.] {
                    p.rect_stroke(
                        Rect::from_min_size(point(i, j), vec2(8., 8.)),
                        1,
                        stroke,
                        StrokeKind::Inside,
                    );
                }
            }
            p.rect_filled(Rect::from_min_size(point(2., 2.), vec2(6., 6.)), 0, fg);
        }
        Icon::Utilities => {
            for (x, y, u, v) in [
                (2., -10., -7., 1.),
                (-7., 1., -1., 1.),
                (-1., 1., -3., 10.),
                (-3., 10., 7., -2.),
                (7., -2., 1., -2.),
                (1., -2., 2., -10.),
            ] {
                seg(x, y, u, v);
            }
        }
        Icon::Civic => {
            seg(-10., -4., 0., -10.);
            seg(0., -10., 10., -4.);
            seg(-10., -4., 10., -4.);
            for x in [-7., 0., 7.] {
                seg(x, -3., x, 6.);
            }
            seg(-10., 8., 10., 8.);
        }
        Icon::Transit => {
            p.rect_stroke(
                Rect::from_center_size(c - vec2(0., 1.), vec2(16., 16.)),
                4,
                stroke,
                StrokeKind::Inside,
            );
            seg(-7., -1., 7., -1.);
            seg(-6., 6., -6., 9.);
            seg(6., 6., 6., 9.);
            p.circle_filled(point(-4., 3.), 1.2, fg);
            p.circle_filled(point(4., 3.), 1.2, fg);
        }
        Icon::Remove => {
            seg(-9., -5., 9., -5.);
            seg(-3., -8., 3., -8.);
            seg(-6., -4., -5., 8.);
            seg(6., -4., 5., 8.);
            seg(-5., 8., 5., 8.);
            seg(-2., -1., -2., 5.);
            seg(2., -1., 2., 5.);
        }
        Icon::Undo => {
            seg(-8., -3., -2., -9.);
            seg(-8., -3., -2., 3.);
            seg(-8., -3., 2., -3.);
            seg(2., -3., 7., 1.);
            seg(7., 1., 7., 5.);
            seg(7., 5., 3., 8.);
            seg(3., 8., -3., 8.);
        }
    }
}

fn tab(ui: &mut Ui, r: Rect, title: &str, img: Icon, active: bool) -> bool {
    let res = ui.interact(r, ui.scope_id().with(("tab", title)), Sense::click());
    let p = ui.painter();
    let fg = if active {
        INK
    } else if res.hovered() {
        PAPER
    } else {
        SOFT
    };
    if active || res.hovered() {
        p.rect_filled(r, 8, if active { MINT } else { LINE });
    }
    icon(p, pos2(r.center().x, r.top() + 17.), img, fg);
    text(
        p,
        pos2(r.center().x, r.bottom() - 12.),
        Align2::CENTER_CENTER,
        title,
        13.5,
        fg,
    );
    show_focus(p, r, &res);
    res.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn number(value: u32) -> String {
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

impl Game {
    fn card(&mut self, ui: &Ui, r: Rect) {
        self.tools.blocks.push(r);
        panel(ui.painter(), r);
    }
    fn date(&self) -> String {
        let calendar = self.calendar();
        let month = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ][crate::climate::month(calendar.index)];
        format!("{} {month}  Y{}", calendar.day(), calendar.year())
    }
    pub fn interface(&mut self, ui: &mut Ui) {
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
        if self.slots.menu.is_some() {
            self.menu(ui, screen);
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
        self.card(ui, rect(16., 16., 556., 64.));
        let logo = pos2(36., 35.);
        let mint = Stroke::new(3.5, MINT);
        for (x, y, dx, dy) in crate::brand::STROKES {
            p.line_segment([logo + vec2(x, y), logo + vec2(dx, dy)], mint);
        }
        label(&p, 70., 48., "ANNEX", 21., PAPER);
        line(&p, pos2(151., 30.), pos2(151., 66.), LINE);
        label(&p, 168., 36., "TREASURY", 12., SOFT);
        label(
            &p,
            168.,
            57.,
            treasury(self.city.cash),
            18.,
            if self.city.cash < 0 { RED } else { MINT },
        );
        label(&p, 304., 36., "POPULATION", 12., SOFT);
        label(
            &p,
            304.,
            57.,
            number(self.simulation.stats.population()),
            18.,
            PAPER,
        );
        let net = self.simulation.stats.ledger.net();
        let income = format!(
            "Treasury    {}\nMonthly balance at current occupancy    {}\nOpen the budget",
            money(self.city.cash),
            money(net)
        );
        let people = format!(
            "{}    ·    {}\nOpen the city overview",
            counted(self.simulation.stats.jobs() as usize, "job"),
            counted(self.simulation.stats.developed, "developed plot")
        );
        for (left, width, pane, hint) in [
            (154., 137., Pane::Budget, income),
            (292., 113., Pane::City, people),
        ] {
            let hit = ui.interact(
                rect(left, 20., width, 56.),
                ui.scope_id().with(("summary", left as u32)),
                Sense::click(),
            );
            show_focus(&p, hit.rect, &hit);
            if hit
                .on_hover_text(hint)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.toggle_pane(pane);
            }
        }
        line(&p, pos2(407., 30.), pos2(407., 66.), LINE);
        for (i, &demand) in self.simulation.stats.rci.iter().enumerate() {
            let y = 32. + i as f32 * 16.;
            let col = zone_color(ZONES[i]);
            label(&p, 418., y, ["Homes", "Shops", "Industry"][i], 12.5, PAPER);
            p.rect_filled(rect(473., y - 3., 46., 6.), 3, LINE);
            let end = 496. + demand * 23.;
            p.rect_filled(rect(end.min(496.), y - 3., (end - 496.).abs(), 6.), 3, col);
            line(&p, pos2(496., y - 5.), pos2(496., y + 5.), PAPER);
            let change = (demand * 100.).round() as i32;
            let value = if change > 0 {
                format!("+{change}%")
            } else {
                format!("{change}%")
            };
            text(&p, pos2(562., y), Align2::RIGHT_CENTER, value, 12.5, col);
            let hint = if demand > 0.04 {
                "Demand for new lots"
            } else {
                match i {
                    0 => "Add jobs to attract more residents.",
                    1 => "Stores and offices need more local customers.",
                    _ => "Industry and farms need more local workers.",
                }
            };
            let name = ["Residential", "Commercial", "Industrial and agricultural"][i];
            let hit = ui.interact(
                rect(415., y - 8., 149., 16.),
                ui.scope_id().with(("demand", i)),
                Sense::click(),
            );
            show_focus(&p, hit.rect.shrink(1.), &hit);
            if hit
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!(
                    "{name} demand   {change:+}%\n{hint}{}\nClick to zone {}",
                    if self.city.taxes[i] > 9 {
                        "\nHigh tax rates also reduce demand."
                    } else {
                        ""
                    },
                    ZONES[i].name().to_lowercase()
                ))
                .clicked()
            {
                self.tools.choose(Tool::Zone(ZONES[i]));
                self.tools.pane = Pane::None;
                self.overlay = Layer::Zoning;
            }
        }
        let shortcuts = [
            ("City", Pane::City, 68.),
            ("Data maps", Pane::Data, 98.),
            ("Budget", Pane::Budget, 87.),
            ("Guide", Pane::Help, 76.),
            ("Districts", Pane::Districts, 88.),
            ("Region", Pane::Region, 79.),
            ("Climate", Pane::Climate, 86.),
            ("Lines", Pane::Transit, 67.),
        ];
        let bar_width = 7.
            + shortcuts
                .iter()
                .map(|&(_, _, width)| width + 5.)
                .sum::<f32>();
        self.card(ui, rect(16., 89., bar_width, 43.));
        let mut left = 22.;
        for (name, pane, width) in shortcuts {
            if button(
                ui,
                rect(left, 95., width, 31.),
                name,
                self.tools.pane == pane
                    || (pane == Pane::Budget && self.tools.pane == Pane::Trends),
                MINT,
            ) {
                self.toggle_pane(pane);
            }
            left += width + 5.;
        }
        self.card(ui, rect(w - 306., 16., 290., 64.));
        let paused = self.speed == 0;
        label(
            &p,
            w - 289.,
            36.,
            self.date(),
            12.5,
            if paused { AMBER } else { SOFT },
        );
        label(
            &p,
            w - 289.,
            57.,
            format!(
                "{:02}:{:02}",
                self.hour as u32,
                (self.hour.fract() * 60. + 1e-7).min(59.99) as u32
            ),
            18.,
            PAPER,
        );
        for (i, (name, s)) in [("II", 0), ("1×", 1), ("3×", 3), ("8×", 8)]
            .into_iter()
            .enumerate()
        {
            if button(
                ui,
                rect(w - 202. + i as f32 * 43., 30., 40., 36.),
                name,
                self.speed == s,
                MINT,
            ) {
                self.set_speed(s);
            }
        }
        self.rank_card(ui, w);
        if self.hud {
            self.card(ui, rect(w - 306., 90., 290., 78.));
            text(
                &p,
                pos2(w - 30., 111.),
                Align2::RIGHT_CENTER,
                format!("F4  {}", self.counts.pacing.label()),
                12.,
                SOFT,
            );
            label(
                &p,
                w - 289.,
                111.,
                format!("{:.0} FPS     {:.2} ms", self.fps, 1000. / self.fps.max(1.)),
                17.,
                MINT,
            );
            label(
                &p,
                w - 289.,
                134.,
                format!(
                    "{} draws    {} active chunks",
                    self.counts.draws, self.counts.chunks
                ),
                13.,
                PAPER,
            );
            label(
                &p,
                w - 289.,
                152.,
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
        self.problem_filter(ui, w, h);
        if self.tools.pane == Pane::Districts {
            self.district_labels(ui);
        }
        let active = self.tools.current;
        let tabs = [
            (
                "Inspect",
                Icon::Inspect,
                Tool::Inspect,
                active == Tool::Inspect && self.tools.pane != Pane::Transit,
            ),
            (
                "Roads",
                Icon::Road,
                Tool::Road(RoadKind::Street),
                matches!(active, Tool::Road(_) | Tool::Junction(_)),
            ),
            (
                "Zones",
                Icon::Zone,
                Tool::Zone(Zone::Housing),
                matches!(active, Tool::Zone(_)),
            ),
            (
                "Utilities",
                Icon::Utilities,
                Tool::Place(Service::Power),
                matches!(active,Tool::Place(k) if k.index()<3),
            ),
            (
                "Civic",
                Icon::Civic,
                Tool::Place(Service::School),
                matches!(active,Tool::Place(k) if (3..8).contains(&k.index())),
            ),
            (
                "Transit",
                Icon::Transit,
                Tool::Place(Service::Bus),
                self.tools.pane == Pane::Transit || matches!(active,Tool::Place(k) if k.transit()),
            ),
            ("Clear", Icon::Remove, Tool::Remove, active == Tool::Remove),
            ("Undo", Icon::Undo, Tool::Inspect, false),
        ];
        let span = 76.;
        let bar = span * tabs.len() as f32 + 12.;
        let x = (w - bar) * 0.5;
        self.card(ui, rect(x, h - 82., bar, 66.));
        for (i, (title, img, tool, on)) in tabs.into_iter().enumerate() {
            if tab(
                ui,
                rect(x + 8. + span * i as f32, h - 75., span - 4., 52.),
                title,
                img,
                on,
            ) {
                if title == "Undo" {
                    self.undo();
                } else {
                    self.pick_tool(tool);
                }
            }
        }
        let tool = self.tools.current;
        let mut bottom = h - 93.;
        let hint = match tool {
            Tool::Road(_) | Tool::Junction(_) => {
                let (kind, junction) = match tool {
                    Tool::Junction(design) => (RoadKind::Highway, Some(design)),
                    Tool::Road(kind) => (kind, None),
                    _ => unreachable!(),
                };
                bottom -= 50.;
                let x = (w - 632.) * 0.5;
                self.card(ui, rect(x, bottom, 632., 48.));
                for (i, road) in [RoadKind::Street, RoadKind::Avenue, RoadKind::Highway]
                    .into_iter()
                    .enumerate()
                {
                    let lock = self.city.tool_lock(Tool::Road(road));
                    if self.tool_button(
                        ui,
                        rect(x + 7. + i as f32 * 86., bottom + 7., 82., 34.),
                        road.name(),
                        road == kind,
                        MINT,
                        lock,
                    ) {
                        if junction.is_some() || (road == RoadKind::Avenue && kind != road) {
                            self.tools.stroke = Mode::Line;
                        }
                        self.tools.choose(Tool::Road(road));
                    }
                }
                for (i, (name, mode)) in [
                    ("Straight", Mode::Line),
                    ("Curve", Mode::Curve),
                    ("Blocks", Mode::Blocks),
                ]
                .into_iter()
                .enumerate()
                {
                    if button(
                        ui,
                        rect(x + 278. + i as f32 * 84., bottom + 7., 80., 34.),
                        name,
                        junction.is_none() && self.tools.stroke == mode,
                        MINT,
                    ) {
                        if junction.is_some() {
                            self.tools.choose(Tool::Road(kind));
                        } else {
                            self.tools.cancel();
                        }
                        self.tools.stroke = mode;
                    }
                }
                if button(
                    ui,
                    rect(x + 540., bottom + 7., 85., 34.),
                    "Grid  G",
                    self.tools.grid,
                    AMBER,
                ) {
                    self.tools.grid = !self.tools.grid;
                }
                if kind == RoadKind::Highway {
                    bottom -= 50.;
                    self.highway_junctions(ui, w, bottom, junction);
                }
                match (junction, self.tools.stroke) {
                    (Some(design), _) => interchange::description(design).into(),
                    (_, Mode::Line) if kind == RoadKind::Avenue => {
                        "Click a street to widen it   ·   Drag to build an avenue   ·   Hold Shift to draw freely".into()
                    }
                    (_, Mode::Line) if kind == RoadKind::Highway => {
                        "Drag to build a highway   ·   Lots and facilities need streets or avenues".into()
                    }
                    (_, Mode::Line) => format!("Drag to build from ${}/m   ·   Shift to draw freely   ·   Highway junctions  I   ·   Esc to inspect", kind.cost()),
                    (_, Mode::Blocks) if self.city.roads.edges.is_empty() => "Drag on level ground   ·   Aim for 5 × 6 blocks (640 × 576 m)".into(),
                    (_, Mode::Blocks) => "Drag a rectangle   ·   At least 72 × 64 m on level ground".into(),
                    (_, Mode::Curve) if self.tools.curve.is_some() => "Move to shape the bend   ·   Click to build   ·   Esc to cancel".into(),
                    (_, Mode::Curve) => "Drag between endpoints, then click to set the bend".into(),
                }
            }
            Tool::Zone(z) => {
                bottom -= 50.;
                let x = (w - 684.) * 0.5;
                self.card(ui, rect(x, bottom, 684., 48.));
                for (i, zone) in ZONES.into_iter().enumerate() {
                    if button(
                        ui,
                        rect(x + 7. + i as f32 * 109., bottom + 7., 105., 34.),
                        zone.name(),
                        zone == z,
                        zone_color(zone),
                    ) {
                        self.tools.choose(Tool::Zone(zone));
                    }
                }
                for (i, name) in ["Low", "Medium", "High"].into_iter().enumerate() {
                    let lock = self.city.density_lock(i as u8 + 1);
                    if self.tool_button(
                        ui,
                        rect(x + 458. + i as f32 * 74., bottom + 7., 70., 34.),
                        name,
                        self.tools.density == i as u8 + 1,
                        MINT,
                        lock,
                    ) {
                        self.tools.density = i as u8 + 1;
                    }
                }
                if z == Zone::Farm {
                    "Drag along a level street   ·   Farms need 67 m deep lots".into()
                } else {
                    match self.tools.density {
                        1 => "Click or drag beside streets   ·   Low keeps buildings small",
                        2 => "Drag beside streets   ·   Medium growth starts at 400 residents",
                        _ => "Drag beside streets   ·   High growth needs 9,500 residents and local services",
                    }.into()
                }
            }
            Tool::Remove => "Click a lot, facility or road segment to remove it".into(),
            Tool::Inspect => inspection.unwrap_or_else(|| self.inspect_hint()),
            Tool::Place(k) => {
                bottom -= 50.;
                let options = if k.index() < 3 {
                    &SERVICES[0..3]
                } else if k.transit() {
                    &SERVICES[8..10]
                } else {
                    &SERVICES[3..8]
                };
                let width = options.len() as f32 * 118. + 10. + if k.transit() { 86. } else { 0. };
                let x = (w - width) * 0.5;
                self.card(ui, rect(x, bottom, width, 48.));
                for (i, &kind) in options.iter().enumerate() {
                    let lock = self.city.tool_lock(Tool::Place(kind));
                    if self.tool_button(
                        ui,
                        rect(x + 7. + i as f32 * 118., bottom + 7., 114., 34.),
                        kind.name(),
                        kind == k,
                        MINT,
                        lock,
                    ) {
                        self.pick_tool(Tool::Place(kind));
                    }
                }
                if k.transit()
                    && button(
                        ui,
                        rect(x + 243., bottom + 7., 82., 34.),
                        "Lines  T",
                        false,
                        MINT,
                    )
                {
                    self.toggle_pane(Pane::Transit);
                }
                let advice = if let Some(Err(msg)) = self.tools.feedback.as_ref() {
                    msg.to_string()
                } else if k.transit() {
                    format!("{} m reach   ·   Pair on connected roads", k.radius())
                } else if let Some(cap) = k.capacity() {
                    format!("{} units on connected roads", number(cap))
                } else {
                    format!("Place beside a street   ·   {} m reach", k.radius())
                };
                format!(
                    "{}   ·   {} to build   ·   {}/mo   ·   {advice}",
                    k.name(),
                    money(k.price()),
                    money(k.upkeep())
                )
            }
        };
        let message = self.seconds < self.tools.message_until
            && (self.tools.drag.is_none() || self.tools.pane == Pane::Transit)
            && self.tools.curve.is_none();
        let placing = matches!(tool, Tool::Place(_));
        let quoting = (matches!(tool, Tool::Junction(_)) && self.tools.feedback.is_some())
            || (tool == Tool::Remove && matches!(self.tools.feedback, Some(Ok(_))));
        let file_error = self.tools.file_error && self.seconds < self.tools.message_until;
        let (hint, color) = if file_error {
            (self.tools.message.as_str(), RED)
        } else if message
            && !quoting
            && (!placing || (self.tools.feedback.is_none() && self.tools.problem.is_none()))
        {
            (self.tools.message.as_str(), MINT)
        } else {
            match &self.tools.feedback {
                Some(Err(_)) if placing => (hint.as_str(), RED),
                Some(Err(msg)) => (*msg, RED),
                Some(Ok(text)) => (text.as_str(), MINT),
                None => (hint.as_str(), PAPER),
            }
        };
        // Right after a successful placement the cursor is on occupied land.
        // Keep the receipt visible and distinguish it from the next preview.
        let mut job = egui::text::LayoutJob::default();
        let style = |color| egui::TextFormat::simple(FontId::proportional(14.), color);
        if placing
            && message
            && !file_error
            && self.tools.problem.is_none()
            && let Some(Err(reason)) = &self.tools.feedback
            && *reason != self.tools.message
        {
            job.append(&self.tools.message, 0., style(PAPER));
            job.append("    ·    Next placement    ", 0., style(SOFT));
            job.append(reason, 0., style(AMBER));
        } else {
            job.append(hint, 0., style(color));
        }
        // Even a long file error must leave the minimap and open panel usable.
        let margin = if self.tools.pane == Pane::Transit {
            358.
        } else if self.tools.pane == Pane::Districts
            || self.hud
                && matches!(
                    self.tools.pane,
                    Pane::City | Pane::Budget | Pane::Trends | Pane::Region | Pane::Climate
                )
        {
            314.
        } else {
            220.
        };
        job.wrap.max_width = (w - 2. * margin - 28.).clamp(100., 800.);
        job.wrap.max_rows = 2;
        let galley = p.layout_job(job);
        let size = galley.size() + vec2(28., 14.);
        let r = Rect::from_center_size(pos2(w * 0.5, bottom - 9. - size.y * 0.5), size);
        self.tools.blocks.push(r);
        if galley.elided {
            ui.interact(r, ui.scope_id().with("full-hint"), Sense::hover())
                .on_hover_text(galley.text());
        }
        p.rect_filled(r, 8, Color::from_rgba_unmultiplied(15, 28, 39, 242));
        p.rect_stroke(r, 8, Stroke::new(1., LINE), StrokeKind::Inside);
        p.galley(r.min + vec2(14., 7.), galley, PAPER);
        self.notice(ui, w);
        self.problem_pin(ui, screen);
        self.border_signs(ui, screen);
        self.problem_markers(ui, screen);
    }
}
