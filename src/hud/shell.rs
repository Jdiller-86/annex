//! The title screen, the pause menu and the preferences behind them.
use super::*;
use crate::{save::SavedCity, settings::Settings};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Title,
    Pause,
    Load,
    Save,
    Settings,
}

#[derive(Default)]
pub struct Shell {
    /// Only a player's window opens menus, saves by itself or plays sound.
    pub interactive: bool,
    /// The title screen has a living city behind it, not one in play.
    pub title: bool,
    pub resume: Option<String>,
    pub cities: Vec<SavedCity>,
    /// A command-line window size or fullscreen request lasts one session.
    pub display_override: Option<bool>,
    /// Pending F11 or settings change for the window event loop.
    pub fullscreen: Option<bool>,
    pub since_save: f32,
    pub writer: Option<std::thread::JoinHandle<Result<(), String>>>,
    preferences: Option<PathBuf>,
}

fn large(ui: &mut Ui, r: Rect, title: &str, note: &str, primary: bool) -> bool {
    let res = ui.interact(r, ui.scope_id().with(("menu", title)), Sense::click());
    let (fill, fg, sub) = match (primary, res.hovered()) {
        (true, false) => (GOLD, INK, INK),
        (true, true) => (Color::from_rgb(255, 217, 122), INK, INK),
        (false, true) => (HOVER, PAPER, PAPER),
        (false, false) => (FACE, PAPER, SOFT),
    };
    let p = ui.painter();
    plate(p, r, fill, res.is_pointer_button_down_on());
    let x = r.left() + 18.;
    if note.is_empty() {
        label(p, x, r.center().y, title, 17., fg);
    } else {
        label(p, x, r.center().y - 9., title, 17., fg);
        label(p, x, r.center().y + 11., note, 13., sub);
    }
    show_focus(p, r, &res);
    res.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

#[cfg(not(feature = "households"))]
fn logo(p: &Painter, at: Pos2, scale: f32) {
    for (x, y, dx, dy) in crate::brand::STROKES {
        p.line_segment(
            [at + vec2(x, y) * scale, at + vec2(dx, dy) * scale],
            Stroke::new(3.6 * scale, GOLD),
        );
    }
}

impl Game {
    /// Prepare an ordinary desktop session.
    pub fn begin_session(&mut self, title: bool) {
        self.shell.interactive = true;
        #[cfg(feature = "households")]
        {
            crate::life::figure::never_wait();
            self.life.stage_entry();
        }
        let path = self.slots.folder().join("settings.json");
        self.settings = Settings::read(&path);
        self.shell.preferences = Some(path);
        self.slots.current = self.settings.slot;
        self.sound = crate::sound::Sound::open();
        if title {
            self.open_title();
        }
    }

    /// Show the player's latest city behind the title, or a sample before
    /// the first save. Continue then only has to lift the menu.
    fn open_title(&mut self) {
        self.shell.resume = None;
        self.shell.cities = self.slots.cities();
        let mut found: Vec<_> = self
            .shell
            .cities
            .iter()
            .filter(|c| c.ready && c.source.is_none())
            .collect();
        found.sort_by_key(|c| std::cmp::Reverse(c.modified));
        let choices: Vec<_> = found.iter().map(|c| (c.slot, c.detail.clone())).collect();
        for (slot, detail) in choices {
            if self.open_city(slot).is_ok() {
                self.shell.resume = Some(detail);
                break;
            }
        }
        if self.shell.resume.is_none() {
            let start = crate::play::Start::Alder;
            if let Ok(city) = start.build(&self.land) {
                self.city = city;
                self.tools.choose(Tool::Inspect);
                self.rebuild();
                self.jump_to_view(start.camera());
            }
        }
        self.tools.message_until = 0.;
        self.shell.title = true;
        self.slots.menu = Some(Menu::Title);
    }

    pub(crate) fn show_menu(&mut self, menu: Menu) {
        if menu == Menu::Title {
            self.open_title();
        } else {
            self.shell.cities = self.slots.cities();
            self.slots.menu = Some(menu);
        }
    }

    pub fn open_menu(&mut self) {
        self.tools.cancel();
        self.pan = false;
        self.orbit = false;
        self.keys.clear();
        self.slots.menu = Some(Menu::Pause);
    }

    pub fn menu_back(&mut self) {
        #[cfg(feature = "households")]
        if self.slots.menu == Some(Menu::Pause) && self.life.back_from_guide() {
            return;
        }
        self.slots.menu = match self.slots.menu {
            Some(Menu::Title) => Some(Menu::Title),
            Some(Menu::Pause) | None => None,
            Some(_) if self.shell.title => Some(Menu::Title),
            Some(_) => Some(Menu::Pause),
        };
    }

    pub(crate) fn store_settings(&mut self) {
        if let Some(path) = &self.shell.preferences
            && let Err(e) = self.settings.write(path)
        {
            eprintln!("Preferences: {e}");
        }
    }

    pub fn fullscreen(&self) -> bool {
        self.shell
            .display_override
            .unwrap_or(self.settings.fullscreen)
    }

    pub fn set_fullscreen(&mut self, on: bool) {
        self.shell.display_override = None;
        self.settings.fullscreen = on;
        self.shell.fullscreen = Some(on);
        self.store_settings();
    }

    pub(crate) fn remember_slot(&mut self) {
        if self.shell.interactive && self.settings.slot != self.slots.current {
            self.settings.slot = self.slots.current;
            self.store_settings();
        }
    }

    /// Drive the backdrop and the sound while menus hold the clock.
    pub(crate) fn animate_menu(&mut self, dt: f32) {
        self.seconds += dt;
        if self.shell.title {
            self.goal.yaw += dt * 0.018;
            self.camera = self.goal;
            self.traffic.animate(dt);
            self.climate.tick(dt);
        }
    }

    pub(crate) fn mix_sound(&mut self) {
        if !self.shell.interactive {
            return;
        }
        let ease = |a: f32, b: f32, x: f32| {
            let t = ((x - a) / (b - a)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let height = ease(180., 3200., self.camera.distance);
        let near = self.scene.chunks[crate::land::chunk_index(self.camera.focus)]
            .buildings
            .len() as f32;
        let streets = (near / 420.).min(1.).sqrt();
        let weather = self.climate.conditions(self.land.seed, self.calendar());
        let dark = if (5.5..19.5).contains(&self.hour) {
            0.
        } else {
            1.
        };
        let volume = |v: u8| (v as f32 / 100.).powf(1.6);
        self.sound.set(crate::sound::Scene {
            music: volume(self.settings.music),
            effects: volume(self.settings.effects),
            ambience: volume(self.settings.ambience),
            city: streets * (1. - 0.82 * height) * if self.speed == 0 { 0.35 } else { 1. },
            wind: (0.18 + 0.62 * height + 0.35 * weather.storm) * (1. - 0.4 * streets),
            rain: weather.rain * (1. - 0.6 * height),
            night: dark * (1. - streets) * (1. - height) * (1. - weather.rain),
        });
    }

    pub(super) fn menu(&mut self, ui: &mut Ui, screen: Rect) {
        self.tools.blocks.push(screen);
        let p = ui.painter().clone();
        let menu = self.slots.menu.unwrap();
        if menu == Menu::Title {
            self.title_screen(ui, screen);
            return;
        }
        veil(&p, screen);
        #[cfg(feature = "households")]
        if self.in_home() && !self.shell.title
            || self.shell.title && matches!(menu, Menu::Settings | Menu::Load)
        {
            self.household_menu(ui, screen, menu);
            return;
        }
        match menu {
            Menu::Pause => self.pause_menu(ui, screen),
            Menu::Load | Menu::Save => self.city_list(ui, screen, menu == Menu::Save),
            Menu::Settings => self.preferences(ui, screen),
            Menu::Title => unreachable!(),
        }
    }

    pub(super) fn in_home(&self) -> bool {
        #[cfg(feature = "households")]
        {
            self.life.playing()
        }
        #[cfg(not(feature = "households"))]
        {
            false
        }
    }

    pub(crate) fn resume_latest(&mut self) {
        self.shell.title = false;
        self.slots.menu = None;
        self.tell("Welcome back");
    }
    pub(crate) fn samples(&mut self) {
        self.new_map();
        if let Some(draft) = &mut self.slots.draft {
            draft.start = crate::play::Start::Alder;
        }
    }
    #[cfg(not(feature = "households"))]
    fn title_screen(&mut self, ui: &mut Ui, screen: Rect) {
        let p = ui.painter().clone();
        let x = 56.;
        let top = (screen.height() * 0.5 - 296.).max(26.);
        // City-only saves can be imported into a free slot. They never
        // become an autosave target or an implicit Continue.
        let can_load =
            self.shell.resume.is_some() || self.shell.cities.iter().any(|c| c.source.is_some());
        let list = if self.shell.resume.is_some() {
            337.
        } else if can_load {
            270.
        } else {
            217.
        };
        let card = rect(x - 20., top - 16., 352., list + 170.);
        panel(&p, card);
        well(&p, rect(x - 12., top - 8., 336., 120.));
        well(&p, rect(x - 12., top + 116., 336., list + 24.));
        logo(&p, pos2(x + 4., top + 8.), 2.1);
        label(&p, x + 72., top + 33., "ANNEX", 46., PAPER);
        label(
            &p,
            x + 4.,
            top + 92.,
            "Build a river town into a city.",
            16.,
            SOFT,
        );
        let mut y = top + 128.;
        let mut row = |ui: &mut Ui, title: &str, note: &str, primary: bool| {
            let h = if note.is_empty() { 44. } else { 58. };
            let hit = large(ui, rect(x, y, 312., h), title, note, primary);
            y += h + 9.;
            hit
        };
        let resume = self.shell.resume.clone();
        if let Some(detail) = &resume
            && row(ui, "Continue", detail, true)
        {
            self.resume_latest();
            return;
        }
        if row(
            ui,
            "New city",
            "Grow from a settlement to a megacity",
            resume.is_none(),
        ) {
            self.new_map();
        }
        if can_load && row(ui, "Load city", "", false) {
            self.slots.menu = Some(Menu::Load);
        }
        if row(ui, "Sample cities", "", false) {
            self.samples();
        }
        if row(ui, "Settings", "", false) {
            self.slots.menu = Some(Menu::Settings);
        }
        if row(ui, "Quit", "", false) {
            self.slots.exit = crate::save::ExitState::Ready;
        }
        let mark = rect(screen.right() - 178., screen.bottom() - 36., 164., 26.);
        slip(&p, mark);
        text(
            &p,
            mark.center(),
            Align2::CENTER_CENTER,
            concat!("City   ·   ", env!("CARGO_PKG_VERSION")),
            13.,
            PAPER,
        );
    }

    fn pause_menu(&mut self, ui: &mut Ui, screen: Rect) {
        let extra = if cfg!(feature = "households") {
            55.
        } else {
            0.
        };
        let card = Rect::from_center_size(screen.center(), vec2(344., 414. + extra));
        panel(ui.painter(), card);
        title_bar(ui.painter(), card, card.top() + 50.);
        let x = card.left() + 22.;
        well(
            ui.painter(),
            rect(x - 8., card.top() + 54., 316., 346. + extra),
        );
        label(ui.painter(), x, card.top() + 27., "Paused", 24., PAPER);
        text(
            ui.painter(),
            pos2(card.right() - 22., card.top() + 28.),
            Align2::RIGHT_CENTER,
            format!("{} residents", number(self.simulation.stats.population())),
            14.,
            SOFT,
        );
        let mut y = card.top() + 62.;
        let mut row = |ui: &mut Ui, title: &str, primary: bool| {
            let hit = large(ui, rect(x, y, 300., 46.), title, "", primary);
            y += 55.;
            hit
        };
        if row(ui, "Resume", true) {
            self.slots.menu = None;
        }
        #[cfg(feature = "households")]
        if row(ui, "Play a household    ·    F1", false) {
            self.switch_mode(false);
            return;
        }
        for (title, menu) in [("Save city", Menu::Save), ("Load city", Menu::Load)] {
            if row(ui, title, false) {
                self.show_menu(menu);
            }
        }
        if row(ui, "New city", false) {
            self.new_map();
        }
        if row(ui, "Settings", false) {
            self.slots.menu = Some(Menu::Settings);
        }
        if row(ui, "Quit", false) {
            self.request_close();
        }
    }

    fn city_list(&mut self, ui: &mut Ui, screen: Rect, saving: bool) {
        let shown = |city: &SavedCity| !saving || (city.slot.is_some() && city.source.is_none());
        let count = self.shell.cities.iter().filter(|c| shown(c)).count();
        let card = Rect::from_center_size(screen.center(), vec2(520., 146. + count as f32 * 67.));
        let p = ui.painter().clone();
        panel(&p, card);
        let x = card.left() + 22.;
        let title = match (
            self.in_home() || self.shell.title && cfg!(feature = "households"),
            saving,
        ) {
            (true, true) => "Save game",
            (true, false) => "Load game",
            (false, true) => "Save city",
            (false, false) => "Load city",
        };
        title_bar(&p, card, card.top() + 50.);
        well(
            &p,
            rect(x - 8., card.top() + 54., 492., count as f32 * 67. + 7.),
        );
        label(&p, x, card.top() + 27., title, 24., PAPER);
        let mut y = card.top() + 62.;
        let cities = self.shell.cities.clone();
        for city in cities {
            if !shown(&city) {
                continue;
            }
            let name = city
                .slot
                .map_or("Autosave".to_owned(), |n| format!("Slot {n}"));
            let name = if city.source.is_some() {
                format!("Open a copy   ·   City edition   ·   {name}")
            } else {
                name
            };
            let r = rect(x, y, 476., 58.);
            y += 67.;
            if !city.ready && !saving {
                blank(&p, r);
                label(&p, x + 18., r.center().y - 9., name, 17., SOFT);
                label(&p, x + 18., r.center().y + 11., &city.detail, 13., SOFT);
                continue;
            }
            let current = city.slot == Some(self.slots.current);
            if !large(ui, r, &name, &city.detail, current && saving) {
                continue;
            }
            self.choose_slot(&city, saving);
            return;
        }
        if button(
            ui,
            rect(x, card.bottom() - 56., 120., 36.),
            "Back",
            false,
            GOLD,
        ) {
            self.menu_back();
        }
    }

    pub(crate) fn choose_slot(&mut self, city: &SavedCity, saving: bool) {
        if saving {
            self.slots.current = city.slot.unwrap();
            self.remember_slot();
            self.slots.menu = None;
            self.save();
        } else {
            #[cfg(feature = "households")]
            if let Some(path) = &city.source {
                self.import_city(path);
                return;
            }
            self.load_city(city.slot);
        }
    }

    fn preferences(&mut self, ui: &mut Ui, screen: Rect) {
        let card = Rect::from_center_size(screen.center(), vec2(520., 592.));
        let p = ui.painter().clone();
        panel(&p, card);
        let x = card.left() + 22.;
        title_bar(&p, card, card.top() + 50.);
        well(&p, rect(x - 8., card.top() + 58., 492., 468.));
        label(&p, x, card.top() + 27., "Settings", 24., PAPER);
        let mut y = card.top() + 65.;
        self.settings_rows(false, |name, value| {
            label(&p, x + 4., y + 15.5, name, 15.5, PAPER);
            well(&p, rect(x + 296., y, 140., 31.));
            text(
                &p,
                pos2(x + 366., y + 15.5),
                Align2::CENTER_CENTER,
                value,
                15.,
                GOLD,
            );
            let down = button(ui, rect(x + 256., y, 38., 31.), "‹", false, GOLD);
            let up = button(ui, rect(x + 438., y, 38., 31.), "›", false, GOLD);
            y += 38.;
            up as i32 - down as i32
        });
        if button(
            ui,
            rect(x, card.bottom() - 56., 120., 36.),
            "Back",
            false,
            GOLD,
        ) {
            self.menu_back();
        }
    }
    pub(crate) fn settings_rows(
        &mut self,
        household: bool,
        mut row: impl FnMut(&str, String) -> i32,
    ) {
        let before = self.settings;
        let markers = self.problems.filter;
        let s = &mut self.settings;
        let step = |v: &mut u8, change: i32, by: i32, min: i32, max: i32| {
            *v = (*v as i32 + change * by).clamp(min, max) as u8;
        };
        let level = |v: u8| {
            if v == 0 {
                "Off".to_owned()
            } else {
                format!("{v}%")
            }
        };
        let change = row("Interface size", format!("{}%", s.interface));
        step(&mut s.interface, change, 10, 80, 140);
        for (name, v) in [
            ("Music", &mut s.music),
            ("Effects", &mut s.effects),
            ("City and weather", &mut s.ambience),
        ] {
            let change = row(name, level(*v));
            step(v, change, 10, 0, 100);
        }
        let times = [0, 2, 5, 10, 20];
        let i = times.iter().position(|&t| t >= s.autosave).unwrap_or(4) as i32;
        let change = row(
            "Autosave",
            if s.autosave == 0 {
                "Off".into()
            } else {
                format!("Every {} min", s.autosave)
            },
        );
        if change != 0 {
            s.autosave = times[(i + change).clamp(0, 4) as usize];
        }
        if !household && row("Problem markers", markers.name().into()) != 0 {
            self.problems.filter = markers.next();
        }
        let s = &mut self.settings;
        for (name, v) in [
            (
                if household {
                    "Move speed"
                } else {
                    "Camera: moving"
                },
                &mut s.move_speed,
            ),
            (
                if household {
                    "Turn speed"
                } else {
                    "Camera: turning"
                },
                &mut s.turn_speed,
            ),
            (
                if household {
                    "Zoom speed"
                } else {
                    "Camera: zooming"
                },
                &mut s.zoom_speed,
            ),
        ] {
            let change = row(name, format!("{v}%"));
            step(v, change, 20, 40, 200);
        }
        let name = if s.edge_scroll { "On" } else { "Off" };
        if row("Move at screen edges", name.into()) != 0 {
            s.edge_scroll = !s.edge_scroll;
        }
        let name = if s.tutorial { "On" } else { "Off" };
        if !household && row("Tutorial for new cities", name.into()) != 0 {
            s.tutorial = !s.tutorial;
        }
        let full = self.fullscreen();
        if row(
            "Display",
            if full { "Full screen" } else { "Window" }.into(),
        ) != 0
        {
            self.set_fullscreen(!full);
        }
        if self.settings != before {
            self.store_settings();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Options;
    use winit::keyboard::KeyCode;

    const SIZE: [u32; 2] = [1366, 768];

    fn session(name: &str) -> (Game, PathBuf) {
        let dir = std::env::temp_dir().join(format!("annex-{name}-{}", std::process::id()));
        let mut options = Options::parse();
        options.save_path = Some(dir.join("city.annex"));
        let mut game = Game::new(&options);
        // Everything a window does except opening an audio device.
        game.shell.interactive = true;
        game.shell.preferences = Some(dir.join("settings.json"));
        game.open_title();
        (game, dir)
    }

    #[test]
    fn a_launch_size_overrides_the_window_for_one_session_until_the_player_changes_it() {
        let (mut game, dir) = session("display-mode");
        let path = dir.join("settings.json");
        assert_eq!(game.fullscreen(), cfg!(windows));
        game.settings.fullscreen = true;
        game.shell.display_override = Some(false);
        assert!(!game.fullscreen());
        // Other settings must not make a CLI override permanent.
        game.settings.effects = 15;
        game.store_settings();
        assert!(Settings::read(&path).fullscreen);
        game.set_fullscreen(true);
        assert!(game.fullscreen());
        assert_eq!(game.shell.fullscreen.take(), Some(true));
        game.set_fullscreen(false);
        assert!(!game.fullscreen());
        assert!(!Settings::read(&path).fullscreen);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn run(
        game: &mut Game,
        ctx: &egui::Context,
        size: [u32; 2],
        events: Vec<egui::Event>,
    ) -> Vec<(String, Rect)> {
        let scale = fit(ctx, size, 1.);
        let screen = rect(0., 0., size[0] as f32 / scale, size[1] as f32 / scale);
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| game.interface(ui));
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|c| match c.shape {
                egui::Shape::Text(t) => {
                    // An empty TextEdit has no glyphs and no visual bounds.
                    // Its hint is a separate, visible galley checked below.
                    if t.galley.text().is_empty() {
                        return None;
                    }
                    let bounds = t.visual_bounding_rect();
                    // Long names are clipped by their card; all else must fit.
                    assert!(
                        screen.expand(1.).contains_rect(bounds),
                        "{} at {bounds:?} in {size:?}",
                        t.galley.text()
                    );
                    Some((t.galley.text().to_owned(), bounds))
                }
                _ => None,
            })
            .collect()
    }

    fn press(game: &mut Game, ctx: &egui::Context, title: &str) {
        let at = run(game, ctx, SIZE, vec![])
            .into_iter()
            .rev()
            .find(|(t, _)| t == title)
            .unwrap_or_else(|| panic!("{title} is not on screen"))
            .1
            .center();
        run(game, ctx, SIZE, vec![egui::Event::PointerMoved(at)]);
        for pressed in [true, false] {
            let event = egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            run(game, ctx, SIZE, vec![event]);
        }
    }

    #[cfg(feature = "households")]
    #[test]
    fn household_start_and_exit_are_distinct_from_city_controls() {
        let (mut game, dir) = session("separate-modes");
        std::fs::create_dir_all(&dir).unwrap();
        let ctx = egui::Context::default();
        press(&mut game, &ctx, "New household");
        let labels = run(&mut game, &ctx, SIZE, vec![]);
        assert!(
            !labels
                .iter()
                .any(|(s, _)| s == "Roads" || s == "Info views")
        );
        press(&mut game, &ctx, "Play this home");
        assert!(game.life.playing());
        for size in [[800, 540], [1130, 755], SIZE, [3840, 2160]] {
            let labels = run(&mut game, &ctx, size, vec![]);
            for s in [
                "Buy",
                "Build",
                "Edit people",
                "Activities",
                "Hunger",
                "People",
            ] {
                assert!(labels.iter().any(|(x, _)| x == s), "{s}");
            }
            for s in ["City", "Map", "Problems", "Roads", "Advisor", "Utilities"] {
                assert!(!labels.iter().any(|(x, _)| x == s), "{s}");
            }
        }
        press(&mut game, &ctx, "Edit people");
        press(&mut game, &ctx, "New look");
        game.request_close();
        press(&mut game, &ctx, "Keep editing");
        assert!(game.editing_household());
        game.request_close();
        press(&mut game, &ctx, "Apply changes");
        assert!(!game.editing_household());
        press(&mut game, &ctx, "Keep playing");
        game.key(KeyCode::F1);
        let labels = run(&mut game, &ctx, SIZE, vec![]);
        assert!(labels.iter().any(|(s, _)| s == "Roads"));
        assert!(
            !labels
                .iter()
                .any(|(s, _)| s == "Buy" || s == "Activities" || s == "Edit people")
        );
        game.key(KeyCode::F1);
        assert!(game.life.playing());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_first_session_goes_from_the_title_to_a_saved_career_and_back() {
        let (mut game, dir) = session("first-session");
        let ctx = egui::Context::default();
        let labels = run(&mut game, &ctx, SIZE, vec![]);
        assert!(
            !labels
                .iter()
                .any(|(t, _)| t == "Continue" || t == "Load city")
        );
        let tick = game.city.tick;
        game.tick(1.);
        assert_eq!(game.city.tick, tick, "the backdrop is not in play");
        press(&mut game, &ctx, "New city");
        assert!(game.slots.draft.is_some());
        game.key(KeyCode::Escape);
        assert!(game.slots.draft.is_none() && game.shell.title);
        press(&mut game, &ctx, "New city");
        press(&mut game, &ctx, "Start new city");
        assert!(!game.shell.title && !game.slots.modal());
        assert_eq!(game.city.progress, Some(Default::default()));
        assert!(game.city.roads.edges.is_empty());
        let land = &game.land;
        let street = [[glam::vec2(-384., -128.), glam::vec2(-128., -128.)]];
        game.city
            .road(land, &street, crate::road::RoadKind::Street)
            .unwrap();
        game.tools.choose(Tool::Inspect);
        game.key(KeyCode::Escape);
        assert_eq!(game.slots.menu, Some(Menu::Pause));
        press(&mut game, &ctx, "Save city");
        press(&mut game, &ctx, "Slot 2");
        assert!(game.slots.menu.is_none());
        assert!(dir.join("city.2.annex").is_file());
        assert_eq!(game.settings.slot, 2);
        // The next launch offers that city straight away.
        let city = game.city.clone();
        let mut options = Options::parse();
        options.save_path = Some(dir.join("city.annex"));
        let mut next = Game::new(&options);
        next.open_title();
        assert_eq!(next.slots.current, 2);
        press(&mut next, &ctx, "Continue");
        assert!(next.city == city && !next.slots.modal());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn autosave_uses_its_own_file_and_appears_in_the_load_menu() {
        let (mut game, dir) = session("autosave");
        let ctx = egui::Context::default();
        game.slots.menu = None;
        game.shell.title = false;
        game.city.cash = 4321;
        game.simulation.revision += 1;
        game.autosave(301.);
        game.finish_autosave();
        assert!(dir.join("city.auto.annex").is_file());
        assert!(!dir.join("city.annex").exists(), "slots are the player's");
        game.city.cash = 9;
        game.open_menu();
        press(&mut game, &ctx, "Load city");
        press(&mut game, &ctx, "Autosave");
        assert!(
            game.slots.replacement.is_some(),
            "newer changes are confirmed"
        );
        game.confirm_replacement();
        assert_eq!(game.city.cash, 4321);
        assert!(!game.slots.modal());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn settings_change_and_persist_and_every_menu_fits_every_window() {
        let (mut game, dir) = session("menus");
        let ctx = egui::Context::default();
        press(&mut game, &ctx, "Settings");
        let before = game.settings;
        #[cfg(feature = "households")]
        let at = crate::life::replay::test_button("Next setting for Music", || {
            run(&mut game, &ctx, SIZE, vec![]);
        });
        #[cfg(not(feature = "households"))]
        let at = run(&mut game, &ctx, SIZE, vec![])
            .into_iter()
            .filter(|(t, _)| t == "›")
            .nth(1)
            .unwrap()
            .1
            .center();
        for pressed in [true, false] {
            let event = egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            run(
                &mut game,
                &ctx,
                SIZE,
                vec![egui::Event::PointerMoved(at), event],
            );
        }
        assert_eq!(game.settings.music, before.music + 10);
        assert_eq!(Settings::read(&dir.join("settings.json")), game.settings);
        press(&mut game, &ctx, "Back");
        assert_eq!(game.slots.menu, Some(Menu::Title));
        for size in [[900, 600], SIZE, [3840, 2160]] {
            for scale in [80, 140] {
                game.settings.interface = scale;
                for menu in [
                    Menu::Title,
                    Menu::Pause,
                    Menu::Load,
                    Menu::Save,
                    Menu::Settings,
                ] {
                    game.shell.title = menu == Menu::Title;
                    game.slots.menu = Some(menu);
                    assert!(run(&mut game, &ctx, size, vec![]).len() > 3);
                }
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn career_cards_never_cover_each_other() {
        let mut game = Game::new(&Options::parse());
        let ctx = egui::Context::default();
        game.city = crate::play::starter(&game.land).unwrap();
        game.city.progress = Some(Default::default());
        game.rebuild();
        for size in [[900, 600], SIZE, [1920, 1080], [3840, 2160]] {
            for pane in [Pane::City, Pane::Career, Pane::Budget] {
                game.tools.pane = pane;
                let labels = super::super::tests::frame(&mut game, &ctx, size, vec![]);
                assert!(labels.iter().any(|t| t == "Settlement"), "{size:?}");
            }
        }
        for tool in [
            Tool::Road(crate::road::RoadKind::Street),
            Tool::Zone(crate::city::Zone::Housing),
            Tool::Place(crate::city::Service::Park),
        ] {
            game.tools.choose(tool);
            super::super::tests::frame(&mut game, &ctx, SIZE, vec![]);
        }
    }
}
