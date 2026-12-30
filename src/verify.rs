//! Repeatable end-to-end input replay on the real GPU renderer. Only the
//! spectator camera and elapsed time are scripted outside the normal UI.
pub mod council;
#[cfg(test)]
mod decade;
pub mod expansion;
#[cfg(test)]
mod interchange;
pub mod package;
mod pixels;
#[cfg(feature = "households")]
pub(crate) use pixels::read_rgba;

use crate::{
    camera::Camera,
    city::{Service, Zone},
    game::{Game, Options},
    land::DEFAULT_SEED,
    overlay::{LAYERS, Layer},
    play::{self, Action},
    render::Renderer,
    simulation::MONTH,
    tools::Tool,
};
use egui::{Event, PointerButton, Pos2, RawInput};
use glam::{Vec2, Vec3Swizzles, vec2};
use std::{
    fs,
    path::{Path, PathBuf},
};
use winit::keyboard::KeyCode;

const SIZE: [u32; 2] = [1366, 768];
const RES: Vec2 = vec2(SIZE[0] as f32, SIZE[1] as f32);

// Claim the whole slot namespace atomically. A prior replay (or a player's
// checkpoint.annex, second slot or backup) must never be opened for writing.
pub(crate) fn fresh_save_dir(folder: &Path) -> PathBuf {
    let mut n = 1;
    loop {
        let path = folder.join(format!("saves-{n}"));
        match fs::create_dir(&path) {
            Ok(()) => return path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => panic!("Cannot create {}: {e}", path.display()),
        }
    }
}

struct Session {
    game: Game,
    gpu: Renderer,
    ctx: egui::Context,
    folder: PathBuf,
    saves: PathBuf,
    frames: u64,
    gestures: usize,
    log: Vec<serde_json::Value>,
}
impl Session {
    fn new(opts: Options, folder: PathBuf) -> Self {
        Self::start(opts, folder, play::Start::Empty)
    }

    fn start(mut opts: Options, folder: PathBuf, preset: play::Start) -> Self {
        fs::create_dir_all(&folder).expect("test evidence directory");
        opts.seed = DEFAULT_SEED;
        opts.setup = false;
        opts.district_demo = false;
        opts.distance = None;
        opts.terrain = crate::land::Terrain::Basin;
        opts.minimap = false;
        opts.hour = 14.5;
        opts.size = SIZE;
        opts.clean = false;
        opts.camera = "start".into();
        opts.preset = preset;
        opts.meeting = None;
        opts.problem = false;
        opts.tool = None;
        opts.menu = None;
        opts.lesson = None;
        opts.layer = Layer::None;
        opts.pane = Default::default();
        let saves = fresh_save_dir(&folder);
        opts.save_path = Some(saves.join("checkpoint.annex"));
        opts.load = false;
        let game = Game::new(&opts);
        let gpu = pollster::block_on(Renderer::new(None, SIZE, &game.land, false));
        Self {
            game,
            gpu,
            ctx: Default::default(),
            folder,
            saves,
            frames: 0,
            gestures: 0,
            log: Vec::new(),
        }
    }
    fn draw(&mut self, events: Vec<Event>, capture: Option<&Path>) {
        let raw = RawInput {
            events,
            time: Some(self.frames as f64 / 60.),
            ..Default::default()
        };
        self.game.draw(&mut self.gpu, &self.ctx, raw, capture);
        assert!(self.game.rendered);
        self.frames += 1;
    }
    fn frame(&mut self) {
        self.draw(Vec::new(), None);
    }
    fn record(&mut self, name: &str) {
        for _ in 0..12 {
            self.frame();
        }
        let path = self.folder.join(format!("{name}.png"));
        self.draw(vec![], Some(&path));
        let s = &self.game.simulation.stats;
        let city = &self.game.city;
        let mut stages = [0; 4];
        for lot in &city.lots {
            stages[lot.stage as usize] += 1;
        }
        let entry = serde_json::json!({
            "state":name,"month":city.tick/MONTH,"treasury":city.cash,
            "net":s.ledger.net(),"residents":s.population(),"jobs":s.jobs(),
            "developed":s.developed,"zoned":city.lots.len(),"stages":stages,
            "facilities":city.sites.len(),"unmet":s.unmet,
            "peak_traffic":s.peak_traffic,"road_segments":city.roads.edges.len(),
            "camera_distance":self.game.camera.distance,"overlay":self.game.overlay.name(),
        });
        println!(
            "{name}   month {}   {} residents   {} buildings   cash {}",
            city.tick / MONTH,
            s.population(),
            s.developed,
            city.cash
        );
        self.log.push(entry);
    }
    fn checkpoint(&mut self, slot: u8, save: impl FnOnce(&mut Self)) -> serde_json::Value {
        assert_eq!(self.game.slots.current, slot);
        let path = self.game.slots.path();
        assert_eq!(path.parent(), Some(self.saves.as_path()));
        assert!(!path.try_exists().unwrap(), "Slot {slot} already exists");
        save(self);
        let file = fs::metadata(&path).unwrap_or_else(|err| {
            panic!(
                "Slot {slot} was not written: {err} ({})",
                self.game.tools.message
            )
        });
        assert!(file.is_file() && file.len() > 0, "Empty slot {slot}");
        serde_json::json!({
            "slot":slot,"path":path.strip_prefix(&self.folder).unwrap(),"bytes":file.len()
        })
    }
    fn key(&mut self, k: KeyCode) {
        self.game.keys.insert(k);
        self.game.key(k);
        self.game.keys.remove(&k);
        self.frame();
    }
    fn cursor(&mut self, pos: Vec2) {
        assert!(
            pos.min_element() >= 0. && (pos - RES).max_element() < 0.,
            "offscreen {pos}"
        );
        self.game.motion(pos, SIZE);
        self.draw(vec![Event::PointerMoved(Pos2::new(pos.x, pos.y))], None);
    }
    fn button(&mut self, pressed: bool) {
        let p = self.game.cursor;
        self.game.mouse(pressed, SIZE);
        self.draw(
            vec![Event::PointerButton {
                pos: Pos2::new(p.x, p.y),
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }],
            None,
        );
    }
    fn click(&mut self, x: f32, y: f32) {
        self.cursor(vec2(x, y));
        self.button(true);
        self.button(false);
        self.frame();
    }
    fn crossing(&mut self) {
        use crate::road::{RoadKind, Stroke};
        let survey = Camera {
            focus: vec2(832., 0.),
            pitch: 1.53,
            yaw: 0.,
            distance: 2210.,
        };
        self.frame_view(survey);
        let shore = vec2(1664., 0.);
        self.action(
            Action::Road(Vec2::ZERO, shore, RoadKind::Highway, Stroke::Line),
            Some("12-crossing"),
        );
        let end = vec2(1904., 288.);
        let mid = vec2(1664., 259.);
        self.top(vec2(1510., -169.));
        self.toolbar(1);
        self.on(self.game.tools.tray.card(0));
        self.on(self.game.tools.tray.shape(1));
        let n = self.game.city.roads.edges.len();
        self.drag(shore, end, None);
        assert!(self.game.tools.curve.is_some());
        self.drag(mid, mid, Some("13-bend"));
        assert!(
            self.game.city.roads.edges.len() > n + 3,
            "{}",
            self.game.tools.message
        );
        self.top(vec2(1840., 0.));
        let out = vec2(2400., 288.);
        self.action(Action::Road(end, out, RoadKind::Street, Stroke::Line), None);
        self.action(Action::Place(end + vec2(34., 29.), Service::Power), None);
        self.action(Action::Place(end + vec2(82., 23.), Service::Water), None);
        self.action(
            Action::Zone(end - vec2(0., 85.), out + vec2(0., 85.), Zone::Farm, 2),
            None,
        );
        assert_eq!(self.game.simulation.network.components, 1);
        self.key(KeyCode::Escape);
        self.run_months(4);
        assert!(
            self.game
                .city
                .lots
                .iter()
                .any(|l| l.zone == Zone::Farm && l.occupied > 0)
        );
        self.frame_view(Camera {
            focus: vec2(2100., 240.),
            distance: 479.,
            pitch: 0.68,
            yaw: -0.46,
        });
        self.record("14-fields");
        self.frame_view(Camera {
            focus: vec2(790., 0.),
            distance: 555.,
            pitch: 0.43,
            yaw: 0.87,
        });
        self.record("15-river");
    }
    fn top(&mut self, corner: Vec2) {
        self.frame_view(Camera {
            focus: corner + vec2(320., 408.),
            pitch: 1.54,
            yaw: 0.,
            distance: 1280.,
        });
    }
    fn frame_view(&mut self, cam: Camera) {
        self.game.goal = cam;
        for _ in 0..12 {
            self.game.tick(0.1);
            self.frame();
        }
        assert_eq!(self.game.speed, 0);
    }
    fn project(&self, p: Vec2) -> Vec2 {
        let v = self.game.view(SIZE);
        let ndc = v.vp.project_point3(self.game.land.ground(p));
        let screen = (ndc.xy() * vec2(0.5, -0.5) + 0.5) * RES;
        assert!(
            !self.game.tools.blocks_world(screen),
            "panel occludes {p} at {screen}"
        );
        screen
    }
    fn drag(&mut self, a: Vec2, b: Vec2, shot: Option<&str>) {
        self.cursor(self.project(a));
        self.button(true);
        self.cursor(self.project(b));
        if let Some(name) = shot {
            self.record(name);
        }
        self.button(false);
        self.gestures += 1;
    }
    /// Click a control in the dock by the name on it.
    fn press(&mut self, name: &str) {
        use crate::hud::dock::{OFFICES, office, spot};
        if let Some(i) = OFFICES.iter().position(|o| *o == name) {
            if self.game.tools.pane != crate::tools::Pane::City {
                self.press("City");
            }
            return self.on(office(self.game.tools.desk, i));
        }
        let at = spot(name);
        self.click(at.x, at.y);
    }
    /// Click inside the open panel, in the units of `Tools::pane_point`.
    fn pane(&mut self, x: f32, y: f32) {
        let at = self.game.tools.pane_point(x, y);
        self.click(at.x, at.y);
    }
    /// Click a row of the advisor.
    fn advice(&mut self, row: usize) {
        let at = crate::hud::dock::advice(row).center();
        self.click(at.x, at.y);
    }
    fn on(&mut self, control: egui::Rect) {
        let at = control.center();
        self.click(at.x, at.y);
    }
    fn toolbar(&mut self, tab: u32) {
        let open = match self.game.tools.current {
            Tool::Road(_) | Tool::Junction(_) => 1,
            Tool::Zone(_) | Tool::Unzone => 2,
            Tool::Place(k) if k.index() < 3 => 3,
            Tool::Place(k) if k.index() < 8 => 4,
            Tool::Place(_) => 5,
            Tool::Remove => 6,
            Tool::Inspect => 0,
        };
        // A second click on the open category would close it.
        if open != tab || tab == 0 {
            self.press(crate::hud::dock::TOOLS[tab as usize]);
        }
    }
    fn action(&mut self, action: Action, shot: Option<&str>) {
        let (tool, a, b) = match action {
            Action::Road(a, b, kind, stroke) => {
                self.toolbar(1);
                self.on(self.game.tools.tray.card(kind as usize));
                self.on(self.game.tools.tray.shape(stroke as usize));
                assert_eq!(self.game.tools.stroke, stroke);
                (Tool::Road(kind), a, b)
            }
            Action::Place(p, k) => {
                let i = k.index();
                let (tab, j) = if i < 3 {
                    (3, i)
                } else if i < 8 {
                    (4, i - 3)
                } else {
                    (5, i - 8)
                };
                self.toolbar(tab);
                self.on(self.game.tools.tray.card(j));
                (Tool::Place(k), p, p)
            }
            Action::Zone(a, b, z, d) => {
                self.toolbar(2);
                self.on(self.game.tools.tray.card(z.index()));
                self.on(self.game.tools.tray.level(d as usize - 1));
                assert_eq!(self.game.tools.density, d);
                (Tool::Zone(z), a, b)
            }
        };
        assert_eq!(self.game.tools.current, tool);
        let before = (
            self.game.city.cash,
            self.game.city.lots.len(),
            self.game.city.sites.len(),
        );
        self.drag(a, b, shot);
        let changed = match action {
            Action::Road(..) => self.game.city.cash < before.0,
            Action::Place(..) => self.game.city.sites.len() == before.2 + 1,
            Action::Zone(..) => self.game.city.lots.len() > before.1,
        };
        assert!(changed, "{action:?} failed: {}", self.game.tools.message);
    }
    fn run_months(&mut self, n: u64) {
        self.key(KeyCode::Digit3);
        // Each presented simulation step advances exactly two 100 ms ticks.
        for _ in 0..n * MONTH / 2 {
            self.game.tick(0.025 / crate::game::CLOCK);
            self.frame();
        }
        self.key(KeyCode::Space);
    }
    fn power_interruption(&mut self) -> serde_json::Value {
        let before = self.game.city.clone();
        let plant = before
            .sites
            .iter()
            .find(|s| s.kind == Service::Power)
            .unwrap()
            .parcel
            .pos;
        // The alert picks its own worst neighbourhood. Aim at the plant.
        let overview = Camera {
            focus: plant,
            ..self.game.camera
        };
        self.frame_view(overview);
        // Hold the same view of residential windows, facing away from the
        // plant. Only the occupancy and power of each lot controls its light.
        let residential = Camera {
            focus: vec2(-473., -382.),
            pitch: 0.27,
            yaw: 0.57,
            distance: 85.,
        };
        // The slower calendar can reach this checkpoint after sundown.
        // Pick the same hour at both clock speeds with the player's toggle.
        if !(6.0..18.).contains(&self.game.hour) {
            self.key(KeyCode::KeyN);
        }
        self.key(KeyCode::KeyN);
        assert_eq!(self.game.hour, 22.);
        for (i, name) in ["07-lit", "07-blackout", "07-reconnected"]
            .into_iter()
            .enumerate()
        {
            if i == 1 {
                self.toolbar(6);
                self.drag(plant, plant, None);
                assert_eq!(self.game.simulation.stats.unmet[0], before.lots.len());
            } else if i == 2 {
                self.toolbar(7);
                assert_eq!(self.game.city, before);
            }
            self.key(KeyCode::Escape);
            self.key(KeyCode::F2);
            self.frame_view(residential);
            self.record(name);
            self.key(KeyCode::F2);
            self.frame_view(overview);
        }
        self.key(KeyCode::KeyN);
        self.window_pixels()
    }
    fn district(&mut self, n: usize) {
        let (x, z) = play::DISTRICTS[n];
        let corner = vec2((x * 640) as f32, (z * 576) as f32);
        self.top(corner);
        for (i, action) in play::draft(corner, n).into_iter().enumerate() {
            let shot = match (n, i) {
                (0, 0) => Some("01-streets"),
                (0, 7) => Some("02-service"),
                (0, 15) => Some("03-frontages"),
                _ => None,
            };
            self.action(action, shot);
            if i == 0 {
                let roads = &self.game.city.roads;
                assert!(roads.nodes.contains(&corner));
                assert!(roads.nodes.contains(&(corner + vec2(640., 576.))));
                assert!(roads.degrees().contains(&4));
            }
        }
        self.key(KeyCode::Escape);
        assert_eq!(self.game.simulation.network.components, 1);
    }
}

pub fn run(opts: Options) {
    let folder = std::env::args_os()
        .skip_while(|a| a != "--evidence")
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts/playtest"));
    let mut s = Session::new(opts, folder);
    s.frame();
    s.key(KeyCode::Space);
    s.record("00-empty");
    s.district(0);
    assert!(s.game.city.lots.iter().all(|l| l.stage == 0));
    s.run_months(1);
    assert!((500..=2000).contains(&s.game.simulation.stats.population()));
    assert!(s.game.simulation.stats.ledger.net() < 0);
    s.record("04-settlement");
    let tower = s
        .game
        .city
        .sites
        .iter()
        .find(|s| s.kind == Service::Water)
        .unwrap()
        .parcel
        .pos;
    s.toolbar(6);
    s.drag(tower, tower, None);
    assert_eq!(s.game.simulation.stats.unmet[1], s.game.city.lots.len());
    s.advice(0);
    assert_eq!(s.game.overlay, Layer::Water);
    assert_eq!(s.game.tools.current, Tool::Place(Service::Water));
    assert!(s.game.tools.problem.is_some());
    s.record("05-outage-alert");
    // The alert pins a problem parcel and covers several neighbours. Select
    // Water manually to dismiss the pin before sampling every lot centre.
    s.pane(1138., 222.);
    assert!(s.game.tools.problem.is_none());
    assert_eq!(s.game.tools.current, Tool::Inspect);
    s.record("05-outage");
    let red = s.water_pixels("05-outage", false);
    s.key(KeyCode::Escape);
    s.toolbar(7);
    assert_eq!(s.game.simulation.stats.unmet[1], 0);
    s.toolbar(6);
    assert_eq!(s.game.tools.current, Tool::Remove);
    s.press("Info views");
    s.pane(1138., 222.);
    assert_eq!(s.game.tools.current, Tool::Inspect);
    s.record("05-resupplied");
    let green = s.water_pixels("05-resupplied", true);
    s.key(KeyCode::Escape);
    // Change the residential levy through the actual budget panel.
    s.press("Budget");
    s.pane(1318., 152.);
    assert_eq!(s.game.city.taxes, [10, 9, 9]);
    s.record("06-budget");
    s.pane(1221., 152.);
    assert_eq!(s.game.city.taxes, [9; 3]);
    s.key(KeyCode::Escape);
    s.run_months(4);
    assert!(s.game.simulation.stats.ledger.net() > 0);
    assert!(
        s.game
            .city
            .lots
            .iter()
            .any(|l| l.stage == 2 && l.wealth > 1)
    );
    s.record("07-recovery");
    let windows = s.power_interruption();
    for n in 1..4 {
        for _ in 0..60 {
            if s.game.city.cash >= 130000 {
                break;
            }
            s.run_months(1);
        }
        assert!(s.game.city.cash >= 130000);
        s.district(n);
        s.run_months(3);
    }
    assert!(s.game.simulation.stats.population() >= 25_000);
    assert!(
        s.game
            .city
            .lots
            .iter()
            .any(|l| l.stage == 3 && l.zone == Zone::Housing)
    );
    assert!(s.game.simulation.network.transit.iter().any(|x| *x > 0.34));
    s.frame_view(Camera {
        focus: vec2(-675., -12.),
        pitch: 0.77,
        yaw: 0.72,
        distance: 1850.,
    });
    if !(8.0..16.).contains(&s.game.hour) {
        s.key(KeyCode::KeyN);
    }
    if !(6.0..18.).contains(&s.game.hour) {
        s.key(KeyCode::KeyN);
    }
    s.record("08-districts");
    // Fit all four districts between the HUD panels. Looking down keeps the
    // ground projections on their parcels even in high-rise neighbourhoods.
    let districts = s.game.camera;
    s.frame_view(Camera {
        focus: vec2(-640., 0.),
        pitch: 1.565,
        yaw: 0.,
        distance: 2100.,
    });
    let mut map_pixels = Vec::new();
    s.press("Info views");
    // Start on a coloured map so the first button (Natural) has to turn it off.
    s.pane(1271., 154.);
    assert_eq!(s.game.overlay, Layer::Zoning);
    for (i, layer) in LAYERS.into_iter().enumerate() {
        s.pane(1138. + (i % 2) as f32 * 133., 154. + (i / 2) as f32 * 31.);
        assert_eq!(s.game.overlay, layer);
        assert_eq!(s.game.tools.current, Tool::Inspect);
        if layer != Layer::None {
            assert_eq!(s.game.uploaded, Some((layer, s.game.simulation.revision)));
            let name = format!("09-{}", layer.name().replace(' ', "-").to_lowercase());
            // Sample the map colours without problem markers above them.
            let filter = std::mem::replace(
                &mut s.game.problems.filter,
                crate::hud::problems::Filter::Off,
            );
            s.record(&name);
            map_pixels.push(s.map_pixels(&name));
            s.game.problems.filter = filter;
        }
    }
    s.frame_view(districts);
    let first = s.checkpoint(1, |s| s.key(KeyCode::F5));
    let city = s.game.city.clone();
    let camera = s.game.camera;
    let hour = s.game.hour;
    s.key(KeyCode::Escape);
    s.top(vec2(-640., -576.));
    s.toolbar(6);
    let lost = city.lots[2].parcel.pos;
    s.drag(lost, lost, None);
    assert!(s.game.city.lots.len() < city.lots.len());
    s.key(KeyCode::F9);
    assert!(s.game.slots.replacement.is_some());
    assert!(s.game.city.lots.len() < city.lots.len());
    s.record("10-load-confirmation");
    s.click(534., 440.);
    assert!(s.game.slots.replacement.is_none());
    assert!(s.game.city.lots.len() < city.lots.len());
    s.key(KeyCode::F9);
    s.frame();
    s.click(805., 440.);
    assert!(
        s.game.city == city,
        "save mismatch: {}",
        s.game.tools.message
    );
    assert_eq!(s.game.camera.focus, camera.focus);
    assert_eq!(s.game.camera.distance, camera.distance);
    assert_eq!(s.game.camera.pitch, camera.pitch);
    assert_eq!(s.game.camera.yaw, camera.yaw);
    assert_eq!(s.game.hour, hour);
    assert_eq!(s.game.speed, 0);
    assert_eq!(s.game.overlay, *LAYERS.last().unwrap());
    s.record("10-restored");
    s.key(KeyCode::Escape);
    s.run_months(1);
    assert_eq!(s.game.city.tick, city.tick + MONTH);
    s.record("11-continued");
    s.crossing();
    s.game.request_close();
    assert_eq!(s.game.slots.exit, crate::save::ExitState::Confirm(None));
    s.record("16-exit");
    s.click(511., 446.);
    assert_eq!(s.game.slots.exit, crate::save::ExitState::Playing);
    let last_city = s.game.city.clone();
    s.game.request_close();
    s.frame();
    s.click(487., 392.);
    let second = s.checkpoint(2, |s| s.click(838., 446.));
    assert_eq!(s.game.slots.exit, crate::save::ExitState::Ready);
    s.game.restore(false).expect("load the second slot");
    assert_eq!(last_city, s.game.city);
    let slot_one = s.saves.join("checkpoint.annex");
    let slot_two = s.game.slots.path();
    let city_one = fs::read(&slot_one).unwrap();
    let city_two = fs::read(&slot_two).unwrap();
    s.key(KeyCode::Escape);
    s.game.slots.current = 1;
    assert_eq!(s.game.slots.current, 1);
    s.key(KeyCode::F5);
    assert!(matches!(
        s.game.slots.replacement,
        Some(crate::save::Replacement::Overwrite { .. })
    ));
    s.frame();
    for pressed in [true, false] {
        s.draw(
            vec![Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            None,
        );
    }
    s.record("17-replace-slot");
    s.click(534., 440.);
    assert!(!s.game.slots.modal());
    assert_eq!(fs::read(slot_one).unwrap(), city_one);
    assert_eq!(fs::read(slot_two).unwrap(), city_two);
    assert_eq!(last_city, s.game.city);
    s.gpu.wait();
    let result = serde_json::json!({
        "renderer":s.gpu.adapter_name,"seed":s.game.land.seed,"resolution":SIZE,
        "gestures":s.gestures,"rendered_frames":s.frames,
        "verified_data_modes":LAYERS.len(),"checkpoints":s.log,
        "map_pixels":map_pixels,"saves":[first,second],"power_recovery_pixels":windows,
        "water_overlay_pixels":{"red_after_outage":red,"green_after_undo":green},
        "canceled_overwrite_preserved_both_slots":true,
    });
    fs::write(
        s.folder.join("playtest.json"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .expect("playthrough log");
    println!(
        "Verified {} rendered frames, {} map gestures, {} data modes, outage, recovery and save continuation.",
        s.frames,
        s.gestures,
        LAYERS.len()
    );
}

#[test]
fn repeated_runs_claim_distinct_save_directories() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("annex-verify-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let first = fresh_save_dir(&root);
    let second = fresh_save_dir(&root);
    assert_ne!(first, second);
    // Only empty directories created by this test can be removed.
    fs::remove_dir(first).unwrap();
    fs::remove_dir(second).unwrap();
    fs::remove_dir(root).unwrap();
}
