use super::*;
use crate::{desktop::accept_key, game::Options, play::Start, render::Renderer};
use egui::{Event, Key, Modifiers, PointerButton};
use glam::{Vec2, Vec3Swizzles};
use winit::{event::ElementState, keyboard::KeyCode};

const SIZE: [u32; 2] = [1366, 768];

struct Session {
    game: Game,
    ctx: egui::Context,
    size: [u32; 2],
    frames: u64,
}

impl Session {
    fn new(preset: Start) -> Self {
        let mut options = Options::parse();
        options.preset = preset;
        let mut game = Game::new(&options);
        game.set_speed(0);
        let mut s = Self {
            game,
            ctx: Default::default(),
            size: SIZE,
            frames: 0,
        };
        s.frame(vec![]);
        s
    }

    fn frame(&mut self, events: Vec<Event>) -> Vec<String> {
        let scale = fit(&self.ctx, self.size, 1.);
        let screen = rect(
            0.,
            0.,
            self.size[0] as f32 / scale,
            self.size[1] as f32 / scale,
        );
        let raw = egui::RawInput {
            events,
            screen_rect: Some(screen),
            time: Some(self.frames as f64 / 60.),
            ..Default::default()
        };
        self.frames += 1;
        let mut out = self.ctx.run_ui(raw, |ui| self.game.interface(ui));
        out.textures_delta.clear();
        for (i, panel) in self.game.tools.blocks.iter().enumerate() {
            assert!(screen.expand(0.1).contains_rect(*panel));
            for other in &self.game.tools.blocks[..i] {
                assert!(
                    !panel.shrink(0.5).intersects(*other),
                    "{panel:?} overlaps {other:?}"
                );
            }
        }
        out.shapes
            .into_iter()
            .filter_map(|s| {
                if let egui::Shape::Text(t) = s.shape {
                    let left = screen.right() - WIDTH + 16.;
                    let title = t.galley.text();
                    if title.starts_with("Line saved")
                        || title.starts_with("Click M entrances")
                        || title.starts_with("Click B stops")
                    {
                        assert_eq!(t.galley.rows.len(), 1, "{title}");
                        assert!(!t.galley.elided);
                        assert!(
                            self.ctx
                                .fonts_mut(|f| f.has_glyphs(&FontId::proportional(14.), title))
                        );
                    }
                    if (34. ..43.).contains(&(t.pos.x - left))
                        && self
                            .game
                            .city
                            .transit_lines
                            .iter()
                            .any(|line| line.name == t.galley.text())
                    {
                        let bounds = t.visual_bounding_rect();
                        // Leave the fit button or right-hand ridership column clear.
                        let right = if t.pos.x - left < 38. { 244. } else { 225. };
                        assert!(
                            bounds.right() <= left + right,
                            "{} crossed into the controls at {bounds:?}",
                            t.galley.text()
                        );
                    }
                    Some(t.galley.text().to_owned())
                } else {
                    None
                }
            })
            .collect()
    }

    fn click(&mut self, pos: Pos2) {
        self.game
            .motion(Vec2::new(pos.x, pos.y) * self.game.tools.pixels, self.size);
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.game.mouse(pressed, self.size);
            self.frame(vec![Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.frame(vec![]);
    }

    fn panel_point(&self, x: f32, y: f32) -> Pos2 {
        let p = self.game.tools.desk + vec2(16. + x, y);
        assert!(
            self.game
                .tools
                .blocks_world(Vec2::new(p.x, p.y) * self.game.tools.pixels)
        );
        p
    }

    fn panel(&mut self, x: f32, y: f32) {
        self.click(self.panel_point(x, y));
    }

    fn hover_panel(&mut self, x: f32, y: f32) -> String {
        let at = self.panel_point(x, y);
        // egui suppresses tooltips on pointer movement right after a click.
        self.frames += 12;
        self.frame(vec![Event::PointerMoved(at)]);
        self.frames += 60;
        self.frame(vec![]);
        self.frame(vec![]).join("\n")
    }

    fn key(&mut self, key: KeyCode) {
        self.game.key(key);
        self.frame(vec![]);
    }

    fn stops(&self, mode: Mode) -> Vec<usize> {
        self.game
            .city
            .sites
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (s.kind == mode.service()).then_some(i))
            .collect()
    }

    fn stop(&mut self, i: usize) {
        self.click_world(self.game.city.sites[i].parcel.pos);
    }

    fn click_world(&mut self, point: Vec2) {
        let g = &self.game;
        let at = g
            .camera
            .view(&g.land, self.size)
            .vp
            .project_point3(g.land.ground(point))
            .xy();
        let screen =
            (at * Vec2::new(0.5, -0.5) + 0.5) * Vec2::new(self.size[0] as f32, self.size[1] as f32);
        assert!(
            !g.tools.blocks_world(screen),
            "Occluded point {point:?} at {screen:?}"
        );
        let p = screen / g.tools.pixels;
        self.click(pos2(p.x, p.y));
    }

    fn rename(&mut self, title: &str) {
        self.panel(111., 105.);
        assert!(self.game.tools.lines.typing);
        for key in [
            KeyCode::KeyT,
            KeyCode::KeyR,
            KeyCode::KeyZ,
            KeyCode::KeyW,
            KeyCode::Space,
            KeyCode::F5,
        ] {
            assert!(!accept_key(
                &mut self.game,
                key,
                ElementState::Pressed,
                false,
                true
            ));
        }
        self.frame(vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    command: true,
                    ctrl: true,
                    ..Default::default()
                },
            },
            Event::Text(title.into()),
        ]);
        assert_eq!(
            self.game.tools.lines.draft.as_ref().unwrap().line.name,
            title
        );
    }

    fn fit(&mut self) {
        self.game.camera = self.game.goal;
        self.frame(vec![]);
    }
}

#[test]
fn map_shuttles_obey_frequency_the_city_clock_and_its_wrap() {
    let mut s = Session::new(Start::Town);
    let mut line = Line {
        name: "Market".into(),
        mode: Mode::Bus,
        stops: s.stops(Mode::Bus),
        color: 2,
        level: Level::Paused,
    };
    let path = s
        .game
        .simulation
        .network
        .line_path(&s.game.city, &line)
        .unwrap();
    let positions = |line: &Line, clock| {
        map::shuttles(line, path.length(), clock)
            .map(|(d, _)| path.at(d))
            .collect::<Vec<_>>()
    };
    for (level, count) in [
        (Level::Paused, 0),
        (Level::Limited, 1),
        (Level::Regular, 2),
        (Level::Frequent, 4),
    ] {
        line.level = level;
        let start = positions(&line, 0.);
        assert_eq!(start.len(), count);
        for (p, q) in start.iter().zip(positions(&line, 1280.)) {
            assert!(p.distance(q) < 0.01);
        }
    }
    let initial = positions(&line, s.game.traffic.clock);
    s.game.tick(0.15);
    assert_eq!(initial, positions(&line, s.game.traffic.clock));
    s.game.set_speed(1);
    s.game.tick(0.15);
    let moved = positions(&line, s.game.traffic.clock);
    assert!(
        initial
            .iter()
            .zip(&moved)
            .all(|(p, q)| p.distance(*q) > 0.2)
    );
}

#[test]
fn transit_strip_map_text_and_buttons_manage_a_line_through_real_input() {
    let mut s = Session::new(Start::Town);
    s.click(dock::spot("Transit"));
    assert_eq!(s.game.tools.current, Tool::Place(Service::Bus));
    let p = Vec2::new(-448., -292.);
    s.game.apply_tool(p, p);
    let stops = s.stops(Mode::Bus);
    assert_eq!(stops.len(), 3, "{}", s.game.tools.message);
    let plan = s.game.tools.tray.aside(2);
    s.click(plan.center_bottom() - vec2(0., 15.));
    assert_eq!(s.game.tools.pane, Pane::Transit);
    assert_eq!(s.game.tools.current, Tool::Inspect);
    let original = s.game.city.clone();
    s.panel(60., 367.);
    s.fit();
    for &i in &stops {
        s.stop(i);
    }
    assert_eq!(s.game.tools.lines.draft.as_ref().unwrap().line.stops, stops);
    s.panel(39., 299.); // move third stop earlier
    let order = [stops[0], stops[2], stops[1]];
    assert_eq!(s.game.tools.lines.draft.as_ref().unwrap().line.stops, order);
    s.rename("Waterfront West");
    s.panel(166., 145.); // gold
    assert!(!s.game.tools.lines.typing);
    s.panel(276., 202.); // every five minutes
    assert_eq!(s.game.city, original);
    s.panel(212., 389.);
    let line = &s.game.city.transit_lines[0];
    assert_eq!(line.name, "Waterfront West");
    assert_eq!(line.level, Level::Frequent);
    assert_eq!(line.color, 3);
    assert_eq!(line.stops, order);
    assert!(s.game.city.cash < original.cash);
    assert_eq!(s.game.city.sites, original.sites);
    assert_eq!(s.game.tools.lines.selected, Some(0));
    s.panel(279., 109.); // frame the route and click a segment away from stops
    s.fit();
    s.key(KeyCode::Escape);
    assert_eq!(s.game.tools.lines.selected, None);
    let path = s.game.simulation.network.lines.runs[0]
        .path
        .as_ref()
        .unwrap();
    let longest = path
        .points
        .windows(2)
        .max_by(|a, b| {
            a[0].distance_squared(a[1])
                .total_cmp(&b[0].distance_squared(b[1]))
        })
        .unwrap();
    s.click_world(longest[0].lerp(longest[1], 0.5));
    assert_eq!(s.game.tools.lines.selected, Some(0));
    s.panel(152., 62.);
    assert_eq!(s.game.overlay, Layer::Transit);
    s.stop(order[1]);
    assert_eq!(s.game.tools.lines.stop, 1);
    s.panel(260., 62.);
    assert_eq!(s.game.overlay, Layer::Traffic);
    s.panel(78., 391.);
    s.panel(276., 300.); // drop the intermediate stop
    s.panel(118., 203.);
    s.panel(218., 390.);
    let line = &s.game.city.transit_lines[0];
    assert_eq!(line.stops, [stops[0], stops[1]]);
    assert_eq!(line.level, Level::Limited);
    let saved = s.game.city.clone();
    s.panel(251., 391.);
    assert!(s.game.tools.lines.confirm);
    s.key(KeyCode::Escape);
    assert_eq!(s.game.city, saved);
    s.panel(251., 391.);
    s.panel(240., 391.);
    assert!(s.game.city.transit_lines.is_empty());
    assert_eq!(s.game.city.sites, original.sites);
    s.game.keys.insert(KeyCode::ControlLeft);
    s.key(KeyCode::KeyZ);
    s.game.keys.clear();
    assert_eq!(s.game.city, saved);
    s.click(dock::spot("Undo")); // undo service edit
    assert_eq!(s.game.city.transit_lines[0].level, Level::Frequent);
    s.click(dock::spot("Undo")); // undo line creation
    assert_eq!(s.game.city, original);
    s.key(KeyCode::KeyT);
    assert_eq!(s.game.tools.pane, Pane::None);
}

#[test]
fn fitted_stops_are_clickable_beside_the_editor_with_the_map_open() {
    let mut s = Session::new(Start::Town);
    let stops = s.stops(Mode::Bus);
    s.game.hud = true;
    s.game.survey.expanded = true;
    s.size = [800, 540];
    s.key(KeyCode::KeyT);
    s.panel(60., 370.);
    s.fit();
    for &stop in &stops {
        s.stop(stop);
    }
    s.panel(212., 389.);
    assert_eq!(s.game.city.transit_lines[0].stops, stops);
    let tooltip = s.hover_panel(156., 259.);
    assert!(
        tooltip.contains("Stop 1 to 2") && tooltip.contains("Stop 2 to 1"),
        "{tooltip}"
    );
    for size in [[800, 540], [1024, 768], [1200, 1200], [2560, 1440]] {
        s.size = size;
        s.frame(vec![]);
        s.panel(279., 109.);
        s.fit();
        for n in [1, 0] {
            s.stop(stops[n]);
            assert_eq!(s.game.tools.lines.stop, n, "{size:?}");
        }
    }
}

#[test]
fn dense_routes_show_both_directions_even_at_the_last_stop() {
    let mut s = Session::new(Start::City);
    let stops = s.stops(Mode::Bus);
    let count = stops.len();
    assert!(count > 13);
    s.game
        .save_line(
            None,
            Line {
                name: "Crosstown".into(),
                mode: Mode::Bus,
                stops,
                color: 0,
                level: Level::Limited,
            },
        )
        .unwrap();
    s.size = [800, 540];
    s.key(KeyCode::KeyT);
    assert!(s.frame(vec![]).iter().any(|t| t == "Crowded"));
    s.panel(90., 196.);
    s.panel(15., 291.);
    assert_eq!(s.game.tools.lines.stop, count - 1);
    let tooltip = s.hover_panel(88., 291.);
    assert!(
        tooltip.contains(&format!("Stop {} to {count}", count - 1)),
        "{tooltip}"
    );
    assert!(
        tooltip.contains(&format!("Stop {count} to {}", count - 1)),
        "{tooltip}"
    );
    s.panel(158., 291.);
    assert_eq!(s.game.tools.lines.stop, 0);
    assert!(s.hover_panel(10., 259.).contains("Stop 1 to 2"));
}

#[test]
fn inspecting_a_stop_can_plan_or_locate_its_line() {
    let mut s = Session::new(Start::Town);
    let stops = s.stops(Mode::Bus);
    s.game.tools.choose(Tool::Inspect);
    let p = s.game.city.sites[stops[1]].parcel.pos;
    s.game.apply_tool(p, p);
    assert!(s.frame(vec![]).iter().any(|t| t == "Automatic service"));
    s.click(s.game.tools.list + vec2(223., 155.));
    assert_eq!(s.game.tools.pane, Pane::Transit);
    assert_eq!(
        s.game.tools.lines.draft.as_ref().unwrap().line.stops,
        [stops[1]]
    );
    s.fit();
    s.stop(stops[0]);
    s.panel(211., 389.);
    s.key(KeyCode::KeyT);
    let p = s.game.city.sites[stops[0]].parcel.pos;
    s.game.apply_tool(p, p);
    assert!(s.frame(vec![]).iter().any(|t| t == "View line"));
    s.click(s.game.tools.list + vec2(223., 155.));
    assert_eq!(s.game.tools.lines.selected, Some(0));
    assert_eq!(s.game.tools.lines.stop, 1);
    assert!(s.game.tools.selected.is_none());
}

#[test]
fn metro_creation_is_reachable_at_small_sizes_and_a_cancelled_draft_spends_nothing() {
    let mut s = Session::new(Start::Town);
    s.size = [900, 600];
    s.game.hud = true;
    s.game.survey.expanded = true;
    s.key(KeyCode::KeyT);
    s.panel(246., 371.);
    assert_eq!(s.game.tools.current, Tool::Place(Service::Metro));
    for p in [Vec2::new(-192., -188.), Vec2::new(-316., -477.)] {
        s.game.apply_tool(p, p);
    }
    let stops = s.stops(Mode::Metro);
    assert_eq!(stops.len(), 2, "{}", s.game.tools.message);
    let original = s.game.city.clone();
    s.key(KeyCode::KeyT);
    s.panel(246., 371.);
    s.fit();
    for &i in &stops {
        s.stop(i);
    }
    assert_eq!(s.game.tools.lines.draft.as_ref().unwrap().line.stops, stops);
    s.key(KeyCode::Escape);
    assert_eq!(s.game.city, original);
    assert_eq!(s.game.tools.pane, Pane::Transit);
    s.stop(stops[1]);
    s.stop(stops[0]);
    s.stop(stops[1]); // select an existing stop without duplicating it
    assert_eq!(
        s.game.tools.lines.draft.as_ref().unwrap().line.stops,
        [stops[1], stops[0]]
    );
    let labels = s.frame(vec![]);
    s.panel(211., 389.);
    assert_eq!(
        s.game.city.transit_lines.len(),
        1,
        "{} {labels:?}",
        s.game.tools.message
    );
    let line = &s.game.city.transit_lines[0];
    assert_eq!(line.mode, Mode::Metro);
    assert_eq!(line.stops, [stops[1], stops[0]]);
    s.panel(81., 389.);
    s.panel(266., 301.); // drop one of two stops
    s.panel(213., 390.); // disabled
    assert_eq!(s.game.city.transit_lines[0].stops.len(), 2);
    assert!(s.game.tools.lines.draft.is_some());
    s.key(KeyCode::KeyR);
    assert_eq!(s.game.tools.pane, Pane::None);
    s.key(KeyCode::KeyT);
    assert!(s.game.tools.lines.draft.is_none());
}

#[test]
fn line_list_pages_and_long_names_remain_inside_the_hud() {
    let mut s = Session::new(Start::Town);
    let stops = s.stops(Mode::Bus);
    for i in 0..6 {
        let title = format!("{} {i}", "W".repeat(26));
        s.game
            .save_line(
                None,
                Line {
                    name: title,
                    mode: Mode::Bus,
                    stops: stops.clone(),
                    color: i,
                    level: Level::Regular,
                },
            )
            .unwrap();
    }
    s.key(KeyCode::KeyT);
    s.panel(295., 159.);
    assert_eq!(s.game.tools.lines.page, 1);
    s.panel(138., 195.);
    assert_eq!(s.game.tools.lines.selected, Some(4));
    for size in [
        [800, 540],
        [900, 600],
        [1366, 768],
        [2560, 1440],
        [3840, 2160],
    ] {
        s.size = size;
        s.game.hud = true;
        s.game.survey.expanded = true;
        let labels = s.frame(vec![]);
        assert!(labels.iter().any(|t| t == "Edit line"));
    }
}

// Reproducible desktop-rendered evidence without a swapchain or window.
#[test]
#[ignore = "requires a GPU and writes captures under artifacts/transit"]
fn transit_map_offscreen() {
    use crate::camera::Camera;
    let mut s = Session::new(Start::City);
    let mut renderer = pollster::block_on(Renderer::new(None, SIZE, &s.game.land, false));
    let folder = std::path::Path::new("artifacts/transit");
    std::fs::create_dir_all(folder).unwrap();
    let mut capture = |s: &mut Session, name: &str, size| {
        let path = folder.join(format!("{name}.png"));
        let ctx = egui::Context::default();
        if renderer.size != size {
            renderer.resize(size);
        }
        s.game.tick(4.);
        s.game.lose_pointer();
        for _ in 0..12 {
            s.game.draw(&mut renderer, &ctx, Default::default(), None);
        }
        s.game
            .draw(&mut renderer, &ctx, Default::default(), Some(&path));
        assert!(s.game.rendered && path.metadata().unwrap().len() > 50_000);
        s.frame(vec![]);
    };
    let view = Camera {
        focus: Vec2::new(-484., -70.),
        distance: 1530.,
        yaw: 0.16,
        pitch: 1.03,
    };
    s.click(dock::spot("Transit"));
    capture(&mut s, "strip", SIZE);
    let plan = s.game.tools.tray.aside(2);
    s.click(plan.center_bottom() - vec2(0., 15.));
    assert_eq!(s.game.tools.pane, Pane::Transit);
    let bus = s.stops(Mode::Bus);
    s.panel(66., 370.);
    s.game.goal = view;
    s.fit();
    for i in [2, 3, 0, 4, 5] {
        s.stop(bus[i]);
    }
    s.rename("Foundry Cross");
    s.panel(275., 203.);
    capture(&mut s, "planning", SIZE);
    s.panel(212., 389.);
    assert_eq!(s.game.city.transit_lines[0].stops.len(), 5);
    capture(&mut s, "bus", SIZE);
    s.key(KeyCode::Escape);
    let metro = s.stops(Mode::Metro);
    s.panel(235., 370.);
    s.game.goal = view;
    s.fit();
    for i in [0, 2, 1] {
        s.stop(metro[i]);
    }
    s.rename("Southbank Express");
    s.panel(166., 145.);
    s.panel(196., 203.);
    s.panel(214., 390.);
    assert_eq!(s.game.city.transit_lines[1].stops.len(), 3);
    s.panel(157., 62.);
    capture(&mut s, "metro-coverage", SIZE);
    s.panel(265., 62.);
    capture(&mut s, "metro-traffic", SIZE);
    s.panel(50., 62.);
    s.key(KeyCode::Escape);
    capture(&mut s, "network", SIZE);
    s.game.goal = Camera {
        focus: Vec2::new(-382., -40.),
        distance: 1640.,
        ..view
    };
    s.fit();
    s.game.survey.expanded = true;
    s.game.hour = 22.;
    capture(&mut s, "small-night", [900, 600]);

    // Same built city, stations, paused clock, camera and traffic layer on
    // both sides of the actual service order. No edits to occupancy or money.
    let mut s = Session::new(Start::City);
    let mut stations = Vec::new();
    s.game.tools.choose(Tool::Place(Service::Metro));
    for p in [Vec2::new(-316., -477.), Vec2::new(-192., -188.)] {
        stations.push(s.game.city.sites.len());
        s.game.apply_tool(p, p);
    }
    let view = Camera {
        focus: Vec2::new(-103., -330.),
        distance: 930.,
        pitch: 1.31,
        yaw: 0.,
    };
    s.key(KeyCode::KeyT);
    s.panel(263., 62.);
    s.game.goal = view;
    s.fit();
    let auto = s.game.simulation.network.load.clone();
    let lots = s.game.city.lots.clone();
    capture(&mut s, "paired-traffic", SIZE);
    s.panel(236., 370.);
    s.game.goal = view;
    s.fit();
    for &i in &stations {
        s.stop(i);
    }
    s.rename("Quayside");
    s.panel(166., 145.);
    s.panel(275., 203.);
    s.panel(214., 390.);
    assert_eq!(s.game.city.transit_lines[0].stops, stations);
    assert_eq!(s.game.city.lots, lots);
    let after = &s.game.simulation.network.load;
    let overloaded = |load: &[f32]| load.iter().filter(|&&v| v > 1.).count();
    assert_eq!(
        s.game.tools.message,
        format!(
            "Line saved   ·   Streets over capacity {} to {}",
            overloaded(&auto),
            overloaded(after)
        )
    );
    assert!(auto.iter().zip(after).any(|(&a, &b)| a > 1. && b <= 1.));
    println!("{}", s.game.tools.message);
    capture(&mut s, "frequent-traffic", SIZE);
    let before = s.game.city.clone();
    let front = s.game.city.sites[stations[0]].parcel.front;
    s.key(KeyCode::KeyB);
    s.click_world(front);
    assert_eq!(
        s.game
            .simulation
            .network
            .lines
            .interrupted(&s.game.city.transit_lines),
        1,
        "{}",
        s.game.tools.message
    );
    s.key(KeyCode::KeyT);
    s.panel(134., 195.);
    s.game.goal = view;
    s.fit();
    assert_eq!(s.game.simulation.network.lines.cost(), 0);
    capture(&mut s, "interrupted", SIZE);
    s.panel(158., 291.);
    assert_eq!(s.game.tools.lines.stop, 1);
    s.panel(82., 390.);
    assert!(
        s.frame(vec![])
            .iter()
            .any(|t| t == "Restore road access at each stop")
    );
    s.stop(stations[0]); // select the disconnected marker to remove it
    assert_eq!(s.game.tools.lines.stop, 0);
    s.panel(272., 299.);
    assert_eq!(
        s.game.tools.lines.draft.as_ref().unwrap().line.stops,
        [stations[1]]
    );
    s.key(KeyCode::Escape);
    s.click(dock::spot("Undo"));
    assert_eq!(s.game.city, before);
    assert!(s.game.simulation.network.lines.runs[0].riders > 0.);
}

#[test]
fn service_alert_opens_the_route_in_need_and_respects_pauses() {
    let mut ui = Session::new(Start::Crossroads);
    let (id, title, _, _) = ui.game.line_alert().unwrap();
    assert_eq!(ui.game.city.transit_lines[id].name, "Market Line");
    assert!(title.contains("Metro"));
    ui.click(dock::advice(1).center());
    let game = &mut ui.game;
    assert_eq!(game.tools.lines.selected, Some(id));
    assert_eq!(game.tools.pane, Pane::Transit);

    // An unserved route takes priority over a capacity warning.
    game.simulation.network.lines.runs[2].path = Err("Street disconnected");
    assert_eq!(game.line_alert().unwrap().0, 2);
    game.city.transit_lines[2].level = Level::Paused;
    assert_eq!(game.line_alert().unwrap().0, id);
    for run in &mut game.simulation.network.lines.runs {
        run.left = 0.3;
    }
    assert!(game.line_alert().is_none());
}
