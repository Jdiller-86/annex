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
