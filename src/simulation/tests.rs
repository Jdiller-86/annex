use super::*;
use crate::{
    city::{Brush, Parcel, Service, Site},
    road::{RoadKind, Stroke, paths},
};
use glam::{Vec2, vec2};

pub fn town(land: &Land) -> City {
    let mut city = City::empty(land.seed);
    let (a, b) = (vec2(-640., -480.), vec2(0., 0.));
    city.road(land, &paths(a, b, Stroke::Blocks, None), RoadKind::Street)
        .unwrap();
    city.zone(
        land,
        Brush {
            a,
            b: vec2(-128., 0.),
        },
        Zone::Housing,
        3,
    )
    .unwrap();
    city.zone(
        land,
        Brush {
            a: vec2(-128., -480.),
            b: vec2(0., -192.),
        },
        Zone::Commerce,
        3,
    )
    .unwrap();
    city.zone(
        land,
        Brush {
            a: vec2(-128., -192.),
            b,
        },
        Zone::Industry,
        3,
    )
    .unwrap();
    for (i, kind) in [
        Service::Power,
        Service::Water,
        Service::Waste,
        Service::Fire,
        Service::Health,
        Service::School,
        Service::Park,
        Service::Police,
    ]
    .into_iter()
    .enumerate()
    {
        city.place(land, vec2(-40. - i as f32 * 76., 26.), kind)
            .unwrap();
    }
    city
}

#[test]
fn development_starts_with_utilities_and_reacts_to_losing_water() {
    let land = Land::generate(1764);
    let mut city = town(&land);
    let tower = city.sites.remove(1);
    let mut sim = Simulation::new(&city, &land);
    for _ in 0..MONTH * 3 {
        sim.step(&mut city);
    }
    assert_eq!(sim.stats.population(), 0);
    assert_eq!(sim.stats.unmet[1], city.lots.len());
    city.sites.push(tower);
    let mut sim = Simulation::new(&city, &land);
    for _ in 0..MONTH * 5 {
        sim.step(&mut city);
    }
    assert!(sim.stats.population() > 500, "{:?}", sim.stats);
    assert!(sim.stats.jobs() > 40);
    assert!(city.lots.iter().any(|l| l.stage >= 2));
    assert!(city.lots.iter().any(|l| l.wealth >= 2));
    city.sites.retain(|s| s.kind != Service::Water);
    let mut sim = Simulation::new(&city, &land);
    for _ in 0..MONTH * 2 {
        sim.step(&mut city);
    }
    assert_eq!(sim.stats.population(), 0);
}

#[test]
fn water_cannot_jump_to_unconnected_streets() {
    let land = Land::generate(1764);
    let mut city = town(&land);
    let a = vec2(0., 224.);
    let b = vec2(-384., 224.);
    city.road(&land, &[[a, b]], RoadKind::Street).unwrap();
    let n = city
        .zone(
            &land,
            Brush {
                a: a + 50.,
                b: b - 50.,
            },
            Zone::Housing,
            1,
        )
        .unwrap();
    let sim = Simulation::new(&city, &land);
    assert_eq!(sim.stats.unmet, [n; 3]);
    city.road(&land, &[[a, Vec2::ZERO]], RoadKind::Avenue)
        .unwrap();
    let sim = Simulation::new(&city, &land);
    assert_eq!(sim.stats.unmet, [0; 3]);
}

#[test]
fn congestion_responds_to_upgrades_and_paired_stops() {
    let mut city = City::empty(1);
    let a = Vec2::ZERO;
    let b = vec2(512., 0.);
    city.roads.build(&[[a, b]], RoadKind::Street);
    for (p, zone) in [(a, Zone::Housing), (b, Zone::Commerce)] {
        let parcel = Parcel {
            pos: p + Vec2::Y * 20.,
            front: p,
            size: vec2(25., 28.),
            yaw: 0.,
        };
        for n in 0..12 {
            let mut lot = Lot::new(parcel, zone, 3, n);
            lot.stage = 3;
            lot.occupied = 120;
            city.lots.push(lot);
        }
    }
    let measure = |city: &City| {
        let mut net = Network::new(city);
        net.assign(city);
        net.peak()
    };
    let overloaded = measure(&city);
    assert!(overloaded > 1.);
    let stop = |front| Site {
        kind: Service::Bus,
        parcel: Parcel {
            front,
            pos: front,
            size: vec2(5., 2.),
            yaw: 0.,
        },
    };
    city.sites.push(stop(a));
    assert_eq!(measure(&city), overloaded);
    city.sites.push(stop(b));
    let improved = measure(&city);
    assert!(improved < overloaded);
    city.roads.build(&[[a, b]], RoadKind::Avenue);
    assert!(measure(&city) < improved * 0.38);
}

#[test]
fn ledger_balances_and_a_tax_change_is_visible_before_collection() {
    let land = Land::generate(1764);
    let mut city = town(&land);
    let mut sim = Simulation::new(&city, &land);
    let start = city.cash;
    for _ in 0..MONTH - 1 {
        sim.step(&mut city);
    }
    assert_eq!(city.cash, start);
    sim.step(&mut city);
    assert_eq!(city.cash, start + sim.stats.ledger.net());
    let base = sim.stats.ledger;
    city.taxes[0] = 18;
    sim.refresh(&city);
    let high = sim.stats.ledger;
    assert!((high.receipts[0] - 2 * base.receipts[0]).abs() <= 1);
    assert_eq!(high.costs(), base.costs());
    assert_eq!(high.net() + high.costs(), high.revenue());
}

#[test]
fn city_growth_and_capacity_recovery() {
    let land = Land::generate(1764);
    let town = crate::play::starter(&land).unwrap();
    let stats = Simulation::new(&town, &land).stats;
    assert!((500..=2000).contains(&stats.population()));
    assert!(stats.ledger.net() < 0);
    let middle = crate::play::grow(&land, 5, false).unwrap();
    let mid_stats = Simulation::new(&middle, &land).stats;
    assert!((25_000..=75_000).contains(&mid_stats.population()));
    assert!(mid_stats.ledger.operations > stats.ledger.operations);
    let stress = crate::play::stress(&land).unwrap();
    let large = Simulation::new(&stress, &land);
    assert!(large.stats.developed >= 3000 && large.stats.population() >= 100_000);
    assert!(
        large.stats.unmet[0] > 0 && large.stats.polluted_homes > 0 && large.stats.peak_traffic > 1.
    );
    let mut previous = large.stats.population();
    let mut stressed = stress;
    let mut flow = large;
    for _ in 0..MONTH * 4 {
        flow.step(&mut stressed);
        let current = flow.stats.population();
        assert!(
            current.abs_diff(previous) < current / 50,
            "oscillating power ration: {previous} to {current}"
        );
        previous = current;
    }
    let metro = crate::play::metropolis(&land, false).unwrap();
    let peak = Simulation::new(&metro, &land);
    assert!(peak.stats.population() >= 300_000 && peak.stats.ledger.net() > 0);
    assert_eq!(peak.stats.unmet[0], 0);
}
