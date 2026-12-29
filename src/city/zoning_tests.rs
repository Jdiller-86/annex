use super::*;
use crate::{
    land::DEFAULT_SEED,
    play::Start,
    road::{BLOCKS, Block, Stroke, blocks, paths},
};

#[test]
fn mixed_frontages_follow_the_same_kerb_for_the_entire_street() {
    for axis in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        let point = axis.perp() * 160.;
        let plots = (0..24)
            .map(|j| {
                let front = point + axis * (j as f32 * 24.);
                Parcel {
                    pos: front + axis.perp() * 20.,
                    front,
                    size: vec2(24. - plots::GAP, 28.),
                    yaw: axis.to_angle(),
                }
            })
            .collect();
        let homes = plots::subdivide(plots, Zone::Housing, 1, DEFAULT_SEED);
        assert!(homes.len() > 24);
        for p in homes {
            assert_eq!(p.front.dot(axis.perp()), 160.);
            assert_eq!(p.pos.dot(axis.perp()), 180.);
        }
    }
}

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
        "{developed} developed, {} plots, {} sites, {} roads",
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
        Some("This plot already has that zoning")
    );
    assert_eq!(
        plan(Zone::Farm).err(),
        Some("Clear the plot before switching between urban land and farms")
    );
}

fn block(kind: RoadKind, size: Block, count: Vec2) -> (Land, City, [Vec2; 2]) {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let a = vec2(-640., -480.);
    let cell = size.size(kind);
    let (lines, n) = blocks(a, a + cell * count, Vec2::X, cell);
    assert_eq!(n, [count.x as usize, count.y as usize]);
    city.roads.build(&lines, kind);
    (land, city, [a, a + cell * count])
}

fn inside(city: &City, land: &Land, [a, b]: [Vec2; 2], farm: bool) -> Vec<plots::Plot> {
    city.plots(land, a, b, farm)
}

#[test]
fn every_block_size_is_filled_back_to_back() {
    for kind in [RoadKind::Street, RoadKind::Avenue] {
        for size in BLOCKS {
            let (land, city, area) = block(kind, size, vec2(3., 3.));
            let farm = size == Block::Farm;
            let plots = inside(&city, &land, area, farm);
            assert_eq!(plots.len(), 9 * 2 * size.lots(), "{kind:?} {size:?}");
            // Two rows of lots leave less than a footpath between them.
            let cell = size.size(kind);
            let depth = 2. * (kind.width() * 0.5 + plots::SETBACK + plots::module(farm).y);
            assert!((0. ..4.7).contains(&(cell.y - depth)), "{kind:?} {size:?}");
            // Neighbours touch: only the corners of the block stay open.
            let row: f32 = plots
                .iter()
                .filter(|p| p.parcel.front.y == area[0].y && p.parcel.front.x < area[0].x + cell.x)
                .map(|p| p.parcel.size.x + plots::GAP)
                .sum();
            assert!(cell.x - row < 24.1, "{kind:?} {size:?}: {row}");
            assert_eq!(
                plots.iter().filter(|p| p.block == plots[0].block).count(),
                2 * size.lots()
            );
        }
    }
}

#[test]
fn a_filled_street_block_can_still_be_widened_to_avenues() {
    let (land, mut city, [a, b]) = block(RoadKind::Street, Block::Medium, vec2(2., 2.));
    assert_eq!(
        city.zone(&land, Brush { a, b }, Zone::Housing, 3),
        Ok(2 * 2 * 8)
    );
    let mid = a.midpoint(b);
    city.road(
        &land,
        &[
            [vec2(mid.x, a.y), vec2(mid.x, b.y)],
            [vec2(a.x, mid.y), vec2(b.x, mid.y)],
        ],
        RoadKind::Avenue,
    )
    .unwrap();
}

#[test]
fn the_layout_does_not_depend_on_the_drag_or_on_what_is_already_zoned() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    city.roads.build(
        &paths(vec2(-640., -480.), vec2(0., 96.), Stroke::Blocks, None),
        RoadKind::Street,
    );
    city.roads.build(
        &paths(
            vec2(-940., 170.),
            vec2(260., 280.),
            Stroke::Curve,
            Some(vec2(-470., 510.)),
        ),
        RoadKind::Avenue,
    );
    city.roads
        .build(&[[vec2(-250., 96.), vec2(65., 620.)]], RoadKind::Highway);
    let (low, high) = (vec2(-1000., -600.), vec2(400., 700.));
    let all: Vec<_> = city.plots(&land, low, high, false);
    assert!(all.len() > 250, "{}", all.len());
    for (i, a) in all.iter().enumerate() {
        assert!(city.clear_of_roads(a.parcel));
        assert!(a.parcel.buildable(&land));
        assert!(all[..i].iter().all(|b| !a.parcel.overlaps(b.parcel)));
    }
    let same =
        |p: Parcel, q: Parcel| p.pos.distance(q.pos) < 0.05 && (p.size - q.size).length() < 0.1;
    // A small window sees the same plots as the whole map.
    for (a, b) in [
        (vec2(-640., -480.), vec2(-500., -400.)),
        (vec2(-300., 0.), vec2(100., 400.)),
        (vec2(-900., 150.), vec2(-600., 420.)),
    ] {
        for p in city.plots(&land, a, b, false) {
            assert!(
                all.iter().any(|q| same(p.parcel, q.parcel)),
                "{:?}",
                p.parcel
            );
        }
    }
    // Zone every third plot. The others keep their place and size.
    for p in all.iter().step_by(3) {
        city.lots
            .push(Lot::new(p.parcel, Zone::Housing, 1, land.seed));
    }
    let rest = city.plots(&land, low, high, false);
    let kept = rest
        .iter()
        .filter(|p| all.iter().any(|q| same(p.parcel, q.parcel)))
        .count();
    let expected = all.len() - all.len().div_ceil(3);
    assert!(kept * 100 >= expected * 97, "{kept} of {expected}");
}

#[test]
fn a_junction_keeps_room_for_the_street_to_continue_across() {
    let land = Land::generate(DEFAULT_SEED);
    let mut city = City::empty(land.seed);
    let through = [vec2(-108., 0.), vec2(108., 0.)];
    city.roads
        .build(&[through, [Vec2::ZERO, vec2(0., -90.)]], RoadKind::Street);
    let (a, b) = (vec2(-120., -100.), vec2(120., 60.));
    assert_eq!(city.plots(&land, a, b, false).len(), 14);
    city.zone(&land, Brush { a, b }, Zone::Housing, 1).unwrap();
    city.road(&land, &[[Vec2::ZERO, vec2(0., 90.)]], RoadKind::Avenue)
        .unwrap();
}

#[test]
fn detached_plot_widths_fit_the_same_blocks_and_never_change_a_different_zone() {
    use plots::Frontage::*;
    let (land, city, area) = block(RoadKind::Street, Block::Long, vec2(2., 2.));
    let grid: Vec<_> = inside(&city, &land, area, false)
        .into_iter()
        .map(|p| p.parcel)
        .collect();
    let fit = |mode| plots::subdivide_for(grid.clone(), Zone::Housing, 1, city.seed, mode);
    let lengths =
        |parcels: &[Parcel]| -> f32 { parcels.iter().map(|p| p.size.x + plots::GAP).sum() };
    assert!(fit(Narrow).len() > fit(Mixed).len());
    assert!(fit(Mixed).len() > fit(Wide).len());
    for mode in [Narrow, Wide] {
        let lots = fit(mode);
        let mut reversed = grid.clone();
        reversed.reverse();
        let alternate = plots::subdivide_for(reversed, Zone::Housing, 1, city.seed, mode);
        assert!((lengths(&lots) - lengths(&grid)).abs() < 0.1);
        for (i, p) in lots.iter().enumerate() {
            assert!(p.buildable(&land) && p.size.x >= 11.5);
            assert!(lots[..i].iter().all(|q| !p.overlaps(*q)));
            assert!(
                alternate
                    .iter()
                    .any(|q| p.pos.distance(q.pos) < 0.01 && p.size.distance(q.size) < 0.01)
            );
        }
        for (zone, density) in [(Zone::Housing, 2), (Zone::Commerce, 1), (Zone::Farm, 1)] {
            assert_eq!(
                plots::subdivide_for(grid.clone(), zone, density, city.seed, mode),
                plots::subdivide(grid.clone(), zone, density, city.seed)
            );
        }
    }
}

#[test]
fn owners_share_a_street_front_in_different_widths_without_leaving_a_gap() {
    let front = |parcels: &[Parcel]| -> f32 { parcels.iter().map(|p| p.size.x + plots::GAP).sum() };
    let (land, city, area) = block(RoadKind::Street, Block::Long, vec2(2., 2.));
    let grid: Vec<_> = inside(&city, &land, area, false)
        .into_iter()
        .map(|p| p.parcel)
        .collect();
    let mut typical = Vec::new();
    for (zone, density) in [
        (Zone::Housing, 1),
        (Zone::Housing, 2),
        (Zone::Housing, 3),
        (Zone::Commerce, 1),
        (Zone::Commerce, 3),
        (Zone::Industry, 1),
    ] {
        let lots = plots::subdivide(grid.clone(), zone, density, city.seed);
        assert!((front(&lots) - front(&grid)).abs() < 0.1);
        for (i, a) in lots.iter().enumerate() {
            assert!((11.5..47.).contains(&a.size.x), "{zone:?} {}", a.size.x);
            assert!(grid.iter().any(|g| g.overlaps(*a)));
            assert!(lots[..i].iter().all(|b| !a.overlaps(*b)));
        }
        let wide = lots.iter().map(|p| p.size.x).fold(0., f32::max);
        let slim = lots.iter().map(|p| p.size.x).fold(99., f32::min);
        assert!(wide > slim * 1.25, "{zone:?} {density}: {slim} to {wide}");
        // The preview and the edit agree, whatever order the plots come in.
        let mut turned = grid.clone();
        turned.reverse();
        let again = plots::subdivide(turned, zone, density, city.seed);
        assert!(lots.iter().all(|p| {
            again
                .iter()
                .any(|q| p.pos.distance(q.pos) < 0.01 && (p.size - q.size).length() < 0.01)
        }));
        typical.push(front(&lots) / lots.len() as f32);
    }
    assert!(typical[0] < typical[1] && typical[1] < typical[2]);
    // What a merchant leaves open keeps its grid.
    let farms = plots::subdivide(grid.clone(), Zone::Farm, 1, 1);
    assert_eq!(farms, grid);
}
