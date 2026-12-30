//! Open a dwelling inside the city. Floors, objects and residents use the
//! same projection, depth, shadows, weather and time as the neighbourhood.
use super::{
    Address, Household, Id, Life,
    action::{Act, Target},
    catalogue::{Form, Place, Product},
    house::{Edge, Face, House, Item, Roof, SURFACES, Spot},
    model::{figure::Sculpture, *},
    people::{Outfit, Person},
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
pub(crate) mod light;
mod motion;
mod street;
mod structure;
pub(crate) use street::Alterations;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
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

#[derive(Default)]
pub struct Sight {
    pub walls: Walls,
    pub roof: bool,
    pub level: Option<u8>,
    pub hover: Option<Target>,
    pub ghost: Option<(Item, bool)>,
    pub handles: Vec<(Id, Vec3)>,
    pub building: bool,
    hits: Vec<Hit>,
    furniture: HashMap<(Product, u8, bool, u8), Model>,
    light: Option<Arc<light::Indoors>>,
    /// What everyone was last seen wearing, until a new look is ready.
    worn: HashMap<Id, (Outfit, Arc<Sculpture>)>,
}
#[derive(Clone, Copy)]
struct Hit {
    target: Target,
    at: Vec3,
    inv: Quat,
    half: Vec3,
}
impl Hit {
    fn test(self, eye: Vec3, ray: Vec3) -> Option<f32> {
        let p = self.inv * (eye - self.at);
        let delta = (self.inv * ray).recip();
        let a = (-self.half - p) * delta;
        let b = (self.half - p) * delta;
        let enter = a.min(b).max_element().max(0.);
        (a.max(b).min_element() >= enter).then_some(enter)
    }
}
impl Sight {
    pub fn pick(&self, eye: Vec3, ray: Vec3) -> Option<Target> {
        self.hits
            .iter()
            .filter_map(|h| Some((h.target, h.test(eye, ray)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|t| t.0)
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
        if at_wall
            && guide.is_none()
            && !self.walls.high(h, r.l, item.wall(), r.eye)
            && !self.building
        {
            return;
        }
        let angle = item.turn as f32 * QUARTER;
        let rotate = yaw(h.frame.yaw + angle);
        let scale = if item.turn.is_multiple_of(2) {
            h.frame.scale
        } else {
            h.frame.scale.yx()
        };
        let scale = vec3(scale.x, 1., scale.y);
        let at = object_origin(h, &item, r.land);
        let on = item.on
            && item.condition > 0
            && (!form.powered() || r.electric)
            && (!form.plumbed() || r.water);
        let model = self
            .furniture
            .entry((item.product, item.finish, on, item.growth))
            .or_insert_with(|| Model::furniture(item.product, item.finish, on, item.growth));
        let target = Target::Item(item.id);
        let accent = if let Some(ok) = guide {
            Some(if ok {
                vec3(0.191, 0.939, 0.682)
            } else {
                vec3(1., 0.198, 0.092)
            })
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
            h.frame.base + h.levels.len() as f32 * h.frame.rise * 0.52
        } else {
            h.frame.height(l) + 0.832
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
        s.handles.clear();
        s.building = self.build.is_some();
        if s.furniture.len() > 1024 {
            s.furniture.clear();
        }
        if s.roof && !frame.flat {
            let mut pieces = Vec::new();
            street::exterior(h, &mut pieces);
            for p in pieces {
                out.add(p.shape, p.data);
            }
            return;
        }
        let center = frame.position(Vec2::ZERO, 0);
        let turn = yaw(frame.yaw);
        structure::shell(h, l, view, s.walls).emit(out, turn, center, Vec3::ONE, None);
        // The sun still meets the walls which are cut away for the camera.
        structure::whole(h, l, view).cast(out, turn, center);
        let mut r = Room {
            house: h,
            land,
            out,
            l,
            eye: frame.local(view.eye.xz()),
            electric: f.district.power(),
            water: f.district.water(),
        };
        for &i in &h.items {
            if s.ghost
                .is_none_or(|(drag, _)| drag.id == 0 || drag.id != i.id)
            {
                s.object(i, &mut r, None);
            }
        }
        if let Some((item, valid)) = s.ghost {
            s.object(item, &mut r, Some(valid));
        }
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
                s.resident(p, f, &mut r, (now, fraction), clean);
            }
        }
        let light = light::Indoors::refresh(s.light.take(), h, l, &out.lamps);
        s.light = Some(light.clone());
        out.indoors = Some(light);
        out.grid = s.building;
    }
}

impl Game {
    pub(crate) fn preview_household(&mut self, kind: &str, opts: &Options) {
        self.settings.perspective |= opts.perspective;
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
        if let Some(id) = id {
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
