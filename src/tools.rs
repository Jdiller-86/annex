//! Interaction state and edit transactions shared by the desktop and replay tests.
mod angles;
mod commutes;
pub(crate) mod ground;
use crate::{
    city::{City, Service, Zone},
    construction::{PREVIEW, outline, rgb, sections},
    game::Game,
    land::world,
    mesh::{Instance, Shape},
    road::interchange::{Design, Layout},
    road::{self, RoadKind, Stroke},
};
use glam::{Vec2, Vec2Swizzles, vec2, vec3};
pub(crate) use ground::{Ground, Look, Sweep};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool {
    #[default]
    Inspect,
    Road(RoadKind),
    Junction(Design),
    Zone(Zone),
    /// Take the zoning off empty plots.
    Unzone,
    Place(Service),
    Remove,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub enum Pane {
    #[default]
    None,
    Data,
    Budget,
    Trends,
    Region,
    Climate,
    Help,
    City,
    Districts,
    Transit,
    Career,
}
pub enum Edit {
    Construction {
        old: Box<City>,
        cost: i64,
    },
    Districts(Box<crate::district::Districts>),
    Lines {
        old: Vec<crate::transit::Line>,
        cost: i64,
    },
}

/// A map annotation only lives until the next construction edit or tool
/// change. Its index refers to the unchanged network or parcel list.
#[derive(Clone, Copy)]
pub enum Problem {
    Link {
        index: usize,
        upgrade_cost: Option<i64>,
    },
    Parcel(crate::overlay::Layer, usize),
}

pub struct Tools {
    pub planner: crate::district::Planner,
    pub problem: Option<Problem>,
    pub region: crate::region::Desk,
    pub pane: Pane,
    pub lines: crate::hud::LineEditor,
    pub chart: crate::hud::Chart,
    pub current: Tool,
    pub stroke: Stroke,
    /// Size of the blocks which the Blocks stroke lays out, and whether
    /// their long sides run up the map.
    pub block: road::Block,
    pub turned: bool,
    /// Snap to the building grid. The grid itself always shows.
    pub grid: bool,
    pub density: u8,
    pub sweep: Sweep,
    pub frontage: crate::city::plots::Frontage,
    pub ground: Ground,
    pub drag: Option<Vec2>,
    pub curve: Option<[Vec2; 2]>,
    pub feedback: Option<Result<String, &'static str>>,
    pub selected: Option<Vec2>,
    pub trace: Option<commutes::Trace>,
    pub moving: Option<usize>,
    pub blocks: Vec<egui::Rect>,
    pub pixels: f32,
    /// Top left corner of the open side panel, and the open build menu.
    pub desk: egui::Pos2,
    /// Top left corner of the inspector or district list.
    pub list: egui::Pos2,
    pub tray: crate::hud::dock::Tray,
    pub message: String,
    pub message_until: f32,
    pub file_error: bool,
    pub history: Vec<Edit>,
    pub alerts_page: usize,
    /// The data map opened by picking a tool, closed again with that tool.
    pub guide: Option<crate::overlay::Layer>,
}

impl Default for Tools {
    fn default() -> Self {
        Self {
            planner: Default::default(),
            pane: Pane::None,
            lines: Default::default(),
            chart: Default::default(),
            problem: None,
            region: Default::default(),
            current: Tool::Road(RoadKind::Street),
            stroke: Stroke::Line,
            block: Default::default(),
            turned: false,
            grid: true,
            density: 1,
            sweep: Default::default(),
            frontage: Default::default(),
            ground: Default::default(),
            drag: None,
            curve: None,
            feedback: None,
            selected: None,
            trace: None,
            moving: None,
            blocks: Vec::new(),
            pixels: 1.,
            desk: egui::Pos2::ZERO,
            list: egui::Pos2::ZERO,
            tray: Default::default(),
            message: String::new(),
            message_until: 0.,
            file_error: false,
            history: Vec::new(),
            alerts_page: 0,
            guide: None,
        }
    }
}

impl Tools {
    pub(crate) fn remember(&mut self, edit: Edit) {
        self.history.push(edit);
        if self.history.len() > 12 {
            self.history.remove(0);
        }
    }

    pub fn choose(&mut self, tool: Tool) {
        self.cancel();
        if self.pane == Pane::Districts {
            self.pane = Pane::None;
            self.planner.rename = None;
            self.planner.confirm = false;
        }
        if self.pane == Pane::Transit {
            self.pane = Pane::None;
            self.lines = Default::default();
        }
        if matches!(tool, Tool::Junction(_)) && !self.file_error {
            self.message_until = 0.;
        }
        self.moving = None;
        self.current = tool;
        self.problem = None;
        self.selected = None;
    }
    pub fn cancel(&mut self) {
        self.region.proposal = None;
        self.drag = None;
        self.curve = None;
        self.feedback = None;
        self.ground.release();
    }
    /// Highways have no frontage, so they have no use for blocks.
    pub fn stroke_for(&self, kind: RoadKind) -> Stroke {
        match self.stroke {
            Stroke::Blocks if kind == RoadKind::Highway => Stroke::Line,
            stroke => stroke,
        }
    }
    /// Tests and replays name a point in a side panel as if its corner was
    /// at (1060, 90), wherever the panel stands now.
    pub fn pane_point(&self, x: f32, y: f32) -> egui::Pos2 {
        self.desk + egui::vec2(x - 1060., y - 90.)
    }
    pub fn blocks_world(&self, p: Vec2) -> bool {
        let point = egui::pos2(p.x / self.pixels, p.y / self.pixels);
        self.blocks.iter().any(|r| r.contains(point))
    }
}

impl Game {
    fn grid_enabled(&self) -> bool {
        self.tools.grid
            && !self.keys.contains(&KeyCode::ShiftLeft)
            && !self.keys.contains(&KeyCode::ShiftRight)
    }

    /// Blocks along the road that the drag began on, or along the map.
    fn block_lines(&self, a: Vec2, p: Vec2, kind: RoadKind) -> (Vec<[Vec2; 2]>, [usize; 2]) {
        let axis = match self.city.roads.closest(a, 1.) {
            Some(_) => self.area_axis(a),
            None => Vec2::X,
        };
        let size = self.tools.block.size(kind);
        let size = if self.tools.turned { size.yx() } else { size };
        road::blocks(a, p, axis, size)
    }

    fn road_lines(&self, start: Option<Vec2>, p: Vec2, kind: RoadKind) -> Vec<[Vec2; 2]> {
        if let Some(ends) = self.tools.curve {
            let [a, b] = road::outward(ends);
            return road::paths(a, b, Stroke::Curve, Some(p));
        }
        let stroke = self.tools.stroke_for(kind);
        if let Some(a) = start {
            if stroke == Stroke::Blocks {
                return self.block_lines(a, p, kind).0;
            }
            if a.distance_squared(p) >= 16. || stroke != Stroke::Line {
                return road::paths(a, p, stroke, None);
            }
        }
        if stroke == Stroke::Line
            && let Some((i, _)) = self.city.roads.closest(p, 0.45)
        {
            let edge = self.city.roads.edges[i];
            if edge.kind != kind {
                return vec![self.city.roads.ends(edge)];
            }
        }
        Vec::new()
    }

    pub fn tell(&mut self, msg: impl Into<String>) {
        self.tools.file_error = false;
        self.tools.message = msg.into();
        self.tools.message_until = self.seconds + 3.1;
    }

    pub(crate) fn file_error(&mut self, msg: String) {
        self.tell(msg);
        self.tools.file_error = true;
        self.tools.message_until = self.seconds + 5.;
    }

    pub fn undo(&mut self) {
        if self.tools.moving.is_some() {
            self.pick_tool(Tool::Inspect);
        }
        let Some(edit) = self.tools.history.pop() else {
            return;
        };
        self.tools.lines = Default::default();
        match edit {
            Edit::Lines { old, cost } => {
                let previous = std::mem::replace(&mut self.city.transit_lines, old);
                self.city.cash += cost;
                self.refresh_lines(&previous);
                self.tell("Last line change undone");
            }
            Edit::Districts(previous) => {
                let before = std::mem::replace(&mut self.city.districts, *previous);
                self.tools.planner.rename = None;
                self.tools.planner.confirm = false;
                self.sync_districts(&before);
                self.tools.cancel();
                self.tell("District change undone");
            }
            Edit::Construction { mut old, cost } => {
                // Reverse only the transaction. Preserve money earned, the clock,
                // tax changes and subsequent growth on unchanged frontages.
                let live: std::collections::HashMap<_, _> =
                    self.city.lots.iter().map(|l| (l.seed, l)).collect();
                for old_lot in &mut old.lots {
                    if let Some(&lot) = live.get(&old_lot.seed)
                        && lot.parcel.pos == old_lot.parcel.pos
                        && lot.zone == old_lot.zone
                        && lot.density == old_lot.density
                    {
                        *old_lot = lot.clone();
                    }
                }
                old.tick = self.city.tick;
                old.months = std::mem::take(&mut self.city.months);
                old.taxes = self.city.taxes;
                old.council = self.city.council.clone();
                old.trade = self.city.trade;
                old.progress = self.city.progress;
                old.cash = self.city.cash + cost;
                // The inspector follows a moved building back to its original
                // site. A newly built facility no longer exists after undo.
                if let Some(p) = self.tools.selected
                    && let Some(i) = self.city.sites.iter().position(|s| s.parcel.pos == p)
                {
                    self.tools.selected = old
                        .sites
                        .get(i)
                        .filter(|s| s.kind == self.city.sites[i].kind)
                        .map(|s| s.parcel.pos);
                }
                let previous = std::mem::replace(&mut self.city, *old);
                self.refresh_edit(&previous);
                self.tools.cancel();
                self.tell("Last construction undone");
            }
        }
    }

    /// Pick a tool from the toolbar. Facilities show who needs them while
    /// placing, then return to the ordinary view. A map chosen by the player
    /// stays open.
    pub fn pick_tool(&mut self, tool: Tool) {
        use crate::{city::Service, overlay::Layer};
        let layer = match tool {
            Tool::Place(Service::Bus | Service::Metro) => Some(Layer::Traffic),
            Tool::Place(service) => Some(Layer::for_service(service)),
            _ => None,
        };
        if self.overlay == Layer::None || self.tools.guide == Some(self.overlay) {
            self.overlay = layer.unwrap_or(Layer::None);
            self.tools.guide = layer;
        }
        self.tools.choose(tool);
    }

    pub(crate) fn start_move(&mut self, i: usize) {
        let kind = self.city.sites[i].kind;
        self.tools.pane = Pane::None;
        self.pick_tool(Tool::Place(kind));
        self.tools.moving = Some(i);
        self.tell(format!(
            "Move {}   ·   Choose new frontage or right-click to cancel",
            kind.name().to_lowercase()
        ));
    }

    pub fn rebuild(&mut self) {
        self.scene.rebuild(&self.city, &self.land);
        self.analyze();
    }

    fn refresh_edit(&mut self, previous: &City) {
        if self.tools.trace.is_some() && self.city.roads != previous.roads {
            self.tools.trace = None;
        }
        self.tools.problem = None;
        self.tools.lines = Default::default();
        self.tools.ground.forget();
        let (city, land) = (&self.city, &self.land);
        let mut geometry = || {
            self.scene.edit(city, land, previous);
            self.traffic.edit_roads(&city.roads, &previous.roads, land);
        };
        // Road geometry can be prepared alongside network analysis. Only
        // bus service and demand need the new network.
        if city.lots.len() >= 1000 {
            crate::jobs::pool().join(geometry, || self.simulation.edit(city, previous, land));
        } else {
            geometry();
            self.simulation.edit(city, previous, land);
        }
        self.traffic.refresh_edit(city, &self.simulation);
        self.uploaded = None;
    }

    /// Once a month a few pairs of small plots make way for larger buildings.
    pub(crate) fn join_plots(&mut self) {
        let simulation = &self.simulation;
        if let Some(old) = simulation.combine(&mut self.city) {
            // The join can renumber every lot after the sold pair. Record
            // the other new buildings before refresh_edit resets their IDs.
            if simulation.redeveloped.contains(&true) {
                self.scene
                    .redevelop(&old, &self.land, &simulation.redeveloped);
            }
            self.refresh_edit(&old);
        }
    }

    fn analyze(&mut self) {
        self.tools.trace = None;
        self.simulation = crate::simulation::Simulation::new(&self.city, &self.land);
        self.traffic = crate::traffic::Traffic::new(&self.city, &self.land, &self.simulation);
        self.problems.reset();
        self.uploaded = None;
        self.tools.ground.clear();
    }

    fn snapped(&self, p: Vec2) -> Vec2 {
        if let Tool::Junction(design) = self.tools.current {
            if design == Design::Diamond
                && self.scene.has_flyover
                && let Some((_, center)) = self.city.roads.overpass_near(p, 24.)
            {
                return center;
            }
            return self.city.roads.snap(p, self.grid_enabled(), 24.);
        }
        if matches!(self.tools.current, Tool::Road(_)) && self.tools.curve.is_none() {
            let grid = self.grid_enabled();
            let p = if grid { self.snap_border(p) } else { p };
            self.city
                .roads
                .snap(p, grid, (self.camera.distance * 0.014).clamp(6., 18.))
        } else if let Tool::Place(kind) = self.tools.current {
            self.settle(p, kind)
        } else {
            p
        }
    }

    pub fn target_world(&self, size: [u32; 2]) -> Option<Vec2> {
        if self.cursor == Vec2::NEG_ONE {
            return None;
        }
        let terrain = self.cursor_world(size);
        if self.tools.pane == Pane::Districts {
            return terrain;
        }
        // Strokes on a deck must hit the protected link. Terrain picking
        // alone can edit a distant road behind the bridge. Only Inspect
        // and Clear pick buildings.
        let deck_only = !matches!(self.tools.current, Tool::Inspect | Tool::Remove)
            || self.overlay == crate::overlay::Layer::Traffic;
        if deck_only && !self.scene.has_flyover {
            return terrain;
        }
        let view = self.view(size);
        let uv = self.cursor / vec2(size[0] as f32, size[1] as f32);
        let ray = view.ray(uv);
        let limit = terrain.map_or(view.far, |p| self.land.ground(p).distance(view.eye) + 0.08);
        self.scene
            .pick_structure(&self.city, &self.land, &view, ray, limit, deck_only)
            .or(terrain)
    }

    pub fn mouse(&mut self, pressed: bool, size: [u32; 2]) {
        #[cfg(feature = "households")]
        if self.household_pointer(pressed, size) {
            return;
        }
        if self.clean || self.slots.modal() || self.tools.blocks_world(self.cursor) {
            if !pressed {
                self.tools.drag = None;
            }
            return;
        }
        if self.tools.pane == Pane::Transit {
            self.transit_mouse(pressed, size);
            return;
        }
        if self.marker_mouse(pressed) {
            self.tools.drag = None;
            return;
        }
        let Some(p) = self.target_world(size) else {
            self.tools.cancel();
            return;
        };
        let p = self.snapped(p);
        if pressed {
            self.tools.drag = Some(p);
            return;
        }
        let Some(start) = self.tools.drag else {
            return;
        };
        if let Tool::Road(kind) = self.tools.current
            && self.tools.stroke_for(kind) == Stroke::Curve
            && self.tools.curve.is_none()
        {
            self.tools.drag = None;
            if start.distance(p) > 12. {
                self.tools.curve = Some([start, p]);
                self.tell("Move to shape the bend, then click to build");
            }
            return;
        }
        self.apply_tool(start, p);
        self.tools.cancel();
    }

    pub fn apply_tool(&mut self, a: Vec2, p: Vec2) {
        if self.tools.pane == Pane::Districts {
            return self.district_drag(a, p);
        }
        let tool = self.tools.current;
        if tool == Tool::Inspect {
            self.tools.problem = None;
            self.problems.open = None;
            self.tools.selected = Some(p);
            return;
        }
        let locked = self.city.tool_lock(tool).or_else(|| match tool {
            Tool::Zone(_) => self.city.density_lock(self.tools.density),
            _ => None,
        });
        if let Some(reason) = locked {
            self.sound.play(crate::sound::Cue::Error);
            self.tell(reason);
            return;
        }
        let old = self.city.clone();
        let result = match tool {
            Tool::Junction(design) => {
                let layout = Layout::at(&self.city.roads, design, a, p, self.grid_enabled());
                layout
                    .build(&mut self.city, &self.land)
                    .map(|cost| format!("{} built   −{}", design.name(), crate::hud::money(cost)))
            }
            Tool::Road(kind) => {
                let lines = self.road_lines(Some(a), p, kind);
                self.city
                    .road(&self.land, &lines, kind)
                    .map(|cost| format!("{} built   −${cost}", kind.name()))
            }
            Tool::Zone(z) => self.zone_choice(Some(a), p).map(|plan| {
                let n = self.city.assign(plan, z, self.tools.density);
                format!("{} zoned", crate::hud::plots(n, z.name()))
            }),
            Tool::Unzone => self.zone_choice(Some(a), p).map(|plan| {
                let n = self.city.unzone(plan.changes);
                format!("{n} plots cleared")
            }),
            Tool::Place(kind) if self.tools.moving.is_some() => {
                let i = self.tools.moving.unwrap();
                self.city.relocate(&self.land, p, kind, i).map(|_| {
                    self.pick_tool(Tool::Inspect);
                    self.tools.selected = Some(self.city.sites[i].parcel.pos);
                    format!(
                        "{} moved   −{}",
                        kind.name(),
                        crate::hud::money(kind.removal())
                    )
                })
            }
            Tool::Place(kind) => self
                .city
                .place(&self.land, p, kind)
                .map(|_| format!("{} built   −${}", kind.name(), kind.price())),
            Tool::Remove => self.city.demolish(p).map(String::from),
            Tool::Inspect => unreachable!(),
        };
        self.finish_edit(old, result);
    }

    pub(crate) fn finish_edit(&mut self, old: City, result: Result<String, &'static str>) {
        match result {
            #[cfg(feature = "households")]
            Ok(_) if !self.life.permits(&old, &self.city) => {
                self.city = old;
                self.tell(
                    "People live here. Move their household before clearing or changing this plot.",
                );
            }
            Ok(_) if !self.city.within_region_limits() => {
                self.city = old;
                self.tell("Region limit reached. Clear some space first.");
            }
            Ok(mut msg) => {
                use crate::sound::Cue;
                self.sound.play(match self.tools.current {
                    Tool::Zone(_) => Cue::Zone,
                    Tool::Remove | Tool::Unzone => Cue::Clear,
                    _ => Cue::Build,
                });
                let before = self
                    .simulation
                    .region
                    .borders
                    .each_ref()
                    .map(|b| b.gates.len());
                let interrupted = self
                    .simulation
                    .network
                    .lines
                    .interrupted(&old.transit_lines);
                let extended = self.city.roads.edges.len() > old.roads.edges.len();
                self.refresh_edit(&old);
                self.border_feedback(before, &mut msg);
                self.tools.remember(Edit::Construction {
                    cost: old.cash - self.city.cash,
                    old: Box::new(old),
                });
                let cuts = self
                    .simulation
                    .network
                    .lines
                    .interrupted(&self.city.transit_lines);
                if cuts > interrupted {
                    self.tell(format!(
                        "{msg}   ·   Transit interrupted. Press T to inspect"
                    ));
                } else if cuts < interrupted && extended {
                    self.tell(format!("{msg}   ·   Transit reconnected"));
                } else {
                    self.tell(msg);
                }
            }
            Err(msg) => {
                self.sound.play(crate::sound::Cue::Error);
                self.tell(msg);
            }
        }
    }

    pub fn preview(&mut self, size: [u32; 2]) {
        self.tools.feedback = None;
        self.show_ground();
        // After a large edit let the committed result appear before
        // previewing the next block. Input itself always uses live plots.
        if std::mem::take(&mut self.tools.ground.edited)
            && self.city.lots.len() >= 1000
            && self.tools.drag.is_none()
            && self.building()
        {
            return;
        }
        if self.clean
            || self.slots.modal()
            || self.tools.pane == Pane::Transit
            || self.problems.hover.is_some()
            || self.tools.blocks_world(self.cursor)
        {
            return;
        }
        let Some(p) = self.target_world(size).map(|p| self.snapped(p)) else {
            return;
        };
        if self.tools.pane == Pane::Districts {
            return self.district_preview(p);
        }
        let locked = self.city.tool_lock(self.tools.current);
        if let Some(reason) = locked {
            self.tools.feedback = Some(Err(reason));
            return;
        }
        let lines = if let Tool::Road(kind) = self.tools.current {
            // Blocks show the first of them before the button goes down.
            let blocks = self.tools.stroke_for(kind) == Stroke::Blocks;
            self.road_lines(self.tools.drag.or(blocks.then_some(p)), p, kind)
        } else {
            Vec::new()
        };
        let opened = if let Tool::Road(kind) = self.tools.current {
            self.future_plots(&lines, kind)
        } else {
            0
        };
        let choice = match self.tools.current {
            Tool::Zone(_) | Tool::Unzone => Some(self.zone_choice(self.tools.drag, p)),
            _ => None,
        };
        let [cols, rows] = match self.tools.current {
            Tool::Road(kind) if self.tools.stroke_for(kind) == Stroke::Blocks => {
                self.block_lines(self.tools.drag.unwrap_or(p), p, kind).1
            }
            _ => [0; 2],
        };
        let corners = self.area_corners(self.tools.drag.unwrap_or(p), p);
        let grid = self.grid_enabled();
        let out = &mut self.dynamic;
        let w = (self.camera.distance / 425.).clamp(0.33, 8.);
        let red = vec3(1., 0.36, 0.22);
        match self.tools.current {
            Tool::Junction(design) => {
                let center = self.tools.drag.unwrap_or(p);
                if self.tools.drag.is_none()
                    && self
                        .city
                        .roads
                        .closest(center, road::JOIN)
                        .is_some_and(|(id, _)| self.city.roads.edges[id].junction.is_some())
                    && !(design == Design::Diamond
                        && self.city.roads.overpass_near(center, road::JOIN).is_some())
                {
                    // Don't cover the result of a placement with a red
                    // duplicate of itself while the pointer is still there.
                    if self.seconds >= self.tools.message_until {
                        self.tools.feedback = Some(Err(
                            "Junction already here. Extend roads from its outer ends.",
                        ));
                    }
                    return;
                }
                let layout = Layout::at(&self.city.roads, design, center, p, grid);
                let plan = layout.plan(&self.city, &self.land);
                crate::construction::preview_junction(out, &self.land, &layout, plan.is_ok());
                self.tools.feedback = Some(plan.map(|plan| {
                    let credit = if plan.reused > 0 {
                        format!("   ·   {} reused", crate::hud::money(plan.reused))
                    } else {
                        String::new()
                    };
                    let placement = if self.tools.drag.is_some() {
                        "Release to build"
                    } else if plan.upgrade.is_some() {
                        "Click to add ramps"
                    } else if layout.two_highways() {
                        "Drag along the highway to raise"
                    } else if design == Design::Ramps && plan.reused > 0 {
                        "Drag to either side"
                    } else if plan.reused > 0 {
                        "Click to build"
                    } else {
                        "Click to build or drag to rotate"
                    };
                    format!(
                        "{}   ·   {}{credit}   ·   {placement}",
                        design.name(),
                        crate::hud::money(plan.cost)
                    )
                }));
            }
            Tool::Road(kind) => {
                let validation = self.city.road_plan(&self.land, &lines, kind);
                if !lines.is_empty() {
                    let action = if self.tools.stroke_for(kind) == Stroke::Blocks {
                        let s = if cols * rows == 1 { "" } else { "s" };
                        format!("{cols} × {rows} block{s}   ·   {opened} new plots   ·   ")
                    } else if self.tools.drag.is_none() && self.tools.curve.is_none() {
                        "Click to convert   ·   ".to_owned()
                    } else if opened > 0 {
                        format!("{opened} new plots   ·   ")
                    } else {
                        String::new()
                    };
                    self.tools.feedback = Some(
                        validation
                            .as_ref()
                            .map(|plan| {
                                let resize = if plan.setbacks.is_empty() {
                                    String::new()
                                } else {
                                    format!("   ·   Trims {} front yards", plan.setbacks.len())
                                };
                                let resize = if plan.vacant.is_empty() {
                                    resize
                                } else {
                                    format!(
                                        "{resize}   ·   Replaces {} empty plots",
                                        plan.vacant.len()
                                    )
                                };
                                format!(
                                    "{action}{} m   ·   {}{resize}",
                                    lines.iter().map(|[a, b]| a.distance(*b)).sum::<f32>() as u32,
                                    crate::hud::money(plan.cost)
                                )
                            })
                            .map_err(|e| *e),
                    );
                }
                let tint = if validation.is_ok() || lines.is_empty() {
                    PREVIEW
                } else {
                    red
                };
                for [a, b] in lines {
                    sections(&self.land, a, b, kind.width(), |mut data, _, _| {
                        data.scale[3] = 13.;
                        data.origin[1] += 0.63;
                        data.color[..3].copy_from_slice(&tint.to_array());
                        out.add(Shape::Box, data);
                    });
                }
                let diameter = kind.width().max(4. * w);
                out.add(
                    Shape::Tube,
                    Instance::new(
                        world(p, road::grade(&self.land, p) + 0.27),
                        vec3(diameter, 0.55, diameter),
                        0.,
                        13.,
                        tint,
                        0.,
                    ),
                );
            }
            Tool::Zone(_) | Tool::Unzone => {
                let zone = match self.tools.current {
                    Tool::Zone(z) => Some(z),
                    _ => None,
                };
                let color = zone.map_or(red, |z| rgb(z.color()));
                let sweeping = self.tools.sweep == Sweep::Fill
                    && self
                        .tools
                        .drag
                        .is_some_and(|a| a.distance_squared(p) >= 12. * 12.);
                let plan = choice.unwrap();
                if sweeping {
                    let color = if plan.is_ok() { color } else { red };
                    outline(out, &self.land, &corners, w, color);
                }
                match plan {
                    Ok(plan) => {
                        let look = if zone.is_some() {
                            Look::Brushed
                        } else {
                            Look::Clearing
                        };
                        let lots = plan.changes.iter().map(|&i| &self.city.lots[i]);
                        let razed = lots
                            .clone()
                            .filter(|l| l.stage > 0 && Some(l.zone) != zone)
                            .count();
                        self.tools.ground.sheets.extend(
                            lots.map(|l| ground::sheet(l.parcel, look, color))
                                .chain(plan.new.iter().map(|&p| ground::sheet(p, look, color))),
                        );
                        self.tools.feedback = Some(Ok(match zone {
                            None => format!("Clear zoning from {} plots", plan.len()),
                            Some(z) if razed > 0 => {
                                format!(
                                    "Rezone for {}   ·   Replaces {razed} buildings",
                                    z.name().to_lowercase()
                                )
                            }
                            Some(Zone::Housing)
                                if !plan.new.is_empty() && plan.changes.is_empty() =>
                            {
                                let (min, max) = plan
                                    .new
                                    .iter()
                                    .map(|p| p.size.x.round() as u32)
                                    .fold((u32::MAX, 0), |(a, b), w| (a.min(w), b.max(w)));
                                let widths = if min == max {
                                    min.to_string()
                                } else {
                                    format!("{min}–{max}")
                                };
                                format!(
                                    "{}   ·   {widths} m wide",
                                    crate::hud::plots(plan.len(), Zone::Housing.name())
                                )
                            }
                            Some(z) => crate::hud::plots(plan.len(), z.name()),
                        }));
                    }
                    Err(msg) => {
                        self.tools.feedback = Some(Err(msg));
                    }
                }
            }
            Tool::Place(k) => {
                let moving = self.tools.moving;
                let cost = if moving.is_some() {
                    k.removal()
                } else {
                    k.price()
                };
                let place = if self.city.cash < cost {
                    Err("Insufficient funds for this facility")
                } else {
                    self.city.site_plan(&self.land, p, k, moving)
                };
                match place {
                    Ok(plan) => {
                        let site = plan.parcel;
                        let mut quote = format!(
                            "{}{}   ·   {}   ·   {}/mo",
                            if moving.is_some() { "Move " } else { "" },
                            k.name(),
                            crate::hud::money(cost),
                            crate::hud::money(self.city.council.upkeep(k))
                        );
                        if let Some(id) = moving {
                            let source = self.city.sites[id].parcel;
                            let distance = source.pos.distance(site.pos);
                            quote = format!("{quote}   ·   {distance:.0} m from current site");
                            if self.simulation.network.sites[id].map(|a| a.component)
                                != self
                                    .simulation
                                    .network
                                    .component_at(&self.city.roads, site.front)
                            {
                                quote.push_str(if k.transit() {
                                    "   ·   Changes network. Check lines."
                                } else {
                                    "   ·   Leaves the old road network"
                                });
                            }
                            self.tools.ground.sheets.push(ground::sheet(
                                source,
                                Look::Clearing,
                                red,
                            ));
                        }
                        if let Some(effect) = self
                            .simulation
                            .placement_effect(&self.city, site, k, moving)
                        {
                            quote = format!("{quote}   ·   {effect}");
                        }
                        if !plan.vacant.is_empty() {
                            quote = format!(
                                "{quote}   ·   Replaces {} vacant plots",
                                plan.vacant.len()
                            );
                        }
                        self.tools.feedback = Some(Ok(quote));
                        for i in plan.vacant {
                            self.tools.ground.sheets.push(ground::sheet(
                                self.city.lots[i].parcel,
                                Look::Clearing,
                                vec3(0.95, 0.62, 0.18),
                            ));
                        }
                        self.tools
                            .ground
                            .sheets
                            .push(ground::sheet(site, Look::Brushed, PREVIEW));
                        // The building itself, standing where it will stand.
                        let mut parts = Vec::new();
                        crate::architecture::facility(
                            &self.land,
                            &crate::city::Site {
                                kind: k,
                                parcel: site,
                            },
                            &mut parts,
                        );
                        crate::architecture::settle(&self.land, site, &mut parts, 0);
                        for part in parts {
                            out.add(part.shape, part.instance(crate::construction::FAR));
                        }
                        if k.radius() > 0. {
                            crate::construction::reach(
                                out,
                                &self.land,
                                site.pos,
                                k.radius(),
                                w,
                                PREVIEW,
                            );
                        }
                    }
                    Err(e) => {
                        self.tools.feedback = Some(Err(e));
                        out.add(
                            Shape::Tube,
                            Instance::new(self.land.ground(p), vec3(8., 1., 8.), 0., 13., red, 0.),
                        );
                    }
                }
            }
            Tool::Remove | Tool::Inspect => {
                use crate::city::DemolitionTarget as Target;
                let check = if self.tools.current == Tool::Inspect {
                    self.tools.selected.unwrap_or(p)
                } else {
                    p
                };
                let color = if self.tools.current == Tool::Remove {
                    red
                } else {
                    PREVIEW
                };
                let target = if self.tools.current == Tool::Remove {
                    self.city.demolition_target(check)
                } else {
                    self.city
                        .sites
                        .iter()
                        .position(|s| s.parcel.contains(check, 0.5))
                        .map(Target::Site)
                        .or_else(|| {
                            self.city
                                .lots
                                .iter()
                                .position(|l| l.parcel.contains(check, 0.5))
                                .map(Target::Lot)
                        })
                        .or_else(|| {
                            self.city
                                .roads
                                .closest(check, 10.)
                                .map(|(i, _)| Target::Road(i))
                        })
                };
                match target {
                    Some(Target::Site(i)) => {
                        let site = &self.city.sites[i];
                        outline(out, &self.land, &site.parcel.corners(), w, color);
                        if site.kind.radius() > 0. {
                            crate::construction::reach(
                                out,
                                &self.land,
                                site.parcel.pos,
                                site.kind.radius(),
                                w,
                                color,
                            );
                        }
                    }
                    Some(Target::Lot(i)) => {
                        outline(
                            out,
                            &self.land,
                            &self.city.lots[i].parcel.corners(),
                            w,
                            color,
                        );
                    }
                    Some(Target::Road(idx)) => {
                        let e = self.city.roads.edges[idx];
                        if let Some(member) = e.junction {
                            crate::construction::highlight_junction(
                                out,
                                &self.land,
                                &self.city.roads,
                                member.anchor,
                                color,
                            );
                            if self.tools.current == Tool::Remove {
                                self.tools.feedback = Some(Ok("Clear the entire junction and its approaches   ·   Use Undo to restore".into()));
                            }
                            return;
                        }
                        let [a, b] = self.city.roads.ends(e);
                        let delta = (b - a).normalize().perp() * e.kind.width() * 0.5;
                        outline(
                            out,
                            &self.land,
                            &[a + delta, b + delta, b - delta, a - delta],
                            w,
                            color,
                        );
                    }
                    None => {}
                }
            }
        }
    }
}
