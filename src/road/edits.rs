use super::*;
use crate::city::City;
use RoadKind::{Avenue, Street};

#[test]
fn freehand_extensions_snap_to_the_whole_turning_head() {
    let mut roads = Roads::default();
    roads.build(&[[vec2(-160., 0.), Vec2::ZERO]], Street);
    let end = roads.snap(vec2(7., 0.), false, 6.);
    assert_eq!(end, Vec2::ZERO);
    roads.build(&[[end, vec2(96., 56.)]], Street);
    assert_eq!(roads.degrees(), [1, 2, 1]);
    // The extra reach disappears when the street becomes a through road.
    let p = vec2(0., -7.);
    assert_eq!(roads.snap(p, false, 6.), p);

    // Grid rounding can land in the apron from outside the circle.
    let mut roads = Roads::default();
    let end = vec2(-7., 0.);
    roads.build(&[[vec2(-160., 0.), end]], Street);
    assert_eq!(roads.snap(vec2(6., 0.), true, 6.), end);
}

#[test]
fn every_column_meets_a_reused_grid_row() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    // The first corner is outside the old street, so the drag is unsnapped.
    let row = [[vec2(-384., 0.), vec2(80., 0.)]];
    city.road(&land, &row, Street).unwrap();
    let grid = paths(vec2(128., 0.04), vec2(-384., 192.), Stroke::Blocks, None);
    city.road(&land, &grid, Street).unwrap();
    for x in [-256., -128., 0.] {
        let i = city
            .roads
            .nodes
            .iter()
            .position(|&p| p.distance(vec2(x, 0.)) < 0.01)
            .unwrap();
        assert_eq!(city.roads.degrees()[i], 3);
    }
    let paid = city.clone();
    assert!(city.road(&land, &grid, Street).is_err());
    assert_eq!(city, paid);
}

#[test]
fn a_shallow_bend_cannot_duplicate_an_existing_street() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let a = Vec2::ZERO;
    let b = vec2(256., 0.);
    let cross = [vec2(128., -80.), vec2(128., 80.)];
    city.road(&land, &[[a, b], cross], Street).unwrap();
    let paid = city.clone();
    for offset in [0.2, 1., 8.] {
        let arc = paths(a, b, Stroke::Curve, Some(vec2(128., offset)));
        assert!(city.road(&land, &arc, Street).is_err(), "{offset}");
        assert_eq!(city, paid);
    }
    let bypass = paths(a, b, Stroke::Curve, Some(vec2(128., 80.)));
    city.road(&land, &bypass, Street).unwrap();
    city.road(&land, &bypass, Avenue).unwrap();
    assert!(city.road(&land, &bypass, Avenue).is_err());
}

#[test]
fn a_grazing_crossing_converts_the_shared_link_on_the_first_pass() {
    let land = Land::generate(1764);
    let grid = [
        [vec2(-96., 0.), vec2(96., 0.)],
        [vec2(0., -96.), vec2(0., 96.)],
    ];
    let mut base = City::empty(land.seed);
    base.road(&land, &grid, Street).unwrap();
    // The shallow approach follows 3 m of the old street into the junction.
    let shallow = [vec2(-400., 7.94), vec2(400., -8.06)];
    let full = quote(&land, &Roads::default(), &[shallow], Street).unwrap();
    assert_eq!(
        quote(&land, &base.roads, &[shallow], Street),
        Ok(full - 3 * 5)
    );
    // The diagonal acquires a slight kink when it snaps onto the junction.
    let diagonal = [vec2(-128., -127.7), vec2(128., 128.3)];
    let mut kink = base.clone();
    kink.road(&land, &[diagonal], Street).unwrap();
    for (mut city, line, arms) in [(base, shallow, 3), (kink, diagonal, 2)] {
        city.road(&land, &[line], Avenue).unwrap();
        let paid = city.clone();
        assert_eq!(
            city.roads.edges.iter().filter(|e| e.kind == Avenue).count(),
            arms
        );
        let [a, b] = line;
        assert!(city.road(&land, &[[b, a]], Avenue).is_err());
        assert_eq!(city, paid);
    }
}

#[test]
fn a_skew_link_in_an_old_layout_cannot_mask_the_selected_upgrade() {
    let land = Land::generate(1764);
    let mut roads = Roads {
        nodes: vec![Vec2::ZERO, vec2(8., 0.), vec2(4., 0.25)],
        edges: [(0, 1), (0, 2), (2, 1)]
            .map(|(a, b)| Edge {
                a,
                b,
                kind: Street,
                junction: None,
            })
            .into(),
    };
    let selected = [roads.ends(roads.edges[0])];
    assert_eq!(quote(&land, &roads, &selected, Avenue), Ok(8 * 12));
    roads.build(&selected, Avenue);
    assert_eq!(roads.edges[0].kind, Avenue);
    assert!(roads.edges[1..].iter().all(|e| e.kind == Street));
}

#[test]
fn extending_a_bridge_only_prices_the_new_span() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let a = Vec2::ZERO;
    let b = vec2(120., 0.);
    let c = vec2(1540., 0.);
    city.road(&land, &[[a, b]], Street).unwrap();
    let price = quote(&land, &city.roads, &[[b, c]], Street).unwrap();
    assert!(price > 1420 * 5);
    for line in [[a, c], [c, a], [vec2(64., 0.), c]] {
        assert_eq!(quote(&land, &city.roads, &[line], Street), Ok(price));
    }
    assert_eq!(city.road(&land, &[[a, c]], Street), Ok(price));
    assert!(city.road(&land, &[[b, c]], Street).is_err());

    let b = vec2(1120., -896.);
    let c = vec2(1280., -1024.);
    let mut roads = Roads::default();
    roads.build(&[[a, b]], Avenue);
    let tail = quote(&land, &roads, &[[b, c]], Avenue).unwrap();
    assert_eq!(quote(&land, &roads, &[[c, a]], Avenue), Ok(tail));
}

#[test]
fn dry_land_and_partial_upgrades_round_once() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let a = Vec2::ZERO;
    let b = vec2(-64., 0.);
    let c = vec2(-320., 0.);
    assert_eq!(city.road(&land, &[[a, b]], Street), Ok(64 * 5));
    assert_eq!(city.road(&land, &[[a, c]], Street), Ok(256 * 5));
    assert_eq!(city.road(&land, &[[a, b]], Avenue), Ok(64 * 12));
    assert_eq!(city.road(&land, &[[c, a]], Avenue), Ok(256 * 12));
    assert!(city.road(&land, &[[a, c]], Avenue).is_err());
}
