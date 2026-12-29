//! Compare complete districts through ordinary construction and budget edits.
use super::*;
use crate::{land::DEFAULT_SEED, play::Start};

fn run(city: &mut City, sim: &mut Simulation, ticks: u64) {
    for _ in 0..ticks {
        sim.step(city);
    }
}

#[test]
fn a_town_cannot_gain_wealth_during_a_total_power_or_water_outage() {
    let land = Land::generate(DEFAULT_SEED);
    let town = Start::Town.build(&land).unwrap();
    for kind in [Service::Water, Service::Power] {
        let mut city = town.clone();
        let mut sim = Simulation::new(&city, &land);
        let site = city
            .sites
            .iter()
            .find(|s| s.kind == kind)
            .unwrap()
            .parcel
            .pos;
        city.demolish(site).unwrap();
        sim.edit(&city, &town, &land);
        assert_eq!(sim.stats.unmet[kind.index()], city.lots.len());
        // The new buildings are still young enough to stand empty for a
        // while. Civic coverage and parks remain excellent during the outage.
        for _ in 0..3 * MONTH / 10 {
            let before = city.lots.clone();
            run(&mut city, &mut sim, 10);
            for (lot, previous) in city.lots.iter().zip(before) {
                assert!(lot.occupied <= previous.occupied && lot.stage <= previous.stage);
                assert!(
                    lot.wealth <= previous.wealth,
                    "{kind:?} outage at tick {}: {previous:?} -> {lot:?}",
                    city.tick
                );
            }
        }
        assert_eq!(sim.stats.developed, 0);
        assert_eq!(sim.stats.ledger.receipts, [0; 4]);
        let vacant = city.clone();
        city.place(&land, site, kind).unwrap();
        sim.edit(&city, &vacant, &land);
        run(&mut city, &mut sim, 3 * MONTH);
        assert!(sim.stats.population() > 400 && sim.stats.jobs() > 0);
        assert!(city.lots.iter().any(|l| l.wealth == 3 && l.occupied > 0));
    }
}

#[test]
fn moving_the_plant_away_from_homes_improves_value_then_wealth() {
    let land = Land::generate(DEFAULT_SEED);
    let mut base = Start::Town.build(&land).unwrap();
    let plant = base
        .sites
        .iter()
        .find(|s| s.kind == Service::Power)
        .unwrap()
        .parcel
        .pos;
    base.demolish(plant).unwrap();
    base.road(
        &land,
        &[[vec2(-640., 0.), vec2(-1280., 0.)]],
        RoadKind::Street,
    )
    .unwrap();
    // Both mayors pay for the same road and the same plant on the same
    // network. At placement only the location of the emissions differs.
    let place = |x| {
        let mut city = base.clone();
        city.place(&land, vec2(x, 20.), Service::Power).unwrap();
        let mut sim = Simulation::new(&base, &land);
        sim.edit(&city, &base, &land);
        (city, sim)
    };
    let (mut outer, mut clean) = place(-1140.);
    let (mut inner, mut dirty) = place(-480.);
    assert_eq!(outer.cash, inner.cash);
    assert_eq!(clean.stats.supply, dirty.stats.supply);
    assert_eq!(clean.stats.ledger, dirty.stats.ledger);
    assert_eq!(clean.network.load, dirty.network.load);
    let exposed: Vec<_> = base
        .lots
        .iter()
        .enumerate()
        .filter(|(i, l)| l.zone == Zone::Housing && dirty.conditions[*i].pollution > 0.32)
        .map(|(i, _)| i)
        .collect();
    assert!(!exposed.is_empty() && clean.stats.polluted_homes < dirty.stats.polluted_homes);
    for &i in &exposed {
        assert!(clean.conditions[i].pollution < dirty.conditions[i].pollution);
        assert!(clean.conditions[i].value > dirty.conditions[i].value);
    }
    run(&mut outer, &mut clean, 6 * MONTH);
    run(&mut inner, &mut dirty, 6 * MONTH);
    // Affluent apartments allocate more floor area per resident. Compare
    // investment on the same plots instead of using population as a proxy.
    let wealthy = |city: &City| {
        exposed
            .iter()
            .filter(|&&i| city.lots[i].wealth == 3 && city.lots[i].occupied > 0)
            .count()
    };
    println!(
        "{} plots near the plant: high-wealth homes {} -> {}, monthly net {} -> {}",
        exposed.len(),
        wealthy(&inner),
        wealthy(&outer),
        dirty.stats.ledger.net(),
        clean.stats.ledger.net()
    );
    assert!(wealthy(&outer) > wealthy(&inner));
    assert!(clean.stats.ledger.net() > dirty.stats.ledger.net());
}

#[test]
fn a_cut_bridge_isolates_the_east_bank_even_with_spare_water_in_the_region() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::City.build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    let original = city.clone();
    let bridge = city
        .roads
        .edges
        .iter()
        .find(|e| e.kind == RoadKind::Highway)
        .unwrap();
    let ends = city.roads.ends(*bridge);
    let crossing = (ends[0] + ends[1]) * 0.5;
    let east = |l: &Lot| l.parcel.pos.x > crossing.x;
    let affected = city.lots.iter().filter(|lot| east(lot)).count();
    let towers: Vec<_> = city
        .sites
        .iter()
        .filter(|s| s.kind == Service::Water && s.parcel.pos.x > crossing.x)
        .map(|s| s.parcel.pos)
        .collect();
    let initial_load = sim.stats.supply.demand;
    city.demolish(crossing).unwrap();
    for pos in towers {
        city.demolish(pos).unwrap();
    }
    sim.edit(&city, &original, &land);
    assert_eq!(sim.network.components, 2);
    assert_eq!(sim.stats.disconnected, 0);
    assert_eq!(sim.stats.supply.demand, initial_load);
    assert_eq!(sim.stats.supply.ratios()[1], 1.);
    assert_eq!(sim.stats.unmet[1], affected);
    assert!(affected > 0 && affected < city.lots.len());
    for (i, lot) in city.lots.iter().enumerate() {
        let (need, capacity) = sim.network_usage(i, Service::Water.index()).unwrap();
        if east(lot) {
            assert!(need > 0 && capacity == 0);
            assert_eq!(sim.conditions[i].supply[1], 0.);
            assert_eq!(
                sim.development_hint(&city, i),
                "Add water on this road network"
            );
        } else {
            assert!(capacity >= need);
            assert_eq!(sim.conditions[i].supply[1], 1.);
        }
    }
    run(&mut city, &mut sim, 3 * MONTH);
    assert!(sim.stats.population() >= 100_000 && sim.stats.jobs() > 0);
    assert!(
        city.lots
            .iter()
            .filter(|l| east(l))
            .all(|l| l.stage == 0 && l.occupied == 0)
    );
    let split = city.clone();
    let cost = city.road(&land, &[ends], RoadKind::Highway).unwrap();
    sim.edit(&city, &split, &land);
    assert_eq!(city.cash, split.cash - cost);
    assert_eq!(sim.network.components, 1);
    assert_eq!(sim.stats.unmet[1], 0);
    run(&mut city, &mut sim, 6 * MONTH);
    let mut returned = [0; 5];
    for lot in city.lots.iter().filter(|l| east(l)) {
        returned[lot.zone.index()] += lot.occupied;
    }
    println!("East bank after reconnecting without new towers: {returned:?}");
    assert!(returned[..4].iter().all(|&n| n > 0));
    assert_eq!(sim.stats.unmet[1], 0);
    assert_eq!(sim.stats.ledger, Simulation::new(&city, &land).stats.ledger);
}

#[test]
fn valley_tax_shocks_reduce_occupancy_across_wealth_and_density() {
    let land = Land::generate(DEFAULT_SEED);
    let valley = Start::Valley.build(&land).unwrap();
    let mut control = valley.clone();
    let mut baseline = Simulation::new(&control, &land);
    let opening = baseline.stats.clone();
    assert!(opening.population() >= 100_000);
    run(&mut control, &mut baseline, 6 * MONTH);

    // Compare occupied space to available space in each tier. Some sites
    // redevelop as the higher rate frees up power elsewhere in the valley.
    let utilization = |city: &City, zone| {
        let mut tiers = [[(0u64, 0u64); 3]; 3];
        for l in city.lots.iter().filter(|l| l.zone == zone && l.stage > 0) {
            let (occupied, capacity) = &mut tiers[l.density as usize - 1][l.wealth as usize - 1];
            *occupied += u64::from(l.occupied);
            *capacity += u64::from(l.capacity());
        }
        tiers
    };
    for market in 0..3 {
        let mut city = valley.clone();
        let mut sim = Simulation::new(&city, &land);
        city.taxes[market] = 20;
        sim.refresh(&city);
        assert_eq!(sim.stats.occupied, opening.occupied);
        for i in 0..3 {
            if i == market {
                assert!(sim.stats.ledger.receipts[i] > opening.ledger.receipts[i]);
                assert!(sim.stats.rci[i] < opening.rci[i]);
            } else {
                assert_eq!(sim.stats.ledger.receipts[i], opening.ledger.receipts[i]);
                assert_eq!(sim.stats.rci[i], opening.rci[i]);
            }
        }
        run(&mut city, &mut sim, 6 * MONTH);
        let taxed = sim.stats.occupied;
        for z in crate::city::ZONES
            .into_iter()
            .filter(|z| crate::council::sector(*z) == market)
        {
            assert!(taxed[z.index()] < baseline.stats.occupied[z.index()]);
            let original = utilization(&control, z);
            let raised = utilization(&city, z);
            let mut groups = 0;
            for (d, row) in original.iter().enumerate() {
                for (w, &(occupied, capacity)) in row.iter().enumerate() {
                    let (now, space) = raised[d][w];
                    if capacity > 0 && space > 0 {
                        assert!(
                            now * capacity < occupied * space,
                            "{z:?}, density {}, wealth {}",
                            d + 1,
                            w + 1
                        );
                        groups += 1;
                    }
                }
            }
            println!(
                "{z:?}: {groups} comparable groups, {} -> {} occupants",
                baseline.stats.occupied[z.index()],
                taxed[z.index()]
            );
            assert!(groups >= 3);
            if matches!(z, Zone::Housing | Zone::Commerce) {
                assert_eq!(groups, 9);
            }
        }
        city.taxes = valley.taxes;
        sim.refresh(&city);
        run(&mut city, &mut sim, 6 * MONTH);
        assert!(sim.stats.occupied[market] > taxed[market]);
        if market == Zone::Industry.index() {
            assert!(sim.stats.occupied[Zone::Farm.index()] > taxed[Zone::Farm.index()]);
        }
    }
}

// cargo test --locked tax_rate_sweep -- --ignored --nocapture
#[test]
#[ignore = "six months at every legal rate for each market in all four sample cities"]
fn tax_rate_sweep() {
    let land = Land::generate(DEFAULT_SEED);
    for start in [Start::Town, Start::City, Start::Valley, Start::Metropolis] {
        let initial = start.build(&land).unwrap();
        for market in 0..3 {
            let mut previous = None;
            let mut outcomes = Vec::new();
            for rate in 0..=20 {
                let mut city = initial.clone();
                city.taxes[market] = rate;
                let mut sim = Simulation::new(&city, &land);
                // Before anyone can move, the tax base is identical. After
                // six months the rate with the best yield need not be 20%.
                let demand = sim.stats.rci[market];
                let receipts = sim.stats.ledger.receipts[market];
                if let Some((prior_demand, prior_receipts)) = previous {
                    assert!(demand <= prior_demand && receipts >= prior_receipts);
                }
                previous = Some((demand, receipts));
                let mut cash = initial.cash;
                for _ in 0..6 {
                    run(&mut city, &mut sim, MONTH);
                    let bill = sim.settled.unwrap();
                    cash += bill.revenue() - bill.costs();
                    assert_eq!(city.cash, cash);
                    if rate == 0 {
                        assert_eq!(bill.receipts[market], 0);
                    }
                }
                let s = &sim.stats;
                let occupants = match market {
                    2 => s.occupied[2] + s.occupied[3],
                    i => s.occupied[i],
                };
                outcomes.push((occupants, s.ledger.receipts[market], s.ledger.net()));
            }
            let base = initial.taxes[market] as usize;
            let peak_receipts = (0..=20).max_by_key(|&i| outcomes[i].1).unwrap();
            let peak_net = (0..=20).max_by_key(|&i| outcomes[i].2).unwrap();
            println!(
                "{start:?} market {market}: occupants at {base}% and 20% {} and {}, highest sector receipts at {peak_receipts}%, highest city net at {peak_net}%",
                outcomes[base].0, outcomes[20].0
            );
            assert!(outcomes[20].0 < outcomes[base].0);
        }
    }
}

#[test]
fn a_clinic_unlocks_high_density_farms_only_with_sufficient_coverage() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::Metropolis.build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    let fields: Vec<_> = city
        .lots
        .iter()
        .enumerate()
        .filter(|(_, l)| l.zone == Zone::Farm && l.density == 3)
        .map(|(i, _)| i)
        .collect();
    for &i in &fields {
        assert_eq!(city.lots[i].stage, 2);
        assert_eq!(
            sim.development_hint(&city, i),
            "Extend civic service coverage"
        );
    }
    let before = city.clone();
    let jobs = sim.stats.occupied[Zone::Farm.index()];
    let water = sim.stats.supply.demand_units(Service::Water.index());
    city.place(&land, vec2(1640., 1140.), Service::Health)
        .unwrap();
    sim.edit(&city, &before, &land);
    assert_eq!(city.cash, before.cash - Service::Health.price());
    assert!(city.lots == before.lots);
    let (served, remote): (Vec<_>, Vec<_>) = fields
        .into_iter()
        .partition(|&i| sim.conditions[i].civic > 0.09);
    assert!(!served.is_empty() && !remote.is_empty());
    for &i in &served {
        assert_eq!(sim.development_hint(&city, i), "Eligible for redevelopment");
    }
    for &i in &remote {
        assert_eq!(
            sim.development_hint(&city, i),
            "Extend civic service coverage"
        );
    }
    run(&mut city, &mut sim, 3 * MONTH);
    let upgraded = served.iter().filter(|&&i| city.lots[i].stage == 3).count();
    assert!(upgraded > 0);
    assert!(remote.iter().all(|&i| city.lots[i].stage == 2));
    assert!(sim.stats.occupied[Zone::Farm.index()] > jobs);
    assert!(sim.stats.supply.demand_units(Service::Water.index()) > water);
    assert_eq!(sim.stats.unmet, [0; 3]);
    println!(
        "{upgraded} farms upgraded, {} below the service threshold",
        remote.len()
    );
}
