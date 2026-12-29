use super::*;
use crate::{
    city::{Lot, Parcel},
    land::{DEFAULT_SEED, Land},
    road::RoadKind,
    simulation::{MONTH, Simulation},
};
use glam::vec2;

#[test]
fn v1_save_rebuilds_routes_supplies_and_the_next_month_from_real_construction() {
    use crate::{
        game::{Game, Options},
        play::Start,
        tools::Tool,
    };
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let mut options = Options::parse();
    options.preset = Start::Town;
    let output = std::path::Path::new("artifacts/region");
    fs::create_dir_all(output).unwrap();
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = output.join(format!("roundtrip-{}-{id}.annex", std::process::id()));
    options.save_path = Some(path.clone());
    let mut game = Game::new(&options);
    let i = Side::West as usize;
    game.tools.region.side = Side::West;
    game.survey_link(RoadKind::Street);
    game.build_link();
    let s = Service::Waste;
    let site = game
        .city
        .sites
        .iter()
        .find(|a| a.kind == s)
        .unwrap()
        .parcel
        .pos;
    game.tools.choose(Tool::Remove);
    game.apply_tool(site, site);
    assert!(game.simulation.stats.unmet[s.index()] > 0);
    game.set_agreement(Agreement::Both);
    assert_eq!(game.simulation.stats.unmet[s.index()], 0);
    let bill = game.simulation.stats.ledger;
    let report = game.simulation.region.borders[i].report;
    assert_eq!(bill.trade, report.bill);
    assert!(bill.trade.sales > 0 && bill.trade.costs > i64::from(FEE));
    let original = game.city.clone();
    let load = game.simulation.network.load.clone();
    game.save();
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved["version"], 1);
    assert_eq!(saved["city"]["trade"][i], "Both");
    assert!(saved["city"].get("region").is_none());
    game.tick(10. / crate::game::CLOCK);
    let next = game.city.clone();
    let booked = game.simulation.settled.unwrap();
    game.set_agreement(Agreement::Closed);
    assert!(game.simulation.stats.unmet[s.index()] > 0);
    game.restore(false).unwrap();
    assert_eq!(game.city, original);
    assert_eq!(game.simulation.network.load, load);
    assert_eq!(game.simulation.stats.ledger, bill);
    assert_eq!(game.simulation.region.borders[i].report, report);
    assert_eq!(game.simulation.stats.unmet[s.index()], 0);
    game.tick(10. / crate::game::CLOCK);
    assert_eq!(game.city, next);
    assert_eq!(game.simulation.settled, Some(booked));

    // An old slot can have the same border road and no policy field.
    let mut legacy = saved;
    legacy["city"].as_object_mut().unwrap().remove("trade");
    fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    game.restore(false).unwrap();
    fs::remove_file(path).unwrap();
    assert!(closed(&game.city.trade));
    assert_eq!(game.city.roads, original.roads);
    assert_eq!(game.simulation.stats.ledger.trade, Balance::default());
    assert!(game.simulation.region.load.is_empty());
    assert!(game.simulation.stats.unmet[s.index()] > 0);
}

#[test]
fn hand_drawn_road_snaps_to_the_border_unless_shift_is_held() {
    use crate::{
        camera::Camera,
        game::{Game, Options},
        tools::Tool,
    };
    use glam::Vec3Swizzles;
    use winit::keyboard::KeyCode;
    let mut game = Game::new(&Options::parse());
    game.tools.choose(Tool::Road(RoadKind::Street));
    game.camera = Camera {
        focus: vec2(0., HALF - 200.),
        distance: 1600.,
        ..Camera::map()
    };
    let original = game.city.clone();
    let size = [1366, 768];
    let view = game.camera.view(&game.land, size);
    let start = vec2(0., HALF - 208.);
    let end = vec2(0., HALF - 12.);
    for grid in [false, true] {
        if grid {
            game.keys.clear();
        } else {
            game.keys.insert(KeyCode::ShiftLeft);
        }
        for (p, pressed) in [(start, true), (end, false)] {
            let ndc = view.vp.project_point3(game.land.ground(p)).xy();
            game.cursor = (ndc * vec2(0.5, -0.5) + 0.5) * vec2(size[0] as f32, size[1] as f32);
            game.mouse(pressed, size);
        }
        assert_eq!(game.city.roads.edges.len(), 1, "{}", game.tools.message);
        let b = &game.simulation.region.borders[Side::South as usize];
        assert_eq!(b.gates.len(), usize::from(grid));
        if grid {
            assert_eq!(game.city.roads.nodes[b.gates[0].node].y, HALF);
            assert!(game.tools.message.contains(b.market.name));
            assert_eq!(game.tools.region.side, Side::South);
            game.set_agreement(Agreement::Both);
            assert!(closed(&game.city.trade));
        }
        game.undo();
        assert_eq!(game.city, original);
    }
}

#[test]
fn regional_construction_spends_once_and_undo_keeps_settlements_and_policy() {
    use crate::{
        game::{Game, Options},
        play::Start,
        tools::Tool,
    };
    let mut options = Options::parse();
    options.preset = Start::Town;
    let mut game = Game::new(&options);
    let original = game.city.clone();
    let i = Side::West as usize;
    game.tools.region.side = Side::West;
    game.survey_link(RoadKind::Street);
    assert!(game.tools.region.proposal.is_some());
    game.tools.choose(Tool::Inspect);
    game.build_link();
    assert_eq!(game.city, original);
    assert!(game.tools.history.is_empty());
    game.survey_link(RoadKind::Highway);
    let plan = game.tools.region.proposal.as_ref().unwrap();
    assert!(plan.cost > game.city.cash);
    game.build_link();
    assert_eq!(game.city, original);
    assert!(game.tools.history.is_empty());
    game.survey_link(RoadKind::Street);
    let cost = game.tools.region.proposal.as_ref().unwrap().cost;
    game.build_link();
    assert_eq!(game.city.cash, original.cash - cost);
    assert_eq!(game.tools.history.len(), 1);
    assert_eq!(
        game.simulation.region.borders[i].report.plots,
        original.lots.len()
    );
    game.set_agreement(Agreement::Export);
    let report = game.simulation.region.borders[i].report;
    assert!(report.bill.net() > 0 && report.trips > 0);
    game.tick(10. / crate::game::CLOCK);
    let booked = game.simulation.settled.unwrap();
    assert!(booked.trade.sales > 0);
    assert_eq!(game.city.cash, original.cash - cost + booked.net());
    game.undo();
    assert_eq!(game.city.roads, original.roads);
    assert_eq!(game.city.tick, original.tick + MONTH);
    assert_eq!(game.city.cash, original.cash + booked.net());
    assert_eq!(game.city.trade[i], Agreement::Export);
    assert!(game.simulation.region.borders[i].gates.is_empty());
    assert_eq!(game.simulation.stats.ledger.trade, Balance::default());
    assert_eq!(game.simulation.settled, Some(booked));
    game.set_agreement(Agreement::Closed);
    assert!(closed(&game.city.trade));
}

#[test]
fn survey_finds_paid_buildable_roads_from_the_town_on_all_four_sides() {
    let land = Land::generate(DEFAULT_SEED);
    let town = crate::play::starter(&land).unwrap();
    let sim = Simulation::new(&town, &land);
    for side in Side::ALL {
        let mut city = town.clone();
        let plan = Proposal::survey(&city, &land, &sim, side, RoadKind::Street).unwrap();
        assert!(plan.metres() >= HALF - 640.);
        assert_eq!(city.road(&land, &plan.lines, plan.kind), Ok(plan.cost));
        assert_eq!(town.cash - city.cash, plan.cost);
        assert_eq!(city.lots, town.lots);
        assert_eq!(city.sites, town.sites);
        city.trade[side as usize] = Agreement::Export;
        let link = Simulation::new(&city, &land);
        let border = &link.region.borders[side as usize];
        assert_eq!(border.gates.len(), 1);
        assert_eq!(border.report.plots, town.lots.len());
        assert_eq!(border.report.orders, plan.estimate.orders);
        assert_eq!(border.report.bill, plan.estimate.bill);
        let extra = link
            .region
            .load
            .get(border.gates[0].edge)
            .copied()
            .unwrap_or_default();
        assert!((extra - plan.export_load()).abs() < 0.0001);
        assert!(link.stats.ledger.roads > sim.stats.ledger.roads);
    }
}

#[test]
fn survey_checks_each_watershed_and_never_bypasses_the_ordinary_quote() {
    for terrain in crate::land::Terrain::ALL {
        let land = Land::generate_as(4920, terrain);
        let mut city = City::empty(land.seed);
        city.road(&land, &[[Vec2::ZERO, vec2(-96., 0.)]], RoadKind::Street)
            .unwrap();
        let sim = Simulation::new(&city, &land);
        for side in Side::ALL {
            let plan = Proposal::survey(&city, &land, &sim, side, RoadKind::Avenue)
                .unwrap_or_else(|e| panic!("{terrain:?} {side:?} {e}"));
            assert_eq!(Side::at(plan.lines.last().unwrap()[1]), Some(side));
            assert_eq!(
                city.road_plan(&land, &plan.lines, plan.kind).unwrap().cost,
                plan.cost
            );
        }
    }
}

fn shop(city: &mut City, front: Vec2, zone: Zone, occupied: u32) {
    let parcel = Parcel {
        pos: front + Vec2::Y * 22.,
        front,
        size: vec2(32., 30.),
        yaw: 0.,
    };
    let mut lot = Lot::new(parcel, zone, 3, city.seed);
    lot.stage = 3;
    assert!(occupied <= lot.capacity());
    lot.occupied = occupied;
    city.lots.push(lot);
}

fn neighborhood(city: &mut City, start: Vec2, lots: usize, zone: Zone, people: u32) {
    let along = Vec2::X * 32.;
    city.roads
        .build(&[[start, start + along * lots as f32]], RoadKind::Street);
    for n in 0..lots {
        shop(city, start + along * (n as f32 + 0.5), zone, people);
    }
}

#[test]
fn load_inspector_counts_every_frontage_on_the_last_half_of_a_border_road() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let i = Side::East as usize;
    city.trade[i] = Agreement::Export;
    for y in [0., 96.] {
        let edge = vec2(HALF, y);
        city.roads
            .build(&[[edge - Vec2::X * 512., edge]], RoadKind::Street);
    }
    for n in 0..6 {
        shop(
            &mut city,
            vec2(HALF - 16. - 32. * n as f32, 0.),
            Zone::Farm,
            8,
        );
    }
    for n in 0..2 {
        shop(
            &mut city,
            vec2(HALF - 496. + 32. * n as f32, 96.),
            Zone::Farm,
            8,
        );
    }
    let sim = Simulation::new(&city, &land);
    assert_eq!(sim.region.borders[i].report.busiest, Some(0));
    assert_eq!(sim.region.load, [96. / 425., 32. / 425.]);
}

#[test]
fn equal_crossings_split_a_congested_route_and_widening_only_changes_capacity() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let i = Side::North as usize;
    neighborhood(&mut city, Vec2::ZERO, 40, Zone::Industry, 25);
    let arms = [-320., 320.].map(|x| [Vec2::ZERO, vec2(x, -HALF)]);
    city.roads.build(&arms[..1], RoadKind::Street);
    city.trade[i] = Agreement::Export;
    let mut sim = Simulation::new(&city, &land);
    let trade = sim.stats.ledger.trade;
    let report = sim.region.borders[i].report;
    let peak = sim.region.load[1];
    assert_eq!(report.orders, 250);
    assert_eq!(report.trips, 500);
    assert!(peak > 1.);
    let one = city.clone();
    city.roads.build(&arms[1..], RoadKind::Street);
    sim.edit(&city, &one, &land);
    assert_eq!(sim.region.borders[i].gates.len(), 2);
    assert_eq!(sim.stats.ledger.trade, trade);
    assert_eq!(sim.region.load[1..], [peak * 0.5; 2]);
    let two = city.clone();
    let roads = sim.stats.ledger.roads;
    city.roads.build(&arms, RoadKind::Avenue);
    sim.edit(&city, &two, &land);
    assert_eq!(sim.stats.ledger.trade, trade);
    assert!(sim.stats.ledger.roads > roads);
    for gate in &sim.region.borders[i].gates {
        let load = sim.region.load[gate.edge];
        assert!(load < peak * 0.5);
        assert!((load * Network::peak_capacity(RoadKind::Avenue) - 250.).abs() < 0.001);
    }
    assert_eq!(sim.network.load, Simulation::new(&city, &land).network.load);
}

#[test]
fn four_distinct_buyers_and_all_utilities_are_seeded_without_touching_old_cities() {
    let markets = Market::roll(DEFAULT_SEED);
    assert_eq!(markets, Market::roll(DEFAULT_SEED));
    assert_ne!(markets, Market::roll(0));
    for seed in [0, 1, DEFAULT_SEED, u32::MAX] {
        let markets = Market::roll(seed);
        for zone in [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Farm] {
            assert_eq!(markets.iter().filter(|m| m.buyer == zone).count(), 1);
        }
        for utility in [Service::Power, Service::Water, Service::Waste] {
            assert!(markets.iter().any(|m| m.utility == utility));
        }
        for (i, m) in markets.iter().enumerate() {
            assert!(!markets[..i].iter().any(|other| other.name == m.name));
        }
    }
    let mut city = City::empty(DEFAULT_SEED);
    let before = serde_json::to_string(&city).unwrap();
    assert!(!before.contains("trade"));
    assert_eq!(serde_json::from_str::<City>(&before).unwrap(), city);
    city.trade = [
        Agreement::Both,
        Agreement::Closed,
        Agreement::Export,
        Agreement::Import,
    ];
    let saved = serde_json::to_string(&city).unwrap();
    assert_eq!(serde_json::from_str::<City>(&saved).unwrap(), city);
    assert!(serde_json::from_str::<City>(&saved.replace("Both", "Invalid")).is_err());
}

#[test]
fn a_gateway_requires_an_inland_arm_and_a_real_road_to_a_customer() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let side = Side::South as usize;
    let market = Market::roll(city.seed)[side];
    let a = Vec2::ZERO;
    let b = vec2(0., HALF - 64.);
    let c = vec2(0., HALF);
    city.roads.build(
        &[[a, a + Vec2::X * 64.], [c, c + Vec2::X * 64.]],
        RoadKind::Street,
    );
    city.roads.nodes.push(Vec2::NEG_X * HALF);
    shop(&mut city, a, market.buyer, 60);
    city.trade[side] = Agreement::Both;
    let mut sim = Simulation::new(&city, &land);
    assert!(sim.region.borders.iter().all(|b| b.gates.is_empty()));
    assert_eq!(sim.stats.ledger.trade, Balance::default());
    let old = city.clone();
    city.roads.build(&[[b, c]], RoadKind::Street);
    sim.edit(&city, &old, &land);
    let border = &sim.region.borders[side];
    assert_eq!(border.gates.len(), 1);
    assert_eq!(border.report, Report::default());
    assert!(sim.region.load.is_empty());
    let split = city.clone();
    city.roads.build(&[[a, b]], RoadKind::Street);
    sim.edit(&city, &split, &land);
    let report = sim.region.borders[side].report;
    assert_eq!(report.orders, 60 / market.per_order());
    assert!(report.units > 0);
    assert_eq!(report.bill.sales, market.sale(report.orders));
    assert_eq!(
        report.bill.costs,
        market.purchase(report.units) + i64::from(FEE)
    );
    let k = market.utility.index();
    assert_eq!(
        sim.network_usage(0, k).unwrap(),
        (report.units, report.units)
    );
    assert_eq!(sim.conditions[0].supply[k], 1.);
    for &edge in &[2, 3] {
        assert_eq!(sim.region.load[edge], report.trips as f32 / 425.);
    }
    assert_eq!(sim.region.load[1], 0.);
    let joined = city.clone();
    city.demolish((a + b) * 0.5).unwrap();
    sim.edit(&city, &joined, &land);
    assert_eq!(sim.stats.ledger.trade, Balance::default());
    assert_eq!(sim.conditions[0].supply[k], 0.);
    assert_eq!(
        sim.network.load,
        Simulation::new(&split, &land).network.load
    );
    assert!(sim.region.load.is_empty());
}

#[test]
fn the_same_contract_shares_one_quota_and_a_single_invoice_across_networks() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let side = Side::North as usize;
    let market = Market::roll(city.seed)[side];
    for x in [-4200., -1350., 1450.] {
        let a = vec2(x, 0.);
        neighborhood(&mut city, a, 80, market.buyer, 25);
        if x != 1450. {
            city.roads
                .build(&[[a, a - Vec2::Y * HALF]], RoadKind::Avenue);
        }
    }
    let mut sim = Simulation::new(&city, &land);
    let original = sim.network.load.clone();
    let base = sim.stats.ledger;
    assert_eq!(sim.region.borders[side].gates.len(), 2);
    assert_eq!(sim.region.borders[side].report.workers, 4_000);
    assert!(sim.region.load.is_empty());
    for deal in [
        Agreement::Export,
        Agreement::Both,
        Agreement::Import,
        Agreement::Closed,
    ] {
        city.trade[side] = deal;
        sim.refresh(&city);
        let report = sim.region.borders[side].report;
        let k = market.utility.index();
        assert_eq!(report.orders, market.quota);
        assert_eq!(report.units, market.limit);
        assert_eq!(sim.network_usage(160, k).unwrap().1, 0);
        let imports = if matches!(deal, Agreement::Import | Agreement::Both) {
            market.limit
        } else {
            0
        };
        let sales = if matches!(deal, Agreement::Export | Agreement::Both) {
            market.sale(market.quota)
        } else {
            0
        };
        assert_eq!(sim.network_usage(0, k).unwrap().1, imports / 2);
        assert_eq!(sim.network_usage(80, k).unwrap().1, imports / 2);
        assert_eq!(sim.stats.supply.capacity[k], imports as f32);
        let fee = if deal == Agreement::Closed {
            0
        } else {
            i64::from(FEE)
        };
        assert_eq!(sim.stats.ledger.revenue(), base.revenue() + sales);
        assert_eq!(sim.stats.ledger.trade.costs, fee + market.purchase(imports));
        if report.trips > 0 {
            assert!(sim.region.load[1] > 0.);
            assert_eq!(sim.region.load[1], sim.region.load[3]);
            assert!((sim.region.load[1] * 2900. - report.trips as f32).abs() < 0.001);
            assert_eq!(sim.region.load[4], 0.);
        }
    }
    assert_eq!(sim.stats.ledger, base);
    assert_eq!(sim.network.load, original);
}

#[test]
fn two_offers_cover_only_the_remaining_gap_and_monthly_books_stay_closed() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let markets = Market::roll(city.seed);
    let (a, b) = (0..4)
        .find_map(|i| {
            (0..i)
                .find(|&j| markets[i].utility == markets[j].utility)
                .map(|j| (i, j))
        })
        .unwrap();
    let k = markets[a].utility.index();
    for i in [a, b] {
        let end = Side::ALL[i].normal() * HALF;
        city.roads.build(&[[Vec2::ZERO, end]], RoadKind::Street);
        city.trade[i] = Agreement::Import;
    }
    neighborhood(&mut city, Vec2::ZERO, 96, Zone::Housing, 64);
    let mut sim = Simulation::new(&city, &land);
    let cheap = [a, b]
        .into_iter()
        .min_by_key(|&i| (markets[i].per_hundred, i))
        .unwrap();
    assert_eq!(sim.region.borders[cheap].report.units, markets[cheap].limit);
    assert_eq!(sim.network_usage(0, k), Some((6_240, 6_240)));
    let cash = city.cash;
    for _ in 0..MONTH {
        sim.step(&mut city);
    }
    let booked = sim.settled.unwrap();
    assert_eq!(cash + booked.net(), city.cash);
    assert_eq!(booked, sim.stats.ledger);
    assert!(booked.trade.costs > 0);
    city.trade = Default::default();
    sim.refresh(&city);
    assert_eq!(sim.settled, Some(booked));
    assert_eq!(sim.stats.ledger.trade, Balance::default());
}
