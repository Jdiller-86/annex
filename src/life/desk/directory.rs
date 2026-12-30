//! Browse the city's occupied streets. Preview plans from the exact measured
//! frontage without making the visit persistent until the player chooses.
use super::*;
use Command as C;
#[derive(Clone, Copy, PartialEq, Eq)]
enum List {
    Visited,
    Nearby,
    House,
    Apartment,
    Move,
}
/// Only the highlighted address gets a detailed draft. The city
/// register and the next available resident ID stay unchanged.
enum Preview {
    Vacant(Box<House>),
    Occupied(Box<Roster>),
}
impl Preview {
    fn house(&self) -> &House {
        match self {
            Self::Vacant(h) => h,
            Self::Occupied(r) => &r.draft.house,
        }
    }
    fn family(&self) -> Option<&Household> {
        match self {
            Self::Vacant(_) => None,
            Self::Occupied(r) => Some(&r.draft),
        }
    }
}
pub(super) struct Directory {
    mode: List,
    lots: Vec<usize>,
    rows: Vec<(usize, u32)>,
    page: usize,
    chosen: usize,
    unit: u32,
    floor: u8,
    query: String,
    doors: Option<usize>,
    number: String,
    preview: Option<(Address, Result<Preview, &'static str>)>,
    picked: Option<(Address, Id)>,
}
impl Directory {
    pub(super) fn new(g: &Game) -> Self {
        let from = g.tools.selected.unwrap_or(g.camera.focus);
        let mut lots: Vec<_> = g
            .city
            .lots
            .iter()
            .enumerate()
            .filter_map(|(i, l)| (Address::units(l) > 0).then_some(i))
            .collect();
        lots.sort_by_key(|&i| {
            let parcel = &g.city.lots[i].parcel;
            if parcel.contains(from, 0.5) {
                0
            } else {
                1 + parcel.pos.distance_squared(from) as u32
            }
        });
        let mode = if g.life.world.is_some() && g.tools.selected.is_none() {
            List::Visited
        } else {
            List::Nearby
        };
        let mut d = Self {
            mode,
            lots,
            rows: vec![],
            page: 0,
            chosen: 0,
            unit: 0,
            floor: 0,
            query: String::new(),
            doors: None,
            number: String::new(),
            preview: None,
            picked: None,
        };
        d.index(g);
        d
    }
    fn index(&mut self, g: &Game) {
        self.rows.clear();
        self.picked = None;
        self.doors = None;
        self.chosen = 0;
        self.page = 0;
        self.unit = 0;
        self.floor = 0;
        if self.mode == List::Visited {
            if let Some(w) = &g.life.world {
                self.rows.extend(
                    w.families
                        .iter()
                        .filter_map(|f| f.address.find(&g.city).map(|i| (i, f.address.unit))),
                );
                if let Some(i) = w.index(w.last)
                    && let Some(first) = self.rows.iter().position(|&(k, u)| {
                        w.families[i].address == Address::of(&g.city.lots[k], u)
                    })
                {
                    self.rows.swap(0, first);
                }
            }
        } else {
            for &i in &self.lots {
                let lot = &g.city.lots[i];
                if self.mode == List::House && lot.stage > 1
                    || self.mode == List::Apartment && lot.stage <= 1
                {
                    continue;
                }
                let mut unit = 0;
                if self.mode == List::Move
                    && let Some(w) = &g.life.world
                    && let Some(f) = w.live()
                {
                    if f.address.find(&g.city) != Some(i)
                        && lot.capacity().saturating_sub(lot.residents) < f.members.len() as u32
                    {
                        continue;
                    }
                    let Some(k) =
                        (0..Address::units(lot)).find(|&u| w.at(Address::of(lot, u)).is_none())
                    else {
                        continue;
                    };
                    unit = k;
                }
                self.rows.push((i, unit));
            }
        }
        let query = self.query.to_lowercase();
        if !query.trim().is_empty() {
            // Search the real residents, including units other than the
            // first in a tower, without constructing a household for every
            // unopened apartment. Keep the selected tab's distance order.
            let matches = |s: &str| {
                let lower = s.to_lowercase();
                query.split_whitespace().all(|term| lower.contains(term))
            };
            let mut homes = std::collections::HashMap::<usize, Vec<u32>>::new();
            if self.mode != List::Move
                && let Some(w) = &g.life.world
            {
                for f in &w.families {
                    let Some(i) = f.address.find(&g.city) else {
                        continue;
                    };
                    let label = f.address.label(&g.city.lots[i]);
                    if matches(&label)
                        || f.members
                            .iter()
                            .any(|m| matches(&format!("{} {} {label}", m.bio.first, m.bio.last)))
                    {
                        homes.entry(i).or_default().push(f.address.unit);
                    }
                }
            }
            let mut result = Vec::new();
            for &(k, u) in &self.rows {
                let lot = &g.city.lots[k];
                let address = Address::of(lot, u);
                if matches(&address.title()) {
                    result.push((k, u));
                } else if self.mode == List::Visited {
                    if homes.get(&k).is_some_and(|doors| doors.contains(&u)) {
                        result.push((k, u));
                    }
                } else if let Some(doors) = homes.get(&k) {
                    result.extend(doors.iter().map(|&n| (k, n)));
                }
            }
            self.rows = result;
        }
        if let Some(&(_, u)) = self.rows.first() {
            self.unit = u;
        }
    }
    fn select(&mut self, n: usize) {
        self.doors = None;
        self.floor = 0;
        self.chosen = n;
        self.unit = self.rows.get(n).map_or(0, |r| r.1);
    }
    fn details<'a>(
        &'a mut self,
        g: &'a Game,
        i: usize,
        addr: Address,
    ) -> Result<(&'a House, Option<&'a Household>), &'static str> {
        let lot = &g.city.lots[i];
        if let Some(w) = &g.life.world
            && let Some(k) = w.at(addr)
        {
            return if self.mode == List::Move {
                Err("A played household already lives here")
            } else {
                Ok((&w.families[k].house, Some(&w.families[k])))
            };
        }
        if self.preview.as_ref().is_none_or(|(a, _)| *a != addr) {
            let count = if self.mode == List::Move {
                g.life.family().map_or(1, |f| f.members.len())
            } else {
                addr.residents(lot)
            };
            self.preview = Some((
                addr,
                if count == 0 {
                    Err("The remaining homes here are vacant")
                } else if self.mode == List::Move {
                    g.residence(i, addr, count)
                        .map(|h| Preview::Vacant(Box::new(h)))
                } else {
                    g.new_roster(i, addr.unit, false)
                        .map(|f| Preview::Occupied(Box::new(f)))
                },
            ));
        }
        let home = self.preview.as_ref().unwrap().1.as_ref().map_err(|e| *e)?;
        Ok((home.house(), home.family()))
    }
    pub(super) fn enter(&mut self, g: &mut Game, i: usize, unit: u32, who: Id) -> Why {
        let address = Address::of(g.city.lots.get(i).ok_or("Choose a home again")?, unit);
        if let Some(w) = g.life.world.as_mut()
            && let Some(k) = w.at(address)
        {
            let f = &mut w.families[k];
            f.index(who).ok_or("Choose a household member")?;
            f.selected = who;
            let family = f.id;
            return g.visit_family(family);
        }
        let Some((_, Ok(Preview::Occupied(mut roster)))) = self.preview.take() else {
            return Err("Choose a home again");
        };
        if roster.draft.address != address || roster.draft.index(who).is_none() {
            return Err("Choose a household member");
        }
        roster.draft.selected = who;
        g.move_into_home(*roster)
    }
}

impl Desk {
    pub(super) fn browse(&mut self, g: &Game, ui: &mut Ui) {
        let p = &ui.painter().clone();
        let screen = ui.max_rect();
        theme::veil(p, screen);
        let r = Rect::from_center_size(screen.center(), v(920., (screen.height() - 42.).min(674.)));
        card(p, r);
        heading(
            p,
            r,
            format!(
                "Homes   /   {}   /   {}",
                g.date(),
                hm((g.hour * 60.) as u64)
            ),
        );
        if icon(
            ui,
            inset(r, r.width() - 41., 4., 33., 32.),
            Icon::Close,
            false,
            "Return   ·   Esc",
        ) {
            self.send(C::CloseList);
        }
        let d = self.directory.as_mut().unwrap();
        let hint = if d.mode == List::Move {
            "Search addresses"
        } else {
            "Search addresses or played residents"
        };
        if search_field(
            ui,
            inset(r, 429., 4., 438., 32.),
            "home-search",
            hint,
            &mut d.query,
            &mut self.typing,
            false,
        ) {
            d.index(g);
        }
        let mut modes = vec![
            (List::Nearby, "Nearby"),
            (List::House, "Houses"),
            (List::Apartment, "Apartments"),
        ];
        if g.life.world.is_some() {
            modes.insert(0, (List::Visited, "My households"));
        }
        if g.life.playing() {
            modes.push((List::Move, "Move home"));
        }
        let wid = 898. / modes.len() as f32;
        for (index, (mode, s)) in modes.into_iter().enumerate() {
            if button(
                ui,
                inset(r, 12. + index as f32 * wid, 43., wid - 3., 32.),
                s,
                d.mode == mode,
            ) {
                d.mode = mode;
                d.preview = None;
                d.index(g);
            }
        }
        let left = inset(r, 12., 85., 348., r.height() - 147.);
        let right = inset(r, 369., 85., 538., r.height() - 147.);
        well(p, left);
        well(p, right);
        let per = (((left.height() - 43.) / 56.) as usize).max(1);
        let n = d.rows.len();
        let old = d.page;
        wheel(ui, left, &mut d.page, n, per);
        pages(
            ui,
            rect(left.center().x - 105., left.bottom() - 35., 210., 28.),
            &mut d.page,
            n,
            per,
        );
        let start = per * d.page;
        if d.page != old {
            d.select(start);
        }
        for (order, &(i, u)) in d.rows.iter().skip(start).take(per).enumerate() {
            let b = inset(left, 6., 6. + 56. * order as f32, 336., 53.);
            let lot = &g.city.lots[i];
            let address = Address::of(lot, u);
            let active = order + start == d.chosen;
            let row = plate(ui, b, active);
            let saved = g
                .life
                .world
                .as_ref()
                .and_then(|w| w.at(address).map(|k| &w.families[k]));
            let (title, subtitle) = if let Some(f) = saved {
                let m = f.active();
                let pic = self.images.portrait(ui.ctx(), m.id, &m.bio, m.outfit());
                face(p, inset(b, 5., 5., 43., 43.), pic, active);
                (
                    format!("{}   ·   {} in family", m.bio.last, f.members.len()),
                    address.label(lot),
                )
            } else {
                glyph(
                    p,
                    if lot.stage == 1 {
                        Icon::House
                    } else {
                        Icon::City
                    },
                    b.left_center() + v(25., 0.),
                    27.,
                    if active { DEEP } else { FOAM },
                );
                let count = Address::units(lot);
                (
                    address.title(),
                    format!(
                        "{}   ·   {} {}",
                        match (lot.stage, count) {
                            (1, 1) => "Detached house".to_owned(),
                            (1, n) => format!("{n} cottages"),
                            (_, 1) => "Apartment".to_owned(),
                            (_, n) => format!("{n} apartments"),
                        },
                        lot.occupied,
                        if lot.occupied == 1 {
                            "resident"
                        } else {
                            "residents"
                        }
                    ),
                )
            };
            fit_text(
                p,
                inset(b, 57., 2., 270., 25.),
                title,
                15.,
                if active { DEEP } else { PAPER },
            );
            fit_text(
                p,
                inset(b, 57., 26., 270., 22.),
                subtitle,
                13.,
                if active { CARD } else { SOFT },
            );
            if row.clicked() {
                d.chosen = order + start;
                d.doors = None;
                d.unit = u;
                d.floor = 0;
            }
        }
        if let Some(&(i, _)) = d.rows.get(d.chosen) {
            let lot = &g.city.lots[i];
            let max = Address::units(lot);
            if max > 1 && d.mode != List::Visited {
                let top = inset(right, 338., 8., 32., 32.);
                if icon(ui, top, Icon::Left, false, "Previous front door") {
                    d.doors = None;
                    d.unit = (d.unit + max - 1) % max;
                    d.floor = 0;
                }
                let pick = plate(ui, inset(right, 374., 8., 119., 32.), d.doors.is_some());
                mid(
                    p,
                    pick.rect,
                    if d.doors.is_some() {
                        "View floor plan".to_string()
                    } else {
                        format!("Doors  {}/{max}", d.unit + 1)
                    },
                    14.,
                    if d.doors.is_some() { DEEP } else { PAPER },
                );
                let hit = pick.clicked();
                if d.doors.is_some() {
                    pick.help("View floor plan");
                } else {
                    pick.help("Choose a front door");
                }
                if hit && d.doors.take().is_none() {
                    d.number.clear();
                    d.doors = Some(d.unit as usize / Directory::per_page(right))
                }
                if icon(
                    ui,
                    top.translate(v(159., 0.)),
                    Icon::Right,
                    false,
                    "Next front door",
                ) {
                    d.doors = None;
                    d.unit = (d.unit + 1) % max;
                    d.floor = 0;
                }
            }
            let address = Address::of(lot, d.unit);
            let saved = g
                .life
                .world
                .as_ref()
                .and_then(|w| w.at(address).map(|k| &w.families[k]));
            let moving = d.mode == List::Move;
            fit_text(
                p,
                inset(
                    right,
                    15.,
                    9.,
                    if max > 1 && d.mode != List::Visited {
                        316.
                    } else {
                        507.
                    },
                    30.,
                ),
                address.label(lot),
                21.,
                PAPER,
            );
            if d.doors.is_some() {
                d.choose_door(g, ui, right, i, &mut self.typing);
                return;
            }
            let room = inset(right, 13., 49., 512., right.height() - 191.);
            let floor = d.floor;
            let old = d.unit;
            let picked = d.picked.filter(|x| x.0 == address).map(|x| x.1);
            let search = d.query.to_lowercase();
            match d.details(g, i, address) {
                Ok((h, residents)) => {
                    let l = floor.min(h.levels.len() as u8 - 1);
                    let mut plan = room;
                    let member = residents.map(|f| {
                        plan.max.x -= 216.;
                        let list = rect(plan.right() + 10., room.top(), 206., room.height());
                        resident_list(
                            ui,
                            list,
                            &mut self.images,
                            f,
                            picked,
                            &search,
                            saved.is_some(),
                        )
                    });
                    draw_plan(ui, plan, h, l);
                    let price = h.moving_cost();
                    let b = room.bottom() + 10.;
                    let x = right.left() + 16.;
                    fit_text(
                        p,
                        rect(x, b, 362., 25.),
                        format!("{}   ·   {} m²", h.design, h.area()),
                        16.,
                        GOLD,
                    );
                    let count = h.levels.len();
                    if let (Some(f), Some(id)) = (residents, member) {
                        let person = f.person(id).unwrap();
                        fit_text(
                            p,
                            rect(x, b + 30., 358., 25.),
                            format!(
                                "{}   ·   Goal   {}",
                                person.bio.first,
                                person.bio.dream.name()
                            ),
                            14.,
                            PAPER,
                        );
                        tail(
                            p,
                            right.right() - 16.,
                            b + 42.,
                            format!("Funds   {}", money(f.cash)),
                            15.,
                            if f.cash < 0 { BAD } else { GRASS },
                        );
                        d.picked = Some((address, id));
                    }
                    for j in 0..count {
                        if button(
                            ui,
                            rect(
                                right.right() - 15. - count as f32 * 31. + j as f32 * 31.,
                                b,
                                29.,
                                25.,
                            ),
                            j + 1,
                            usize::from(l) == j,
                        ) {
                            d.floor = j as u8;
                        }
                    }
                    if moving {
                        fit_text(
                            p,
                            rect(x, b + 30., 498., 25.),
                            format!("Movers and furnishings   {}", money(price)),
                            14.,
                            PAPER,
                        );
                    }
                    let b = rect(right.right() - 241., right.bottom() - 52., 226., 39.);
                    if !moving
                        && saved.is_none()
                        && labeled(
                            ui,
                            rect(x, b.top(), 253., 39.),
                            Icon::Family,
                            "Create a household",
                            false,
                        )
                        .clicked()
                    {
                        self.command = Some(C::Create(i, old));
                    }
                    let name = if moving {
                        "Move household"
                    } else if saved.is_some() {
                        "Continue household"
                    } else {
                        "Play this home"
                    };
                    if moving && g.life.family().is_none_or(|f| f.cash < price) {
                        disabled(
                            ui,
                            b,
                            "Too expensive",
                            "Sell belongings or choose another property",
                        );
                    } else if action(ui, b, name, GOLD) {
                        if moving {
                            self.prompt = Some(Confirm::Move(i, old));
                        } else if let Some(who) = member {
                            self.command = Some(C::Visit(i, old, who));
                        }
                    }
                }
                Err(why) => {
                    wrap(p, room, why, 16., BAD);
                }
            }
        } else {
            let msg = if !d.query.trim().is_empty() {
                "No matches here. Try part of a street name or switch to a different tab."
            } else if d.mode == List::Visited {
                "You have no saved households here yet. Select Nearby to choose a home."
            } else if d.mode == List::Move {
                "No other home has room for the whole household yet."
            } else {
                "Build roads, zone homes and provide utilities. As soon as people move in, you can join a household here."
            };
            wrap(p, right.shrink(26.), msg, 17., PAPER);
            glyph(p, Icon::House, right.center(), 90., FOAM);
        }
        let hint = if d.mode == List::Move {
            "Your furniture travels with you in storage. Residents keep their skills, relationships, ambitions and savings."
        } else if g.life.world.is_some() {
            "F1 switches between home and city hall. All played households follow the same calendar."
        } else {
            "Play any occupied home. Time will slow to one minute per second. Your city and households will save together."
        };
        wrap(
            p,
            rect(r.left() + 16., r.bottom() - 47., r.width() - 32., 44.),
            hint,
            14.,
            SOFT,
        );
    }
}

/// Choose the first resident directly. A name search also finds someone
/// who is not currently the active person at a saved address.
fn resident_list(
    ui: &Ui,
    r: Rect,
    images: &mut ImageStore,
    f: &Household,
    picked: Option<Id>,
    search: &str,
    saved: bool,
) -> Id {
    let p = ui.painter();
    let mut who = picked
        .filter(|id| f.index(*id).is_some())
        .or_else(|| {
            if !saved || search.trim().is_empty() {
                return None;
            }
            f.members
                .iter()
                .find(|m| {
                    let name = m.bio.name().to_lowercase();
                    search.split_whitespace().all(|term| name.contains(term))
                })
                .map(|m| m.id)
        })
        .unwrap_or(f.selected);
    txt(p, r.left() + 2., r.top() + 12., "Play as", 15., GOLD);
    let count = f.members.len();
    tail(
        p,
        r.right() - 2.,
        r.top() + 12.,
        if count == 1 {
            "1 resident".to_string()
        } else {
            format!("{count} residents")
        },
        13.,
        SOFT,
    );
    let stride = ((r.height() - 25.) / count as f32).min(64.);
    for (i, m) in f.members.iter().enumerate() {
        let b = inset(r, 0., 28. + i as f32 * stride, r.width(), stride - 3.);
        let active = m.id == who;
        let name = m.bio.name();
        let note = if m.bio.stage() == Stage::Toddler {
            Stage::Toddler.name()
        } else {
            match m.work.trade {
                Trade::None => "Job hunting",
                Trade::Chef => "Chef",
                trade => trade.name(),
            }
        };
        let row = plate(ui, b, active).help(format!(
            "Play as {name}\n{}   ·   {}\n{}",
            m.bio.stage().name(),
            m.bio.traits[0].name(),
            m.bio.dream.name()
        ));
        let portrait = if saved {
            images.portrait(ui.ctx(), m.id, &m.bio, m.outfit())
        } else {
            images.prospect(ui.ctx(), i, &m.bio, m.outfit())
        };
        let side = (b.height() - 6.).min(51.);
        face(
            p,
            Rect::from_center_size(b.left_center() + v(5. + side * 0.5, 0.), v(side, side)),
            portrait,
            active,
        );
        let x = b.left() + side + 11.;
        let w = b.right() - x - 4.;
        fit_text(
            p,
            rect(x, b.center().y - 18., w, 19.),
            name,
            15.,
            if active { DEEP } else { PAPER },
        );
        fit_text(
            p,
            rect(x, b.center().y, w, 18.),
            format!("Age {}   ·   {note}", m.bio.age),
            13.,
            if active { CARD } else { SOFT },
        );
        if row.clicked() {
            who = m.id;
        }
    }
    who
}

pub(super) fn draw_plan(ui: &Ui, r: Rect, h: &House, l: u8) {
    use crate::life::catalogue::{FINISHES, Form, Place};
    let p = ui.painter();
    if !h.valid_size() {
        return;
    }
    theme::shade(
        p,
        r,
        Color::from_rgb(69, 97, 119),
        Color::from_rgb(40, 65, 83),
    );
    // Garden objects can extend beyond the building outline. Keep the
    // room drawing clipped and never paint across directory controls.
    let p = &p.with_clip_rect(r);
    let (min, max) = h.extent(l);
    let hover = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|a| r.contains(*a));
    let scale = ((r.width() - 32.) / (max.x - min.x).max(1.))
        .min((r.height() - 53.) / (max.y - min.y).max(1.));
    let at = |x: f32, z: f32| {
        r.center() + v(x - (min.x + max.x) * 0.5, (min.y + max.y) * 0.5 - z) * scale
    };
    let grid = Color::from_white_alpha(20);
    for i in -15..=15 {
        let x = r.center().x + scale * i as f32;
        if x > r.left() && x < r.right() {
            line(p, pt(x, r.top()), pt(x, r.bottom()), grid);
        }
        let y = r.center().y + scale * i as f32;
        if y > r.top() && y < r.bottom() {
            line(p, pt(r.left(), y), pt(r.right(), y), grid);
        }
    }
    for z in 0..h.depth {
        for x in 0..h.width {
            let n = h.tile(l, [x, z]);
            if n > 0 {
                let r =
                    Rect::from_min_size(at(x as f32, z as f32 + 1.), v(scale + 0.2, scale + 0.2));
                box_fill(p, r, 0, swatch(house::SURFACES[n as usize].1));
            }
        }
    }
    // Draw rugs first and overhead lights last. The same footprints,
    // finishes and rotations the player can change inside the home apply here.
    let mut furniture = h
        .items
        .iter()
        .filter(|it| {
            it.at
                .is_some_and(|s| s.level == l && h.tile(l, s.tile()) > 0)
        })
        .collect::<Vec<_>>();
    furniture.sort_by_key(|i| match i.form().place() {
        Place::Flat => 0,
        Place::Floor => 1,
        Place::Wall => 2,
        Place::Top => 3,
        Place::Ceiling => 4,
    });
    for it in furniture {
        if it.form().place() != Place::Ceiling {
            let mid = it.center();
            let [x, z] = it.size();
            let box1 =
                Rect::from_center_size(at(mid.x, mid.y), v(x as f32, z as f32) * scale * 0.5)
                    .shrink(0.6);
            if box1.is_positive() {
                let color = swatch(FINISHES[it.finish as usize].1);
                let dark = Color::from_black_alpha(129);
                let white = Color::from_white_alpha(167);
                let inset = box1.shrink(1.5);
                if matches!(
                    it.form(),
                    Form::RoundTable
                        | Form::Pot
                        | Form::FloorLamp
                        | Form::Stool
                        | Form::Bowl
                        | Form::Vase
                ) {
                    let radius = box1.width().min(box1.height()) * 0.46;
                    p.circle(
                        box1.center() + v(0., 1.3),
                        radius,
                        color,
                        Stroke::new(1., dark),
                    );
                } else {
                    let dir = house::direction(it.turn);
                    let forward = v(dir[0] as f32, -dir[1] as f32);
                    let side = v(forward.y, -forward.x);
                    let size = box1.size();
                    let d = (forward.dot(size)).abs() * 0.5;
                    let w = (side.dot(size)).abs() * 0.5;
                    let back = box1.center() - forward * d;
                    box_fill(p, box1.translate(v(1., 1.5)), 2, dark);
                    box_fill(p, box1, 2, color);
                    rim(p, box1, 2, dark);
                    if it.form().bed() {
                        let a = back + forward * (d * 0.42);
                        p.line_segment(
                            [a - side * w * 0.70, a + side * w * 0.70],
                            Stroke::new(d * 0.43, PAPER),
                        );
                        let seam = back + forward * d * 0.76;
                        line(p, seam - side * w * 0.95, seam + side * w * 0.95, white);
                    } else if it.form().seat() {
                        let a = back + forward * d * 0.30;
                        p.line_segment(
                            [a - side * w * 0.86, a + side * w * 0.86],
                            Stroke::new(d * 0.32, dark),
                        );
                    } else if it.form() == Form::Cooker {
                        for x in [-1., 1.] {
                            for y in [-1., 1.] {
                                p.circle_filled(
                                    box1.center() + v(x, y) * size * 0.21,
                                    w.min(d) * 0.27,
                                    DEEP,
                                );
                            }
                        }
                    } else if inset.is_positive() {
                        rim(p, inset, 1, white);
                    }
                }
            }
        }
    }
    for flight in h.levels[l as usize].stairs.iter().chain(
        l.checked_sub(1)
            .into_iter()
            .flat_map(|i| h.levels[i as usize].stairs.iter()),
    ) {
        let [dx, dz] = house::direction(flight.turn);
        let front = v(dx as f32, -dz as f32);
        let cross = v(front.y, -front.x) * scale * 0.43;
        let center = at(flight.x as f32 + 0.5, flight.z as f32 + 0.5);
        for j in 0..=12 {
            let q = center + front * ((j as f32 * 0.25 - 0.5) * scale);
            p.line_segment([q - cross, q + cross], Stroke::new(1.5, PAPER));
        }
        p.arrow(center, front * (2.1 * scale), Stroke::new(1.8, DEEP));
    }
    for w in &h.levels[l as usize].walls {
        let e = w.edge;
        let (x, z) = (e.x as f32, e.z as f32);
        let a = at(x, z);
        let b = if e.vertical {
            at(x, z + 1.)
        } else {
            at(x + 1., z)
        };
        let color = if w.face.walk() {
            GOLD
        } else if w.face == house::Face::Window {
            FOAM
        } else {
            PAPER
        };
        let tangent = if e.vertical { v(0., -1.) } else { v(1., 0.) };
        let into = if e.vertical { v(1., 0.) } else { v(0., -1.) };
        if w.face.walk() {
            let sign = if h.tile(l, e.tiles()[1]) == 0 {
                -1.
            } else {
                1.
            };
            let points = (0..=10)
                .map(|i| {
                    let a1 = std::f32::consts::FRAC_PI_2 * i as f32 * 0.1;
                    a + (tangent * a1.cos() + into * (a1.sin() * sign)) * scale
                })
                .collect();
            p.add(egui::Shape::line(
                points,
                Stroke::new(1., Color::from_white_alpha(180)),
            ));
            line(p, a, a + into * (sign * scale), GOLD);
        } else {
            for (s, tile) in e.tiles().into_iter().enumerate() {
                if h.tile(l, tile) == 0 {
                    continue;
                }
                let sign = if s == 0 { -1. } else { 1. };
                let shift = into * (2.1 * sign);
                let c = w.color_at(vec2(tile[0] as f32 + 0.5, tile[1] as f32 + 0.5));
                p.line_segment(
                    [a + shift, b + shift],
                    Stroke::new(2., swatch(FINISHES[c as usize].1)),
                );
            }
        }
        p.line_segment(
            [a, b],
            Stroke::new(if w.face.walk() { 1.4 } else { 2.3 }, color),
        );
    }
    // Centre room names over usable floor rather than the bounding box of
    // an L-shaped room. Hover reveals area and light without covering furniture.
    let mut used = Vec::<Rect>::new();
    for room in h.rooms(l) {
        let center = room
            .tiles
            .iter()
            .map(|[x, z]| vec2(*x as f32 + 0.5, *z as f32 + 0.5))
            .sum::<Vec2>()
            / room.tiles.len() as f32;
        let tile = room
            .tiles
            .iter()
            .min_by_key(|[x, z]| {
                (center.distance_squared(vec2(*x as f32 + 0.5, *z as f32 + 0.5)) * 1000.) as u32
            })
            .unwrap();
        let point = |[x, z]: [i16; 2]| at(x as f32 + 0.5, z as f32 + 0.5);
        let hot = hover.is_some_and(|pos| {
            room.tiles
                .iter()
                .any(|t| Rect::from_center_size(point(*t), v(scale, scale)).contains(pos))
        });
        if hot {
            for &t in &room.tiles {
                box_fill(
                    p,
                    Rect::from_center_size(point(t), v(scale, scale)),
                    0,
                    Color::from_white_alpha(28),
                );
            }
            let info = format!(
                "{}   ·   {} m²   ·   {} windows",
                room.name(),
                room.tiles.len(),
                room.windows
            );
            let line = inset(r, 8., r.height() - 24., r.width() - 16., 22.);
            box_fill(p, line, 0, DEEP);
            mid(p, line, info, 13., PAPER);
        }
        let name = room.name();
        let w = p
            .layout_no_wrap(name.to_owned(), FontId::proportional(13.), PAPER)
            .size()
            .x
            + 12.;
        let pos = at(center.x, center.y);
        let anchor = if (pos - point(*tile)).length() < scale {
            pos
        } else {
            point(*tile)
        };
        let b = Rect::from_center_size(anchor, v(w, 21.));
        if room.tiles.len() >= 4
            && r.shrink(1.).contains_rect(b)
            && b.bottom() < r.bottom() - 24.
            && !used.iter().any(|other| other.expand(2.).intersects(b))
        {
            used.push(b);
            box_fill(p, b, 2, Color::from_black_alpha(176));
            mid(p, b, name, 13., if hot { GOLD } else { PAPER });
        }
    }
}

impl Desk {
    pub(super) fn choice(&mut self, g: &Game, i: usize, ui: &Ui) {
        let p = ui.painter();
        let w = g.life.world.as_ref().unwrap();
        let home = &w.families[i];
        let Some(c) = home.decision else {
            return;
        };
        let full = ui.max_rect();
        theme::veil(p, full);
        let r = Rect::from_center_size(full.center(), v(582., 459.));
        card(p, r);
        heading(p, r, c.story.name());
        let left = r.left() + 19.;
        let invite = inset(r, 16., 48., 550., 106.);
        well(p, invite);
        self.picture(
            ui,
            home,
            Target::Person(c.lead),
            inset(invite, 7., 7., 92., 92.),
            None,
        );
        txt(
            p,
            left + 108.,
            r.top() + 69.,
            live::address_label(g, home),
            14.,
            GOLD,
        );
        wrap(
            p,
            inset(invite, 108., 38., 427., 66.),
            c.prompt(home),
            15.,
            PAPER,
        );
        txt(
            p,
            left,
            r.top() + 176.,
            format!("Decision by {}   ·   {}", hm(c.due), weekday(c.due)),
            13.5,
            SOFT,
        );
        let default = c.suggested(home);
        for (k, title) in c.options(home).into_iter().enumerate() {
            let b = inset(r, 17., 195. + 55. * k as f32, 548., 50.);
            if let Err(reason) = home.option_reason(c, k) {
                blank(p, b);
                txt(p, left + 9., b.top() + 15., title, 14.5, MUTE);
                txt(p, left + 9., b.top() + 35., reason, 13., BAD);
                continue;
            }
            let response = plate(ui, b, false);
            txt(p, left + 12., b.center().y, title, 15., PAPER);
            if k == default {
                let name = home
                    .person(c.lead)
                    .map_or("Their", |q| q.bio.first.as_str());
                tail(
                    p,
                    b.right() - 14.,
                    b.center().y,
                    format!("{name}’s choice"),
                    13.,
                    FOAM,
                );
            }
            if response.clicked() {
                self.send(C::Choose(i, k));
            }
        }
        let lead = home.person(c.lead);
        if let Some(q) = lead {
            let why = format!(
                "{}   ·   {}   ·   {}",
                q.bio.traits[0].name(),
                q.bio.traits[1].name(),
                q.bio.dream.name()
            );
            fit_text(p, inset(r, 18., 367., 546., 23.), why, 13.5, SOFT);
        }
        if button(ui, inset(r, 17., 401., 548., 39.), "Let them decide", false) {
            self.send(C::Choose(i, default));
        }
    }
    pub(super) fn confirm(&mut self, g: &Game, ui: &Ui, screen: Rect, prompt: Confirm) {
        let p = ui.painter();
        theme::veil(p, screen);
        let (heading_text,text,apply,cmd)=match prompt{
            Confirm::Discard if self.directory.is_some()&&self.studio.is_some()=>("Leave the creator?","Your new household has not moved in. Leave without saving these people?".to_owned(),"Discard",C::Discard),
            Confirm::Discard=>("Discard changes?","The last applied version will stay in your city. Changes in this draft will be lost.".to_string(),"Discard",C::Discard),
            Confirm::MoveIn(home,who,all)=>{
                self.moving_in(g,ui,screen,home,who,all);
                return;
            }
            Confirm::Move(i,u)=>{
                let a=Address::of(&g.city.lots[i],u);
                let amount=self.directory.as_ref().and_then(|d|d.preview.as_ref()).and_then(|(_,h)|h.as_ref().ok()).map_or(0,|p|p.house().moving_cost());
                ("Move household?",format!("Move everyone to {} for {}? Furniture travels in storage. Current activities will stop.",a.label(&g.city.lots[i]),money(amount)),"Move",C::Relocate(a))
            }
            Confirm::Loan=>("Borrow from the community?","Receive $1,000 today. Your next six housing bills will each include a $200 payment. Total repayment is $1,200.".into(),"Accept loan",C::Borrow),
            Confirm::Order(o)=>{
                let f=g.life.family().unwrap();
                let with=o.with().and_then(|id|f.person(id)).map_or(String::new(),|p|format!(" with {}",p.bio.name()));
                let text=match o.act{
                    Act::Birthday=>format!("{} will turn {} at the celebration.",f.active().bio.first,f.active().bio.age+1),
                    Act::Adopt=>"Welcome a child to this address. Your household will need room, food and time for care.".to_owned(),
                    Act::Join=>format!("Share a home{with}? You will control everyone in the household."),
                    _=>format!("{}{}? This changes the relationship between these two people.",o.act.name(),with)
                };
                (o.act.name(),format!("{text}   {}",if o.act.price(f.active())>0{format!("Cost  {}",money(o.act.price(f.active())))}else{String::new()}),"Add to queue",C::Do(o))
            }
            Confirm::Job(job)=>{
                let new=match job{Trade::None=>"Leave the current job.".into(),Trade::Retired=>"Retire and start receiving a daily pension.".into(),_=>format!("Start in {} at grade 1.",job.name())};
                ("Change career?",format!("{new} Existing skills stay with you. Your grade, leave and performance will reset."),"Confirm",C::Job(job))
            }
        };
        let b = Rect::from_center_size(screen.center(), v(482., 212.));
        card(p, b);
        heading(p, b, heading_text);
        wrap(p, inset(b, 19., 53., 444., 92.), text, 15., PAPER);
        if button(ui, inset(b, 18., 157., 216., 36.), "Go back", false) {
            self.prompt = None;
        }
        if action(ui, inset(b, 245., 157., 217., 36.), apply, GOLD) {
            self.prompt = None;
            if matches!(cmd, C::Job(_)) {
                self.tab = 0;
                self.page = 0;
            }
            self.send(cmd);
        }
    }
}

impl Desk {
    fn moving_in(&mut self, g: &Game, ui: &Ui, screen: Rect, home: Id, who: Id, everyone: bool) {
        let p = ui.painter();
        let r = Rect::from_center_size(screen.center(), v(516., 344.));
        card(p, r);
        heading(p, r, "Share this home?");
        let offer = g.offer(home, who, everyone);
        let other = g
            .life
            .world
            .as_ref()
            .and_then(|w| w.index(home).map(|k| &w.families[k]));
        let Some(family) = other else {
            self.prompt = None;
            return;
        };
        let all = offer.as_ref().is_ok_and(|o| o.all);
        let options = family
            .members
            .iter()
            .any(|m| m.id != who && m.bio.stage().adult());
        let single = family.person(who).unwrap();
        let choice = inset(r, 19., 52., 478., 32.);
        if options {
            if button(
                ui,
                inset(choice, 0., 0., 235., 32.),
                format!("Only {}", single.bio.first),
                !everyone,
            ) {
                self.prompt = Some(Confirm::MoveIn(home, who, false));
            }
            if button(
                ui,
                inset(choice, 241., 0., 237., 32.),
                format!("All {} residents", family.members.len()),
                everyone,
            ) {
                self.prompt = Some(Confirm::MoveIn(home, who, true));
            }
        } else if family.members.len() > 1 {
            fit_text(
                p,
                choice,
                "The last adult will bring their dependants.",
                15.,
                GOLD,
            );
        } else {
            fit_text(p, choice, "One resident lives at this address.", 15., FOAM);
        }
        if button(ui, inset(r, 19., 290., 232., 36.), "Go back", false) {
            self.prompt = None;
        }
        let apply = inset(r, 261., 290., 235., 36.);
        let o = match offer {
            Ok(o) => o,
            Err(why) => {
                wrap(p, inset(r, 19., 112., 478., 100.), why, 16., GOLD);
                disabled(ui, apply, "Move in", why);
                return;
            }
        };
        let names = if o.count > 1 {
            family
                .members
                .iter()
                .map(|m| m.bio.first.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            o.name
        };
        let total = g.life.family().unwrap().members.len() + o.count;
        fit_text(p, inset(r, 19., 94., 478., 26.), names, 17., PAPER);
        fit_text(
            p,
            inset(r, 19., 123., 478., 24.),
            format!(
                "{}   →   {} people here",
                live::address_label(g, family),
                total
            ),
            14.,
            SOFT,
        );
        let text = if all {
            format!(
                "Combine funds ({}) and add {} in unpaid bills and loans to this household’s balance due. Belongings go into storage. Everyone keeps their contacts.",
                money(o.savings),
                money(o.outstanding)
            )
        } else {
            format!(
                "{} will bring {} from the household's savings. The others will keep their furniture, home and outstanding bills.",
                single.bio.first,
                money(o.savings)
            )
        };
        wrap(p, inset(r, 19., 156., 478., 94.), text, 15., PAPER);
        fit_text(
            p,
            inset(r, 19., 247., 478., 26.),
            "Visits and current activities for moving residents will end.",
            14.,
            GOLD,
        );
        if action(ui, apply, "Move in", FOAM) {
            self.prompt = None;
            self.send(C::MoveIn(home, who, everyone));
        }
    }
}

impl Directory {
    pub(super) fn back_to_plan(&mut self) -> bool {
        self.doors.take().is_some()
    }
    fn per_page(r: Rect) -> usize {
        4 * (((r.height() - 149.) / 61.) as usize).max(1)
    }
    fn choose_door(&mut self, g: &Game, ui: &mut Ui, r: Rect, i: usize, typing: &mut bool) {
        let p = &ui.painter().clone();
        let lot = &g.city.lots[i];
        let per = Self::per_page(r);
        let mut page = self.doors.unwrap_or(0);
        let max = Address::units(lot);
        let mut local = false;
        if max as usize > per {
            let search = inset(r, 274., 54., 250., 34.);
            if search_field(
                ui,
                search,
                "door-number",
                "Find a unit number",
                &mut self.number,
                &mut local,
                false,
            ) {
                page = 0;
            }
            *typing |= local;
        }
        txt(
            p,
            r.left() + 15.,
            r.top() + 71.,
            "Choose a front door",
            17.,
            GOLD,
        );
        let term = self.number.trim().to_lowercase();
        let options: Vec<_> = (0..max)
            .filter(|&u| {
                term.is_empty() || Address::of(lot, u).door(lot).to_lowercase().contains(&term)
            })
            .collect();
        if options.is_empty() {
            wrap(
                p,
                inset(r, 16., 107., 493., 56.),
                "No matching unit number in this building.",
                15.,
                SOFT,
            );
        }
        wheel(ui, r, &mut page, options.len(), per);
        pages(
            ui,
            rect(r.center().x - 107., r.bottom() - 43., 214., 32.),
            &mut page,
            options.len(),
            per,
        );
        self.doors = Some(page);
        for (k, &u) in options.iter().skip(page * per).take(per).enumerate() {
            let b = inset(
                r,
                13. + (k % 4) as f32 * 129.,
                98. + (k / 4) as f32 * 61.,
                124.,
                55.,
            );
            let address = Address::of(lot, u);
            let saved = g
                .life
                .world
                .as_ref()
                .and_then(|w| w.at(address).map(|k| &w.families[k]));
            let count = address.residents(lot);
            let unavailable = if self.mode == List::Move {
                saved.is_some()
            } else {
                saved.is_none() && count == 0
            };
            let detail = if let Some(f) = saved {
                f.active().bio.last.clone()
            } else if count == 0 {
                "Vacant".into()
            } else if count == 1 {
                "1 resident".into()
            } else {
                format!("{count} residents")
            };
            if unavailable {
                disabled(
                    ui,
                    b,
                    address.door(lot),
                    if saved.is_some() {
                        "Already home to another played family"
                    } else {
                        "No residents here yet"
                    },
                );
                continue;
            }
            let selected = u == self.unit;
            let row = plate(ui, b, selected);
            mid(
                p,
                inset(b, 3., 3., 118., 24.),
                address.door(lot),
                15.,
                if selected { DEEP } else { PAPER },
            );
            fit_text(
                p,
                inset(b, 10., 27., 105., 23.),
                detail,
                13.,
                if selected { CARD } else { SOFT },
            );
            if row.clicked() {
                self.unit = u;
                self.floor = 0;
                self.doors = None;
            }
        }
        let hint = if self.mode == List::Move {
            "Select an available home to see what the move will cost."
        } else {
            "Choose a door to see its floor plan before you start playing."
        };
        wrap(
            p,
            rect(r.left(), r.bottom() + 9., r.width(), 49.),
            hint,
            14.,
            SOFT,
        );
    }
}
