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
    let mut sim = Simulation::new(&city, &land);
    assert_eq!(sim.stats.unmet, [n; 3]);
    let remote = city.lots.len() - 1;
    let water = Service::Water.index();
    assert_eq!(
        sim.network_usage(remote, water),
        Some(((n as u32).div_ceil(5), 0))
    );
    assert!(sim.network_usage(0, water).unwrap().1 > 0);
    let demand = sim.stats.supply.demand;
    let split = city.clone();
    city.road(&land, &[[a, Vec2::ZERO]], RoadKind::Avenue)
        .unwrap();
    sim.edit(&city, &split, &land);
    assert_eq!(sim.stats.unmet, [0; 3]);
    assert_eq!(sim.stats.supply.demand, demand);
    assert_eq!(
        sim.network_usage(remote, water),
        sim.network_usage(0, water)
    );
    let joined = city.clone();
    city.demolish((a + b) * 0.5).unwrap();

    sim.edit(&city, &joined, &land);
    assert_eq!(sim.stats.disconnected, n);
    assert_eq!(sim.network_usage(remote, water), None);
    assert_eq!(sim.stats.unmet, [n; 3]);
    assert_eq!(sim.stats.supply.demand, demand);
}

#[test]
fn transit_improves_value_only_on_the_network_it_serves() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let a = vec2(-512., 0.);
    let b = vec2(-32., 0.);
    let offset = vec2(0., 96.);
    city.road(&land, &[[a, b], [a + offset, b + offset]], RoadKind::Street)
        .unwrap();
    city.zone(
        &land,
        Brush {
            a: vec2(-512., 60.),
            b: vec2(-32., 110.),
        },
        Zone::Housing,
        2,
    )
    .unwrap();
    let mut sim = Simulation::new(&city, &land);
    let original = sim.conditions.clone();
    let old = city.clone();
    for x in [-400., -240.] {
        city.place(&land, vec2(x, 6.), Service::Bus).unwrap();
    }
    sim.edit(&city, &old, &land);
    for (c, baseline) in sim.conditions.iter().zip(&original) {
        assert_eq!(c.transit, 0.);
        assert_eq!(c.value, baseline.value);
    }
    let separated = city.clone();
    city.road(&land, &[[a, a + offset]], RoadKind::Street)
        .unwrap();
    sim.edit(&city, &separated, &land);
    for (c, baseline) in sim.conditions.iter().zip(&original) {
        assert!(c.transit > 0. && c.value > baseline.value);
    }
    // A detached road elsewhere switches to component-local sampling, but
    // must not perturb even the lots at the edge of the original service.
    let joined = city.clone();
    let served = sim.conditions.clone();
    city.road(&land, &[[a - offset, b - offset]], RoadKind::Street)
        .unwrap();
    sim.edit(&city, &joined, &land);
    assert_eq!(sim.network.components, 2);
    for (c, baseline) in sim.conditions.iter().zip(&served) {
        assert_eq!(c.transit, baseline.transit);
        assert_eq!(c.value, baseline.value);
    }
    sim.edit(&separated, &city, &land);
    for (c, baseline) in sim.conditions.iter().zip(&original) {
        assert_eq!(c.transit, 0.);
        assert_eq!(c.value, baseline.value);
    }
}

#[test]
fn a_highway_dead_end_cannot_replace_lost_street_frontage() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let street = [vec2(-512., 0.), Vec2::ZERO];
    city.road(&land, &[street], RoadKind::Street).unwrap();
    let p = vec2(-256., 20.);
    city.zone(&land, Brush { a: p, b: p }, Zone::Housing, 1)
        .unwrap();
    city.demolish(vec2(-256., 0.)).unwrap();
    let front = city.lots[0].parcel.front;
    let highway = [front - Vec2::Y * 144., front];
    city.road(&land, &[highway], RoadKind::Highway).unwrap();
    let mut sim = Simulation::new(&city, &land);
    assert_eq!(sim.stats.disconnected, 1);
    assert!(!sim.conditions[0].access);
    let old = city.clone();
    city.road(&land, &[street], RoadKind::Street).unwrap();
    sim.edit(&city, &old, &land);
    assert_eq!(sim.stats.disconnected, 0);
    let access = sim.network.lots[0].unwrap();
    assert_eq!(city.roads.edges[access.edge].kind, RoadKind::Street);
}

#[test]
fn a_disconnected_plant_stops_supplying_and_emitting_until_reconnected() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let street = [vec2(-512., 0.), Vec2::ZERO];
    city.road(&land, &[street], RoadKind::Street).unwrap();
    city.place(&land, vec2(-320., 20.), Service::Power).unwrap();
    let mut sim = Simulation::new(&city, &land);
    let source = index(city.sites[0].parcel.pos);
    let pollution = sim.fields.cells[source].pollution;
    assert!(pollution > 0.);
    let connected = city.clone();
    city.demolish(vec2(-256., 0.)).unwrap();
    sim.edit(&city, &connected, &land);
    assert_eq!(sim.stats.supply.capacity[0], 0.);
    assert_eq!(sim.fields.cells[source].pollution, 0.);
    assert_eq!(sim.stats.ledger.facilities, Service::Power.upkeep());
    sim.edit(&connected, &city, &land);
    assert!(sim.stats.supply.capacity[0] > 0.);
    assert_eq!(sim.fields.cells[source].pollution, pollution);
}

#[test]
fn a_long_route_to_a_single_job_conserves_commuter_flow() {
    let mut city = City::empty(1);
    let a = vec2(-4800., -3000.);
    let b = vec2(4800., -3000.);
    let c = vec2(4800., 4000.);
    let d = vec2(-4800., 4000.);
    city.roads
        .build(&[[a, b], [b, c], [c, d]], RoadKind::Street);
    for (front, zone, occupied) in [(a, Zone::Housing, 100), (d, Zone::Commerce, 1)] {
        let parcel = Parcel {
            pos: front + Vec2::Y * 20.,
            front,
            size: vec2(30., 28.),
            yaw: 0.,
        };
        let mut lot = Lot::new(parcel, zone, 3, 42);
        lot.stage = 3;
        lot.occupied = occupied;
        city.lots.push(lot);
    }
    let mut net = Network::new(&city);
    net.assign(&city);
    // Only the middle link has no frontage trips of its own.
    assert!((net.load[1] * 425. - 36.).abs() < 1e-4, "{:?}", net.load);
    city.lots[1].occupied = 0;
    net.assign(&city);
    assert_eq!(net.load[1], 0.);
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
    assert_eq!(sim.settled, None);
    sim.step(&mut city);
    assert_eq!(city.cash, start + sim.stats.ledger.net());
    let base = sim.stats.ledger;
    city.taxes[0] = 18;
    sim.refresh(&city);
    let high = sim.stats.ledger;
    assert!((high.receipts[0] - 2 * base.receipts[0]).abs() <= 1);
    assert_eq!(high.costs(), base.costs());
    assert_eq!(high.net() + high.costs(), high.revenue());
    assert_eq!(sim.settled, Some(base));
    let before = city.cash;
    for _ in 0..MONTH {
        sim.step(&mut city);
    }
    assert_eq!(sim.settled, Some(sim.stats.ledger));
    assert_eq!(sim.settled.unwrap().net(), city.cash - before);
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
    let mut metro = crate::play::metropolis(&land, false).unwrap();
    let mut peak = Simulation::new(&metro, &land);
    assert!(peak.stats.population() >= 300_000 && peak.stats.ledger.net() > 0);
    assert_eq!(peak.stats.unmet[0], 0);

    // Industry and farms share a tax rate. Compare a full month with an
    // unchanged city so unrelated growth cannot mask their response.
    let mut taxed = metro.clone();
    let mut forecast = Simulation::new(&taxed, &land);
    taxed.taxes[2] = 20;
    forecast.refresh(&taxed);
    assert_eq!(forecast.stats.occupied, peak.stats.occupied);
    assert_eq!(forecast.stats.rci[..2], peak.stats.rci[..2]);
    assert!(forecast.stats.rci[2] < peak.stats.rci[2]);
    assert_eq!(
        forecast.stats.ledger.receipts[..2],
        peak.stats.ledger.receipts[..2]
    );
    assert!(forecast.stats.ledger.receipts[2] > peak.stats.ledger.receipts[2]);
    for _ in 0..MONTH {
        peak.step(&mut metro);
        forecast.step(&mut taxed);
    }
    for sector in [Zone::Industry, Zone::Farm] {
        let i = sector.index();
        assert!(
            forecast.stats.occupied[i] < peak.stats.occupied[i],
            "{sector:?}"
        );
    }
    assert_eq!(
        taxed.cash - forecast.stats.ledger.net(),
        metro.cash - peak.stats.ledger.net()
    );
    assert_eq!(
        forecast.stats.ledger,
        Simulation::new(&taxed, &land).stats.ledger
    );
}

#[test]
fn remedies_in_a_grown_city() {
    let land = Land::generate(1764);
    let city = crate::play::stress(&land).unwrap();
    let base = Simulation::new(&city, &land);
    let s = &base.stats;
    let id = base.network.busiest().unwrap();
    let edge = city.roads.edges[id];
    assert_eq!(edge.kind, RoadKind::Street);
    let ends = city.roads.ends(edge);
    let mut wider = city.clone();
    wider.road(&land, &[ends], RoadKind::Avenue).unwrap();
    let after = Simulation::new(&wider, &land);
    let center = (ends[0] + ends[1]) * 0.5;
    let index = wider.roads.closest(center, 1.).unwrap().0;
    println!(
        "Widen street at {center:?}: {:.3} => {:.3}, citywide {:.3}",
        base.network.load[id], after.network.load[index], after.stats.peak_traffic
    );
    assert!(after.network.load[index] < 0.65 * base.network.load[id]);
    assert!(after.stats.peak_traffic < s.peak_traffic);

    let mut tram = city.clone();
    for p in [vec2(-192., -188.), vec2(-316., -477.)] {
        tram.place(&land, p, Service::Metro).unwrap();
    }
    let rapid = Simulation::new(&tram, &land);
    println!(
        "Add metro near homes and jobs: peak {:.3} => {:.3}, mean {:.3} => {:.3}",
        s.peak_traffic, rapid.stats.peak_traffic, s.average_traffic, rapid.stats.average_traffic
    );
    assert!(rapid.stats.peak_traffic < s.peak_traffic);
    assert!(rapid.stats.average_traffic < s.average_traffic);
    assert_eq!(city.lots.len(), tram.lots.len());

    let mut powered = city.clone();
    powered
        .road(
            &land,
            &[[vec2(-1920., 0.), vec2(-2560., 0.)]],
            RoadKind::Street,
        )
        .unwrap();
    for x in [-2160., -2240., -2320., -2400.] {
        powered.place(&land, vec2(x, 16.), Service::Power).unwrap();
    }
    let full = Simulation::new(&powered, &land);
    println!(
        "Electricity rationed plots: {} => {}",
        s.unmet[0], full.stats.unmet[0]
    );
    assert!(s.unmet[0] > 0);
    assert_eq!(full.stats.unmet[0], 0);
    assert!(full.stats.ledger.net() > 0);

    let mut buffered = city.clone();
    buffered
        .zone(
            &land,
            Brush {
                a: vec2(-768., -288.),
                b: vec2(-640., 0.),
            },
            Zone::Commerce,
            2,
        )
        .unwrap();
    let clean = Simulation::new(&buffered, &land);
    let improved = city
        .lots
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            l.zone == Zone::Housing
                && l.stage > 0
                && clean.conditions[*i].pollution < base.conditions[*i].pollution
                && clean.conditions[*i].value > base.conditions[*i].value
        })
        .count();
    println!(
        "Commercial buffer: exposed homes {} => {}, homes with better value and air {}",
        s.polluted_homes, clean.stats.polluted_homes, improved
    );
    assert!(clean.stats.polluted_homes < s.polluted_homes && improved > 0);

    let mut starter = crate::play::starter(&land).unwrap();
    let mut early = Simulation::new(&starter, &land);
    let deficit = early.stats.ledger.net();
    starter.taxes = [13; 3];
    early.refresh(&starter);
    println!("Town budget: {deficit} => {}", early.stats.ledger.net());
    assert!(deficit < 0 && early.stats.ledger.net() > 0);
}

#[test]
fn district_gradients_refresh_jobs_and_hubs_when_frontages_change() {
    let land = Land::generate(crate::land::DEFAULT_SEED);
    let mut city = crate::play::valley::build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    for n in 0..4 {
        let old = city.clone();
        match n {
            0 => {
                // Remove employers by swapping, as the bulldozer does.
                for i in (0..city.lots.len()).step_by(9).rev() {
                    if city.lots[i].zone != Zone::Housing {
                        city.lots.swap_remove(i);
                    }
                }
            }
            1 => {
                city.sites.retain(|s| s.kind != Service::Bus);
            }
            2 => {
                for lot in city
                    .lots
                    .iter_mut()
                    .filter(|l| l.zone == Zone::Housing)
                    .step_by(5)
                {
                    lot.zone = Zone::Commerce;
                    lot.occupied = lot.capacity();
                }
            }
            _ => {
                city.roads.edges[0].kind = RoadKind::Avenue;
                city.roads.edges.reverse();
            }
        }
        sim.edit(&city, &old, &land);
        let mut fresh = Simulation::new(&city, &land);
        assert_eq!(sim.network.load, fresh.network.load);
        assert_eq!(sim.network.transit, fresh.network.transit);
        assert_eq!(sim.areas, fresh.areas);
        assert_eq!(sim.stats.population(), fresh.stats.population());
        assert_eq!(sim.stats.jobs(), fresh.stats.jobs());
        assert_eq!(sim.stats.ledger, fresh.stats.ledger);
        assert_eq!(sim.fields.waterfront, fresh.fields.waterfront);
        assert!(
            sim.fields.cells == fresh.fields.cells,
            "fields after edit {n}"
        );
        // Growth must make the same decisions after an edit and after a
        // reload, including changes in employment, coverage and land value.
        let mut reloaded = city.clone();
        for _ in 0..MONTH {
            sim.step(&mut city);
            fresh.step(&mut reloaded);
        }
        assert!(city == reloaded, "growth diverged after edit {n}");
        assert_eq!(sim.network.load, fresh.network.load);
        assert_eq!(sim.stats.ledger, fresh.stats.ledger);
    }
}

mod active;
mod districts;
mod soak;
