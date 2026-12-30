//! Every click resolves against this floor's rendered solids before the
//! floor plane. This matters for tables, wall units and stacked apartments.
use super::*;
use Command as C;
use glam::Vec3Swizzles;

#[derive(Clone, Copy)]
pub(super) struct Pop {
    at: Pos2,
    what: Target,
    page: usize,
}

impl Game {
    fn home_ray(&self, size: [u32; 2]) -> (Vec3, Vec3) {
        let view = self.view(size);
        (
            view.eye,
            view.ray(self.cursor / vec2(size[0] as f32, size[1] as f32)),
        )
    }
    pub(crate) fn house_ground(&self, size: [u32; 2]) -> Option<Vec2> {
        let h = self.life.plan()?;
        let (origin, dir) = self.home_ray(size);
        if dir.y >= -0.0001 {
            return None;
        }
        let k = (h.frame.height(self.life.shown()) - origin.y) / dir.y;
        (k > 0. && k < 800.).then_some((origin + dir * k).xz())
    }
    pub(super) fn household_pick(&self) -> Option<Target> {
        if self.life.view.roof {
            return None;
        }
        let (eye, dir) = self.home_ray(self.window);
        self.life.view.pick(eye, dir).or_else(|| {
            let pos = self.house_ground(self.window)?;
            let spot = self.life.plan()?.spot_at(pos, self.life.shown())?;
            Some(Target::Spot(spot))
        })
    }
    pub(crate) fn household_pointer(&mut self, pressed: bool, size: [u32; 2]) -> bool {
        if !self.life.playing() {
            return self.life.desk.directory.is_some();
        }
        if self.clean
            || !self.world_pointer(size)
            || self.life.desk.studio.is_some()
            || self.life.desk.directory.is_some()
            || self.life.desk.prompt.is_some()
            || self.life.world.as_ref().and_then(World::asking).is_some()
        {
            if !pressed {
                self.life.desk.press = None;
                self.life.desk.project.cancel_drag();
            }
            return true;
        }
        self.with_control(|d, g| {
            if g.life.build.is_some() {
                if d.pane == Pane::Build && d.project.outside() {
                    return;
                }
                if pressed && g.life.view.roof {
                    d.roof(g, false);
                    return;
                }
                if let Err(msg) = d.project.pointer(g, pressed, size) {
                    d.tip(g, msg, true);
                }
            } else if pressed {
                let second = d.last.is_some_and(|(id, sec)| {
                    g.seconds - sec < 0.44 && g.household_pick() == Some(Target::Person(id))
                });
                d.press = (d.pop.take().is_none() || second).then_some(g.cursor);
            } else if let Some(start) = d.press.take()
                && start.distance(g.cursor) < g.tools.pixels * 7.
            {
                let Some(what) = g.household_pick() else {
                    d.switch(Pane::None);
                    return;
                };
                if let Target::Person(id) = what {
                    if d.last
                        .is_some_and(|(key, sec)| key == id && g.seconds - sec < 0.44)
                        && g.life.family().unwrap().index(id).is_some()
                    {
                        d.send(C::Select(id, true));
                        d.last = None;
                        return;
                    }
                    d.last = Some((id, g.seconds));
                }
                let at = pt(g.cursor.x / g.tools.pixels, g.cursor.y / g.tools.pixels);
                d.switch(Pane::None);
                d.pop = Some(Pop { at, what, page: 0 });
            }
        });
        true
    }
}

pub(super) fn symbol(a: Act) -> Icon {
    use Act::*;
    match a {
        Walk => Icon::Move,
        Sleep | Nap | Rest => Icon::Bed,
        Wash | Clean | Dishes | Laundry => Icon::Water,
        Bath | Shower => Icon::Shower,
        Toilet => Icon::Toilet,
        Drink => Icon::Drink,
        Eat | Meal | Serve | Snack | Bake | Share | Dine | Takeaway => Icon::Meal,
        Fix | Upgrade | Craft => Icon::Build,
        Toggle => Icon::Power,
        Paint | Photo | Show | Admire => Icon::Art,
        Makeup | Wardrobe => Icon::Person,
        Read | Learn | Homework | Class | Research | School | Teach | Observe | Write => Icon::Book,
        Game | Toy => Icon::Gamepad,
        Joke | Party | Birthday => Icon::Spark,
        Duet | Practice | Music | Dance | Concert => Icon::Music,
        Watch => Icon::Television,
        Harvest | Plant | Tend | Fish | WalkPark | Volunteer => Icon::Tree,
        Shift | Contract | Favor | Leave | Code => Icon::Work,
        Argue | Split => Icon::Warning,
        Chat => Icon::Chat,
        Call => Icon::Phone,
        Invite | Visit | Join | Adopt | Goodbye => Icon::People,
        Hospital | Care | Hug | Marry | Date | Flirt | Propose | Sorry => Icon::Heart,
        Deliver | Shop | Groceries | Gift => Icon::Bag,
        Stretch | Workout | Match => Icon::Fitness,
        Bus => Icon::Journey,
        Think => Icon::Star,
    }
}
/// In the schedule the verb is primary. A tiny thumbnail of a desk or
/// a dining chair can't tell a player whether they chose to eat or study.
fn activity_mark(p: &Painter, r: Rect, act: Act) {
    let what = symbol(act);
    let color = match what {
        Icon::Meal | Icon::Drink | Icon::Bag => GOLD,
        Icon::Water | Icon::Shower | Icon::Toilet | Icon::Bed => BLUE,
        Icon::Heart | Icon::People | Icon::Chat | Icon::Phone => Color::from_rgb(255, 182, 177),
        Icon::Art | Icon::Book | Icon::Spark | Icon::Music | Icon::Gamepad | Icon::Television => {
            Color::from_rgb(212, 187, 255)
        }
        Icon::Tree | Icon::Fitness | Icon::Journey => GRASS,
        Icon::Warning => BAD,
        _ => FOAM,
    };
    let size = r.width().min(r.height());
    box_fill(p, r, (size * 0.22) as u8, DEEP.lerp_to_gamma(color, 0.145));
    glyph(p, what, r.center(), size * 0.565, color);
}

pub(super) fn explain(f: &Household, o: Order) -> String {
    let m = f.active();
    let a = o.act;
    let mut lines = vec![o.label(&f.house).to_owned()];
    let mins = o.duration(m);
    let price = a.price(m);
    let mut cost = format!("{mins} min");
    if price > 0 {
        cost.push_str(&format!("   ·   {}", money(price)));
    }
    if a.ingredients() > 0 {
        cost.push_str(&format!("   ·   {} ingredients", a.ingredients()));
    }
    if a.needs_meal() > 0 {
        cost.push_str(&format!("   ·   {} portions", a.needs_meal()));
    }
    lines.push(cost);
    if let Some(it) = o.on().and_then(|id| f.house.item(id)) {
        lines.push(it.product.spec().name.to_string());
        if let Some(painting) = it.original {
            let artist = f
                .person(painting.maker)
                .map_or_else(|| "A former resident".into(), |q| q.bio.name());
            let made = match it.form() {
                catalogue::Form::Planter => "Built",
                catalogue::Form::Rug => "Sewn",
                _ => "Painted",
            };
            lines.push(format!("{made} by {artist} · Worth {}", money(it.sale())));
        }
        if let Some(product) = o.project(&f.house) {
            lines.push(format!("Makes a {}", product.spec().name.to_lowercase()));
            lines.push(
                if !o.keep {
                    "Sell it as soon as it’s finished"
                } else if product == catalogue::Product::Market {
                    "Place from Buy › Stored, then plant seeds to grow food"
                } else {
                    "Place in a room later from Buy › Stored"
                }
                .into(),
            );
        }
        if o.act == Act::Paint {
            lines.push(
                if o.keep {
                    "Hang it later from Buy › Stored"
                } else {
                    "Earn money as soon as the painting is finished"
                }
                .into(),
            );
        }
    }
    if let Some(q) = o.with().and_then(|id| f.person(id)) {
        lines.push(q.bio.name());
    }
    if let Ok((Some(place), travel)) = f.opening(m, a) {
        lines.push(format!("{}   ·   {travel} min each way", place.name()));
    }
    if let Some(skill) = a.talent(m) {
        lines.push(format!("Builds {} skill", skill.name().to_lowercase()));
    }
    if m.bio.dream.counts(a) {
        lines.push(m.bio.dream.name().into());
    }
    lines.join("\n")
}

impl Desk {
    pub(super) fn picture(
        &mut self,
        ui: &Ui,
        f: &Household,
        target: Target,
        r: Rect,
        action: Option<Act>,
    ) {
        let p = ui.painter();
        if let Target::Person(id) = target
            && let Some(who) = f.person(id)
        {
            let img = self.images.portrait(ui.ctx(), id, &who.bio, who.outfit());
            face(p, r, img, false);
        } else if let Some(act) = action {
            activity_mark(p, r, act);
        } else if let Target::Item(id) = target
            && let Some(i) = f.house.item(id)
        {
            let pic = self.images.product(ui.ctx(), i.product, i.finish, i.look);
            box_fill(p, r, 8, SHEET);
            p.image(pic, r.shrink(1.), uv(), Color::WHITE);
        } else {
            glyph(p, Icon::Pin, r.center(), r.height() * 0.64, FOAM);
        }
    }
    pub(super) fn pop_orders(&self, f: &Household, now: u64, what: Target) -> Vec<Order> {
        let mut orders = Vec::new();
        match what {
            Target::Spot(s) => orders.push(Order::walk(s)),
            Target::Item(id) => {
                if let Some(item) = f.house.item(id) {
                    if item.condition == 0 {
                        orders.push(Order::item(Act::Fix, id));
                    }
                    orders.extend(
                        action::uses(item.form())
                            .iter()
                            .map(|&a| Order::item(a, id)),
                    );
                    if let Some(&order) = orders
                        .iter()
                        .find(|o| matches!(o.act, Act::Paint | Act::Craft))
                    {
                        orders.push(order.for_home());
                    }
                    if item.dirt > 0 {
                        orders.push(Order::item(Act::Clean, id));
                    }
                    if item.condition > 0 && item.condition <= 75 {
                        orders.push(Order::item(Act::Fix, id));
                    }
                    if item.form().powered() && !action::uses(item.form()).contains(&Act::Toggle) {
                        orders.push(Order::item(Act::Toggle, id));
                    }
                    if (item.form().powered() || item.form().plumbed()) && !item.improved {
                        orders.push(Order::item(Act::Upgrade, id));
                    }
                }
            }
            Target::Person(id) if f.selected == id => {
                for a in [
                    Act::Meal,
                    Act::Shower,
                    Act::Nap,
                    Act::Read,
                    Act::Game,
                    Act::Workout,
                ] {
                    if let Some(o) = f.preferred(f.selected_index(), a, now) {
                        orders.push(o);
                    }
                }
                orders.push(Order::new(Act::WalkPark));
            }
            // Clicking another person opens the shared social menu.
            Target::Person(_) | Target::None => {}
        }
        orders
    }

    pub(super) fn popup(&mut self, g: &mut Game, ui: &Ui, dock: Dock) {
        let Some(mut pop) = self.pop else {
            return;
        };
        if let Target::Person(id) = pop.what
            && g.life.family().is_some_and(|f| f.selected != id)
        {
            self.social_menu(g, ui, pop.at, id);
            return;
        }
        let w = g.life.world.as_ref().unwrap();
        let f = w.live().unwrap();
        let now = w.clock.now;
        let target = pop.what;
        let orders = self.pop_orders(f, now, target);
        let count = orders.len();
        let pages = count.div_ceil(6).max(1);
        pop.page = pop.page.min(pages - 1);
        let base = pt(
            pop.at.x.clamp(
                222.,
                controls::Layout::new(ui.max_rect()).camera.left() - 221.,
            ),
            pop.at.y.clamp(
                controls::HEADER + 132.,
                dock.frame().bottom() - controls::HEIGHT - 134.,
            ),
        );
        let p = ui.painter();
        let r = Rect::from_center_size(base, v(82., 84.));
        let bg = rect(r.left() - 4., r.top() - 4., r.width() + 8., r.height() + 8.);
        g.tools.blocks.push(bg);
        card(p, bg);
        let pic = Rect::from_center_size(base - v(0., 10.), v(53., 53.));
        self.picture(ui, f, target, pic, None);
        let cancel = matches!(target, Target::Spot(_));
        let caption = if cancel { "Cancel" } else { "Details" };
        let c = hit(ui, r);
        mid(
            p,
            inset(r, 0., 60., r.width(), 21.),
            caption,
            12.5,
            if c.hovered() { GOLD } else { PAPER },
        );
        if c.help(if cancel { "Cancel" } else { "Open details" })
            .clicked()
        {
            self.pop = None;
            if !cancel {
                self.switch(Pane::Actions);
                self.target = Some(target);
            }
            return;
        }
        let at = |x, y| Rect::from_center_size(base + v(x, y), v(158., 37.));
        let spots = [
            at(-88., -73.),
            at(88., -73.),
            at(-132., 0.),
            at(132., 0.),
            at(-88., 73.),
            at(88., 73.),
        ];
        let visible = &orders[pop.page * 6..count.min((pop.page + 1) * 6)];
        for (i, &o) in visible.iter().enumerate() {
            let b = if visible.len() == 1 {
                at(0., -73.)
            } else {
                spots[i]
            };
            g.tools.blocks.push(b);
            let reason = f.available(f.selected_index(), o, now);
            if let Err(why) = reason {
                disabled(ui, b, o.label(&f.house), why);
            } else {
                let res = plate(ui, b, false);
                glyph(p, symbol(o.act), b.left_center() + v(16., 0.), 17., FOAM);
                fit_text(
                    p,
                    inset(b, 30., 0., b.width() - 32., b.height()),
                    o.label(&f.house),
                    13.2,
                    PAPER,
                );
                if res.help(explain(f, o)).clicked() {
                    self.issue(o);
                    self.pop = None;
                    return;
                }
            }
        }
        if pages > 1 {
            let next = at(0., 109.).shrink2(v(9., 5.));
            g.tools.blocks.push(next);
            if button(
                ui,
                next,
                format!("More    {} / {}   ›", pop.page + 1, pages),
                false,
            ) {
                pop.page = (pop.page + 1) % pages;
            }
        }
        self.pop = Some(pop);
    }
}

impl Desk {
    pub(super) fn ground_cues(&mut self, g: &mut Game, ui: &Ui) {
        let Some(w) = &g.life.world else { return };
        let Some(f) = w.live() else { return };
        let m = f.active();
        let now = w.clock.now;
        if g.life.build.is_some() {
            return;
        }
        let p = ui.painter();
        let layout = controls::Layout::new(ui.max_rect());
        let left = if self.pane != Pane::None {
            layout.tray.right() + 9.
        } else {
            controls::EDGE
        };
        let top = controls::HEADER
            + if g.seconds < g.tools.message_until && !g.tools.message.is_empty() {
                66.
            } else {
                0.
            };
        let n = usize::from(m.task.is_some()) + m.queue.len();
        if n > 0 && self.pop.is_none() {
            // Show the plan in words when there's space for it. With nine
            // orders, the notebook and the diagnostics visible at once the
            // compact strip must still fit between the two panels.
            let usable = layout.camera.left()
                - left
                - 15.
                - if g.hud && top < controls::HEADER + 60. {
                    290.
                } else {
                    0.
                };
            let slot = usable / n as f32;
            let wide = slot >= 176. && !(self.follow && g.goal.distance < 6.1);
            let step = if wide { slot.min(197.) } else { slot.min(54.) };
            let edge = (step - 4.).min(50.);
            let bar = rect(left, top, 6. + n as f32 * step, edge + 10.);
            g.tools.blocks.push(bar);
            card(p, bar);
            let orders = m
                .task
                .iter()
                .map(|t| (None, t.order))
                .chain(m.queue.iter().enumerate().map(|(k, o)| (Some(k), *o)));
            for (i, (k, o)) in orders.enumerate() {
                let r = inset(bar, 5. + i as f32 * step, 5., step - 4., edge);
                let res = hit(ui, r);
                let pic = inset(r, 0., 0., edge, edge);
                if wide {
                    let accent = if k.is_none() { FOAM } else { SOFT };
                    box_fill(p, r, 6, if res.hovered() { HOVER } else { DEEP });
                    let lead = match k {
                        None => "Now".into(),
                        Some(0) => "Next".into(),
                        Some(i) => format!("Then  ·  {}", i + 1),
                    };
                    let duration =
                        k.map_or_else(|| m.task.as_ref().unwrap().remaining(), |_| o.duration(m));
                    txt(
                        p,
                        pic.right() + 7.,
                        r.top() + 13.,
                        format!("{lead}   ·   {duration} min"),
                        12.5,
                        accent,
                    );
                    glyph(
                        p,
                        Icon::Close,
                        r.right_top() + v(-11., 12.),
                        12.,
                        if res.hovered() { BAD } else { SOFT },
                    );
                    fit_text(
                        p,
                        inset(r, edge + 7., 21., r.width() - edge - 10., 23.),
                        o.label(&f.house),
                        13.5,
                        PAPER,
                    );
                }
                self.picture(ui, f, o.target, pic, Some(o.act));
                if k.is_none() {
                    rim(p, pic, (edge * 0.22) as u8, FOAM);
                    meter(
                        p,
                        inset(pic, 4., edge - 4., edge - 8., 3.),
                        m.task.as_ref().unwrap().progress(),
                        FOAM,
                    );
                }
                if res.hovered() {
                    box_fill(p, pic, (edge * 0.22) as u8, Color::from_black_alpha(166));
                    glyph(p, Icon::Close, pic.center(), (0.55 * edge).min(26.), BAD);
                } else if matches!(o.target, Target::Person(_)) && !wide {
                    let mark = inset(r, 0., 0., 16., 16.);
                    box_fill(p, mark, 5, DEEP);
                    glyph(p, symbol(o.act), mark.center(), 13., GOLD);
                }
                focus(p, r, &res);
                let tip = if k.is_none() {
                    let t = m.task.as_ref().unwrap();
                    format!(
                        "{} · {} min left\n{}\nClick to cancel",
                        t.label(&f.house),
                        t.remaining(),
                        t.reason
                    )
                } else {
                    format!("{}\nClick to remove from queue", explain(f, o))
                };
                if res.help(tip).clicked() {
                    self.send(C::Stop(k));
                }
            }
        }
        let cursor =
            g.world_pointer(g.window) && !g.tools.blocks_world(g.cursor) && self.pop.is_none();
        let over = if cursor { g.household_pick() } else { None };
        g.life.view.hover = over;
        if over.is_some_and(|t| matches!(t, Target::Person(_) | Target::Item(_))) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if g.life.view.roof {
            return;
        }
        let view = g.view(g.window);
        let bounds = ui.max_rect();
        let mut painted: Vec<Rect> = Vec::new();
        // Balloons use the head of the animated model, including Seated
        // and Lying poses. They are deliberately sparse in a crowded room.
        // Reserve the active person's place before adding other cues.
        let handles = &g.life.view.handles;
        let active = handles.iter().filter(|a| a.0 == f.selected);
        for &(id, world) in active.chain(handles.iter().filter(|a| a.0 != f.selected)) {
            let Some(person) = f.person(id) else {
                continue;
            };
            let clip = view.vp * world.extend(1.);
            if clip.w <= 0. {
                continue;
            }
            let uv = clip.truncate() / clip.w;
            let pos = bounds.center() + v(uv.x, -uv.y) * bounds.size() * 0.5;
            if pos.x < left
                || pos.y < controls::HEADER + 26.
                || pos.y > bounds.height() - controls::HEIGHT - 5.
                || pos.x > bounds.right() - 7.
                || g.tools.blocks.iter().any(|b| b.expand(8.).contains(pos))
            {
                continue;
            }
            let selected = f.selected == id;
            let inspect = over == Some(Target::Person(id));
            let companion = f.companion(id);
            let task = person
                .task
                .as_ref()
                .or_else(|| companion.and_then(|p| p.task.as_ref()));
            let talking = task.is_some_and(|t| t.order.together().is_some() && t.started);
            let memory = person
                .memories
                .front()
                .filter(|m| m.who.is_some() && now.saturating_sub(m.when) < 7);
            let crisis = Need::ALL.iter().copied().find(|&n| person.need(n) < 19.);
            let face = person.mood(now);
            let tint = mood(face);
            // A narrow gold chevron is easy to lose among furniture.
            // At room scale carry the selection colour and first name
            // from the portrait strip onto the person. Keep conversation
            // and urgent needs visible instead during those moments.
            if selected
                && !inspect
                && self.pop.is_none()
                && view.range() > 7.5
                && !talking
                && memory.is_none()
                && crisis.is_none()
            {
                let label = &person.bio.first;
                let size = p
                    .layout_no_wrap(label.clone(), FontId::proportional(13.5), DEEP)
                    .size()
                    .x;
                let icon_space = if task.is_some() { 20. } else { 0. };
                let width = (size + 20. + icon_space).clamp(46., 143.);
                let r = Rect::from_center_size(pos - v(0., 19.), v(width, 23.));
                let other_head = handles.iter().any(|&(other, at)| {
                    if other == id {
                        return false;
                    }
                    let q = view.vp * at.extend(1.);
                    q.w > 0.
                        && r.expand(12.).contains(
                            bounds.center()
                                + v(q.x, -q.y) * bounds.size() * (0.5 / q.w)
                                + v(0., 13.),
                        )
                });
                if !other_head
                    && r.left() >= left
                    && r.top() > top
                    && r.right() < bounds.right() - 3.
                    && !layout.camera.intersects(r)
                    && !g.tools.blocks.iter().any(|b| b.expand(2.).intersects(r))
                {
                    painted.push(r);
                    box_fill(p, r.expand(1.6).translate(v(0., 0.6)), 8, DEEP);
                    p.add(egui::Shape::convex_polygon(
                        vec![pos - v(8., 9.), pos + v(8., -9.), pos],
                        FOAM,
                        Stroke::new(1.6, DEEP),
                    ));
                    box_fill(p, r, 7, FOAM);
                    if let Some(t) = task {
                        glyph(
                            p,
                            symbol(t.order.act),
                            r.left_center() + v(15., 0.),
                            15.,
                            DEEP,
                        );
                    }
                    fit_text(
                        p,
                        inset(r, 9. + icon_space, 0., width - 18. - icon_space, 23.),
                        label,
                        13.5,
                        DEEP,
                    );
                    continue;
                }
            }
            if selected || inspect {
                let y = pos.y - 1.;
                for (dy, c) in [(1.7, DEEP), (0., if inspect { PAPER } else { GOLD })] {
                    p.add(egui::Shape::line(
                        vec![
                            pt(pos.x - 6., y - 5. + dy),
                            pt(pos.x, y + dy),
                            pt(pos.x + 6., y - 5. + dy),
                        ],
                        Stroke::new(2.8, c),
                    ));
                }
            }
            if self.pop.is_some() {
                continue;
            }
            if inspect {
                let name = if let Some(t) = task {
                    format!(
                        "{}   ·   {}   ·   {}",
                        person.bio.first,
                        person.feeling(now),
                        t.label(&f.house)
                    )
                } else {
                    format!("{}   ·   {}", person.bio.name(), person.feeling(now))
                };
                let size = p
                    .layout_no_wrap(name.clone(), FontId::proportional(14.), PAPER)
                    .size()
                    .x
                    + 24.;
                let max_x = layout.camera.left() - 6.;
                let width = size.min(max_x - left);
                let x = (pos.x - width * 0.5).max(left).min(max_x - width);
                let r = rect(x, (pos.y - 44.).max(controls::HEADER + 3.), width, 29.);
                if g.tools.blocks.iter().any(|b| b.intersects(r)) {
                    continue;
                }
                box_fill(p, r, 7, DEEP);
                fit_text(p, r.shrink2(v(11., 0.)), name, 14., tint);
                painted.push(r);
                continue;
            }
            let phase = (now / 6 + id * 3) % 7;
            if !talking
                && memory.is_none()
                && crisis.is_none()
                && (phase > 1 || task.is_none() || !selected && phase > 0)
            {
                continue;
            }
            if talking && phase >= 4 && memory.is_none() {
                continue;
            }
            if !talking && task.is_some_and(|t| t.order.act == Act::Sleep) {
                continue;
            }
            let (cue, color) = if let Some(m) = memory {
                (
                    if m.feeling < 0 {
                        Icon::Minus
                    } else {
                        Icon::Plus
                    },
                    if m.feeling < 0 {
                        Color::from_rgb(181, 52, 51)
                    } else {
                        Color::from_rgb(34, 130, 68)
                    },
                )
            } else if let Some(n) = crisis {
                (
                    match n {
                        Need::Food => Icon::Meal,
                        Need::Bladder | Need::Clean => Icon::Water,
                        Need::Health => Icon::Heart,
                        Need::Rest => Icon::Bed,
                        Need::Company => Icon::Family,
                        Need::Fun => Icon::Spark,
                    },
                    Color::from_rgb(171, 60, 40),
                )
            } else if let Some(t) = task {
                let mut ico = symbol(t.order.act);
                if talking && t.order.act == Act::Chat {
                    ico = match person.bio.dream {
                        Dream::Artist => Icon::Art,
                        Dream::Chef => Icon::Meal,
                        Dream::Family => Icon::House,
                        Dream::Community => Icon::Family,
                        Dream::Builder => Icon::Build,
                        Dream::Gardener => Icon::Tree,
                        Dream::Athlete => Icon::Fitness,
                        Dream::Scholar => Icon::Book,
                        Dream::Musician => Icon::Spark,
                        Dream::Career => Icon::Work,
                    };
                }
                (ico, Color::from_rgb(35, 56, 77))
            } else {
                continue;
            };
            let off = if id % 2 == 0 { 1. } else { -1. };
            let center = pos + v(off * 14., -39.);
            let r = Rect::from_center_size(center, v(41., 31.));
            if r.left() < left + 5.
                || r.top() < controls::HEADER
                || r.right() > bounds.right() - 3.
                || painted
                    .iter()
                    .chain(&g.tools.blocks)
                    .any(|b| b.intersects(r))
                || layout.camera.intersects(r)
                || (self.pane != Pane::None && layout.tray.intersects(r))
            {
                continue;
            }
            painted.push(r);
            if talking || memory.is_some() {
                let tri = vec![
                    pos + v(off * 2., -10.),
                    center - v(off * 11., -10.),
                    center - v(-off * 3., -11.),
                ];
                p.add(egui::Shape::convex_polygon(
                    tri,
                    PAPER,
                    Stroke::new(1.25, DEEP),
                ));
            } else {
                for i in 0..2 {
                    let c = pos + v(off * (3. + i as f32 * 4.), -12. - i as f32 * 7.);
                    p.circle(c, 2. + i as f32, PAPER, Stroke::new(1., DEEP));
                }
            }
            // The soft corners here belong to the drawn speech balloon,
            // independent of the hard edged control surfaces.
            p.rect_filled(r.translate(v(1.3, 2.1)), 11, Color::from_black_alpha(110));
            p.rect_filled(r, 11, PAPER);
            p.rect_stroke(r, 11, Stroke::new(1.4, DEEP), StrokeKind::Outside);
            glyph(p, cue, center, 20., color);
        }
    }
}
