mod interchange;

use crate::{
    city::Zone,
    game::{Game, Options},
    road::{RoadKind, Stroke},
    tools::Tool,
};
use egui::{Event, PointerButton, Pos2};
use glam::{Vec2, Vec3Swizzles, vec2};
const SIZE: [u32; 2] = [1366, 768];

fn ui_frame(game: &mut Game, ctx: &egui::Context, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1366., 768.),
        )),
        events,
        ..Default::default()
    };
    // Input-only tests have no GPU painter to consume the font atlas.
    let mut output = ctx.run_ui(input, |ui| game.interface(ui));
    output.textures_delta.clear();
}

fn click(game: &mut Game, ctx: &egui::Context, at: Pos2) {
    ui_frame(game, ctx, vec![Event::PointerMoved(at)]);
    for pressed in [true, false] {
        game.cursor = vec2(at.x, at.y);
        game.mouse(pressed, SIZE);
        ui_frame(
            game,
            ctx,
            vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }],
        );
    }
}

/// Open one of the offices in the City panel.
fn office(game: &mut Game, ctx: &egui::Context, i: usize) {
    click(game, ctx, crate::hud::dock::spot("City"));
    let at = crate::hud::dock::office(game.tools.desk, i).center();
    click(game, ctx, at);
    // Let the new office lay out its controls before reading pane_point.
    ui_frame(game, ctx, vec![]);
}

fn drag(game: &mut Game, a: Vec2, b: Vec2) {
    for (p, pressed) in [(a, true), (b, false)] {
        let v = game.camera.view(&game.land, SIZE);
        let ndc = v.vp.project_point3(game.land.ground(p)).xy();
        game.cursor = (ndc * vec2(0.5, -0.5) + 0.5) * vec2(SIZE[0] as f32, SIZE[1] as f32);
        game.mouse(pressed, SIZE);
    }
}

#[test]
fn district_paint_rename_and_undo_through_the_actual_hud() {
    use crate::{district::BrushMode, overlay::Layer, tools::Pane};
    use winit::{event::ElementState, keyboard::KeyCode};
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    g.overlay = Layer::Power;
    g.speed = 0;
    let original = g.city.clone();
    ui_frame(&mut g, &ctx, vec![]);
    office(&mut g, &ctx, 0);
    assert_eq!(g.tools.pane, Pane::Districts);
    assert_eq!(g.tools.planner.mode, BrushMode::New);
    let a = vec2(16., -240.);
    let b = vec2(208., -112.);
    drag(&mut g, a, b);
    let id = g.city.districts.at(a).unwrap();
    assert_eq!(g.city.districts.at(b), Some(id));
    assert_eq!(g.tools.planner.shapes[id].cells, 35);
    assert_eq!(g.tools.planner.mode, BrushMode::Pick);
    {
        let at = g.tools.pane_point(1230., 151.);
        click(&mut g, &ctx, at);
    }
    assert_eq!(g.tools.planner.mode, BrushMode::Extend);
    let c = vec2(240., -144.);
    drag(&mut g, b, c);
    assert_eq!(g.city.districts.at(c), Some(id));
    assert_eq!(g.tools.planner.shapes[id].cells, 37);
    {
        let at = g.tools.pane_point(1290., 155.);
        click(&mut g, &ctx, at);
    }
    drag(&mut g, c, c);
    assert_eq!(g.city.districts.at(c), None);
    assert_eq!(g.city.districts.at(a), Some(id));
    {
        let at = g.tools.pane_point(1190., 338.);
        click(&mut g, &ctx, at);
    }
    assert!(g.city.districts.rules(Some(id)).clean_air);
    {
        let at = g.tools.pane_point(1298., 192.);
        click(&mut g, &ctx, at);
    }
    assert!(g.tools.planner.rename.is_some());
    ui_frame(&mut g, &ctx, vec![]);
    for code in [
        KeyCode::KeyW,
        KeyCode::KeyR,
        KeyCode::KeyP,
        KeyCode::F5,
        KeyCode::Space,
    ] {
        assert!(!crate::desktop::accept_key(
            &mut g,
            code,
            ElementState::Pressed,
            false,
            true
        ));
        assert!(!g.keys.contains(&code));
    }
    ui_frame(&mut g, &ctx, vec![Event::Text(" West".to_owned())]);
    {
        let at = g.tools.pane_point(1297., 191.);
        click(&mut g, &ctx, at);
    }
    assert!(g.tools.planner.rename.is_none());
    assert!(
        g.city.districts.areas[id]
            .as_ref()
            .unwrap()
            .name
            .contains("West")
    );
    assert_eq!(g.speed, 0);
    {
        let at = g.tools.pane_point(1244., 115.);
        click(&mut g, &ctx, at);
    }
    assert!(!g.district_map());
    assert_eq!(g.overlay, Layer::Power);
    {
        let at = g.tools.pane_point(1266., 505.);
        click(&mut g, &ctx, at);
    }
    assert!(g.tools.planner.confirm);
    {
        let at = g.tools.pane_point(1266., 505.);
        click(&mut g, &ctx, at);
    }
    assert!(g.city.districts.is_empty());
    assert_eq!(g.city, original);
    click(&mut g, &ctx, crate::hud::dock::spot("Undo"));
    assert!(g.city.districts.rules(Some(id)).clean_air);
    assert_eq!(g.city.districts.at(c), None);
    assert_eq!(g.tools.planner.shapes[id].cells, 36);
    g.key(KeyCode::KeyP);
    assert_eq!(g.tools.pane, Pane::None);
    assert_eq!(g.overlay, Layer::Power);
    assert_eq!(g.tools.current, Tool::Inspect);
}

#[test]
fn navigation_middle_drag_follows_the_pointer_on_both_axes() {
    use crate::camera::Camera;
    let mut g = Game::new(&Options::parse());
    std::sync::Arc::get_mut(&mut g.land)
        .unwrap()
        .samples
        .fill([0.; 4]);
    for yaw in [0., 1.3, -2.7] {
        g.camera = Camera {
            yaw,
            ..Camera::default()
        };
        g.goal = g.camera;
        g.pan = true;
        g.cursor = vec2(683., 384.);
        let grabbed = g.cursor_world(SIZE).unwrap();
        g.motion(g.cursor + vec2(112., 76.), SIZE);
        g.camera = g.goal;
        let ndc = g
            .camera
            .view(&g.land, SIZE)
            .vp
            .project_point3(g.land.ground(grabbed));
        let at = (ndc.xy() * vec2(0.5, -0.5) + 0.5) * vec2(1366., 768.);
        assert!(
            at.distance(g.cursor) < 0.5,
            "drag ended at {at}, wanted {}",
            g.cursor
        );
    }
}

#[test]
fn city_panel_lines_up_the_camera_and_requests_a_native_photo() {
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut g, &ctx, vec![]);
    click(&mut g, &ctx, crate::hud::dock::spot("City"));
    let before = g.camera;
    let at = g.tools.desk;
    click(&mut g, &ctx, at + egui::vec2(80., 445.));
    assert_eq!(g.camera, before.city_view(false));
    click(&mut g, &ctx, at + egui::vec2(209., 445.));
    assert_eq!(g.photos.shot(), Some(crate::render::Shot::City4K));
}

#[test]
fn city_view_can_turn_both_ways_and_keeps_the_active_tool_and_zoom() {
    use winit::keyboard::KeyCode::*;
    let mut g = Game::new(&Options::parse());
    g.key(KeyR);
    g.camera.yaw = 0.32;
    let start = g.camera;
    g.key(KeyX);
    let base = g.camera;
    assert_eq!((base.focus, base.distance), (start.focus, start.distance));
    assert!((base.yaw.to_degrees() - 22.5).abs() < 0.01);
    for n in 1..=4 {
        g.key(KeyX);
        assert!((g.camera.yaw.to_degrees() - 22.5 - 90. * (n % 4) as f32).abs() < 0.001);
        assert_eq!(g.camera, g.goal);
    }
    g.keys.insert(ShiftLeft);
    g.key(KeyX);
    assert!((g.camera.yaw.to_degrees() - 292.5).abs() < 0.01);
    assert_eq!(g.tools.current, Tool::Road(RoadKind::Street));
    let old = g.camera;
    g.keys.insert(ControlLeft);
    g.key(KeyX);
    assert_eq!(g.camera, old);
}

#[test]
fn navigation_zoom_keeps_the_pivot_and_reverses_a_wheel_burst() {
    use crate::camera::Camera;
    let mut g = Game::new(&Options::parse());
    std::sync::Arc::get_mut(&mut g.land)
        .unwrap()
        .samples
        .fill([0.; 4]);
    g.camera = Camera::street();
    g.goal = g.camera;
    g.cursor = vec2(683., 384.);
    g.zoom(4., SIZE);
    assert!(g.goal.focus.distance(g.camera.focus) < 0.01, "{:?}", g.goal);
    for start in [Camera::default(), Camera::map()] {
        g.camera = start;
        g.goal = start;
        g.cursor = vec2(845., 440.);
        let under = g.cursor_world(SIZE).unwrap();
        for _ in 0..5 {
            g.zoom(1., SIZE);
        }
        g.camera = g.goal;
        assert!(under.distance(g.cursor_world(SIZE).unwrap()) < 0.1);
        for _ in 0..5 {
            g.zoom(-1., SIZE);
        }
        assert!(g.goal.focus.distance(start.focus) < 0.01, "{:?}", g.goal);
        assert!((g.goal.distance - start.distance).abs() < 0.01);
    }
}

#[test]
fn navigation_zoom_from_the_region_tracks_an_elevated_site() {
    use crate::camera::Camera;
    let mut g = Game::new(&Options::parse());
    g.camera = Camera::map();
    g.goal = g.camera;
    let ridge = g.land.ground(vec2(-1412., -4468.));
    assert!(ridge.y > 400.);
    let ndc = g.camera.view(&g.land, SIZE).vp.project_point3(ridge);
    g.cursor = (ndc.xy() * vec2(0.5, -0.5) + 0.5) * vec2(1366., 768.);
    let under = g.cursor_world(SIZE).unwrap();
    g.speed = 0;
    for frames in [0, 6, 18] {
        g.camera = Camera::map();
        g.goal = g.camera;
        for _ in 0..42 {
            g.zoom(1., SIZE);
            for _ in 0..frames {
                g.tick(1. / 165.);
            }
        }
        assert!(g.goal.distance < 24.);
        g.camera = g.goal;
        let p = g
            .camera
            .view(&g.land, SIZE)
            .vp
            .project_point3(g.land.ground(under));
        let pos = (p.xy() * vec2(0.5, -0.5) + 0.5) * vec2(1366., 768.);
        assert!(
            pos.distance(g.cursor) < 2.,
            "frames={frames}, offset {:?}",
            pos - g.cursor
        );
        assert!(g.cursor_world(SIZE).unwrap().distance(under) < 0.1);
    }
}

#[test]
fn navigation_rotations_settle_to_the_exact_saved_heading() {
    use crate::camera::Camera;
    let goal = Camera::map();
    for turns in [-5., 2.] {
        let mut camera = Camera {
            yaw: turns * std::f32::consts::TAU + 0.3,
            ..goal
        };
        camera.ease(&goal, 1. / 165.);
        assert!(camera.yaw.sin().abs() < 0.3_f32.sin());
        for _ in 0..330 {
            camera.ease(&goal, 1. / 165.);
        }
        assert_eq!(camera.yaw, goal.yaw);
    }
}

#[test]
fn navigation_rays_are_stable_at_street_scale_near_the_boundary() {
    use crate::{camera::Camera, land::Land};
    use glam::Vec3;
    let land = Land::generate(1764);
    let camera = Camera {
        focus: vec2(4841.75, 4962.5),
        distance: 5.,
        yaw: -1.347,
        pitch: 0.258,
    };
    let view = camera.view(&land, SIZE);
    let forward = (view.target - view.eye).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    let up = right.cross(forward);
    for uv in [Vec2::splat(0.5), vec2(0.2, 0.8), vec2(0.7, 0.1)] {
        let offset = (uv * 2. - 1.) * 24.5_f32.to_radians().tan();
        let expected = (forward + right * (offset.x * 1366. / 768.) - up * offset.y).normalize();
        let error = view.ray(uv).distance(expected);
        assert!(error < 1e-5, "ray direction error {error} at {uv}");
    }
}

#[test]
fn navigation_survey_edge_remains_pickable_on_the_last_march_step() {
    use crate::{
        camera::Camera,
        land::{HALF, Land},
    };
    let mut land = Land::generate(1764);
    land.samples.fill([0.; 4]);
    let mut camera = Camera {
        yaw: 0.,
        pitch: 0.75,
        distance: 700.,
        ..Camera::default()
    };
    for inset in [0.01, 0.05, 0.1] {
        camera.focus = vec2(-515., -HALF + inset);
        let view = camera.view(&land, SIZE);
        let hit = view.pick(Vec2::splat(0.5), &land).expect("in bounds hit");
        assert!(hit.distance(camera.focus) < 0.01);
        assert!(view.pick(vec2(0.5, 0.49), &land).is_none());
    }
}

#[test]
fn near_plane_clears_slopes_during_low_orbits_in_all_watersheds() {
    use crate::{
        camera::Camera,
        land::{Land, Terrain, inside},
    };
    for kind in Terrain::ALL {
        let land = Land::generate_as(1764, kind);
        for i in 0..4096 {
            let p = vec2(
                (i % 64) as f32 * 156. - 4914.,
                (i / 64) as f32 * 156. - 4914.,
            );
            for distance in [100., 300., 800., 2000., 4200.] {
                let camera = Camera {
                    focus: p,
                    yaw: 2.4 * i as f32,
                    pitch: 0.075,
                    distance,
                };
                let view = camera.view(&land, SIZE);
                if !inside(view.eye.xz()) {
                    continue;
                }
                let forward = (view.target - view.eye).normalize();
                for uv in [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y, Vec2::splat(0.5)] {
                    let ray = view.ray(uv);
                    let near = view.eye + ray * (view.near / ray.dot(forward));
                    assert!(
                        near.y > land.height(near.xz()).max(0.),
                        "{kind:?} {camera:?} at {uv}"
                    );
                }
            }
        }
    }
}

#[test]
fn navigation_keyboard_diagonals_keep_the_same_travel_speed() {
    use crate::camera::Camera;
    use winit::keyboard::KeyCode::*;
    let mut g = Game::new(&Options::parse());
    g.speed = 0;
    let mut first = None;
    for (fps, keys) in [
        (165, vec![KeyW]),
        (165, vec![KeyW, KeyD]),
        (60, vec![ArrowLeft, ArrowDown]),
    ] {
        let start = Camera::street();
        g.camera = start;
        g.goal = start;
        g.keys = keys.into_iter().collect();
        for _ in 0..fps {
            g.tick(1. / fps as f64);
        }
        let travel = g.goal.focus.distance(start.focus);
        let first = *first.get_or_insert(travel);
        assert!((travel / first - 1.).abs() < 0.01, "{travel} {first}");
        g.keys.clear();
        for _ in 0..fps {
            g.tick(1. / fps as f64);
        }
    }
}

#[test]
fn navigation_only_starts_in_the_world_and_releases_over_panels() {
    use crate::desktop::camera_button;
    use winit::event::MouseButton::{Middle, Right};
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut g, &ctx, vec![]);
    let panel = vec2(200., 719.);
    let map = vec2(683., 384.);
    let start = g.goal;
    for button in [Middle, Right] {
        g.motion(panel, SIZE);
        camera_button(&mut g, button, true, SIZE);
        g.zoom(2., SIZE);
        g.motion(map, SIZE);
        assert!(!g.pan && !g.orbit);
        assert_eq!(g.goal.focus, start.focus);
        assert_eq!(g.goal.yaw, start.yaw);
        assert_eq!(g.goal.distance, start.distance);
        camera_button(&mut g, button, true, SIZE);
        assert!(g.pan || g.orbit);
        g.motion(panel, SIZE);
        camera_button(&mut g, button, false, SIZE);
        assert!(!g.pan && !g.orbit);
        g.goal = start;
    }
    g.new_map();
    g.motion(map, SIZE);
    camera_button(&mut g, Right, true, SIZE);
    g.zoom(2., SIZE);
    assert!(!g.orbit && g.goal.distance == start.distance);
}

#[test]
fn navigation_lost_input_cancels_drags_without_a_phantom_release() {
    use crate::desktop::cancel_pointer;
    use winit::keyboard::KeyCode::KeyW;
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    let mut raw = egui::RawInput::default();
    let press = Event::PointerButton {
        pos: egui::pos2(200., 719.),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    };
    ui_frame(&mut g, &ctx, vec![]);
    ui_frame(&mut g, &ctx, vec![press.clone()]);
    assert!(ctx.input(|i| i.pointer.any_down()));
    raw.events.push(press);
    g.motion(vec2(683., 384.), SIZE);
    g.mouse(true, SIZE);
    assert!(g.tools.drag.is_some());
    g.keys.insert(KeyW);
    g.pan = true;
    cancel_pointer(&mut g, &ctx, &mut raw, false);
    assert!(g.tools.drag.is_none() && !g.pan && g.keys.contains(&KeyW));
    assert!(!ctx.input(|i| i.pointer.any_down()) && raw.events.is_empty());
    let start = g.goal;
    g.zoom(2., SIZE);
    g.motion(vec2(784., 384.), SIZE);
    g.mouse(false, SIZE);
    assert!(g.city.roads.edges.is_empty());
    assert_eq!(g.goal.distance, start.distance);
    g.orbit = true;
    cancel_pointer(&mut g, &ctx, &mut raw, true);
    assert!(g.keys.is_empty() && !g.orbit);
    assert_eq!(g.cursor, Vec2::NEG_ONE);
    g.motion(vec2(500., 200.), SIZE);
    assert_eq!(g.goal.yaw, start.yaw);
    assert_eq!(g.goal.focus, start.focus);
}

#[test]
fn navigation_dpi_scales_orbit_and_pixel_scroll_but_keeps_physical_picking() {
    use crate::{camera::Camera, desktop::wheel_lines};
    use winit::{dpi::PhysicalPosition, event::MouseScrollDelta::*};
    let mut g = Game::new(&Options::parse());
    let mut result = None;
    for native in [1., 1.5, 2.] {
        let size = SIZE.map(|x| (x as f32 * native) as u32);
        g.goal = Camera::default();
        g.right_button(false);
        g.motion_scaled(vec2(683., 384.) * native, size, native);
        let pick = g.cursor_world(size).unwrap();
        g.right_button(true);
        g.motion_scaled(vec2(821., 426.) * native, size, native);
        let pixel = PixelDelta(PhysicalPosition::new(0., 64. * native as f64));
        assert_eq!(wheel_lines(pixel, native), 1.);
        assert_eq!(wheel_lines(LineDelta(0., -2.), native), -2.);
        let current = (g.goal.yaw, g.goal.pitch);
        let (first, spot) = *result.get_or_insert((current, pick));
        assert_eq!(current, first);
        assert!(pick.distance(spot) < 0.01);
    }
}

#[test]
fn navigation_synthetic_and_hud_keys_cannot_trigger_world_actions() {
    use crate::desktop::accept_key;
    use winit::{event::ElementState::*, keyboard::KeyCode::*};
    let mut g = Game::new(&Options::parse());
    for key in [F5, F9, F11, Space, KeyW] {
        assert!(!accept_key(&mut g, key, Pressed, true, false));
    }
    for key in [ArrowLeft, Space] {
        assert!(!accept_key(&mut g, key, Pressed, false, true));
        assert!(accept_key(&mut g, key, Pressed, false, false));
        assert!(!accept_key(&mut g, key, Released, true, true));
    }
    assert!(g.keys.is_empty());
    g.new_map();
    assert!(!accept_key(&mut g, KeyW, Pressed, false, true));
    assert!(accept_key(&mut g, Escape, Pressed, false, true));
    g.key(Escape);
    assert!(!g.slots.modal() && g.keys.is_empty());
}

#[test]
fn mouse_edits_are_projected_and_toolbar_does_not_place_roads() {
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut game, &ctx, vec![]);
    let blocks = game.tools.tray.shape(2).center();
    click(&mut game, &ctx, blocks);
    assert_eq!(game.tools.stroke, Stroke::Blocks);
    assert!(game.city.roads.edges.is_empty());
    let a = vec2(-256., -192.);
    let b = Vec2::ZERO;
    drag(&mut game, a, b);
    assert_eq!(game.city.roads.edges.len(), 17);
    assert!(game.city.roads.nodes.contains(&vec2(0., 24.)));
    assert_eq!(game.tools.current, Tool::Road(RoadKind::Street));
    click(&mut game, &ctx, crate::hud::dock::spot("Zones"));
    assert_eq!(game.tools.current, Tool::Zone(Zone::Housing));
    drag(&mut game, a, b);
    assert!(game.city.lots.len() >= 32);
    game.undo();
    assert!(game.city.lots.is_empty());
    assert_eq!(game.city.roads.edges.len(), 17);
}

#[test]
fn power_budget_and_overlay_buttons_accept_pointer_input() {
    use crate::{city::Service, overlay::Layer};
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut game, &ctx, vec![]);
    drag(&mut game, vec2(-192., -64.), vec2(64., -64.));
    click(&mut game, &ctx, crate::hud::dock::spot("Utilities"));
    assert_eq!(game.tools.current, Tool::Place(Service::Power));
    let p = vec2(-96., -42.);
    drag(&mut game, p, p);
    assert_eq!(game.city.sites.len(), 1);
    click(&mut game, &ctx, crate::hud::dock::spot("Budget"));
    {
        let at = game.tools.pane_point(1318., 152.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.city.taxes, [10, 9, 9]);
    click(&mut game, &ctx, crate::hud::dock::spot("Info views"));
    {
        let at = game.tools.pane_point(1256., 189.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.overlay, Layer::Power);
    assert_eq!(game.city.sites.len(), 1);
}

#[test]
fn hud_samples_real_draws_independently_of_city_time() {
    let mut game = Game::new(&Options::parse());
    game.set_speed(0);
    game.tick(6.);
    assert_eq!(game.frame_readout(), "Offscreen render");
    game.observe_frame(1. / 165.);
    assert_eq!(game.frame_readout(), "165 FPS     6.06 ms");
    game.tick(0.25);
    assert_eq!(game.frame_readout(), "165 FPS     6.06 ms");
    game.observe_frame(1.5);
    assert!(game.frame_readout().starts_with("0."));
}

#[test]
fn rendering_frequency_does_not_change_simulation() {
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    game.rebuild();
    let original = game.city.clone();
    game.speed = 0;
    game.tick(0.1);
    assert_eq!(game.city.tick, original.tick);
    game.speed = 1;
    for _ in 0..600 {
        game.tick(1. / 60.);
    }
    let first = game.city.clone();
    game.city = original;
    game.rebuild();
    game.accumulator = 0.;
    for _ in 0..1650 {
        game.tick(1. / 165.);
    }
    assert_eq!(first.tick, game.city.tick);
    assert_eq!(first.cash, game.city.cash);
    assert!(
        first
            .lots
            .iter()
            .zip(&game.city.lots)
            .all(|(a, b)| a.occupied == b.occupied && a.stage == b.stage)
    );
}

#[test]
fn undo_preserves_subsequent_months_and_tax_policy() {
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    game.rebuild();
    let population = game.simulation.stats.population();
    let before = game.city.cash;
    game.tools.choose(Tool::Road(RoadKind::Avenue));
    game.apply_tool(vec2(-320., 32.), vec2(0., 32.));
    let paid = before - game.city.cash;
    assert!(paid > 0);
    game.city.taxes[2] = 11;
    game.simulation.refresh(&game.city);
    for _ in 0..200 {
        game.tick(0.1 / crate::game::CLOCK);
    }
    let current = game.city.cash;
    let new_pop = game.simulation.stats.population();
    assert!(new_pop > population);
    game.undo();
    assert_eq!(game.city.tick, 300);
    assert_eq!(game.city.taxes[2], 11);
    assert_eq!(game.city.cash, current + paid);
    assert_eq!(game.simulation.stats.population(), new_pop);
}

#[test]
fn measure_city_edits() {
    use std::time::Instant;
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::stress(&game.land).unwrap();
    game.rebuild();
    let us = |time: Instant| time.elapsed().as_micros();
    for pass in 0..4 {
        let t = Instant::now();
        let old = game.city.clone();
        let copy = us(t);
        let t = Instant::now();
        let a = vec2(-2440., -768.);
        let b = a + vec2(512., 384.);
        let lines = crate::road::paths(a, b, Stroke::Blocks, None);
        game.city
            .road(&game.land, &lines, RoadKind::Street)
            .unwrap();
        let road = us(t);
        let t = Instant::now();
        let n = game
            .city
            .zone(&game.land, crate::city::Brush { a, b }, Zone::Housing, 3)
            .unwrap();
        assert!(n >= 140);
        let zone = us(t);
        let t = Instant::now();
        game.scene.edit(&game.city, &game.land, &old);
        let geometry = us(t);
        let t = Instant::now();
        game.simulation = crate::simulation::Simulation::new(&game.city, &game.land);
        let sim = us(t);
        let t = Instant::now();
        game.traffic = crate::traffic::Traffic::new(&game.city, &game.land, &game.simulation);
        let traffic = us(t);
        println!(
            "{pass} / {n} lots: us copy={copy} road={road} zone={zone} geometry={geometry} sim={sim} traffic={traffic}"
        );
        game.city = old;
        game.rebuild();
    }
}

#[test]
fn edit_caches_match_full_reconstruction_after_demolition_and_undo() {
    use crate::{city::Service, scene::Scene};
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    game.city.cash = 200_000;
    game.rebuild();
    let mut reference = Scene::grow(&game.land);
    let clock = game.traffic.clock + 2.;
    game.traffic.clock = clock;
    let mut check = |g: &Game| {
        reference.rebuild(&g.city, &g.land);
        assert_eq!(clock, g.traffic.clock);
        let sim = crate::simulation::Simulation::new(&g.city, &g.land);
        assert_eq!(g.simulation.fields.waterfront, sim.fields.waterfront);
        assert_eq!(g.simulation.fields.cells, sim.fields.cells);
        assert_eq!(g.simulation.network.load, sim.network.load);
        for (a, b) in reference.chunks.iter().zip(&g.scene.chunks) {
            assert!(
                a.trees
                    .iter()
                    .zip(&b.trees)
                    .all(|(x, y)| x.cleared == y.cleared)
            );
            assert_eq!(a.construction, b.construction);
            assert!(a.same_garden(b));
            assert_eq!(a.buildings.len(), b.buildings.len());
            assert_eq!(a.parts.len(), b.parts.len());
            for (x, y) in a
                .buildings
                .iter()
                .chain(&a.parts)
                .zip(b.buildings.iter().chain(&b.parts))
            {
                assert_eq!(x.shape, y.shape);
                assert_eq!(x.max_distance, y.max_distance);
                assert_eq!(bytemuck::bytes_of(&x.data), bytemuck::bytes_of(&y.data));
            }
        }
    };
    let p = game.city.lots[3].parcel.pos;
    let s = game.city.sites[1].parcel.pos;
    let a = vec2(-416., 64.);
    let b = vec2(-64., 64.);
    for (tool, start, end) in [
        (Tool::Remove, p, p),
        (Tool::Remove, s, s),
        (Tool::Road(RoadKind::Street), a, b),
        (
            Tool::Place(Service::Water),
            a + vec2(30., 20.),
            a + vec2(30., 20.),
        ),
        (Tool::Zone(Zone::Commerce), a, b + vec2(0., 48.)),
        (
            Tool::Road(RoadKind::Avenue),
            vec2(-832., 384.),
            vec2(1648., 384.),
        ),
        (
            Tool::Road(RoadKind::Street),
            vec2(160., 128.),
            vec2(160., 880.),
        ),
        (
            Tool::Road(RoadKind::Street),
            vec2(160., 384.),
            vec2(-64., 928.),
        ),
        (
            Tool::Road(RoadKind::Avenue),
            vec2(160., 550.),
            vec2(160., 786.),
        ),
        (
            Tool::Zone(Zone::Industry),
            vec2(-820., 350.),
            vec2(-352., 458.),
        ),
        (
            Tool::Zone(Zone::Housing),
            vec2(-820., 350.),
            vec2(-482., 458.),
        ),
    ] {
        let n = game.tools.history.len();
        game.tools.choose(tool);
        game.apply_tool(start, end);
        assert_eq!(game.tools.history.len(), n + 1, "{}", game.tools.message);
        check(&game);
    }
    for _ in 0..11 {
        game.undo();
        check(&game);
    }
}

#[test]
fn inspect_and_clear_pick_the_visible_facade_before_distant_ground() {
    use crate::{
        camera::Camera,
        city::{Lot, Parcel},
    };
    let mut game = Game::new(&Options::parse());
    let parcel = Parcel {
        pos: vec2(-90., -150.),
        front: vec2(-90., -170.),
        size: vec2(27., 28.),
        yaw: 0.,
    };
    let mut lot = Lot::new(parcel, Zone::Commerce, 3, game.city.seed);
    lot.stage = 3;
    lot.age = lot.build_steps();
    game.city.lots.push(lot);
    game.rebuild();
    game.camera = Camera {
        focus: parcel.pos,
        pitch: 0.36,
        distance: 127.,
        yaw: 0.31,
    };
    let v = game.camera.view(&game.land, SIZE);
    let ndc =
        v.vp.project_point3(game.land.ground(parcel.pos) + glam::Vec3::Y * 24.)
            .xy();
    game.cursor = (ndc * vec2(0.5, -0.5) + 0.5) * vec2(SIZE[0] as f32, SIZE[1] as f32);
    assert!(
        !game
            .cursor_world(SIZE)
            .is_some_and(|p| parcel.contains(p, 0.))
    );
    for tool in [Tool::Inspect, Tool::Remove] {
        game.tools.choose(tool);
        assert_eq!(game.target_world(SIZE), Some(parcel.pos));
        game.mouse(true, SIZE);
        game.mouse(false, SIZE);
        if tool == Tool::Inspect {
            assert_eq!(game.tools.selected, Some(parcel.pos));
        }
    }
    assert!(game.city.lots.is_empty());
}

#[test]
fn zoning_ghosts_match_the_committed_lots_including_rezones() {
    use crate::city::Brush;
    let mut g = Game::new(&Options::parse());
    let a = vec2(-256., -192.);
    let b = Vec2::ZERO;
    g.tools.stroke = Stroke::Blocks;
    drag(&mut g, a, b);
    for z in [Zone::Housing, Zone::Commerce] {
        g.tools.choose(Tool::Zone(z));
        g.tools.drag = Some(a);
        let p = g
            .camera
            .view(&g.land, SIZE)
            .vp
            .project_point3(g.land.ground(b))
            .xy();
        g.cursor = (p * vec2(0.5, -0.5) + 0.5) * vec2(SIZE[0] as f32, SIZE[1] as f32);
        let b = g.cursor_world(SIZE).unwrap();
        let plan = g.city.zone_plan(&g.land, Brush { a, b }, z, 1).unwrap();
        g.preview(SIZE);
        let brushed = crate::tools::Look::Brushed as u32 as f32;
        let painted = g
            .tools
            .ground
            .sheets
            .iter()
            .filter(|p| p.scale[3] == brushed)
            .count();
        assert_eq!(painted, plan.len());
        g.mouse(false, SIZE);
        assert_eq!(painted, g.city.lots.iter().filter(|l| l.zone == z).count());
    }
    g.tools.choose(Tool::Road(RoadKind::Street));
    g.city.lots[0].stage = 1;
    let p = g.city.lots[0].parcel.pos;
    let v = g
        .camera
        .view(&g.land, SIZE)
        .vp
        .project_point3(g.land.ground(p))
        .xy();
    g.cursor = (v * vec2(0.5, -0.5) + 0.5) * vec2(SIZE[0] as f32, SIZE[1] as f32);
    g.tools.stroke = Stroke::Line;
    g.tools.drag = Some(p + vec2(98., 22.));
    g.preview(SIZE);
    assert!(matches!(g.tools.feedback, Some(Err(_))));
    let before = g.city.clone();
    g.mouse(false, SIZE);
    assert_eq!(g.city, before);
}

#[test]
fn clicking_a_street_widens_once_and_moves_the_stop_clear_of_frontages() {
    use crate::city::{Brush, Service};
    let mut g = Game::new(&Options::parse());
    let a = vec2(-384., -128.);
    let b = vec2(-128., -128.);
    let start = g.city.cash;
    g.city.road(&g.land, &[[a, b]], RoadKind::Street).unwrap();
    let paid = g.city.cash;
    assert!(start > paid);
    assert!(g.city.road(&g.land, &[[a, b]], RoadKind::Street).is_err());
    assert_eq!(g.city.cash, paid);
    g.city
        .zone(
            &g.land,
            Brush {
                a: a - Vec2::Y * 38.,
                b: b + Vec2::Y * 38.,
            },
            Zone::Housing,
            3,
        )
        .unwrap();
    for lot in &mut g.city.lots {
        lot.stage = 2;
        lot.wealth = 2;
        lot.occupied = lot.capacity();
    }
    let front = g.city.lots[1].parcel.front;
    g.city
        .place(&g.land, front + vec2(0., 2.), Service::Bus)
        .unwrap();
    g.rebuild();
    let before = g.city.clone();
    g.tools.choose(Tool::Road(RoadKind::Avenue));
    let center = (a + b) * 0.5;
    drag(&mut g, center, center);
    assert_eq!(g.city.roads.edges.len(), 1);
    assert_eq!(
        g.city.roads.edges[0].kind,
        RoadKind::Avenue,
        "{}",
        g.tools.message
    );
    assert_eq!(
        g.city.sites[0].parcel.pos.y - before.sites[0].parcel.pos.y,
        4.
    );
    for (l, old) in g.city.lots.iter().zip(&before.lots) {
        assert_eq!(l.stage, 2);
        assert_eq!(l.wealth, 2);
        assert!(l.occupied <= l.capacity() && l.occupied > 0);
        assert!(l.parcel.size.y < old.parcel.size.y);
        assert!(!l.parcel.touches(a, b, 9.));
        assert!(!l.parcel.overlaps(g.city.sites[0].parcel));
        assert!(l.parcel.corners()[1].distance(old.parcel.corners()[1]) < 0.01);
    }
    let now = g.city.clone();
    g.tools.choose(Tool::Road(RoadKind::Highway));
    drag(&mut g, center, center);
    assert_eq!(g.city, now);
    g.undo();
    assert_eq!(g.city, before);
}

#[test]
fn alert_click_locates_the_actual_bottleneck_and_pause_restores_speed() {
    use winit::keyboard::KeyCode;
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::stress(&game.land).unwrap();
    game.rebuild();
    let ctx = egui::Context::default();
    ui_frame(&mut game, &ctx, vec![]);
    let row = game
        .simulation
        .stats
        .unmet
        .iter()
        .filter(|v| **v > 0)
        .count();
    assert!(row < 3 && game.simulation.stats.peak_traffic > 1.);
    click(&mut game, &ctx, crate::hud::dock::advice(row).center());
    assert_eq!(game.tools.current, Tool::Road(RoadKind::Avenue));
    assert_eq!(game.overlay, crate::overlay::Layer::Traffic);
    let (edge, _) = game.city.roads.closest(game.goal.focus, 1.).unwrap();
    assert_eq!(
        game.simulation.network.load[edge],
        game.simulation.stats.peak_traffic
    );
    // Redirect the same alert to an arterial already at its widest.
    let avenue = game
        .city
        .roads
        .edges
        .iter()
        .position(|e| e.kind == RoadKind::Avenue)
        .unwrap();
    game.simulation.network.load[avenue] = 5.;
    game.simulation.stats.peak_traffic = 5.;
    game.simulation.revision += 1;
    game.tools.pane = crate::tools::Pane::None;
    ui_frame(&mut game, &ctx, vec![]);
    click(&mut game, &ctx, crate::hud::dock::advice(row).center());
    assert_eq!(game.tools.current, Tool::Place(crate::city::Service::Metro));
    assert_eq!(
        game.city.roads.closest(game.goal.focus, 1.).unwrap().0,
        avenue
    );
    game.key(KeyCode::Digit3);
    game.key(KeyCode::Space);
    assert_eq!(game.speed, 0);
    game.key(KeyCode::Space);
    assert_eq!(game.speed, 8);
}

#[test]
fn terrain_dialog_consumes_input_and_navigator_moves_without_construction() {
    use crate::land::Terrain;
    use winit::keyboard::KeyCode;
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut g, &ctx, vec![]);
    g.key(KeyCode::KeyL);
    ui_frame(&mut g, &ctx, vec![]);
    click(&mut g, &ctx, egui::pos2(150., 538.));
    assert!(g.goal.focus.x > 1500. && g.goal.focus.y < -800.);
    assert!(g.city.roads.edges.is_empty());
    g.key(KeyCode::KeyL);
    click(&mut g, &ctx, crate::hud::dock::spot("Help"));
    {
        let at = g.tools.pane_point(1205., 494.);
        click(&mut g, &ctx, at);
    }
    assert!(g.slots.draft.is_some());
    ui_frame(&mut g, &ctx, vec![]);
    g.key(KeyCode::Digit3);
    g.tick(1.);
    assert_eq!(g.city.tick, 0);
    assert_eq!(g.speed, 1);
    let old = g.city.clone();
    g.key(KeyCode::Escape);
    assert!(g.slots.draft.is_none() && g.city == old);
    g.new_map();
    ui_frame(&mut g, &ctx, vec![]);
    click(&mut g, &ctx, egui::pos2(776., 321.));
    let draft = g.slots.draft.as_mut().unwrap();
    assert_eq!(draft.terrain, Terrain::Highlands);
    draft.seed = "944".into();
    click(&mut g, &ctx, egui::pos2(918., 568.));
    assert_eq!(g.land.seed, 944);
    assert_eq!(g.land.terrain, Terrain::Highlands);
    assert!(g.slots.draft.is_none() && g.fresh_land);
    assert!(g.city.roads.edges.is_empty());
}

#[test]
fn select_alder_bend_from_the_sample_picker_and_open_its_plan() {
    use crate::play::Start;
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    game.new_map();
    ui_frame(&mut game, &ctx, vec![]);
    click(&mut game, &ctx, egui::pos2(924., 241.));
    click(&mut game, &ctx, egui::pos2(872., 406.));
    assert_eq!(game.slots.draft.as_ref().unwrap().start, Start::Alder);
    assert!(game.city.roads.edges.is_empty());
    click(&mut game, &ctx, egui::pos2(918., 568.));
    assert!(game.slots.draft.is_none());
    assert_eq!(game.speed, 0);
    assert!(game.simulation.stats.population() >= 60000);
    assert!(game.city.districts.valid());
    office(&mut game, &ctx, 0);
    assert!(game.district_map());
    assert!(game.tools.planner.selected.is_some());
    let active = game.tools.planner.selected.unwrap();
    let before = game.city.clone();
    let residents = game.simulation.stats.population();
    let balance = game.simulation.stats.ledger;
    {
        let at = game.tools.pane_point(1320., 304.);
        click(&mut game, &ctx, at);
    }
    assert_ne!(
        game.city.districts.areas[active],
        before.districts.areas[active]
    );
    assert_eq!(game.simulation.stats.population(), residents);
    assert_eq!(game.simulation.stats.ledger, balance);
    assert!(!game.district_map());
    assert!(!game.scene.style_queue.is_empty());
    game.undo();
    assert_eq!(game.city, before);
}

#[test]
fn sample_picker_pauses_without_modifying_the_live_city_before_confirmation() {
    use crate::play::Start;
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    g.new_map();
    ui_frame(&mut g, &ctx, vec![]);
    let draft = g.slots.draft.as_mut().unwrap();
    draft.seed = "invalid".into();
    click(&mut g, &ctx, egui::pos2(924., 241.));
    assert_eq!(g.slots.draft.as_ref().unwrap().start, Start::Town);
    click(&mut g, &ctx, egui::pos2(870., 313.));
    assert_eq!(g.slots.draft.as_ref().unwrap().start, Start::City);
    click(&mut g, &ctx, egui::pos2(870., 344.));
    assert_eq!(g.slots.draft.as_ref().unwrap().start, Start::Valley);
    assert!(g.city.roads.edges.is_empty());
    click(&mut g, &ctx, egui::pos2(762., 241.));
    assert_eq!(g.slots.draft.as_ref().unwrap().seed, "invalid");
    click(&mut g, &ctx, egui::pos2(924., 241.));
    click(&mut g, &ctx, egui::pos2(925., 570.));
    assert!(g.slots.draft.is_none());
    assert!((500..=2000).contains(&g.simulation.stats.population()));
    assert!(g.tools.history.is_empty());
    let tick = g.city.tick;
    g.tick(0.1 / crate::game::CLOCK);
    assert_eq!(g.city.tick, tick);
    g.key(winit::keyboard::KeyCode::Space);
    g.tick(0.1 / crate::game::CLOCK);
    assert!(g.city.tick > tick);
}

#[test]
fn guidance_follows_the_connected_town_and_shortcuts_open_the_matching_tool() {
    use crate::{city::Service, tools::Pane};
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut g, &ctx, vec![]);
    let advice = crate::hud::dock::advice(0).center();
    click(&mut g, &ctx, advice);
    assert_eq!(g.tools.stroke, Stroke::Blocks);
    let a = vec2(-512., -384.);
    let b = Vec2::ZERO;
    g.apply_tool(a, b);
    for (i, k) in [Service::Power, Service::Water, Service::Waste]
        .into_iter()
        .enumerate()
    {
        click(&mut g, &ctx, advice);
        assert_eq!(g.tools.current, Tool::Place(k));
        let position = a + vec2(56. + 128. * i as f32, 22.);
        g.apply_tool(position, position);
        assert_eq!(g.city.sites.len(), i + 1);
    }
    click(&mut g, &ctx, advice);
    assert_eq!(g.tools.current, Tool::Zone(Zone::Housing));
    assert_eq!(g.tools.density, 2);
    g.apply_tool(a, b);
    click(&mut g, &ctx, advice);
    assert_eq!(g.tools.current, Tool::Zone(Zone::Commerce));
    let strip = crate::hud::dock::Dock::new(egui::vec2(1366., 768.));
    for (i, z) in [Zone::Housing, Zone::Commerce, Zone::Industry]
        .into_iter()
        .enumerate()
    {
        click(&mut g, &ctx, strip.demand(false)[i].center());
        assert_eq!(g.tools.current, Tool::Zone(z));
    }
    click(&mut g, &ctx, strip.figures()[1].center());
    assert_eq!(g.tools.pane, Pane::Budget);
    click(&mut g, &ctx, strip.figures()[0].center());
    assert_eq!(g.tools.pane, Pane::City);
}

#[test]
fn a_plant_can_replace_empty_zoning_and_undo_restores_it_but_buildings_are_protected() {
    use crate::city::{Brush, Service};
    let mut g = Game::new(&Options::parse());
    let a = vec2(-384., -96.);
    let b = vec2(0., -96.);
    g.city.road(&g.land, &[[a, b]], RoadKind::Street).unwrap();
    g.city
        .zone(
            &g.land,
            Brush {
                a: a - Vec2::Y * 41.,
                b: b + Vec2::Y * 41.,
            },
            Zone::Housing,
            2,
        )
        .unwrap();
    g.rebuild();
    let cursor = 0.5 * (a + b) + vec2(0., 14.);
    let plan = g.city.site_at(&g.land, cursor, Service::Power).unwrap();
    assert!(plan.vacant.len() >= 2);
    let before = g.city.clone();
    g.tools.choose(Tool::Place(Service::Power));
    g.apply_tool(cursor, cursor);
    assert_eq!(g.city.lots.len() + plan.vacant.len(), before.lots.len());
    assert_eq!(g.city.sites.len(), 1);
    assert!(g.city.lots.iter().all(|l| !plan.parcel.overlaps(l.parcel)));
    g.undo();
    assert_eq!(g.city, before);
    g.city.lots[plan.vacant[0]].stage = 1;
    let protected = g.city.clone();
    assert!(g.city.place(&g.land, cursor, Service::Power).is_err());
    assert_eq!(g.city, protected);
}

#[test]
fn native_dpi_and_resize_keep_hud_readable_and_clicks_off_the_map() {
    use crate::{city::Service, tools::Pane};
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    let tools = [
        Tool::Inspect,
        Tool::Road(RoadKind::Avenue),
        Tool::Zone(Zone::Commerce),
        Tool::Place(Service::School),
        Tool::Place(Service::Metro),
    ];
    for (size, native) in [
        ([900, 600], 1.),
        ([1366, 768], 1.25),
        ([1920, 1080], 1.5),
        ([2560, 1440], 1.25),
        ([3840, 2160], 2.),
    ] {
        let scale = crate::hud::fit(&ctx, size, native);
        let screen = egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(size[0] as f32, size[1] as f32) / scale,
        );
        game.hud = true;
        game.survey.expanded = true;
        for tool in tools {
            game.tools.choose(tool);
            game.tools.pane = Pane::City;
            let frame = |g: &mut Game, events| {
                let mut input = egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                };
                input
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .native_pixels_per_point = Some(native);
                let mut out = ctx.run_ui(input, |ui| g.interface(ui));
                out.textures_delta.clear();
            };
            frame(&mut game, Vec::new());
            assert!((game.tools.pixels - scale).abs() < 0.001);
            for (i, r) in game.tools.blocks.iter().enumerate() {
                assert!(
                    screen.expand(0.1).contains_rect(*r),
                    "{size:?} {tool:?}: {r:?} outside screen"
                );
                for other in &game.tools.blocks[..i] {
                    assert!(
                        !other.shrink(0.5).intersects(*r),
                        "{size:?} {tool:?}: {r:?} overlaps {other:?}"
                    );
                }
                let p = r.center();
                assert!(game.tools.blocks_world(vec2(p.x, p.y) * scale));
            }
            let at = crate::hud::dock::Dock::new(screen.size())
                .find("Budget")
                .unwrap();
            game.cursor = vec2(at.x, at.y) * scale;
            frame(&mut game, vec![Event::PointerMoved(at)]);
            for pressed in [true, false] {
                game.mouse(pressed, size);
                assert!(game.tools.drag.is_none());
                frame(
                    &mut game,
                    vec![Event::PointerButton {
                        pos: at,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    }],
                );
            }
            assert_eq!(game.tools.pane, Pane::Budget);
            assert!(game.city.roads.edges.is_empty());
        }
    }
}

#[test]
fn problem_pin_widens_only_the_marked_street_and_can_be_undone() {
    use crate::tools::Problem;
    let mut g = Game::new(&Options::parse());
    g.city = crate::play::stress(&g.land).unwrap();
    g.rebuild();
    let ctx = egui::Context::default();
    ui_frame(&mut g, &ctx, vec![]);
    click(&mut g, &ctx, crate::hud::dock::advice(1).center());
    g.camera = g.goal;
    ui_frame(&mut g, &ctx, vec![]);
    let Some(Problem::Link {
        index,
        upgrade_cost: Some(price),
    }) = g.tools.problem
    else {
        panic!("No upgrade for congestion alert")
    };
    let before = g.city.clone();
    let load = g.simulation.network.load[index];
    let pos = g.goal.focus;
    // The pin stays open as the player starts drawing an alternative road.
    // Its price and target must stay bound to the marked edge.
    let curve = g.tools.tray.shape(1).center();
    click(&mut g, &ctx, curve);
    assert_eq!(g.tools.stroke, Stroke::Curve);
    g.cursor = vec2(683., 384.);
    g.zoom(-5., SIZE);
    g.camera = g.goal;
    ui_frame(&mut g, &ctx, vec![]);
    // The info selector extends above the map key. Both endpoints must
    // remain on the ground, to the left of that selector.
    for (point, pressed) in [(vec2(890., 362.), true), (vec2(1050., 250.), false)] {
        assert!(!g.tools.blocks_world(point));
        g.cursor = point;
        g.mouse(pressed, SIZE);
    }
    assert!(g.tools.curve.is_some());
    click(&mut g, &ctx, egui::pos2(683., 322.));
    assert_eq!(g.city.cash, before.cash - price);
    assert!(g.tools.curve.is_none());
    assert_eq!(g.city.roads.edges.len(), before.roads.edges.len());
    let (i, _) = g.city.roads.closest(pos, 0.2).unwrap();
    assert_eq!(g.city.roads.edges[i].kind, RoadKind::Avenue);
    assert!(g.simulation.network.load[i] < load);
    assert!(g.tools.problem.is_none());
    assert!(g.tools.message.contains("Road load"));
    g.undo();
    assert_eq!(g.city, before);
}

#[test]
fn map_selection_disarms_demolition_and_empty_land_does_not_hide_advice() {
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut g, &ctx, vec![]);
    click(&mut g, &ctx, crate::hud::dock::spot("Bulldoze"));
    assert_eq!(g.tools.current, Tool::Remove);
    click(&mut g, &ctx, crate::hud::dock::spot("Info views"));
    {
        let at = g.tools.pane_point(1120., 189.);
        click(&mut g, &ctx, at);
    }
    assert_eq!(g.tools.current, Tool::Inspect);
    assert_eq!(g.overlay, crate::overlay::Layer::Traffic);
    g.apply_tool(Vec2::ZERO, Vec2::ZERO);
    ui_frame(&mut g, &ctx, vec![]);
    assert!(g.tools.selected.is_none());
    click(&mut g, &ctx, crate::hud::dock::advice(0).center());
    assert_eq!(g.tools.stroke, Stroke::Blocks);
    let avenue = g.tools.tray.card(1).center();
    click(&mut g, &ctx, avenue);
    assert_eq!(g.tools.current, Tool::Road(RoadKind::Avenue));
    assert_eq!(g.tools.stroke, Stroke::Line);
}

#[test]
fn a_funded_starter_town_can_resume_despite_the_initial_deficit() {
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    g.set_speed(0);
    for step in crate::play::draft(vec2(-640., -576.), 0) {
        use crate::play::Action;
        match step {
            Action::Road(a, b, k, s) => {
                g.tools.choose(Tool::Road(k));
                g.tools.stroke = s;
                g.apply_tool(a, b);
            }
            Action::Place(a, k) => {
                g.tools.choose(Tool::Place(k));
                g.apply_tool(a, a);
            }
            Action::Zone(a, b, k, d) => {
                g.tools.choose(Tool::Zone(k));
                g.tools.density = d;
                g.apply_tool(a, b);
            }
        }
    }
    assert_eq!(g.simulation.stats.unmet, [0; 3]);
    assert!(g.simulation.stats.ledger.net() < 0);
    ui_frame(&mut g, &ctx, vec![]);
    click(&mut g, &ctx, crate::hud::dock::advice(0).center());
    assert_eq!(g.speed, 1);
    g.tick(1. / crate::game::CLOCK);
    assert!(g.simulation.stats.population() > 0);
}

#[test]
fn switching_regions_is_reversible_up_to_the_explicit_discard_button() {
    use winit::keyboard::KeyCode;
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    g.apply_tool(vec2(-512., -384.), vec2(-128., -384.));
    assert!(!g.city.roads.edges.is_empty());
    let old = g.city.clone();
    g.new_map();
    let planned = g.slots.draft.as_ref().unwrap().map().unwrap().0;
    g.new_map();
    assert!(g.slots.replacement.is_some());
    g.tick(2.);
    assert_eq!(g.city, old);
    g.key(KeyCode::Escape);
    assert!(g.slots.replacement.is_none());
    assert!(g.slots.draft.is_some());
    g.new_map();
    ui_frame(&mut g, &ctx, vec![]);
    click(&mut g, &ctx, egui::pos2(801., 439.));
    assert_eq!(g.city.seed, planned);
    assert!(g.city.roads.edges.is_empty() && !g.slots.modal());
}

#[test]
fn an_edit_cannot_leave_the_city_too_large_to_save_or_render() {
    use crate::city::Service;
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    // Only the counts matter for this rejection. Never feed synthetic duplicate
    // facilities to a spatial analysis or scene build.
    game.city.sites.resize(100_000, game.city.sites[0].clone());
    assert!(game.city.within_region_limits());
    let before = game.city.clone();
    game.tools.choose(Tool::Place(Service::Bus));
    let pos = vec2(-528., -4.);
    game.apply_tool(pos, pos);
    assert!(
        game.tools.message.contains("Region limit"),
        "{}",
        game.tools.message
    );
    assert!(game.tools.history.is_empty());
    assert_eq!(game.city, before);
}
