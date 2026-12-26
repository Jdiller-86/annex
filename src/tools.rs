//! Interaction state and edit transactions shared by the desktop and replay tests.
use crate::{
    city::{Brush, City, Service, Zone},
    construction::{PREVIEW, outline, rgb, sections},
    game::Game,
    land::world,
    mesh::{Instance, Shape},
    road::{self, RoadKind, Stroke},
};
use glam::{Vec2, vec2, vec3};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool {
    #[default]
    Inspect,
    Road(RoadKind),
    Zone(Zone),
    Place(Service),
    Remove,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub enum Pane {
    #[default]
    None,
    Data,
    Budget,
    Help,
    City,
}
pub struct Edit {
    old: City,
    cost: i64,
}

pub struct Tools {
    pub pane: Pane,
    pub current: Tool,
    pub stroke: Stroke,
    pub grid: bool,
    pub density: u8,
    pub drag: Option<Vec2>,
    pub curve: Option<[Vec2; 2]>,
    pub hovered: Option<Vec2>,
    pub selected: Option<Vec2>,
    pub blocks: Vec<egui::Rect>,
    pub pixels: f32,
    pub message: String,
    pub message_until: f32,
    pub history: Vec<Edit>,
    pub alerts_page: usize,
}

impl Default for Tools {
    fn default() -> Self {
        Self {
            pane: Pane::None,
            current: Tool::Road(RoadKind::Street),
            stroke: Stroke::Line,
            grid: true,
            density: 1,
            drag: None,
            curve: None,
            hovered: None,
            selected: None,
            blocks: Vec::new(),
            pixels: 1.,
            message: String::new(),
            message_until: 0.,
            history: Vec::new(),
            alerts_page: 0,
        }
    }
}

impl Tools {
    pub fn choose(&mut self, tool: Tool) {
        self.cancel();
        self.current = tool;
        self.selected = None;
    }
    pub fn cancel(&mut self) {
        self.drag = None;
        self.curve = None;
    }
    pub fn blocks_world(&self, p: Vec2) -> bool {
        let point = egui::pos2(p.x / self.pixels, p.y / self.pixels);
        self.blocks.iter().any(|r| r.contains(point))
    }
    pub fn lines(&self, p: Vec2) -> Vec<[Vec2; 2]> {
        if let Some([a, b]) = self.curve {
            road::paths(a, b, Stroke::Curve, Some(p))
        } else if let Some(a) = self.drag {
            road::paths(a, p, self.stroke, None)
        } else {
            Vec::new()
        }
    }
}

impl Game {
    pub fn tell(&mut self, msg: impl Into<String>) {
        self.tools.message = msg.into();
        self.tools.message_until = self.seconds + 3.1;
    }

    pub fn undo(&mut self) {
        if let Some(Edit { mut old, cost }) = self.tools.history.pop() {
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
            old.taxes = self.city.taxes;
            old.cash = self.city.cash + cost;
            let previous = std::mem::replace(&mut self.city, old);
            self.refresh_edit(&previous);
            self.tools.cancel();
            self.tell("Last construction undone");
        }
    }

    pub fn rebuild(&mut self) {
        self.scene.rebuild(&self.city, &self.land);
        self.analyze();
    }

    fn refresh_edit(&mut self, previous: &City) {
        let clock = self.traffic.clock;
        self.scene.edit(&self.city, &self.land, previous);
        self.analyze();
        self.traffic.clock = clock;
    }

    fn analyze(&mut self) {
        self.simulation = crate::simulation::Simulation::new(&self.city, &self.land);
        self.traffic = crate::traffic::Traffic::new(&self.city, &self.land, &self.simulation);
        self.uploaded = None;
    }

    fn snapped(&self, p: Vec2) -> Vec2 {
        if matches!(self.tools.current, Tool::Road(_)) && self.tools.curve.is_none() {
            let grid = self.tools.grid
                && !self.keys.contains(&KeyCode::ShiftLeft)
                && !self.keys.contains(&KeyCode::ShiftRight);
            self.city
                .roads
                .snap(p, grid, (self.camera.distance * 0.014).clamp(6., 18.))
        } else {
            p
        }
    }

    pub fn mouse(&mut self, pressed: bool, size: [u32; 2]) {
        if self.clean || self.tools.blocks_world(self.cursor) {
            if !pressed {
                self.tools.drag = None;
            }
            return;
        }
        let Some(p) = self.cursor_world(size) else {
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
        if matches!(self.tools.current, Tool::Road(_))
            && self.tools.stroke == Stroke::Curve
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
        let tool = self.tools.current;
        if tool == Tool::Inspect {
            self.tools.selected = Some(p);
            return;
        }
        let old = self.city.clone();
        let result = match tool {
            Tool::Road(kind) => {
                let lines = if let Some([x, y]) = self.tools.curve {
                    road::paths(x, y, Stroke::Curve, Some(p))
                } else {
                    road::paths(a, p, self.tools.stroke, None)
                };
                self.city
                    .road(&self.land, &lines, kind)
                    .map(|cost| format!("{} built   −${cost}", kind.name()))
            }
            Tool::Zone(z) => self
                .city
                .zone(&self.land, Brush { a, b: p }, z, self.tools.density)
                .map(|n| format!("{n} {} lots zoned", z.name().to_lowercase())),
            Tool::Place(kind) => self
                .city
                .place(&self.land, p, kind)
                .map(|_| format!("{} built   −${}", kind.name(), kind.price())),
            Tool::Remove => self.city.demolish(p).map(String::from),
            Tool::Inspect => unreachable!(),
        };
        match result {
            Ok(msg) => {
                self.refresh_edit(&old);
                self.tools.history.push(Edit {
                    cost: old.cash - self.city.cash,
                    old,
                });
                if self.tools.history.len() > 12 {
                    self.tools.history.remove(0);
                }
                self.tell(msg);
            }
            Err(msg) => self.tell(msg),
        }
    }

    pub fn preview(&mut self, size: [u32; 2]) {
        if self.clean || self.tools.blocks_world(self.cursor) {
            self.tools.hovered = None;
            return;
        }
        let Some(p) = self.cursor_world(size).map(|p| self.snapped(p)) else {
            self.tools.hovered = None;
            return;
        };
        self.tools.hovered = Some(p);
        let out = &mut self.dynamic;
        let w = (self.camera.distance / 425.).clamp(0.33, 8.);
        let red = vec3(1., 0.36, 0.22);
        match self.tools.current {
            Tool::Road(kind) => {
                let lines = self.tools.lines(p);
                let valid =
                    road::quote(&self.land, &lines, kind).is_ok_and(|cost| cost <= self.city.cash);
                let tint = if valid || lines.is_empty() {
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
            Tool::Zone(z) => {
                let a = self.tools.drag.unwrap_or(p - vec2(13., 13.));
                let b = if self.tools.drag.is_some() {
                    p
                } else {
                    p + vec2(13., 13.)
                };
                outline(
                    out,
                    &self.land,
                    &[a, vec2(a.x, b.y), b, vec2(b.x, a.y)],
                    w,
                    rgb(z.color()),
                );
            }
            Tool::Place(k) => {
                if let Ok(site) = self.city.site_at(&self.land, p, k) {
                    outline(out, &self.land, &site.corners(), w, PREVIEW);
                } else {
                    out.add(
                        Shape::Tube,
                        Instance::new(self.land.ground(p), vec3(8., 1., 8.), 0., 13., red, 0.),
                    );
                }
            }
            Tool::Remove | Tool::Inspect => {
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
                let hit = self
                    .city
                    .sites
                    .iter()
                    .map(|s| s.parcel)
                    .chain(self.city.lots.iter().map(|l| l.parcel))
                    .find(|b| b.contains(check, 0.5));
                if let Some(site) = hit {
                    outline(out, &self.land, &site.corners(), w, color);
                } else if let Some((idx, _)) = self.city.roads.closest(check, 10.) {
                    let e = self.city.roads.edges[idx];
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
            }
        }
    }
}
