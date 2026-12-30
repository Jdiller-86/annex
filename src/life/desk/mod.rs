//! Household controls take over the entire interface while a home is open.
//! Layout geometry is shared with the city, commands and selection are local.
mod civic;
mod controls;
mod diary;
mod directory;
mod find;
mod ink;
mod launch;
mod live;
mod pause;
mod pointer;
mod project;
mod route;
mod social;
mod studio;

use super::{
    action::{self, Act, Order, Target},
    clock::{DAY, hm, weekday},
    family::{Approach, LIMIT},
    house::{self, House, Spot, Transaction, Why},
    model::ImageStore,
    neighborhood::Place,
    people::*,
    play::Roster,
    *,
};
use crate::hud::{dock::Dock, theme};
use directory::Directory;
use egui::Ui;
use glam::{Vec2, Vec3, vec2};
use ink::*;
use project::Project;
use studio::Studio;
use winit::keyboard::KeyCode;

#[derive(Default, Debug, PartialEq, Clone, Copy)]
enum Pane {
    #[default]
    None,
    Find,
    Actions,
    Mood,
    Outings,
    Connections,
    Goals,
    Work,
    Money,
    Journal,
    Home,
    Shop,
    Build,
}
impl Pane {
    fn editing(self) -> bool {
        matches!(self, Self::Shop | Self::Build)
    }
}
#[derive(Clone, Copy)]
enum Command {
    Switch(Pane),
    Select(Id, bool),
    Do(Order),
    Stop(Option<usize>),
    DoNext(usize),
    CancelPlan(usize),
    Choose(usize, usize),
    Policy,
    Aging,
    Alerts,
    Fast,
    Speed(u8),
    Job(Trade),
    Approach(Approach),
    Project(Option<family::Project>),
    Perk(Perk),
    Wish(usize, bool),
    Borrow,
    Repay,
    Claim(u32),
    SeeRoom(usize),
    Lights(usize),
    Level(i8),
    Roof,
    Walls,
    Lens,
    Reset,
    Focus,
    Portrait,
    Directory,
    City,
    People,
    Create(usize, u32),
    Visit(usize, u32, Id),
    Existing(Id),
    Relocate(Address),
    Commit(bool),
    Discard,
    Apply(Change),
    UseDesign,
    Undo(bool),
    Connect(Id, Id, visits::Connect),
    MoveIn(Id, Id, bool),
    Look(Attire),
    Wardrobe,
    CloseList,
}
use house::Change;
#[derive(Clone, Copy, PartialEq)]
enum Confirm {
    Discard,
    Move(usize, u32),
    MoveIn(Id, Id, bool),
    Loan,
    Order(Order),
    Job(Trade),
}
impl Life {
    pub(in crate::life) fn finish_sample(&self) -> Option<Change> {
        (self.desk.pane == Pane::Build)
            .then(|| self.desk.project.finish_sample())
            .flatten()
    }
    pub(super) fn confirming(&self) -> bool {
        self.desk.prompt.is_some()
    }
}
#[derive(Default)]
pub(super) struct Desk {
    images: ImageStore,
    find: find::Search,
    pane: Pane,
    target: Option<Target>,
    page: usize,
    chapter: Option<Talent>,
    talk: social::Group,
    tab: usize,
    pub(super) follow: bool,
    pub(super) inside: Option<crate::camera::Camera>,
    project: Project,
    trips: route::Trips,
    studio: Option<Studio>,
    directory: Option<Directory>,
    prompt: Option<Confirm>,
    command: Option<Command>,
    typing: bool,
    press: Option<Vec2>,
    pop: Option<pointer::Pop>,
    last: Option<(Id, f32)>,
    previous_speed: u8,
    failed: bool,
}

impl Desk {
    fn switch(&mut self, pane: Pane) {
        if pane == Pane::Find || self.pane == Pane::Find {
            self.find = find::Search::default();
            self.typing = false;
        }
        self.pop = None;
        self.pane = pane;
        self.chapter = None;
        self.talk = social::Group::default();
        self.target = None;
        self.page = 0;
        self.tab = 0;
    }
    fn send(&mut self, c: Command) {
        self.command = Some(c);
    }
    fn roof(&mut self, g: &mut Game, visible: bool) {
        if visible == g.life.view.roof {
            return;
        }
        self.follow = false;
        g.life.view.roof = visible;
        if visible {
            self.inside = Some(g.goal);
            if let Some(h) = g.life.plan() {
                let mut camera = h.overview(0);
                camera.yaw += 0.237;
                camera.pitch = 0.442;
                let floors = h.levels.len() as f32 * h.frame.rise;
                camera.distance = (camera.distance * 1.17).max(floors * 1.86 + 9.);
                // Keep the ridge and doorstep visible between the command
                // strip and the finish tray, including on short displays.
                if g.window[1] > 0 && !h.frame.flat {
                    let (lo, hi) = h.extent(0);
                    let px = g.tools.pixels / g.window[1] as f32;
                    let near = lo - Vec2::splat(0.62);
                    let far = hi + Vec2::splat(0.62);
                    for _ in 0..2 {
                        let v = camera.scene_view(g, g.window);
                        let pivot = v.vp.project_point3(v.target).y;
                        let headroom = (1. - pivot - 129. * px).max(0.31);
                        let mut factor = 1.0_f32;
                        for x in [near.x, far.x] {
                            for z in [near.y, far.y] {
                                for height in [-0.2, floors + 4.42] {
                                    let point = h.frame.position(vec2(x, z), 0) + Vec3::Y * height;
                                    let p = v.vp.project_point3(point);
                                    factor = factor
                                        .max((p.y - pivot).abs() / headroom)
                                        .max(p.x.abs() / 0.88);
                                }
                            }
                        }
                        camera.distance *= (factor.clamp(1., 2.) - 1.) * 0.82 + 1.;
                    }
                }
                g.goal = camera;
            }
        } else if let Some(inside) = self.inside.take() {
            g.goal = inside;
        }
    }
    fn stop_edit(&mut self, g: &mut Game) {
        self.roof(g, false);
        if g.life.build.take().is_some_and(|draft| draft.changed()) {
            g.life.remodel();
        }
        g.life.view.level = None;
        g.life.view.ghost = None;
        g.life.view.roof = false;
        g.life.view.hover = None;
        self.studio = None;
        self.typing = false;
        self.prompt = None;
        self.project.restore_walls(g);
        self.project.reset();
        self.switch(Pane::None);
        g.set_speed(self.previous_speed);
    }
    fn open_family(&mut self) {
        self.studio = None;
        self.directory = None;
        self.prompt = None;
        self.follow = false;
        self.press = None;
        self.typing = false;
        self.switch(Pane::None);
    }
    fn freeze(&mut self, g: &mut Game) {
        self.previous_speed = g.speed;
        g.set_speed(0);
        g.keys.clear();
        g.pan = false;
        g.orbit = false;
        self.follow = false;
    }
    fn request_cancel(&mut self, g: &mut Game) {
        if g.life.build.as_ref().is_some_and(|d| d.changed()) || self.studio.is_some() {
            self.prompt = Some(Confirm::Discard);
        } else {
            self.stop_edit(g);
        }
    }
    fn tip(&mut self, g: &mut Game, s: impl Into<String>, failed: bool) {
        self.failed = failed;
        g.tell(s);
    }
    fn run(&mut self, g: &mut Game, cmd: Command) -> Why {
        use Command as C;
        match cmd {
            C::Switch(pane) => {
                if pane.editing() {
                    if g.life.build.is_none() {
                        self.freeze(g);
                        g.life.build = g.life.family().map(|f| Transaction::start(&f.house));
                        g.life.view.level = Some(g.life.floor());
                    }
                    self.project.switch(pane);
                    if pane == Pane::Build && self.project.outside() {
                        self.project.refresh(g);
                    }
                    self.roof(
                        g,
                        pane == Pane::Build
                            && self.project.outside()
                            && g.life.plan().is_some_and(|h| !h.frame.flat),
                    );
                }
                self.switch(if self.pane == pane && !pane.editing() {
                    Pane::None
                } else {
                    pane
                });
            }
            C::MoveIn(home, id, all) => {
                let message = g.move_in(home, id, all)?;
                self.switch(Pane::Connections);
                self.target = Some(Target::Person(id));
                self.tip(g, message, false);
            }
            C::Connect(house, id, mode) => {
                let mut msg = g.connect(house, id, mode)?;
                if g.speed == 0 {
                    msg.push_str("  ·  Space to play");
                }
                self.tip(g, msg, false);
            }
            C::Create(i, unit) => {
                self.studio = Some(Studio::new(g.new_roster(i, unit, true)?));
                self.typing = false;
            }
            C::Visit(i, unit, who) => {
                self.directory
                    .as_mut()
                    .ok_or("Choose a home")?
                    .enter(g, i, unit, who)?;
                self.open_family();
            }
            C::Existing(id) => {
                g.visit_family(id)?;
                self.open_family();
            }
            C::City => {
                self.open_family();
                g.leave_home();
            }
            C::Directory => {
                self.freeze(g);
                self.switch(Pane::None);
                self.directory = Some(Directory::new(g));
            }
            C::People => {
                let roster = g
                    .life
                    .world
                    .as_ref()
                    .and_then(Roster::open)
                    .ok_or("Enter a home first")?;
                self.freeze(g);
                self.switch(Pane::None);
                self.studio = Some(Studio::new(roster));
            }
            C::Relocate(to) => {
                g.move_family(to)?;
                self.open_family();
                self.tip(g, "The movers put your belongings in storage", false);
            }
            C::Discard if self.studio.is_some() && self.directory.is_some() => {
                self.studio = None;
                self.typing = false;
                self.prompt = None;
            }
            C::Discard => self.stop_edit(g),
            C::Commit(build) => {
                if build {
                    let tx = g.life.build.take().ok_or("No renovation in progress")?;
                    if let Err(s) = g.renovate(&tx) {
                        g.life.build = Some(tx);
                        return Err(s);
                    }
                    self.tip(g, "Renovation complete", false);
                } else {
                    let draft = &self.studio.as_ref().ok_or("No changes to apply")?.roster;
                    if draft.creating {
                        g.move_into_home(draft.clone())?;
                        self.open_family();
                        self.tip(g, "Welcome home", false);
                        return Ok(());
                    }
                    g.commit_people(draft.clone())?;
                    self.tip(g, "Household details updated", false);
                }
                self.stop_edit(g);
            }
            C::Apply(change) => self.project.apply(g, change)?,
            C::UseDesign => self.project.use_design(g)?,
            C::Undo(redo) => {
                if let Some(tx) = g.life.build.as_mut() {
                    if redo {
                        tx.redo();
                    } else {
                        tx.undo();
                    }
                    g.life.remodel();
                    self.project.refresh(g);
                }
            }
            C::Roof => self.roof(g, !g.life.view.roof),
            C::Walls => {
                self.roof(g, false);
                g.life.view.walls = g.life.view.walls.next();
            }
            C::Lens => {
                g.settings.perspective = !g.settings.perspective;
                g.store_settings();
            }
            C::Level(delta) => {
                let n = g.life.plan().ok_or("Choose a home")?.levels.len() as u8;
                let next = g.life.shown().saturating_add_signed(delta).min(n - 1);
                self.roof(g, false);
                self.follow = false;
                if g.life.build.is_some() {
                    g.life.view.level = Some(next);
                    self.project.cancel_drag();
                } else if let Some(s) = g.life.world.as_mut().and_then(|w| w.active.as_mut()) {
                    s.floor = next;
                    g.life.touch();
                }
            }
            C::SeeRoom(k) => {
                let w = g.life.world.as_mut().ok_or("Choose a household")?;
                let f = w.live().ok_or("Choose a home")?;
                let room = f.nav.spaces.list.get(k).ok_or("Select a room")?;
                self.follow = false;
                g.goal.focus = f.house.frame.locate(room.center.point());
                g.goal.distance = ((room.area as f32).sqrt() * 2.35).clamp(7.5, 24.);
                g.life.view.roof = false;
                w.active.as_mut().unwrap().floor = room.center.level;
                g.life.touch();
            }
            C::Reset => {
                self.follow = false;
                g.goal = g
                    .life
                    .plan()
                    .ok_or("Choose a home")?
                    .overview(g.life.shown());
            }
            C::Portrait => {
                if self.follow && g.goal.distance < 4.2 {
                    self.follow = false;
                    g.goal = g.life.plan().unwrap().overview(g.life.shown());
                } else {
                    let f = g.life.family().unwrap();
                    let p = f.active();
                    if p.task.as_ref().is_some_and(|t| t.away()) {
                        return Err("This resident is away from home");
                    }
                    let aimed = g.life.view.subject.filter(|q| q.id == p.id);
                    let front = aimed.map_or(
                        -f.house.frame.yaw - p.facing as f32 * std::f32::consts::FRAC_PI_2,
                        |q| q.front,
                    );
                    let lying = aimed.is_some_and(|q| q.lying);
                    let working = aimed.is_some_and(|q| q.work.is_some());
                    let doing = p.task.as_ref().filter(|t| t.started).map(|t| t.order.act);
                    let speaking = f.companion(p.id).is_some()
                        || p.task
                            .as_ref()
                            .is_some_and(|t| t.order.together().is_some());
                    self.follow = true;
                    self.focus(g, false);
                    g.goal.distance = 4.;
                    g.goal.yaw = front
                        + if lying {
                            1.05
                        } else if speaking {
                            1.40
                        } else if doing == Some(Act::Paint) {
                            2.25
                        } else if doing == Some(Act::Call) {
                            1.02
                        } else if doing == Some(Act::Drink) {
                            -0.42
                        } else if working {
                            0.53
                        } else {
                            0.19
                        };
                    g.goal.pitch = if lying {
                        0.91
                    } else if doing == Some(Act::Paint) {
                        0.38
                    } else if working {
                        0.29
                    } else {
                        0.11
                    };
                }
            }
            C::Focus => {
                self.follow = !self.follow;
                if self.follow {
                    self.focus(g, true);
                }
            }
            C::Speed(speed) => {
                g.life.fast = false;
                g.set_speed(speed);
            }
            C::Fast => {
                g.life.fast = true;
                g.set_speed(1);
            }
            C::CloseList => self.back(g, false),
            C::Choose(k, option) => {
                let w = g.life.world.as_mut().ok_or("No household")?;
                let f = &mut w.families[k];
                f.decide(option, w.clock.now)?;
                g.life.touch();
                // A story that arrived during a fast-forward must not resume
                // at the speed of a previous build or character edit.
                if let Some((speed, fast)) = g.life.interrupted.take() {
                    g.life.fast = fast;
                    g.set_speed(speed);
                }
            }
            _ => {
                let w = g.life.world.as_mut().ok_or("Choose a household first")?;
                let now = w.clock.now;
                let f = w.live_mut().ok_or("Enter a home first")?;
                let i = f.selected_index();
                match cmd {
                    C::Select(id, center) => {
                        let n = f.index(id).ok_or("Choose a household member")?;
                        f.selected = id;
                        self.pop = None;
                        self.talk = social::Group::default();
                        self.target = None;
                        self.page = 0;
                        self.tab = 0;
                        if g.life.build.is_none() {
                            let level = f.members[n].at.level;
                            w.active.as_mut().unwrap().floor = level;
                            g.life.view.roof = false;
                        }
                        if center || self.follow {
                            self.follow = true;
                            self.focus(g, true);
                        }
                    }
                    C::Job(job) => f.hire(now, job)?,
                    C::Project(kind) => f.project(i, kind, now)?,
                    C::Approach(choice) => f.members[i].work.day.choice = choice,
                    C::Perk(perk) => f.reskill(now, perk)?,
                    C::Wish(slot, keep) => {
                        let wishes = &mut f.members[i].wishes;
                        if keep {
                            wishes.keep(slot, now)?;
                        } else {
                            wishes.pass(slot);
                        }
                    }
                    C::Repay => f.pay_due(now),
                    C::Borrow => f.borrow(now)?,
                    C::Lights(id) => {
                        f.light_room(id)?;
                        g.household_change();
                    }
                    C::Claim(id) => {
                        let owner = f.selected;
                        let item = f.house.find_mut(id)?;
                        item.owner = (item.owner != Some(owner)).then_some(owner);
                    }
                    C::Do(order) => {
                        self.pop = None;
                        f.queue(i, order, now)?;
                        if self.pane == Pane::Find {
                            self.switch(Pane::None);
                        }
                        self.tip(
                            g,
                            format!(
                                "{} added{}",
                                order.name(),
                                if g.speed == 0 {
                                    "  ·  Press Space to play"
                                } else {
                                    ""
                                }
                            ),
                            false,
                        );
                    }
                    C::DoNext(slot) => {
                        let queue = &mut f.members[i].queue;
                        let order = queue.remove(slot).ok_or("That activity has finished")?;
                        queue.push_front(order);
                        self.page = 0;
                        g.tools.message_until = 0.;
                    }
                    C::Stop(slot) => {
                        if let Some(k) = slot {
                            f.members[i].queue.remove(k);
                        } else {
                            f.cancel(i, now);
                        }
                        g.tools.message_until = 0.;
                    }
                    C::CancelPlan(k) => f.unplan(k, now),
                    C::Look(a) => {
                        f.members[i].bio.look.wearing = a;
                        f.members[i].outfit_lock = true;
                    }
                    C::Wardrobe => f.members[i].outfit_lock = !f.members[i].outfit_lock,
                    C::Policy => {
                        let p = &mut f.members[i];
                        p.autonomy = Policy::ALL[(p.autonomy as usize + 1) % Policy::ALL.len()];
                    }
                    C::Aging => {
                        f.lifespan = match f.lifespan {
                            0 => 7,
                            7 => 28,
                            28 => 90,
                            90 => 365,
                            _ => 0,
                        }
                    }
                    C::Alerts => f.alert = !f.alert,
                    _ => unreachable!(),
                }
                // Even while paused a queue, career, claim, goal or selected
                // resident changes the snapshot and needs discard protection.
                g.life.touch();
            }
        }
        Ok(())
    }
    fn flush(&mut self, g: &mut Game) {
        if let Some(cmd) = self.command.take() {
            if let Err(msg) = self.run(g, cmd) {
                self.tip(g, msg, true);
            }
            if let Some(w) = &mut g.life.world {
                w.meetings(w.clock.now);
                w.refresh_guests();
            }
        }
    }
    fn focus(&mut self, g: &mut Game, close: bool) {
        let Some(w) = &mut g.life.world else { return };
        let Some(f) = w.live() else {
            return;
        };
        let p = f.active();
        if p.task.as_ref().is_some_and(|t| t.away()) {
            self.follow = false;
            return;
        }
        let level = p.at.level;
        g.goal.focus = g.life.view.subject.filter(|q| q.id == p.id).map_or_else(
            || f.house.frame.locate(p.at.point()),
            |q| {
                let near = 1. - crate::land::smooth(4., 6.1, g.goal.distance);
                let target = q.root.lerp(q.close_center(), near);
                vec2(target.x, target.z)
            },
        );
        if close {
            g.goal.distance = g.goal.distance.min(6.1);
            g.goal.pitch = 0.61;
        }
        g.life.view.roof = false;
        w.active.as_mut().unwrap().floor = level;
    }
}

impl Life {
    pub(crate) fn start_mirror(&mut self, renderer: &mut crate::render::Renderer) {
        self.desk
            .images
            .start_mirror(renderer, self.desk.studio.is_some());
    }
    pub(crate) fn send_mirror(&mut self, renderer: &mut crate::render::Renderer) {
        self.desk.images.send_mirror(renderer);
    }
    pub(in crate::life) fn studio_profile(&self) -> Option<&people::Profile> {
        self.desk
            .studio
            .as_ref()
            .map(|s| &s.roster.draft.active().bio)
    }
    pub(crate) fn close_up(&self, distance: f32) -> Option<(f32, f32, f32)> {
        if !self.desk.follow || self.view.roof || self.build.is_some() || distance >= 6.1 {
            return None;
        }
        let f = self.family()?;
        let m = f.active();
        if m.at.level != self.shown() || m.task.as_ref().is_some_and(|t| t.away()) {
            return None;
        }
        let scale = super::model::stature(&m.bio);
        let span = scale * super::model::figure::rest(&m.bio).head_scale;
        let floor = f.house.frame.height(m.at.level);
        let (y, span) =
            self.view
                .subject
                .filter(|q| q.id == m.id)
                .map_or((floor + 1.54 * scale, span), |q| {
                    let pivot = q.close_center();
                    let extra = if let Some(partner) = q.partner_head {
                        (1.34 * partner.distance(q.head) + 0.54 * span).max(1.38 * span)
                    } else if q.reach.is_some() {
                        1.64 * span
                    } else if let Some(work) = q.work {
                        (0.56 * span + 1.99 * q.head.distance(work)).max(1.38 * span)
                    } else {
                        span
                    };
                    (
                        pivot.y - if q.lying { 0. } else { 0.094 * span },
                        span + (extra - span) * q.engaged,
                    )
                });
        Some((1. - crate::land::smooth(4., 6.1, distance), y, span))
    }

    pub(crate) fn dock_height(&self) -> f32 {
        if self.build.is_some() {
            // Top command strip is present in both editor modes.
            self.desk.project.height(self.desk.pane) - 50.
        } else {
            controls::HEIGHT
        }
    }
}

impl Game {
    fn with_control(&mut self, f: impl FnOnce(&mut Desk, &mut Self)) {
        let mut desk = std::mem::take(&mut self.life.desk);
        // Pointer rays and live placement previews run during dispatch too.
        // Preserve the same camera framing as the last rendered frame.
        let framing = &mut self.life.desk;
        framing.follow = desk.follow;
        framing.pane = desk.pane;
        framing.project.compact = desk.project.compact;
        framing.project.expanded = desk.project.expanded;
        f(&mut desk, self);
        desk.flush(self);
        self.life.desk = desk;
    }
    pub(crate) fn shop_page(&mut self, n: Option<usize>) -> &'static str {
        if self.life.desk.pane != Pane::Shop {
            self.with_control(|d, g| {
                d.run(g, Command::Switch(Pane::Shop))
                    .expect("The shop needs an occupied dwelling")
            });
        }
        self.life.desk.images.reset_page_counts();
        n.map_or("Warmup", |i| self.life.desk.project.sample_section(i))
    }
    pub(crate) fn page_counts(&self) -> (usize, usize) {
        self.life.desk.images.page_counts()
    }
    pub(crate) fn studio_turn(&mut self, angle: f32, close: bool) {
        if self.life.desk.studio.is_none() {
            self.with_control(|d, g| {
                d.run(g, Command::People)
                    .expect("Studio benchmark needs an occupied dwelling")
            });
        }
        self.life.desk.studio.as_mut().unwrap().orbit(angle, close);
    }
    pub(crate) fn household_typing(&self) -> bool {
        self.life.desk.typing
    }
    /// Only the shared pause screen and the mode shortcut cross the boundary.
    pub(crate) fn switch_mode(&mut self, browse: bool) {
        self.slots.menu = None;
        self.tools.cancel();
        self.tools.message_until = 0.;
        self.keys.clear();
        self.pan = false;
        self.orbit = false;
        self.with_control(|d, g| {
            d.send(if g.life.playing() {
                Command::City
            } else if !browse
                && g.tools.selected.is_none()
                && let Some(w) = &g.life.world
            {
                Command::Existing(w.last)
            } else {
                Command::Directory
            });
        });
    }
    pub(crate) fn household_interface(&mut self, ui: &mut Ui) -> bool {
        let full = self.life.playing() || self.life.desk.directory.is_some();
        if full {
            self.with_control(|d, g| d.show(g, ui));
        }
        full
    }
    pub(crate) fn bound_home(&mut self, moving: bool) {
        let Some(h) = self.life.plan() else { return };
        let frame = h.frame;
        let dim = vec2(h.width as f32, h.depth as f32);
        let local = frame
            .local(self.goal.focus)
            .clamp(Vec2::splat(-3.), dim + 3.);
        self.goal.focus = frame.locate(local);
        self.goal.distance = self
            .goal
            .distance
            .min((dim.max_element() * 3.8).clamp(36., 95.));
        if moving {
            self.life.desk.follow = false;
        }
        if self.life.desk.follow {
            self.with_control(|d, g| d.focus(g, false));
        }
    }
    pub(crate) fn household_back(&mut self) -> bool {
        if self.life.playing() || self.life.desk.directory.is_some() {
            self.with_control(|d, g| d.back(g, false));
            true
        } else {
            false
        }
    }
    pub(crate) fn household_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        if self.life.world.as_ref().and_then(World::asking).is_some() {
            self.clean = false;
            match key {
                Escape => self.open_menu(),
                F1 => self.switch_mode(false),
                F3 | F5 | F9 | F10 => return false,
                _ => {}
            }
            return true;
        }
        if self.life.desk.typing {
            return true;
        }
        if self.clean && (self.life.playing() || key == F1) {
            match key {
                F2 | F3 | F5 | F9 | F10 | Space | Digit1 | Digit2 | Digit3 => return false,
                Escape => {
                    self.clean = false;
                    return true;
                }
                _ => self.clean = false,
            }
        }
        if key == Escape && (self.life.playing() || self.life.desk.directory.is_some()) {
            self.with_control(|d, g| d.back(g, true));
            return true;
        }
        if self.life.desk.prompt.is_some()
            || self.life.desk.directory.is_some()
            || self.life.desk.studio.is_some()
        {
            return true;
        }
        if !self.life.playing() {
            if key == F1 {
                self.switch_mode(false);
                return true;
            }
            return false;
        }
        if self.life.desk.project.designing() {
            match key {
                KeyR => self.life.desk.project.turn(),
                Enter => self.life.desk.send(Command::UseDesign),
                _ => (),
            }
            return true;
        }
        let draft = self.life.build.is_some();
        let ctrl = [ControlLeft, ControlRight, SuperLeft, SuperRight]
            .iter()
            .any(|k| self.keys.contains(k));
        let c = match key {
            PageUp => Command::Level(1),
            PageDown => Command::Level(-1),
            Home => Command::Reset,
            KeyV => Command::Walls,
            KeyN => Command::Lens,
            KeyX => Command::Roof,
            F3 | F10 => return false,
            F2 | F5 | F9 | Space | Digit1 | Digit2 | Digit3 if !draft => {
                if !matches!(key, F2 | F5 | F9) {
                    self.life.fast = false;
                }
                return false;
            }
            KeyZ if draft && ctrl => {
                Command::Undo(self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight))
            }
            KeyY if draft && ctrl => Command::Undo(true),
            KeyR if draft => {
                self.life.desk.project.turn();
                return true;
            }
            Enter if draft => Command::Commit(true),
            KeyB => Command::Switch(Pane::Build),
            KeyF if ctrl && !draft => Command::Switch(Pane::Find),
            KeyF => Command::Switch(Pane::Shop),
            _ if draft => return true,
            F1 => Command::City,
            KeyC => Command::People,
            KeyP => Command::Switch(Pane::Actions),
            KeyM => Command::Switch(Pane::Mood),
            KeyG => Command::Switch(Pane::Goals),
            KeyT => Command::Switch(Pane::Outings),
            KeyH => Command::Switch(Pane::Home),
            KeyJ => Command::Switch(Pane::Journal),
            KeyL => Command::Focus,
            KeyZ => Command::Portrait,
            Digit4 => Command::Fast,
            BracketLeft | BracketRight => {
                let f = self.life.family().unwrap();
                let len = f.members.len();
                let idx = (f.selected_index() + if key == BracketLeft { len - 1 } else { 1 }) % len;
                Command::Select(f.members[idx].id, false)
            }
            _ => return true,
        };
        self.with_control(|d, _| d.send(c));
        true
    }
}

impl Desk {
    fn back(&mut self, g: &mut Game, esc: bool) {
        if self.prompt.take().is_some() || self.pop.take().is_some() {
            return;
        }
        if let Some(studio) = &mut self.studio {
            if !studio.back() {
                self.request_cancel(g);
            }
        } else if esc && self.directory.as_mut().is_some_and(Directory::back_to_plan) {
            self.typing = false;
        } else if self.directory.take().is_some() {
            self.typing = false;
            g.set_speed(self.previous_speed);
        } else if g.life.build.is_some() {
            if !self.project.back() {
                self.request_cancel(g);
            }
        } else if self.target.take().is_some() {
            self.talk = social::Group::default();
            self.page = 0;
            self.tab = 0;
        } else if self.chapter.take().is_some() {
            self.page = 0;
        } else if self.pane != Pane::None {
            self.switch(Pane::None);
        } else if g.life.view.roof {
            self.roof(g, false);
        } else if self.follow {
            self.follow = false;
            if g.goal.distance < 4.2
                && let Some(h) = g.life.plan()
            {
                g.goal = h.overview(g.life.shown());
            }
        } else if esc {
            g.open_menu();
        }
    }
    fn show(&mut self, g: &mut Game, ui: &mut Ui) {
        self.typing = false;
        let full = ui.max_rect();
        let modal = self.prompt.is_some();
        if modal {
            ui.disable();
        }
        if let Some(i) = g.life.world.as_ref().and_then(World::asking) {
            g.tools.blocks.push(full);
            self.choice(g, i, ui);
        } else if self.directory.is_some() && self.studio.is_none() {
            g.tools.blocks.push(full);
            self.browse(g, ui);
        } else if let Some(studio) = &mut self.studio {
            g.tools.blocks.push(full);
            let (answer, typing) = studio.show(ui, &mut self.images);
            self.typing = typing;
            if let Some(accept) = answer {
                if accept {
                    self.send(Command::Commit(false));
                } else {
                    self.request_cancel(g);
                }
            }
        } else if g.life.playing() {
            let dock = Dock::new(full.size());
            self.ground_cues(g, ui);
            if g.life.build.is_some() {
                let action =
                    self.project
                        .show(g, ui, self.pane, &mut self.images, &mut self.typing);
                if let Some(c) = action {
                    if matches!(c, Command::Discard) {
                        self.request_cancel(g);
                    } else {
                        self.send(c);
                    }
                }
            } else {
                self.controls(g, ui);
                self.popup(g, ui, dock);
            }
            if g.hud {
                let r = rect(
                    controls::Layout::new(full).camera.left() - 289.,
                    controls::HEADER,
                    279.,
                    52.,
                );
                g.tools.blocks.push(r);
                card(ui.painter(), r);
                txt(
                    ui.painter(),
                    r.left() + 12.,
                    r.top() + 16.,
                    g.frame_readout(),
                    16.,
                    GRASS,
                );
                txt(
                    ui.painter(),
                    r.left() + 12.,
                    r.top() + 36.,
                    format!(
                        "{} draws     {} instances",
                        g.counts.draws, g.counts.instances
                    ),
                    13.,
                    SOFT,
                );
            }
        }
        if let Some(prompt) = self.prompt.filter(|_| modal) {
            // Use a separate layer so the dimmed dock cannot also receive a click.
            egui::Area::new(egui::Id::unique("confirm-household"))
                .fixed_pos(full.min)
                .order(egui::Order::Foreground)
                .movable(false)
                .show(ui.ctx(), |u| {
                    u.set_min_size(full.size());
                    self.confirm(g, u, full, prompt);
                });
            g.tools.blocks.push(full);
        }
        if !g.tools.message.is_empty()
            && g.seconds < g.tools.message_until
            && self.prompt.is_none()
            && self.pop.is_none()
            && ((self.studio.is_none() && self.directory.is_none() && !self.pane.editing())
                || self.failed
                || g.tools.file_error)
        {
            let l = controls::Layout::new(full);
            let top = if self.studio.is_some() || self.directory.is_some() {
                10.
            } else {
                controls::HEADER
            };
            let left = if self.pane != Pane::None && !self.pane.editing() {
                l.tray.right() + 10.
            } else {
                controls::EDGE
            };
            let right = l.camera.left() - 10. - if g.hud { 290. } else { 0. };
            let width = (right - left).min(645.);
            let r = rect((left + right - width) * 0.5, top, width, 36.);
            let p = ui.painter();
            let color = if self.failed || g.tools.file_error {
                BAD
            } else {
                PAPER
            };
            let galley = p.layout(
                g.tools.message.clone(),
                FontId::proportional(14.),
                color,
                width - 20.,
            );
            let r = r.with_max_y(r.top() + r.height().max(galley.size().y + 10.));
            float(p, r, 12, DEEP);
            p.galley(r.center() - galley.size() * 0.5, galley, color);
            g.tools.blocks.push(r);
        }
    }
}

impl Game {
    pub(crate) fn editing_household(&self) -> bool {
        self.life.build.is_some() || self.life.desk.studio.is_some()
    }

    /// Never report an unapplied edit as saved. Finish this transaction
    /// before the normal save-on-exit dialogue inspects the world.
    pub(crate) fn close_household_draft(&mut self, ui: &Ui, screen: Rect) {
        use crate::save::ExitState;
        let p = ui.painter();
        self.tools.blocks.push(screen);
        theme::veil(p, screen);
        let b = Rect::from_center_size(screen.center(), v(530., 203.));
        card(p, b);
        let building = self.life.build.is_some();
        heading(
            p,
            b,
            if building {
                "Finish the renovation?"
            } else {
                "Finish editing residents?"
            },
        );
        wrap(
            p,
            inset(b, 19., 59., 490., 68.),
            "Only applied changes are saved. Apply or discard this draft before choosing whether to save and quit.",
            15.,
            PAPER,
        );
        if button(ui, inset(b, 17., 146., 157., 38.), "Keep editing", false) {
            self.slots.exit = ExitState::Playing;
        }
        let discard = button(ui, inset(b, 186., 146., 157., 38.), "Discard draft", false);
        if action(ui, inset(b, 355., 146., 157., 38.), "Apply changes", GOLD) || discard {
            self.slots.exit = ExitState::Playing;
            self.with_control(|d, _| {
                d.prompt = None;
                d.send(if discard {
                    Command::Discard
                } else {
                    Command::Commit(building)
                });
            });
            if !self.editing_household() {
                self.request_close();
            }
        }
    }
}
