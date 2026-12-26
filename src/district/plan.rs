use super::*;
use crate::{
    construction::{outline, rgb},
    game::Game,
    overlay::{HEIGHT, LOTS, WIDTH},
    tools::{Edit, Pane, Tool},
};
use glam::vec3;

pub const PAGE: usize = 7;

#[derive(Default)]
pub struct Planner {
    pub selected: Option<usize>,
    pub page: usize,
    pub mode: BrushMode,
    pub natural: bool,
    pub shapes: [Footprint; LIMIT],
    pub rename: Option<String>,
    pub confirm: bool,
}

impl Planner {
    pub fn select(&mut self, id: Option<usize>) {
        self.page = id.map_or(0, |i| {
            self.shapes[..i].iter().filter(|f| f.cells > 0).count() / PAGE
        });
        self.selected = id;
        self.mode = if id.is_some() {
            BrushMode::Pick
        } else {
            BrushMode::New
        };
        self.rename = None;
        self.confirm = false;
    }
}

impl Game {
    pub fn open_districts(&mut self) {
        self.tools.choose(Tool::Inspect);
        self.tools.pane = Pane::Districts;
        self.tools.planner.natural = false;
        self.tools.planner.shapes = self.city.districts.footprints();
        let id = self
            .city
            .districts
            .at(self.camera.focus)
            .or(self
                .tools
                .planner
                .selected
                .filter(|&id| self.city.districts.areas[id].is_some()))
            .or_else(|| self.city.districts.first());
        self.tools.planner.select(id);
        self.uploaded = None;
    }

    /// District changes never alter a road or lot id. The clock, settlement
    /// and in-progress tower growth stay live even when a plan is undone.
    pub fn district_change(&mut self, action: impl FnOnce(&mut Districts)) -> bool {
        let before = Box::new(self.city.districts.clone());
        action(&mut self.city.districts);
        if self.city.districts == *before {
            return false;
        }
        debug_assert!(self.city.districts.valid());
        self.sync_districts(&before);
        self.tools.remember(Edit::Districts(before));
        true
    }

    pub fn sync_districts(&mut self, before: &Districts) {
        self.scene
            .plan_styles(&self.city, before, self.camera.focus);
        let now = &self.city.districts;
        let planner = &mut self.tools.planner;
        let changed = before.cells != now.cells;
        if changed {
            planner.shapes = now.footprints();
            if let Some(id) = planner.selected {
                planner.page = planner.shapes[..id].iter().filter(|f| f.cells > 0).count() / PAGE;
            }
        }
        if planner.selected.is_none_or(|id| now.areas[id].is_none()) {
            planner.select(now.first());
        }
        if before.areas.iter().zip(&now.areas).any(|(a, b)| {
            let old = a.as_ref().is_some_and(|e| e.rules.clean_air);
            let new = b.as_ref().is_some_and(|e| e.rules.clean_air);
            old != new || (changed && new)
        }) {
            self.simulation.fields.pollution(&self.city);
        }
        self.simulation.refresh(&self.city);
        self.uploaded = None;
        self.tools.problem = None;
    }

    pub fn district_drag(&mut self, a: Vec2, b: Vec2) {
        if self.tools.planner.rename.is_some() || self.tools.planner.confirm {
            return;
        }
        let bounds = Bounds::drag(a, b);
        let selected = self.tools.planner.selected;
        match self.tools.planner.mode {
            BrushMode::New => {
                if self.city.districts.next_slot().is_none() {
                    self.tell("All 16 districts are in use");
                    return;
                }
                let mut created = None;
                self.district_change(|map| created = map.create(bounds).ok());
                self.tools.planner.select(created);
                if let Some(area) = created.and_then(|i| self.city.districts.areas[i].as_ref()) {
                    self.tell(format!("{} established", area.name));
                }
            }
            BrushMode::Extend | BrushMode::Erase => {
                let adding = self.tools.planner.mode == BrushMode::Extend;
                if adding && selected.is_none() {
                    return;
                }
                let to = if adding { selected } else { None };
                if self.district_change(|map| {
                    map.paint(bounds, to);
                }) {
                    self.tell(if adding {
                        "District expanded"
                    } else {
                        "Boundaries updated"
                    });
                } else {
                    self.tell("No change to boundaries");
                }
            }
            BrushMode::Pick => {
                if let Some(id) = self.city.districts.at(b) {
                    self.tools.planner.select(Some(id));
                } else {
                    self.tell("Choose New, then drag to mark a district");
                }
            }
        }
    }

    pub fn district_map(&self) -> bool {
        self.tools.pane == Pane::Districts
            && !self.tools.planner.natural
            && !self.clean
            && !self.slots.modal()
    }

    pub fn district_pixels(&self) -> Vec<[u8; 4]> {
        let mut out = vec![[0; 4]; WIDTH * HEIGHT];
        let map = &self.city.districts;
        let tint = |id: usize, edge: bool| {
            let [r, g, b] = COLORS[id];
            let active = self.tools.planner.selected == Some(id);
            let intensity = match (active, edge) {
                (true, true) => 254,
                (true, false) => 178,
                (false, true) => 195,
                (false, false) => 125,
            };
            [r, g, b, intensity]
        };
        for (i, &owner) in map.cells.iter().enumerate() {
            if owner == 0 {
                continue;
            }
            let x = i % N;
            let y = i / N;
            let edge = x == 0
                || y == 0
                || x + 1 == N
                || y + 1 == N
                || [i - 1, i + 1, i - N, i + N]
                    .iter()
                    .any(|&j| map.cells[j] != owner);
            out[y * WIDTH + x] = tint(owner as usize - 1, edge);
        }
        for (n, l) in self.city.lots.iter().enumerate() {
            if let Some(id) = map.at(l.parcel.pos) {
                out[WIDTH * N + LOTS as usize + n] = tint(id, true);
            }
        }
        out
    }

    pub fn district_preview(&mut self, p: Vec2) {
        let planner = &self.tools.planner;
        if planner.rename.is_some() || planner.confirm {
            return;
        }
        let bounds = Bounds::drag(self.tools.drag.unwrap_or(p), p);
        let id = match planner.mode {
            BrushMode::Pick => {
                if let Some(area) = self
                    .city
                    .districts
                    .at(p)
                    .and_then(|i| self.city.districts.areas[i].as_ref())
                {
                    self.tools.feedback =
                        Some(Ok(format!("{}    ·    Click to select", area.name)));
                }
                return;
            }
            BrushMode::New => self.city.districts.next_slot(),
            BrushMode::Extend => planner.selected,
            BrushMode::Erase => None,
        };
        let w = (self.camera.distance / 420.).clamp(0.48, 12.);
        let c = id.map_or(vec3(1., 0.4, 0.3), |i| rgb(COLORS[i]));
        outline(&mut self.dynamic, &self.land, &bounds.corners(), w, c);
        if self.tools.drag.is_some() {
            let [dx, dy] = bounds.dimensions();
            let op = match planner.mode {
                BrushMode::New => "New district",
                BrushMode::Extend => "Add to district",
                _ => "Erase district area",
            };
            self.tools.feedback = Some(Ok(format!(
                "{op}   ·   {dx} × {dy} m   ·   {:.2} ha",
                (dx * dy) as f32 / 10000.
            )));
        }
    }
}
