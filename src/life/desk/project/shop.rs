//! Browse by room or by job. The catalog, search, preview and placement
//! retain the same product key, including when unpacking a stored object.
use super::*;
use catalogue::{Form, Place};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Group {
    Seats,
    Tables,
    Beds,
    Storage,
    Kitchen,
    Bath,
    Lights,
    Decor,
    Plants,
    Fun,
    Tech,
    Study,
    Music,
    Fitness,
    Toys,
}

impl Group {
    const ALL: [Self; 15] = [
        Self::Seats,
        Self::Tables,
        Self::Beds,
        Self::Storage,
        Self::Kitchen,
        Self::Bath,
        Self::Lights,
        Self::Decor,
        Self::Plants,
        Self::Fun,
        Self::Tech,
        Self::Study,
        Self::Music,
        Self::Fitness,
        Self::Toys,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Seats => "Seating",
            Self::Tables => "Tables",
            Self::Beds => "Beds",
            Self::Storage => "Storage",
            Self::Kitchen => "Cooking",
            Self::Bath => "Plumbing",
            Self::Lights => "Lights",
            Self::Decor => "Decor",
            Self::Plants => "Garden",
            Self::Fun => "Games",
            Self::Tech => "Tech",
            Self::Study => "Skills",
            Self::Music => "Music",
            Self::Fitness => "Exercise",
            Self::Toys => "Toys",
        }
    }
    fn primary(form: Form) -> Self {
        use Form::*;
        match form {
            Sofa | Armchair | Bench | Ottoman | Stool | Chair | Deckchair => Self::Seats,
            Table | RoundTable | Console | Desk | CoffeeTable | SideTable | Counter | Island
            | Bar => Self::Tables,
            Bed | Bunk | Daybed => Self::Beds,
            Dresser | Wardrobe | Vanity | Bookshelf | Shelf | Basket | CoatStand | Cabinet
            | Chest => Self::Storage,
            Fridge | Cooker | Coffee | Kettle | Microwave | Toaster | Grill => Self::Kitchen,
            Sink | Washer | Dishwasher | Toilet | Shower | Tub | Basin | Rail | Screen => {
                Self::Bath
            }
            FloorLamp | Lamp | Sconce | Pendant | Lantern | Neon | Candle => Self::Lights,
            Planter | Flower | Tree | Pot | Fountain | Birdhouse | Parasol | Greenhouse
            | Watering => Self::Plants,
            Chess | Arcade | Foosball | Pool | Darts | Pinball | Cards | ConsoleGame => Self::Fun,
            Computer | Laptop | Television | Speaker | Radio | Clock | Phone | Fan | Projector => {
                Self::Tech
            }
            Easel | Machine | Workbench | Camera | Telescope | Books | Globe | Board => Self::Study,
            Piano | Guitar | Drum | Violin | Turntable | Record => Self::Music,
            Bike | Treadmill | Weights | Punchbag | Yoga | Hoop => Self::Fitness,
            Blocks | Dollhouse | Teddy | Train | Playmat | Horse | Drawing | Slide | Swing => {
                Self::Toys
            }
            Fireplace | Mirror | Rug | Carpet | Art | Print | Blinds | Vase | Bowl | Sculpture
            | Aquarium | Frame | Doormat => Self::Decor,
        }
    }
    fn fits(self, f: Form) -> bool {
        use Form::*;
        self == Self::primary(f)
            || match self {
                Self::Study => matches!(f, Bookshelf | Desk | Computer | Laptop | Chess | Drawing),
                Self::Music => matches!(f, Speaker | Radio),
                Self::Seats => f.seat(),
                Self::Kitchen => matches!(f, Sink | Counter | Island | Dishwasher),
                Self::Fun => matches!(f, Computer | Television | Projector),
                _ => false,
            }
    }
}
fn requirements(form: Form) -> &'static str {
    match form.place() {
        Place::Floor if form.powered() && form.plumbed() => "Power and water",
        Place::Wall => "Hang on a wall",
        Place::Ceiling => "Ceiling",
        Place::Top => "Place on a surface",
        Place::Flat => "Under furniture",
        _ if form.powered() => "Needs power",
        _ if form.plumbed() => "Needs water",
        _ if form.garden() => "Outdoors",
        _ => "Floor",
    }
}
fn product_terms(product: Product) -> String {
    use Form::*;
    let spec = product.spec();
    let form = spec.form;
    let kind = match form {
        Sofa => "sofa couch loveseat settee",
        Armchair => "armchair chair recliner",
        Cooker => "oven cooker stove range",
        Fridge => "fridge refrigerator freezer",
        Television => "tv television",
        Basin | Sink => "basin sink wash",
        Toilet => "toilet wc bladder",
        Shower | Tub => "bathtub shower hygiene",
        Computer | Laptop => "computer laptop pc",
        Bed | Daybed | Bunk => "bed sleep nap rest energy",
        _ => "",
    };
    // Product names need not contain the role or the action name.
    format!(
        "{} {} {} {:?} {:?} {:?} {} {} {}",
        spec.name,
        spec.room.name(),
        Group::primary(form).label(),
        spec.style,
        form,
        spec.cuts,
        kind,
        requirements(form),
        action::uses(form)
            .iter()
            .map(|a| a.name())
            .collect::<Vec<_>>()
            .join(" ")
    )
    .to_lowercase()
}
fn find_product(product: Product, query: &str) -> bool {
    use std::{collections::HashMap, sync::LazyLock};
    static TERMS: LazyLock<HashMap<Product, String>> = LazyLock::new(|| {
        SHOP.iter()
            .copied()
            .map(|p| (p, product_terms(p)))
            .collect()
    });
    if query.is_empty() {
        return true;
    }
    let words = &TERMS[&product];
    query.split_whitespace().all(|w| {
        let w = if w.len() > 3 {
            w.strip_suffix('s').unwrap_or(w)
        } else {
            w
        };
        words.contains(w)
    })
}
type Entry = (Product, Option<u32>, u8);
impl Project {
    fn matches(&self, p: Product, query: &str) -> bool {
        let spec = p.spec();
        self.category.is_none_or(|room| spec.room == room)
            && self.group.is_none_or(|group| group.fits(spec.form))
            && (!self.pinned || self.favorites.contains(&p))
            && (!self.affordable || spec.price <= self.affordable_funds)
            && find_product(p, query)
    }
    fn reset_filters(&mut self) {
        self.category = None;
        self.group = None;
        self.storage = false;
        self.pinned = false;
        self.search.clear();
        self.page = 0;
        self.clear_cursor();
    }
    fn department(&mut self, ui: &Ui, r: Rect, h: &House) {
        let gap = (r.width() + 4.) / 3.;
        let step = (r.height() + 4.) / 7.;
        let at = |i: usize, k: usize| {
            inset(
                r,
                (i % 3) as f32 * gap,
                k as f32 * step,
                gap - 4.,
                step - 4.,
            )
        };
        for (i, text) in ["Rooms", "Uses", "All"].into_iter().enumerate() {
            let active = match i {
                0 => !self.uses,
                1 => self.uses,
                _ => {
                    self.category.is_none()
                        && self.group.is_none()
                        && !self.pinned
                        && !self.storage
                        && self.search.trim().is_empty()
                }
            };
            let res = hit(ui, at(i, 0));
            let p = ui.painter();
            if res.hovered() {
                box_fill(p, res.rect, 7, HOVER);
            }
            mid(p, res.rect, text, 15., if active { FOAM } else { PAPER });
            if active && i < 2 {
                box_fill(
                    p,
                    inset(
                        res.rect,
                        5.,
                        res.rect.height() - 3.,
                        res.rect.width() - 10.,
                        3.,
                    ),
                    2,
                    FOAM,
                );
            }
            if res
                .help(
                    [
                        "Browse by room",
                        "Browse by function",
                        "Clear search and show everything",
                    ][i],
                )
                .clicked()
            {
                self.reset_filters();
                if i < 2 {
                    self.uses = i == 1;
                } else {
                    self.affordable = false;
                }
            }
        }
        for (i, (&room, group)) in ROOMS.iter().zip(Group::ALL).enumerate() {
            let (name, active) = if self.uses {
                (group.label(), self.group == Some(group))
            } else {
                (room.name(), self.category == Some(room))
            };
            if button(ui, at(i, i / 3 + 1), name, active) {
                self.reset_filters();
                if self.uses {
                    self.group = Some(group)
                } else {
                    self.category = Some(room)
                }
            }
        }
        let count = h.items.iter().filter(|it| it.at.is_none()).count();
        if button(ui, at(0, 6), format!("Stored {count}"), self.storage) {
            self.reset_filters();
            self.storage = true;
            self.affordable = false;
        }
        if button(
            ui,
            at(1, 6),
            format!("Pinned {}", self.favorites.len()),
            self.pinned,
        ) {
            self.reset_filters();
            self.pinned = true;
        }
        let cell = at(2, 6);
        let res = plate(ui, cell, self.affordable);
        mid(
            ui.painter(),
            cell,
            "In budget",
            13.5,
            if self.affordable { DEEP } else { PAPER },
        );
        if res.help("Show only items you can afford").clicked() {
            self.affordable = !self.affordable;
            self.storage = false;
            self.page = 0;
            self.clear_cursor();
        }
    }

    fn catalog(&self, h: &House) -> Vec<Entry> {
        let query = self.search.trim().to_lowercase();
        let mut list: Vec<Entry> = if self.storage {
            h.items
                .iter()
                .filter(|i| i.at.is_none() && find_product(i.product, &query))
                .map(|i| (i.product, Some(i.id), i.finish))
                .collect()
        } else {
            SHOP.iter()
                .copied()
                .filter(|k| self.matches(*k, &query))
                .map(|k| (k, None, self.stock_finish(k)))
                .collect()
        };
        match self.sort {
            1 => list.sort_by_key(|e| e.0.spec().price),
            2 => list.sort_by_key(|e| -e.0.spec().price),
            3 => list.sort_by_key(|e| std::cmp::Reverse(e.0.spec().quality)),
            _ => {}
        }
        list
    }
    pub(super) fn shop(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        h: &House,
        images: &mut ImageStore,
        typing: &mut bool,
    ) -> Option<Command> {
        let p = ui.painter().clone();
        let mut command = None;
        let menu = (r.width() * 0.24).clamp(243., 312.);
        let detail = (r.width() * 0.29).clamp(312., 356.);
        let grid = inset(
            r,
            menu + 13.,
            0.,
            r.width() - menu - detail - 26.,
            r.height(),
        );
        let details = inset(r, r.width() - detail, 0., detail, r.height());
        self.department(ui, inset(r, 0., 0., menu, r.height().min(273.)), h);
        let w = grid.width();
        let header = |x, width| inset(grid, x, 0., width, 34.);
        let search = header(0., w - 273.);
        box_fill(&p, search, 9, DEEP);
        glyph(&p, Icon::Zoom, search.left_center() + v(16., 0.), 17., SOFT);
        let query_field = inset(search, 31., 1., search.width() - 65., 32.);
        let response = ui.put(
            query_field,
            egui::TextEdit::singleline(&mut self.search)
                .id_salt("store-search")
                .hint_text(
                    egui::RichText::new(if self.storage {
                        "Search storage"
                    } else {
                        "Search all"
                    })
                    .color(SOFT),
                )
                .char_limit(40)
                .text_color(PAPER)
                .font(FontId::proportional(15.))
                .frame(egui::Frame::NONE)
                .align(Align::LEFT_CENTER)
                .desired_width(query_field.width()),
        );
        replay::geometry::observe(&response);
        replay::geometry::describe(&response, "Search all");
        *typing = response.has_focus();
        if response.has_focus() {
            rim(&p, search, 9, FOAM);
        }
        if response.changed() {
            self.page = 0;
            self.clear_cursor();
            if !self.storage {
                self.category = None;
                self.group = None;
                self.pinned = false;
            }
        }
        if !self.search.is_empty()
            && icon(
                ui,
                header(search.width() - 31., 31.),
                Icon::Close,
                false,
                "Clear search",
            )
        {
            self.search.clear();
            self.page = 0;
        }
        let sort = header(w - 268., 95.);
        let change = plate(ui, sort, false);
        mid(
            &p,
            sort,
            ["Featured", "Price ↑", "Price ↓", "Quality"][self.sort as usize],
            14.,
            PAPER,
        );
        if change
            .help("Sort by collection, price or quality")
            .clicked()
        {
            self.sort = (self.sort + 1) % 4;
            self.page = 0;
        }
        let cols = (grid.width() / 89.).floor().max(3.) as usize;
        let rows = if self.expanded { 3 } else { 2 };
        let per = cols * rows;
        if icon(
            ui,
            header(w - 34., 34.),
            if self.expanded { Icon::Down } else { Icon::Up },
            self.expanded,
            if self.expanded {
                "Show two rows"
            } else {
                "Show another row"
            },
        ) {
            self.expanded = !self.expanded;
            self.page = self.page * rows / if self.expanded { 3 } else { 2 };
        }
        let list = self.catalog(h);
        let inside = live::below(grid, 40.);
        wheel(ui, inside, &mut self.page, list.len(), per);
        let paging = header(w - 169., 130.);
        pages(ui, paging, &mut self.page, list.len(), per);
        if list.len() <= per {
            let n = list.len();
            mid(
                &p,
                paging,
                if n == 1 {
                    "1 item".into()
                } else {
                    format!("{n} items")
                },
                14.,
                SOFT,
            );
        }
        if list.is_empty() {
            let text = if self.storage && self.search.is_empty() {
                "Store an item from your home to keep it for later. Stored items travel with you when you move."
            } else if self.pinned && self.favorites.is_empty() {
                "Select an item and click the heart to pin it here."
            } else if self.affordable {
                "Nothing in this selection fits the remaining budget. Turn off In budget to compare prices."
            } else {
                "No results. Search by item, room or activity, such as sofa, bedroom or sleep."
            };
            well(&p, inside);
            wrap(&p, inside.shrink(16.), text, 15., SOFT);
            if button(
                ui,
                rect(inside.left() + 16., inside.bottom() - 54., 156., 38.),
                "Show all items",
                false,
            ) {
                self.reset_filters();
                self.affordable = false;
            }
        }
        let mut display = None;
        let pitch = (grid.width() + 5.) / cols as f32;
        let height = (inside.height() + 5.) / rows as f32;
        for (n, &(product, id, finish)) in list.iter().skip(self.page * per).take(per).enumerate() {
            let spec = product.spec();
            let rect = inset(
                inside,
                (n % cols) as f32 * pitch,
                (n / cols) as f32 * height,
                pitch - 5.,
                height - 5.,
            );
            let res = hit(ui, rect);
            let selected = id.map_or(self.tool == Tool::Place(product), |id| {
                self.tool == Tool::Move(id)
            });
            if res.hovered() || res.has_focus() {
                display = Some((product, id, finish));
            }
            box_fill(
                &p,
                rect,
                9,
                if selected {
                    FOAM
                } else if res.hovered() {
                    PAPER
                } else {
                    SHEET
                },
            );
            let pic = images.product(ui.ctx(), product, finish, self.appearance(h, product, id));
            // The icon texture is 168x124. Preserve that ratio for every grid width.
            let ph = (rect.height() - 22.).min((rect.width() - 5.) * 124. / 168.);
            let area = Rect::from_center_size(rect.center() - v(0., 9.), v(ph * 168. / 124., ph));
            p.image(pic, area, uv(), Color::WHITE);
            let foot = inset(rect, 0., rect.height() - 21., rect.width(), 21.);
            let price = if id.is_some() {
                "Owned".into()
            } else {
                money(spec.price)
            };
            let too_much = id.is_none() && self.affordable_funds < spec.price;
            mid(
                &p,
                foot,
                price,
                14.,
                if too_much {
                    Color::from_rgb(158, 40, 35)
                } else {
                    DEEP
                },
            );
            if self.favorites.contains(&product) {
                glyph(
                    &p,
                    Icon::Heart,
                    rect.left_top() + v(11., 11.),
                    14.,
                    Color::from_rgb(171, 49, 74),
                );
            }
            if selected || res.hovered() {
                p.rect_stroke(
                    rect,
                    9,
                    Stroke::new(2., if selected { GOLD } else { FOAM }),
                    StrokeKind::Inside,
                );
            }
            let tip = format!(
                "{}   ·   {}\n{}\n{} × {} m    ·    Quality {} / 5\n{}\n{}",
                spec.name,
                money(spec.price),
                product.blurb(),
                spec.size[0] as f32 * 0.5,
                spec.size[1] as f32 * 0.5,
                spec.quality,
                requirements(spec.form),
                action::uses(spec.form)
                    .iter()
                    .map(|a| a.name())
                    .collect::<Vec<_>>()
                    .join("  ·  ")
            );
            if res.help(tip).clicked() {
                self.picked = id;
                self.tool = id.map_or(Tool::Place(product), Tool::Move);
                self.turn = id.and_then(|key| h.item(key)).map_or(0, |item| item.turn);
            }
        }
        let held = self.picked.and_then(|id| h.item(id));
        let selection = held.map(|it| (it.product, Some(it.id), it.finish)).or({
            if let Tool::Place(k) = self.tool {
                Some((k, None, self.stock_finish(k)))
            } else {
                None
            }
        });
        let shown = display
            .or(selection)
            .or_else(|| list.get(self.page * per).copied());
        if let Some((k, id, finish)) = shown {
            let spec = k.spec();
            let image = inset(details, 0., 0., 98., 73.);
            box_fill(&p, image, 9, SHEET);
            p.image(
                images.product(ui.ctx(), k, finish, self.appearance(h, k, id)),
                image.shrink(2.),
                uv(),
                Color::WHITE,
            );
            let picked = id.and_then(|key| h.item(key)).filter(|_| id == self.picked);
            let x = 107.;
            let title = inset(details, x, 0., detail - x - 38., 30.);
            fit_text(&p, title, spec.name, 15., PAPER);
            let pin = inset(details, detail - 34., 0., 34., 32.);
            let index = self.favorites.iter().position(|v| *v == k);
            if icon(
                ui,
                pin,
                Icon::Heart,
                index.is_some(),
                if index.is_some() {
                    "Remove pin"
                } else {
                    "Pin this item for this session"
                },
            ) {
                if let Some(n) = index {
                    self.favorites.remove(n);
                } else {
                    self.favorites.push(k);
                }
            }
            if let Some(it) = picked {
                let half = (detail - x - 4.) * 0.5;
                if button(
                    ui,
                    inset(details, x, 39., half, 33.),
                    format!("Sell {}", money(it.sale())),
                    false,
                ) {
                    command = Some(C::Apply(Change::Sell(it.id)));
                    self.clear_cursor();
                }
                if it.at.is_some() {
                    if button(
                        ui,
                        inset(details, x + half + 4., 39., half, 33.),
                        "Store",
                        false,
                    ) {
                        command = Some(C::Apply(Change::Store(it.id)));
                        self.clear_cursor();
                    }
                } else {
                    mid(
                        &p,
                        inset(details, x + half + 4., 39., half, 33.),
                        "Unpack",
                        14.,
                        SOFT,
                    );
                }
            } else {
                let value = id
                    .and_then(|key| h.item(key))
                    .map_or_else(|| money(spec.price), |_| "Owned".into());
                fit_text(
                    &p,
                    inset(details, x, 31., detail - x, 21.),
                    format!("{value}    ·    Quality {} / 5", spec.quality),
                    14.,
                    if id.is_none() && spec.price > self.affordable_funds {
                        BAD
                    } else {
                        GOLD
                    },
                );
                fit_text(
                    &p,
                    inset(details, x, 52., detail - x, 22.),
                    format!(
                        "{} × {} m    ·    {}",
                        spec.size[0] as f32 * 0.5,
                        spec.size[1] as f32 * 0.5,
                        requirements(spec.form)
                    ),
                    13.,
                    SOFT,
                );
            }
            if self.expanded {
                wrap(
                    &p,
                    inset(details, 0., 80., detail, 48.),
                    k.blurb(),
                    14.,
                    PAPER,
                );
                let uses = action::uses(spec.form)
                    .iter()
                    .map(|a| a.name())
                    .take(5)
                    .collect::<Vec<_>>()
                    .join("   ·   ");
                wrap(&p, inset(details, 0., 131., detail, 42.), uses, 13.5, SOFT);
            }
        }
        let y = if self.expanded { 182. } else { 80. };
        let area = inset(details, 0., y + 7., detail, details.height() - y - 7.);
        let primary = match shown {
            Some((k, id, base)) if self.tool != Tool::Brush => {
                self.appearance(h, k, id).swatch(base)
            }
            _ => self.finish,
        };
        let dye = Self::finishes(ui, area, true, primary);
        if let Some((k, id, finish)) = shown {
            let design = inset(details, detail - 145., y - 1., 145., 29.);
            if labeled(ui, design, Icon::Paint, "Customize", false)
                .help("Choose colours and materials for each part")
                .clicked()
            {
                self.open_design(h, k, id, finish);
            }
        }
        if let Some(dye) = dye {
            if self.tool == Tool::Brush || shown.is_none() {
                self.finish = dye;
            } else if let Some((k, id, _)) = shown
                && dye != primary
            {
                let look = self.appearance(h, k, id).with_finish(dye);
                if let Some(id) = id {
                    command = Some(C::Apply(Change::Refinish(id, dye, look)));
                } else {
                    self.patterns.insert(k, (dye, look));
                }
            }
        }
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn find_furniture_by_use_name_or_room() {
        for &item in SHOP {
            let spec = item.spec();
            assert!(Group::ALL.iter().any(|g| g.fits(spec.form)));
            assert!(find_product(item, &spec.name.to_lowercase()));
            assert!(find_product(item, &spec.room.name().to_lowercase()));
        }
        for query in ["milo", "seating", "couch", "sofas", "lounge"] {
            assert!(find_product(Product::StudioSofa, query), "{query}");
        }
        assert!(!find_product(Product::StudioSofa, "beds"));
    }
}
