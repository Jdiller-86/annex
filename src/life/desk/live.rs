//! Resident strip and context-sensitive activities, anchored to the same
//! footprint as the mayor's view. All orders are validated again on arrival.
use super::*;
use Command as C;
pub(super) const STRIP: f32 = 93.;
const TASKS: [(Pane, &str, Icon, &str); 8] = [
    (
        Pane::Actions,
        "Activities",
        Icon::Spark,
        "Choose an activity, plan the day or change clothes   ·   P",
    ),
    (
        Pane::Outings,
        "Outings",
        Icon::Journey,
        "Find places connected to your street   ·   T",
    ),
    (
        Pane::Connections,
        "People",
        Icon::Heart,
        "Relationships, calls and invitations",
    ),
    (
        Pane::Goals,
        "Goals",
        Icon::Star,
        "Skills, ambitions and rewards   ·   G",
    ),
    (
        Pane::Work,
        "Work",
        Icon::Work,
        "Work, school, travel time and jobs",
    ),
    (
        Pane::Money,
        "Budget",
        Icon::Wallet,
        "Household bills and recent transactions",
    ),
    (
        Pane::Journal,
        "Journal",
        Icon::Book,
        "Household events and personal memories   ·   J",
    ),
    (
        Pane::Home,
        "Home",
        Icon::House,
        "Utilities, food, autonomy and ageing   ·   H",
    ),
];

impl Desk {
    pub(super) fn bar(&mut self, g: &mut Game, ui: &mut Ui, dock: Dock) {
        let p = ui.painter().clone();
        let full = dock.frame();
        g.tools.blocks.push(full);
        theme::bar(&p, full);
        g.badge(ui, dock);
        for (start, end, label) in [
            (dock.view(0), dock.view(1), "VIEW"),
            (dock.tool(0), dock.tool(7), "DAILY LIFE"),
            (dock.desk(0), dock.desk(3), "HOUSEHOLD"),
        ] {
            txt(&p, start.left() + 1., full.top() + 9., label, 10.5, SOFT);
            well(&p, start.union(end).expand(2.));
        }
        if mode(
            ui,
            dock.view(0),
            Icon::Pin,
            "Follow",
            FOAM,
            self.follow,
            "Follow the selected resident   ·   L",
        ) {
            self.send(C::Focus);
        }
        if mode(
            ui,
            dock.view(1),
            Icon::Reset,
            "Recenter",
            SOFT,
            false,
            "Fit this home in the view   ·   Home",
        ) {
            self.send(C::Reset);
        }
        for (i, (tab, title, symbol, hint)) in TASKS.iter().copied().enumerate() {
            let tint = [
                GOLD,
                FOAM,
                Color::from_rgb(244, 150, 147),
                GOLD,
                BLUE,
                GRASS,
                BLUE,
                FOAM,
            ][i];
            if mode(
                ui,
                dock.tool(i),
                symbol,
                title,
                tint,
                self.pane == tab,
                hint,
            ) {
                self.send(C::Switch(tab));
            }
        }
        for (i, (title, symbol, hint, c)) in [
            (
                "Buy",
                Icon::Shop,
                "Furnish rooms and store belongings   ·   F",
                C::Switch(Pane::Shop),
            ),
            (
                "Build",
                Icon::Build,
                "Create rooms, place doors and add floors   ·   B",
                C::Switch(Pane::Build),
            ),
            (
                "Edit people",
                Icon::Person,
                "Edit appearance, traits and relationships   ·   C",
                C::People,
            ),
            (
                "Homes",
                Icon::Family,
                "Visit another home or move your household",
                C::Directory,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if mode(
                ui,
                dock.desk(i),
                symbol,
                title,
                [GRASS, GOLD, FOAM, BLUE][i],
                false,
                hint,
            ) {
                self.send(c);
            }
        }
        for (i, (speed, symbol, hint)) in [
            (0, Icon::Pause, "Pause   ·   Space"),
            (1, Icon::Play, "Play   ·   1×   ·   1"),
            (3, Icon::Double, "Fast   ·   3×   ·   2"),
            (8, Icon::Triple, "Faster   ·   8×   ·   3"),
            (15, Icon::Skip, "Fast-forward   ·   15×   ·   4"),
        ]
        .into_iter()
        .enumerate()
        {
            let active = if g.speed == 0 {
                speed == 0
            } else if g.life.fast {
                speed == 15
            } else {
                speed == g.speed
            };
            let r = dock.speed(i);
            if icon(ui, r, symbol, active, hint) {
                self.send(if speed == 15 {
                    C::Fast
                } else {
                    C::Speed(speed)
                });
            }
        }
        let f = g.life.family().unwrap();
        let now = g.life.world.as_ref().unwrap().clock.now;
        let x = dock.speed(4).right() + 4.;
        let y = dock.speed(0).top();
        let date = rect(x, y, 196., 27.);
        well(&p, date);
        txt(
            &p,
            x + 9.,
            date.center().y,
            format!("{}   {}", &weekday(now)[..3], g.date()),
            13.4,
            SOFT,
        );
        tail(
            &p,
            date.right() - 8.,
            date.center().y,
            hm(now),
            15.5,
            if g.speed == 0 { GOLD } else { PAPER },
        );
        self.views(g, ui, rect(date.right() + 5., y, 280., 27.));
        let cash = rect(full.right() - 152., y, 146., 27.);
        well(&p, cash);
        glyph(
            &p,
            Icon::Wallet,
            cash.left_center() + v(19., 0.),
            17.,
            GRASS,
        );
        tail(
            &p,
            cash.right() - 9.,
            cash.center().y,
            money(f.cash),
            16.,
            if f.due > 0 { BAD } else { GRASS },
        );
        if hit(ui, cash)
            .on_hover_text("Household funds and bills")
            .clicked()
        {
            self.send(C::Switch(Pane::Money));
        }
        let address = rect(
            date.right() + 290.,
            y,
            cash.left() - date.right() - 294.,
            27.,
        );
        well(&p, address);
        let label = address_label(g, f);
        fit_text(
            &p,
            address.shrink2(v(9., 0.)),
            format!("{}   ·   {} m²", label, f.house.area()),
            14.,
            PAPER,
        );
        if hit(ui, address)
            .on_hover_text("Home and services")
            .clicked()
        {
            self.send(C::Switch(Pane::Home));
        }
    }

    pub(super) fn views(&mut self, g: &Game, ui: &Ui, r: Rect) {
        let h = g.life.plan().unwrap();
        let l = g.life.shown();
        let cell = |x, w| inset(r, x, 0., w, r.height());
        if icon(
            ui,
            cell(0., 29.),
            Icon::Down,
            false,
            "Down a floor   ·   Page Down",
        ) {
            self.send(C::Level(-1));
        }
        well(ui.painter(), cell(30., 74.));
        let storey = if h.frame.flat {
            format!("Level {}", h.frame.storey + 1)
        } else {
            format!("Floor {} / {}", l + 1, h.levels.len())
        };
        mid(ui.painter(), cell(30., 74.), storey, 13., PAPER);
        if icon(
            ui,
            cell(105., 29.),
            Icon::Up,
            false,
            "Up a floor   ·   Page Up",
        ) {
            self.send(C::Level(1));
        }
        if button(ui, cell(138., 80.), g.life.view.walls.label(), false) {
            self.send(C::Walls);
        }
        if icon(
            ui,
            cell(221., 29.),
            Icon::Lens,
            g.settings.perspective,
            "Natural perspective   ·   N",
        ) {
            self.send(C::Lens);
        }
        if icon(
            ui,
            cell(253., 27.),
            Icon::Roof,
            g.life.view.roof,
            "Show the exterior   ·   X",
        ) {
            self.send(C::Roof);
        }
    }

    pub(super) fn live(&mut self, g: &mut Game, ui: &mut Ui, d: Dock) {
        let p = ui.painter().clone();
        let r = rect(0., d.top() - STRIP, d.frame().width(), STRIP + 1.);
        g.tools.blocks.push(r);
        card(&p, r);
        let w = g.life.world.as_ref().unwrap();
        let now = w.clock.now;
        let f = w.live().unwrap();
        let people = f.members.len();
        let pitch = (((r.width() - 694.) / people as f32).floor()).clamp(49., 74.);
        let start = 8.;
        let length = pitch * people as f32;
        for (i, m) in f.members.iter().enumerate() {
            let cell = inset(r, start + i as f32 * pitch, 7., pitch - 2., 78.);
            let bio = &m.bio;
            let selected = m.id == f.selected;
            let over = hit(ui, cell);
            let img = self.images.portrait(ui.ctx(), m.id, bio, m.outfit());
            theme::plate(
                &p,
                cell,
                if selected {
                    FOAM
                } else if over.hovered() {
                    theme::HOVER
                } else {
                    PLATE
                },
                selected,
            );
            let width = (pitch - 8.).min(53.);
            let area = Rect::from_center_size(cell.center() - v(0., 8.), v(width, width));
            face(&p, area, img, selected);
            let name = inset(cell, 2., 58., cell.width() - 4., 15.);
            let name_color = if selected { DEEP } else { PAPER };
            if bio.first.chars().count() as f32 * 7. > name.width() {
                fit_text(&p, name, &bio.first, 12., name_color);
            } else {
                mid(&p, name, &bio.first, 12.5, name_color);
            }
            meter(
                &p,
                inset(cell, 4., 54., cell.width() - 8., 3.),
                m.mood(now) as f32 / 100.,
                mood(m.mood(now)),
            );
            if let Some(task) = m.task.as_ref().filter(|t| t.away()) {
                let mark = inset(area, 0., 0., 16., 16.);
                box_fill(&p, mark, 0, DEEP);
                glyph(
                    &p,
                    if task.place == Some(Place::School) {
                        Icon::Book
                    } else {
                        Icon::Journey
                    },
                    mark.center(),
                    13.,
                    GOLD,
                );
            }
            let res = over.on_hover_text(format!(
                "{}   ·   {}   ·   {}\n{}\nDouble-click to follow",
                bio.name(),
                bio.stage().name(),
                m.feeling(now),
                m.task.as_ref().map_or("At home", |t| t.name())
            ));
            if res.clicked() {
                self.send(C::Select(m.id, res.double_clicked()));
            }
        }
        let needs_w = (r.width() * 0.337).clamp(372., 545.);
        let needs = inset(r, r.width() - needs_w - 7., 7., needs_w, 78.);
        let main = inset(r, length + 13., 7., needs.left() - length - 18., 78.);
        let m = f.active();
        well(&p, main);
        let a = main.left() + 10.;
        let status = m.feeling(now);
        fit_text(
            &p,
            rect(a, main.top() + 3., main.width() - 154., 21.),
            m.bio.name(),
            16.,
            PAPER,
        );
        let button = inset(main, main.width() - 137., 2., 134., 23.);
        let over = hit(ui, button);
        let score = m.mood(now);
        let accent = mood(score);
        if over.hovered() || over.has_focus() || self.pane == Pane::Mood {
            box_fill(&p, button, 2, PLATE);
            rim(&p, button, 2, accent);
        }
        glyph(
            &p,
            Icon::Heart,
            button.left_center() + v(12., 0.),
            14.,
            accent,
        );
        fit_text(&p, inset(button, 23., 1., 81., 21.), status, 13.5, accent);
        tail(
            &p,
            button.right() - 6.,
            button.center().y,
            score,
            13.,
            accent,
        );
        let prompt = if let Some(i) = m.influences(now).max_by_key(|i| i.points.abs()) {
            format!(
                "{}    {:+}    {} min\n{}\nSee what's affecting mood    ·    M",
                i.expression.name(),
                i.points,
                i.remaining,
                i.memory.text
            )
        } else {
            format!(
                "{}    ·    {score} / 100\nSee what's affecting mood    ·    M",
                m.emotion(now).name()
            )
        };
        if over.on_hover_text(prompt).clicked() {
            self.send(C::Switch(Pane::Mood));
        }
        let stop = inset(main, main.width() - 33., 28., 25., 25.);
        let action_area = rect(a, main.top() + 23., main.width() - 47., 26.);
        let line = if let Some(t) = &m.task {
            let value = if t.walking() || t.away() {
                format!("{}   ·   {}", t.name(), t.status())
            } else if let Some(id) = t.order.with().and_then(|id| f.person(id)) {
                format!("{}   ·   {}", t.name(), id.bio.first)
            } else {
                t.name().into()
            };
            let queued = if m.queue.is_empty() {
                String::new()
            } else {
                format!("   +{}", m.queue.len())
            };
            fit_text(
                &p,
                action_area,
                format!("{value}   {} min{queued}", t.remaining()),
                13.5,
                FOAM,
            );
            meter(
                &p,
                rect(a, main.top() + 48., main.width() - 50., 4.),
                t.progress(),
                FOAM,
            );
            if icon(ui, stop, Icon::Close, false, "Cancel this action") {
                self.send(C::Stop(None));
            }
            if let Some(next) = m.queue.front() {
                format!("Next   ·   {}", next.name())
            } else {
                t.reason.clone()
            }
        } else {
            let doing = if let Some(other) = f.companion(m.id) {
                format!("With {}", other.bio.first)
            } else if let Some(task) = m.queue.front() {
                format!("Up next   ·   {}", task.name())
            } else if g.speed == 0 {
                "Paused   ·   Press Space to play".into()
            } else {
                format!("At home   ·   {}", m.autonomy.name())
            };
            fit_text(&p, action_area, doing, 14., FOAM);
            if let Some(plan) = f.plans.first() {
                format!(
                    "{} {}   ·   {}",
                    weekday(plan.start),
                    hm(plan.start),
                    plan.title()
                )
            } else if let Some(mem) = m
                .memories
                .front()
                .filter(|x| now.saturating_sub(x.when) < 150)
            {
                mem.text.clone()
            } else {
                "Click a person or object to choose an activity".into()
            }
        };
        fit_text(
            &p,
            rect(a, main.top() + 54., main.width() - 20., 20.),
            line,
            13.,
            SOFT,
        );
        if hit(ui, inset(main, 0., 26., main.width() - 36., 50.))
            .on_hover_text("Activities and queue   ·   P")
            .clicked()
        {
            self.send(C::Switch(Pane::Actions));
        }
        well(&p, needs);
        for (i, &n) in Need::ALL.iter().enumerate() {
            let col = i / 4;
            let cell = inset(
                needs,
                7. + (needs.width() * 0.5) * col as f32,
                3. + (i % 4) as f32 * 18.,
                needs.width() * 0.5 - 15.,
                18.,
            );
            let val = m.need(n);
            txt(&p, cell.left(), cell.center().y, n.name(), 12.8, SOFT);
            meter(
                &p,
                inset(cell, 58., 6., cell.width() - 88., 6.),
                val * 0.01,
                mood(val as i32),
            );
            tail(
                &p,
                cell.right(),
                cell.center().y,
                format!("{val:0.0}"),
                12.,
                PAPER,
            );
            let (o, msg) = aid(f, n, now);
            let res = hit(ui, cell).on_hover_text(msg);
            if res.hovered() {
                rim(&p, cell, 0, FOAM);
            }
            if res.clicked() {
                if let Some(order) = o {
                    self.issue(order);
                } else {
                    self.send(C::Switch(Pane::Actions));
                }
            }
        }
        let auto = inset(
            needs,
            needs.width() * 0.5 + 6.,
            56.,
            needs.width() * 0.5 - 14.,
            18.,
        );
        let resp = hit(ui, auto);
        mid(
            &p,
            auto,
            format!("Autonomy   ·   {}", m.autonomy.name()),
            12.6,
            if resp.hovered() { PAPER } else { BLUE },
        );
        if resp.on_hover_text(policy(m.autonomy)).clicked() {
            self.send(C::Policy);
        }
        if self.pane != Pane::None {
            let height = (r.top() + 1.).min(595.);
            let width = (r.width() * 0.321).clamp(350., 420.);
            let tray = rect(0., r.top() + 1. - height, width, height);
            g.tools.blocks.push(tray);
            self.tray(g, ui, tray);
        }
    }
    pub(super) fn issue(&mut self, o: Order) {
        if matches!(
            o.act,
            Act::Marry | Act::Split | Act::Adopt | Act::Propose | Act::Join | Act::Birthday
        ) {
            self.prompt = Some(Confirm::Order(o));
        } else {
            self.send(C::Do(o));
        }
    }
}

pub(super) fn address_label(g: &Game, f: &Household) -> String {
    f.address
        .find(&g.city)
        .map_or_else(|| f.address.title(), |i| f.address.label(&g.city.lots[i]))
}
pub(super) fn policy(p: Policy) -> &'static str {
    match p {
        Policy::Full => "Choose activities independently and follow your plans",
        Policy::Help => "Take care of needs and attend work or school. You choose the rest.",
        Policy::Manual => "Wait for your directions, including work and basic needs",
    }
}
fn aid(f: &Household, n: Need, now: u64) -> (Option<Order>, String) {
    use Act::*;
    let acts: &[Act] = match n {
        Need::Food => &[Eat, Meal, Snack, Takeaway, Deliver],
        Need::Clean => &[Shower, Bath, Wash],
        Need::Bladder => &[Toilet],
        Need::Rest => &[Sleep, Nap, Rest],
        Need::Company => &[Call, Visit],
        Need::Fun => &[Game, Watch, Toy, Music, Read, WalkPark],
        Need::Health => &[Hospital, Stretch, WalkPark, Nap],
    };
    let i = f.selected_index();
    let choice = acts.iter().find_map(|&a| {
        if matches!(a, Call | Visit | Hospital | WalkPark | Deliver | Takeaway) {
            let o = Order::new(a);
            f.available(i, o, now).ok().map(|_| o)
        } else {
            f.preferred(i, a, now)
        }
    });
    let s = if let Some(o) = choice {
        super::pointer::explain(f, o)
    } else {
        "Open activities to plan a solution".into()
    };
    (choice, s)
}

impl Desk {
    fn tray(&mut self, g: &Game, ui: &Ui, r: Rect) {
        let w = g.life.world.as_ref().unwrap();
        let now = w.clock.now;
        let f = w.live().unwrap();
        let m = f.active();
        let p = ui.painter();
        card(p, r);
        let name = TASKS.iter().find(|(t, ..)| *t == self.pane).map_or(
            if self.pane == Pane::Mood {
                "Mood"
            } else {
                "At home"
            },
            |t| t.1,
        );
        heading(p, r, name);
        if icon(
            ui,
            inset(r, r.width() - 35., 7., 25., 24.),
            Icon::Close,
            false,
            "Close   ·   Esc",
        ) {
            self.switch(Pane::None);
            return;
        }
        let area = inset(r, 10., 40., r.width() - 20., r.height() - 50.);
        let person = self.target.and_then(|t| {
            if let Target::Person(id) = t {
                f.person(id)
            } else {
                None
            }
        });
        let item = self.target.and_then(|t| {
            if let Target::Item(id) = t {
                f.house.item(id)
            } else {
                None
            }
        });
        match self.pane {
            Pane::Actions if item.is_some() => {
                let obj = *item.unwrap();
                let target = Target::Item(obj.id);
                self.picture(ui, f, target, inset(area, 0., 0., 74., 74.), None);
                fit_text(
                    p,
                    inset(area, 84., 2., area.width() - 84., 22.),
                    obj.product.spec().name,
                    16.,
                    PAPER,
                );
                txt(
                    p,
                    area.left() + 84.,
                    area.top() + 35.,
                    format!("Condition {}%     Dirt {}%", obj.condition, obj.dirt),
                    13.,
                    SOFT,
                );
                let owner = if let Some(q) = obj.owner.and_then(|id| f.person(id)) {
                    format!("Preferred by {}", q.bio.first)
                } else if let Some(name) = f.in_use(obj.id) {
                    format!("In use by {name}")
                } else {
                    "Shared item".into()
                };
                fit_text(
                    p,
                    inset(area, 84., 47., area.width() - 84., 22.),
                    owner,
                    13.,
                    if obj.condition == 0 { BAD } else { FOAM },
                );
                let mut list = self.pop_orders(f, now, target);
                list.retain(|o| o.act.allowed_for(m));
                let half = (area.width() - 3.) * 0.5;
                if button(
                    ui,
                    inset(area, 0., 83., half, 29.),
                    if obj.owner == Some(m.id) {
                        "Share with everyone"
                    } else {
                        "Make preferred"
                    },
                    false,
                ) {
                    self.send(C::Claim(obj.id));
                }
                if button(
                    ui,
                    inset(area, half + 3., 83., half, 29.),
                    "Open Buy mode",
                    false,
                ) {
                    self.send(C::Switch(Pane::Shop));
                }
                self.orders(ui, f, now, below(area, 121.), &list);
            }
            Pane::Actions => {
                let panel = self.tabs(ui, area, &["My day", "At home", "Wardrobe"]);
                match self.tab {
                    0 => self.queue_list(ui, f, now, panel),
                    1 => {
                        let mut activities = vec![];
                        for &a in Act::ALL {
                            if a.allowed_for(m)
                                && let Some(o) = f.preferred(f.selected_index(), a, now)
                            {
                                activities.push(o);
                            }
                        }
                        for act in [
                            Act::Think,
                            Act::Deliver,
                            Act::Takeaway,
                            Act::Call,
                            Act::Birthday,
                            Act::Party,
                            Act::Adopt,
                        ] {
                            if act.allowed_for(m) && !activities.iter().any(|o| o.act == act) {
                                activities.push(Order::new(act));
                            }
                        }
                        self.orders(ui, f, now, panel, &activities);
                    }
                    _ => {
                        let locked = m.outfit_lock;
                        txt(
                            p,
                            panel.left() + 2.,
                            panel.top() + 13.,
                            format!("{}’s outfits", m.bio.first),
                            16.,
                            PAPER,
                        );
                        let fit = (panel.height() - 101.) / 5.;
                        for (k, &a) in Attire::ALL.iter().enumerate() {
                            let cell =
                                inset(panel, 0., 33. + fit * k as f32, panel.width(), fit - 4.);
                            let res = plate(ui, cell, m.outfit() == a);
                            let dim = cell.height() - 6.;
                            let pic =
                                self.images
                                    .portrait(ui.ctx(), (1_u64 << 61) + k as u64, &m.bio, a);
                            face(p, inset(cell, 4., 3., dim, dim), pic, false);
                            txt(
                                p,
                                cell.left() + dim + 17.,
                                cell.center().y,
                                a.name(),
                                15.,
                                if m.outfit() == a { DEEP } else { PAPER },
                            );
                            if res.clicked() {
                                self.send(C::Look(a));
                            }
                        }
                        let b = rect(panel.left(), panel.bottom() - 64., panel.width(), 30.);
                        if button(ui, b, "Change clothes for each activity", !locked) {
                            self.send(C::Wardrobe);
                        }
                        if button(ui, b.translate(v(0., 34.)), "Edit outfits", false) {
                            self.send(C::People);
                        }
                    }
                }
            }
            Pane::Outings => {
                let trips = self.tabs(ui, area, &["Places", "Route", "Plans"]);
                if self.tab == 0 {
                    let list: Vec<_> = action::OUTINGS.iter().map(|&a| Order::new(a)).collect();
                    self.orders(ui, f, now, trips, &list);
                } else if self.tab == 1 {
                    self.routes(ui, trips, g);
                } else {
                    self.plans(ui, f, trips);
                }
            }
            Pane::Connections if person.is_some() && person.unwrap().id != m.id => {
                let other = person.unwrap();
                let q = other.id;
                let bond = m.bond(q);
                let c = inset(area, 0., 0., 64., 64.);
                self.picture(ui, f, Target::Person(q), c, None);
                if icon(
                    ui,
                    inset(area, area.width() - 30., 0., 30., 28.),
                    Icon::Left,
                    false,
                    "All contacts",
                ) {
                    self.target = None;
                    self.page = 0;
                }
                let w = area.width() - 79.;
                fit_text(
                    p,
                    inset(area, 73., 0., w - 32., 20.),
                    other.bio.name(),
                    16.,
                    PAPER,
                );
                if let Some(b) = bond {
                    fit_text(
                        p,
                        inset(area, 73., 21., w, 20.),
                        format!("{}   ·   {}", b.relation.name(), other.feeling(now)),
                        13.,
                        SOFT,
                    );
                    fit_text(
                        p,
                        inset(area, 73., 42., w, 20.),
                        format!(
                            "Closeness {}    Trust {}    Love {}",
                            b.warmth, b.trust, b.romance
                        ),
                        13.,
                        FOAM,
                    );
                }
                let memory = m
                    .memories
                    .iter()
                    .find(|v| v.who == Some(q) && matches!(v.cause, Cause::Talk(_)))
                    .filter(|v| now.saturating_sub(v.when) < 6 * 60)
                    .or_else(|| m.shared(q))
                    .map(|e| e.text.clone())
                    .unwrap_or_else(|| {
                        format!(
                            "{}   ·   {}",
                            other.bio.traits[0].name(),
                            other.bio.dream.name()
                        )
                    });
                fit_text(
                    p,
                    inset(area, 1., 69., area.width() - 2., 23.),
                    memory,
                    13.,
                    GOLD,
                );
                let show_topics = m.bio.age >= 6 && other.bio.age >= 6;
                let orders_area = if show_topics {
                    let b = below(area, 99.);
                    let dx = (b.width() + 3.) / 4.;
                    for (k, s) in ["Actions", "Chat", "Personal", "Support"]
                        .into_iter()
                        .enumerate()
                    {
                        if button(
                            ui,
                            inset(b, k as f32 * dx, 0., dx - 3., 29.),
                            s,
                            self.talk == k,
                        ) {
                            self.talk = k;
                            self.page = 0;
                        }
                    }
                    below(b, 38.)
                } else {
                    below(area, 99.)
                };
                if show_topics && self.talk > 0 {
                    let by_phone = !f.at_home(q, now);
                    let list = family::Topic::ALL
                        .iter()
                        .skip((self.talk - 1) * 6)
                        .take(6)
                        .map(|&topic| Order::conversation(q, topic, by_phone))
                        .collect::<Vec<_>>();
                    self.orders(ui, f, now, orders_area, &list);
                    return;
                }
                let mut orders = if f.at_home(q, now) {
                    self.pop_orders(f, now, Target::Person(q))
                } else {
                    vec![]
                };
                if f.index(q).is_none() && !f.at_home(q, now) {
                    orders.push(Order::person(Act::Invite, q));
                }
                if !f.at_home(q, now) {
                    orders.push(Order::person(Act::Call, q));
                    orders.push(Order::person(Act::Favor, q));
                }
                orders.retain(|o| {
                    o.act.allowed_for(m)
                        && (!matches!(
                            o.act,
                            Act::Flirt | Act::Date | Act::Propose | Act::Split | Act::Marry
                        ) || other.bio.stage().adult()
                            && bond.is_some_and(|b| !b.relation.family()))
                        && (!matches!(o.act, Act::Goodbye | Act::Join) || f.index(q).is_none())
                });
                self.orders(ui, f, now, orders_area, &orders);
            }
            Pane::Connections => {
                let panel = self.tabs(ui, area, &["Household", "Neighbours", "Other homes"]);
                if self.tab == 2 {
                    self.other_homes(g, ui, panel);
                    return;
                }
                let list: Vec<_> = if self.tab == 0 {
                    f.members.iter().filter(|p| p.id != m.id).collect()
                } else {
                    f.guests
                        .iter()
                        .chain(&f.contacts)
                        .map(|v| &v.person)
                        .collect()
                };
                let per = (panel.height() - 32.) as usize / 67;
                let start = self.pagination(ui, panel, list.len(), per);
                if list.is_empty() {
                    wrap(
                        p,
                        panel,
                        "You live on your own. Try inviting a neighbour over.",
                        15.,
                        SOFT,
                    );
                }
                for (i, &q) in list.iter().skip(start).take(per).enumerate() {
                    let r = inset(panel, 0., 67. * i as f32, panel.width(), 63.);
                    let link = plate(ui, r, false);
                    self.picture(
                        ui,
                        f,
                        Target::Person(q.id),
                        inset(r, 4., 4., 55., 55.),
                        None,
                    );
                    let at = if f.at_home(q.id, now) {
                        "Here"
                    } else if self.tab == 0 {
                        "Away"
                    } else {
                        "Call"
                    };
                    let relation = m.bond(q.id);
                    let right = r.width() - 110.;
                    fit_text(p, inset(r, 68., 3., right, 22.), q.bio.name(), 14.5, PAPER);
                    tail(p, r.right() - 11., r.top() + 14., at, 12.5, FOAM);
                    if let Some(b) = relation {
                        let debt = if b.favors < 0 {
                            "   ·   Owe a favour"
                        } else if b.favors > 0 {
                            "   ·   Owed a favour"
                        } else {
                            ""
                        };
                        fit_text(
                            p,
                            inset(r, 68., 24., r.width() - 74., 20.),
                            format!("{}   ·   Trust {}{debt}", b.relation.name(), b.trust),
                            12.5,
                            SOFT,
                        );
                        meter(
                            p,
                            inset(r, 68., 49., r.width() - 81., 6.),
                            (b.warmth + 100) as f32 / 200.,
                            if b.warmth >= 0 { GRASS } else { BAD },
                        );
                    }
                    if link.clicked() {
                        self.target = Some(Target::Person(q.id));
                        self.talk = 0;
                        self.page = 0;
                    }
                }
            }
            _ => self.diary(g, ui, area),
        }
    }

    pub(super) fn tabs(&mut self, ui: &Ui, r: Rect, names: &[&str]) -> Rect {
        let width = (r.width() + 3.) / names.len() as f32;
        for (i, title) in names.iter().enumerate() {
            if button(
                ui,
                inset(r, i as f32 * width, 0., width - 3., 29.),
                title,
                self.tab == i,
            ) {
                self.tab = i;
                self.page = 0;
                self.target = None;
            }
        }
        below(r, 38.)
    }
    pub(super) fn pagination(&mut self, ui: &Ui, r: Rect, count: usize, per: usize) -> usize {
        let bar = rect(r.center().x - 92., r.bottom() - 27., 184., 27.);
        wheel(ui, r, &mut self.page, count, per);
        pages(ui, bar, &mut self.page, count, per);
        per * self.page
    }
    fn orders(&mut self, ui: &Ui, f: &Household, now: u64, r: Rect, list: &[Order]) {
        let per = (((r.height() - 33.) / 51.).floor() as usize).max(1);
        let start = self.pagination(ui, r, list.len(), per);
        let p = ui.painter();
        let m = f.active();
        if list.is_empty() {
            wrap(p, r, "Nothing available right now.", 14.5, SOFT);
        }
        for (i, &o) in list.iter().skip(start).take(per).enumerate() {
            let row = inset(r, 0., 51. * i as f32, r.width(), 48.);
            let a = o.act;
            let why = f.available(f.selected_index(), o, now);
            let over = hit(ui, row);
            if why.is_ok() {
                theme::plate(
                    p,
                    row,
                    if over.hovered() { theme::HOVER } else { PLATE },
                    over.is_pointer_button_down_on(),
                );
            } else {
                theme::blank(p, row);
            }
            glyph(
                p,
                pointer::symbol(a),
                row.left_center() + v(22., 0.),
                22.,
                if why.is_ok() { FOAM } else { MUTE },
            );
            let left = row.left() + 42.;
            fit_text(
                p,
                rect(left, row.top() + 2., row.width() - 134., 22.),
                o.name(),
                14.,
                if why.is_ok() { PAPER } else { SOFT },
            );
            let cost = a.price(m);
            tail(
                p,
                row.right() - 9.,
                row.top() + 14.,
                if cost == 0 {
                    format!("{} min", o.duration(m))
                } else {
                    format!("{}   {} m", money(cost), o.duration(m))
                },
                12.4,
                if cost > 0 { GOLD } else { SOFT },
            );
            let sub = if let Err(reason) = why {
                reason.into()
            } else if let Some(topic) = o.topic
                && let Some(q) = o.with().and_then(|id| f.person(id))
            {
                let cue = topic.answer(m, q, now).clue;
                if a == Act::Call {
                    format!("Phone   ·   {cue}")
                } else {
                    cue.into()
                }
            } else if let Ok((Some(place), travel)) = f.opening(m, a) {
                let mode = if f.district.at(place).is_some_and(|d| d.by_bus) {
                    "by transit"
                } else {
                    "by road"
                };
                format!("{}   ·   {travel} min {mode}", place.name())
            } else if let Some(item) = o.on().and_then(|id| f.house.item(id)) {
                item.product.spec().name.into()
            } else if let Some(t) = a.talent(m) {
                format!("{}   ·   Level {}", t.name(), m.level(t))
            } else if a.ingredients() > 0 {
                format!("Uses {} ingredients", a.ingredients())
            } else {
                "At home".into()
            };
            fit_text(
                p,
                rect(left, row.top() + 24., row.width() - 49., 20.),
                &sub,
                12.5,
                if why.is_ok() { SOFT } else { BAD },
            );
            let help = why.map_or_else(|msg| msg.to_owned(), |_| pointer::explain(f, o));
            if over.on_hover_text(help).clicked() && why.is_ok() {
                self.issue(o);
            }
        }
    }
}
pub(super) fn below(r: Rect, gap: f32) -> Rect {
    Rect::from_min_max(r.min + v(0., gap), r.max)
}

impl Desk {
    fn plans(&mut self, ui: &Ui, f: &Household, r: Rect) {
        let p = ui.painter();
        if f.plans.is_empty() {
            wrap(
                p,
                r,
                "No upcoming plans. A neighbour, teacher or colleague may have a decision for your family every other afternoon.",
                15.,
                SOFT,
            );
            return;
        }
        for (i, plan) in f.plans.iter().enumerate() {
            let b = inset(r, 0., i as f32 * 72., r.width(), 68.);
            well(p, b);
            txt(p, b.left() + 9., b.top() + 13., plan.title(), 15., FOAM);
            txt(
                p,
                b.left() + 9.,
                b.top() + 34.,
                format!(
                    "{}   {}   ·   {}",
                    weekday(plan.start),
                    hm(plan.start),
                    plan.place.map_or("At home", Place::name)
                ),
                13.,
                PAPER,
            );
            let with = plan
                .participants()
                .filter_map(|id| f.person(id).map(|q| q.bio.first.as_str()))
                .collect::<Vec<_>>()
                .join(" & ");
            fit_text(p, inset(b, 9., 45., b.width() - 18., 19.), with, 13., SOFT);
            if icon(
                ui,
                inset(b, b.width() - 34., 5., 29., 29.),
                Icon::Close,
                false,
                "Cancel this plan",
            ) {
                self.send(C::CancelPlan(i));
            }
        }
    }
    fn queue_list(&mut self, ui: &Ui, f: &Household, now: u64, r: Rect) {
        let m = f.active();
        let p = ui.painter();
        let box1 = inset(r, 0., 0., r.width(), 102.);
        well(p, box1);
        if let Some(t) = &m.task {
            fit_text(
                p,
                inset(box1, 9., 2., r.width() - 52., 25.),
                t.name(),
                16.,
                PAPER,
            );
            let status = format!("{}   ·   {} min left", t.status(), t.remaining());
            fit_text(
                p,
                inset(box1, 9., 25., r.width() - 52., 19.),
                status,
                13.,
                FOAM,
            );
            meter(
                p,
                inset(box1, 10., 50., r.width() - 21., 6.),
                t.progress(),
                FOAM,
            );
            wrap(
                p,
                inset(box1, 9., 63., r.width() - 20., 36.),
                &t.reason,
                13.,
                SOFT,
            );
            if icon(
                ui,
                inset(box1, r.width() - 37., 6., 31., 29.),
                Icon::Close,
                false,
                "Cancel this action",
            ) {
                self.send(C::Stop(None));
            }
        } else {
            txt(
                p,
                box1.left() + 10.,
                box1.top() + 18.,
                m.bio.name(),
                16.,
                PAPER,
            );
            wrap(
                p,
                inset(box1, 10., 37., r.width() - 20., 60.),
                policy(m.autonomy),
                14.,
                SOFT,
            );
        }
        let mut list = below(r, 112.);
        let len = m.queue.len();
        if len == 0 {
            txt(
                p,
                list.left() + 2.,
                list.top() + 9.,
                "Plan the day",
                15.,
                GOLD,
            );
            wrap(
                p,
                inset(list, 2., 26., r.width() - 4., 72.),
                "Click an object or another person in your home. Pick a picture in the queue to cancel it.",
                14.,
                SOFT,
            );
            list = below(list, 92.);
            if labeled(
                ui,
                inset(list, 0., 0., r.width(), 32.),
                Icon::House,
                "Activities at home",
                false,
            )
            .clicked()
            {
                self.tab = 1;
            }
            if labeled(
                ui,
                inset(list, 0., 37., r.width(), 32.),
                Icon::Journey,
                "Go out in the city",
                false,
            )
            .clicked()
            {
                self.send(C::Switch(Pane::Outings));
            }
            if labeled(
                ui,
                inset(list, 0., 74., r.width(), 32.),
                Icon::People,
                "Visit with friends",
                false,
            )
            .clicked()
            {
                self.send(C::Switch(Pane::Connections));
            }
            if let Some(plan) = f.plans.first() {
                let next = below(list, 122.);
                txt(p, next.left(), next.top() + 9., "Coming up", 13., GOLD);
                fit_text(
                    p,
                    inset(next, 0., 19., next.width(), 23.),
                    format!(
                        "{}   {}   ·   {}",
                        weekday(plan.start),
                        hm(plan.start),
                        plan.title()
                    ),
                    14.,
                    PAPER,
                );
            }
        } else {
            let per = ((list.height() - 31.) / 52.).floor().max(1.) as usize;
            let start = self.pagination(ui, list, len, per);
            for (j, &o) in m.queue.iter().skip(start).take(per).enumerate() {
                let bar = inset(list, 0., 52. * j as f32, list.width(), 48.);
                well(p, bar);
                self.picture(ui, f, o.target, inset(bar, 3., 3., 42., 42.), Some(o.act));
                fit_text(
                    p,
                    inset(bar, 53., 0., bar.width() - 96., 26.),
                    o.name(),
                    14.,
                    PAPER,
                );
                let s = f.available(f.selected_index(), o, now);
                let note = s.map_or_else(|e| e.to_string(), |_| format!("{} min", o.act.time(m)));
                fit_text(
                    p,
                    inset(bar, 53., 23., bar.width() - 96., 21.),
                    note,
                    12.5,
                    if s.is_ok() { SOFT } else { GOLD },
                );
                if icon(
                    ui,
                    inset(bar, r.width() - 36., 9., 30., 30.),
                    Icon::Close,
                    false,
                    "Remove from the queue",
                ) {
                    self.send(C::Stop(Some(start + j)));
                }
            }
        }
    }
}

impl Desk {
    fn other_homes(&mut self, g: &Game, ui: &Ui, r: Rect) {
        use visits::Connect::*;
        let w = g.life.world.as_ref().unwrap();
        let f = w.live().unwrap();
        let me = f.active();
        let mut list = vec![];
        for other in w.families.iter().filter(|o| o.id != f.id) {
            for person in &other.members {
                list.push((other, person));
            }
        }
        let p = ui.painter();
        if list.is_empty() {
            wrap(
                p,
                inset(r, 3., 4., r.width() - 6., 90.),
                "Choose another household to make friends across town. You can invite someone over, call or visit them at home.",
                14.,
                SOFT,
            );
            if labeled(
                ui,
                inset(r, 0., 100., r.width(), 35.),
                Icon::Family,
                "Find a household",
                false,
            )
            .clicked()
            {
                self.send(C::Directory);
            }
            return;
        }
        // Guests and established connections first, then the nearest homes.
        list.sort_by_key(|(o, q)| {
            (
                !f.visiting(q.id, w.clock.now),
                me.bond(q.id).is_none(),
                f.address.at.distance_squared(o.address.at) as i64,
            )
        });
        let per = (((r.height() - 34.) / 118.).floor() as usize).max(1);
        let start = self.pagination(ui, r, list.len(), per);
        for (n, &(other, q)) in list.iter().skip(start).take(per).enumerate() {
            let row = inset(r, 0., n as f32 * 118., r.width(), 114.);
            well(p, row);
            let b = inset(row, 4., 4., 66., 66.);
            let img = self.images.portrait(ui.ctx(), q.id, &q.bio, q.outfit());
            face(p, b, img, false);
            let w1 = row.width() - 86.;
            fit_text(
                p,
                inset(row, 77., 4., w1 - 72., 22.),
                q.bio.name(),
                15.,
                PAPER,
            );
            fit_text(
                p,
                inset(row, 77., 26., w1, 20.),
                address_label(g, other),
                13.5,
                SOFT,
            );
            let status = if f.visiting(q.id, w.clock.now) {
                "Here".to_owned()
            } else if let Some(b) = me.bond(q.id) {
                format!("{}  ·  Trust {}", b.relation.name(), b.trust)
            } else if let Some(t) = &q.task {
                t.name().into()
            } else {
                format!("{}   ·   {}", q.bio.stage().name(), q.bio.traits[0].name())
            };
            fit_text(p, inset(row, 77., 48., w1, 20.), status, 13., FOAM);
            if button(
                ui,
                inset(row, row.width() - 74., 5., 68., 22.),
                "Switch",
                false,
            ) {
                self.send(C::Existing(other.id));
            }
            let actions = inset(row, 5., 77., row.width() - 10., 31.);
            let wide = (actions.width() + 4.) / 4.;
            let invite = inset(actions, wide * 3., 0., wide - 4., actions.height());
            match g.offer(other.id, q.id, false) {
                Ok(_) => {
                    if button(ui, invite, "Move in", false) {
                        self.prompt = Some(Confirm::MoveIn(other.id, q.id, false));
                    }
                }
                Err(reason) => disabled(ui, invite, "Move in", reason),
            }
            let actions = inset(actions, 0., 0., wide * 3. - 4., actions.height());
            if f.visiting(q.id, w.clock.now) {
                if button(
                    ui,
                    actions,
                    format!("Spend time with {}", q.bio.first),
                    false,
                ) {
                    self.target = Some(Target::Person(q.id));
                    self.page = 0;
                }
            } else if me
                .task
                .as_ref()
                .and_then(|t| t.meeting)
                .is_some_and(|v| v.contact == q.id)
            {
                if button(
                    ui,
                    actions,
                    format!("Go to {}", other.address.title()),
                    false,
                ) {
                    self.send(C::Existing(other.id));
                }
            } else {
                let width = (actions.width() + 4.) / 3.;
                for (i, (mode, title)) in
                    [(Call, "Phone"), (Invite, "Invite over"), (Visit, "Visit")]
                        .into_iter()
                        .enumerate()
                {
                    let rect = inset(actions, i as f32 * width, 0., width - 4., actions.height());
                    if let Err(reason) = w.can_connect(other.id, q.id, mode) {
                        disabled(ui, rect, title, reason);
                    } else if button(ui, rect, title, false) {
                        self.send(C::Connect(other.id, q.id, mode));
                    }
                }
            }
        }
    }
}
