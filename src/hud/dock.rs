//! One bar along the bottom edge holds every control. Build menus and panels
//! rise out of it, so nothing hangs in the middle of the city on its own.
//! Drawing, tests and scripted replays all share the positions in this file.
use super::*;

/// Height of the bar: a row of tools above a strip of city figures.
pub(crate) const DOCK: f32 = 92.;
/// Height of the build menu on top of the bar.
pub(crate) const TRAY: f32 = 92.;
/// Width of a side panel, and of the advisor and inspector on the left.
pub(super) const SIDE: f32 = 290.;
pub(super) const ADVISOR: f32 = 288.;
pub(super) const MAP: egui::Vec2 = egui::Vec2::new(196., 224.);
const BADGE: f32 = 64.;
const TILE: f32 = 78.;

pub(crate) const VIEWS: [&str; 2] = ["Map", "Problems"];
pub(crate) const TOOLS: [&str; 8] = [
    "Inspect",
    "Roads",
    "Zones",
    "Utilities",
    "Civic",
    "Transit",
    "Clear",
    "Undo",
];
pub(super) const DESKS: [(&str, Pane); 8] = [
    ("Data maps", Pane::Data),
    ("Lines", Pane::Transit),
    ("Districts", Pane::Districts),
    ("Region", Pane::Region),
    ("Climate", Pane::Climate),
    ("Budget", Pane::Budget),
    ("City", Pane::City),
    ("Guide", Pane::Help),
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
        let button = ((w - BADGE - 34.) / 18.).clamp(50., 76.);
        // Tools take the centre, unless the desks beside them need the room.
        let desks = w - 8. - 8. * button;
        let first = BADGE + 12. + 2. * button;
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
    fn frame(&self) -> Rect {
        rect(0., self.top(), self.w, DOCK)
    }
    fn cell(&self, x: f32) -> Rect {
        rect(x, self.top() + 5., self.button, 50.)
    }
    pub(super) fn view(&self, i: usize) -> Rect {
        self.cell(BADGE + 8. + i as f32 * self.button)
    }
    pub(super) fn tool(&self, i: usize) -> Rect {
        self.cell(self.tools + i as f32 * self.button)
    }
    pub(super) fn desk(&self, i: usize) -> Rect {
        self.cell(self.w - 8. - (8 - i) as f32 * self.button)
    }
    pub(super) fn centre(&self) -> f32 {
        self.tools + 4. * self.button
    }
    fn strip(&self, x: f32, width: f32) -> Rect {
        rect(x, self.top() + 60., width, 27.)
    }
    fn clock(&self) -> Rect {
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

    /// Centre of a control by the name on it.
    pub fn find(&self, name: &str) -> Option<Pos2> {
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
            .map(|r| r.center())
    }
}

/// A row of the advisor in the top left corner.
pub(crate) fn advice(i: usize) -> Rect {
    rect(5., 34. + 53. * i as f32, ADVISOR - 10., 51.)
}

/// Where a control sits in the 1366 × 768 window of the replays.
pub(crate) fn spot(name: &str) -> Pos2 {
    let dock = Dock::new(vec2(1366., 768.));
    dock.find(name)
        .unwrap_or_else(|| panic!("no control named {name}"))
}

/// The choices in one build menu. Positions depend only on their number.
#[derive(Clone, Copy)]
pub(crate) struct Tray {
    pub frame: Rect,
}
impl Default for Tray {
    fn default() -> Self {
        Self { frame: Rect::ZERO }
    }
}
impl Tray {
    pub const WIDE: f32 = 160.;
    pub fn width(cards: usize, aside: f32) -> f32 {
        cards as f32 * TILE + 13. + aside
    }
    pub fn card(&self, i: usize) -> Rect {
        rect(
            self.frame.left() + 6. + i as f32 * TILE,
            self.frame.top() + 7.,
            TILE - 2.,
            TRAY - 12.,
        )
    }
    /// The space for options to the right of the cards.
    pub fn aside(&self, cards: usize) -> Rect {
        let left = self.frame.left() + 6. + cards as f32 * TILE + 2.;
        Rect::from_min_max(
            pos2(left, self.frame.top() + 7.),
            pos2(self.frame.right() - 6., self.frame.bottom() - 5.),
        )
    }
    /// Road shapes as two rows of two.
    pub fn option(&self, cards: usize, i: usize) -> Rect {
        let r = self.aside(cards).shrink(3.);
        let size = vec2((r.width() - 3.) * 0.5, (r.height() - 3.) * 0.5);
        Rect::from_min_size(
            r.min
                + vec2(
                    (i % 2) as f32 * (size.x + 3.),
                    (i / 2) as f32 * (size.y + 3.),
                ),
            size,
        )
    }
    /// Zone densities as three tall choices.
    pub fn level(&self, i: usize) -> Rect {
        let r = self.aside(4).shrink(3.);
        let width = (r.width() - 6.) / 3.;
        rect(
            r.left() + i as f32 * (width + 3.),
            r.top(),
            width,
            r.height(),
        )
    }
}

/// Picture of a card, by its place in `samples/cards.png`.
#[derive(Clone, Copy)]
pub(super) struct Picture(pub usize);
impl Picture {
    const COLUMNS: usize = 5;
    const ROWS: usize = 4;
    fn uv(self) -> Rect {
        let cell = vec2(1. / Self::COLUMNS as f32, 1. / Self::ROWS as f32);
        Rect::from_min_size(
            pos2(
                (self.0 % Self::COLUMNS) as f32 * cell.x,
                (self.0 / Self::COLUMNS) as f32 * cell.y,
            ),
            cell,
        )
        .shrink2(vec2(0.5 / 960., 0.5 / 480.))
    }
    pub fn road(kind: RoadKind) -> Self {
        Self(kind as usize)
    }
    pub fn junction(i: usize) -> Self {
        Self(3 + i)
    }
    pub fn zone(z: Zone) -> Self {
        Self(6 + z.index())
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
        p.image(image, photo, card.picture.uv(), shade);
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
        if locked {
            career::padlock(p, photo.center() - vec2(0., 2.), SOFT);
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
        well(&p, dock.desk(0).union(dock.desk(7)).expand(2.));
        for (i, (name, pane)) in DESKS.into_iter().enumerate() {
            let open = self.tools.pane == pane
                || (pane == Pane::Budget && self.tools.pane == Pane::Trends);
            if tab(ui, dock.desk(i), name, icons::DESKS[i], open) {
                self.toggle_pane(if open { self.tools.pane } else { pane });
            }
        }
        self.dock_strip(ui, dock);
    }

    /// The mark of the game opens its menu, like a start button.
    fn badge(&mut self, ui: &mut Ui, dock: Dock) {
        let r = rect(5., dock.top() + 5., BADGE - 5., DOCK - 10.);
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
            .on_hover_text("Save, load, settings and the title screen   ·   Esc")
            .clicked()
        {
            self.open_menu();
        }
    }

    fn dock_views(&mut self, ui: &mut Ui, dock: Dock) {
        let p = ui.painter().clone();
        well(&p, dock.view(0).union(dock.view(1)).expand(2.));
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
            .on_hover_text("Choose which problem markers appear over the city   ·   O");
        let note = p.layout_no_wrap(filter.name().into(), FontId::proportional(10.5), PAPER);
        let size = note.size() + vec2(6., 0.);
        let at = Rect::from_min_size(pos2(r.right() - size.x - 2., r.top() + 2.), size);
        p.rect_filled(at, 0, Color::from_black_alpha(190));
        p.galley(at.min + vec2(3., 0.), note, PAPER);
    }

    fn dock_tools(&mut self, ui: &mut Ui, dock: Dock) {
        let active = self.tools.current;
        let pane = self.tools.pane;
        let group = |k: Service| match k.index() {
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
            if !tab(ui, dock.tool(i), name, icons::TOOLS[i], on == i) {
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
            let r = dock.strip(BADGE + 6. + i as f32 * 35., 34.);
            if button(ui, r, name, self.speed == s, GOLD) {
                self.set_speed(s);
            }
        }
        let clock = dock.clock();
        well(&p, clock);
        let paused = self.speed == 0;
        label(
            &p,
            clock.left() + 9.,
            mid,
            self.date(),
            13.,
            if paused { AMBER } else { SOFT },
        );
        text(
            &p,
            pos2(clock.right() - 9., mid),
            Align2::RIGHT_CENTER,
            format!(
                "{:02}:{:02}",
                self.hour as u32,
                (self.hour.fract() * 60. + 1e-7).min(59.99) as u32
            ),
            15.,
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
            if change > 0 {
                format!("+{change}%")
            } else {
                format!("{change}%")
            },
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
            "Demand for new lots"
        } else {
            match i {
                0 => "Add jobs to attract more residents.",
                1 => "Stores and offices need more local customers.",
                _ => "Industry and farms need more local workers.",
            }
        };
        let name = ["Residential", "Commercial", "Industrial and agricultural"][i];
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

    fn open_tray(&mut self, ui: &Ui, cards: usize, aside: f32) -> Tray {
        let frame =
            self.dock(ui)
                .tray(Tray::width(cards, aside), self.survey.expanded, self.side());
        self.card(ui, frame);
        let menu = Tray { frame };
        self.tools.tray = menu;
        let last = menu.card(cards - 1);
        well(ui.painter(), menu.card(0).union(last).expand(2.));
        if aside > 0. {
            well(ui.painter(), menu.aside(cards));
        }
        menu
    }

    /// Roads, highway junctions and the shape of the next stroke.
    pub(super) fn road_menu(&mut self, ui: &mut Ui, tool: Tool) -> String {
        use crate::road::interchange::Design;
        let (kind, junction) = match tool {
            Tool::Junction(design) => (RoadKind::Highway, Some(design)),
            Tool::Road(kind) => (kind, None),
            _ => unreachable!(),
        };
        let menu = self.open_tray(ui, 6, Tray::WIDE);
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
                    "Two lanes. Homes, shops and industry can open onto it.",
                    "Four lanes and trees. Lots can open onto it.",
                    "The highest capacity. Lots need a street or an avenue.",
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
        for (i, design) in [Design::Diamond, Design::Overpass, Design::Ramps]
            .into_iter()
            .enumerate()
        {
            let card = Card {
                picture: Picture::junction(i),
                title: design.name(),
                note: String::new(),
                tint: GOLD,
                active: junction == Some(design),
                lock: self.city.tool_lock(Tool::Junction(design)),
                hint: interchange::description(design).into(),
            };
            if self.build_card(ui, menu.card(3 + i), card) {
                self.tools.choose(Tool::Junction(design));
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
            let on = junction.is_none() && self.tools.stroke == mode;
            if button(ui, menu.option(6, i), name, on, GOLD) {
                if junction.is_some() {
                    self.tools.choose(Tool::Road(kind));
                } else {
                    self.tools.cancel();
                }
                self.tools.stroke = mode;
            }
        }
        if button(ui, menu.option(6, 3), "Grid  G", self.tools.grid, GOLD) {
            self.tools.grid = !self.tools.grid;
        }
        match (junction, self.tools.stroke) {
            (Some(design), _) => interchange::description(design).into(),
            (_, Mode::Line) if kind == RoadKind::Avenue => {
                "Click a street to widen it   ·   Drag to build an avenue   ·   Hold Shift to draw freely".into()
            }
            (_, Mode::Line) if kind == RoadKind::Highway => {
                "Drag to build a highway   ·   Lots and facilities need streets or avenues".into()
            }
            (_, Mode::Line) => format!(
                "Drag to build from ${}/m   ·   Shift to draw freely   ·   Highway junctions  I   ·   Esc to inspect",
                kind.cost()
            ),
            (_, Mode::Blocks) if self.city.roads.edges.is_empty() => {
                "Drag on level ground   ·   Aim for 5 × 6 blocks (640 × 576 m)".into()
            }
            (_, Mode::Blocks) => "Drag a rectangle   ·   At least 72 × 64 m on level ground".into(),
            (_, Mode::Curve) if self.tools.curve.is_some() => {
                "Move to shape the bend   ·   Click to build   ·   Esc to cancel".into()
            }
            (_, Mode::Curve) => "Drag between endpoints, then click to set the bend".into(),
        }
    }

    pub(super) fn zone_menu(&mut self, ui: &mut Ui, tool: Tool) -> String {
        let z = if let Tool::Zone(z) = tool { z } else { Zone::Housing };
        let menu = self.open_tray(ui, 4, Tray::WIDE + 20.);
        for (i, zone) in ZONES.into_iter().enumerate() {
            let demand = (self.simulation.stats.rci[i.min(2)] * 100.).round() as i32;
            let card = Card {
                picture: Picture::zone(zone),
                title: zone.name(),
                note: if demand > 0 {
                    format!("+{demand}%")
                } else {
                    format!("{demand}%")
                },
                tint: zone_color(zone),
                active: zone == z,
                lock: None,
                hint: [
                    "Homes, from bungalows to apartment towers.",
                    "Shops and offices. They need customers nearby.",
                    "Workshops and factories. Keep them away from homes.",
                    "Fields and barns on level land.",
                ][i]
                    .into(),
            };
            if self.build_card(ui, menu.card(i), card) {
                self.tools.choose(Tool::Zone(zone));
            }
        }
        for (i, name) in ["Low", "Medium", "High"].into_iter().enumerate() {
            let r = menu.level(i);
            let lock = self.city.density_lock(i as u8 + 1);
            let on = self.tools.density == i as u8 + 1;
            if self.tool_button(ui, r, name, on, GOLD, lock) {
                self.tools.density = i as u8 + 1;
            }
            // Blocks of rising height say the same as the word below them.
            if lock.is_none() {
                let fg = if on { INK } else { SOFT };
                let base = pos2(r.center().x, r.center().y - 4.);
                for (n, h) in [[6., 9., 6.], [10., 17., 13.], [17., 27., 21.]][i]
                    .into_iter()
                    .enumerate()
                {
                    ui.painter().rect_filled(
                        rect(base.x - 14. + n as f32 * 10., base.y + 4. - h, 8., h),
                        0,
                        fg,
                    );
                }
            }
        }
        if z == Zone::Farm {
            "Drag along a level street   ·   Farms need 67 m deep lots".into()
        } else {
            match self.tools.density {
                1 => "Click or drag beside streets   ·   Low keeps buildings small",
                2 => "Drag beside streets   ·   Medium growth starts at 400 residents",
                _ => {
                    "Drag beside streets   ·   High growth needs 9,500 residents and local services"
                }
            }
            .into()
        }
    }

    pub(super) fn service_menu(&mut self, ui: &mut Ui, k: Service) -> String {
        let options = if k.index() < 3 {
            &SERVICES[0..3]
        } else if k.transit() {
            &SERVICES[8..10]
        } else {
            &SERVICES[3..8]
        };
        let n = options.len();
        let menu = self.open_tray(ui, n, Tray::WIDE);
        for (i, &kind) in options.iter().enumerate() {
            let card = Card {
                picture: Picture::service(kind),
                title: kind.name(),
                note: money(kind.price()),
                tint: GOLD,
                active: kind == k,
                lock: self.city.tool_lock(Tool::Place(kind)),
                hint: format!(
                    "{}\n{} to build   ·   {} a month",
                    kind.name(),
                    money(kind.price()),
                    money(kind.upkeep())
                ),
            };
            if self.build_card(ui, menu.card(i), card) {
                self.pick_tool(Tool::Place(kind));
            }
        }
        let p = ui.painter().clone();
        let r = menu.aside(n);
        let (reach, range) = match k.capacity() {
            Some(cap) => ("Serves", format!("{} units", number(cap))),
            None => ("Reach", format!("{} m", k.radius())),
        };
        let rows = if k.transit() { 2 } else { 3 };
        for (i, (name, value)) in [
            (reach, range),
            ("Upkeep", format!("{}/mo", money(k.upkeep()))),
            ("Build", money(k.price())),
        ]
        .into_iter()
        .take(rows)
        .enumerate()
        {
            let y = r.top() + 16. + i as f32 * 24.;
            label(&p, r.left() + 9., y, name, 13., SOFT);
            text(
                &p,
                pos2(r.right() - 9., y),
                Align2::RIGHT_CENTER,
                value,
                13.5,
                PAPER,
            );
        }
        if k.transit() {
            let r = Rect::from_min_max(pos2(r.left() + 3., r.bottom() - 28.), r.max - vec2(3., 3.));
            if button(ui, r, "Plan lines   T", false, GOLD) {
                self.toggle_pane(Pane::Transit);
            }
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
        format!("{}   ·   {advice}", k.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_controls_never_overlap_from_the_smallest_window_to_ultrawide() {
        for w in [1130., 1366., 1707., 2133., 3440.] {
            let dock = Dock::new(vec2(w, 755.));
            let mut all: Vec<Rect> = (0..2).map(|i| dock.view(i)).collect();
            all.extend((0..8).map(|i| dock.tool(i)));
            all.extend((0..8).map(|i| dock.desk(i)));
            for (i, a) in all.iter().enumerate() {
                assert!(dock.frame().contains_rect(*a), "{w}: {a:?}");
                for b in &all[..i] {
                    assert!(!a.shrink(0.5).intersects(*b), "{w}: {a:?} on {b:?}");
                }
            }
            // The widest menu fits between the map and a side panel.
            let tray = dock.tray(Tray::width(6, Tray::WIDE), true, SIDE);
            assert!(tray.left() >= MAP.x && tray.right() <= w - SIDE, "{w}");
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
