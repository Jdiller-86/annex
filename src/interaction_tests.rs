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
    let _ = ctx.run_ui(input, |ui| game.interface(ui));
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

fn drag(game: &mut Game, a: Vec2, b: Vec2) {
    for (p, pressed) in [(a, true), (b, false)] {
        let v = game.camera.view(&game.land, SIZE);
        let ndc = v.vp.project_point3(game.land.ground(p)).xy();
        game.cursor = (ndc * vec2(0.5, -0.5) + 0.5) * vec2(SIZE[0] as f32, SIZE[1] as f32);
        game.mouse(pressed, SIZE);
    }
}

#[test]
fn mouse_edits_are_projected_and_toolbar_does_not_place_roads() {
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut game, &ctx, vec![]);
    click(&mut game, &ctx, egui::pos2(853., 649.));
    assert_eq!(game.tools.stroke, Stroke::Blocks);
    assert!(game.city.roads.edges.is_empty());
    let a = vec2(-256., -192.);
    let b = Vec2::ZERO;
    drag(&mut game, a, b);
    assert_eq!(game.city.roads.edges.len(), 12);
    assert!(game.city.roads.nodes.contains(&b));
    assert_eq!(game.tools.current, Tool::Road(RoadKind::Street));
    click(&mut game, &ctx, egui::pos2(569., 719.));
    assert_eq!(game.tools.current, Tool::Zone(Zone::Housing));
    drag(&mut game, a, b);
    assert!(game.city.lots.len() >= 32);
    game.undo();
    assert!(game.city.lots.is_empty());
    assert_eq!(game.city.roads.edges.len(), 12);
}

#[test]
fn power_budget_and_overlay_buttons_accept_pointer_input() {
    use crate::{city::Service, overlay::Layer};
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    ui_frame(&mut game, &ctx, vec![]);
    drag(&mut game, vec2(-192., -64.), vec2(64., -64.));
    click(&mut game, &ctx, egui::pos2(645., 719.));
    assert_eq!(game.tools.current, Tool::Place(Service::Power));
    let p = vec2(-96., -42.);
    drag(&mut game, p, p);
    assert_eq!(game.city.sites.len(), 1);
    click(&mut game, &ctx, egui::pos2(243., 109.));
    click(&mut game, &ctx, egui::pos2(1318., 152.));
    assert_eq!(game.city.taxes, [10, 9, 9]);
    click(&mut game, &ctx, egui::pos2(143., 109.));
    click(&mut game, &ctx, egui::pos2(1256., 189.));
    assert_eq!(game.overlay, Layer::Power);
    assert_eq!(game.city.sites.len(), 1);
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
        game.tick(0.1);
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
