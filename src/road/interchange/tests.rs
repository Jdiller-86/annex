use super::*;
use crate::{
    city::{Brush, City, Service, Zone},
    land::Land,
    simulation::Simulation,
};
use RoadKind::{Avenue, Highway, Street};
use glam::vec2;

fn at(city: &City, design: Design) -> Layout {
    Layout::at(&city.roads, design, Vec2::ZERO, Vec2::ZERO, true)
}

#[test]
fn interchange_connects_an_existing_cross_street_at_the_end_of_an_arm() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    city.road(&land, &[[vec2(-400., 0.), vec2(400., 0.)]], Highway)
        .unwrap();
    city.road(&land, &[[vec2(-120., 160.), vec2(120., 160.)]], Street)
        .unwrap();
    let mut sim = Simulation::new(&city, &land);
    assert_eq!(sim.network.components, 2);
    let old = city.clone();
    at(&city, Design::Diamond).build(&mut city, &land).unwrap();
    sim.edit(&city, &old, &land);
    city.roads.validate_junctions().unwrap();
    let port = city
        .roads
        .nodes
        .iter()
        .position(|&n| n == vec2(0., 160.))
        .unwrap();
    assert_eq!(city.roads.degrees()[port], 3);
    assert_eq!(sim.network.components, 1);
}

#[test]
fn interchange_ramp_pair_faces_an_existing_tee_without_a_hidden_link() {
    let land = Land::generate(1764);
    for s in [-1., 1.] {
        let mut city = City::empty(land.seed);
        city.road(&land, &[[vec2(-400., 0.), vec2(400., 0.)]], Highway)
            .unwrap();
        city.road(&land, &[[Vec2::ZERO, vec2(0., 256. * s)]], Avenue)
            .unwrap();
        let layout = at(&city, Design::Ramps);
        assert!(layout.ports().any(|p| p == vec2(0., 144. * s)));
        layout.build(&mut city, &land).unwrap();
        city.roads.validate_junctions().unwrap();
        assert!(city.roads.closest(vec2(0., s * 40.), 20.).is_none());
        assert_eq!(Simulation::new(&city, &land).network.components, 1);
    }
}

#[test]
fn interchange_commuters_cross_only_on_real_links_and_edit_matches_fresh_solve() {
    let land = Land::generate(1764);
    let mut base = City::empty(land.seed);
    base.road(&land, &[[vec2(-384., 0.), vec2(384., 0.)]], Highway)
        .unwrap();
    base.road(
        &land,
        &[
            [vec2(-384., 0.), vec2(-384., -240.)],
            [vec2(0., -320.), vec2(0., 320.)],
        ],
        Avenue,
    )
    .unwrap();
    for (zone, a, b) in [
        (Zone::Housing, vec2(-432., -240.), vec2(-340., 0.)),
        (Zone::Commerce, vec2(-48., 200.), vec2(48., 320.)),
    ] {
        assert!(base.zone(&land, Brush { a, b }, zone, 2).unwrap() > 0);
    }
    for lot in &mut base.lots {
        lot.stage = 2;
        lot.occupied = lot.capacity();
    }
    for design in [Design::Diamond, Design::Overpass] {
        let mut city = base.clone();
        let mut sim = Simulation::new(&base, &land);
        at(&city, design).build(&mut city, &land).unwrap();
        sim.edit(&city, &base, &land);
        let fresh = Simulation::new(&city, &land);
        assert_eq!(sim.network.load, fresh.network.load);
        assert_eq!(sim.network.lots, fresh.network.lots);
        assert!(sim.network.lots.iter().all(Option::is_some));
        let used = |part| {
            city.roads
                .edges
                .iter()
                .zip(&sim.network.load)
                .any(|(edge, &load)| edge.part() == Some(part) && load > 0.)
        };
        assert_eq!(used(Part::Ramp), design == Design::Diamond);
        assert_eq!(used(Part::Arm), design == Design::Diamond);
        sim.edit(&base, &city, &land);
        assert_eq!(sim.network.load, Simulation::new(&base, &land).network.load);
    }
}

#[test]
fn interchange_crossing_has_separate_grades_and_real_ramp_links() {
    let land = Land::generate(1764);
    for design in [Design::Diamond, Design::Overpass, Design::Ramps] {
        let mut city = City::empty(land.seed);
        let layout = at(&city, design);
        let quote = layout.plan(&city, &land).unwrap().cost;
        let before = city.cash;
        assert_eq!(layout.build(&mut city, &land), Ok(quote));
        assert_eq!(city.cash, before - quote);
        city.roads.validate_junctions().unwrap();
        assert_eq!(city.roads.edges.len(), layout.graph.edges.len());
        assert_eq!(city.roads.nodes.len(), layout.graph.nodes.len());
        assert!(!city.roads.nodes.contains(&Vec2::ZERO));
        let sim = Simulation::new(&city, &land);
        assert_eq!(
            sim.network.components,
            if design == Design::Overpass { 2 } else { 1 }
        );
        assert_eq!(sim.network.load.len(), city.roads.edges.len());
        assert!(sim.network.road_bill > 0);
        let built = city.clone();
        assert!(layout.build(&mut city, &land).is_err());
        assert_eq!(city, built);
    }
}

#[test]
fn interchange_replaces_a_crossing_and_preserves_all_four_approaches() {
    let land = Land::generate(1764);
    for theta in [0., 0.37, 1.93] {
        let mut city = City::empty(land.seed);
        let u = Vec2::from_angle(theta);
        let v = u.perp();
        city.road(&land, &[[-u * 400., u * 400.]], Highway).unwrap();
        city.road(&land, &[[v * 240., -v * 240.]], Street).unwrap();
        assert!(city.roads.degrees().contains(&4));
        let layout = at(&city, Design::Diamond);
        assert_eq!(layout.cross, Street);
        assert!(layout.axis.dot(u).abs() > 0.999);
        let quote = layout.plan(&city, &land).unwrap();
        assert_eq!(quote.reused, 512 * 23 + 320 * 5);
        layout.build(&mut city, &land).unwrap();
        let graph = &city.roads;
        graph.validate_junctions().unwrap();
        for p in layout.ports() {
            let id = graph
                .nodes
                .iter()
                .position(|n| n.distance(p) < ALIGN)
                .unwrap();
            assert_eq!(graph.degrees()[id], 2);
        }
        assert_eq!(
            graph.edges.iter().filter(|e| e.junction.is_none()).count(),
            4
        );
        assert_eq!(Simulation::new(&city, &land).network.components, 1);
        assert_eq!(city.demolish(Vec2::ZERO), Ok("Junction removed"));
        assert_eq!(city.roads.edges.len(), 4);
        assert_eq!(Simulation::new(&city, &land).network.components, 4);
    }
}

#[test]
fn interchange_protects_the_deck_and_accepts_ordinary_extensions() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    at(&city, Design::Diamond).build(&mut city, &land).unwrap();
    let initial = city.clone();
    for line in [
        [vec2(120., -240.), vec2(120., 240.)],
        [Vec2::ZERO, vec2(180., 0.)],
        [vec2(0., 32.), vec2(128., 32.)],
        [vec2(0., 80.), vec2(0., 240.)],
        [vec2(140., 24.), vec2(220., 110.)],
    ] {
        assert!(city.road(&land, &[line], Street).is_err());
        assert_eq!(city, initial);
    }
    let brush = Brush {
        a: Vec2::splat(-400.),
        b: Vec2::splat(400.),
    };
    assert!(city.zone(&land, brush, Zone::Housing, 1).is_err());
    assert!(city.place(&land, vec2(16., 57.), Service::Bus).is_err());
    for (a, b, kind) in [
        (vec2(256., 0.), vec2(400., 0.), Highway),
        (vec2(0., 160.), vec2(0., 320.), Avenue),
        (vec2(0., -160.), vec2(-128., -160.), Street),
    ] {
        city.road(&land, &[[a, b]], kind).unwrap();
        city.roads.validate_junctions().unwrap();
    }
    assert!(city.zone(&land, brush, Zone::Housing, 1).is_ok());
    assert!(city.lots.iter().all(|l| l.parcel.front.y.abs() >= 160.));
    assert_eq!(Simulation::new(&city, &land).network.components, 1);
}

#[test]
fn interchange_rejection_never_charges_or_modifies_reserved_land() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let empty = at(&city, Design::Overpass);
    for center in [vec2(5000., 0.), vec2(900., 0.)] {
        let layout = Layout::at(&city.roads, Design::Diamond, center, center, true);
        let before = city.clone();
        assert!(layout.build(&mut city, &land).is_err());
        assert_eq!(city, before);
    }
    city.cash = empty.plan(&city, &land).unwrap().cost - 1;
    let before = city.clone();
    assert!(empty.build(&mut city, &land).is_err());
    assert_eq!(city, before);
    city.road(&land, &[[vec2(47., -120.), vec2(85., 84.)]], Street)
        .unwrap();
    let before = city.clone();
    assert!(empty.build(&mut city, &land).is_err());
    assert_eq!(city, before);
}

#[test]
fn interchange_v1_omits_unused_metadata_and_rejects_corrupt_members() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    city.road(&land, &[[vec2(-420., 0.), vec2(420., 0.)]], Highway)
        .unwrap();
    let legacy = serde_json::to_string(&city).unwrap();
    assert!(!legacy.contains("junction"));
    assert_eq!(serde_json::from_str::<City>(&legacy).unwrap(), city);
    at(&city, Design::Diamond).build(&mut city, &land).unwrap();
    let restored: City = serde_json::from_slice(&serde_json::to_vec(&city).unwrap()).unwrap();
    assert_eq!(restored, city);
    restored.roads.validate_junctions().unwrap();
    for i in 0..4 {
        let mut g = city.roads.clone();
        let idx = g
            .edges
            .iter()
            .position(|e| e.part() == Some(Part::Lower))
            .unwrap();
        match i {
            0 => {
                g.edges.remove(idx);
            }
            1 => g.edges[idx].junction.as_mut().unwrap().anchor = usize::MAX,
            2 => g.edges[idx].a = g.edges[idx - 1].a,
            _ => g.nodes[g.edges[idx].a].x += 1.,
        }
        assert!(g.validate_junctions().is_err());
    }
}

#[test]
fn interchange_prices_do_not_move_with_rotation_and_only_through_pavement_is_credited() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    for design in [Design::Diamond, Design::Overpass, Design::Ramps] {
        let reference = at(&city, design).plan(&city, &land).unwrap().cost;
        for j in 0..65 {
            let axis = Vec2::from_angle(j as f32 * 0.063);
            let layout = Layout::new(design, vec2(31.8, -62.7), axis, Avenue);
            assert_eq!(layout.plan(&city, &land).unwrap().cost, reference);
        }
    }
    let price = at(&city, Design::Ramps).price;
    city.road(&land, &[[vec2(-400., 0.), vec2(400., 0.)]], Highway)
        .unwrap();
    city.road(&land, &[[Vec2::ZERO, vec2(0., 225.)]], Avenue)
        .unwrap();
    let quote = at(&city, Design::Ramps).plan(&city, &land).unwrap();
    assert_eq!(quote.reused, 416 * 23 + 64 * 12);
    assert_eq!(quote.cost + quote.reused, price);
}

#[test]
fn interchange_live_tip_wins_over_a_nearby_bulldozed_node() {
    use crate::road::{Stroke, paths};
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let tip = vec2(0., 160.);
    city.road(&land, &[[tip + vec2(0.21, 0.), vec2(87., 160.)]], Street)
        .unwrap();
    city.demolish(vec2(36., 160.)).unwrap();
    at(&city, Design::Diamond).build(&mut city, &land).unwrap();
    let id = city.roads.nodes.iter().position(|p| *p == tip).unwrap();
    assert_eq!(city.roads.snap(tip + vec2(5., 10.), false, 6.), tip);
    for (mode, end) in [
        (Stroke::Curve, vec2(140., 322.)),
        (Stroke::Blocks, vec2(256., 352.)),
    ] {
        let mut edited = city.clone();
        edited
            .road(&land, &paths(tip, end, mode, None), Street)
            .unwrap();
        assert!(edited.roads.degrees()[id] >= 2);
        assert_eq!(Simulation::new(&edited, &land).network.components, 1);
        edited.roads.validate_junctions().unwrap();
        edited.demolish(Vec2::ZERO).unwrap();
        assert!(edited.roads.degrees()[id] > 0);
        assert!(edited.roads.edges.iter().all(|e| e.junction.is_none()));
    }
}

#[test]
fn interchange_drag_across_two_highways_selects_the_upper_route() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    for dir in [Vec2::X, Vec2::Y] {
        city.road(&land, &[[-dir * 410., dir * 410.]], Highway)
            .unwrap();
    }
    for dir in [Vec2::X, Vec2::Y, -Vec2::Y] {
        let mut edited = city.clone();
        let layout = Layout::at(&city.roads, Design::Overpass, Vec2::ZERO, dir * 50., true);
        assert!(layout.axis.dot(dir).abs() > 0.999);
        assert_eq!(layout.build(&mut edited, &land), Ok(12_000));
        assert_eq!(Simulation::new(&edited, &land).network.components, 2);
        edited.roads.validate_junctions().unwrap();
    }
    assert!(at(&city, Design::Diamond).plan(&city, &land).is_err());
    assert!(at(&city, Design::Ramps).plan(&city, &land).is_err());
}

#[test]
fn interchange_overpass_upgrade_reuses_the_deck_and_leaves_outside_links_intact() {
    let land = Land::generate(1764);
    for theta in [0., 0.58, 2.5] {
        let mut city = City::empty(land.seed);
        let u = Vec2::from_angle(theta);
        let v = u.perp();
        city.road(&land, &[[-u * 384., u * 384.]], Highway).unwrap();
        city.road(&land, &[[v * 240., -v * 240.]], Avenue).unwrap();
        let mut direct = city.clone();
        at(&direct, Design::Diamond)
            .build(&mut direct, &land)
            .unwrap();
        let overpass = at(&city, Design::Overpass);
        assert_eq!(overpass.build(&mut city, &land), Ok(DECK_COST));
        let original = city.clone();
        let mut sim = Simulation::new(&city, &land);
        assert_eq!(sim.network.components, 2);
        let (_, p) = city.roads.overpass_near(u * 6., 24.).unwrap();
        let upgrade = Layout::at(&city.roads, Design::Diamond, p, p, true);
        let quote = upgrade.plan(&city, &land).unwrap();
        assert!(quote.upgrade.is_some());
        assert_eq!(quote.reused, DECK_COST + 512 * 23 + 320 * 12);
        assert_eq!(upgrade.build(&mut city, &land), Ok(quote.cost));
        assert_eq!(city.cash, direct.cash);
        city.roads.validate_junctions().unwrap();
        assert_eq!(city.roads.edges.len(), direct.roads.edges.len());
        assert_eq!(
            city.roads
                .edges
                .iter()
                .filter(|e| e.junction.is_none())
                .count(),
            4
        );
        sim.edit(&city, &original, &land);
        assert_eq!(sim.network.components, 1);
        assert_eq!(sim.network.load, Simulation::new(&city, &land).network.load);
        sim.edit(&original, &city, &land);
        assert_eq!(sim.network.components, 2);
    }
}

#[test]
fn interchange_upgrade_rejects_an_occupied_approach_before_charging() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    at(&city, Design::Overpass).build(&mut city, &land).unwrap();
    // The extension is legal at the overpass terminal. It would run
    // straight through the larger layout's ramp, so the retrofit must fail.
    city.road(&land, &[[vec2(-132., 112.), vec2(132., 112.)]], Street)
        .unwrap();
    let original = city.clone();
    let upgrade = at(&city, Design::Diamond);
    assert!(upgrade.build(&mut city, &land).is_err());
    assert_eq!(city, original);
    city.roads.validate_junctions().unwrap();
}

#[test]
fn interchange_respects_existing_plots_stops_and_unaffected_frontages() {
    let land = Land::generate(1764);
    let mut base = City::empty(land.seed);
    base.road(&land, &[[vec2(0., -384.), vec2(0., 384.)]], Avenue)
        .unwrap();
    for occupied in [false, true] {
        let mut city = base.clone();
        if occupied {
            city.zone(
                &land,
                Brush {
                    a: vec2(-48., -122.),
                    b: vec2(48., 122.),
                },
                Zone::Housing,
                2,
            )
            .unwrap();
        } else {
            city.place(&land, vec2(16., 42.), Service::Bus).unwrap();
        }
        let before = city.clone();
        let layout = at(&city, Design::Diamond);
        assert!(layout.build(&mut city, &land).is_err());
        assert_eq!(city, before);
    }
    base.place(&land, vec2(16., 240.), Service::Bus).unwrap();
    base.place(&land, vec2(24., -307.), Service::Park).unwrap();
    let before = base.sites.clone();
    at(&base, Design::Diamond).build(&mut base, &land).unwrap();
    assert_eq!(base.sites, before);
    let sim = Simulation::new(&base, &land);
    assert!(sim.network.sites.iter().all(Option::is_some));
}

#[test]
fn interchange_adjacent_groups_share_only_the_port_and_clear_independently() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let first = at(&city, Design::Diamond);
    first.build(&mut city, &land).unwrap();
    let center = vec2(-480., 0.);
    let next = Layout::at(&city.roads, Design::Overpass, center, center, true);
    next.build(&mut city, &land).unwrap();
    city.roads.validate_junctions().unwrap();
    assert_eq!(Simulation::new(&city, &land).network.components, 2);
    let tip = city
        .roads
        .nodes
        .iter()
        .position(|&p| p == vec2(-256., 0.))
        .unwrap();
    assert_eq!(city.roads.degrees()[tip], 2);
    city.demolish(vec2(-125., 33.)).unwrap();
    assert_eq!(city.roads.edges.len(), next.graph.edges.len());
    assert_eq!(city.roads.degrees()[tip], 1);
    city.roads.validate_junctions().unwrap();
}

#[test]
fn interchange_ramp_pair_replaces_only_the_continuous_part_of_a_split_tee() {
    let land = Land::generate(1764);
    let mut base = City::empty(land.seed);
    base.road(&land, &[[vec2(-400., 0.), vec2(400., 0.)]], Highway)
        .unwrap();
    base.road(&land, &[[Vec2::ZERO, vec2(0., 32.)]], Avenue)
        .unwrap();
    for end in [32., 80., 208.] {
        let mut city = base.clone();
        if end > 32. {
            city.road(&land, &[[vec2(0., end), vec2(0., 32.)]], Avenue)
                .unwrap();
        }
        let layout = at(&city, Design::Ramps);
        let quote = layout.plan(&city, &land).unwrap();
        assert_eq!(quote.reused, 416 * 23 + if end > 80. { 64 * 12 } else { 0 });
        layout.build(&mut city, &land).unwrap();
        city.roads.validate_junctions().unwrap();
        assert!(city.roads.closest(vec2(0., 32.), 12.).is_none());
        assert_eq!(Simulation::new(&city, &land).network.components, 1);
    }
    // A separate stub must survive, even when the existing T is replaced.
    base.road(&land, &[[vec2(0., 47.), vec2(0., 59.)]], Avenue)
        .unwrap();
    at(&base, Design::Ramps).build(&mut base, &land).unwrap();
    assert!(base.roads.closest(vec2(0., 53.), 1.).is_some());
    assert_eq!(Simulation::new(&base, &land).network.components, 2);
}
