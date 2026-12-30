//! Live play is about one person. Their portrait, current action and
//! family stay together. Time is above the scene and the same seven needs
//! are direct actions regardless of which page of the notebook is open.
use super::*;
use Command as C;

pub(super) const HEIGHT: f32 = 155.;
pub(super) const HEADER: f32 = 64.;
pub(super) const EDGE: f32 = 12.;
const VIEW: f32 = 86.;

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub status: Rect,
    pub timeline: Rect,
    pub modes: Rect,
    pub family: Rect,
    pub daily: Rect,
    pub tray: Rect,
    pub camera: Rect,
}
impl Layout {
    pub fn new(screen: Rect) -> Self {
        let width = screen.width();
        let y = screen.bottom() - HEIGHT;
        let fitted = (width - 2. * EDGE).min(1610.);
        let x = (width - fitted) * 0.5;
        let left = (fitted * 0.384).clamp(414., 566.).round();
        let h = HEIGHT - EDGE;
        let top = 10.;
        let status_w = (width * 0.336).clamp(367., 464.);
        let modes_w = (width * 0.333).clamp(370., 436.);
        let time_w = (width - 2. * status_w.max(modes_w) - 44.).min(392.);
        let tray_w = (width * 0.34).clamp(386., 446.);
        let tray_h = (y - HEADER - 8.).min(634.);
        Self {
            status: rect(EDGE, top, status_w, 46.),
            timeline: rect((width - time_w) * 0.5, top, time_w, 46.),
            modes: rect(width - EDGE - modes_w, top, modes_w, 46.),
            family: rect(x, y, left, h),
            daily: rect(x + left + 10., y, fitted - left - 10., h),
            tray: rect(EDGE, y - 8. - tray_h, tray_w, tray_h),
            camera: rect(width - EDGE - VIEW, HEADER, VIEW, 400.),
        }
    }
}
fn tint(p: &Painter, r: Rect, active: bool, res: &Response) {
    if active {
        box_fill(p, r, 9, FOAM);
    } else if res.hovered() || res.has_focus() || res.is_pointer_button_down_on() {
        box_fill(
            p,
            r,
            9,
            if res.is_pointer_button_down_on() {
                DEEP
            } else {
                HOVER
            },
        );
    }
    focus(p, r, res);
}
fn tab(ui: &Ui, r: Rect, ic: Icon, label: &str, tip: &str, active: bool, accent: Color) -> bool {
    let res = hit(ui, r);
    let p = ui.painter();
    tint(p, r, active, &res);
    let c = if active { DEEP } else { PAPER };
    let text = p.layout_no_wrap(label.to_owned(), FontId::proportional(14.5), c);
    let start = r.center().x - (text.size().x + 26.) * 0.5;
    glyph(
        p,
        ic,
        pt(start + 10., r.center().y),
        19.,
        if active { DEEP } else { accent },
    );
    p.galley(pt(start + 26., r.center().y - text.size().y * 0.5), text, c);
    res.help(tip).clicked()
}
pub(super) fn coin(p: &Painter, r: Rect, img: TextureId, bg: Color, accent: Color) {
    let c = r.center();
    let radius = r.width() * 0.5;
    p.circle_filled(c, radius, bg);
    // The transparent portrait uses its own silhouette. Only the lower
    // edge of the shoulders is trimmed to the rim.
    let mut picture = egui::Mesh::with_texture(img);
    let vertex = |d: egui::Vec2| egui::epaint::Vertex {
        pos: c + d * (radius - 1.),
        uv: pt(0.5 + d.x * 0.49, 0.5 + d.y * 0.49),
        color: Color::WHITE,
    };
    picture.vertices.push(vertex(v(0., 0.)));
    const N: u32 = 40;
    for i in 0..N {
        let angle = i as f32 * std::f32::consts::TAU / N as f32;
        picture.vertices.push(vertex(egui::Vec2::angled(angle)));
        picture.add_triangle(0, i + 1, (i + 1) % N + 1);
    }
    p.add(egui::Shape::mesh(picture));
    p.circle_stroke(c, radius - 1., Stroke::new(2., accent));
}
impl Desk {
    pub(super) fn controls(&mut self, g: &mut Game, ui: &mut Ui) {
        let a = Layout::new(ui.max_rect());
        let p = ui.painter();
        for r in [a.status, a.timeline, a.modes, a.family, a.daily, a.camera] {
            g.tools.blocks.push(r);
            card(p, r);
        }
        self.home_controls(g, ui, a.status);
        self.clock_controls(g, ui, a.timeline);
        self.mode_controls(ui, a.modes);
        self.camera_controls(g, ui, a.camera);
        self.resident_controls(g, ui, a.family);
        self.notebook(g, ui, a.daily);
        if self.pane != Pane::None {
            g.tools.blocks.push(a.tray);
            self.tray(g, ui, a.tray);
        }
    }
    fn home_controls(&mut self, g: &mut Game, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let r = r.shrink(5.);
        let menu = inset(r, 0., 0., 78., r.height());
        let res = hit(ui, menu);
        tint(p, menu, false, &res);
        let logo = menu.left_center() + v(5., -11.);
        for (x, y, u, w) in crate::brand::STROKES {
            p.line_segment(
                [logo + v(x, y) * 0.87, logo + v(u, w) * 0.87],
                Stroke::new(2.8, GOLD),
            );
        }
        txt(p, menu.left() + 32., menu.center().y, "Menu", 14.5, PAPER);
        if res
            .help("Pause, save or return to the city   ·   Esc")
            .clicked()
        {
            g.open_menu();
        }
        let f = g.life.family().unwrap();
        let cash_w = (r.width() * 0.325).clamp(114., 148.);
        let home = inset(r, 81., 0., r.width() - cash_w - 84., r.height());
        let res = hit(ui, home);
        let selected = self.pane == Pane::Home;
        tint(p, home, selected, &res);
        glyph(
            p,
            Icon::House,
            home.left_center() + v(16., 0.),
            19.,
            if selected { DEEP } else { FOAM },
        );
        txt(
            p,
            home.left() + 32.,
            home.top() + 8.,
            "Home",
            12.5,
            if selected { DEEP } else { SOFT },
        );
        fit_text(
            p,
            inset(home, 32., 16., home.width() - 36., 19.),
            f.address.title(),
            14.,
            if selected { DEEP } else { PAPER },
        );
        if res
            .help(format!(
                "Home  ·  {}  ·  {} m²\nFood, services and rooms   ·   H",
                live::address_label(g, f),
                f.house.area()
            ))
            .clicked()
        {
            self.send(C::Switch(Pane::Home));
        }
        let cash = inset(r, r.width() - cash_w, 0., cash_w, r.height());
        let selected = self.pane == Pane::Money;
        let res = hit(ui, cash);
        tint(p, cash, selected, &res);
        let col = if selected {
            DEEP
        } else if f.due > 0 {
            BAD
        } else {
            GRASS
        };
        glyph(p, Icon::Wallet, cash.left_center() + v(17., 0.), 19., col);
        txt(
            p,
            cash.left() + 33.,
            cash.top() + 8.,
            "Budget",
            12.5,
            if selected { DEEP } else { SOFT },
        );
        fit_text(
            p,
            inset(cash, 33., 15., cash.width() - 34., 20.),
            money(f.cash),
            16.,
            col,
        );
        if res
            .help(format!(
                "Budget   ·   {} available\n{} in unpaid bills",
                money(f.cash),
                money(f.due)
            ))
            .clicked()
        {
            self.send(C::Switch(Pane::Money));
        }
    }
    fn mode_controls(&mut self, ui: &Ui, r: Rect) {
        let r = r.shrink(5.);
        let extra = (r.width() - 360.) * 0.25;
        let mut left = 0.;
        for (w, ic, name, tip, c) in [
            (
                85.,
                Icon::Family,
                "Homes",
                "Switch households or move to another home",
                C::Directory,
            ),
            (
                119.,
                Icon::Person,
                "Edit people",
                "Edit appearance, personality and family   ·   C",
                C::People,
            ),
            (
                75.,
                Icon::Shop,
                "Buy",
                "Furnish rooms and use storage   ·   F",
                C::Switch(Pane::Shop),
            ),
            (
                81.,
                Icon::Build,
                "Build",
                "Build rooms and floors   ·   B",
                C::Switch(Pane::Build),
            ),
        ] {
            let cell = inset(r, left, 0., w + extra, r.height());
            if tab(
                ui,
                cell,
                ic,
                name,
                tip,
                false,
                if left < 130. { FOAM } else { GOLD },
            ) {
                self.send(c);
            }
            left += w + extra;
        }
    }
    fn clock_controls(&mut self, g: &Game, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let w = g.life.world.as_ref().unwrap();
        let now = w.clock.now;
        let speed = if g.speed == 0 {
            0
        } else if g.life.fast {
            15
        } else {
            g.speed
        };
        let accent = if speed == 0 { GOLD } else { FOAM };
        let date_w = (r.width() - 183.).min(171.);
        txt(p, r.left() + 12., r.top() + 14., hm(now), 18., PAPER);
        let word = if speed == 0 {
            "Paused".into()
        } else {
            format!("{speed}×")
        };
        tail(p, r.left() + date_w - 6., r.top() + 14., word, 14., accent);
        fit_text(
            p,
            inset(r, 12., 23., date_w - 14., 20.),
            format!("{}  {}", &weekday(now)[..3], g.date()),
            13.,
            SOFT,
        );
        let step = (r.width() - date_w - 5.) / 5.;
        for (i, (s, ic, tip)) in [
            (0, Icon::Pause, "Pause   ·   Space"),
            (1, Icon::Play, "Play   ·   1"),
            (3, Icon::Double, "3× speed   ·   2"),
            (8, Icon::Triple, "8× speed   ·   3"),
            (15, Icon::Skip, "15× speed   ·   4"),
        ]
        .into_iter()
        .enumerate()
        {
            let cell = inset(r, date_w + step * i as f32, 5., step - 1., 36.);
            let res = hit(ui, cell);
            let active = s == speed;
            if active {
                box_fill(p, cell, 10, accent);
                focus(p, cell, &res);
            } else {
                tint(p, cell, false, &res);
            }
            glyph(p, ic, cell.center(), 19., if active { DEEP } else { PAPER });
            if res.help(tip).clicked() {
                self.send(if s == 15 { C::Fast } else { C::Speed(s) });
            }
        }
    }

    fn camera_controls(&mut self, g: &Game, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let floor = g.life.shown();
        let h = g.life.plan().unwrap();
        let max = h.levels.len() as u8;
        let scale = if h.frame.flat {
            format!("Level {}", h.frame.storey + 1)
        } else {
            format!("Floor {} / {max}", floor + 1)
        };
        mid(p, inset(r, 2., 4., r.width() - 4., 24.), scale, 13.5, GOLD);
        for (x, up, ic, usable, tip) in [
            (
                6.,
                false,
                Icon::Down,
                floor > 0,
                "Down a floor   ·   Page Down",
            ),
            (
                45.,
                true,
                Icon::Up,
                floor + 1 < max,
                "Up a floor   ·   Page Up",
            ),
        ] {
            let b = inset(r, x, 30., 35., 34.);
            if usable {
                if icon(ui, b, ic, false, tip) {
                    self.send(C::Level(if up { 1 } else { -1 }));
                }
            } else {
                well(p, b);
                glyph(p, ic, b.center(), 18., LINE);
                let why = if max == 1 {
                    "This home has one floor"
                } else if up {
                    "Top floor"
                } else {
                    "Ground floor"
                };
                ui.interact(b, ui.scope_id().with(("floor", up)), Sense::hover())
                    .help(why);
            }
        }
        // Keep the names visible even when using a controller or the first
        // time a player tries a cutaway. No hover is needed to find close-up.
        let roof = g.life.view.roof;
        let close = self.follow && g.goal.distance < 4.2;
        let away = g
            .life
            .family()
            .is_some_and(|f| f.active().task.as_ref().is_some_and(|t| t.away()));
        for (y, ic, name, active, tip, cmd) in [
            (
                76.,
                Icon::Floors,
                g.life.view.walls.label(),
                false,
                "Cycle walls   ·   V",
                C::Walls,
            ),
            (
                128.,
                Icon::Roof,
                "Exterior",
                roof,
                if roof {
                    "Look inside   ·   X"
                } else {
                    "Show the exterior   ·   X"
                },
                C::Roof,
            ),
            (
                180.,
                Icon::Lens,
                "Perspective",
                g.settings.perspective,
                "Perspective view   ·   N",
                C::Lens,
            ),
            (
                242.,
                Icon::Pin,
                "Follow",
                self.follow,
                "Follow the selected resident   ·   L\nZoom in to see their expression",
                C::Focus,
            ),
            (
                294.,
                Icon::Zoom,
                "Close-up",
                close,
                "Close-up   ·   Z\nScroll to zoom out or drag to orbit",
                C::Portrait,
            ),
            (
                346.,
                Icon::Reset,
                "Fit home",
                false,
                "Fit this home on screen   ·   Home",
                C::Reset,
            ),
        ] {
            let b = inset(r, 5., y, r.width() - 10., 49.);
            let off = away && matches!(cmd, C::Portrait | C::Focus);
            let cell = if off {
                ui.interact(b, ui.scope_id().with(("away", y as u16)), Sense::hover())
            } else {
                let res = hit(ui, b);
                tint(p, b, active, &res);
                res
            };
            let c = if off {
                MUTE
            } else if active {
                DEEP
            } else {
                PAPER
            };
            glyph(
                p,
                ic,
                b.center_top() + v(0., 14.),
                19.,
                if off {
                    MUTE
                } else if active {
                    DEEP
                } else {
                    FOAM
                },
            );
            mid(p, inset(b, 0., 25., b.width(), 21.), name, 13., c);
            let hint = if off {
                "This resident is away from home".into()
            } else if matches!(cmd, C::Walls) {
                format!("{}\n{tip}", g.life.view.walls.label())
            } else {
                tip.to_owned()
            };
            if cell.help(hint).clicked() && !off {
                self.send(cmd);
            }
        }
        for y in [70., 235.] {
            divider(p, inset(r, 8., y, r.width() - 16., 1.));
        }
    }

    fn notebook(&mut self, g: &mut Game, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let w = g.life.world.as_ref().unwrap();
        let f = w.live().unwrap();
        let now = w.clock.now;
        let m = f.active();
        let find = (r.width() * 0.12).clamp(78., 104.);
        let width = (r.width() - 14. - find) / 6.;
        for (i, n) in [0, 2, 1, 4, 3, 6].into_iter().enumerate() {
            let (pane, title, symbol, help) = live::TASKS[n];
            let cell = inset(r, 7. + width * i as f32, 6., width - 1., 36.);
            if tab(
                ui,
                cell,
                symbol,
                title,
                help,
                self.pane == pane,
                if n == 2 { BAD } else { FOAM },
            ) {
                self.send(C::Switch(pane));
            }
        }
        let query = inset(r, r.width() - find - 7., 6., find, 36.);
        if self.pane != Pane::Find {
            box_fill(p, query, 9, PLATE);
        }
        if tab(
            ui,
            query,
            Icon::Search,
            "Find",
            if cfg!(target_os = "macos") {
                "Find an action, resident or item   ·   Command F"
            } else {
                "Find an action, resident or item   ·   Ctrl F"
            },
            self.pane == Pane::Find,
            FOAM,
        ) {
            self.send(C::Switch(Pane::Find));
        }
        divider(p, inset(r, 13., 48., r.width() - 26., 1.));
        let width = (r.width() - 16.) * 0.25;
        let at = |i: usize| {
            inset(
                r,
                8. + (i % 4) as f32 * width,
                53. + (i / 4) as f32 * 42.,
                width - 1.,
                41.,
            )
        };
        let mut reason = None;
        for (i, need) in [
            Need::Food,
            Need::Rest,
            Need::Clean,
            Need::Bladder,
            Need::Company,
            Need::Fun,
            Need::Health,
        ]
        .into_iter()
        .enumerate()
        {
            let cell = at(i);
            let val = m.need(need);
            let color = mood(val as i32);
            let res = hit(ui, cell);
            let highlight = res.hovered() || res.has_focus();
            if val < 25. && !highlight {
                box_fill(p, cell, 8, Color::from_rgb(85, 48, 55));
            }
            tint(p, cell, false, &res);
            let x = cell.left() + 11.;
            txt(
                p,
                x,
                cell.top() + 13.,
                need.name(),
                14.5,
                if val < 25. { BAD } else { PAPER },
            );
            if val < 25. {
                glyph(p, Icon::Warning, cell.right_center() - v(46., 7.), 15., BAD);
            }
            tail(
                p,
                cell.right() - 11.,
                cell.top() + 13.,
                format!("{val:0.0}"),
                13.5,
                if val < 25. { BAD } else { SOFT },
            );
            meter(
                p,
                inset(cell, 11., 27., cell.width() - 22., 7.),
                val * 0.01,
                color,
            );
            // Route and score objects only for the highlighted need.
            let click = res.clicked();
            if highlight || click {
                let (order, why) = live::aid(f, need, now);
                res.help(&why);
                if click {
                    match order {
                        Some(o) => self.issue(o),
                        None => {
                            self.switch(if need == Need::Company {
                                Pane::Connections
                            } else {
                                Pane::Actions
                            });
                            if self.pane == Pane::Actions {
                                self.tab = 1;
                            }
                            reason = Some(why);
                        }
                    }
                }
            }
        }
        let b = at(7);
        let resp = hit(ui, b);
        box_fill(p, b.shrink2(v(6., 2.)), 9, DEEP);
        tint(p, b, false, &resp);
        txt(p, b.left() + 16., b.top() + 12., "Autonomy", 13., SOFT);
        fit_text(
            p,
            inset(b, 16., 18., b.width() - 43., 19.),
            m.autonomy.name(),
            14.,
            FOAM,
        );
        glyph(p, Icon::Right, b.right_center() - v(20., 0.), 13., FOAM);
        if resp
            .help(format!(
                "{}\nClick to change autonomy",
                live::policy(m.autonomy)
            ))
            .clicked()
        {
            self.send(C::Policy);
        }
        if let Some(why) = reason {
            self.tip(g, why, true);
        }
    }
    fn resident_controls(&mut self, g: &Game, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let w = g.life.world.as_ref().unwrap();
        let f = w.live().unwrap();
        let now = w.clock.now;
        let m = f.active();
        let accent = mood(m.mood(now));
        let portrait = inset(r, 12., 10., 82., 82.);
        let img = self.images.portrait(ui.ctx(), m.id, &m.bio, m.outfit());
        let face = hit(ui, portrait);
        coin(
            p,
            portrait,
            img,
            Color::from_rgb(209, 228, 223),
            if face.hovered() { PAPER } else { accent },
        );
        if face
            .help("Close-up   ·   Z\nScroll to zoom out or drag to orbit")
            .clicked()
        {
            self.send(C::Portrait);
        }
        let body = inset(r, 106., 7., r.width() - 118., 82.);
        let left = body.left();
        let top = body.top();
        let label = inset(body, 0., 0., body.width() - 128., 27.);
        fit_text(p, label, m.bio.name(), 18., PAPER);
        let res = hit(ui, label);
        if res
            .help(format!("{}\nEdit this household", m.bio.name()))
            .clicked()
        {
            self.send(C::People);
        }
        let mood_area = inset(body, body.width() - 125., 0., 125., 28.);
        let mood_hit = hit(ui, mood_area);
        box_fill(
            p,
            mood_area,
            12,
            if mood_hit.hovered() || self.pane == Pane::Mood {
                PLATE
            } else {
                DEEP
            },
        );
        focus(p, mood_area, &mood_hit);
        glyph(
            p,
            Icon::Heart,
            mood_area.left_center() + v(16., 0.),
            15.,
            accent,
        );
        fit_text(
            p,
            inset(mood_area, 30., 0., 89., 28.),
            m.feeling(now),
            14.,
            accent,
        );
        let mood_help = if let Some(i) = m.influences(now).max_by_key(|i| i.points.abs()) {
            format!(
                "{}   {:+}   {} min\n{}\nOpen mood   ·   M",
                i.expression.name(),
                i.points,
                i.remaining,
                i.memory.text
            )
        } else {
            format!(
                "{}   ·   {} / 100\nOpen mood   ·   M",
                m.emotion(now).name(),
                m.mood(now)
            )
        };
        if mood_hit.help(mood_help).clicked() {
            self.send(C::Switch(Pane::Mood));
        }
        let mut line = inset(body, 0., 29., body.width(), 52.);
        let (what, why) = if let Some(t) = &m.task {
            let stop = inset(line, line.width() - 32., 5., 32., 35.);
            if icon(ui, stop, Icon::Close, false, "Cancel this action") {
                self.send(C::Stop(None));
            }
            line.max.x -= 40.;
            let value = if t.walking() || t.away() {
                format!("{}  ·  {}", t.label(&f.house), t.status())
            } else if let Some(q) = t.order.with().and_then(|id| f.person(id)) {
                format!("{}  ·  {}", t.label(&f.house), q.bio.first)
            } else {
                t.label(&f.house).into()
            };
            meter(
                p,
                inset(line, 0., 25., line.width(), 4.),
                t.progress(),
                FOAM,
            );
            let next = m.queue.front().map_or_else(
                || t.reason.clone(),
                |o| format!("Next   {}", o.label(&f.house)),
            );
            (format!("{value}   ·   {} min", t.remaining()), next)
        } else {
            let what = if let Some(other) = f.companion(m.id) {
                format!("With {}", other.bio.first)
            } else if let Some(o) = m.queue.front() {
                format!("Next   {}", o.label(&f.house))
            } else if g.speed == 0 {
                "Paused   ·   Space to play".to_owned()
            } else {
                format!("At home   ·   {}", m.autonomy.name())
            };
            let why = if let Some(plan) = f.plans.first() {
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
                "Click a person, object or need to begin".to_owned()
            };
            (what, why)
        };
        let hit_line = hit(ui, line);
        if hit_line.hovered() {
            box_fill(p, line.expand2(v(4., 0.)), 8, Color::from_white_alpha(13));
        }
        fit_text(
            p,
            rect(left, top + 29., line.width(), 24.),
            &what,
            14.5,
            FOAM,
        );
        fit_text(p, rect(left, top + 59., line.width(), 22.), &why, 14., SOFT);
        if hit_line
            .help(format!("{what}\n{why}\nOpen activity queue   ·   P"))
            .clicked()
        {
            self.send(C::Switch(Pane::Actions));
        }
        self.roster(ui, f, now, inset(r, 8., 95., r.width() - 16., 45.));
    }
    fn roster(&mut self, ui: &Ui, f: &Household, now: u64, r: Rect) {
        let count = f.members.len() as f32;
        let p = ui.painter();
        let pitch = (r.width() / count).min(120.);
        for (i, m) in f.members.iter().enumerate() {
            let cell = inset(r, pitch * i as f32, 0., pitch - 2., 43.);
            let selected = m.id == f.selected;
            let res = hit(ui, cell);
            let bg = if res.hovered() {
                HOVER
            } else if selected {
                PLATE
            } else {
                CARD
            };
            box_fill(p, cell, 12, bg);
            let img = self.images.portrait(ui.ctx(), m.id, &m.bio, m.outfit());
            let area = inset(cell, 5., 3., 37., 37.);
            coin(
                p,
                area,
                img,
                Color::from_rgb(184, 206, 213),
                if selected { FOAM } else { LINE },
            );
            if pitch >= 77. {
                fit_text(
                    p,
                    inset(cell, 48., 0., pitch - 53., 43.),
                    &m.bio.first,
                    13.5,
                    if selected { FOAM } else { PAPER },
                );
            }
            if let Some(task) = m.task.as_ref().filter(|t| t.away()) {
                let center = area.right_bottom() - v(3., 4.);
                p.circle_filled(center, 9., DEEP);
                glyph(
                    p,
                    if task.place == Some(Place::School) {
                        Icon::Book
                    } else {
                        Icon::Journey
                    },
                    center,
                    13.,
                    GOLD,
                );
            } else if m.mood(now) < 25 {
                p.circle_filled(area.right_top() + v(-2., 5.), 4., BAD);
            }
            let tip = format!(
                "{}  ·  {}  ·  {}\n{}\nSelect or double-click to follow",
                m.bio.name(),
                m.bio.stage().name(),
                m.feeling(now),
                m.task.as_ref().map_or("At home", |t| t.label(&f.house))
            );
            let response = res.help(tip);
            if response.clicked() || response.secondary_clicked() {
                self.send(C::Select(
                    m.id,
                    response.double_clicked() || response.secondary_clicked(),
                ));
            }
        }
    }
}
