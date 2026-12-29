//! Compare the same two fully serviced districts before and after one road.
//! Use real tools, undo and a second paid connection, then let demand settle.
use super::*;

pub(super) fn run(folder: PathBuf) -> Value {
    let mut opts = Options::parse();
    opts.career = false;
    let mut s = Session::new(opts, folder);
    s.frame();
    s.key(KeyCode::Space);
    let view = Camera {
        focus: vec2(-544., -290.),
        distance: 1270.,
        pitch: 1.46,
        yaw: 0.,
    };
    s.frame_view(view);
    for (x, zone) in [(-1024., Zone::Housing), (-448., Zone::Commerce)] {
        let a = vec2(x, -504.);
        let b = a + vec2(384., 360.);
        s.action(Action::Road(a, b, RoadKind::Street, Stroke::Blocks), None);
        for (kind, shift) in [
            (Service::Power, 46.),
            (Service::Water, 106.),
            (Service::Waste, 164.),
        ] {
            s.action(Action::Place(vec2(x + shift, -118.), kind), None);
        }
        s.action(Action::Zone(a, b, zone, 2), None);
        s.key(KeyCode::Escape);
    }
    s.run_months(5);
    let before = s.game.city.clone();
    let snapshot = &s.game.simulation;
    assert_eq!(snapshot.network.components, 2);
    assert_eq!(snapshot.stats.unmet, [0; 3]);
    let lost = snapshot.network.work.separated;
    assert!(lost > 50, "insufficient separated jobs: {lost}");
    let jobs = snapshot.stats.jobs();
    let population = snapshot.stats.population();
    assert!(
        snapshot
            .conditions
            .iter()
            .all(|c| c.work.nearby == 0 || c.work.separated > 0.)
    );
    let slot = s.checkpoint(1, |s| s.key(KeyCode::F5));
    s.key(KeyCode::KeyU);
    s.record("01-advice");
    s.click(1062., 266.);
    assert_eq!(s.game.overlay, Layer::Work);
    s.frame_view(view);
    s.record("02-separated");
    // Less atmospheric wash at 1.27 km at dusk than at the full-city
    // daytime camera. Both captures use one calibration and tolerance.
    const DUSK: f32 = 0.64;
    let red_blue = s.verify_map("02-separated", DUSK);
    assert!(red_blue["groups"]["homes"]["sampled"].as_u64().unwrap() > 50);
    assert!(red_blue["groups"]["jobs"]["sampled"].as_u64().unwrap() > 50);
    s.key(KeyCode::Escape);
    s.key(KeyCode::Escape);
    let a = vec2(-640., -360.);
    let b = vec2(-448., -360.);
    let connect = Action::Road(a, b, RoadKind::Street, Stroke::Line);
    s.action(connect, None);
    let cost = before.cash - s.game.city.cash;
    assert_eq!(s.game.simulation.network.work.separated, 0);
    s.press("Undo");
    assert!(s.game.city == before);
    assert_eq!(s.game.simulation.network.work.separated, lost);
    s.action(connect, None);
    s.key(KeyCode::Escape);
    s.press("Info views");
    s.pane(1138., 496.);
    assert_eq!(s.game.overlay, Layer::Work);
    let sim = &s.game.simulation;
    assert_eq!(sim.network.components, 1);
    assert_eq!(sim.network.work.separated, 0);
    let near = s
        .game
        .city
        .lots
        .iter()
        .zip(&sim.conditions)
        .filter(|(l, _)| l.zone == Zone::Housing)
        .map(|(_, c)| c.work.nearby)
        .min()
        .unwrap();
    assert!(near > 0);
    s.record("03-connected");
    let green = s.verify_map("03-connected", DUSK);
    s.pane(1271., 496.);
    assert_eq!(s.game.overlay, Layer::Growth);
    s.record("04-opportunities");
    s.key(KeyCode::Escape);
    s.run_months(4);
    let now = &s.game.simulation.stats;
    let after = (now.population(), now.jobs());
    assert!(
        after.0 > population && after.1 > jobs,
        "{after:?} vs {population}, {jobs}"
    );
    s.record("05-recovery");
    s.key(KeyCode::F9);
    assert!(s.game.slots.replacement.is_some());
    s.click(806., 440.);
    assert!(s.game.city == before);
    assert_eq!(s.game.simulation.network.work.separated, lost);
    s.run_months(4);
    let isolated = &s.game.simulation.stats;
    let control = (isolated.population(), isolated.jobs());
    println!(
        "Connected {after:?} vs isolated {control:?}, change from {population} residents and {jobs} jobs"
    );
    assert!(after.0 > control.0 && after.1 > control.1);
    s.record("06-isolated");
    s.gpu.wait();
    json!({"frames":s.frames,"gestures":s.gestures,"separated":lost,"reconnected":0,"cost":cost,
        "least_jobs_in_five_minutes":near,"before":[population,jobs],"after_four_months":after,"isolated_four_months":control,"checkpoint":slot,"colours":[red_blue,green],
        "checkpoints":s.log})
}
