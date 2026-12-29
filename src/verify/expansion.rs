//! GPU and input replay for district planning, architecture and the Alder
//! Bend sample. Keep captures reproducible, and never open a player's slot.
mod connections;
mod crossroads;
use super::*;
use crate::{architecture::Style, district::BrushMode, tools::Pane};
use serde_json::{Value, json};

fn visual_delta(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .filter(|(x, y)| (0..3).any(|k| x[k].abs_diff(y[k]) > 24))
        .count()
}

impl Session {
    fn alder(&mut self) {
        self.frame();
        self.advice(1);
        assert_eq!(
            self.game.slots.draft.as_ref().unwrap().start,
            play::Start::Crossroads
        );
        self.record("00-crossroads-preview");
        self.click(585., 573.);
        self.record("00-crossroads-map");
        self.click(409., 573.);
        self.key(KeyCode::Escape);
        assert!(!self.game.slots.modal());
        self.press("Help");
        self.pane(1205., 494.);
        assert!(self.game.slots.draft.is_some());
        self.click(924., 241.);
        self.click(872., 406.);
        assert_eq!(
            self.game.slots.draft.as_ref().unwrap().start,
            play::Start::Alder
        );
        self.record("00-sample-picker");
        self.click(918., 568.);
        assert!(!self.game.slots.modal());
        assert_eq!(self.game.speed, 0);
        assert!(self.game.simulation.stats.population() >= 60_000);
        assert!(self.game.city.districts.valid());
        self.record("01-alder-bend");
        self.key(KeyCode::F6);
        assert_eq!(self.game.views[0], Some(self.game.camera));
    }
    fn clean_view(&mut self, name: &str) -> Vec<u8> {
        assert!(!self.game.clean);
        self.key(KeyCode::F2);
        self.gpu.reset_view();
        self.record(name);
        let out = self.gpu.rgba();
        self.key(KeyCode::F2);
        assert!(!self.game.clean);
        out
    }
    fn photos(&mut self) -> Value {
        assert!(!self.game.clean);
        let folder = self.saves.join("Screenshots");
        self.gpu.reset_view();
        self.key(KeyCode::F10);
        let clean = self.game.photos.finish(true).unwrap().unwrap();
        let image = Self::read_png(&clean);
        let display = self.gpu.rgba();
        let hud_pixels = visual_delta(&image, &display);
        assert!(
            hud_pixels > 10_000,
            "F10 left the interface in the photo or blanked the live HUD"
        );
        self.gpu.reset_view();
        self.key(KeyCode::F2);
        let reference = self.gpu.rgba();
        assert!(image == reference, "F10 does not match a clean frame");
        self.key(KeyCode::F2);
        self.game.keys.insert(KeyCode::ShiftRight);
        self.key(KeyCode::F10);
        self.game.keys.remove(&KeyCode::ShiftRight);
        let with_ui = self.game.photos.finish(true).unwrap().unwrap();
        assert!(
            Self::read_png(&with_ui) == self.gpu.rgba(),
            "Shift+F10 did not preserve the rendered HUD"
        );
        assert_eq!(clean.parent(), Some(folder.as_path()));
        assert_eq!(with_ui.parent(), Some(folder.as_path()));
        assert_ne!(clean, with_ui);
        assert!(Self::read_png(&clean) == image);
        let original = self.game.camera;
        // Alternate between real pins at the same animation instant. The
        // breeze, waves and precipitation continue even on a paused clock.
        self.key(KeyCode::F6);
        assert_ne!(self.game.camera, original);
        assert_eq!(self.game.views[0], Some(self.game.camera));
        self.key(KeyCode::F8);
        assert_eq!(self.game.camera, original);
        self.gpu.reset_view();
        self.key(KeyCode::F2);
        assert!(
            self.gpu.rgba() == image,
            "returning to a saved view changed the paused shot"
        );
        self.key(KeyCode::F2);
        // A photo taken over the network map must be a true native
        // render. The window and the chosen map stay in place.
        let size = crate::render::UHD;
        let previous = self.game.overlay;
        self.game.overlay = Layer::Traffic;
        self.game.keys.insert(KeyCode::ControlLeft);
        self.key(KeyCode::F10);
        self.game.keys.remove(&KeyCode::ControlLeft);
        let city = self.game.photos.finish(true).unwrap().unwrap();
        assert_eq!(city.parent(), Some(folder.as_path()));
        assert_eq!(self.game.overlay, Layer::Traffic);
        assert_eq!(self.gpu.size, SIZE);
        assert_eq!(self.game.camera, original);
        assert_eq!(self.gpu.rgba().len(), (SIZE[0] * SIZE[1] * 4) as usize);
        let photo = Self::read_size(&city, size);
        self.game.overlay = Layer::None;
        self.game.clean = true;
        self.gpu.resize(size);
        self.gpu.reset_view();
        for _ in 0..16 {
            self.frame();
        }
        let native = self.gpu.rgba();
        assert!(
            native == photo,
            "4K photo differs from the native clean render at {} pixels",
            visual_delta(&photo, &native)
        );
        self.gpu.resize(SIZE);
        self.game.overlay = previous;
        self.game.clean = false;
        self.frame();
        json!({"pinned_view_matches":true,"preserved_first":true,"hud_pixels":hud_pixels,"matching_clean_frame":true,"matching_play_frame":true,"native_clean_photo":size})
    }

    fn styles(&mut self) -> Value {
        self.press("Districts");
        assert_eq!(self.game.tools.pane, Pane::Districts);
        self.frame_view(Camera {
            focus: vec2(412., -67.),
            yaw: 0.02,
            pitch: 1.47,
            distance: 3740.,
        });
        self.record("02-district-plan");
        let saved = self.game.city.clone();
        let row = self.game.tools.list + egui::vec2(107., 126.);
        self.click(row.x, row.y);
        let id = self.game.tools.planner.selected.unwrap();
        let style = |s: &Session| s.game.city.districts.areas[id].as_ref().unwrap().style;
        assert_eq!(style(self), Style::Contemporary);
        self.frame_view(Camera {
            focus: vec2(907., -596.),
            yaw: 1.32,
            pitch: 0.43,
            distance: 561.,
        });
        let original = self.clean_view("03-contemporary");
        self.pane(1321., 304.);
        assert_eq!(style(self), Style::Garden);
        assert!(!self.game.district_map());
        let green = self.clean_view("04-garden");
        let garden = visual_delta(&original, &green);
        assert!(
            garden > 15_000,
            "only {garden} pixels changed in Garden mode"
        );
        self.pane(1321., 304.);
        assert_eq!(style(self), Style::Auto);
        self.pane(1321., 304.);
        assert_eq!(style(self), Style::Heritage);
        let historic = self.clean_view("05-heritage");
        let heritage = visual_delta(&original, &historic);
        let pair = visual_delta(&green, &historic);
        assert!(heritage > 15_000 && pair > 15_000);
        for _ in 0..3 {
            self.toolbar(7);
        }
        assert!(self.game.city == saved, "style undo changed the city");
        let restored = self.clean_view("06-restored");
        let error = visual_delta(&original, &restored);
        assert!(
            error < garden / 20,
            "undo failed to restore original scene ({error} pixels)"
        );
        json!({"garden":garden,"heritage":heritage,"garden_vs_heritage":pair,"undo_error":error,"pixel_threshold":24})
    }
    fn neighbourhood(&mut self) -> Value {
        self.top(vec2(640., -928.));
        self.pane(1170., 151.);
        assert_eq!(self.game.tools.planner.mode, BrushMode::New);
        let a = vec2(688., -816.);
        let b = vec2(1008., -432.);
        self.drag(a, b, Some("07-drawing"));
        let id = self.game.city.districts.at(a).unwrap();
        assert_eq!(self.game.tools.planner.selected, Some(id));
        assert_eq!(self.game.city.districts.at(b), Some(id));
        self.pane(1298., 192.);
        self.frame();
        self.draw(vec![Event::Text(" East".to_owned())], None);
        self.pane(1297., 191.);
        let map = &self.game.city.districts;
        assert!(map.areas[id].as_ref().unwrap().name.contains("East"));
        let before = self.game.simulation.stats.supply.demand[1];
        let programs = self.game.simulation.stats.ledger.programs;
        self.pane(1180., 374.);
        let totals = self.game.simulation.stats.districts[id];
        let after = self.game.simulation.stats.supply.demand[1];
        let cost = self.game.simulation.stats.ledger.programs - programs;
        assert!(totals.water_saved > 100 && before > after);
        assert!((before - after - totals.water_saved as f32 / 100.).abs() < 0.05);
        assert_eq!(cost, totals.water_cost());
        self.record("08-reuse");
        self.pane(1190., 405.);
        assert!(self.game.city.districts.rules(Some(id)).grants);
        self.pane(1190., 439.);
        assert!(self.game.city.districts.rules(Some(id)).low_rise);
        self.pane(1240., 152.);
        assert_eq!(self.game.tools.planner.mode, BrushMode::Extend);
        let c = vec2(1072., -496.);
        self.drag(b, c, None);
        assert_eq!(self.game.city.districts.at(c), Some(id));
        self.pane(1290., 152.);
        self.drag(c, c, None);
        assert_ne!(self.game.city.districts.at(c), Some(id));
        self.toolbar(7);
        assert_eq!(self.game.city.districts.at(c), Some(id));
        self.record("09-boundary");
        self.key(KeyCode::KeyP);
        let cash = self.game.city.cash;
        self.run_months(1);
        let bill = self.game.simulation.settled.unwrap();
        assert!(bill.programs > 0);
        assert_eq!(self.game.city.cash - cash, bill.net());
        self.key(KeyCode::KeyF);
        self.record("10-budget");
        assert_eq!(self.game.city.months.last().unwrap().net(), bill.net());
        self.pane(1254., 114.);
        assert_eq!(self.game.tools.pane, Pane::Trends);
        self.record("10a-balance");
        self.pane(1132., 152.); // population
        self.pane(1175., 301.); // hold an older month
        self.cursor(vec2(780., 370.));
        let selected = self
            .game
            .tools
            .chart
            .selected
            .expect("pin historical residents");
        assert!(selected + 1 < self.game.calendar().index);
        self.record("10b-residents");
        self.pane(1092., 379.); // previous
        assert_eq!(self.game.tools.chart.selected, Some(selected - 1));
        self.pane(1233., 379.); // next
        assert_eq!(self.game.tools.chart.selected, Some(selected));
        self.pane(1260., 185.); // street bottlenecks
        self.pane(1300., 379.); // follow the latest month again
        assert!(self.game.tools.chart.selected.is_none());
        self.record("10c-congestion");
        self.pane(1260., 115.);
        assert_eq!(self.game.tools.pane, Pane::Budget);
        self.key(KeyCode::KeyF);
        json!({"water_before":before,"water_after":after,"reuse_bill":cost,"district_residents":totals.residents,
            "costs":bill.costs(),"revenue":bill.revenue(),"all_programs":bill.programs,"settlement":bill.net()})
    }
    fn save_expansion(&mut self) -> Value {
        let pinned = self.game.camera;
        let arrival = self.game.views[0].unwrap();
        self.press("City");
        assert_eq!(self.game.tools.pane, Pane::City);
        self.pane(1298., 498.);
        assert_eq!(self.game.views, [Some(arrival), None, Some(pinned)]);
        self.press("City");
        let slot = self.checkpoint(1, |s| s.key(KeyCode::F5));
        let saved = self.game.city.clone();
        let budget = self.game.simulation.stats.ledger;
        let water = self.game.simulation.stats.supply;
        self.key(KeyCode::KeyP);
        self.pane(1265., 509.);
        assert!(self.game.tools.planner.confirm);
        self.pane(1265., 509.);
        assert!(saved.districts != self.game.city.districts);
        let without_plan = self.game.city.clone();
        self.key(KeyCode::F9);
        assert!(self.game.slots.replacement.is_some());
        self.record("11-confirm-restore");
        self.click(534., 440.); // Cancel must keep our deletion.
        assert!(!self.game.slots.modal());
        assert!(
            self.game.city == without_plan,
            "Cancel changed the active city"
        );
        self.key(KeyCode::F9);
        assert!(self.game.slots.replacement.is_some());
        self.click(806., 440.); // Discard and load the original city.
        assert_eq!(self.game.views, [Some(arrival), None, Some(pinned)]);
        assert!(!self.game.slots.modal());
        assert!(
            self.game.city == saved,
            "Load did not restore the district plan"
        );
        assert_eq!(self.game.simulation.stats.ledger, budget);
        assert_eq!(self.game.simulation.stats.supply, water);
        self.key(KeyCode::KeyP);
        self.record("12-loaded");
        self.key(KeyCode::KeyP);
        slot
    }
}

pub fn run(opts: Options) {
    let folder = std::env::args_os()
        .skip_while(|a| a != "--evidence")
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts/expansion"));
    let mut s = Session::new(opts, folder);
    s.alder();
    let styles = s.styles();
    let policies = s.neighbourhood();
    let save = s.save_expansion();
    let photos = s.photos();
    let trade = s.market();
    let transit = s.cross_town();
    let seasons = s.seasons();
    let crossroads = s.crossroads();
    s.gpu.wait();
    let report = json!({
        "renderer":s.gpu.adapter_name,"seed":s.game.land.seed,"resolution":SIZE,"rendered_frames":s.frames,
        "world_gestures":s.gestures,"checkpoints":s.log,"style_changes_pixels":styles,
        "policies":policies,"save":save,"screenshots":photos,
        "trade":trade,"transit":transit,"weather_and_restore":seasons,"crossroads":crossroads,
    });
    fs::write(
        s.folder.join("expansion.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .expect("expansion report");
    println!(
        "Verified {} frames, district tools, styles, policies, screenshots, regional trade, metro, climate, Crossroads and three restores",
        s.frames
    );
}
