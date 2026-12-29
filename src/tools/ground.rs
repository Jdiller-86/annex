//! What the ground shows while the player builds: every open plot, the zones
//! already painted, and the plots under the brush. The same list of plots is
//! drawn and zoned, so a click never lands on something else.
use super::*;
use crate::city::{Parcel, ZonePlan, plots::Plot};
use glam::Vec3;
use std::collections::HashMap;

/// How the zone tool picks plots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sweep {
    /// A click fills a block. A drag covers an area.
    #[default]
    Fill,
    /// Paint plot by plot under the cursor.
    Brush,
}

/// Looks of a sheet, matching `sheet_fragment`.
#[derive(Clone, Copy)]
pub(crate) enum Look {
    Open = 0,
    Zoned = 1,
    Brushed = 2,
    Clearing = 3,
    Built = 4,
    Advice = 5,
}

pub(crate) const OPEN: Vec3 = vec3(0.56, 0.78, 0.92);
const FULL: &str = "This block has no open plots";

/// Side of a square of plots which is drawn and brought up to date as one.
const TILE: f32 = 640.;
/// Squares looked at in one frame. The rest follow in the next frames.
const HASTE: usize = 2;
type Tile = (i32, i32, bool);

/// What the drawn sheets depend on.
#[derive(Clone, Copy, PartialEq)]
struct Drawn {
    revision: u64,
    survey: u64,
    zoning: bool,
    farm: bool,
    tiles: [i32; 4],
}

#[derive(Default)]
pub struct Ground {
    /// Plots around the cursor, from which the zone tool picks.
    plots: Vec<Plot>,
    /// Region covered by the list, empty when it has to be made again.
    area: Option<[Vec2; 2]>,
    farm: bool,
    /// Plots to draw, with the edition of the city they were found in.
    tiles: HashMap<Tile, (u32, Vec<Parcel>)>,
    edition: u32,
    /// A completed edit gets the frame to itself before tile surveys resume.
    pub(super) edited: bool,
    /// Counts the squares looked at so far.
    survey: u64,
    base: Vec<Instance>,
    drawn: Option<Drawn>,
    /// Sheets for this frame.
    pub sheets: Vec<Instance>,
    /// Parcels painted since the mouse button went down.
    painted: Vec<Parcel>,
    last: Option<Vec2>,
    future: Option<(Vec<[Vec2; 2]>, RoadKind, Vec<Parcel>)>,
}

impl Ground {
    /// The city has changed. Old plots stay in view until the new ones are
    /// ready, which takes a few frames.
    pub fn forget(&mut self) {
        self.area = None;
        self.drawn = None;
        self.future = None;
        self.edition = self.edition.wrapping_add(1);
        self.edited = true;
    }
    /// Another city has taken the place of this one.
    pub fn clear(&mut self) {
        self.forget();
        self.edited = false;
        self.tiles.clear();
    }
    pub(super) fn release(&mut self) {
        self.painted.clear();
        self.last = None;
    }
}

/// A plot on the ground. The renderer lays it over the terrain.
pub(crate) fn sheet(p: Parcel, look: Look, color: Vec3) -> Instance {
    Instance::new(
        world(p.pos, 0.),
        vec3(p.size.x + 0.5, 0., p.size.y),
        p.yaw,
        look as u32 as f32,
        color * color,
        0.,
    )
}

fn covers(area: [Vec2; 2], low: Vec2, high: Vec2) -> bool {
    (area[0] - low).max_element() <= 0. && (high - area[1]).max_element() <= 0.
}

/// A rectangle which lies along the nearest road.
fn frame(a: Vec2, p: Vec2, axis: Vec2) -> [Vec2; 4] {
    let d = p - a;
    let (u, v) = (axis * d.dot(axis), axis.perp() * d.dot(axis.perp()));
    [a, a + u, a + u + v, a + v]
}

impl Game {
    /// The tools which show the building grid.
    pub(crate) fn building(&self) -> bool {
        !self.clean
            && self.tools.pane != Pane::Transit
            && self.tools.pane != Pane::Districts
            && !matches!(self.tools.current, Tool::Inspect | Tool::Remove)
    }

    /// Make sure the plots between two points are known and up to date.
    fn know_ground(&mut self, low: Vec2, high: Vec2) {
        let farm = self.tools.current == Tool::Zone(Zone::Farm);
        let ground = &mut self.tools.ground;
        if ground.farm == farm && ground.area.is_some_and(|area| covers(area, low, high)) {
            return;
        }
        // Look further than asked, so that moving on rarely needs more.
        let pad = ((high - low).max_element() * 0.35).clamp(300., 900.);
        let area = [low - pad, high + pad];
        ground.plots = self.city.plots(&self.land, area[0], area[1], farm);
        ground.area = Some(area);
        ground.farm = farm;
    }

    fn known(&mut self, points: &[Vec2]) {
        let mut low = Vec2::splat(f32::INFINITY);
        let mut high = -low;
        for &p in points {
            low = low.min(p - 90.);
            high = high.max(p + 90.);
        }
        self.know_ground(low, high);
    }

    /// Draw the open plots and zones around the camera.
    pub(super) fn show_ground(&mut self) {
        self.tools.ground.sheets.clear();
        if !self.building() || self.city.roads.edges.is_empty() {
            return;
        }
        let farm = self.tools.current == Tool::Zone(Zone::Farm);
        let zoning = matches!(self.tools.current, Tool::Zone(_) | Tool::Unzone);
        let reach = Vec2::splat((self.camera.distance * 0.95).clamp(260., 2300.));
        let focus = self.camera.focus;
        let first = ((focus - reach) / TILE).floor().as_ivec2();
        let last = ((focus + reach) / TILE).floor().as_ivec2();
        let ground = &mut self.tools.ground;
        // Bring the nearest squares up to date first.
        let mut late: Vec<Tile> = (first.x..=last.x)
            .flat_map(|x| (first.y..=last.y).map(move |z| (x, z, farm)))
            .filter(|t| {
                ground
                    .tiles
                    .get(t)
                    .is_none_or(|(e, _)| *e != ground.edition)
            })
            .collect();
        let corner = |t: Tile| vec2(t.0 as f32, t.1 as f32) * TILE;
        let far = |t: Tile| (corner(t) + TILE * 0.5).distance_squared(focus);
        late.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
        let budget = if ground.edited {
            0
        } else if self.city.lots.len() >= 1000 {
            1
        } else {
            HASTE
        };
        for tile in late.into_iter().take(budget) {
            let low = corner(tile);
            let found = self.city.plots(&self.land, low, low + TILE, farm);
            // A plot on the line belongs to the square on its south-east.
            let own = |p: &Parcel| p.pos.cmplt(low + TILE).all();
            let plots = found.iter().map(|q| q.parcel).filter(own).collect();
            ground.tiles.insert(tile, (ground.edition, plots));
            ground.survey += 1;
        }
        let key = Drawn {
            revision: self.simulation.revision,
            survey: ground.survey,
            zoning,
            farm,
            tiles: [first.x, first.y, last.x, last.y],
        };
        if ground.drawn != Some(key) {
            ground.drawn = Some(key);
            ground.base.clear();
            let low = first.as_vec2() * TILE;
            let high = (last.as_vec2() + 1.) * TILE;
            for x in first.x..=last.x {
                for z in first.y..=last.y {
                    if let Some((_, plots)) = ground.tiles.get(&(x, z, farm)) {
                        let sheets = plots.iter().map(|&p| sheet(p, Look::Open, OPEN));
                        ground.base.extend(sheets);
                    }
                }
            }
            for lot in &self.city.lots {
                let p = lot.parcel;
                if !covers([low, high], p.pos, p.pos) || (lot.stage > 0 && !zoning) {
                    continue;
                }
                let look = if lot.stage > 0 {
                    Look::Built
                } else {
                    Look::Zoned
                };
                ground.base.push(sheet(p, look, rgb(lot.zone.color())));
            }
        }
        ground.sheets.extend_from_slice(&ground.base);
    }

    pub(crate) fn add_sheet(&mut self, p: Parcel, look: Look, color: Vec3) {
        self.tools.ground.sheets.push(sheet(p, look, color));
    }

    /// The lot under a point, if any.
    fn lot_at(&self, p: Vec2) -> Option<usize> {
        self.city.lots.iter().position(|l| {
            (l.parcel.pos - p).abs().max_element() <= l.parcel.size.max_element()
                && l.parcel.contains(p, 0.3)
        })
    }

    /// The open plot under a point, or the closest one a few metres away.
    fn plot_at(&self, p: Vec2, margin: f32) -> Option<Plot> {
        self.tools
            .ground
            .plots
            .iter()
            .filter(|q| q.parcel.contains(p, margin))
            .min_by(|a, b| {
                a.parcel
                    .pos
                    .distance_squared(p)
                    .total_cmp(&b.parcel.pos.distance_squared(p))
            })
            .copied()
    }

    /// Lots which join this one without crossing a street.
    fn block_of(&self, id: usize) -> Vec<usize> {
        let first = &self.city.lots[id];
        let alike = |i: usize| {
            let lot = &self.city.lots[i];
            lot.zone == first.zone
                && lot.density == first.density
                && (lot.stage > 0) == (first.stage > 0)
        };
        let near: Vec<usize> = (0..self.city.lots.len())
            .filter(|&i| {
                self.city.lots[i]
                    .parcel
                    .pos
                    .distance_squared(first.parcel.pos)
                    < 260. * 260.
                    && alike(i)
            })
            .collect();
        let wide = |i: usize| {
            let p = self.city.lots[i].parcel;
            Parcel {
                size: p.size + 3.4,
                ..p
            }
        };
        let mut found = vec![id];
        let mut next = 0;
        while next < found.len() && found.len() < 64 {
            let here = wide(found[next]);
            for &i in &near {
                if !found.contains(&i) && here.overlaps(wide(i)) {
                    found.push(i);
                }
            }
            next += 1;
        }
        found
    }

    /// Turn chosen lots and plots into one edit for the current zone tool.
    /// Sweeping over a building of another zone leaves it standing.
    fn edit_plan(&self, lots: Vec<usize>, plots: Vec<Parcel>, direct: bool) -> ZonePlan {
        let mut plan = ZonePlan::default();
        let Tool::Zone(zone) = self.tools.current else {
            plan.changes = lots;
            plan.changes.retain(|&i| self.city.lots[i].stage == 0);
            return plan;
        };
        plan.new = crate::city::plots::subdivide_for(
            plots,
            zone,
            self.tools.density,
            self.city.seed,
            self.tools.frontage,
        );
        plan.changes = lots;
        plan.changes.retain(|&i| {
            let lot = &self.city.lots[i];
            let farm = (zone == Zone::Farm) == (lot.zone == Zone::Farm);
            let other = lot.zone != zone;
            farm && (other || lot.density != self.tools.density)
                && (direct || lot.stage == 0 || !other)
        });
        if !plan.changes.is_empty() {
            let mut low = Vec2::splat(f32::INFINITY);
            let mut high = -low;
            for &i in &plan.changes {
                let p = self.city.lots[i].parcel.front;
                low = low.min(p);
                high = high.max(p);
            }
            let access = self.city.access(low, high);
            plan.changes
                .retain(|&i| access(self.city.lots[i].parcel.front));
        }
        plan
    }

    /// Plots which the zone tool would change with the button released here.
    pub(crate) fn zone_choice(
        &mut self,
        start: Option<Vec2>,
        p: Vec2,
    ) -> Result<ZonePlan, &'static str> {
        let start = start.unwrap_or(p);
        self.known(&[start, p]);
        if self.tools.sweep == Sweep::Brush {
            return self.painted_choice(start, p);
        }
        if start.distance_squared(p) >= 12. * 12. {
            let corners = self.area_corners(start, p);
            let inside = Parcel {
                pos: (corners[0] + corners[2]) * 0.5,
                front: start,
                size: vec2(
                    corners[0].distance(corners[1]),
                    corners[1].distance(corners[2]),
                ),
                yaw: self.area_axis(start).to_angle(),
            };
            let plots = self
                .tools
                .ground
                .plots
                .iter()
                .map(|q| q.parcel)
                .filter(|q| inside.contains(q.pos, 5.))
                .collect();
            let lots = (0..self.city.lots.len())
                .filter(|&i| inside.contains(self.city.lots[i].parcel.pos, 5.))
                .collect();
            let plan = self.edit_plan(lots, plots, false);
            return if plan.len() > 0 {
                Ok(plan)
            } else if self.tools.current == Tool::Unzone {
                Err("No empty zoned plots here")
            } else {
                Err("No open plots here. Zones need a street or avenue beside them.")
            };
        }
        if let Some(id) = self.lot_at(p) {
            return self.lot_choice(id, true);
        }
        let Some(plot) = self.plot_at(p, 4.) else {
            return Err(self.no_plot());
        };
        if self.tools.current == Tool::Unzone {
            return Err("Nothing is zoned here yet");
        }
        let plots: Vec<Parcel> = self
            .tools
            .ground
            .plots
            .iter()
            .filter(|q| q.block == plot.block)
            .map(|q| q.parcel)
            .take(80)
            .collect();
        Ok(self.edit_plan(Vec::new(), plots, true))
    }

    fn no_plot(&self) -> &'static str {
        if self.city.roads.edges.is_empty() {
            "Build a street first. Zones go beside it."
        } else {
            "Point at a grid square beside a street"
        }
    }

    /// A click on a lot changes its block, or only that lot when a building
    /// would have to go.
    fn lot_choice(&self, id: usize, block: bool) -> Result<ZonePlan, &'static str> {
        let lot = &self.city.lots[id];
        let Tool::Zone(zone) = self.tools.current else {
            let lots = if block { self.block_of(id) } else { vec![id] };
            let plan = self.edit_plan(lots, Vec::new(), true);
            return if plan.len() > 0 {
                Ok(plan)
            } else {
                Err("Occupied. Use Bulldoze to remove buildings.")
            };
        };
        if (zone == Zone::Farm) != (lot.zone == Zone::Farm) {
            return Err("Farms need larger plots. Remove this zoning first.");
        }
        if lot.zone == zone && lot.density == self.tools.density {
            return Err("Already zoned this way");
        }
        let single = !block || (lot.stage > 0 && lot.zone != zone);
        let lots = if single { vec![id] } else { self.block_of(id) };
        let plan = self.edit_plan(lots, Vec::new(), true);
        if plan.len() > 0 {
            Ok(plan)
        } else {
            Err("Restore street or avenue access first")
        }
    }

    /// Collect everything between the last cursor position and this one.
    fn painted_choice(&mut self, start: Vec2, p: Vec2) -> Result<ZonePlan, &'static str> {
        if self.tools.drag.is_none() {
            // Hovering: only the plot under the cursor.
            self.tools.ground.release();
            if let Some(id) = self.lot_at(p) {
                return self.lot_choice(id, false);
            }
            if self.tools.current == Tool::Unzone {
                return Err("Nothing is zoned here yet");
            }
            let plot = self.plot_at(p, 4.).ok_or(self.no_plot())?;
            return Ok(self.edit_plan(Vec::new(), vec![plot.parcel], true));
        }
        let from = self.tools.ground.last.unwrap_or(start);
        let steps = (from.distance(p) / 6.).ceil().max(1.) as usize;
        for i in 0..=steps {
            let at = from.lerp(p, i as f32 / steps as f32);
            let hit = match self.lot_at(at) {
                Some(id) => Some(self.city.lots[id].parcel),
                None => self.plot_at(at, 2.).map(|q| q.parcel),
            };
            if let Some(parcel) = hit
                && !self.tools.ground.painted.contains(&parcel)
            {
                self.tools.ground.painted.push(parcel);
            }
        }
        self.tools.ground.last = Some(p);
        let painted = &self.tools.ground.painted;
        let single = painted.len() == 1;
        let lots = (0..self.city.lots.len())
            .filter(|&i| painted.contains(&self.city.lots[i].parcel))
            .collect();
        let plots = self
            .tools
            .ground
            .plots
            .iter()
            .map(|q| q.parcel)
            .filter(|q| painted.contains(q))
            .collect();
        let plan = self.edit_plan(lots, plots, single);
        if plan.len() > 0 {
            Ok(plan)
        } else if painted.is_empty() {
            Err(self.no_plot())
        } else {
            Err(FULL)
        }
    }

    /// Direction of the closest road, so that areas lie along the streets.
    pub(super) fn area_axis(&self, at: Vec2) -> Vec2 {
        self.city
            .roads
            .closest(at, 120.)
            .map(|(i, _)| {
                let [a, b] = self.city.roads.ends(self.city.roads.edges[i]);
                (b - a).normalize()
            })
            .map_or(Vec2::X, |u| {
                // One of the four directions of the grid, whichever is
                // closest to the map's own, keeps "across" across.
                [u, u.perp(), -u, -u.perp()]
                    .into_iter()
                    .max_by(|a, b| a.x.total_cmp(&b.x))
                    .unwrap()
            })
    }

    pub(super) fn area_corners(&self, a: Vec2, p: Vec2) -> [Vec2; 4] {
        frame(a, p, self.area_axis(a))
    }

    /// Plots which would open along a road before it is built.
    pub(super) fn future_plots(&mut self, lines: &[[Vec2; 2]], kind: RoadKind) -> usize {
        if kind == RoadKind::Highway || lines.is_empty() || lines.len() > 90 {
            return 0;
        }
        let known = self
            .tools
            .ground
            .future
            .as_ref()
            .is_some_and(|(l, k, _)| l == lines && *k == kind);
        if !known {
            let mut low = Vec2::splat(f32::INFINITY);
            let mut high = -low;
            for &[a, b] in lines {
                low = low.min(a).min(b);
                high = high.max(a).max(b);
            }
            let (low, high) = (low - 45., high + 45.);
            let trial = self.city.around(low, high, 260.);
            let before = trial.plots(&self.land, low, high, false);
            let mut trial = trial;
            trial.roads.build(lines, kind);
            let after = trial.plots(&self.land, low, high, false);
            let new = after
                .iter()
                .map(|p| p.parcel)
                .filter(|p| {
                    !before.iter().any(|q| {
                        q.parcel.pos.distance_squared(p.pos) < 1.
                            && (q.parcel.size - p.size).length_squared() < 1.
                    })
                })
                .collect();
            self.tools.ground.future = Some((lines.to_vec(), kind, new));
        }
        let Some((_, _, new)) = &self.tools.ground.future else {
            return 0;
        };
        let sheets: Vec<_> = new
            .iter()
            .map(|&p| sheet(p, Look::Advice, PREVIEW))
            .collect();
        let count = sheets.len();
        self.tools.ground.sheets.extend(sheets);
        count
    }

    /// Shift a facility along the kerb: flush with its neighbour when close
    /// to one, otherwise in steps of the building grid.
    pub(super) fn settle(&self, cursor: Vec2, kind: Service) -> Vec2 {
        if kind.transit() || !self.grid_enabled() {
            return cursor;
        }
        self.city
            .snap_site(cursor, kind, self.tools.moving)
            .unwrap_or(cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Options;

    /// Building in the largest city must not cost a frame:
    /// `cargo test --release ground_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn ground_cost() {
        let mut options = Options::parse();
        options.preset = crate::play::Start::Metropolis;
        let mut game = Game::new(&options);
        for (name, tool) in [
            ("zone", Tool::Zone(Zone::Housing)),
            ("blocks", Tool::Road(RoadKind::Street)),
            ("school", Tool::Place(Service::School)),
        ] {
            game.tools.choose(tool);
            game.tools.stroke = Stroke::Blocks;
            for distance in [500., 1500., 6000.] {
                game.camera.distance = distance;
                game.goal = game.camera;
                game.tools.ground.clear();
                let mut times = Vec::new();
                for i in 0..60 {
                    game.cursor = vec2(500. + 5. * i as f32, 380.);
                    let start = std::time::Instant::now();
                    game.dynamic.clear();
                    game.preview([1366, 768]);
                    times.push(start.elapsed().as_secs_f64() * 1000.);
                }
                let first = times[0];
                times.sort_by(f64::total_cmp);
                println!(
                    "{name} at {distance}: first {first:.2} ms, median {:.2} ms, worst {:.2} ms, {} sheets",
                    times[30],
                    times[59],
                    game.tools.ground.sheets.len()
                );
            }
        }
    }
}
