use super::*;
use crate::{
    camera::{Camera, View},
    game::{Game, Options},
    land::world,
    overlay::Layer,
    road::{RoadKind, interchange::Design},
    tools::Tool,
};
use glam::{Vec2Swizzles, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

const SIZE: [u32; 2] = [1040, 585];
const CENTER: Vec2 = vec2(-1792., -640.);

fn street(focus: Vec2, yaw: f32, distance: f32) -> Camera {
    Camera {
        focus,
        distance,
        pitch: 4.35_f32.to_radians(),
        yaw,
    }
}

fn diamond() -> Game {
    let mut opts = Options::parse();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    opts.save_path = Some(
        std::env::temp_dir().join(format!("annex-camera-{}-{nonce}.annex", std::process::id())),
    );
    let mut g = Game::new(&opts);
    g.tools.choose(Tool::Junction(Design::Diamond));
    g.apply_tool(CENTER, CENTER + Vec2::Y * 64.);
    assert!(g.scene.has_flyover, "{}", g.tools.message);
    g
}

fn lens(view: &View) -> [Vec3; 5] {
    let forward = (view.target - view.eye).normalize();
    let mut points = [view.eye; 5];
    for (point, uv) in points
        .iter_mut()
        .zip([Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y])
    {
        let ray = view.ray(uv);
        *point += ray * (view.near / ray.dot(forward));
    }
    points
}

#[test]
fn sloping_highway_clears_the_lens_and_picks_the_visible_road() {
    let mut g = diamond();
    g.jump_to_view(Camera::framing("-1796,-724,21,4.35,180", &[None; 3]).unwrap());
    let raw = g.camera.view(&g.land, SIZE);
    let view = g.view(SIZE);
    assert!(view.eye.y > raw.eye.y + 1.);
    let deck = g
        .scene
        .chunks
        .iter()
        .flat_map(|c| &c.decks)
        .find(|d| (view.eye.xz() - d.center).abs().cmple(d.half.yx()).all())
        .unwrap();
    let height = |xz: Vec2| deck.top + (xz - deck.center).dot(deck.axis) * deck.grade;
    for point in lens(&view) {
        assert!(point.y > height(point.xz()) + 1.5);
    }
    let lane = view.eye.xz() + Vec2::Y * 6.;
    let ndc = view.vp.project_point3(world(lane, height(lane)));
    g.cursor = (ndc.xy() * vec2(0.5, -0.5) + 0.5) * vec2(1040., 585.);
    g.tools.choose(Tool::Remove);
    for layer in [Layer::None, Layer::Traffic] {
        g.overlay = layer;
        let hit = g.target_world(SIZE).unwrap();
        assert!(
            hit.distance(vec2(CENTER.x, lane.y)) < 0.02,
            "{hit:?} {lane:?}"
        );
    }
}

#[test]
fn clear_cross_street_and_high_orbits_leave_the_view_unchanged() {
    let mut g = diamond();
    for cam in [
        street(CENTER + Vec2::X * 19., -FRAC_PI_2, 21.),
        street(CENTER, FRAC_PI_2, 8.),
        street(CENTER, FRAC_PI_2, 15.),
        street(CENTER + vec2(60., -24.), 0., 24.),
        Camera {
            focus: CENTER,
            distance: 254.,
            pitch: 0.33,
            yaw: -1.3,
        },
        Camera::map(),
    ] {
        g.camera = cam;
        let original = cam.view(&g.land, SIZE);
        assert_eq!(g.view(SIZE).vp, original.vp);
    }
}

#[test]
fn moving_over_the_causeway_clears_the_water_deck() {
    let mut g = Game::new(&Options::parse());
    g.tools.choose(Tool::Road(RoadKind::Highway));
    g.apply_tool(vec2(-2912., 3904.), vec2(-3936., 4240.));
    assert!(!g.city.roads.edges.is_empty(), "{}", g.tools.message);
    g.camera = street(vec2(-3460., 4088.), 108.17_f32.to_radians(), 21.);
    let view = g.view(SIZE);
    for p in lens(&view) {
        assert!(p.y >= 5.2, "{p:?}");
    }
}

#[test]
fn camera_clearance_follows_tool_edits_undo_and_restore() {
    let mut g = diamond();
    g.jump_to_view(street(vec2(-1796., -724.), PI, 21.));
    let original = g.tracked_view(SIZE).vp;
    let path = g.slots.path();
    g.save();
    assert!(
        !std::fs::read_to_string(&path)
            .unwrap()
            .contains("deck_levels")
    );
    g.tools.choose(Tool::Remove);
    g.apply_tool(CENTER, CENTER);
    assert_eq!(g.view(SIZE).vp, g.camera.view(&g.land, SIZE).vp);
    assert_ne!(g.view(SIZE).vp, original);
    g.undo();
    assert_eq!(g.view(SIZE).vp, original);
    g.undo();
    assert_eq!(g.view(SIZE).vp, g.camera.view(&g.land, SIZE).vp);
    g.restore(false).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(g.view(SIZE).vp, original);
}

#[test]
fn pans_and_orbits_do_not_pop_between_levels() {
    let mut g = diamond();
    let mut sweep = |cameras: &mut dyn Iterator<Item = Camera>| {
        g.jump_to_view(cameras.next().unwrap());
        let mut prior = g.tracked_view(SIZE).eye;
        for camera in cameras {
            g.camera = camera;
            let view = g.tracked_view(SIZE);
            let eye = view.eye;
            assert!(
                (eye.y - prior.y).abs() < 0.6,
                "{camera:?}: {prior:?} -> {eye:?}"
            );
            assert!(eye.y >= g.land.height(eye.xz()) + 1.84);
            prior = eye;
        }
    };
    for d in [4., 10., 21., 24., 38., 60., 80.] {
        sweep(&mut (-1000..=1000).map(|i| street(CENTER + vec2(-4., i as f32 * 0.2), PI, d)));
        sweep(
            &mut (-500..=500).map(|i| street(CENTER + Vec2::X * (i as f32 * 0.2), -FRAC_PI_2, d)),
        );
        for offset in [Vec2::ZERO, vec2(19., 0.), vec2(-4., -84.), vec2(36., -8.)] {
            sweep(
                &mut (0..=1440).map(|i| street(CENTER + offset, (i as f32 * 0.25).to_radians(), d)),
            );
        }
    }
}

#[test]
fn identical_orbits_on_opposite_levels_survive_pins_and_v1_reload() {
    let mut g = diamond();
    let pose = |z| street(CENTER + vec2(-4., z), 0., 10.);
    // Arrive on the mainline. Opening this short orbit from scratch would
    // instead put the lens on the unobstructed lower street.
    for z in -140..=0 {
        g.camera = pose(z as f32);
        g.tracked_view(SIZE);
    }
    let upper = g.view(SIZE);
    g.pin_view(0, false, false);
    g.jump_to_view(pose(0.));
    let lower = g.tracked_view(SIZE);
    assert!(lower.eye.y + 6. < upper.eye.y);
    g.pin_view(1, false, false);
    assert_eq!(g.views[0], g.views[1]);
    for z in 1..=24 {
        g.camera = pose(-(z as f32));
        g.tracked_view(SIZE);
    }
    let beneath = g.view(SIZE);
    g.pin_view(2, false, false);
    g.pin_view(0, false, false);
    assert_eq!(g.tracked_view(SIZE).vp, upper.vp);
    g.save();
    let path = g.slots.path();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!(
        json["deck_levels"],
        serde_json::json!(["Upper", "Upper", null, "Lower"])
    );
    g.jump_to_view(Camera::map());
    for i in 0..3 {
        g.pin_view(i, false, true);
    }
    assert_eq!(g.deck_pins, [None; 3]);
    g.restore(false).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(g.tracked_view(SIZE).vp, upper.vp);
    for (i, expected) in [(1, lower), (0, upper), (2, beneath)] {
        g.pin_view(i, false, false);
        assert_eq!(g.tracked_view(SIZE).vp, expected.vp);
        g.jump_to_view(Camera::map());
        g.frame_argument(["f6", "f7", "f8"][i]).unwrap();
        assert_eq!(g.tracked_view(SIZE).vp, expected.vp);
    }
}
