use super::*;
use crate::{
    land::DEFAULT_SEED,
    play::Start,
    road::{Stroke, paths},
};

/// Run with `cargo test --locked --release -j 2 zone_plan_cpu -- --ignored --nocapture --test-threads 2`.
/// Time the actual preview, including allocation and drop. Leave city creation,
/// road construction, input generation and reporting outside the samples.
#[test]
#[ignore = "release CPU benchmark on a developed Metropolis with vacant frontage"]
fn zone_plan_cpu() {
    use std::{hint::black_box, time::Instant};

    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::Metropolis.build(&land).unwrap();
    let vacant = vec2(-2304., 1824.);
    let end = vacant + vec2(2048., 1152.);
    city.road(
        &land,
        &paths(vacant, end, Stroke::Blocks, None),
        RoadKind::Street,
    )
    .unwrap();
    let developed = city.lots.iter().filter(|l| l.stage > 0).count();
    assert!(developed >= 5000);
    println!(
        "{developed} developed, {} lots, {} sites, {} roads",
        city.lots.len(),
        city.sites.len(),
        city.roads.edges.len()
    );
    let occupied = city
        .lots
        .iter()
        .rfind(|l| l.zone == Zone::Housing)
        .unwrap()
        .parcel
        .pos;
    let dense = vec2(-2304., -960.);
    let click = vacant + vec2(25., 21.);
    let small = vec2(64., 40.);
    let block = vec2(128., 96.);
    let district = vec2(640., 576.);
    let strip = vec2(2048., 0.);
    let expanse = vec2(2048., 2400.);
    let corner = vec2(-2560., -1152.);
    for (name, a, extent, zone) in [
        ("developed click", occupied, Vec2::ZERO, Zone::Industry),
        ("vacant click", click, Vec2::ZERO, Zone::Commerce),
        ("empty by road", dense, vec2(80., 0.), Zone::Housing),
        ("empty long strip", dense, strip, Zone::Commerce),
        ("developed small", dense, small, Zone::Commerce),
        ("vacant small", vacant, small, Zone::Housing),
        ("developed block", dense, block, Zone::Industry),
        ("vacant block", vacant, block, Zone::Housing),
        ("developed district", dense, district, Zone::Commerce),
        ("vacant district", vacant, district, Zone::Industry),
        ("developed expanse", dense, expanse, Zone::Housing),
        ("vacant expanse", vacant, end - vacant, Zone::Commerce),
        ("mixed expanse", corner, end - corner, Zone::Industry),
    ] {
        let b = a + extent;
        const SAMPLES: usize = 256;
        let mut times = [0.; SAMPLES];
        let brushes = std::array::from_fn::<_, 32, _>(|i| {
            let dx = if a == b { 0.1 } else { -1.5 };
            Brush {
                a,
                b: b + Vec2::X * (i as f32 * dx),
            }
        });
        let plan = |brush| city.zone_plan(&land, black_box(brush), zone, 3);
        for brush in brushes {
            drop(black_box(plan(brush)));
        }
        for (i, elapsed) in times.iter_mut().enumerate() {
            let brush = brushes[i % brushes.len()];
            let start = Instant::now();
            drop(black_box(plan(brush)));
            *elapsed = start.elapsed().as_secs_f64() * 1e6;
        }
        times.sort_unstable_by(f64::total_cmp);
        let (new, changes) = plan(brushes[0]).map_or((0, 0), |p| (p.new.len(), p.changes.len()));
        println!(
            "{name:20} {new:4} new, {changes:4} changed; p50 {:7.1} us, p95 {:7.1} us",
            times[SAMPLES / 2],
            times[SAMPLES * 95 / 100],
        );
    }
}

#[test]
fn clicks_near_rotated_corners_keep_the_original_lot_and_feedback() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    city.roads
        .build(&[[vec2(-100., 0.), vec2(100., 0.)]], RoadKind::Street);
    // A saved parcel can be up to 128 m on each side.
    let parcel = Parcel {
        pos: vec2(0., 76.),
        front: Vec2::ZERO,
        size: Vec2::splat(128.),
        yaw: std::f32::consts::FRAC_PI_4,
    };
    city.lots
        .push(Lot::new(parcel, Zone::Housing, 2, land.seed));
    let b = parcel.locate(vec2(63.9, -63.9));
    let brush = Brush {
        a: b - Vec2::X * 6.99,
        b,
    };
    let plan = |z| city.zone_plan(&land, brush, z, 2);
    let rezone = plan(Zone::Commerce).unwrap();
    assert_eq!(rezone.changes, [0]);
    assert!(rezone.new.is_empty());
    assert_eq!(
        plan(Zone::Housing).err(),
        Some("This lot already has that zoning")
    );
    assert_eq!(
        plan(Zone::Farm).err(),
        Some("Clear the plot before switching between urban land and farms")
    );
}

#[test]
fn indexed_drags_match_exhaustive_access_and_placement_in_order() {
    use crate::land::HALF;
    let land = Land::generate(DEFAULT_SEED);
    let mut city = Start::Town.build(&land).unwrap();
    let id = city.roads.closest(city.lots[0].parcel.front, 1.).unwrap().0;
    city.roads.edges.remove(id);
    // Exercise angled frontage, a highway crossing, deep fields, and an old
    // facility that spans several of the planner's smallest cells.
    city.roads.build(
        &paths(
            vec2(-940., 70.),
            vec2(260., 280.),
            Stroke::Curve,
            Some(vec2(-470., 510.)),
        ),
        RoadKind::Avenue,
    );
    city.roads
        .build(&[[vec2(-768., 480.), vec2(264., 480.)]], RoadKind::Street);
    city.roads
        .build(&[[vec2(-250., 72.), vec2(65., 620.)]], RoadKind::Highway);
    city.sites.push(Site {
        kind: Service::Park,
        parcel: Parcel {
            pos: vec2(-512., 408.),
            front: vec2(-512., 480.),
            size: Vec2::splat(128.),
            yaw: std::f32::consts::FRAC_PI_4,
        },
    });
    for (a, b) in [
        (Vec2::splat(-HALF), Vec2::splat(HALF)),
        (vec2(128., 512.), vec2(-768., -192.)),
        (vec2(-768., 394.), vec2(0., 564.)),
        (vec2(-640., -576.), vec2(-512., -480.)),
    ] {
        let brush = Brush { a, b };
        for zone in ZONES {
            let farm = zone == Zone::Farm;
            let mut changes = Vec::new();
            for (id, lot) in city.lots.iter().enumerate() {
                if farm == (lot.zone == Zone::Farm)
                    && (lot.zone != zone || lot.density != 2)
                    && brush.covers(lot.parcel.pos)
                    && city.roads.edges.iter().any(|&e| {
                        let [a, b] = city.roads.ends(e);
                        e.kind != RoadKind::Highway && distance(lot.parcel.front, a, b) <= 1.
                    })
                {
                    changes.push(id);
                }
            }
            let mut new = Vec::new();
            for p in city.frontage_candidates(brush, farm) {
                if p.buildable(&land)
                    && city.free(p)
                    && city.clear_of_roads(p)
                    && !new.iter().any(|&other| p.overlaps(other))
                {
                    new.push(p);
                }
            }
            let expected = if new.is_empty() && changes.is_empty() {
                Err("Drag across clear, level street or avenue frontage")
            } else {
                Ok((changes, new))
            };
            let actual = city
                .zone_plan(&land, brush, zone, 2)
                .map(|p| (p.changes, p.new));
            assert_eq!(actual, expected, "{zone:?} from {a:?} to {b:?}");
        }
    }
}

#[test]
fn a_click_between_two_plots_uses_street_order_then_the_first_free_plot() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    city.roads
        .build(&[[vec2(-108., 0.), vec2(108., 0.)]], RoadKind::Street);
    let p = vec2(0., 21.);
    let click = Brush { a: p, b: p };
    let first = city.zone_plan(&land, click, Zone::Housing, 1).unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first.new[0].front, vec2(-12., 0.));
    city.sites.push(Site {
        kind: Service::Park,
        parcel: first.new[0],
    });
    let second = city.zone_plan(&land, click, Zone::Housing, 1).unwrap();
    assert_eq!(second.len(), 1);
    assert_eq!(second.new[0].front, vec2(12., 0.));
}
