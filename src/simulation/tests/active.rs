use super::*;
use crate::{
    land::DEFAULT_SEED,
    play::Start,
    region::{Agreement, Proposal, Side},
    transit::{Level, Line, Mode},
};
use std::time::Instant;

fn with_lines(mut city: City, land: &Land) -> City {
    crate::district::sample::apply(&mut city);
    for mode in [Mode::Bus, Mode::Metro] {
        let stops: Vec<_> = city
            .sites
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (s.kind == mode.service()).then_some(i))
            .collect();
        for group in stops.windows(6).step_by(4) {
            let id = city.transit_lines.len();
            city.transit_lines.push(Line {
                name: format!("Line {id}"),
                color: (id % crate::transit::COLORS.len()) as u8,
                level: Level::Regular,
                mode,
                stops: group.to_vec(),
            });
        }
    }
    city.validate_lines().unwrap();
    let sim = Simulation::new(&city, land);
    assert!(sim.network.lines.runs.len() >= 10);
    assert!(sim.network.lines.runs.iter().all(|r| r.riders > 0.));
    let link = Proposal::survey(&city, land, &sim, Side::West, RoadKind::Street).unwrap();
    city.road(land, &link.lines, link.kind).unwrap();
    city.trade[Side::West as usize] = Agreement::Both;
    city
}

#[test]
fn a_road_query_preserves_flow_with_transit_car_sharing_and_trade() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = with_lines(Start::Metropolis.build(&land).unwrap(), &land);
    city.council.acts.push(crate::council::Act::CarSharing);
    let sim = Simulation::new(&city, &land);
    let network = &sim.network;
    let mut trade = false;
    let mut commute = false;
    for i in (0..network.load.len()).step_by(41).chain(
        sim.region
            .load
            .iter()
            .enumerate()
            .filter(|(_, v)| **v > 0.)
            .map(|(i, _)| i)
            .take(10),
    ) {
        let regional = sim.region.load.get(i).copied().unwrap_or(0.);
        let q = network.trace(&city, i, regional);
        trade |= q.trade > 0.;
        commute |= q.commute > 1.;
        assert!(q.local >= 0. && q.trade >= 0. && q.commute >= 0.);
        let expected = network.load[i] * q.capacity;
        let tolerance = 0.005 + expected * 0.00001;
        assert!(
            (q.local + q.trade + q.commute - expected).abs() < tolerance,
            "edge {i} has {expected} vehicles"
        );
        let mut sums = [0.; 2];
        for (lot, &n) in city.lots.iter().zip(&q.lots) {
            sums[usize::from(lot.zone != Zone::Housing)] += n;
        }
        assert!(
            sums.iter().all(|&n| (n - q.commute).abs() < tolerance),
            "{i}: {sums:?} vs {}",
            q.commute
        );
        for (j, &n) in q.roads.iter().enumerate() {
            let all = network.load[j] * Network::peak_capacity(city.roads.edges[j].kind);
            assert!(n >= 0. && n <= q.commute + tolerance && n <= all + tolerance);
        }
    }
    assert!(trade && commute);
}

/// `cargo test --release --locked -j 2 active_update_cpu -- --ignored --nocapture --test-threads 2`
/// One sample covers ten fixed ticks (750 ms of play at 8x), including one
/// growth and traffic update. Exclude setup, rendering and diagnostics.
#[test]
#[ignore = "release CPU timings for four years of active simulation per city"]
fn active_update_cpu() {
    let land = Land::generate(DEFAULT_SEED);
    let metro = Start::Metropolis.build(&land).unwrap();
    for (name, mut city) in [
        ("Metropolis", metro.clone()),
        ("Valley", Start::Valley.build(&land).unwrap()),
        ("Lines and policies", with_lines(metro, &land)),
        ("Expansion", crate::play::expansion(&land, false).unwrap()),
    ] {
        let mut sim = Simulation::new(&city, &land);
        if !city.transit_lines.is_empty() {
            assert!(sim.stats.ledger.programs > 0);
            assert!(sim.region.borders[Side::West as usize].report.trips > 0);
        }
        let mut samples = [0.; 480];
        let mut cash = city.cash;
        let opening = city.tick;
        for elapsed in &mut samples {
            sim.redeveloped.fill(false);
            let start = Instant::now();
            for _ in 0..10 {
                sim.step(&mut city);
            }
            *elapsed = start.elapsed().as_secs_f64() * 1e6;
            if city.tick.is_multiple_of(MONTH) {
                assert_eq!(sim.settled, Some(sim.stats.ledger));
                cash += sim.stats.ledger.net();
            }
            assert_eq!(city.cash, cash);
        }
        assert_eq!(city.tick - opening, 48 * MONTH);
        assert_eq!(sim.revision, 1 + samples.len() as u64);
        samples.sort_unstable_by(f64::total_cmp);
        println!(
            "{name}: {} lots, {} lines, {} residents, {} jobs, cash {} | mean {:.1} us, p50 {:.1} us, p95 {:.1} us",
            city.lots.len(),
            city.transit_lines.len(),
            sim.stats.population(),
            sim.stats.jobs(),
            city.cash,
            samples.iter().sum::<f64>() / samples.len() as f64,
            samples[samples.len() / 2],
            samples[samples.len() * 95 / 100],
        );
    }
}

// A fresh simulation must agree with a continuously running one even when
// last update's road loads already include the regional agreement.
#[test]
fn growth_and_trade_match_a_cold_start_between_moves() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = with_lines(Start::Metropolis.build(&land).unwrap(), &land);
    let mut sim = Simulation::new(&city, &land);
    let mut quiet = 0;
    for _ in 0..60 {
        let mut replay = city.clone();
        let mut cold = Simulation::new(&replay, &land);
        assert!(
            sim.fields.cells == cold.fields.cells,
            "map at tick {}",
            city.tick
        );
        sim.redeveloped.fill(false);
        for _ in 0..10 {
            sim.step(&mut city);
        }
        if city
            .lots
            .iter()
            .zip(&replay.lots)
            .all(|(a, b)| a.occupied == b.occupied)
        {
            quiet += 1;
        }
        for _ in 0..10 {
            cold.step(&mut replay);
        }
        assert!(city == replay, "growth diverged at tick {}", city.tick);
        assert_eq!(sim.redeveloped, cold.redeveloped);
        // Force a full assignment, including boarding and cross-border trips.
        cold.refresh(&replay);
        assert!(!cold.region.load.is_empty());
        assert_eq!(sim.region.load, cold.region.load);
        assert_eq!(sim.network.load, cold.network.load);
        assert_eq!(sim.network.transit, cold.network.transit);
        assert_eq!(sim.stats.ledger, cold.stats.ledger);
        for (a, b) in sim.network.lines.runs.iter().zip(&cold.network.lines.runs) {
            assert_eq!(a.loads, b.loads);
            assert_eq!(a.riders, b.riders);
        }
    }
    assert!(quiet > 0 && quiet < 60);
}
