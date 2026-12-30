use crate::{
    camera::Camera,
    city::{Brush, City, Zone},
    climate::{Calendar, Climate, Overrides},
    land::{DEFAULT_SEED, Land, Terrain},
    mesh::Batches,
    overlay::Layer,
    play::Start,
    render::{Counts, Frame, Renderer, Shot, UHD},
    road::{RoadKind, Stroke, paths},
    scene::Scene,
    simulation::{STEP, Simulation},
    tools::{Tool, Tools},
};
use glam::{Vec2, vec2};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use winit::keyboard::KeyCode;

/// Simulated seconds for each second at normal speed. A month lasts a minute.
pub const CLOCK: f64 = 1. / 6.;
/// Seconds for an hour of daylight, so a day lasts 24 minutes.
const HOUR: f64 = 60.;

pub struct Options {
    pub climate: Overrides,
    pub seed: u32,
    pub terrain: Terrain,
    pub setup: bool,
    pub problem: bool,
    pub meeting: Option<crate::hud::meeting::Page>,
    /// Build menu to open for a capture.
    pub tool: Option<Tool>,
    pub menu: Option<crate::hud::Menu>,
    pub career: bool,
    pub minimap: bool,
    pub district_demo: bool,
    pub size: [u32; 2],
    pub capture: Option<PathBuf>,
    pub camera: String,
    pub framing: Option<String>,
    pub distance: Option<f32>,
    pub hour: f64,
    pub vsync: bool,
    pub fps_limit: Option<u32>,
    /// None follows the player's display preference on interactive launches.
    pub fullscreen: Option<bool>,
    pub clean: bool,
    pub blocks: bool,
    pub frames: Option<u64>,
    pub benchmark: bool,
    pub present: bool,
    pub warmup: usize,
    pub report: PathBuf,
    pub trace: bool,
    pub preset: Start,
    #[cfg(feature = "households")]
    pub house: Option<String>,
    #[cfg(feature = "households")]
    pub perspective: bool,
    pub load: bool,
    pub save_path: Option<PathBuf>,
    /// Hold the cursor here, and optionally a drag which began elsewhere.
    pub point: Option<Vec2>,
    pub from: Option<Vec2>,
    /// Open the tutorial at this lesson, counted from one.
    pub lesson: Option<usize>,
    pub layer: Layer,
    pub pane: crate::tools::Pane,
}

impl Options {
    pub fn parse() -> Self {
        let args: Vec<_> = std::env::args().collect();
        let arg = |flag: &str| {
            args.windows(2)
                .find(|pair| pair[0] == flag)
                .map(|pair| pair[1].as_str())
        };
        let flag = |name: &str| args.iter().any(|s| s == name);
        // World coordinates in metres, for pictures of a tool in use.
        let spot = |v: &str| {
            let (x, z) = v.split_once(',')?;
            Some(vec2(x.parse().ok()?, z.parse().ok()?))
        };
        let benchmark = flag("--benchmark");
        let reference = benchmark
            || flag("--capture")
            || flag("--verify-gallery")
            || flag("--verify-steady")
            || flag("--verify-water")
            || flag("--verify-play")
            || flag("--verify-households")
            || flag("--verify-people")
            || flag("--verify-actions")
            || flag("--verify-expansion")
            || flag("--verify-council")
            || flag("--record-tour");
        let climate = Overrides::parse(&args, reference).unwrap_or_else(|error| {
            eprintln!("{error}");
            std::process::exit(2)
        });
        let fps_limit = if flag("--fps") {
            let rate = arg("--fps").and_then(|s| s.parse::<u32>().ok());
            if flag("--vsync")
                || flag("--uncapped")
                || rate.is_none_or(|n| !(1..=1000).contains(&n))
            {
                eprintln!(
                    "Choose --vsync, --uncapped or --fps followed by a whole number from 1 to 1000."
                );
                std::process::exit(2);
            }
            if benchmark && !flag("--present") {
                eprintln!("A frame cap needs a desktop window. Add --present or remove --fps.");
                std::process::exit(2);
            }
            rate
        } else {
            None
        };
        // A small, HUD-free still can be used as a native city preview.
        // Menus and interactive windows retain their normal minimum size.
        let thumbnail = !benchmark && arg("--capture").is_some() && flag("--clean");
        let size = arg("--size")
            .and_then(|v| v.split_once('x'))
            .and_then(|(x, y)| Some([x.parse().ok()?, y.parse().ok()?]))
            .filter(|s| (s[0] >= 800 && s[1] >= 540) || (thumbnail && s[0] >= 320 && s[1] >= 240));
        Self {
            climate,
            benchmark,
            load: flag("--load") && !benchmark,
            save_path: arg("--save-path").map(PathBuf::from),
            present: flag("--present"),
            trace: flag("--trace"),
            warmup: arg("--warmup")
                .and_then(|s| s.parse().ok())
                .unwrap_or(250usize)
                .clamp(1, 100000),
            report: arg("--report").unwrap_or("artifacts/benchmark.json").into(),
            #[cfg(feature = "households")]
            house: (flag("--household")
                || (benchmark
                    && matches!(
                        arg("--camera"),
                        Some("studio" | "shop" | "home" | "handoff")
                    )))
            .then(|| arg("--home").unwrap_or("house").to_owned()),
            #[cfg(feature = "households")]
            perspective: flag("--perspective"),
            preset: if flag("--crossroads") {
                Start::Crossroads
            } else if flag("--alder") {
                Start::Alder
            } else if flag("--metropolis") {
                Start::Metropolis
            } else if flag("--spread") {
                Start::Valley
            } else if flag("--stress")
                || (benchmark && !flag("--town"))
                || (flag("--districts") && !flag("--town") && !flag("--load"))
            {
                Start::City
            } else if flag("--town") || cfg!(feature = "households") && flag("--household") {
                Start::Town
            } else {
                Start::Empty
            },
            point: arg("--point").and_then(spot),
            from: arg("--from").and_then(spot),
            lesson: arg("--lesson").and_then(|v| v.parse().ok()),
            layer: crate::overlay::LAYERS
                .into_iter()
                .find(|l| Some(l.name().to_lowercase().as_str()) == arg("--layer"))
                .unwrap_or_default(),
            pane: match arg("--panel") {
                Some("districts") => crate::tools::Pane::Districts,
                Some("data") => crate::tools::Pane::Data,
                Some("budget") => crate::tools::Pane::Budget,
                Some("trends") => crate::tools::Pane::Trends,
                Some("region") => crate::tools::Pane::Region,
                Some("city") => crate::tools::Pane::City,
                Some("climate") => crate::tools::Pane::Climate,
                Some("milestones") => crate::tools::Pane::Career,
                Some("help") => crate::tools::Pane::Help,
                Some("transit") => crate::tools::Pane::Transit,
                _ => crate::tools::Pane::None,
            },
            setup: arg("--panel") == Some("terrain"),
            problem: arg("--panel") == Some("problem"),
            meeting: arg("--panel").and_then(crate::hud::meeting::Page::from_flag),
            tool: match arg("--panel") {
                Some("roads") => Some(Tool::Road(RoadKind::Street)),
                Some("zones") => Some(Tool::Zone(Zone::Housing)),
                Some("shops") => Some(Tool::Zone(Zone::Commerce)),
                Some("blocks") => Some(Tool::Road(RoadKind::Street)),
                Some("bulldoze") => Some(Tool::Remove),
                Some("utilities") => Some(Tool::Place(crate::city::Service::Power)),
                Some("civic") => Some(Tool::Place(crate::city::Service::School)),
                Some("stops") => Some(Tool::Place(crate::city::Service::Bus)),
                _ => None,
            },
            menu: match arg("--panel") {
                Some("title") => Some(crate::hud::Menu::Title),
                Some("pause") => Some(crate::hud::Menu::Pause),
                Some("load") => Some(crate::hud::Menu::Load),
                Some("settings") => Some(crate::hud::Menu::Settings),
                _ => None,
            },
            career: flag("--career"),
            minimap: flag("--minimap"),
            district_demo: flag("--districts") && !flag("--load"),
            terrain: match arg("--terrain") {
                Some("sound") => Terrain::Sound,
                Some("highlands") => Terrain::Highlands,
                Some("delta") => Terrain::Delta,
                Some("basin") | None => Terrain::Basin,
                _ => {
                    eprintln!("Choose --terrain basin, sound, highlands or delta");
                    std::process::exit(2);
                }
            },
            seed: arg("--seed")
                .and_then(|s| s.parse().ok())
                .unwrap_or(DEFAULT_SEED),
            size: size.unwrap_or(if benchmark { [2560, 1440] } else { [1600, 900] }),
            capture: arg("--capture").map(PathBuf::from),
            camera: arg("--camera").unwrap_or("start").into(),
            framing: flag("--view").then(|| arg("--view").unwrap_or_default().to_owned()),
            distance: arg("--distance")
                .and_then(|d| d.parse::<f32>().ok())
                .filter(|d| d.is_finite()),
            hour: arg("--hour")
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(14.5)
                .rem_euclid(24.),
            fullscreen: flag("--fullscreen").then_some(true).or(size.map(|_| false)),
            vsync: flag("--vsync") || (!benchmark && !flag("--uncapped") && fps_limit.is_none()),
            fps_limit,
            clean: flag("--clean"),
            blocks: arg("--panel") == Some("blocks"),
            frames: arg("--frames").and_then(|s| s.parse().ok()),
        }
    }
}

pub struct Game {
    #[cfg(feature = "households")]
    pub(crate) life: crate::life::Life,
    #[cfg(feature = "households")]
    pub(crate) practice: Option<Box<crate::save::Save>>,
    pub climate: Climate,
    pub simulation: Simulation,
    pub traffic: crate::traffic::Traffic,
    pub slots: crate::save::Slots,
    pub photos: crate::render::Photos,
    pub survey: crate::hud::Survey,
    pub fresh_land: bool,
    pub accumulator: f64,
    pub problems: crate::hud::problems::Board,
    pub overlay: Layer,
    pub uploaded: Option<(Layer, u64)>,
    pub tools: Tools,
    pub city: City,
    /// Immutable terrain shared with a council forecast while the city is paused.
    pub land: std::sync::Arc<Land>,
    pub scene: Scene,
    pub camera: Camera,
    pub goal: Camera,
    pub(crate) deck_contact: Option<crate::camera::Contact>,
    pub(crate) deck_pins: [Option<crate::camera::Level>; 3],
    pub views: crate::camera::Views,
    pub keys: HashSet<KeyCode>,
    pub cursor: Vec2,
    pub pan: bool,
    pub orbit: bool,
    pub(crate) motion: crate::camera::Motion,
    /// Size of the drawing area in pixels.
    pub window: [u32; 2],
    // The pending camera and terrain hit for one uninterrupted zoom-in.
    zoom_anchor: Option<(Camera, Vec2)>,
    pub hud: bool,
    pub counts: Counts,
    pub rendered: bool,
    pub fps: f32,
    pub seconds: f32,
    pub hour: f64,
    pub speed: u8,
    resume_speed: u8,
    pub clean: bool,
    pub dynamic: Batches,
    pub banner: Option<crate::career::Banner>,
    pub sound: crate::sound::Sound,
    pub settings: crate::settings::Settings,
    pub shell: crate::hud::Shell,
    pub tutorial: crate::tutorial::Tutorial,
}

impl Game {
    pub fn new(opts: &Options) -> Self {
        if (opts.preset != Start::Empty
            || opts.camera == "layout"
            || crate::scenarios::gallery_camera(&opts.camera).is_some())
            && (opts.seed != DEFAULT_SEED || opts.terrain != Terrain::Basin)
        {
            eprintln!("Sample layouts require the default river basin and seed {DEFAULT_SEED}");
            std::process::exit(2);
        }
        let land = Land::generate_as(opts.seed, opts.terrain);
        let mut scene = Scene::grow(&land);
        let fixture = if opts.benchmark && opts.camera == "growth" {
            crate::play::expansion(&land, false)
        } else {
            opts.preset.build(&land)
        };
        let mut city = fixture.unwrap_or_else(|err| {
            eprintln!("Could not build sample: {err}");
            std::process::exit(2)
        });
        if (opts.district_demo || (opts.benchmark && opts.camera == "planning"))
            && city.districts.is_empty()
        {
            crate::district::sample::apply(&mut city);
        }
        if opts.preset != Start::Empty {
            scene.rebuild(&city, &land);
        }
        if opts.camera == "layout" && opts.preset == Start::Empty && opts.seed == DEFAULT_SEED {
            let a = vec2(-576., -384.);
            let b = vec2(192., 192.);
            city.road(&land, &paths(a, b, Stroke::Blocks, None), RoadKind::Street)
                .unwrap();
            city.road(
                &land,
                &[[vec2(-576., 0.), vec2(1568., 0.)]],
                RoadKind::Avenue,
            )
            .unwrap();
            city.road(
                &land,
                &paths(b, vec2(-448., 528.), Stroke::Curve, Some(vec2(405., 550.))),
                RoadKind::Street,
            )
            .unwrap();
            for (i, z) in [Zone::Housing, Zone::Commerce, Zone::Industry]
                .into_iter()
                .enumerate()
            {
                let p = a + vec2(256. * i as f32, 0.);
                let _ = city.zone(
                    &land,
                    Brush {
                        a: p,
                        b: p + vec2(256., 576.),
                    },
                    z,
                    i as u8 + 1,
                );
            }
            scene.rebuild(&city, &land);
        }
        let camera = match opts.camera.as_str() {
            "flyover" => crate::play::crossroads::flyover(),
            "market" => crate::play::crossroads::market(),
            "approach" => crate::play::crossroads::approach(),
            "causeway" => crate::play::crossroads::causeway(),
            "quay" => Camera {
                focus: vec2(878., -352.),
                yaw: 0.65,
                pitch: 0.16,
                distance: 685.,
            },
            "arc" => Camera {
                focus: vec2(805., -534.),
                yaw: 1.49,
                pitch: 0.37,
                distance: 910.,
            },
            "terrace" => Camera {
                focus: vec2(839., -587.),
                yaw: 1.95,
                pitch: 0.11,
                distance: 496.,
            },
            "bend" => Camera {
                focus: vec2(462., -426.),
                yaw: 0.02,
                pitch: 1.44,
                distance: 2450.,
            },
            "street" => opts.preset.street(),
            "sidewalk" => Camera {
                focus: vec2(-741., -296.27),
                distance: 8.,
                pitch: 0.075,
                yaw: -1.47,
            },
            "junction" => Camera {
                focus: vec2(-640., -288.),
                distance: 142.,
                pitch: 0.635,
                yaw: -1.22,
            },
            "river" => Camera {
                focus: vec2(742., 0.),
                distance: 271.,
                pitch: 0.123,
                yaw: 0.52,
            },
            "bridge" => Camera {
                focus: vec2(765., 0.),
                distance: 483.,
                pitch: 0.408,
                yaw: -0.6,
            },
            "skyline" => Camera {
                focus: vec2(-423., -240.),
                distance: 720.,
                pitch: 0.352,
                yaw: 1.17,
            },
            "map" | "overview" => Camera::map(),
            "suburb" => crate::play::valley::view(),
            "crescent" => Camera {
                focus: crate::play::valley::TOWNS[6].0,
                distance: 133.,
                yaw: -0.28,
                pitch: 1.22,
            },
            "layout" => Camera {
                focus: vec2(-100., -42.),
                yaw: 0.26,
                pitch: 0.88,
                distance: 955.,
            },
            "meadow" => Camera {
                focus: vec2(800., -500.),
                yaw: -0.3,
                pitch: 0.105,
                distance: 17.,
            },
            "shore" => Camera {
                focus: vec2(783., -12.),
                yaw: 0.23,
                pitch: 0.079,
                distance: 125.,
            },
            "bank" => Camera {
                focus: vec2(800., -500.),
                yaw: -0.3,
                pitch: 0.21,
                distance: 165.,
            },
            _ => opts.preset.camera(),
        };
        let mut gallery = false;
        let mut camera = if let Some(view) = crate::scenarios::portrait(&opts.camera, &mut city) {
            scene.rebuild(&city, &land);
            gallery = true;
            view
        } else if let Some(view) =
            crate::scenarios::gallery_camera(&opts.camera).filter(|_| opts.preset == Start::Empty)
        {
            crate::scenarios::supplied_gallery(&mut city, &land);
            if opts.camera == "renewal" {
                for (i, l) in city.lots.iter_mut().enumerate() {
                    l.age = i as u32 % l.build_steps().max(1);
                }
            }
            scene.rebuild(&city, &land);
            gallery = true;
            view
        } else {
            camera
        };
        if let Some(d) = opts.distance {
            camera.distance = d;
            camera.clamp();
        }
        println!(
            "Region {}: {} trees",
            opts.seed,
            scene.chunks.iter().map(|c| c.trees.len()).sum::<usize>()
        );
        let simulation = Simulation::new(&city, &land);
        let mut tools = Tools::default();
        if !city.lots.is_empty() || opts.pane == crate::tools::Pane::Transit {
            tools.choose(Tool::Inspect);
        }
        tools.pane = opts.pane;
        println!(
            "{} residents / {} jobs / {} developed lots / {} road segments",
            simulation.stats.population(),
            simulation.stats.jobs(),
            simulation.stats.developed,
            city.roads.edges.len()
        );
        let mut game = Self {
            #[cfg(feature = "households")]
            life: Default::default(),
            #[cfg(feature = "households")]
            practice: None,
            climate: opts.climate.apply(Default::default()),
            traffic: crate::traffic::Traffic::new(&city, &land, &simulation),
            simulation,
            photos: Default::default(),
            slots: {
                let mut slots = crate::save::Slots::new(opts.save_path.clone());
                if opts.setup && !opts.benchmark && !opts.clean {
                    slots.draft = Some(crate::save::Draft {
                        career: true,
                        tutorial: false,
                        start: opts.preset,
                        seed: opts.seed.to_string(),
                        terrain: opts.terrain,
                    });
                }
                slots
            },
            survey: crate::hud::Survey::new(opts.minimap),
            fresh_land: false,
            accumulator: 0.,
            problems: Default::default(),
            overlay: opts.layer,
            uploaded: None,
            land: land.into(),
            scene,
            camera,
            goal: camera,
            deck_contact: None,
            deck_pins: [None; 3],
            city,
            tools,
            keys: HashSet::new(),
            cursor: Vec2::NEG_ONE,
            pan: false,
            orbit: false,
            motion: Default::default(),
            window: opts.size,
            zoom_anchor: None,
            views: [None; 3],
            hud: false,
            counts: Counts::default(),
            rendered: false,
            fps: 0.,
            seconds: 0.,
            hour: opts.hour,
            speed: if gallery { 0 } else { 1 },
            resume_speed: 1,
            clean: opts.clean,
            dynamic: Batches::default(),
            banner: None,
            sound: Default::default(),
            settings: Default::default(),
            shell: Default::default(),
            tutorial: Default::default(),
        };
        if opts.pane == crate::tools::Pane::Districts {
            game.open_districts();
        }
        if opts.career {
            game.city.progress = Some(Default::default());
            if game.city.roads.edges.is_empty() {
                game.city.cash = crate::career::FUNDS;
            }
            game.advance_career();
        }
        if !opts.load {
            game.open_requested_controls(opts);
        }
        game
    }

    pub(crate) fn open_requested_controls(&mut self, opts: &Options) {
        if let Some(tool) = opts.tool {
            self.tools.choose(tool);
            if opts.blocks {
                self.tools.stroke = crate::road::Stroke::Blocks;
            }
        }
        if let Some(page) = opts.meeting {
            self.open_meeting(page);
        }
        if let Some(menu) = opts.menu {
            self.show_menu(menu);
        }
        if opts.problem {
            self.show_worst_problem();
        }
        #[cfg(feature = "households")]
        if let Some(kind) = &opts.house
            && !(opts.benchmark && opts.camera == "handoff")
        {
            self.preview_household(kind, opts);
        }
        if let Some(n) = opts.lesson {
            self.begin_tutorial();
            for _ in 1..n {
                self.next_lesson();
            }
            self.camera = self.goal;
        }
    }

    /// Put the pointer where `--point` asks, once the camera is in place.
    pub fn aim(&mut self, opts: &Options) {
        if let Some(p) = opts.point {
            self.tools.drag = opts.from;
            self.cursor = self.pixel(p, opts.size);
        }
    }

    pub fn calendar(&self) -> Calendar {
        #[cfg(feature = "households")]
        if let Some(cal) = self.life.calendar(self.city.tick) {
            return cal;
        }
        Calendar::at(self.city.tick, self.accumulator)
    }
    pub(crate) fn city_step(&mut self) {
        self.simulation.step(&mut self.city);
        // Close the ledger before combining small plots. A separate fixed
        // tick keeps the decision deterministic across saves and speeds.
        if self.city.joins_due() {
            self.join_plots();
        }
    }

    pub fn tick(&mut self, elapsed: f64) {
        self.scene.publish_growth(&self.city);
        let dt = elapsed as f32;
        self.mix_sound();
        if self.slots.modal() {
            self.animate_menu(dt);
            return;
        }
        self.autosave(dt);
        #[cfg(feature = "households")]
        if !self.life.playing() {
            self.follow_tutorial();
        }
        #[cfg(not(feature = "households"))]
        self.follow_tutorial();
        self.steer(dt);
        self.seconds += dt;
        self.climate.tick(dt);
        self.traffic.animate(dt * (self.speed as f32).sqrt());
        let prior = self.simulation.revision;
        #[cfg(feature = "households")]
        let daily = self.life.world.is_some();
        #[cfg(not(feature = "households"))]
        let daily = false;
        if daily {
            #[cfg(feature = "households")]
            self.advance_life(elapsed * self.speed as f64);
        } else {
            self.hour = (self.hour + elapsed * self.speed as f64 / HOUR).rem_euclid(24.);
            self.accumulator += elapsed * self.speed as f64 * CLOCK;
            // A one-nanosecond tolerance avoids deferring a due tick when
            // subdividing an exact duration into non-binary display intervals.
            while self.accumulator + 1e-9 >= STEP {
                self.accumulator = (self.accumulator - STEP).max(0.);
                self.city_step();
            }
        }
        if prior != self.simulation.revision {
            self.advance_career();
            self.traffic.refresh(&self.city, &self.simulation);
            if self.simulation.redeveloped.iter().any(|v| *v) {
                self.scene
                    .redevelop(&self.city, &self.land, &self.simulation.redeveloped);
                self.simulation.redeveloped.fill(false);
            }
        }
    }

    /// The HUD measures wall time between desktop redraws. A scripted jump
    /// to the end of a visit and the city's simulation clock are unrelated.
    pub(crate) fn observe_frame(&mut self, seconds: f64) {
        let dt = (seconds as f32).max(0.00001);
        let f = 1. / dt;
        if self.fps == 0. {
            self.fps = f;
        } else {
            let mean_seconds = 1. / self.fps;
            self.fps = 1. / (mean_seconds + (dt - mean_seconds) * (1. - (-3. * dt).exp()));
        }
    }

    pub(crate) fn frame_readout(&self) -> String {
        match self.fps {
            0. => "Offscreen render".into(),
            f if f < 1. => format!("{f:.2} FPS     {:.0} ms", 1000. / f),
            f => format!("{f:.0} FPS     {:.2} ms", 1000. / f),
        }
    }

    pub fn key(&mut self, k: KeyCode) {
        use KeyCode::*;
        #[cfg(feature = "households")]
        if k == F12 && self.practice.is_some() {
            let order = self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight);
            self.reset_practice(order);
            return;
        }
        if self.slots.exit != crate::save::ExitState::Playing {
            if k == Escape {
                self.slots.exit = crate::save::ExitState::Playing;
                self.keys.clear();
            }
            return;
        }
        if self.slots.award.is_some() {
            if matches!(k, Escape | Enter | NumpadEnter | Space) {
                self.dismiss_award();
            }
            return;
        }
        if let Some(session) = self.slots.meeting.as_ref() {
            if k == KeyU && session.page != crate::hud::meeting::Page::Advisor {
                self.open_meeting(crate::hud::meeting::Page::Advisor);
            } else if k == KeyC && session.page == crate::hud::meeting::Page::Advisor {
                self.open_meeting(crate::hud::meeting::Page::Taxes);
            } else if matches!(k, Escape | KeyC | KeyU) {
                self.slots.meeting = None;
                self.keys.clear();
            }
            return;
        }
        if self.slots.modal() {
            if k == Escape {
                if self.slots.replacement.is_some() {
                    self.cancel_replacement();
                } else if self.slots.draft.is_some() {
                    self.cancel_draft();
                } else {
                    self.menu_back();
                }
            }
            return;
        }
        #[cfg(feature = "households")]
        if self.household_key(k) {
            return;
        }
        match k {
            KeyU => self.open_meeting(crate::hud::meeting::Page::Advisor),
            KeyC => self.open_meeting(crate::hud::meeting::Page::Taxes),
            KeyO => self.problems.filter = self.problems.filter.next(),
            KeyL => self.survey.expanded = !self.survey.expanded,
            KeyX if ![ControlLeft, ControlRight, SuperLeft, SuperRight]
                .iter()
                .any(|k| self.keys.contains(k)) =>
            {
                let reverse = self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight);
                self.jump_to_view(self.camera.city_view(reverse));
            }
            KeyG => self.tools.grid = !self.tools.grid,
            KeyR => self.tools.choose(Tool::Road(RoadKind::Street)),
            KeyI => {
                use crate::road::interchange::Design::*;
                let next = match self.tools.current {
                    Tool::Junction(Diamond) => Overpass,
                    Tool::Junction(Overpass) => Ramps,
                    _ => Diamond,
                };
                self.tools.choose(Tool::Junction(next));
            }
            KeyZ if [ControlLeft, ControlRight, SuperLeft, SuperRight]
                .iter()
                .any(|k| self.keys.contains(k)) =>
            {
                self.undo()
            }
            KeyZ => self.tools.choose(Tool::Zone(Zone::Housing)),
            KeyB => self.tools.choose(Tool::Remove),
            KeyV => self.toggle_pane(crate::tools::Pane::Data),
            KeyF => self.toggle_pane(crate::tools::Pane::Budget),
            KeyY => self.toggle_pane(crate::tools::Pane::Trends),
            KeyJ => self.toggle_pane(crate::tools::Pane::Region),
            KeyK => self.toggle_pane(crate::tools::Pane::Climate),
            KeyH => self.toggle_pane(crate::tools::Pane::Help),
            KeyP => self.toggle_pane(crate::tools::Pane::Districts),
            KeyT => self.toggle_pane(crate::tools::Pane::Transit),
            Escape => {
                if self.tools.pane == crate::tools::Pane::Transit && self.tools.lines.back() {
                    return;
                }
                // Escape first clears what is open. From a clear view it
                // opens the menu.
                let idle = self.tools.current == Tool::Inspect
                    && self.tools.pane == crate::tools::Pane::None
                    && self.overlay == Layer::None
                    && self.tools.selected.is_none()
                    && self.problems.open.is_none();
                if idle && self.shell.interactive {
                    self.open_menu();
                    return;
                }
                self.tools.choose(Tool::Inspect);
                self.tools.pane = crate::tools::Pane::None;
                self.overlay = Layer::None;
                self.problems.open = None;
            }
            Home => self.go_home(),
            KeyM => self.toggle_region(),
            KeyN => {
                #[cfg(feature = "households")]
                if self.life.world.is_some() {
                    self.tell("Daylight follows your households’ shared clock.");
                    return;
                }
                self.hour = if (6.0..18.0).contains(&self.hour) {
                    22.
                } else {
                    14.
                }
            }
            F6 | F7 | F8 => {
                let i = if k == F6 {
                    0
                } else if k == F7 {
                    1
                } else {
                    2
                };
                let replace = self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight);
                let clear = [ControlLeft, ControlRight, SuperLeft, SuperRight]
                    .iter()
                    .any(|k| self.keys.contains(k));
                self.pin_view(i, replace, clear);
            }
            F10 => {
                let shot = if [ControlLeft, ControlRight, SuperLeft, SuperRight]
                    .iter()
                    .any(|k| self.keys.contains(k))
                {
                    Shot::City4K
                } else if self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight) {
                    Shot::Play
                } else {
                    Shot::Clean
                };
                self.request_photo(shot);
            }
            F5 => self.save(),
            F9 => self.load(self.keys.contains(&ShiftLeft) || self.keys.contains(&ShiftRight)),
            F3 => self.hud = !self.hud,
            F2 => {
                self.clean = !self.clean;
                self.tools.cancel();
                self.tools.blocks.clear();
            }
            Space => self.set_speed(if self.speed == 0 {
                self.resume_speed
            } else {
                0
            }),
            Digit1 => self.set_speed(1),
            Digit2 => self.set_speed(3),
            Digit3 => self.set_speed(8),
            _ => {}
        }
    }

    /// Restore the framing exactly, even during an orbit or a wheel zoom.
    /// Leave the clock, weather, selected tool and data layer untouched.
    pub(crate) fn jump_to_view(&mut self, camera: Camera) {
        self.tools.cancel();
        self.pan = false;
        self.orbit = false;
        self.zoom_anchor = None;
        self.deck_contact = None;
        self.motion.halt();
        self.goal = camera;
        self.camera = camera;
    }

    pub(crate) fn pin_view(&mut self, i: usize, replace: bool, clear: bool) {
        let label = ["F6", "F7", "F8"][i];
        if clear {
            self.deck_pins[i] = None;
            if self.views[i].take().is_some() {
                self.tell(format!("Removed view   ·   {label}"));
            }
        } else if !replace && let Some(camera) = self.views[i] {
            self.jump_to_view(camera);
            self.deck_contact = self.deck_pins[i].map(crate::camera::Contact::restore);
            self.tell(format!("View {label}   ·   Shift+{label} to replace"));
        } else {
            self.views[i] = Some(self.camera);
            self.deck_pins[i] = self.deck_contact.and_then(crate::camera::Contact::saved);
            self.tell(format!(
                "View pinned   ·   {label} to return   ·   F5 to save city"
            ));
        }
    }

    pub fn reset_resume_speed(&mut self) {
        self.resume_speed = self.speed.max(1);
    }
    pub fn cancel_draft(&mut self) {
        self.slots.draft = None;
        self.pan = false;
        self.orbit = false;
        self.keys.clear();
    }
    pub fn set_speed(&mut self, speed: u8) {
        if self.speed > 0 {
            self.resume_speed = self.speed;
        }
        self.speed = speed;
    }
    pub fn motion(&mut self, pos: Vec2, size: [u32; 2]) {
        self.motion_scaled(pos, size, 1.);
    }

    pub(crate) fn lose_pointer(&mut self) {
        self.cursor = Vec2::NEG_ONE;
        self.zoom_anchor = None;
        self.motion.halt();
        self.pan = false;
        self.orbit = false;
        self.tools.drag = None;
        self.tools.feedback = None;
    }

    pub(crate) fn motion_scaled(&mut self, pos: Vec2, size: [u32; 2], native: f32) {
        let previous = std::mem::replace(&mut self.cursor, pos);
        if !self.in_window(size) {
            self.lose_pointer();
            return;
        }
        if previous != pos {
            self.zoom_anchor = None;
        }
        if previous == Vec2::NEG_ONE || self.slots.modal() {
            return;
        }
        if self.pan {
            self.drag_map(previous, pos, size);
        }
        if self.orbit {
            self.swing_view((pos - previous) / native);
        }
    }

    /// Where a point on the ground appears in the window.
    pub(crate) fn pixel(&self, p: Vec2, size: [u32; 2]) -> Vec2 {
        let at = self.view(size).vp.project_point3(self.land.ground(p));
        (at.truncate() * vec2(0.5, -0.5) + 0.5) * vec2(size[0] as f32, size[1] as f32)
    }

    fn in_window(&self, size: [u32; 2]) -> bool {
        self.cursor.min_element() >= 0.
            && self.cursor.x < size[0] as f32
            && self.cursor.y < size[1] as f32
    }

    pub(crate) fn world_pointer(&self, size: [u32; 2]) -> bool {
        #[cfg(feature = "households")]
        if self.life.arriving {
            return false;
        }
        self.in_window(size)
            && !self.slots.modal()
            && (self.clean || !self.tools.blocks_world(self.cursor))
    }

    pub fn cursor_world(&self, size: [u32; 2]) -> Option<Vec2> {
        if !self.in_window(size) {
            return None;
        }
        #[cfg(feature = "households")]
        if self.life.playing() {
            return self.house_ground(size);
        }
        self.view(size).pick(
            self.cursor / vec2(size[0] as f32, size[1] as f32),
            &self.land,
        )
    }

    pub fn zoom(&mut self, amount: f32, size: [u32; 2]) {
        if !self.world_pointer(size) || !amount.is_finite() || amount == 0. {
            return;
        }
        // Keep the original hit while easing over hills. A fresh ray on
        // every wheel event walks down the slope as the focus height changes.
        let anchor = self.zoom_anchor.take().filter(|(goal, _)| {
            amount > 0. && *goal == self.goal && self.camera.distance > goal.distance
        });
        let previous = self.goal;
        let before = previous.distance;
        let speed = self.settings.zoom_speed as f32 / 100.;
        self.goal.distance *= (-amount * 0.17 * speed).exp();
        self.goal.clamp();
        self.motion.halt();
        self.tutorial.note(crate::tutorial::Act::Zoomed);
        if self.goal.distance != before
            && let Some(hit) = anchor.map(|(_, p)| p).or_else(|| self.cursor_world(size))
        {
            if anchor.is_some()
                || (amount > 0. && self.camera.distance >= 350. && self.camera.pitch >= 0.25)
            {
                self.goal.focus += (hit - self.goal.focus) * (1. - self.goal.distance / before);
                self.goal = self.goal.anchor_terrain(self, size, self.cursor, hit);
                self.zoom_anchor = Some((self.goal, hit));
            } else {
                // At street level the center ray hits ground far beyond the
                // elevated pivot. Zoom about the pivot instead. Use the same
                // bounded plane for zooming out to avoid amplifying hit error.
                // The lens can change within this scroll event. Measure
                // both offsets with their own zoom and field of view.
                let anchor = |c: Camera| c.grip(self, self.cursor, size) * c.distance;
                self.goal.pan(anchor(previous) - anchor(self.goal));
            }
        }
    }

    pub(crate) fn request_photo(&mut self, shot: Shot) {
        if !self.photos.request(&self.slots.path(), shot) {
            self.tell("Still saving the last screenshot");
        }
    }

    fn draw_traffic(&mut self, view: &crate::camera::View) {
        self.dynamic.clear();
        self.traffic.draw(view, &mut self.dynamic);
        self.simulation
            .region
            .signs(&self.city, &self.land, view, &mut self.dynamic);
        #[cfg(feature = "households")]
        self.life.draw(
            &self.land,
            view,
            &mut self.dynamic,
            self.seconds,
            self.speed,
            self.clean || self.photos.include_hud() == Some(false),
        );
    }

    pub fn draw(
        &mut self,
        renderer: &mut Renderer,
        ctx: &egui::Context,
        mut raw: egui::RawInput,
        capture: Option<&Path>,
    ) -> egui::PlatformOutput {
        let size = renderer.size;
        self.window = size;
        if let Some(result) = self.photos.finish(false) {
            match result {
                Ok(path) => {
                    println!("Screenshot saved to {}", path.display());
                    self.tell(format!(
                        "Saved to Screenshots / {}",
                        path.file_name().unwrap().to_string_lossy()
                    ));
                }
                Err(e) => self.file_error(format!("Could not save screenshot   ·   {e}")),
            }
        }
        raw.screen_rect.get_or_insert_with(|| {
            let scale = crate::hud::fit(ctx, size, 1.);
            egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(size[0] as f32, size[1] as f32) / scale,
            )
        });
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::unique(crate::hud::INTERFACE),
                self.settings.interface as f32 / 100.,
            )
        });
        let clicked = raw.events.iter().any(|e| {
            matches!(
                e,
                egui::Event::PointerButton {
                    pressed: true,
                    button: egui::PointerButton::Primary,
                    ..
                }
            )
        });
        if clicked && self.tools.blocks_world(self.cursor) {
            self.sound.play(crate::sound::Cue::Click);
        }
        self.sync_trace();
        #[cfg(feature = "households")]
        {
            self.life.prepare_entry(ctx);
            self.life.start_mirror(renderer);
        }
        let mut out = ctx.run_ui(raw, |ui| {
            self.survey.prepare(ui, &self.land);
            if !self.clean || self.slots.modal() {
                self.interface(ui);
            }
            // A mouse command may have changed the address during this
            // interface pass. Cover the very first frame of a cold visit too.
            #[cfg(feature = "households")]
            if self.life.arriving && !self.slots.modal() {
                self.arrival_screen(ui);
            }
        });
        #[cfg(feature = "households")]
        self.life.send_mirror(renderer);
        self.sync_trace();
        if std::mem::take(&mut self.fresh_land) {
            renderer.set_land(&self.land);
        }
        self.scene.refresh_styles(
            &self.city,
            &self.land,
            capture.is_some() || self.photos.shot().is_some(),
        );
        #[cfg(feature = "households")]
        if self
            .life
            .fit_street(&mut self.scene, &self.city, &self.land)
        {
            renderer.discard_samples();
        }
        if self.photos.shot() == Some(Shot::City4K) {
            let view = self.view(UHD);
            self.draw_traffic(&view);
            renderer.city_photo(Frame {
                view: &view,
                land: &self.land,
                scene: &self.scene,
                city: &self.city,
                simulation: &self.simulation,
                dynamic: &self.dynamic,
                seconds: self.seconds,
                traffic_time: self.traffic.clock.rem_euclid(20.),
                hour: self.hour as f32,
                climate: self.climate.conditions(self.land.seed, self.calendar()),
                overlay: Layer::None,
                grid: false,
                sheets: &[],
                gui: None,
                capture: None,
                photos: &mut self.photos,
            });
        }
        let photo = self.photos.include_hud();
        let platform = std::mem::take(&mut out.platform_output);
        let view = self.tracked_view(size);
        let planning = self.district_map();
        let overlay = if planning {
            Layer::Traffic
        } else if self.tools.pane == crate::tools::Pane::Districts {
            Layer::None
        } else {
            self.overlay
        };
        if overlay == Layer::None {
            self.draw_traffic(&view);
        } else {
            self.dynamic.clear();
        }
        #[cfg(feature = "households")]
        let household = self.life.playing();
        #[cfg(not(feature = "households"))]
        let household = false;
        if !household && photo != Some(false) && !self.slots.modal() {
            self.preview(size);
            self.show_advice();
            if !self.clean {
                self.highlight_problems();
            }
        }
        if planning {
            // A regular field is never uploaded for None. Reuse this key for
            // the static planning map so live census ticks cost no transfers.
            let key = (
                Layer::None,
                self.tools.planner.selected.map_or(0, |n| n as u64 + 1),
            );
            if self.uploaded != Some(key) {
                renderer.set_field(&self.district_pixels());
                self.uploaded = Some(key);
            }
        } else if overlay != Layer::None
            && self.uploaded != Some((self.overlay, self.simulation.revision))
        {
            let pixels = if let Some(q) = &self.tools.trace {
                crate::overlay::commutes(&self.city, &q.trips, q.peak)
            } else {
                self.overlay.pixels(&self.city, &self.simulation)
            };
            renderer.set_field(&pixels);
            self.uploaded = Some((self.overlay, self.simulation.revision));
        }
        let stats = renderer.frame(Frame {
            view: &view,
            land: &self.land,
            scene: &self.scene,
            city: &self.city,
            simulation: &self.simulation,
            dynamic: &self.dynamic,
            seconds: self.seconds,
            traffic_time: self.traffic.clock.rem_euclid(20.),
            hour: self.hour as f32,
            climate: if overlay == Layer::None {
                self.climate.conditions(self.land.seed, self.calendar())
            } else {
                // Preserve the contrast and legend colours of all planning maps.
                crate::climate::Weather::Clear.conditions()
            },
            overlay,
            // A zoning preview has its own street-aligned parcel boundaries.
            // The construction grid can run across them at any angle.
            grid: photo != Some(false)
                && self.building()
                && !matches!(self.tools.current, Tool::Zone(_) | Tool::Unzone),
            sheets: if photo == Some(false) || self.slots.modal() {
                &[]
            } else {
                &self.tools.ground.sheets
            },
            gui: Some((ctx, out)),
            capture,
            photos: &mut self.photos,
        });
        self.rendered = stats.is_some();
        if let Some(s) = stats {
            self.counts = s;
        }
        platform
    }
}
