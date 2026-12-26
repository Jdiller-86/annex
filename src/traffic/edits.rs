use super::*;
use crate::{
    camera::Camera,
    city::{Brush, Zone},
    game::{Game, Options},
    tools::Tool,
};
use glam::vec2;

#[test]
fn transit_coaches_keep_the_chosen_livery_on_the_corridor_and_stop_when_paused() {
    use crate::transit::{Level, Line as Order, Mode};
    let land = Land::generate(1764);
    let mut city = crate::play::starter(&land).unwrap();
    let mut traffic = Traffic::new(&city, &land, &Simulation::new(&city, &land));
    let stops = city
        .sites
        .iter()
        .enumerate()
        .filter_map(|(i, s)| (s.kind == Service::Bus).then_some(i))
        .collect();
    city.transit_lines.push(Order {
        name: "Mainline".into(),
        mode: Mode::Bus,
        color: 4,
        level: Level::Regular,
        stops,
    });
    let sim = Simulation::new(&city, &land);
    traffic.refresh_edit(&city, &sim);
    let color = city.transit_lines[0].color_rgb();
    let path = sim.network.lines.runs[0].path.as_ref().unwrap();
    for edge in &path.edges {
        assert!(
            traffic
                .lines
                .iter()
                .any(|l| l.segments.iter().any(|s| s.edge == *edge)
                    && l.bus
                    && l.livery == Some(color))
        );
    }
    city.transit_lines[0].level = Level::Paused;
    traffic.refresh_edit(&city, &Simulation::new(&city, &land));
    assert!(traffic.lines.iter().all(|l| !l.bus && l.livery.is_none()));
    city.transit_lines.clear();
    traffic.refresh_edit(&city, &Simulation::new(&city, &land));
    assert!(traffic.lines.iter().any(|l| l.bus && l.livery.is_none()));
}

#[test]
fn edited_routes_match_fresh_grades_signals_walks_and_loads() {
    let land = Land::generate(1764);
    let original = crate::play::starter(&land).unwrap();
    let mut city = original.clone();
    let mut traffic = Traffic::new(&city, &land, &Simulation::new(&city, &land));
    let mut previous = city.roads.clone();
    let mut check = |city: &City| {
        let sim = Simulation::new(city, &land);
        traffic.edit_roads(&city.roads, &previous, &land);
        traffic.refresh_edit(city, &sim);
        let fresh = Traffic::new(city, &land, &sim);
        assert_eq!(traffic.lines, fresh.lines);
        assert_eq!(traffic.activity, fresh.activity);
        previous = city.roads.clone();
    };
    let a = vec2(-960., 448.);
    let b = vec2(1648., 448.);
    city.roads.build(&[[a, b]], RoadKind::Street);
    check(&city);
    // Extending the origin reverses traversal of the surviving river span.
    city.roads
        .build(&[[a - vec2(224., 55.), a]], RoadKind::Street);
    check(&city);
    city.roads
        .build(&[[vec2(-784., 340.), vec2(-448., 640.)]], RoadKind::Avenue);
    check(&city);
    city.roads.build(&[[a, b]], RoadKind::Avenue);
    check(&city);
    city.roads.edges.remove(0);
    check(&city);
    check(&original);
    check(&City::empty(land.seed));
    check(&original);
}

#[test]
fn joining_and_separating_stops_updates_both_bus_routes() {
    let land = Land::generate(1764);
    let mut separate = City::empty(land.seed);
    let left = vec2(-760., -288.);
    let right = vec2(-520., -288.);
    let run = Vec2::X * 96.;
    for p in [left, right] {
        separate
            .road(&land, &[[p - run, p + run]], RoadKind::Avenue)
            .unwrap();
        separate
            .place(&land, p + Vec2::Y * 4., Service::Bus)
            .unwrap();
    }
    let mut joined = separate.clone();
    joined
        .road(&land, &[[left + run, right - run]], RoadKind::Street)
        .unwrap();
    let mut traffic = Traffic::new(&separate, &land, &Simulation::new(&separate, &land));
    traffic.animate(17.);
    let progress: Vec<_> = traffic.lines.iter().map(|l| l.advance).collect();
    for (old, city, active) in [(&separate, &joined, true), (&joined, &separate, false)] {
        traffic.edit_roads(&city.roads, &old.roads, &land);
        traffic.refresh_edit(city, &Simulation::new(city, &land));
        for (i, line) in traffic.lines.iter().enumerate() {
            if line.kind == RoadKind::Avenue {
                assert_eq!(line.advance, progress[i]);
                assert_eq!(line.bus, active);
            } else {
                assert!(!line.bus);
            }
        }
    }
}

#[test]
fn distant_edits_and_undo_preserve_moving_cars_and_pedestrians() {
    let mut game = Game::new(&Options::parse());
    let focus = vec2(-640., -288.);
    let remote = focus - Vec2::X * 800.;
    let [a, b] = [focus - Vec2::X * 160., focus + Vec2::X * 160.];
    game.city
        .road(
            &game.land,
            &[[remote - Vec2::X * 120., remote + Vec2::X * 120.], [a, b]],
            RoadKind::Avenue,
        )
        .unwrap();
    game.city
        .place(&game.land, remote - vec2(55., 4.), Service::Bus)
        .unwrap();
    let brush = Brush {
        a: a - Vec2::Y * 45.,
        b: b + Vec2::Y * 45.,
    };
    game.city
        .zone(&game.land, brush, Zone::Commerce, 2)
        .unwrap();
    for lot in &mut game.city.lots {
        lot.stage = 2;
        lot.occupied = 120;
    }
    game.rebuild();
    let view = Camera {
        focus,
        distance: 145.,
        yaw: 0.,
        pitch: 1.54,
    }
    .view(&game.land, [1600, 900]);
    let draw = |traffic: &Traffic| {
        let mut batch = Batches::default();
        traffic.draw(&view, &mut batch);
        assert!(!batch.groups[Shape::Pedestrian as usize].is_empty());
        assert!(
            Shape::VEHICLES
                .iter()
                .any(|&s| !batch.groups[s as usize].is_empty())
        );
        batch
            .groups
            .map(|g| bytemuck::cast_slice::<Instance, u8>(&g).to_vec())
    };
    game.traffic.animate(17.25);
    let before = draw(&game.traffic);
    let clock = game.traffic.clock;
    let stop = remote + vec2(55., 4.);
    for (tool, start, end) in [
        (Tool::Remove, remote, remote),
        (
            Tool::Road(RoadKind::Street),
            remote - Vec2::Y * 96.,
            remote + Vec2::Y * 96.,
        ),
        (Tool::Place(Service::Bus), stop, stop),
    ] {
        game.tools.choose(tool);
        game.apply_tool(start, end);
        assert_eq!(game.tools.history.len(), 1, "{}", game.tools.message);
        assert_eq!(game.traffic.clock, clock);
        assert!(
            draw(&game.traffic) == before,
            "traffic jumped after {tool:?}"
        );
        if tool == Tool::Place(Service::Bus) {
            let avenue = &game.traffic.lines[0];
            assert_eq!(
                avenue.lanes.iter().map(|l| l.bus).collect::<Vec<_>>(),
                [false, false, true, true]
            );
        }
        game.undo();
        assert!(game.traffic.lines.iter().all(|l| !l.bus));
        assert!(
            draw(&game.traffic) == before,
            "traffic jumped undoing {tool:?}"
        );
    }
    game.traffic.animate(0.25);
    let after = draw(&game.traffic);
    assert!(
        Shape::VEHICLES
            .iter()
            .any(|&s| after[s as usize] != before[s as usize])
    );
}
