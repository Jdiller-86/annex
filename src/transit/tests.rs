use super::*;
use crate::{
    city::{Lot, Parcel, Site, Zone},
    game::{Game, Options},
    land::Land,
    road::RoadKind,
    simulation::{MONTH, Network, Simulation},
};
use glam::{Vec2, vec2};

fn stop(front: Vec2, kind: Service) -> Site {
    Site {
        kind,
        parcel: Parcel {
            front,
            pos: front + vec2(0., 4.),
            yaw: 0.,
            size: vec2(5., 2.),
        },
    }
}

fn service(mode: Mode, stops: &[usize]) -> Line {
    Line {
        name: format!("{} 1", mode.name()),
        mode,
        stops: stops.to_vec(),
        color: 0,
        level: Level::Regular,
    }
}

fn corner(mode: Mode) -> City {
    let mut city = City::empty(1764);
    let turn = vec2(500., 0.);
    city.roads.build(
        &[[Vec2::ZERO, turn], [turn, vec2(500., 400.)]],
        RoadKind::Street,
    );
    city.sites = [vec2(40., 0.), vec2(120., 0.), vec2(500., 315.)]
        .map(|front| stop(front, mode.service()))
        .into();
    city.transit_lines.push(service(mode, &[0, 1, 2]));
    city
}

#[test]
fn paths_include_partial_links_and_follow_order_in_both_directions() {
    let city = corner(Mode::Bus);
    let net = Network::new(&city);
    let mut line = city.transit_lines[0].clone();
    let run = net.line_path(&city, &line).unwrap();
    assert_eq!(run.edges, [0, 0, 1]);
    assert_eq!(run.stop_distances, [0., 80., 775.]);
    assert_eq!(run.at(0.), vec2(40., 0.));
    assert!(run.at(470.).distance(vec2(500., 10.)) < 0.001);
    assert_eq!(run.at(1000.), vec2(500., 315.));
    line.stops.reverse();
    let back = net.line_path(&city, &line).unwrap();
    assert!(run.points.iter().eq(back.points.iter().rev()));
    assert_eq!(line.operating_cost(&run), line.operating_cost(&back));
    let metro = corner(Mode::Metro);
    let path = Network::new(&metro)
        .line_path(&metro, &metro.transit_lines[0])
        .unwrap();
    assert!(path.edges.is_empty() && path.length() < run.length());
    assert_eq!(path.points.len(), 3);
}

#[test]
fn a_bus_uses_a_faster_corridor_or_detours_when_it_is_cut() {
    let mut city = City::empty(1764);
    let [a, b, c, d] = [
        Vec2::ZERO,
        vec2(1000., 0.),
        vec2(0., 100.),
        vec2(1000., 100.),
    ];
    city.roads
        .build(&[[a, b], [a, c], [b, d]], RoadKind::Street);
    city.roads.build(&[[c, d]], RoadKind::Avenue);
    city.sites = vec![
        stop(vec2(0., 10.), Service::Bus),
        stop(vec2(1000., 10.), Service::Bus),
    ];
    let line = service(Mode::Bus, &[0, 1]);
    let path = Network::new(&city).line_path(&city, &line).unwrap();
    assert_eq!(path.length(), 1180.);
    assert_eq!(path.edges, [1, 3, 2]);
    let original = std::mem::replace(
        &mut city.sites,
        vec![
            stop(vec2(10., 0.), Service::Bus),
            stop(vec2(990., 0.), Service::Bus),
        ],
    );
    let bypass = Network::new(&city).line_path(&city, &line).unwrap();
    assert_eq!(bypass.edges, [0, 1, 3, 2, 0]);
    assert_eq!(bypass.length(), 1220.);
    city.sites = original;
    city.roads.edges.pop();
    assert_eq!(
        Network::new(&city)
            .line_path(&city, &line)
            .unwrap()
            .length(),
        1020.
    );
    city.roads.edges.remove(0);
    assert!(Network::new(&city).line_path(&city, &line).is_err());
}

#[test]
fn deleting_any_facility_remaps_shared_stops_and_prunes_short_lines() {
    let mut city = corner(Mode::Bus);
    city.sites.insert(0, stop(vec2(205., 0.), Service::School));
    city.transit_lines[0].stops = vec![1, 2, 3];
    city.transit_lines.push(service(Mode::Bus, &[2, 3]));
    city.demolish(city.sites[0].parcel.pos).unwrap();
    assert_eq!(city.transit_lines[0].stops, [1, 2, 0]);
    assert_eq!(city.transit_lines[1].stops, [2, 0]);
    city.demolish(city.sites[2].parcel.pos).unwrap();
    assert_eq!(city.transit_lines.len(), 1);
    assert_eq!(city.transit_lines[0].stops, [1, 0]);
    assert!(city.validate_lines().is_ok());
    city.demolish(city.sites[0].parcel.pos).unwrap();
    assert!(city.transit_lines.is_empty());
}

#[test]
fn legacy_json_omits_lines_and_malformed_orders_are_rejected() {
    let mut city = corner(Mode::Bus);
    let valid = city.transit_lines.pop().unwrap();
    let legacy = serde_json::to_string(&city).unwrap();
    assert!(!legacy.contains("transit_lines"));
    assert_eq!(city, serde_json::from_str(&legacy).unwrap());
    city.transit_lines.push(valid.clone());
    assert_eq!(
        city,
        serde_json::from_slice(&serde_json::to_vec(&city).unwrap()).unwrap()
    );
    for stops in [
        vec![],
        vec![0],
        vec![0, 0],
        vec![1, 3],
        vec![usize::MAX, 1],
        vec![1; MAX_STOPS + 1],
    ] {
        city.transit_lines[0].stops = stops;
        assert!(city.validate_lines().is_err());
    }
    for name in ["  ", "hidden\ntext", &"ß".repeat(NAME_LIMIT + 1)] {
        city.transit_lines[0] = Line {
            name: name.into(),
            ..valid.clone()
        };
        assert!(city.validate_lines().is_err());
    }
    city.transit_lines[0] = Line {
        color: u8::MAX,
        ..valid.clone()
    };
    assert!(city.validate_lines().is_err());
    city.transit_lines[0] = Line {
        mode: Mode::Metro,
        ..valid.clone()
    };
    assert!(city.validate_lines().is_err());
    city.transit_lines = vec![valid; MAX_LINES + 1];
    assert!(city.validate_lines().is_err());
}

fn occupy(city: &mut City, front: Vec2, zone: Zone, count: u32) {
    let parcel = Parcel {
        front,
        pos: front + vec2(0., 20.),
        size: vec2(26., 28.),
        yaw: 0.,
    };
    for seed in 0..count {
        let mut lot = Lot::new(parcel, zone, 3, seed);
        lot.stage = 3;
        lot.occupied = 100;
        city.lots.push(lot);
    }
}

fn corridor(mode: Mode, level: Level) -> City {
    let mut city = City::empty(1764);
    let [a, b, c, d] = [0., 100., 900., 1000.].map(|x| vec2(x, 0.));
    city.roads
        .build(&[[a, b], [b, c], [c, d]], RoadKind::Street);
    city.sites = vec![stop(a, mode.service()), stop(d, mode.service())];
    let mut line = service(mode, &[0, 1]);
    line.level = level;
    city.transit_lines.push(line);
    occupy(&mut city, a, Zone::Housing, 30);
    occupy(&mut city, d, Zone::Commerce, 20);
    city
}

fn assignment(city: &City) -> Network {
    let mut net = Network::new(city);
    net.assign(city);
    net
}

#[test]
fn headways_reprice_service_and_relieve_an_overloaded_street() {
    let mut city = corridor(Mode::Bus, Level::Paused);
    let mut prior = (f32::INFINITY, -1., -1);
    for level in [
        Level::Paused,
        Level::Limited,
        Level::Regular,
        Level::Frequent,
    ] {
        city.transit_lines[0].level = level;
        let net = assignment(&city);
        let run = &net.lines.runs[0];
        let line = &city.transit_lines[0];
        assert_eq!(run.loads[0], [run.riders, 0.]);
        assert!(run.riders <= line.capacity() + 0.001);
        assert!(net.load[1] < prior.0 && run.riders > prior.1 && run.cost > prior.2);
        assert!((net.transit[0] * 1080. - run.riders).abs() < 0.001);
        let cars = 1080. - run.riders + 3. * level.departures() as f32;
        assert!((net.load[1] * 425. - cars).abs() < 0.01);
        match level {
            Level::Paused => assert!(run.cost == 0 && run.riders == 0. && net.load[1] > 2.),
            Level::Limited | Level::Regular => assert!(run.left > 0. && net.load[1] > 1.),
            Level::Frequent => assert!(run.left == 0. && net.load[1] < 1.),
        }
        prior = (net.load[1], run.riders, run.cost);
    }
}

#[test]
fn opposite_directions_and_seats_released_midway_have_independent_capacity() {
    let mut city = corridor(Mode::Bus, Level::Limited);
    let midpoint = vec2(500., 0.);
    let end = vec2(1000., 0.);
    city.sites.push(stop(midpoint, Service::Bus));
    city.transit_lines[0].stops = vec![0, 2, 1];
    occupy(&mut city, end, Zone::Housing, 30);
    occupy(&mut city, Vec2::ZERO, Zone::Commerce, 20);
    occupy(&mut city, midpoint, Zone::Housing, 30);
    occupy(&mut city, midpoint, Zone::Commerce, 20);
    let net = assignment(&city);
    let run = &net.lines.runs[0];
    let capacity = city.transit_lines[0].capacity();
    for &passengers in run.loads.iter().flatten() {
        assert!(passengers > 0. && passengers <= capacity + 0.001);
    }
    assert!(run.riders > capacity * 2. && run.left > 0.);
    assert!(run.calls[1].alight > 0. && run.calls[1].board > 0.);
    assert!((run.calls.iter().map(|c| c.board).sum::<f32>() - run.riders).abs() < 0.001);
    assert!((run.calls.iter().map(|c| c.alight).sum::<f32>() - run.riders).abs() < 0.001);
    assert!(net.load.iter().all(|x| x.is_finite() && *x >= 0.));
}

#[test]
fn last_allowed_line_and_stop_get_service_without_duplicate_commuters() {
    let mut city = corridor(Mode::Bus, Level::Regular);
    let mut stops = vec![0];
    for i in 1..MAX_STOPS - 1 {
        stops.push(city.sites.len());
        city.sites.push(stop(
            vec2(1000. * i as f32 / (MAX_STOPS - 1) as f32, 0.),
            Service::Bus,
        ));
    }
    stops.push(1);
    let line = service(Mode::Bus, &stops);
    city.transit_lines = vec![line.clone(); MAX_LINES];
    city.validate_lines().unwrap();
    let net = assignment(&city);
    let last = &net.lines.runs[MAX_LINES - 1];
    assert!(last.riders > 0. && last.calls[MAX_STOPS - 1].alight > 0.);
    let total: f32 = net.lines.runs.iter().map(|r| r.riders).sum();
    assert!((total - 1080. * net.transit[0]).abs() < 0.01 && total <= 1080.);
    assert!(net.transit.iter().all(|s| (0. ..=1.).contains(s)));
    city.transit_lines.push(line);
    assert!(city.validate_lines().is_err());
}

#[test]
fn competing_lines_share_homes_and_employers_and_never_board_self_trips() {
    let mut city = corridor(Mode::Metro, Level::Frequent);
    let single = assignment(&city).lines.runs[0].riders;
    let mut reverse = city.transit_lines[0].clone();
    reverse.stops.reverse();
    city.transit_lines.push(reverse);
    let mut net = assignment(&city);
    let riders = net.lines.runs.iter().map(|r| r.riders).sum::<f32>();
    assert!(riders > single && riders < 1080.);
    assert!(net.transit.iter().all(|s| (0. ..=1.).contains(s)));
    assert!((net.lines.runs[0].riders - net.lines.runs[1].riders).abs() < 0.001);
    assert_eq!(net.lines.runs[1].loads[0][0], 0.);
    let before = net.load.clone();
    net.assign(&city);
    assert_eq!(before, net.load);
    for lot in &mut city.lots[30..] {
        lot.occupied = 1;
    }
    net.assign(&city);
    let scarce = net.lines.runs.iter().map(|r| r.riders).sum::<f32>();
    assert!(scarce > 0. && scarce <= 20.);
    for lot in &mut city.lots[30..] {
        lot.occupied = 0;
    }
    net.assign(&city);
    assert!(net.transit.iter().all(|s| *s == 0.));
    occupy(&mut city, Vec2::ZERO, Zone::Commerce, 25);
    let local = assignment(&city);
    assert!(local.lines.runs.iter().all(|r| r.riders == 0.));
}

#[test]
fn a_cut_suspends_the_line_and_repair_restores_coverage_without_ghost_service() {
    let land = Land::generate(1764);
    for mode in [Mode::Bus, Mode::Metro] {
        let original = corridor(mode, Level::Regular);
        let mut sim = Simulation::new(&original, &land);
        let load = sim.network.load.clone();
        let bill = sim.stats.ledger;
        let cells = &sim.fields.cells;
        let origin = fields_index(&original);
        assert!(cells[origin].transit > 0.);
        let mut cut = original.clone();
        cut.roads.edges.remove(1);
        assert!(cut.validate_lines().is_ok());
        sim.edit(&cut, &original, &land);
        assert!(sim.network.lines.runs[0].path.is_err());
        assert_eq!(sim.network.lines.cost(), 0);
        assert!(sim.network.transit.iter().all(|x| *x == 0.));
        assert_eq!(sim.fields.cells[origin].transit, 0.);
        assert_eq!(sim.stats.ledger.facilities, 2 * mode.service().upkeep());
        sim.edit(&original, &cut, &land);
        assert_eq!(load, sim.network.load);
        assert_eq!(bill, sim.stats.ledger);
        assert!(sim.fields.cells[origin].transit > 0.);
    }
    fn fields_index(city: &City) -> usize {
        crate::simulation::fields::index(city.lots[0].parcel.pos)
    }
}

#[test]
fn only_unassigned_pairs_keep_automatic_service_and_deletion_restores_it() {
    let mut city = corridor(Mode::Bus, Level::Paused);
    city.roads
        .build(&[[vec2(0., 70.), vec2(1000., 70.)]], RoadKind::Street);
    for x in [0., 1000.] {
        city.sites.push(stop(vec2(x, 70.), Service::Bus));
    }
    occupy(&mut city, vec2(0., 70.), Zone::Housing, 1);
    let mut net = assignment(&city);
    assert_eq!(net.transit[0], 0.);
    assert!(net.transit.last().unwrap() > &0.3);
    let old = city.clone();
    city.transit_lines[0].level = Level::Regular;
    net = net.after_edit(&city, &old);
    net.assign(&city);
    let active = assignment(&city);
    assert_eq!(net.load, active.load);
    assert_eq!(net.transit, active.transit);
    assert_eq!(net.lines.runs[0].residents, 3000);
    let old = city.clone();
    city.transit_lines.clear();
    net = net.after_edit(&city, &old);
    net.assign(&city);
    let paired = assignment(&city);
    assert_eq!(net.transit, paired.transit);
    assert_eq!(net.load, paired.load);
    assert_eq!(net.lines.cost(), 0);
    assert_eq!(net.transit[0], *net.transit.last().unwrap());
}

#[test]
fn river_town_books_service_and_replays_the_same_month_after_reload() {
    let land = Land::generate(1764);
    let mut town = crate::play::starter(&land).unwrap();
    let mut sim = Simulation::new(&town, &land);
    let stops: Vec<_> = town
        .sites
        .iter()
        .enumerate()
        .filter_map(|(i, s)| (s.kind == Service::Bus).then_some(i))
        .collect();
    let old = town.clone();
    let facilities = sim.stats.ledger.facilities;
    town.transit_lines.push(service(Mode::Bus, &stops));
    sim.edit(&town, &old, &land);
    assert!(sim.network.lines.runs[0].riders > 0.);
    assert_eq!(
        sim.stats.ledger.facilities,
        facilities + sim.network.lines.cost()
    );
    let start = town.cash;
    let mut reloaded: City = serde_json::from_slice(&serde_json::to_vec(&town).unwrap()).unwrap();
    let mut fresh = Simulation::new(&reloaded, &land);
    for _ in 0..MONTH {
        sim.step(&mut town);
        fresh.step(&mut reloaded);
    }
    assert_eq!(town.cash, start + sim.settled.unwrap().net());
    assert_eq!(town, reloaded);
    assert_eq!(sim.network.transit, fresh.network.transit);
    assert_eq!(sim.network.load, fresh.network.load);
    assert_eq!(
        sim.network.lines.runs[0].loads,
        fresh.network.lines.runs[0].loads
    );
}

#[test]
fn a_frequent_metro_in_twin_banks_cuts_traffic_on_the_busiest_street() {
    let land = Land::generate(1764);
    let mut city = crate::play::stress(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    let original = city.clone();
    let street = sim.network.busiest().unwrap();
    let before = sim.network.load[street];
    let mean = sim.stats.average_traffic;
    let mut stations = Vec::new();
    for p in [vec2(-316., -477.), vec2(-192., -188.)] {
        stations.push(city.sites.len());
        city.place(&land, p, Service::Metro).unwrap();
    }
    sim.edit(&city, &original, &land);
    let paired = city.clone();
    let automatic = sim.network.load[street];
    let paired_loads = sim.network.load.clone();
    let mut line = service(Mode::Metro, &stations);
    line.level = Level::Frequent;
    city.transit_lines.push(line);
    sim.edit(&city, &paired, &land);
    let run = &sim.network.lines.runs[0];
    let after = sim.network.load[street];
    let relieved = paired_loads
        .iter()
        .zip(&sim.network.load)
        .filter(|&(a, b)| *a > 1. && *b <= 1.)
        .count();
    println!(
        "Twin banks street {street}: {before:.3} → paired {automatic:.3} → frequent {after:.3}, mean {mean:.3} → {:.3}, {relieved} streets back under capacity, {:.0} riders near {} residents / {} jobs at ${}/mo",
        sim.stats.average_traffic, run.riders, run.residents, run.jobs, run.cost
    );
    assert!(after < automatic && automatic < before);
    assert!(relieved > 0);
    assert!(run.riders > 100. && sim.stats.average_traffic < mean);
    assert_eq!(city.lots, original.lots);
}

fn river_town() -> (Game, Line) {
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    game.rebuild();
    let stops: Vec<_> = game
        .city
        .sites
        .iter()
        .enumerate()
        .filter_map(|(i, s)| (s.kind == Service::Bus).then_some(i))
        .collect();
    (game, service(Mode::Bus, &stops))
}

fn matches_rebuild(game: &Game) {
    let sim = Simulation::new(&game.city, &game.land);
    assert_eq!(game.simulation.network.transit, sim.network.transit);
    assert_eq!(game.simulation.network.load, sim.network.load);
    assert_eq!(game.simulation.stats.ledger, sim.stats.ledger);
    assert!(game.simulation.fields.cells == sim.fields.cells);
    assert_eq!(
        game.simulation.network.lines.cost(),
        sim.network.lines.cost()
    );
}

#[test]
fn road_work_on_a_paused_line_does_not_announce_lost_or_restored_service() {
    use crate::tools::Tool;
    let (mut game, mut line) = river_town();
    line.level = Level::Paused;
    game.save_line(None, line.clone()).unwrap();
    let edge = game.simulation.network.sites[line.stops[0]].unwrap().edge;
    let street = game.city.roads.edges[edge];
    let [a, b] = game.city.roads.ends(street);
    let mid = a.lerp(b, 0.5);
    game.tools.choose(Tool::Remove);
    game.apply_tool(mid, mid);
    assert!(game.simulation.network.lines.runs[0].path.is_err());
    assert!(
        !game.tools.message.contains("Transit interrupted"),
        "{}",
        game.tools.message
    );
    game.tools.choose(Tool::Road(street.kind));
    game.apply_tool(a, b);
    assert!(game.simulation.network.lines.runs[0].path.is_ok());
    assert!(
        !game.tools.message.contains("Transit reconnected"),
        "{}",
        game.tools.message
    );
    assert_eq!(game.simulation.network.lines.cost(), 0);
    assert_eq!(game.city.transit_lines, [line]);
    matches_rebuild(&game);
}

#[test]
fn relocating_an_active_stop_preserves_the_line_and_undo_restores_its_riders() {
    let (mut game, line) = river_town();
    game.save_line(None, line.clone()).unwrap();
    let original = game.city.clone();
    let id = line.stops[0];
    let old_pos = original.sites[id].parcel.pos;
    let riders = game.simulation.network.lines.runs[0].riders;
    let dest = original
        .roads
        .edges
        .iter()
        .flat_map(|&edge| {
            let [a, b] = original.roads.ends(edge);
            let side = (b - a).normalize().perp() * 4.;
            [a.lerp(b, 0.5) + side, a.lerp(b, 0.5) - side]
        })
        .find(|&p| {
            p.distance(old_pos) > 70.
                && original
                    .site_plan(&game.land, p, Service::Bus, Some(id))
                    .is_ok()
        })
        .expect("a second bus stop location");

    game.start_move(id);
    game.apply_tool(dest, dest);
    assert_eq!(game.city.transit_lines, [line]);
    assert_eq!(game.city.sites.len(), original.sites.len());
    assert_eq!(game.city.cash, original.cash - Service::Bus.removal());
    assert_ne!(game.city.sites[id].parcel.pos, old_pos);
    assert_eq!(game.tools.selected, Some(game.city.sites[id].parcel.pos));
    assert_eq!(
        game.simulation
            .network
            .lines
            .interrupted(&game.city.transit_lines),
        0
    );
    matches_rebuild(&game);
    game.undo();
    assert_eq!(game.city, original);
    assert_eq!(game.tools.selected, Some(old_pos));
    assert_eq!(game.simulation.network.lines.runs[0].riders, riders);
    matches_rebuild(&game);
}

#[test]
fn removing_a_frontage_or_stop_and_undoing_each_edit_restores_the_live_route() {
    use crate::tools::Tool;
    let (mut game, line) = river_town();
    game.save_line(None, line.clone()).unwrap();
    let connected = game.city.clone();
    let riders = game.simulation.network.lines.runs[0].riders;
    let id = line.stops[0];
    let edge = game.simulation.network.sites[id].unwrap().edge;
    let street = game.city.roads.edges[edge];
    let [a, b] = game.city.roads.ends(street);
    let p = a.lerp(b, 0.5);
    game.tools.choose(Tool::Remove);
    game.apply_tool(p, p);
    assert_eq!(
        game.simulation
            .network
            .lines
            .interrupted(&game.city.transit_lines),
        1,
        "{}",
        game.tools.message
    );
    assert!(game.tools.message.contains("Transit interrupted"));
    assert_eq!(game.city.transit_lines, [line]);
    assert_eq!(game.simulation.network.lines.cost(), 0);
    assert_eq!(game.simulation.network.lines.runs[0].riders, 0.);
    matches_rebuild(&game);
    let cut = game.city.clone();
    game.tools.choose(Tool::Road(street.kind));
    game.apply_tool(a, b);
    assert_eq!(
        game.simulation
            .network
            .lines
            .interrupted(&game.city.transit_lines),
        0,
        "{}",
        game.tools.message
    );
    assert!(game.tools.message.contains("Transit reconnected"));
    assert_eq!(game.simulation.network.lines.runs[0].riders, riders);
    matches_rebuild(&game);
    game.undo();
    assert_eq!(game.city, cut);
    matches_rebuild(&game);
    game.undo();
    assert_eq!(game.city, connected);
    game.tools.choose(Tool::Remove);
    let site = game.city.sites[id].parcel.pos;
    game.apply_tool(site, site);
    assert!(game.city.transit_lines.is_empty());
    assert!(game.simulation.network.lines.runs.is_empty());
    matches_rebuild(&game);
    game.undo();
    assert_eq!(game.city, connected);
    assert_eq!(game.simulation.network.lines.runs[0].riders, riders);
    matches_rebuild(&game);
}

#[test]
fn v1_slot_loads_orders_and_legacy_backup_and_rejects_bad_service_before_install() {
    use serde_json::{Value, json};
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    let (mut game, mut line) = river_town();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let folder = std::env::temp_dir().join(format!("annex-lines-{}-{stamp}", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let slot = folder.join("riverside.annex");
    let backup = folder.join("riverside.annex.bak");
    game.slots = crate::save::Slots::new(Some(slot.clone()));
    let legacy = game.city.clone();
    game.save();
    let original = fs::read(&slot).unwrap();
    let v1: Value = serde_json::from_slice(&original).unwrap();
    assert_eq!(v1["version"], 1);
    assert!(v1["city"].get("transit_lines").is_none());

    line.name = "Rivière · West".into();
    line.color = 7;
    line.level = Level::Frequent;
    game.save_line(None, line.clone()).unwrap();
    let saved = game.city.clone();
    game.save();
    let bytes = fs::read(&slot).unwrap();
    let valid: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(valid["version"], 1);
    assert_eq!(valid["city"]["transit_lines"], json!([line]));
    assert_eq!(fs::read(&backup).unwrap(), original);
    game.restore(true).unwrap();
    assert_eq!(game.city, legacy);
    assert!(game.simulation.network.lines.runs.is_empty());
    game.restore(false).unwrap();
    assert_eq!(game.city, saved);
    matches_rebuild(&game);

    // An invalid main file must not touch the live city, its in-memory
    // changes, the undo history or the previous good generation.
    game.remove_line(0).unwrap();
    let live = game.city.clone();
    let revision = game.simulation.revision;
    for (key, bad) in [
        ("level", json!("Express")),
        ("mode", json!("Metro")),
        ("name", json!("bad\nname")),
        ("color", json!(COLORS.len())),
        ("stops", json!([line.stops[0], line.stops[0]])),
        ("stops", json!([line.stops[0], live.sites.len()])),
        ("stops", json!(vec![0; MAX_STOPS + 1])),
    ] {
        let mut broken = valid.clone();
        broken["city"]["transit_lines"][0][key] = bad;
        let bad_bytes = serde_json::to_vec(&broken).unwrap();
        fs::write(&slot, &bad_bytes).unwrap();
        assert!(game.restore(false).is_err(), "{key}");
        assert_eq!(game.city, live);
        assert_eq!(game.simulation.revision, revision);
        assert_eq!(game.tools.history.len(), 1);
        game.save();
        assert!(game.tools.file_error);
        assert_eq!(fs::read(&slot).unwrap(), bad_bytes);
        assert_eq!(fs::read(&backup).unwrap(), original);
    }
    game.undo();
    assert_eq!(game.city, saved);
    // A player may save with the stop's road missing. The order is valid,
    // but rebuilding the network must not silently reinstate service.
    let mut cut = valid;
    let edge = game.simulation.network.sites[line.stops[0]].unwrap().edge;
    cut["city"]["roads"]["edges"]
        .as_array_mut()
        .unwrap()
        .remove(edge);
    fs::write(&slot, serde_json::to_vec(&cut).unwrap()).unwrap();
    game.restore(false).unwrap();
    assert_eq!(game.city.transit_lines, saved.transit_lines);
    assert_eq!(
        game.simulation
            .network
            .lines
            .interrupted(&game.city.transit_lines),
        1
    );
    assert_eq!(game.simulation.network.lines.cost(), 0);
    matches_rebuild(&game);
    game.restore(true).unwrap();
    assert_eq!(game.city, legacy);
    matches_rebuild(&game);
    fs::remove_file(slot).unwrap();
    fs::remove_file(backup).unwrap();
    fs::remove_dir(folder).unwrap();
}

#[test]
fn launch_upgrade_and_cancellation_are_atomic_and_undo_preserves_growth() {
    let (mut game, mut line) = river_town();
    let path = game.simulation.network.line_path(&game.city, &line);
    let price = game.line_quote(None, &line, &path).unwrap();
    assert!(price.launch > 0 && price.monthly == price.launch);
    game.city.cash = price.launch - 1;
    let before = game.city.clone();
    let revision = game.simulation.revision;
    assert!(game.save_line(None, line.clone()).is_err());
    assert!(game.remove_line(0).is_err());
    assert_eq!(before, game.city);
    assert_eq!(revision, game.simulation.revision);
    assert!(game.tools.history.is_empty());
    game.city.cash += 1;
    assert_eq!(game.save_line(None, line.clone()), Ok(0));
    assert_eq!(game.city.cash, 0);
    matches_rebuild(&game);
    line.level = Level::Frequent;
    assert!(game.save_line(Some(0), line.clone()).is_err());
    assert_eq!(game.tools.history.len(), 1);
    game.city.cash = 20_000;
    let increase = game.line_quote(Some(0), &line, &path).unwrap();
    assert_eq!(increase.monthly - price.monthly, increase.launch);
    game.save_line(Some(0), line.clone()).unwrap();
    assert_eq!(game.city.cash, 20_000 - increase.launch);
    matches_rebuild(&game);
    game.city.taxes = [11; 3];
    game.simulation.refresh(&game.city);
    for _ in 0..MONTH {
        game.simulation.step(&mut game.city);
    }
    let settled = game.simulation.settled;
    let now = game.city.clone();
    game.undo();
    assert_eq!(game.city.cash, now.cash + increase.launch);
    assert_eq!(game.city.lots, now.lots);
    assert_eq!(game.city.taxes, now.taxes);
    assert_eq!(game.city.tick, now.tick);
    assert_eq!(game.simulation.settled, settled);
    matches_rebuild(&game);
    game.undo();
    assert!(game.city.transit_lines.is_empty());
    assert_eq!(game.city.cash, now.cash + increase.launch + price.launch);
    matches_rebuild(&game);
}

#[test]
fn cosmetic_edits_and_retirement_work_in_debt_and_do_not_affect_stop_upkeep() {
    let (mut game, mut line) = river_town();
    let paired = game.simulation.stats.ledger;
    game.save_line(None, line.clone()).unwrap();
    game.city.cash = -100;
    let revision = game.simulation.revision;
    let load = game.simulation.network.load.clone();
    line.name = "  River Loop  ".into();
    line.color = 3;
    game.save_line(Some(0), line.clone()).unwrap();
    assert_eq!(game.city.transit_lines[0].name, "River Loop");
    assert_eq!(game.simulation.network.load, load);
    assert!(game.simulation.revision > revision);
    game.save_line(Some(0), line.clone()).unwrap();
    assert_eq!(game.tools.history.len(), 2);
    line.level = Level::Paused;
    game.save_line(Some(0), line.clone()).unwrap();
    assert_eq!(game.simulation.stats.ledger.facilities, paired.facilities);
    matches_rebuild(&game);
    game.remove_line(0).unwrap();
    assert_eq!(game.city.cash, -100);
    assert_eq!(game.simulation.stats.ledger, paired);
    matches_rebuild(&game);
    game.undo();
    assert_eq!(game.city.transit_lines[0].level, Level::Paused);
    game.undo();
    assert_eq!(game.simulation.network.load, load);
    matches_rebuild(&game);
}
