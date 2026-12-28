use super::*;
use crate::{
    camera::Camera,
    overlay::Layer,
    road::interchange::{Design, Layout},
};
use winit::keyboard::KeyCode;

fn point(g: &Game, p: glam::Vec3) -> Vec2 {
    let v = g.camera.view(&g.land, SIZE);
    (v.vp.project_point3(p).xy() * vec2(0.5, -0.5) + 0.5) * vec2(1366., 768.)
}

#[test]
fn interchange_toolbar_quotes_click_builds_one_transaction_and_preserves_stroke_controls() {
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    g.camera = Camera {
        focus: Vec2::ZERO,
        distance: 1200.,
        pitch: 1.52,
        yaw: 0.,
    };
    ui_frame(&mut g, &ctx, vec![]);
    let highway = g.tools.tray.card(2).center();
    click(&mut g, &ctx, highway);
    drag(&mut g, vec2(-384., 0.), vec2(384., 0.));
    let base = g.city.clone();
    assert_eq!(base.roads.edges.len(), 1);
    for (card, design) in [
        (3, Design::Diamond),
        (4, Design::Overpass),
        (5, Design::Ramps),
    ] {
        let at = g.tools.tray.card(card).center();
        click(&mut g, &ctx, at);
        assert_eq!(g.tools.current, Tool::Junction(design));
        assert_eq!(g.city, base);
        let plan = Layout::at(&base.roads, design, Vec2::ZERO, Vec2::ZERO, true)
            .plan(&base, &g.land)
            .unwrap();
        g.cursor = point(&g, g.land.ground(vec2(3., 11.)));
        g.preview(SIZE);
        assert!(
            g.tools
                .feedback
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .contains(&crate::hud::money(plan.cost))
        );
        assert_eq!(g.city, base);
        g.mouse(true, SIZE);
        g.mouse(false, SIZE);
        assert_eq!(g.city.cash, base.cash - plan.cost, "{}", g.tools.message);
        assert_eq!(g.tools.history.len(), 2);
        assert_eq!(
            g.simulation.network.components,
            if design == Design::Overpass { 2 } else { 1 }
        );
        let built = g.city.clone();
        drag(&mut g, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.city, built);
        assert_eq!(g.tools.history.len(), 2);
        click(&mut g, &ctx, crate::hud::dock::spot("Undo"));
        assert_eq!(g.city, base);
        assert_eq!(g.tools.history.len(), 1);
    }
    let curve = g.tools.tray.option(6, 1).center();
    click(&mut g, &ctx, curve);
    assert_eq!(g.tools.current, Tool::Road(RoadKind::Highway));
    assert_eq!(g.tools.stroke, Stroke::Curve);
    for design in [
        Design::Diamond,
        Design::Overpass,
        Design::Ramps,
        Design::Diamond,
    ] {
        g.key(KeyCode::KeyI);
        assert_eq!(g.tools.current, Tool::Junction(design));
    }
    let blocks = g.tools.tray.option(6, 2).center();
    click(&mut g, &ctx, blocks);
    assert_eq!(g.tools.current, Tool::Road(RoadKind::Highway));
    assert_eq!(g.tools.stroke, Stroke::Blocks);
    assert_eq!(g.city, base);
}

#[test]
fn interchange_bulldozer_hits_the_visible_flyover_then_undo_restores_every_link() {
    let mut g = Game::new(&Options::parse());
    g.key(KeyCode::KeyI);
    g.apply_tool(Vec2::ZERO, Vec2::ZERO);
    let junction = g.city.clone();
    assert!(g.scene.has_flyover);
    g.key(KeyCode::KeyB);
    let aim = vec2(36., 4.);
    g.camera = Camera {
        focus: aim,
        distance: 130.,
        pitch: 0.19,
        yaw: 0.,
    };
    g.cursor = point(&g, g.land.ground(aim) + glam::Vec3::Y * 9.);
    assert!(g.cursor_world(SIZE).unwrap().distance(aim) > 20.);
    g.tools.choose(Tool::Road(RoadKind::Street));
    assert!(g.target_world(SIZE).unwrap().distance(aim) < 6.);
    g.mouse(true, SIZE);
    g.mouse(false, SIZE);
    assert_eq!(g.city, junction);
    assert_eq!(g.tools.history.len(), 1);
    g.key(KeyCode::KeyB);
    for layer in [Layer::None, Layer::Traffic] {
        g.overlay = layer;
        assert!(g.target_world(SIZE).unwrap().distance(aim) < 6.);
        g.preview(SIZE);
        assert!(
            g.tools
                .feedback
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .contains("entire junction")
        );
        g.mouse(true, SIZE);
        g.mouse(false, SIZE);
        assert!(g.city.roads.edges.is_empty());
        assert!(!g.scene.has_flyover);
        assert_eq!(g.simulation.network.components, 0);
        g.undo();
        assert_eq!(g.city, junction);
        assert_eq!(g.simulation.network.components, 1);
        assert!(g.scene.has_flyover);
    }
    g.undo();
    assert_eq!(g.city, crate::city::City::empty(g.land.seed));
}

#[test]
fn interchange_free_rotation_respects_shift_cancel_and_existing_road_snaps() {
    let mut g = Game::new(&Options::parse());
    g.camera = Camera {
        focus: Vec2::ZERO,
        distance: 1200.,
        pitch: 1.52,
        yaw: 0.,
    };
    g.key(KeyCode::KeyI);
    let from = vec2(-49., 33.);
    let to = vec2(109., 98.);
    g.cursor = point(&g, g.land.ground(from));
    g.mouse(true, SIZE);
    g.key(KeyCode::Escape);
    g.mouse(false, SIZE);
    assert!(g.city.roads.edges.is_empty());
    g.key(KeyCode::KeyI);
    g.keys.insert(KeyCode::ShiftLeft);
    drag(&mut g, from, to);
    let [a, b] = g.city.roads.ends(g.city.roads.edges[0]);
    assert!(((a + b) * 0.5).distance(from) < 0.08);
    assert!((b - a).normalize().dot((to - from).normalize()) > 0.99999);
    g.city.roads.validate_junctions().unwrap();
}
