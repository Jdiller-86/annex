use super::*;
use crate::{
    city::{Lot, Parcel, Site},
    land::{DEFAULT_SEED, Land},
    play::Start,
    road::{Stroke, paths},
    simulation::Simulation,
};
use glam::vec2;

fn parcel(front: Vec2) -> Parcel {
    Parcel {
        front,
        pos: front + Vec2::Y * 20.,
        size: vec2(25., 28.),
        yaw: 0.,
    }
}

fn occupy(city: &mut City, front: Vec2, zone: Zone) {
    let mut lot = Lot::new(parcel(front), zone, 3, city.seed);
    lot.stage = 3;
    lot.occupied = 37 + 17 * city.lots.len() as u32;
    city.lots.push(lot);
}

// Check the complete gradients as well as today's trips. Empty frontages
// and vacant employers may start generating traffic later without a rebuild.
fn check(net: &mut Network, old: &City, city: &City) {
    *net = net.after_edit(city, old);
    let mut fresh = Network::new(city);
    net.assign(city);
    fresh.assign(city);
    assert_eq!(net.components, fresh.components);
    assert_eq!(net.road_bill, fresh.road_bill);
    assert_eq!(net.lots, fresh.lots);
    assert_eq!(net.sites, fresh.sites);
    assert_eq!(net.active, fresh.active);
    assert_eq!(net.local_transit, fresh.local_transit);
    assert_eq!(net.transit, fresh.transit);
    assert_eq!(net.routes, fresh.routes);
    assert_eq!(net.load, fresh.load);
}

#[test]
fn extensions_and_undo_preserve_ties_frontage_and_route_order() {
    let mut base = City::empty(DEFAULT_SEED);
    let a = Vec2::ZERO;
    let b = vec2(128., 0.);
    let c = vec2(256., 0.);
    base.roads.build(&[[a, b], [b, c]], RoadKind::Street);
    for (p, zone) in [(a, Zone::Commerce), (b, Zone::Housing), (c, Zone::Housing)] {
        occupy(&mut base, p, zone);
    }
    let mut net = Network::new(&base);
    let turns = net.routes[0].turns.as_ptr();
    let mut branch = base.clone();
    let d = vec2(128., 128.);
    branch.roads.build(&[[b, d]], RoadKind::Street);
    check(&mut net, &base, &branch);
    assert_eq!(net.routes[0].turns.as_ptr(), turns);
    // Both equidistant branches feed b. The newer edge also wins the
    // exact-distance frontage tie for the existing home at the junction.
    assert_eq!(net.lots[1].unwrap().edge, 2);
    let mut occupied = branch.clone();
    occupy(&mut occupied, d, Zone::Housing);
    check(&mut net, &branch, &occupied);
    let mut grid = occupied.clone();
    grid.roads.build(
        &paths(d, d + vec2(512., 384.), Stroke::Blocks, None),
        RoadKind::Street,
    );
    check(&mut net, &occupied, &grid);
    check(&mut net, &grid, &occupied);
    check(&mut net, &occupied, &base);
}

#[test]
fn suburban_bridge_split_and_reindexing_match_a_fresh_network() {
    let mut city = City::empty(DEFAULT_SEED);
    let [a, b, c, d] = [
        vec2(-384., 0.),
        vec2(-128., 0.),
        vec2(128., 0.),
        vec2(384., 0.),
    ];
    city.roads.build(&[[a, b]], RoadKind::Street);
    for (front, zone) in [
        (a, Zone::Commerce),
        (b, Zone::Housing),
        (c, Zone::Housing),
        (d, Zone::Industry),
    ] {
        occupy(&mut city, front, zone);
    }
    for front in [a, d] {
        city.sites.push(Site {
            kind: Service::Bus,
            parcel: parcel(front),
        });
    }
    let mut net = Network::new(&city);
    let turns = net.routes[0].turns.as_ptr();
    let mut detached = city.clone();
    detached.roads.build(&[[c, d]], RoadKind::Street);
    check(&mut net, &city, &detached);
    assert_eq!(net.components, 2);
    assert_eq!(net.routes[0].turns.as_ptr(), turns);
    let mut bridge = detached.clone();
    bridge
        .roads
        .build(&[[b, Vec2::ZERO], [Vec2::ZERO, c]], RoadKind::Highway);
    check(&mut net, &detached, &bridge);
    assert_eq!(net.components, 1);
    assert!(net.active.iter().all(|&s| s));
    check(&mut net, &bridge, &detached);
    let mut removed = detached.clone();
    removed.roads.edges.remove(0);
    removed.lots.swap_remove(1);
    check(&mut net, &detached, &removed);
    check(&mut net, &removed, &detached);
    check(&mut net, &detached, &city);
}

#[test]
fn even_a_slower_bypass_changes_the_existing_traffic_split() {
    let mut city = City::empty(DEFAULT_SEED);
    let a = Vec2::ZERO;
    let b = vec2(320., 0.);
    city.roads.build(&[[a, b]], RoadKind::Street);
    occupy(&mut city, a, Zone::Commerce);
    occupy(&mut city, b, Zone::Housing);
    let mut net = Network::new(&city);
    for kind in [RoadKind::Street, RoadKind::Highway] {
        let mut bypass = city.clone();
        let bend = vec2(160., 80.);
        bypass.roads.build(&[[a, bend], [bend, b]], kind);
        check(&mut net, &city, &bypass);
        assert!(net.load[1] > 0.);
        check(&mut net, &bypass, &city);
    }
}

#[test]
fn changed_coverage_inputs_cannot_keep_old_transit() {
    let mut city = City::empty(DEFAULT_SEED);
    let a = Vec2::ZERO;
    let b = vec2(512., 0.);
    city.roads.build(&[[a, b]], RoadKind::Street);
    occupy(&mut city, a, Zone::Housing);
    for front in [a, b] {
        city.sites.push(Site {
            kind: Service::Bus,
            parcel: parcel(front),
        });
    }
    let mut net = Network::new(&city);
    let mut moved = city.clone();
    moved.lots[0].parcel.pos += Vec2::X * 18.;
    check(&mut net, &city, &moved);
    let mut rerouted = moved.clone();
    rerouted.sites[1].kind = Service::Metro;
    check(&mut net, &moved, &rerouted);
    assert_eq!(net.transit, [0.]);
    check(&mut net, &rerouted, &city);
    assert!(net.transit[0] > 0.);
}

#[test]
fn valley_streets_and_undo_match_reload_through_a_month_of_growth() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::Valley.build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    // The east side of the first block shares five existing junctions.
    // Moving it west leaves the new streets entirely disconnected.
    for (a, components) in [(vec2(-2432., -768.), 1), (vec2(-2496., -768.), 2)] {
        let mut edited = city.clone();
        let original_load = sim.network.load.clone();
        let lines = paths(a, a + vec2(512., 384.), Stroke::Blocks, None);
        let cost = edited.road(&land, &lines, RoadKind::Street).unwrap();
        sim.edit(&edited, &city, &land);
        assert_eq!(sim.network.components, components);
        if components == 2 {
            // A detached block switches to sparse visits without changing
            // the assignment on any of the connected streets.
            assert!(sim.network.routes.iter().all(|r| r.by_node.is_empty()));
            assert!(sim.network.load.starts_with(&original_load));
        }
        let mut restored = edited.clone();
        let mut fresh = Simulation::new(&restored, &land);
        assert!(sim.network.routes == fresh.network.routes);
        assert_eq!(sim.network.load, fresh.network.load);
        for _ in 0..crate::simulation::MONTH {
            sim.step(&mut edited);
            fresh.step(&mut restored);
        }
        assert!(edited == restored);
        assert_eq!(sim.network.load, fresh.network.load);
        // Undo the streets and their price, keeping the month's growth.
        restored.roads = city.roads;
        restored.cash += cost;
        sim.edit(&restored, &edited, &land);
        let undo = Simulation::new(&restored, &land);
        assert!(sim.network.routes == undo.network.routes);
        assert_eq!(sim.network.load, undo.network.load);
        city = restored;
    }
}
