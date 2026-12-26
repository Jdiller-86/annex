//! GPU replay of the same road toolbar, placement and undo paths used on
//! desktop. Explicit opt-in so the usual suite needs no graphics adapter.
use super::*;
use crate::road::{
    RoadKind::*,
    Stroke,
    interchange::{Design, Part},
};

#[test]
#[ignore = "requires an offscreen wgpu adapter"]
fn capture_interchanges() {
    let mut s = Session::new(Options::parse(), "artifacts/interchanges".into());
    s.frame();
    s.key(KeyCode::Space);
    let center = vec2(-480., 0.);
    let cam = |offset, distance, pitch, yaw| Camera {
        focus: center + offset,
        distance,
        pitch,
        yaw,
    };
    let top = cam(Vec2::ZERO, 1490., 1.52, 0.);
    let cross = Action::Road(
        center - Vec2::Y * 256.,
        center + Vec2::Y * 256.,
        Avenue,
        Stroke::Line,
    );
    s.frame_view(top);
    s.action(
        Action::Road(
            center - Vec2::X * 384.,
            center + Vec2::X * 384.,
            Highway,
            Stroke::Line,
        ),
        None,
    );
    let line = s.game.city.clone();
    s.action(cross, None);
    let crossing = s.game.city.clone();
    let choose = |s: &mut Session, x, design| {
        s.toolbar(1);
        s.click(587., 649.);
        s.click(x, 599.);
        assert_eq!(s.game.tools.current, Tool::Junction(design));
    };
    choose(&mut s, 737., Design::Overpass);
    s.drag(center, center, None);
    assert_eq!(
        s.game.simulation.network.components, 2,
        "{}",
        s.game.tools.message
    );
    s.key(KeyCode::F2);
    s.frame_view(cam(Vec2::ZERO, 316., 0.54, 0.52));
    s.record("01-overpass");
    s.key(KeyCode::F2);
    let overpass = s.game.city.clone();
    s.frame_view(cam(vec2(0., 58.), 617., 0.95, -0.38));
    choose(&mut s, 610., Design::Diamond);
    s.cursor(s.project(center));
    s.record("01a-add-ramps");
    let quote = s.game.tools.feedback.clone().unwrap().unwrap();
    assert!(quote.contains("add ramps"), "{quote}");
    s.drag(center, center, None);
    assert_eq!(s.game.simulation.network.components, 1);
    assert!(quote.contains(&crate::hud::money(overpass.cash - s.game.city.cash)));
    s.toolbar(7);
    assert_eq!(s.game.city, overpass);
    assert_eq!(s.game.simulation.network.components, 2);
    s.toolbar(7);
    assert_eq!(s.game.city, crossing);
    s.toolbar(7);
    assert_eq!(s.game.city, line);
    s.frame_view(cam(Vec2::ZERO, 540., 1.2, 0.));
    choose(&mut s, 864., Design::Ramps);
    s.drag(center, center - Vec2::Y * 80., Some("02-ramp-preview"));
    assert_eq!(s.game.simulation.network.components, 1);
    assert!(s.game.city.roads.nodes.contains(&(center - Vec2::Y * 144.)));
    s.key(KeyCode::F2);
    s.frame_view(cam(vec2(0., -55.), 338., 0.98, -0.32));
    s.record("03-ramp-pair");
    s.key(KeyCode::F2);
    s.toolbar(7);
    assert_eq!(s.game.city, line);
    s.frame_view(top);
    s.action(cross, None);
    s.frame_view(cam(vec2(0., 62.), 674., 1.13, 0.));
    choose(&mut s, 610., Design::Diamond);
    let near = center + vec2(7., -4.);
    s.cursor(s.project(near));
    s.record("04-diamond-preview");
    let preview = s.game.tools.feedback.clone().unwrap().unwrap();
    let cash = s.game.city.cash;
    s.drag(near, near, None);
    assert!(s.game.city.cash < cash, "{}", s.game.tools.message);
    assert!(preview.contains(&crate::hud::money(cash - s.game.city.cash)));
    assert_eq!(s.game.simulation.network.components, 1);
    s.key(KeyCode::Escape);
    s.key(KeyCode::F2);
    s.frame_view(cam(Vec2::ZERO, 375., 1.33, 0.));
    s.record("05-diamond");
    s.key(KeyCode::F2);

    // Surround the interchange with four ordinary districts on the same
    // starting budget. Let the simulation supply all development and flow.
    for (a, b, zone) in [
        (vec2(-768., -192.), vec2(-384., 192.), Zone::Housing),
        (vec2(384., -192.), vec2(768., 192.), Zone::Commerce),
        (vec2(-192., -544.), vec2(192., -256.), Zone::Industry),
        (vec2(-192., 256.), vec2(192., 544.), Zone::Housing),
    ] {
        let a = a + center;
        let b = b + center;
        s.top(a - vec2(128., 96.));
        s.action(Action::Road(a, b, Street, Stroke::Blocks), None);
        if zone == Zone::Industry {
            for (kind, x) in [
                (Service::Power, 44.),
                (Service::Water, 104.),
                (Service::Waste, 180.),
            ] {
                s.action(Action::Place(a + vec2(x, 21.), kind), None);
            }
        } else if zone == Zone::Housing {
            for (kind, x) in [
                (Service::School, 46.),
                (Service::Health, 102.),
                (Service::Park, 224.),
            ] {
                s.action(Action::Place(a + vec2(x, 23.), kind), None);
            }
        }
        s.action(Action::Zone(a, b, zone, 3), None);
    }
    s.key(KeyCode::Escape);
    s.key(KeyCode::Digit3);
    for _ in 0..280 {
        s.game.tick(0.125);
    }
    s.key(KeyCode::Space);
    assert!(s.game.simulation.stats.population() > 0);
    if !(6.0..18.0).contains(&s.game.hour) {
        s.key(KeyCode::KeyN);
    }
    for part in [Part::Main(Design::Diamond), Part::Lower, Part::Ramp] {
        assert!(
            s.game
                .city
                .roads
                .edges
                .iter()
                .zip(&s.game.simulation.network.load)
                .any(|(e, &load)| e.part() == Some(part) && load > 0.),
            "{part:?} has no traffic"
        );
    }
    s.key(KeyCode::F2);
    for (name, camera) in [
        ("06-districts", cam(Vec2::ZERO, 571., 0.79, 0.42)),
        ("07-flyover", cam(Vec2::ZERO, 209., 0.405, -0.62)),
        ("08-underpass", cam(vec2(-4., 0.), 38., 0.085, 0.037)),
        ("09-deck", cam(Vec2::ZERO, 117., 0.23, 1.23)),
        ("10-exit", cam(vec2(-127., 52.), 140., 0.72, -0.26)),
        ("10a-approach", cam(vec2(-186., 4.), 65., 0.11, -1.50)),
        ("10b-overview", cam(Vec2::ZERO, 281., 0.54, 0.46)),
    ] {
        s.frame_view(camera);
        s.record(name);
    }
    s.key(KeyCode::KeyN);
    s.frame_view(cam(Vec2::ZERO, 281., 0.54, 0.46));
    s.record("11-night");
    s.frame_view(cam(Vec2::ZERO, 117., 0.23, 1.23));
    s.record("12-night-deck");
    s.frame_view(cam(vec2(-186., 4.), 65., 0.11, -1.50));
    s.record("13-night-approach");
    fs::write(
        s.folder.join("junctions.json"),
        serde_json::to_vec_pretty(&s.log).unwrap(),
    )
    .unwrap();
}
