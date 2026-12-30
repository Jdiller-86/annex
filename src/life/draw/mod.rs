//! Open a dwelling inside the city. Floors, objects and residents use the
//! same projection, depth, shadows, weather and time as the neighbourhood.
use super::{
    Address, Household, Id, Life,
    action::{Act, Target},
    catalogue::{Form, Place, Product},
    house::{Edge, Face, House, Item, Roof, SURFACES, Spot},
    model::{figure::Sculpture, *},
    people::{Outfit, Person, Profile},
};
use crate::{
    camera::View,
    game::{Game, Options},
    land::Land,
    mesh::{Batches, home::Solid},
};
use glam::{Quat, Vec2, Vec2Swizzles, Vec3, Vec3Swizzles, Vec4, vec2, vec3};
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2 as QUARTER, PI},
    sync::Arc,
};
mod doors;
pub(crate) mod light;
mod motion;
pub(super) use motion::portrait_delay;
mod steps;
mod street;
mod structure;
pub(crate) use street::Alterations;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Walls {
    #[default]
    Auto,
    Open,
    Up,
}
impl Walls {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Cutaway",
            Self::Open => "Walls down",
            Self::Up => "Walls up",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Open,
            Self::Open => Self::Up,
            Self::Up => Self::Auto,
        }
    }
}

/// Follow the articulated resident, including seats, beds and stairs. Their
/// routing cell is the place they walk *from*, often over a metre away.
#[derive(Clone, Copy)]
pub(super) struct Subject {
    pub id: Id,
    pub root: Vec3,
    pub head: Vec3,
    pub front: f32,
    pub lying: bool,
    // The furniture being used, a separate seat, and the work surface
    // beneath a tabletop appliance can all be in use at the same time.
    support: [Option<u32>; 3],
    partner: Option<Id>,
    pub partner_head: Option<Vec3>,
    pub work: Option<Vec3>,
    /// A prop being lifted and turned can sweep past a wall. Keep the
    /// room cut around its player rather than the end of the prop.
    carrying: bool,
    /// Centre of a repeated hand motion. The lens stays on the whole
    /// gesture while the actual object still drives obstruction tests.
    pub reach: Option<Vec3>,
    pub engaged: f32,
}

impl Subject {
    pub fn close_center(self) -> Vec3 {
        if let Some(other) = self.partner_head {
            let mut center = self.head.lerp(other, 0.5 * self.engaged);
            if self.work.is_some() {
                // Leave the lower third free for the handoff, without
                // following the parcel across the frame.
                let kneeling = crate::land::smooth(0.29, 0.48, (other.y - self.head.y).abs());
                center.y -= (0.132 - 0.135 * kneeling) * self.engaged;
            }
            center
        } else if let Some(work) = self.reach.or(self.work) {
            self.head.lerp(work, 0.38 * self.engaged)
        } else {
            self.head
        }
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Furnishing {
    product: Product,
    finish: u8,
    look: super::style::Look,
    on: bool,
    growth: u8,
    sleepers: Sleepers,
}

#[derive(Default)]
pub struct Sight {
    pub(super) subject: Option<Subject>,
    pub walls: Walls,
    pub roof: bool,
    pub level: Option<u8>,
    pub hover: Option<Target>,
    pub ghost: Option<(Item, bool)>,
    pub handles: Vec<(Id, Vec3)>,
    heads: Vec<(Id, Vec3)>,
    pub(super) missing: usize,
    pub building: bool,
    hits: Vec<Hit>,
    cut_surfaces: Vec<u32>,
    doors: doors::Doors,
    furniture: HashMap<Furnishing, Model>,
    light: Option<Arc<light::Indoors>>,
    /// What everyone was last seen wearing, until a new look is ready.
    worn: HashMap<Id, motion::Wardrobe>,
    motion: HashMap<Id, motion::Track>,
}
#[derive(Clone, Copy)]
struct Hit {
    target: Target,
    at: Vec3,
    inv: Quat,
    half: Vec3,
}
/// First intersection with a centred box in its own coordinates. A unit
/// direction gives metres, a complete displacement gives a fraction of it.
fn through_box(p: Vec3, ray: Vec3, half: Vec3) -> Option<f32> {
    let delta = ray.recip();
    let a = (-half - p) * delta;
    let b = (half - p) * delta;
    let enter = a.min(b).max_element().max(0.);
    (a.max(b).min_element() >= enter).then_some(enter)
}
impl Hit {
    fn test(self, eye: Vec3, ray: Vec3) -> Option<f32> {
        through_box(self.inv * (eye - self.at), self.inv * ray, self.half)
    }
}
impl Sight {
    pub fn pick(&self, eye: Vec3, ray: Vec3) -> Option<Target> {
        self.hits
            .iter()
            .filter_map(|h| Some((h.target, h.test(eye, ray)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|t| t.0)
            .filter(|&t| t != Target::None)
    }
    /// Only furnishings submitted to the view have pick geometry.
    pub(super) fn shows_item(&self, id: u32) -> bool {
        self.hits.iter().any(|h| h.target == Target::Item(id))
    }
    fn object(&mut self, item: Item, r: &mut Room, guide: Option<bool>) {
        let Some(spot) = item.at else {
            return;
        };
        let form = item.form();
        let h = r.house;
        if spot.level != r.l {
            return;
        }
        let at_wall = form.place() == Place::Wall;
        if at_wall && guide.is_none() && !self.walls.high(h, r.l, item.wall(), r.eye, r.focus) {
            return;
        }
        let angle = item.turn as f32 * QUARTER;
        let rotate = yaw(h.frame.yaw + angle);
        let scale = if item.turn.is_multiple_of(2) {
            h.frame.scale
        } else {
            h.frame.scale.yx()
        };
        // Handheld objects have a physical size independent of parcel shape.
        let scale = if matches!(form, Form::Guitar | Form::Violin) {
            Vec3::ONE
        } else {
            vec3(scale.x, 1., scale.y)
        };
        let at = object_origin(h, &item, r.land);
        let on = item.on
            && item.condition > 0
            && (!form.powered() || r.electric)
            && (!form.plumbed() || r.water);
        let mut sleepers = [None; 2];
        if form.bed() {
            for &(id, slot, data) in &r.resting {
                if id == item.id && slot < 2 {
                    sleepers[slot] = Some(data);
                }
            }
        }
        let model = self
            .furniture
            .entry(Furnishing {
                product: item.product,
                finish: item.finish,
                look: item.look,
                on,
                growth: item.growth,
                sleepers,
            })
            .or_insert_with(|| {
                Model::in_use(
                    item.product,
                    item.finish,
                    &item.look,
                    on,
                    item.growth,
                    sleepers,
                )
            });
        let playing = r
            .playing
            .iter()
            .find(|p| p.id == item.id)
            .map(|&player| model.playing(player, at, rotate));
        let wet = r
            .artwork
            .iter()
            .find(|(id, _, _)| *id == item.id)
            .map(|&(_, painting, amount)| model.on_easel(painting, amount));
        let sewing =
            r.sewing
                .iter()
                .find(|(id, ..)| *id == item.id)
                .map(|&(_, position, beat, amount)| {
                    model.stitch((rotate.conjugate() * (position - at)) / scale, beat, amount)
                });
        let model = playing
            .as_ref()
            .or(wet.as_ref())
            .or(sewing.as_ref())
            .unwrap_or(model);
        let target = Target::Item(item.id);
        let accent = if let Some(ok) = guide {
            // The floor line shows where a valid placement will land. Keep
            // material colours intact so players can match the room.
            (!ok).then_some(vec3(1., 0.198, 0.092))
        } else if self.hover == Some(target) {
            Some(vec3(0.399, 0.944, 0.864))
        } else if item.condition == 0 {
            Some(vec3(0.62, 0.273, 0.173))
        } else if item.dirt >= 73 {
            Some(vec3(0.362, 0.256, 0.139))
        } else {
            None
        };
        let mut scale = scale;
        if form.place() == Place::Ceiling {
            scale.y = (h.frame.rise - 0.14) / 2.82;
        }
        // At close range a nearby bookcase can fill the screen. Use the
        // same ray tests as picking, keeping light and shadow in the room.
        // Cut away the ceiling with its suspended lamps in live play.
        let overhead =
            form.place() == Place::Ceiling && !self.building && self.walls == Walls::Open;
        let blocked = if let (Some(eye), Some(subject)) = (r.lens, self.subject) {
            let blocked = |focus: Vec3| {
                let ray = (eye - focus).normalize_or_zero();
                let distance = eye.distance(focus);
                let along = (at - focus).dot(ray);
                along > -1.
                    && along < distance + 1.5
                    && model.parts.iter().any(|p| {
                        let hit = Hit {
                            target,
                            at: at + rotate * (p.at * scale),
                            inv: (rotate * p.rot).conjugate(),
                            half: p.size * scale * 0.5 + Vec3::splat(0.09),
                        };
                        hit.test(eye, -ray).is_some_and(|t| t < distance - 0.19)
                    })
            };
            !subject.support.contains(&Some(item.id))
                && (blocked(subject.head)
                    || subject.partner_head.is_some_and(blocked)
                    || subject.work.is_some_and(blocked))
        } else {
            false
        };
        let cut_below = !self.cut_surfaces.is_empty()
            && h.top(&item)
                .is_some_and(|surface| self.cut_surfaces.contains(&surface.id));
        if blocked || overhead || cut_below {
            if form.surface().is_some() {
                self.cut_surfaces.push(item.id);
            }
            model.illuminate(r.out, rotate, at, scale);
            model.cast_scaled(r.out, rotate, at, scale);
            return;
        }
        // Components on opposite sides of the room may overlap in screen
        // space. Pick actual legs, upholstery and handles in depth order.
        if guide.is_none() {
            for p in &model.parts {
                let half = (p.size * scale * 0.5).max(Vec3::splat(0.021));
                self.hits.push(Hit {
                    target,
                    at: at + rotate * (p.at * scale),
                    inv: (rotate * p.rot).conjugate(),
                    half,
                });
            }
        }
        model.emit(r.out, rotate, at, scale, accent);
    }
}
fn object_origin(h: &House, item: &Item, land: &Land) -> Vec3 {
    let a = item.at.unwrap_or_default();
    let mut at = h.frame.position(item.center(), a.level);
    if h.tile(a.level, a.tile()) == 0 && a.level == 0 {
        at.y = land.height(at.xz()) + 0.016;
    }
    if let Some(surface) = h.top(item) {
        if let Some(tile) = surface.at
            && tile.level == 0
            && h.tile(0, tile.tile()) == 0
        {
            at.y = land.height(h.frame.locate(surface.center())) + 0.016;
        }
        at.y += surface.form().surface().unwrap_or_default();
    }
    at
}

struct Room<'a> {
    house: &'a House,
    land: &'a Land,
    out: &'a mut Batches,
    l: u8,
    eye: Vec2,
    lens: Option<Vec3>,
    resting: Vec<(u32, usize, Sleeper)>,
    playing: Vec<Performance>,
    artwork: Vec<(u32, Product, f32)>,
    sewing: Vec<(u32, Vec3, f32, f32)>,
    focus: Option<[Vec2; 2]>,
    electric: bool,
    water: bool,
}
impl Life {
    pub fn plan(&self) -> Option<&House> {
        self.build
            .as_ref()
            .map(|t| &t.plan)
            .or_else(|| self.family().map(|f| &f.house))
    }
    pub fn shown(&self) -> u8 {
        let level = self.view.level.unwrap_or_else(|| self.floor());
        self.plan()
            .map_or(0, |h| level.min(h.levels.len() as u8 - 1))
    }
    pub(crate) fn target_height(&self) -> Option<f32> {
        let h = self.plan()?;
        let l = self.shown();
        Some(if self.view.roof {
            h.frame.base
                + h.levels.len() as f32 * h.frame.rise * 0.5
                + if h.frame.flat { 0. } else { 1.74 }
        } else {
            let follow = self.view.subject.filter(|q| {
                self.desk.follow
                    && self.build.is_none()
                    && self.family().is_some_and(|f| f.selected == q.id)
            });
            follow.map_or(h.frame.height(l) + 0.832, |q| q.root.lerp(q.head, 0.54).y)
        })
    }
    pub(crate) fn draw(
        &mut self,
        land: &Land,
        view: &View,
        out: &mut Batches,
        _seconds: f32,
        _speed: u8,
        clean: bool,
    ) {
        let l = self.shown();
        let Some(w) = &self.world else {
            return;
        };
        let Some(f) = w.live() else {
            return;
        };
        let h = self.build.as_ref().map_or(&f.house, |t| &t.plan);
        let frame = h.frame;
        let s = &mut self.view;
        s.hits.clear();
        s.cut_surfaces.clear();
        s.subject = None;
        s.handles.clear();
        s.heads.clear();
        s.missing = 0;
        s.building = self.build.is_some();
        if s.furniture.len() > 1024 {
            s.furniture.clear();
        }
        if s.worn.len() > f.members.len() + f.guests.len() {
            s.worn.retain(|id, _| f.person(*id).is_some());
        }
        if s.roof || s.building || s.motion.len() > 64 {
            s.motion.clear();
        }
        if s.roof {
            // The same cached street mesh serves the preview and city.
            return;
        }
        let center = frame.position(Vec2::ZERO, 0);
        let turn = yaw(frame.yaw);
        s.doors
            .start(f.id, l, w.clock.now as f64 + w.clock.fraction);
        let mut r = Room {
            house: h,
            land,
            out,
            l,
            eye: frame.local(view.eye.xz()),
            lens: (self.desk.follow && !s.building && s.walls != Walls::Up && view.range() < 10.)
                .then_some(view.eye),
            focus: None,
            resting: Vec::new(),
            playing: Vec::new(),
            artwork: Vec::new(),
            sewing: Vec::new(),
            electric: f.district.power(),
            water: f.district.water(),
        };
        if !s.building {
            let now = w.clock.now;
            let fraction = w.clock.fraction as f32;
            for p in f.members.iter().chain(
                f.contacts
                    .iter()
                    .chain(&f.guests)
                    .filter(|v| v.until > now)
                    .map(|v| &v.person),
            ) {
                s.doors.walk(h, p, l, fraction);
                s.resident(p, f, &mut r, (now, fraction), clean);
            }
        }
        if let Some(q) = &mut s.subject
            && let Some(id) = q.partner
        {
            q.partner_head = s
                .heads
                .iter()
                .find(|(k, _)| *k == id)
                .map(|(_, head)| *head)
                .filter(|v| q.head.distance(*v) < 2.6);
        }
        let subjects = r.lens.map(|_| {
            s.subject.map_or([view.target; 2], |q| {
                let focus = q.partner_head.or(q.work.filter(|_| !q.carrying));
                [q.head, focus.unwrap_or(q.head)]
            })
        });
        if s.walls == Walls::Auto {
            r.focus = subjects.map(|positions| positions.map(|v| frame.local(v.xz())));
        }
        let shell = structure::shell(h, l, view, s.walls, subjects, &s.doors);
        if r.focus.is_some() || s.walls == Walls::Up && !s.building {
            // Block picks through full-height walls like the depth buffer
            // does. A window or open doorway can still be seen through.
            s.hits.extend(
                shell
                    .parts
                    .iter()
                    .filter(|p| p.size.y > 0.42 && p.paint.1 != GLASS.1)
                    .map(|p| Hit {
                        target: Target::None,
                        at: center + turn * p.at,
                        inv: (turn * p.rot).conjugate(),
                        half: p.size * 0.5,
                    }),
            );
        }
        shell.emit(r.out, turn, center, Vec3::ONE, None);
        // Sunlight still meets the walls hidden from the camera.
        structure::whole(h, l, view, &s.doors).cast(r.out, turn, center);
        // Resolve the supporting surface before the objects on it,
        // regardless of the purchase order. A hidden table should never
        // leave a bowl or a lamp hanging in midair.
        let stacks = r.lens.is_some();
        let ghost = s.ghost.map_or(0, |(g, _)| g.id);
        let items = h.items.iter().filter(|i| ghost == 0 || i.id != ghost);
        for &i in items
            .clone()
            .filter(|i| !stacks || i.form().place() != Place::Top)
        {
            s.object(i, &mut r, None);
        }
        if stacks {
            for &i in items.filter(|i| i.form().place() == Place::Top) {
                s.object(i, &mut r, None);
            }
        }
        if let Some((item, valid)) = s.ghost {
            s.object(item, &mut r, Some(valid));
        }
        let light = light::Indoors::refresh(s.light.take(), h, l, &out.lamps);
        s.light = Some(light.clone());
        out.indoors = Some(light);
        out.grid = s.building;
    }
}

impl Game {
    pub(in crate::life) fn preview_lot(&self, kind: &str) -> Option<usize> {
        let mut id = kind.parse::<usize>().ok();
        if id.is_none() {
            id = self
                .city
                .lots
                .iter()
                .enumerate()
                .filter(|(_, lot)| {
                    Address::units(lot) > 0
                        && match kind {
                            "flat" => lot.stage > 1,
                            "shared" => lot.stage == 1 && lot.shared() > 1,
                            _ => lot.stage == 1,
                        }
                })
                .max_by_key(|(_, lot)| {
                    lot.occupied.min(6) * 1000 + (lot.plan().width * lot.plan().depth) as u32
                })
                .map(|(i, _)| i);
        }
        id
    }
    pub(crate) fn preview_household(&mut self, kind: &str, opts: &Options) {
        self.settings.perspective |= opts.perspective;
        if let Some(id) = self.preview_lot(kind) {
            if let Err(e) = self.enter_home(id, 0) {
                eprintln!("Household unavailable: {e}");
                return;
            }
            let f = self.life.family().unwrap();
            println!(
                "Playing lot {id} at {}, {} residents in {} m²",
                f.address.title(),
                f.members.len(),
                f.house.area()
            );
            if let Some(dist) = opts.distance {
                self.camera.distance = dist;
                self.camera.clamp();
                self.goal = self.camera;
            }
        } else {
            eprintln!("No occupied dwelling matches this view");
        }
    }
}
