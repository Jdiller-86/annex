use super::*;
use crate::{
    city::{Parcel, Site},
    road::RoadKind,
    simulation::Network,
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
