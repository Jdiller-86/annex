//! One reversible renovation, shared across the Build and Buy trays.
//! A red preview and its message come from the same checks as a click.
mod build;
mod copy;
mod design;
use crate::life::style::Look as Finish;
mod samples;
mod shop;
mod site;

use super::*;
use crate::life::draw::Walls;
use Command as C;
use catalogue::{FINISHES, Product, ROOMS, Room, SHOP};
use house::{Edge, Face, Flight, Item, Roof, SURFACES, Tool};
const HEIGHT: f32 = 286.;
const EXTRA: f32 = 102.;
struct StairGuide {
    level: u8,
    sites: Vec<Flight>,
    index: usize,
}

pub(in crate::life::desk) struct Project {
    stairs: Option<StairGuide>,
    previous_walls: Option<Walls>,
    tool: Tool,
    turn: u8,
    drag: Option<Vec2>,
    picked: Option<u32>,
    category: Option<Room>,
    storage: bool,
    search: String,
    page: usize,
    sort: u8,
    finish: u8,
    flooring: u8,
    section: usize,
    ready: Why,
    cost: Option<Result<i64, &'static str>>,
    down: bool,
    took: bool,
    pub(super) compact: bool,
    pub(super) expanded: bool,
    uses: bool,
    group: Option<shop::Group>,
    pinned: bool,
    affordable: bool,
    affordable_funds: i64,
    favorites: Vec<Product>,
    patterns: std::collections::HashMap<Product, (u8, Finish)>,
    design: Option<design::Draft>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            stairs: None,
            previous_walls: None,
            tool: Tool::Select,
            turn: 0,
            drag: None,
            picked: None,
            category: Some(Room::Living),
            storage: false,
            search: String::new(),
            page: 0,
            sort: 0,
            finish: 10,
            flooring: 1,
            section: 0,
            ready: Ok(()),
            cost: None,
            down: false,
            took: false,
            compact: false,
            expanded: false,
            uses: false,
            group: None,
            pinned: false,
            affordable: false,
            affordable_funds: 0,
            favorites: Vec::new(),
            patterns: Default::default(),
            design: None,
        }
    }
}
impl Project {
    pub(super) fn sample_section(&mut self, n: usize) -> &'static str {
        let room = ROOMS[n % ROOMS.len()];
        self.category = Some(room);
        self.page = n / ROOMS.len();
        self.expanded = true;
        room.name()
    }
    pub(super) fn reset(&mut self) {
        *self = Self {
            favorites: std::mem::take(&mut self.favorites),
            ..Default::default()
        };
    }
    pub(super) fn height(&self, pane: Pane) -> f32 {
        if self.design.is_some() {
            HEIGHT
        } else if self.compact {
            61.
        } else if self.expanded && pane == Pane::Shop {
            HEIGHT + EXTRA
        } else {
            HEIGHT
        }
    }
    pub(super) fn structure(&mut self) {
        self.section = 0;
    }
    pub(super) fn outside(&self) -> bool {
        self.section == 3
    }
    pub(super) fn finish_sample(&self) -> Option<Change> {
        if !self.outside() {
            return None;
        }
        match self.tool {
            Tool::Roof(r) => Some(Change::Roof(r, self.finish)),
            Tool::Exterior => Some(Change::Siding(self.finish)),
            _ => None,
        }
    }
    pub(super) fn switch(&mut self, pane: Pane) {
        self.design = None;
        self.clear_cursor();
        if pane != Pane::Shop {
            self.expanded = false;
        }
        self.compact = false;
    }
    pub(super) fn back(&mut self) -> bool {
        if self.design.take().is_some() {
            true
        } else if self.down {
            self.cancel_drag();
            true
        } else if self.tool != Tool::Select || self.picked.is_some() {
            self.clear_cursor();
            true
        } else if self.expanded && !self.compact {
            self.expanded = false;
            true
        } else if self.compact {
            self.compact = false;
            true
        } else {
            false
        }
    }
    pub(super) fn cancel_drag(&mut self) {
        self.down = false;
        self.took = false;
        self.drag = None;
    }
    pub(super) fn clear_cursor(&mut self) {
        self.stairs = None;
        self.tool = Tool::Select;
        self.picked = None;
        self.cost = None;
        self.cancel_drag();
    }
    pub(super) fn turn(&mut self) {
        if let Some(draft) = &mut self.design {
            draft.turn();
        } else {
            self.turn = (self.turn + 1) % 4;
        }
    }
    pub(super) fn apply(&mut self, g: &mut Game, c: Change) -> Why {
        let cash = g.life.family().ok_or("Enter a home first")?.cash;
        let tx = g.life.build.as_mut().ok_or("Open Build or Buy first")?;
        tx.apply(c, cash)?;
        self.stairs = None;
        self.ready = tx.ready().map(|_| ());
        self.cost = None;
        match c {
            Change::Store(_) | Change::Sell(_) => {
                self.picked = None;
            }
            Change::Move(id, ..) => {
                self.clear_cursor();
                self.picked = Some(id);
            }
            Change::Buy(_) => {
                self.picked = None;
            }
            Change::NewLevel => {
                g.life.view.level = Some(tx.plan.levels.len() as u8 - 2);
                g.life.view.roof = false;
                self.tool = Tool::Stairs;
                self.section = 1;
            }
            Change::Stairs(l, _) => {
                self.clear_cursor();
                g.life.view.level = Some(l + 1);
            }
            Change::RemoveLevel => {
                g.life.view.level = Some(tx.plan.levels.len() as u8 - 1);
                self.clear_cursor();
            }
            Change::Roof(..) | Change::Siding(..) => {
                self.clear_cursor();
                if matches!(c, Change::Siding(_)) {
                    self.tool = Tool::Exterior;
                }
                g.life.view.roof = true;
            }
            _ => {}
        }
        g.life.view.ghost = None;
        g.life.view.hover = None;
        g.life.remodel();
        Ok(())
    }
    pub(super) fn refresh(&mut self, g: &Game) {
        let siding = self.tool == Tool::Exterior;
        self.clear_cursor();
        if self.outside()
            && let Some(h) = g.life.plan()
        {
            if siding {
                self.tool = Tool::Exterior;
                self.finish = h.siding;
            } else {
                self.finish = h.roof_finish;
            }
        }
        self.ready = g
            .life
            .build
            .as_ref()
            .map_or(Ok(()), |d| d.ready().map(|_| ()));
    }
    pub(super) fn restore_walls(&mut self, g: &mut Game) {
        if let Some(previous) = self.previous_walls.take()
            && g.life.view.walls == Walls::Up
        {
            g.life.view.walls = previous;
        }
    }
    // A cut wall also hides its curtains and pictures. Bring it back
    // while hanging an object, then recover the player's original view.
    fn show_mounts(&mut self, g: &mut Game) {
        let hanging = match self.tool {
            Tool::Place(product) => product.spec().form.place() == catalogue::Place::Wall,
            Tool::Move(id) => g
                .life
                .plan()
                .and_then(|h| h.item(id))
                .is_some_and(|i| i.form().place() == catalogue::Place::Wall),
            _ => false,
        };
        if !hanging {
            self.restore_walls(g);
        } else if self.previous_walls.is_none() {
            self.previous_walls = Some(g.life.view.walls);
            g.life.view.walls = Walls::Up;
        }
    }
    pub(super) fn show(
        &mut self,
        g: &mut Game,
        ui: &mut Ui,
        pane: Pane,
        images: &mut ImageStore,
        typing: &mut bool,
    ) -> Option<Command> {
        let p = ui.painter().clone();
        let screen = ui.max_rect();
        let h = self.height(pane);
        let dock = rect(10., screen.bottom() - h, screen.width() - 20., h - 10.);
        let top = rect(10., 10., screen.width() - 20., 46.);
        for panel in [top, dock] {
            g.tools.blocks.push(panel);
            card(&p, panel);
        }
        let h = dock.height();
        self.show_mounts(g);
        let tx = g.life.build.as_ref()?;
        let family = g.life.family()?;
        if self.design.is_some() {
            *typing = false;
            return self.design_tray(ui, g, images, top, dock);
        }
        let mut command = None;
        let r = top.shrink2(v(7., 7.));
        if labeled(
            ui,
            inset(r, 0., 0., 90., 32.),
            Icon::Shop,
            "Buy",
            pane == Pane::Shop,
        )
        .clicked()
        {
            command = Some(C::Switch(Pane::Shop));
        }
        if labeled(
            ui,
            inset(r, 92., 0., 90., 32.),
            Icon::Build,
            "Build",
            pane == Pane::Build,
        )
        .clicked()
        {
            command = Some(C::Switch(Pane::Build));
        }
        for (i, (ic, tip)) in [
            (Icon::Undo, "Undo  ·  Ctrl Z"),
            (Icon::Redo, "Redo  ·  Ctrl Y"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = inset(r, 190. + 35. * i as f32, 0., 33., 32.);
            if icon(ui, b, ic, false, tip) {
                command = Some(C::Undo(i == 1));
            }
        }
        let w = r.width();
        let funds = inset(r, w - 448., 0., 206., 32.);
        well(&p, funds);
        txt(
            &p,
            funds.left() + 8.,
            funds.center().y,
            "Balance",
            14.,
            SOFT,
        );
        tail(
            &p,
            funds.right() - 9.,
            funds.center().y,
            money(family.cash - tx.cost),
            16.,
            GRASS,
        );
        if button(ui, inset(r, w - 238., 0., 96., 32.), "Cancel", false) {
            command = Some(C::Discard);
        }
        let finish = inset(r, w - 138., 0., 138., 32.);
        if action(
            ui,
            finish,
            "Apply & play",
            if self.ready.is_ok() { GOLD } else { BAD },
        ) {
            command = Some(C::Commit(true));
        }
        let amount = inset(r, w - 608., 0., 157., 32.);
        well(&p, amount);
        txt(
            &p,
            amount.left() + 9.,
            amount.center().y,
            if tx.cost < 0 { "Credit" } else { "Cost" },
            13.,
            SOFT,
        );
        tail(
            &p,
            amount.right() - 8.,
            amount.center().y,
            money(tx.cost.abs()),
            15.,
            GOLD,
        );
        let place = inset(r, 267., 0., w - 880., 32.);
        let status = if self.tool == Tool::Stairs
            && self.ready.is_err()
            && (g.life.shown() as usize + 1) < tx.plan.levels.len()
            && tx.plan.levels[g.life.shown() as usize].stairs.is_empty()
        {
            format!(
                "Connect floors {} and {}",
                g.life.shown() + 1,
                g.life.shown() + 2
            )
        } else if let Err(why) = self.ready {
            why.to_string()
        } else {
            format!(
                "Paused   ·   {}   ·   {}",
                hm(g.life.world.as_ref()?.clock.now),
                family.address.title()
            )
        };
        fit_text(
            &p,
            place,
            &status,
            13.5,
            if self.ready.is_ok() { SOFT } else { BAD },
        );
        ui.interact(place, ui.scope_id().with("route-check"), Sense::hover())
            .help(status);

        if !self.compact {
            let middle = inset(dock, 7., 7., w, h - 56.);
            let inside = middle.shrink2(v(4., 2.));
            divider(&p, rect(middle.left(), middle.bottom() + 2., w, 1.));
            if pane == Pane::Shop {
                self.affordable_funds = family.cash - tx.cost;
                if let Some(c) = self.shop(ui, inside, &tx.plan, images, typing) {
                    command = Some(c);
                }
            } else if let Some(c) = self.build(ui, inside, tx, g.life.view.roof, g.life.shown()) {
                command = Some(c);
            }
        }
        let bar = rect(dock.left() + 7., dock.bottom() - 41., w, 34.);
        if icon(
            ui,
            inset(bar, 0., 0., 31., 34.),
            if self.compact { Icon::Up } else { Icon::Down },
            false,
            if self.compact {
                "Show tools"
            } else {
                "Hide catalog and tools"
            },
        ) {
            self.compact = !self.compact;
        }
        let b = |x, w| inset(bar, x, 0., w, 34.);
        if pane == Pane::Build && self.outside() && !tx.plan.frame.flat {
            if labeled(
                ui,
                b(36., 166.),
                Icon::House,
                if g.life.view.roof {
                    "Look inside"
                } else {
                    "View exterior"
                },
                false,
            )
            .clicked()
            {
                command = Some(C::Roof);
            }
            fit_text(
                &p,
                b(215., w - 225.),
                "Drag with the right mouse button to orbit   ·   Scroll to zoom   ·   X to switch views",
                13.5,
                SOFT,
            );
            g.life.view.hover = None;
            g.life.view.ghost = None;
            return command;
        }
        for (i, (tool, symbol, name)) in [
            (Tool::Select, Icon::Move, "Select / move"),
            (Tool::Store, Icon::Storage, "Store"),
            (Tool::Sell, Icon::Trash, "Sell"),
            (Tool::Brush, Icon::Paint, "Finish"),
        ]
        .into_iter()
        .enumerate()
        {
            let area = if i == 0 {
                b(34., 132.)
            } else {
                b(168. + (i - 1) as f32 * 91., 89.)
            };
            if labeled(ui, area, symbol, name, self.tool == tool).clicked() {
                self.clear_cursor();
                self.tool = tool;
                if g.life.view.roof {
                    command = Some(C::Roof);
                }
            }
        }
        if icon(ui, b(445., 33.), Icon::Rotate, false, "Rotate 90°   ·   R") {
            self.turn();
        }
        let level = g.life.shown();
        let count = tx.plan.levels.len();
        if icon(ui, b(w - 294., 33.), Icon::Down, false, "Down a floor") {
            command = Some(C::Level(-1));
        }
        mid(
            &p,
            b(w - 260., 63.),
            format!("{} / {count}", level + 1),
            14.,
            PAPER,
        );
        if icon(ui, b(w - 195., 33.), Icon::Up, false, "Up a floor") {
            command = Some(C::Level(1));
        }
        let walls = b(w - 158., 111.);
        if button(ui, walls, g.life.view.walls.label(), false) {
            command = Some(C::Walls);
        }
        ui.interact(walls, ui.scope_id().with("see-curtains"), Sense::hover())
            .help("Switch wall height. Choose Walls up to see pictures and curtains.");
        if icon(
            ui,
            b(w - 44., 44.),
            Icon::Roof,
            g.life.view.roof,
            "Toggle roof   ·   X",
        ) {
            command = Some(C::Roof);
        }
        let tool = self.hint(&tx.plan);
        let hint = b(489., w - 793.);
        fit_text(&p, hint, &tool, 13.4, FOAM);
        ui.interact(hint, ui.scope_id().with("placing-name"), Sense::hover())
            .help(tool);
        self.preview(g, ui, dock);
        command
    }
}
