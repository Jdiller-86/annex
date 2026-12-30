use super::*;
use crate::{
    city::{City, Lot, Parcel, Zone},
    game::{Game, Options},
    land::{DEFAULT_SEED, Land},
    overlay::{LOTS, WIDTH},
    simulation::{MONTH, Simulation},
};

fn cell(p: Vec2) -> Bounds {
    Bounds::drag(p, p)
}

#[test]
fn painting_can_make_islands_and_holes_without_shifting_surviving_ids() {
    let mut map = Districts::default();
    assert!(map.valid() && map.is_empty());
    let northwest = Vec2::splat(-HALF);
    let southeast = Vec2::splat(HALF);
    let all = Bounds::drag(southeast, northwest);
    assert_eq!(all.dimensions(), [10240; 2]);
    assert_eq!(
        all.corners(),
        [northwest, vec2(HALF, -HALF), southeast, vec2(-HALF, HALF)]
    );
    let a = map.create(all).unwrap();
    let b = map
        .create(Bounds::drag(vec2(-100., -100.), vec2(100., 100.)))
        .unwrap();
    let f = map.footprints();
    assert_eq!((f[a].cells, f[b].cells), (N * N - 64, 64));
    assert_eq!(map.at(f[a].anchor), Some(a));
    assert_eq!(map.at(f[b].anchor), Some(b));
    assert!(map.paint(cell(southeast), Some(b)));
    assert!(!map.paint(cell(southeast), Some(b)));
    assert_eq!(map.at(northwest), Some(a));
    assert!(map.paint(cell(northwest), None));
    assert_eq!(map.at(northwest), None);
    map.remove(a);
    assert_eq!(map.at(southeast), Some(b));
    map.areas[b].as_mut().unwrap().rules.grants = true;
    assert_eq!(map.create(all).unwrap(), a);
    assert!(map.areas[b].is_none());
    assert_eq!(map.rules(map.at(southeast)), Policies::default());
    assert!(map.paint(all, None));
    assert_eq!(map, Districts::default());
}

#[test]
fn invalid_ids_names_and_orphaned_cells_never_reach_the_simulation() {
    let mut map = Districts::default();
    for i in 0..LIMIT {
        let j = map.create(cell(fields::center(i))).unwrap();
        assert_eq!(j, i);
        assert!(map.valid());
    }
    assert!(map.create(cell(Vec2::ZERO)).is_err());
    for bad in [
        "",
        "    ",
        "a\nb",
        "  west",
        "northbank",
        "1234567890123456789012345",
    ] {
        assert!(!map.valid_name(0, bad), "{bad:?}");
    }
    let mut invalid = map.clone();
    invalid.cells[34] = u8::MAX;
    assert!(!invalid.valid());
    invalid.cells[34] = 0;
    invalid.areas[0] = None;
    assert!(!invalid.valid());
    invalid.cells[0] = 0;
    assert!(invalid.valid());
    invalid.cells.pop();
    assert!(!invalid.valid());
    map.areas[0].as_mut().unwrap().name = "Northbank".into();
    assert!(!map.valid());
}

#[test]
fn air_cleanup_follows_the_source_even_outside_the_boundary() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let p = fields::center(fields::index(Vec2::ZERO));
    city.lots.push(Lot {
        parcel: Parcel {
            pos: p,
            front: p,
            size: vec2(16., 16.),
            yaw: 0.,
        },
        stage: 2,
        density: 2,
        zone: Zone::Industry,
        wealth: 1,
        occupied: 4,
        seed: 42,
        #[cfg(feature = "households")]
        residents: 0,
        #[cfg(feature = "households")]
        household_load: [0; 3],
        #[cfg(feature = "households")]
        projects: [0; 3],
        age: 50,
        skill: 0,
    });
    let mut sim = Simulation::new(&city, &land);
    let downwind = fields::index(p + vec2(96., 0.));
    let dirt = sim.fields.cells[downwind].pollution;
    assert!(dirt > 0.01);
    let neighbor = city
        .districts
        .create(cell(fields::center(downwind)))
        .unwrap();
    city.districts.areas[neighbor]
        .as_mut()
        .unwrap()
        .rules
        .clean_air = true;
    sim.fields.pollution(&city);
    assert_eq!(sim.fields.cells[downwind].pollution, dirt);
    let source = city.districts.create(cell(p)).unwrap();
    city.districts.areas[source]
        .as_mut()
        .unwrap()
        .rules
        .clean_air = true;
    sim.fields.pollution(&city);
    sim.refresh(&city);
    // The displayed exposure is a saturating response to the sum of all
    // emissions. Compare the actual source load, before the response curve.
    let emissions = |v: f32| v / (1. - v);
    assert!(
        (emissions(sim.fields.cells[downwind].pollution) - emissions(dirt) * 0.55).abs() < 1e-6
    );
    assert_eq!(sim.stats.ledger.programs, 19);
    assert_eq!(sim.stats.districts[source].jobs, 4);
    assert_eq!(sim.stats.districts[neighbor].jobs, 0);
}

#[test]
fn local_protection_preserves_existing_heights_while_neighbours_grow() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = crate::play::starter(&land).unwrap();
    let west = city
        .districts
        .create(Bounds::drag(vec2(-900., -720.), vec2(-416.1, 40.)))
        .unwrap();
    city.districts.areas[west].as_mut().unwrap().rules.low_rise = true;
    let mut sim = Simulation::new(&city, &land);
    let prior = city.lots.iter().map(|l| l.stage).collect::<Vec<_>>();
    for _ in 0..MONTH * 5 {
        sim.step(&mut city);
    }
    let mut protected = 0;
    let mut upgraded = 0;
    let mut advice = 0;
    for (i, lot) in city.lots.iter().enumerate() {
        if lot.zone != Zone::Housing {
            continue;
        }
        if city.districts.at(lot.parcel.pos) == Some(west) {
            assert!(lot.stage <= prior[i].max(1));
            protected += 1;
            if sim.development_hint(&city, i) == "District protects existing heights" {
                advice += 1;
            }
        } else if lot.stage > prior[i].max(1) {
            upgraded += 1;
        }
    }
    assert!(
        protected > 0 && upgraded > 0 && advice > 0,
        "{protected} / {upgraded} / {advice}"
    );
    let old = city.clone();
    city.districts.areas[west].as_mut().unwrap().rules.low_rise = false;
    sim.edit(&city, &old, &land);
    for _ in 0..MONTH * 4 {
        sim.step(&mut city);
    }
    assert!(
        city.lots
            .iter()
            .zip(&old.lots)
            .any(|(now, old)| now.zone == Zone::Housing
                && city.districts.at(now.parcel.pos) == Some(west)
                && now.stage > old.stage)
    );
}

#[test]
fn grants_improve_housing_at_high_tax_without_boosting_employers_demand() {
    let land = Land::generate(DEFAULT_SEED);
    let mut base = crate::play::starter(&land).unwrap();
    base.taxes[0] = 15;
    let mut funded = base.clone();
    let id = funded
        .districts
        .create(Bounds::drag(Vec2::splat(-HALF), Vec2::splat(HALF)))
        .unwrap();
    funded.districts.areas[id].as_mut().unwrap().rules.grants = true;
    let mut a = Simulation::new(&base, &land);
    let mut b = Simulation::new(&funded, &land);
    assert_eq!(a.stats.rci, b.stats.rci);
    assert_eq!(a.stats.ledger.receipts, b.stats.ledger.receipts);
    assert!(b.stats.ledger.net() < a.stats.ledger.net());
    for _ in 0..10 {
        a.step(&mut base);
        b.step(&mut funded);
    }
    assert!(b.stats.population() > a.stats.population());
    assert!(
        base.lots
            .iter()
            .zip(&funded.lots)
            .all(|(aa, bb)| aa.zone == Zone::Housing || aa == bb)
    );
}

#[test]
fn local_programs_change_demand_and_actual_water_load_and_settle_once() {
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    game.rebuild();
    let original = game.simulation.stats.ledger;
    let before = game.simulation.stats.supply.demand;
    let cash = game.city.cash;
    let borders = Bounds::drag(Vec2::splat(-HALF), Vec2::splat(HALF));
    game.district_change(|d| {
        d.create(borders).unwrap();
    });
    assert_eq!(original, game.simulation.stats.ledger);
    assert_eq!(before, game.simulation.stats.supply.demand);
    let rules = Policies {
        grants: true,
        clean_air: true,
        reuse: true,
        low_rise: true,
    };
    game.district_change(|d| d.areas[0].as_mut().unwrap().rules = rules);
    let stats = &game.simulation.stats;
    let after = stats.supply.demand;
    let total = stats.districts[0];
    assert_eq!(stats.population(), total.residents);
    assert_eq!(stats.jobs(), total.jobs);
    assert_eq!(stats.developed, total.developed as usize);
    assert!(total.water_saved > 0 && after[1] < before[1]);
    assert_eq!([after[0], after[2]], [before[0], before[2]]);
    assert!((before[1] - after[1] - total.water_saved as f32 / 100.).abs() < 0.01);
    assert_eq!(stats.ledger.programs, total.monthly(rules));
    assert!(stats.ledger.programs > 0 && stats.ledger.net() < original.net());
    assert_eq!(stats.ledger.receipts, original.receipts);
    assert_eq!(game.city.cash, cash);
    assert_eq!(rules.demand(Zone::Housing, 0.), 0.24);
    assert_eq!(rules.demand(Zone::Housing, 0.99), 1.);
    assert_eq!(rules.demand(Zone::Commerce, 0.), 0.);
    let pixels = game.district_pixels();
    for (i, l) in game.city.lots.iter().enumerate() {
        let index = fields::index(l.parcel.pos);
        assert_eq!(&pixels[WIDTH * N + LOTS as usize + i][..3], &COLORS[0]);
        assert_eq!(&pixels[WIDTH * (index / N) + index % N][..3], &COLORS[0]);
    }
    for _ in 1..MONTH {
        game.simulation.step(&mut game.city);
        assert_eq!(game.city.cash, cash);
    }
    game.simulation.step(&mut game.city);
    let settled = game.simulation.settled.unwrap();
    assert_eq!(cash + settled.net(), game.city.cash);
    assert!(settled.programs > 0);
    let played = game.city.clone();
    game.undo();
    assert_eq!(game.city.lots, played.lots);
    assert_eq!(game.city.cash, played.cash);
    assert_eq!(game.city.tick, played.tick);
    assert_eq!(game.simulation.settled, Some(settled));
    assert_eq!(game.simulation.stats.ledger.programs, 0);
    let rebuilt = Simulation::new(&game.city, &game.land);
    assert_eq!(game.simulation.fields.cells, rebuilt.fields.cells);
    assert_eq!(game.simulation.stats.ledger, rebuilt.stats.ledger);
    game.undo();
    assert!(game.city.districts.is_empty());
}
