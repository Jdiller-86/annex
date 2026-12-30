//! One bar along the bottom edge holds every control. Build menus and panels
//! rise out of it, so nothing hangs in the middle of the city on its own.
//! Drawing, tests and scripted replays all share the positions in this file.
use super::*;

/// Height of the bar: a row of tools above a strip of city figures.
pub(crate) const DOCK: f32 = 104.;
/// Height of the build menu on top of the bar: a title with a line of help,
/// then captioned groups of choices.
pub(crate) const TRAY: f32 = 132.;
const HEAD: f32 = 28.;
/// Width of a side panel, and of the advisor and inspector on the left.
pub(super) const SIDE: f32 = 290.;
pub(super) const ADVISOR: f32 = 288.;
pub(super) const MAP: egui::Vec2 = egui::Vec2::new(196., 224.);
const BADGE: f32 = 64.;
/// Width of a card with a picture, and of a smaller choice.
const TILE: f32 = 76.;
pub(super) const CHOICE: f32 = 56.;

pub(crate) const VIEWS: [&str; 2] = ["Map", "Problems"];
pub(crate) const TOOLS: [&str; 8] = [
    "Select",
    "Roads",
    "Zones",
    "Utilities",
    "Services",
    "Transit",
    "Bulldoze",
    "Undo",
];
const TIPS: [&str; 8] = [
    "Select\nClick any building, plot or road to see how it is doing.",
    "Roads\nStreets come first. Everything else stands beside one.   ·   R",
    "Zones\nChoose where homes, shops, industry and farms may grow.   ·   Z",
    "Utilities\nPower, water and recycling. They serve every connected street.",
    "Services\nFire, police, clinics, schools and parks, for the area around them.",
    "Transit\nBus stops, metro stations and the lines between them.",
    "Bulldoze\nRemove a building, plot or road.   ·   B",
    "Undo\nTake back the last thing you built.   ·   Ctrl + Z",
];
pub(super) const DESKS: [(&str, Pane); 4] = [
    ("Info views", Pane::Data),
    ("Budget", Pane::Budget),
    ("City", Pane::City),
    ("Help", Pane::Help),
];
const DESK_TIPS: [&str; 4] = [
    "Info views\nColour the map by traffic, power, pollution and more.   ·   V",
    "Budget\nTaxes, running costs and how money has changed.   ·   F",
    "City\nStatistics, districts, trade with neighbours and weather.",
    "Help\nThe tutorial, all controls and sample cities.   ·   H",
];

/// Where the parts of the bar sit in a window of this size.
#[derive(Clone, Copy)]
pub(crate) struct Dock {
    w: f32,
    h: f32,
    button: f32,
    tools: f32,
}

impl Dock {
    pub fn new(size: egui::Vec2) -> Self {
        let (w, h) = (size.x, size.y);
        let button = ((w - BADGE - 34.) / (12 + VIEWS.len()) as f32).clamp(62., 84.);
        // Tools take the centre, unless the desks beside them need the room.
        let desks = w - 8. - DESKS.len() as f32 * button;
        let first = BADGE + 12. + VIEWS.len() as f32 * button;
        let tools = ((w - 8. * button) * 0.5)
            .min(desks - 8. - 8. * button)
            .max(first + 4.);
        Self {
            w,
            h,
            button,
            tools,
        }
    }
    pub fn top(&self) -> f32 {
        self.h - DOCK
    }
    pub(crate) fn frame(&self) -> Rect {
        rect(0., self.top(), self.w, DOCK)
    }
    fn cell(&self, x: f32) -> Rect {
        rect(x, self.top() + 18., self.button, 49.)
    }
    pub(crate) fn view(&self, i: usize) -> Rect {
        self.cell(BADGE + 8. + i as f32 * self.button)
    }
    pub(crate) fn tool(&self, i: usize) -> Rect {
        self.cell(self.tools + i as f32 * self.button)
    }
    pub(crate) fn desk(&self, i: usize) -> Rect {
        self.cell(self.w - 8. - (DESKS.len() - i) as f32 * self.button)
    }
    pub(super) fn centre(&self) -> f32 {
        self.tools + 4. * self.button
    }
    fn strip(&self, x: f32, width: f32) -> Rect {
        rect(x, self.top() + 72., width, 27.)
    }
    pub(crate) fn clock(&self) -> Rect {
        self.strip(BADGE + 149., 144.)
    }
    /// Residents, then money, at the right end of the strip.
    pub(crate) fn figures(&self) -> [Rect; 2] {
        let money = self.strip(self.w - 200., 195.);
        [self.strip(money.left() - 118., 115.), money]
    }
    fn rank(&self) -> Rect {
        let left = self.clock().right() + 3.;
        let room = self.figures()[0].left() - left - 3. * 98. - 6.;
        self.strip(left, room.clamp(120., 230.))
    }
    /// Demand for homes, shops and industry, under the tools which meet it.
    pub(crate) fn demand(&self, career: bool) -> [Rect; 3] {
        let before = if career { self.rank() } else { self.clock() };
        let (lo, hi) = (before.right() + 3., self.figures()[0].left() - 3.);
        let width = ((hi - lo) / 3.).min(168.);
        let start = (self.centre() - width * 1.5).clamp(lo, (hi - width * 3.).max(lo));
        [0., 1., 2.].map(|i| self.strip(start + i * width, width - 3.))
    }
    /// A build menu of this width, clear of the map and any side panel.
    pub(super) fn tray(&self, width: f32, map: bool, side: f32) -> Rect {
        let lo = if map { MAP.x + 1. } else { 0. };
        let hi = (self.w - side - width - 1.).max(lo);
        let x = (self.centre() - width * 0.5).clamp(lo, hi).round();
        rect(x, self.top() - TRAY, width, TRAY)
    }

    pub(crate) fn speed(&self, i: usize) -> Rect {
        self.strip(BADGE + 6. + i as f32 * 35., 34.)
    }
    pub(crate) fn menu(&self) -> Rect {
        rect(5., self.top() + 5., BADGE - 5., DOCK - 10.)
    }

    /// A control by the name on it.
    pub(super) fn control(&self, name: &str) -> Option<Rect> {
        let at = |list: &[&str]| list.iter().position(|&s| s == name);
        at(&VIEWS)
            .map(|i| self.view(i))
            .or_else(|| at(&TOOLS).map(|i| self.tool(i)))
            .or_else(|| {
                DESKS
                    .iter()
                    .position(|(s, _)| *s == name)
                    .map(|i| self.desk(i))
            })
    }
    pub fn find(&self, name: &str) -> Option<Pos2> {
        self.control(name).map(|r| r.center())
    }
}

/// A row of the advisor in the top left corner.
pub(crate) fn advice(i: usize) -> Rect {
    rect(5., 34. + 53. * i as f32, ADVISOR - 10., 51.)
}

/// The parts of the city's administration, inside the City panel.
pub(crate) const OFFICES: [&str; 4] = ["Districts", "Trade", "Transit lines", "Weather"];

/// Their buttons, from the top left corner of that panel.
pub(crate) fn office(panel: Pos2, i: usize) -> Rect {
    rect(
        panel.x + 14. + (i % 2) as f32 * 132.,
        panel.y + 258. + (i / 2) as f32 * 59.,
        130.,
        57.,
    )
}

/// Where a control sits in the 1366 × 768 window of the replays.
pub(crate) fn spot(name: &str) -> Pos2 {
    let dock = Dock::new(vec2(1366., 768.));
    dock.find(name)
        .unwrap_or_else(|| panic!("no control named {name}"))
}

/// The open build menu: groups of choices, from left to right.
#[derive(Clone)]
pub(crate) struct Tray {
    pub frame: Rect,
    groups: Vec<Vec<Rect>>,
}

impl Default for Tray {
    fn default() -> Self {
        Self {
            frame: Rect::NOTHING,
            groups: Vec::new(),
        }
    }
}

/// A control which the tutorial points at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spot {
    Tool(&'static str),
    Card(usize),
    Shape(usize),
    Speed(usize),
    Demand,
    Menu,
    Next,
}

/// A captioned group in a build menu.
pub(super) struct Group {
    pub caption: &'static str,
    pub count: usize,
    pub width: f32,
}
pub(super) const fn cards(caption: &'static str, count: usize) -> Group {
    Group {
        caption,
        count,
        width: TILE,
    }
}
pub(super) const fn choices(caption: &'static str, count: usize) -> Group {
    Group {
        caption,
        count,
        width: CHOICE,
    }
}

impl Tray {
    const GAP: f32 = 9.;
    pub(super) fn width(groups: &[Group]) -> f32 {
        groups
            .iter()
            .map(|g| g.count as f32 * g.width + Self::GAP)
            .sum::<f32>()
            + 5.
    }
    /// Choices keep their order and shrink a little when space is short.
    fn lay(frame: Rect, groups: &[Group]) -> Self {
        let gaps = groups.len() as f32 * Self::GAP + 5.;
        let scale = (frame.width() - gaps) / (Self::width(groups) - gaps);
        let mut x = frame.left() + 7.;
        let groups = groups
            .iter()
            .map(|g| {
                let width = g.width * scale;
                let row = (0..g.count)
                    .map(|i| {
                        rect(
                            x + i as f32 * width,
                            frame.top() + HEAD + 17.,
                            width - 2.,
                            TRAY - HEAD - 24.,
                        )
                    })
                    .collect();
                x += g.count as f32 * width + Self::GAP;
                row
            })
            .collect();
        Self { frame, groups }
    }
    pub fn find(&self, group: usize, i: usize) -> Option<Rect> {
        self.groups.get(group)?.get(i).copied()
    }
    pub fn pick(&self, group: usize, i: usize) -> Rect {
        self.groups[group][i]
    }
    /// A picture in the first group.
    pub fn card(&self, i: usize) -> Rect {
        self.pick(0, i)
    }
    /// Straight, curve or blocks, in the road menu.
    pub fn shape(&self, i: usize) -> Rect {
        self.pick(1, i)
    }
    /// Zone densities.
    pub fn level(&self, i: usize) -> Rect {
        self.pick(1, i)
    }
    /// Opens the line editor, under the figures of a stop.
    pub fn plan(&self) -> Rect {
        let r = self.pick(1, 0);
        Rect::from_min_max(pos2(r.left() + 3., r.bottom() - 28.), r.max - vec2(3., 3.))
    }
    fn close(&self) -> Rect {
        rect(self.frame.right() - 29., self.frame.top() + 5., 23., 20.)
    }
    pub(crate) fn frontage(&self, i: usize) -> Rect {
        rect(
            self.close().left() - 3. - (3 - i) as f32 * 64.,
            self.frame.top() + 4.,
            62.,
            21.,
        )
    }
    pub fn snap(&self) -> Rect {
        rect(self.frame.right() - 121., self.frame.top() + 5., 89., 20.)
    }
}

/// Picture of a card, by its place in `samples/cards.png`.
#[derive(Clone, Copy)]
pub(super) struct Picture(pub usize);
impl Picture {
    const COLUMNS: usize = 5;
    const ROWS: usize = 8;
    pub(super) fn uv(self) -> Rect {
        let cell = vec2(1. / Self::COLUMNS as f32, 1. / Self::ROWS as f32);
        Rect::from_min_size(
            pos2(
                (self.0 % Self::COLUMNS) as f32 * cell.x,
                (self.0 / Self::COLUMNS) as f32 * cell.y,
            ),
            cell,
        )
        .shrink2(vec2(0.5 / 960., 0.5 / 960.))
    }
    pub fn road(kind: RoadKind) -> Self {
        Self(kind as usize)
    }
    pub fn junction(i: usize) -> Self {
        Self(3 + i)
    }
    pub fn zone(z: Zone) -> Self {
        if z == Zone::Office {
            Self(39)
        } else {
            Self(6 + z.index())
        }
    }
    pub fn service(k: Service) -> Self {
        Self(10 + k.index())
    }
}

pub(super) struct Card<'a> {
    pub picture: Picture,
    pub title: &'a str,
    /// Short figure over the picture, such as a price.
    pub note: String,
    pub tint: Color,
    pub active: bool,
    pub lock: Option<&'static str>,
    pub hint: String,
}

/// One group of figures in the strip, with its pop-up and destination.
struct Figure {
    r: Rect,
    id: &'static str,
    hint: String,
    pane: Pane,
}

/// Demand in words. The bar below them shows the exact amount.
fn want(demand: f32, long: bool) -> &'static str {
    let i = match demand {
        d if d > 0.55 => 0,
        d if d > 0.2 => 1,
        d if d > 0.04 => 2,
        d if d > -0.2 => 3,
        _ => 4,
    };
    if long {
        [
            "High demand",
            "Some demand",
            "Low demand",
            "Enough",
            "Too many",
        ][i]
    } else {
        ["High", "Some", "Low", "Enough", "Too many"][i]
    }
}

impl Game {
    pub(super) fn dock(&self, ui: &Ui) -> Dock {
        Dock::new(ui.max_rect().size())
    }
    /// Width which the open panel or map key takes from the right.
    pub(super) fn side(&self) -> f32 {
        match self.tools.pane {
            Pane::Transit => transit::WIDTH,
            Pane::None if self.overlay == Layer::None => 0.,
            _ => SIDE,
        }
    }

    pub(super) fn build_card(&mut self, ui: &mut Ui, r: Rect, card: Card) -> bool {
        let res = ui.interact(r, ui.scope_id().with(("card", card.title)), Sense::click());
        res.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), card.active, card.title)
        });
        let image = self.survey.cards(ui);
        let p = ui.painter();
        let locked = card.lock.is_some();
        let face = match (card.active, res.hovered() && !locked) {
            (true, _) => card.tint,
            (_, true) => HOVER,
            _ => FACE,
        };
        if locked {
            blank(p, r);
        } else {
            plate(p, r, face, card.active);
        }
        let photo =
            Rect::from_min_max(r.min + vec2(3., 3.), pos2(r.right() - 3., r.bottom() - 21.));
        p.rect_filled(photo.expand(1.), 0, INK);
        let shade = if locked {
            Color::from_gray(74)
        } else if res.hovered() || card.active {
            Color::WHITE
        } else {
            Color::from_gray(226)
        };
        if card.picture.0 == usize::MAX {
            // Removing has no photograph, only a cross.
            for x in [-9., 9.] {
                p.line_segment(
                    [
                        photo.center() + vec2(x, -10.),
                        photo.center() + vec2(-x, 8.),
                    ],
                    Stroke::new(4., card.tint),
                );
            }
        } else {
            p.image(image, photo, card.picture.uv(), shade);
        }
        // The colour of a zone runs along the foot of its picture.
        p.rect_filled(
            rect(photo.left(), photo.bottom() - 3., photo.width(), 3.),
            0,
            card.tint.gamma_multiply(if locked { 0.3 } else { 1. }),
        );
        if !card.note.is_empty() && !locked {
            let note = p.layout_no_wrap(card.note, FontId::proportional(11.), PAPER);
            let size = note.size() + vec2(7., 1.);
            let at = Rect::from_min_size(photo.right_top() - vec2(size.x, 0.), size);
            p.rect_filled(at, 0, Color::from_black_alpha(178));
            p.galley(at.min + vec2(4., 0.5), note, PAPER);
        }
        let fg = match (locked, card.active) {
            (true, _) => SOFT.gamma_multiply(0.6),
            (_, true) => INK,
            _ => PAPER,
        };
        let size = if card.title.len() > 10 { 11.5 } else { 12.5 };
        text(
            p,
            pos2(r.center().x, r.bottom() - 11.),
            Align2::CENTER_CENTER,
            card.title,
            size,
            fg,
        );
        if let Some(reason) = card.lock {
            career::padlock(p, photo.center() - vec2(0., 13.), SOFT);
            // "Opens at Hamlet   ·   200 residents", on two short lines.
            let mut words = reason.trim_start_matches("Opens at ").split("   ·   ");
            for y in [4., 16.] {
                let line = words
                    .next()
                    .unwrap_or_default()
                    .replace("residents", "people");
                let at = photo.center() + vec2(0., y);
                text(p, at, Align2::CENTER_CENTER, line, 10., SOFT);
            }
        }
        show_focus(p, r, &res);
        let hint = card.lock.map_or(card.hint, str::to_owned);
        let clicked = res
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(hint)
            .clicked();
        if let (true, Some(reason)) = (clicked, card.lock) {
            self.sound.play(crate::sound::Cue::Error);
            self.tell(reason);
            return false;
        }
        clicked
    }

    pub(super) fn dock_bar(&mut self, ui: &mut Ui) {
        let dock = self.dock(ui);
        let p = ui.painter().clone();
        self.tools.blocks.push(dock.frame());
        bar(&p, dock.frame());
        self.badge(ui, dock);
        self.dock_views(ui, dock);
        self.dock_tools(ui, dock);
        well(
            &p,
            dock.desk(0).union(dock.desk(DESKS.len() - 1)).expand(2.),
        );
        for (r, caption) in [
            (dock.view(0), "VIEW"),
            (dock.tool(0), "BUILD"),
            (dock.desk(0), "MANAGE"),
        ] {
            label(&p, r.left() + 1., dock.top() + 9.5, caption, 10.5, SOFT);
        }
        for (i, (name, pane)) in DESKS.into_iter().enumerate() {
            let here = self.tools.pane;
            let open = here == pane
                || match pane {
                    Pane::Budget => here == Pane::Trends,
                    Pane::City => matches!(
                        here,
                        Pane::Districts | Pane::Region | Pane::Climate | Pane::Career
                    ),
                    _ => false,
                };
            let r = dock.desk(i);
            if tab(ui, r, name, icons::DESKS[i], open) {
                self.toggle_pane(if open { self.tools.pane } else { pane });
            }
            ui.interact(r, ui.scope_id().with((name, "tip")), Sense::hover())
                .on_hover_text(DESK_TIPS[i]);
        }
        self.dock_strip(ui, dock);
    }

    /// The mark of the game opens its menu, like a start button.
    pub(crate) fn badge(&mut self, ui: &mut Ui, dock: Dock) {
        let r = dock.menu();
        let hit = ui.interact(r, ui.scope_id().with("menu"), Sense::click());
        let p = ui.painter().clone();
        plate(
            &p,
            r,
            if hit.hovered() { HOVER } else { FACE },
            hit.is_pointer_button_down_on(),
        );
        let logo = pos2(r.center().x - 11.5, r.top() + 18.);
        for (x, y, dx, dy) in crate::brand::STROKES {
            p.line_segment(
                [logo + vec2(x, y), logo + vec2(dx, dy)],
                Stroke::new(3.5, GOLD),
            );
        }
        text(
            &p,
            pos2(r.center().x, r.bottom() - 15.),
            Align2::CENTER_CENTER,
            "Menu",
            12.5,
            PAPER,
        );
        show_focus(&p, r, &hit);
        if hit
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(if cfg!(feature = "households") {
                "Game menu   ·   Esc\nSwitch mode   ·   F1"
            } else {
                "Save, load and settings   ·   Esc"
            })
            .clicked()
        {
            self.open_menu();
        }
    }

    fn dock_views(&mut self, ui: &mut Ui, dock: Dock) {
        let p = ui.painter().clone();
        well(
            &p,
            dock.view(0).union(dock.view(VIEWS.len() - 1)).expand(2.),
        );
        let expanded = self.survey.expanded;
        if tab(
            ui,
            dock.view(0),
            "Map",
            Icon::Compass(self.camera.yaw),
            expanded,
        ) {
            self.survey.expanded = !expanded;
        }
        self.problems.refresh(&self.city, &self.simulation);
        let filter = self.problems.filter;
        let r = dock.view(1);
        if tab(ui, r, "Problems", Icon::Alert, false) {
            self.problems.filter = filter.next();
        }
        ui.interact(r, ui.scope_id().with("problems-hint"), Sense::hover())
            .on_hover_text("Problem markers\nClick to show all of them, only the urgent ones, or none.   ·   O");
        ui.interact(dock.view(0), ui.scope_id().with("map-hint"), Sense::hover())
            .on_hover_text("Map\nA small map of the region. Click it to travel.   ·   L\nCity angle   ·   X to turn, Shift + X to turn back");
        let note = p.layout_no_wrap(filter.name().into(), FontId::proportional(10.5), PAPER);
        let size = note.size() + vec2(6., 0.);
        let at = Rect::from_min_size(pos2(r.right() - size.x - 2., r.top() + 2.), size);
        p.rect_filled(at, 0, Color::from_black_alpha(190));
        p.galley(at.min + vec2(3., 0.), note, PAPER);
    }

    fn dock_tools(&mut self, ui: &mut Ui, dock: Dock) {
        let active = self.tools.current;
        let pane = self.tools.pane;
        let group = |k: Service| match k.family().index() {
            0..3 => 3,
            3..8 => 4,
            _ => 5,
        };
        let on = match active {
            _ if pane == Pane::Transit => usize::MAX,
            Tool::Inspect => 0,
            Tool::Road(_) | Tool::Junction(_) => 1,
            Tool::Zone(_) | Tool::Unzone => 2,
            Tool::Place(k) => group(k),
            Tool::Remove => 6,
        };
        well(ui.painter(), dock.tool(0).union(dock.tool(7)).expand(2.));
        for (i, name) in TOOLS.into_iter().enumerate() {
            let r = dock.tool(i);
            let clicked = tab(ui, r, name, icons::TOOLS[i], on == i);
            ui.interact(r, ui.scope_id().with((name, "tip")), Sense::hover())
                .on_hover_text(TIPS[i]);
            if !clicked {
                continue;
            }
            let tool = match i {
                7 => {
                    self.undo();
                    continue;
                }
                // A second click puts the tool away and closes its menu.
                _ if on == i => Tool::Inspect,
                1 => Tool::Road(RoadKind::Street),
                2 => Tool::Zone(Zone::Housing),
                3 => Tool::Place(Service::Power),
                4 => Tool::Place(Service::School),
                5 => Tool::Place(Service::Bus),
                6 => Tool::Remove,
                _ => Tool::Inspect,
            };
            self.pick_tool(tool);
        }
    }

    fn dock_strip(&mut self, ui: &mut Ui, dock: Dock) {
        let p = ui.painter().clone();
        let mid = dock.strip(0., 0.).center().y;
        for (i, (name, s)) in [("II", 0), ("1×", 1), ("3×", 3), ("8×", 8)]
            .into_iter()
            .enumerate()
        {
            let r = dock.speed(i);
            if button(ui, r, name, self.speed == s, GOLD) {
                self.set_speed(s);
            }
        }
        let clock = dock.clock();
        well(&p, clock);
        #[cfg(feature = "households")]
        let clock = if let Some(fast) = self.life.city_pace() {
            // City time can run at the daily pace immediately after leaving
            // home, or at the standard planning rate. Keep the choice visible.
            let pace = rect(clock.left(), clock.top(), 38., clock.height());
            let hit = ui.interact(pace, ui.scope_id().with("pace"), Sense::click());
            plate(
                &p,
                pace,
                if hit.hovered() { HOVER } else { FACE },
                hit.is_pointer_button_down_on(),
            );
            text(
                &p,
                pace.center(),
                Align2::CENTER_CENTER,
                if fast { "Mo" } else { "Day" },
                12.,
                if fast { GOLD } else { GOOD },
            );
            if hit.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if fast {
                "Planning pace   ·   About one month per minute at 1×\nClick to slow to one game minute per second."
            } else {
                "Daily pace   ·   One game minute per second at 1×\nClick for planning pace. The whole city advances together."
            }).clicked() {
                self.life.toggle_pace();
            }
            clock.with_min_x(pace.right())
        } else {
            clock
        };
        let paused = self.speed == 0;
        label(
            &p,
            clock.left() + 5.,
            mid,
            self.date(),
            if clock.width() < 120. { 11. } else { 13. },
            if paused { AMBER } else { SOFT },
        );
        text(
            &p,
            pos2(clock.right() - 5., mid),
            Align2::RIGHT_CENTER,
            format!(
                "{:02}:{:02}",
                self.hour as u32,
                (self.hour.fract() * 60. + 1e-7).min(59.99) as u32
            ),
            if clock.width() < 120. { 12. } else { 15. },
            PAPER,
        );
        let [people, money_cell] = dock.figures();
        let career = self.city.rank().is_some();
        if career {
            self.rank_cell(ui, dock.rank());
        }
        for (i, r) in dock.demand(career).into_iter().enumerate() {
            self.demand(ui, r, i);
        }
        let net = self.simulation.stats.ledger.net();
        well(&p, money_cell);
        label(
            &p,
            money_cell.left() + 9.,
            mid,
            treasury(self.city.cash),
            16.,
            if self.city.cash < 0 { RED } else { GOOD },
        );
        let change = if net < 0 {
            treasury(net)
        } else {
            format!("+{}", treasury(net))
        };
        text(
            &p,
            pos2(money_cell.right() - 9., mid),
            Align2::RIGHT_CENTER,
            format!("{change} /mo"),
            12.,
            if net < 0 { RED } else { SOFT },
        );
        well(&p, people);
        let c = pos2(people.left() + 14., mid);
        p.circle_filled(c - vec2(0., 4.5), 3.4, SOFT);
        p.rect_filled(
            Rect::from_center_size(c + vec2(0., 4.5), vec2(10., 8.)),
            0,
            SOFT,
        );
        text(
            &p,
            pos2(people.right() - 9., mid),
            Align2::RIGHT_CENTER,
            number(self.simulation.stats.population()),
            16.,
            PAPER,
        );
        let figures = [
            Figure {
                r: money_cell,
                id: "Treasury",
                hint: format!(
                    "Treasury    {}\nMonthly balance at current occupancy    {}\nOpen the budget",
                    money(self.city.cash),
                    money(net)
                ),
                pane: Pane::Budget,
            },
            Figure {
                r: people,
                id: "Population",
                hint: format!(
                    "{} residents\n{}    ·    {}\nOpen the city overview",
                    number(self.simulation.stats.population()),
                    counted(self.simulation.stats.jobs() as usize, "job"),
                    counted(self.simulation.stats.developed, "developed plot")
                ),
                pane: Pane::City,
            },
        ];
        for f in figures {
            let hit = ui.interact(f.r, ui.scope_id().with(f.id), Sense::click());
            show_focus(&p, f.r.shrink(1.), &hit);
            if hit
                .on_hover_text(f.hint)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.toggle_pane(f.pane);
            }
        }
    }

    fn demand(&mut self, ui: &mut Ui, r: Rect, i: usize) {
        let p = ui.painter().clone();
        let demand = self.simulation.stats.rci[i];
        let change = (demand * 100.).round() as i32;
        let col = zone_color(ZONES[i]);
        let mid = r.center().y;
        well(&p, r);
        label(
            &p,
            r.left() + 7.,
            r.top() + 9.,
            ["Homes", "Shops", "Industry"][i],
            11.5,
            PAPER,
        );
        text(
            &p,
            pos2(r.right() - 6., r.top() + 9.),
            Align2::RIGHT_CENTER,
            want(demand, r.width() > 132.),
            11.5,
            col,
        );
        // Growth fills to the right of the notch and decline to the left.
        let track = rect(r.left() + 7., mid + 5., r.width() - 14., 5.);
        gauge(&p, track, 0., col);
        let zero = track.center().x;
        let end = zero + demand.clamp(-1., 1.) * track.width() * 0.5;
        p.rect_filled(
            Rect::from_x_y_ranges(zero.min(end)..=zero.max(end), track.y_range()),
            0,
            col,
        );
        line(
            &p,
            pos2(zero, track.top() - 2.),
            pos2(zero, track.bottom() + 1.),
            PAPER,
        );
        let hint = if demand > 0.04 {
            [
                "People want to move in. Zone more homes.",
                "Residents want more shops and offices.",
                "There are workers for more industry.",
            ][i]
        } else {
            match i {
                0 => "Add jobs to attract more residents.",
                1 => "Stores and offices need more local customers.",
                _ => "Industry and farms need more local workers.",
            }
        };
        let name = ["Homes", "Shops", "Industry and farms"][i];
        let hit = ui.interact(r, ui.scope_id().with(("demand", i)), Sense::click());
        show_focus(&p, r.shrink(1.), &hit);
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

    /// Open a build menu with a title and a sentence on how to use the tool.
    fn open_tray(
        &mut self,
        ui: &mut Ui,
        title: &str,
        help: &str,
        groups: &[Group],
        snap: bool,
    ) -> Tray {
        let dock = self.dock(ui);
        let map = self.survey.expanded;
        let room = dock.w - self.side() - if map { MAP.x + 1. } else { 0. } - 1.;
        let frame = dock.tray(Tray::width(groups).min(room), map, self.side());
        self.card(ui, frame);
        let p = ui.painter().clone();
        title_bar(&p, frame, frame.top() + HEAD);
        let menu = Tray::lay(frame, groups);
        self.tools.tray = menu.clone();
        let y = frame.top() + 15.;
        let name = p.layout_no_wrap(title.into(), FontId::proportional(15.), GOLD);
        let left = frame.left() + 15.;
        let after = left + name.size().x + 14.;
        p.galley(pos2(left, y - name.size().y * 0.5), name, GOLD);
        let home_sizes = self.tools.current == Tool::Zone(Zone::Housing) && self.tools.density == 1;
        let right = if snap {
            menu.snap().left()
        } else if home_sizes {
            menu.frontage(0).left() - 72.
        } else {
            menu.close().left()
        };
        let mut job = egui::text::LayoutJob::simple(
            help.into(),
            FontId::proportional(13.),
            PAPER,
            right - after - 8.,
        );
        job.wrap.max_rows = 1;
        let line = p.layout_job(job);
        let at = pos2(after, y - line.size().y * 0.5);
        if line.elided {
            let r = Rect::from_min_size(at, line.size());
            ui.interact(r, ui.scope_id().with("tool-help"), Sense::hover())
                .on_hover_text(help);
        }
        p.galley(at, line, PAPER);
        if snap {
            let on = self.tools.grid;
            let title = if on { "Snap: on" } else { "Snap: off" };
            let res = button_response(ui, menu.snap(), title, on, GOLD);
            if res
                .on_hover_text("Line new roads and buildings up with the grid.\nPress G, or hold Shift to place freely.")
                .clicked()
            {
                self.tools.grid = !on;
            }
        }
        if home_sizes {
            use crate::city::plots::Frontage;
            label(&p, menu.frontage(0).left() - 66., y, "Lot width", 13., SOFT);
            for (i, (name, mode, hint)) in [
                (
                    "Mixed",
                    Frontage::Mixed,
                    "Mix small and large homes along the same street.",
                ),
                (
                    "Narrow",
                    Frontage::Narrow,
                    "Fit more houses on the block, around 14 m per home.",
                ),
                (
                    "Wide",
                    Frontage::Wide,
                    "Leave room for larger homes and gardens, around 29 m per home.",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                if button_response(
                    ui,
                    menu.frontage(i),
                    name,
                    self.tools.frontage == mode,
                    GOLD,
                )
                .on_hover_text(format!("{hint}\nApplies to new low-density plots only."))
                .clicked()
                {
                    self.tools.cancel();
                    self.tools.frontage = mode;
                }
            }
        }
        if button(ui, menu.close(), "×", false, GOLD) {
            self.pick_tool(Tool::Inspect);
        }
        for (group, row) in groups.iter().zip(&menu.groups) {
            let (first, last) = (row[0], row[row.len() - 1]);
            label(
                &p,
                first.left() + 1.,
                first.top() - 8.5,
                group.caption,
                10.5,
                SOFT,
            );
            well(&p, first.union(last).expand(2.));
        }
        menu
    }

    /// A small choice with a drawn symbol above its name.
    fn choice(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        (name, hint): (&str, &str),
        on: bool,
        lock: Option<&'static str>,
        draw: impl Fn(&Painter, Pos2, Color),
    ) -> bool {
        let clicked = self.tool_button(ui, r, name, on, GOLD, lock);
        if lock.is_none() {
            draw(
                ui.painter(),
                r.center() - vec2(0., 9.),
                if on { INK } else { PAPER },
            );
            ui.interact(r, ui.scope_id().with((name, "tip")), Sense::hover())
                .on_hover_text(hint);
        }
        clicked
    }

    /// Roads, the shape of the next stroke, and its blocks or junctions.
    pub(super) fn road_menu(&mut self, ui: &mut Ui, tool: Tool) {
        use crate::road::{BLOCKS, interchange::Design};
        let (kind, junction) = match tool {
            Tool::Junction(design) => (RoadKind::Highway, Some(design)),
            Tool::Road(kind) => (kind, None),
            _ => unreachable!(),
        };
        let stroke = self.tools.stroke_for(kind);
        let blocks = junction.is_none() && stroke == Mode::Blocks;
        let help = match (junction, stroke) {
            (Some(design), _) => interchange::description(design),
            (_, Mode::Line) if kind == RoadKind::Avenue => {
                "Drag to build an avenue, or click a street to widen it."
            }
            (_, Mode::Line) if kind == RoadKind::Highway => {
                "Drag to build. Buildings need a street or an avenue."
            }
            (_, Mode::Line) => "Drag along the ground to build a street.",
            (_, Mode::Blocks) => "Click for one block, or drag for more.",
            (_, Mode::Curve) if self.tools.curve.is_some() => {
                "Move to shape the bend, then click to build it."
            }
            (_, Mode::Curve) => "Drag from one end to the other, then set the bend.",
        };
        let last = if blocks {
            choices("BLOCK SIZE", 5)
        } else {
            cards("HIGHWAY JUNCTIONS", 3)
        };
        let menu = self.open_tray(
            ui,
            "Roads",
            help,
            &[cards("ROAD", 3), choices("SHAPE", 3), last],
            true,
        );
        for (i, road) in [RoadKind::Street, RoadKind::Avenue, RoadKind::Highway]
            .into_iter()
            .enumerate()
        {
            let card = Card {
                picture: Picture::road(road),
                title: road.name(),
                note: format!("${}/m", road.cost()),
                tint: GOLD,
                active: road == kind && junction.is_none(),
                lock: self.city.tool_lock(Tool::Road(road)),
                hint: [
                    "Street\nTwo lanes. Homes, shops and industry open onto it.",
                    "Avenue\nFour lanes and trees, for busier routes. Plots open onto it.",
                    "Highway\nCarries the most traffic. Plots cannot open onto it.",
                ][i]
                    .into(),
            };
            if self.build_card(ui, menu.card(i), card) {
                if junction.is_some() || (road == RoadKind::Avenue && kind != road) {
                    self.tools.stroke = Mode::Line;
                }
                self.tools.choose(Tool::Road(road));
            }
        }
        for (i, (name, mode, hint)) in [
            ("Straight", Mode::Line, "One straight road."),
            ("Curve", Mode::Curve, "A road with a bend."),
            (
                "Blocks",
                Mode::Blocks,
                "Whole city blocks, sized so that plots fill them.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let on = junction.is_none() && stroke == mode;
            let lock = (mode == Mode::Blocks && kind == RoadKind::Highway && junction.is_none())
                .then_some("Blocks need streets or avenues");
            let draw = |p: &Painter, c: Pos2, fg: Color| {
                let s = Stroke::new(2.5, fg);
                match mode {
                    Mode::Line => {
                        p.line_segment([c + vec2(-14., 9.), c + vec2(14., -9.)], s);
                    }
                    Mode::Curve => {
                        let arc = (0..=12)
                            .map(|i| {
                                let a = i as f32 / 12. * std::f32::consts::FRAC_PI_2;
                                c + vec2(-14. + 28. * a.sin(), -10. + 20. * (1. - a.cos()))
                            })
                            .collect();
                        p.add(egui::Shape::line(arc, s));
                    }
                    Mode::Blocks => {
                        for t in [-1., 0., 1.] {
                            p.line_segment(
                                [c + vec2(-15., 10. * t), c + vec2(15., 10. * t)],
                                Stroke::new(2., fg),
                            );
                            p.line_segment(
                                [c + vec2(15. * t, -10.), c + vec2(15. * t, 10.)],
                                Stroke::new(2., fg),
                            );
                        }
                    }
                }
            };
            if self.choice(ui, menu.shape(i), (name, hint), on, lock, draw) {
                if junction.is_some() {
                    self.tools.choose(Tool::Road(kind));
                } else {
                    self.tools.cancel();
                }
                self.tools.stroke = mode;
            }
        }
        if blocks {
            let turned = self.tools.turned;
            for (i, block) in BLOCKS.into_iter().enumerate() {
                let size = block.size(kind);
                let farm = block == crate::road::Block::Farm;
                let hint = format!(
                    "{} blocks\n{} × {} m between streets, with room for {} {}",
                    block.name(),
                    size.x,
                    size.y,
                    block.lots() * 2,
                    if farm { "farms" } else { "plots" }
                );
                let draw = |p: &Painter, c: Pos2, fg: Color| {
                    let mut size = vec2(size.x, size.y) * if farm { 0.13 } else { 0.17 };
                    if turned {
                        size = size.yx();
                    }
                    let r = Rect::from_center_size(c, size);
                    p.rect_stroke(r, 0, Stroke::new(2., fg), StrokeKind::Middle);
                    let n = block.lots();
                    let thin = Stroke::new(1., fg.gamma_multiply(0.7));
                    for j in 0..=n {
                        let t = j as f32 / n as f32;
                        let ends = if turned {
                            let y = r.top() + r.height() * t;
                            (j > 0 && j < n).then_some([pos2(r.left(), y), pos2(r.right(), y)])
                        } else {
                            let x = r.left() + r.width() * t;
                            (j > 0 && j < n).then_some([pos2(x, r.top()), pos2(x, r.bottom())])
                        };
                        if let Some(ends) = ends {
                            p.line_segment(ends, thin);
                        }
                    }
                    let mid = if turned {
                        [r.center_top(), r.center_bottom()]
                    } else {
                        [r.left_center(), r.right_center()]
                    };
                    p.line_segment(mid, thin);
                };
                let on = self.tools.block == block;
                if self.choice(ui, menu.pick(2, i), (block.name(), &hint), on, None, draw) {
                    self.tools.block = block;
                }
            }
            let draw = |p: &Painter, c: Pos2, fg: Color| {
                let arc: Vec<_> = (0..=14)
                    .map(|i| {
                        let a = 0.6 + i as f32 / 14. * 4.9;
                        c + vec2(a.cos(), a.sin()) * 10.
                    })
                    .collect();
                let tip = arc[14];
                p.add(egui::Shape::line(arc, Stroke::new(2.5, fg)));
                p.add(egui::Shape::convex_polygon(
                    vec![tip + vec2(-6., 1.), tip + vec2(5., -4.), tip + vec2(3., 7.)],
                    fg,
                    Stroke::NONE,
                ));
            };
            let hint = "Turn the long side of the blocks by a quarter.";
            if self.choice(ui, menu.pick(2, 4), ("Turn", hint), turned, None, draw) {
                self.tools.turned = !turned;
            }
            return;
        }
        for (i, design) in [Design::Diamond, Design::Overpass, Design::Ramps]
            .into_iter()
            .enumerate()
        {
            let card = Card {
                picture: Picture::junction(i),
                title: ["Interchange", "Overpass", "Ramps"][i],
                note: String::new(),
                tint: GOLD,
                active: junction == Some(design),
                lock: self.city.tool_lock(Tool::Junction(design)),
                hint: interchange::description(design).into(),
            };
            if self.build_card(ui, menu.pick(2, i), card) {
                self.tools.choose(Tool::Junction(design));
            }
        }
    }

    pub(super) fn zone_menu(&mut self, ui: &mut Ui, tool: Tool) {
        let current = if let Tool::Zone(z) = tool {
            Some(z)
        } else {
            None
        };
        let fill = self.tools.sweep == Sweep::Fill;
        let help = match (current, fill) {
            (None, true) => "Click a block to clear its empty plots, or drag across an area.",
            (None, _) => "Paint over empty plots to clear their zoning.",
            (Some(Zone::Farm), true) => {
                "Click beside a street, or drag. Farms need big, level plots."
            }
            (Some(_), true) => "Click a block to fill it, or drag across an area.",
            (Some(_), _) => "Click a plot, or hold and paint along the street.",
        };
        let menu = self.open_tray(
            ui,
            "Zones",
            help,
            &[
                cards("WHAT MAY GROW HERE", ZONES.len() + 1),
                choices("DENSITY", 3),
                choices("PAINT WITH", 2),
            ],
            false,
        );
        for (i, zone) in ZONES.into_iter().enumerate() {
            let card = Card {
                picture: Picture::zone(zone),
                title: zone.name(),
                note: want(self.simulation.stats.market.pressure(zone), false).into(),
                tint: zone_color(zone),
                active: current == Some(zone),
                lock: self.city.tool_lock(Tool::Zone(zone)),
                hint: [
                    "Homes\nFrom bungalows to apartment towers. Residents pay most of your taxes.",
                    "Shops\nCustomers and goods keep shops open.",
                    "Industry\nJobs and goods, with noise and smoke. Keep it away from homes.",
                    "Farms\nFields and barns on large, level plots.",
                    "Offices\nClean jobs for educated workers. Put schools near homes first.",
                ][i]
                    .into(),
            };
            if self.build_card(ui, menu.card(i), card) {
                self.tools.choose(Tool::Zone(zone));
            }
        }
        let card = Card {
            picture: Picture(usize::MAX),
            title: "Remove",
            note: String::new(),
            tint: RED,
            active: current.is_none(),
            lock: None,
            hint: "Remove zoning\nTake the zoning off empty plots. Buildings stay.".into(),
        };
        if self.build_card(ui, menu.card(ZONES.len()), card) {
            self.tools.choose(Tool::Unzone);
        }
        for (i, name) in ["Low", "Medium", "High"].into_iter().enumerate() {
            let hint = [
                "Low density\nHouses, corner shops and workshops.",
                "Medium density\nTerraces, flats and larger shops, once 400 people live here.",
                "High density\nTowers. They need 9,500 residents and good services nearby.",
            ][i];
            let lock = self.city.density_lock(i as u8 + 1);
            let on = self.tools.density == i as u8 + 1 && current.is_some();
            let draw = |p: &Painter, c: Pos2, fg: Color| {
                for (n, h) in [[7., 10., 7.], [12., 20., 15.], [20., 32., 25.]][i]
                    .into_iter()
                    .enumerate()
                {
                    p.rect_filled(
                        rect(c.x - 14. + n as f32 * 10., c.y + 15. - h, 8., h),
                        0,
                        fg,
                    );
                }
            };
            if self.choice(ui, menu.level(i), (name, hint), on, lock, draw) {
                self.tools.density = i as u8 + 1;
            }
        }
        for (i, (name, sweep, hint)) in [
            (
                "Fill",
                Sweep::Fill,
                "Click to fill a whole block.\nDrag to cover every plot in an area.",
            ),
            (
                "Brush",
                Sweep::Brush,
                "Click to zone a single plot.\nHold and move to paint along a street.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let draw = |p: &Painter, c: Pos2, fg: Color| {
                let cell = |x: f32, y: f32| {
                    Rect::from_center_size(c + vec2(x * 11., y * 11. + 1.), vec2(9., 9.))
                };
                for x in [-1., 0., 1.] {
                    for y in [-0.5, 0.5] {
                        let on = i == 0 || (x == 0. && y > 0.);
                        if on {
                            p.rect_filled(cell(x, y), 0, fg);
                        } else {
                            p.rect_stroke(
                                cell(x, y).shrink(0.5),
                                0,
                                Stroke::new(1., fg.gamma_multiply(0.6)),
                                StrokeKind::Middle,
                            );
                        }
                    }
                }
            };
            let on = self.tools.sweep == sweep;
            if self.choice(ui, menu.pick(2, i), (name, hint), on, None, draw) {
                self.tools.cancel();
                self.tools.sweep = sweep;
            }
        }
    }

    pub(super) fn service_menu(&mut self, ui: &mut Ui, k: Service) {
        use Service::*;
        // Keep town essentials on one page. Specialist buildings and large
        // public works get the same screen space as the starter choices.
        let utility = k.utility().is_some();
        let title = if utility {
            "Utilities"
        } else if k.transit() {
            "Transit"
        } else {
            "Services"
        };
        let pages: &[(&str, &[Service])] = if utility {
            &[
                ("Basic", &[Power, Water, Waste]),
                ("Energy", &[Wind, Solar, Reactor]),
                ("Supply", &[Pump, Landfill, Incinerator]),
            ]
        } else if k.transit() {
            &[("Stops", &[Bus, Metro])]
        } else {
            &[
                ("Basic", &[Fire, Police, Health, School, Park]),
                ("Citywide", &[FireHq, PoliceHq, Hospital]),
                ("Learning", &[HighSchool, College, Library]),
                ("Parks", &[Plaza, Sports, Garden]),
                ("Sights", &[TownHall, Museum, Stadium, Tower]),
            ]
        };
        let (caption, options) = pages
            .iter()
            .copied()
            .find(|(_, items)| items.contains(&k))
            .unwrap();
        let moving = self.tools.moving.is_some();
        let help = if moving {
            "Pick a new address. Right-click to cancel."
        } else if k.transit() {
            "Place at least two stops, then plan a line."
        } else {
            ""
        };
        let options = if moving {
            std::slice::from_ref(&k)
        } else {
            options
        };
        let n = options.len();
        let menu = self.open_tray(
            ui,
            title,
            help,
            &[
                Group {
                    caption: if moving { "MOVING" } else { "BUILDING" },
                    count: n,
                    width: if k.transit() { TILE } else { 89. },
                },
                Group {
                    caption: "ABOUT",
                    count: 1,
                    width: if k.transit() {
                        236.
                    } else {
                        615. - n as f32 * 89.
                    },
                },
            ],
            !k.transit(),
        );
        if !moving && !k.transit() {
            let start = menu.frame.left() + 85.;
            let w = (menu.snap().left() - start - 4.) / pages.len() as f32;
            for (i, &(name, items)) in pages.iter().enumerate() {
                let r = rect(start + i as f32 * w, menu.frame.top() + 4., w - 3., 22.);
                if button(ui, r, name, caption == name, GOLD) && name != caption {
                    let first = items
                        .iter()
                        .copied()
                        .find(|&v| self.city.tool_lock(Tool::Place(v)).is_none())
                        .unwrap_or(items[0]);
                    self.pick_tool(Tool::Place(first));
                }
            }
        }
        for (i, &kind) in options.iter().enumerate() {
            let cost = if moving { kind.removal() } else { kind.price() };
            let card = Card {
                picture: Picture::service(kind),
                title: match kind {
                    FireHq => "Fire HQ",
                    PoliceHq => "Police HQ",
                    Pump => "River pump",
                    Incinerator => "Incinerator",
                    Tower => "Lookout",
                    Garden => "Gardens",
                    _ => kind.name(),
                },
                note: money(cost),
                tint: GOLD,
                active: kind == k,
                lock: self.city.tool_lock(Tool::Place(kind)),
                hint: format!(
                    "{}\n{}\n{} to {}   ·   {} a month",
                    kind.name(),
                    kind.purpose(),
                    money(cost),
                    if moving { "move" } else { "build" },
                    money(self.city.council.upkeep(kind))
                ),
            };
            if self.build_card(ui, menu.card(i), card) && !moving {
                self.pick_tool(Tool::Place(kind));
            }
        }
        let p = ui.painter().clone();
        let mut r = menu.pick(1, 0);
        if r.width() > 300. && !k.transit() {
            let before = r.left() + 156.;
            line(
                &p,
                pos2(before, r.top() + 4.),
                pos2(before, r.bottom() - 4.),
                LINE,
            );
            let guide = p.layout(
                k.purpose().to_owned(),
                FontId::proportional(13.),
                PAPER,
                r.right() - before - 17.,
            );
            p.galley(
                pos2(before + 10., r.center().y - guide.size().y * 0.5),
                guide,
                PAPER,
            );
            r.max.x = before - 4.;
        }
        let council = &self.city.council;
        let (reach, range) = match k.utility() {
            Some(i) => ("Supply", number(council.yield_for(k)[i])),
            None => ("Reach", format!("{} m", k.radius())),
        };
        let last = if k == Incinerator {
            ("Power", number(council.yield_for(k)[0]))
        } else if let Some(n) = council.seats(k) {
            ("Capacity", number(n))
        } else if k.visitors() > 0 {
            ("Visitors", number(council.visitors(k)))
        } else {
            (
                "Size",
                format!("{} × {} m", k.footprint().x, k.footprint().y),
            )
        };
        let rows = if k.transit() { 2 } else { 3 };
        for (i, (name, value)) in [(reach, range), ("Monthly", money(council.upkeep(k))), last]
            .into_iter()
            .take(rows)
            .enumerate()
        {
            let y = r.top() + 14. + i as f32 * 25.;
            label(&p, r.left() + 8., y, name, 13., SOFT);
            text(
                &p,
                pos2(r.right() - 8., y),
                Align2::RIGHT_CENTER,
                value,
                13.5,
                PAPER,
            );
        }
        if k.transit() && button(ui, menu.plan(), "Plan lines   T", false, GOLD) {
            self.toggle_pane(Pane::Transit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_controls_never_overlap_from_the_smallest_window_to_ultrawide() {
        for w in [1130., 1366., 1707., 2133., 3440.] {
            let dock = Dock::new(vec2(w, 755.));
            let mut all: Vec<Rect> = (0..VIEWS.len()).map(|i| dock.view(i)).collect();
            all.extend((0..8).map(|i| dock.tool(i)));
            all.extend((0..DESKS.len()).map(|i| dock.desk(i)));
            for (i, a) in all.iter().enumerate() {
                assert!(dock.frame().contains_rect(*a), "{w}: {a:?}");
                for b in &all[..i] {
                    assert!(!a.shrink(0.5).intersects(*b), "{w}: {a:?} on {b:?}");
                }
            }
            // The widest menu shrinks to fit between the map and a panel.
            let groups = [cards("", 5), choices("", 3), choices("", 2)];
            let width = Tray::width(&groups).min(w - SIDE - MAP.x - 2.);
            let frame = dock.tray(width, true, SIDE);
            assert!(frame.left() >= MAP.x && frame.right() <= w - SIDE, "{w}");
            let tray = Tray::lay(frame, &groups);
            for row in &tray.groups {
                for r in row {
                    assert!(frame.contains_rect(*r) && r.width() > 46., "{w}: {r:?}");
                }
            }
        }
    }
    /// Lists places to photograph for the build cards:
    /// `cargo test --release card_views -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn card_views() {
        use crate::{land::Land, play::Start, road::interchange::Part};
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let print = |what: String, at: glam::Vec2, facing: glam::Vec2, size: f32| {
            let yaw = facing.x.atan2(facing.y).to_degrees();
            println!(
                "{what:28} {:.0},{:.0},{size:.0} facing {yaw:.0}",
                at.x, at.y
            );
        };
        for (start, flag) in [
            (Start::Alder, "--alder"),
            (Start::Crossroads, "--crossroads"),
            (Start::Valley, "--spread"),
            (Start::Town, "--town"),
        ] {
            let city = start.build(&land).unwrap();
            for service in crate::city::SERVICES {
                for site in city.sites.iter().filter(|s| s.kind == service).take(3) {
                    let p = site.parcel;
                    print(
                        format!("{flag} {service:?}"),
                        p.pos,
                        p.front - p.pos,
                        p.size.max_element(),
                    );
                }
            }
            let mut seen = Vec::new();
            for edge in &city.roads.edges {
                let label = match edge.part() {
                    Some(Part::Main(design)) => format!("{design:?}"),
                    Some(_) => continue,
                    None => format!("{:?}", edge.kind),
                };
                let [a, b] = city.roads.ends(*edge);
                let count = seen.iter().filter(|l| **l == label).count();
                if a.distance(b) > 60. && count < 3 {
                    print(
                        format!("{flag} {label}"),
                        a.midpoint(b),
                        b - a,
                        a.distance(b),
                    );
                    seen.push(label);
                }
            }
        }
    }
}
