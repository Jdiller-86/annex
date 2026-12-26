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
    click(&mut game, &ctx, egui::pos2(683., 719.));
    assert_eq!(game.tools.current, Tool::Zone(Zone::Housing));
    drag(&mut game, a, b);
    assert!(game.city.lots.len() >= 32);
    game.undo();
    assert!(game.city.lots.is_empty());
    assert_eq!(game.city.roads.edges.len(), 12);
}
