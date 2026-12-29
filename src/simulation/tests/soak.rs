//! Let the normally funded sample cities run beyond their opening snapshots.
use super::*;
use crate::{land::DEFAULT_SEED, play::Start};

const YEAR: u64 = 12 * MONTH;

fn report(label: &str, city: &City, sim: &Simulation) {
    let s = &sim.stats;
    println!(
        "{label} month={} residents={} jobs={} developed={}/{} cash={} net={} RCI={:.3?} utility_load={:.0?} capacity={:.0?} unmet={:?}",
        city.tick / MONTH,
        s.population(),
        s.jobs(),
        s.developed,
        city.lots.len(),
        city.cash,
        s.ledger.net(),
        s.rci,
        s.supply.demand,
        s.supply.capacity,
        s.unmet
    );
}

fn advance(city: &mut City, sim: &mut Simulation, ticks: u64) {
    let mut cash = city.cash;
    for tick in city.tick + 1..=city.tick + ticks {
        sim.step(city);
        assert_eq!(city.tick, tick);
        if tick.is_multiple_of(MONTH) {
            // The forecast can change as tenants move, right up to collection.
            let bill = sim.stats.ledger;
            cash += bill.revenue() - bill.costs();
            audit(city, sim);
        }
        assert_eq!(city.cash, cash, "cash at tick {tick}");
    }
}

fn audit(city: &City, sim: &Simulation) {
    let s = &sim.stats;
    let tick = city.tick;
    let mut occupied = [0; 4];
    let mut developed = 0;
    for lot in &city.lots {
        assert!(
            lot.stage <= lot.density && lot.occupied <= lot.capacity(),
            "tick {tick}: {lot:?}"
        );
        occupied[lot.zone.index()] += lot.occupied;
        developed += usize::from(lot.stage > 0);
    }
    assert_eq!(s.occupied, occupied, "tick {tick}");
    assert_eq!(s.developed, developed, "tick {tick}");
    assert_eq!(
        s.rci,
        economy::demand(occupied, city.taxes),
        "stale demand at tick {tick}"
    );
    assert!(
        s.rci.iter().all(|d| (-1.0..=1.0).contains(d)),
        "tick {tick}: {:?}",
        s.rci
    );
    // All three sample layouts share utilities on a single road network.
    assert_eq!(sim.network.components, 1);
    assert_eq!(s.disconnected, 0);
    assert_eq!(sim.conditions.len(), city.lots.len());
    let mut capacity = [0.; 3];
    let mut upkeep = 0;
    for site in &city.sites {
        upkeep += site.kind.upkeep();
        if let Some(units) = site.kind.capacity() {
            capacity[site.kind.index()] += units as f32;
        }
    }
    assert_eq!(s.supply.capacity, capacity, "capacity at tick {tick}");
    assert_eq!(s.ledger.facilities, upkeep, "upkeep at tick {tick}");
    assert!(
        sim.network
            .load
            .iter()
            .all(|&load| load.is_finite() && load >= 0.),
        "invalid road load at tick {tick}"
    );
    let ratios = s.supply.ratios();
    assert_eq!(
        s.unmet,
        ratios.map(|r| if r < ADEQUATE { city.lots.len() } else { 0 }),
        "utility warnings at tick {tick}"
    );
    assert!(
        sim.conditions
            .iter()
            .all(|c| c.access && c.supply == ratios),
        "lot supply at tick {tick}"
    );
}

fn count_shortages(months: &mut [u32; 3], stats: &Stats) {
    for (count, n) in months.iter_mut().zip(stats.unmet) {
        *count += u32::from(n > 0);
    }
}

// Take a city-only snapshot one tick before collection, then keep the original
// simulation running. Comparing two freshly built networks would miss stale data.
fn replay_year(city: &mut City, sim: &mut Simulation, land: &Land) -> [u32; 3] {
    advance(city, sim, MONTH - 1 - city.tick % MONTH);
    let bytes = serde_json::to_vec(city).unwrap();
    let mut restored: City = serde_json::from_slice(&bytes).unwrap();
    let mut fresh = Simulation::new(&restored, land);
    assert!(*city == restored, "snapshot at tick {}", city.tick);
    assert!(
        sim.fields.cells == fresh.fields.cells,
        "fields at tick {}",
        city.tick
    );
    let mut shortages = [0; 3];
    for _ in 0..12 {
        let ticks = MONTH - city.tick % MONTH;
        advance(city, sim, ticks);
        advance(&mut restored, &mut fresh, ticks);
        count_shortages(&mut shortages, &sim.stats);
        let tick = city.tick;
        assert!(*city == restored, "city diverged at tick {tick}");
        assert_eq!(
            sim.stats.ledger, fresh.stats.ledger,
            "ledger at tick {tick}"
        );
        assert_eq!(sim.stats.rci, fresh.stats.rci, "demand at tick {tick}");
        assert_eq!(sim.areas, fresh.areas, "supply at tick {tick}");
        assert!(
            sim.network.load == fresh.network.load,
            "traffic at tick {tick}"
        );
    }
    shortages
}

#[test]
fn starter_recovers_after_replacing_its_water_tower() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::Town.build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    report("town", &city, &sim);
    let opening = sim.stats.clone();
    assert!(opening.ledger.net() < 0);
    advance(&mut city, &mut sim, YEAR);
    report("settled town", &city, &sim);
    assert!(sim.stats.population() > opening.population() && sim.stats.jobs() > opening.jobs());
    assert!(sim.stats.ledger.net() > 0);
    let tower = city
        .sites
        .iter()
        .find(|s| s.kind == Service::Water)
        .unwrap()
        .parcel
        .pos;
    let before = city.clone();
    city.demolish(tower).unwrap();
    sim.edit(&city, &before, &land);
    assert_eq!(sim.stats.unmet[1], city.lots.len());
    advance(&mut city, &mut sim, 3 * MONTH);
    report("outage", &city, &sim);
    assert_eq!(sim.stats.occupied, [0; 4]);
    assert_eq!(sim.stats.developed, 0);
    assert!(sim.stats.ledger.net() < 0 && city.cash < before.cash);
    assert!(sim.stats.rci.iter().all(|&d| d > 0.));

    let dry = city.clone();
    city.place(&land, tower, Service::Water).unwrap();
    sim.edit(&city, &dry, &land);
    assert_eq!(city.cash, dry.cash - Service::Water.price());
    assert_eq!(sim.stats.unmet[1], 0);
    let shortages = replay_year(&mut city, &mut sim, &land);
    report("restored town", &city, &sim);
    assert!(sim.stats.population() > opening.population() && sim.stats.jobs() > opening.jobs());
    assert!(sim.stats.ledger.net() > 0 && city.cash > before.cash);
    assert_eq!(shortages[1], 0);
}

#[test]
fn paid_utilities_support_two_years_of_growth_in_the_rationed_city() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::City.build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    report("city", &city, &sim);
    assert!(sim.stats.population() >= 100_000 && sim.stats.unmet[0] > 0);
    let mut baseline = city.clone();
    let mut control = Simulation::new(&baseline, &land);
    let mut cost = city
        .road(
            &land,
            &[
                [vec2(-1920., 0.), vec2(-2560., 0.)],
                [vec2(-2240., 0.), vec2(-2240., -320.)],
            ],
            RoadKind::Street,
        )
        .unwrap();
    // Compare the immediate fix with a build that allows for new demand.
    let mut kinds = std::iter::empty()
        .chain([Service::Power; 27])
        .chain([Service::Water; 6])
        .chain([Service::Waste; 5]);
    for i in 0..27 {
        for side in [-16., 16.] {
            // Part of the lane crosses broken ground. The rest of the plants
            // stand along its side street.
            let p = if i < 19 {
                vec2(-1960. - 32. * i as f32, side)
            } else {
                vec2(-2240. + side, -64. - 32. * (i - 19) as f32)
            };
            if city.site_at(&land, p, Service::Power).is_err() {
                continue;
            }
            let Some(kind) = kinds.next() else { break };
            city.place(&land, p, kind).unwrap();
            cost += kind.price();
        }
        if i == 1 {
            let mut partial = city.clone();
            let mut four = Simulation::new(&partial, &land);
            assert_eq!(four.stats.unmet[0], 0);
            advance(&mut partial, &mut four, MONTH);
            report("four plants after a month", &partial, &four);
            assert!(four.stats.supply.demand[0] > control.stats.supply.demand[0]);
        }
    }
    sim.edit(&city, &baseline, &land);
    assert_eq!(city.cash, baseline.cash - cost);
    assert_eq!(sim.stats.occupied, control.stats.occupied);
    assert_eq!(sim.stats.unmet, [0; 3]);
    report("paid expansion", &city, &sim);
    assert_eq!(replay_year(&mut city, &mut sim, &land), [0; 3]);
    advance(&mut baseline, &mut control, YEAR);
    report("first year of expanded services", &city, &sim);
    for _ in 0..12 {
        advance(&mut city, &mut sim, MONTH);
        advance(&mut baseline, &mut control, MONTH);
        assert_eq!(sim.stats.unmet, [0; 3], "shortage at tick {}", city.tick);
        assert!(sim.stats.ledger.net() > 0);
    }
    report("unchanged city", &baseline, &control);
    report("expanded city", &city, &sim);
    assert!(sim.stats.population() > control.stats.population());
    assert!(sim.stats.jobs() > control.stats.jobs());
    assert!(city.cash > baseline.cash);
}

#[test]
fn metropolis_raises_then_restores_residential_taxes() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::Metropolis.build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    report("metro", &city, &sim);
    assert!(sim.stats.population() >= 300_000);
    let mut baseline = city.clone();
    let mut control = Simulation::new(&baseline, &land);
    city.taxes[0] = 20;
    sim.refresh(&city);
    report("20% forecast", &city, &sim);
    assert_eq!(sim.stats.occupied, control.stats.occupied);
    assert!(sim.stats.rci[0] < control.stats.rci[0]);
    assert_eq!(sim.stats.rci[1..], control.stats.rci[1..]);
    assert!(sim.stats.ledger.receipts[0] > control.stats.ledger.receipts[0]);
    advance(&mut city, &mut sim, MONTH);
    report("first collection", &city, &sim);
    assert!(sim.stats.population() < control.stats.population());
    advance(&mut city, &mut sim, YEAR - MONTH);
    advance(&mut baseline, &mut control, YEAR);
    report("unchanged metro", &baseline, &control);
    report("20% after a year", &city, &sim);
    let taxed = sim.stats.clone();
    assert!(taxed.population() < control.stats.population());
    assert!(taxed.rci[1] < control.stats.rci[1] && taxed.jobs() < control.stats.jobs());

    city.taxes = baseline.taxes;
    sim.refresh(&city);
    assert!(sim.stats.rci[0] > taxed.rci[0]);
    assert_eq!(replay_year(&mut city, &mut sim, &land), [0; 3]);
    report("tax restored", &city, &sim);
    assert!(sim.stats.population() >= 300_000 && sim.stats.population() > taxed.population());
    assert!(sim.stats.jobs() > taxed.jobs() && sim.stats.ledger.net() > 0);
}

// cargo test --release --locked simulation::tests::soak -- --ignored --nocapture
#[test]
#[ignore = "50 years of monthly accounts for each paid sample city"]
fn fifty_years_without_intervention() {
    let land = Land::generate(DEFAULT_SEED);
    for (start, floor) in [
        (Start::Town, 1),
        (Start::City, 100_000),
        (Start::Metropolis, 300_000),
    ] {
        let mut city = start.build(&land).unwrap();
        let mut sim = Simulation::new(&city, &land);
        report("opening", &city, &sim);
        let mut shortages = [0; 3];
        let mut min_jobs = sim.stats.jobs();
        let mut max_jobs = min_jobs;
        let mut year_open = city.cash;
        for m in 1..=600 {
            advance(&mut city, &mut sim, MONTH);
            let s = &sim.stats;
            assert!(
                s.population() >= floor && s.jobs() > 0,
                "{start:?} +{m} months: {s:?}"
            );
            assert!(city.cash > 0, "{start:?} +{m} months: {s:?}");
            if m % 12 == 0 {
                assert!(city.cash > year_open, "{start:?} +{m} months: {s:?}");
                year_open = city.cash;
            }
            min_jobs = min_jobs.min(s.jobs());
            max_jobs = max_jobs.max(s.jobs());
            count_shortages(&mut shortages, s);
            if matches!(m, 12 | 120 | 300 | 600) {
                report(&format!("{start:?} +{m} months"), &city, &sim);
            }
        }
        println!("{start:?} jobs={min_jobs}..{max_jobs} months with shortages={shortages:?}");
    }
}
