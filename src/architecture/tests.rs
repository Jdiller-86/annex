use super::*;
use crate::city::ZONES;
use glam::{Vec2, vec2};

#[test]
fn identical_gallery_lots_retain_their_ground_plan_but_change_their_silhouette() {
    // Ignore tints, material indices, order of emission and everything that
    // fades before the district band. Count only actual structural geometry.
    let geometry = |parts: &[Piece]| {
        let mut shapes: Vec<_> = parts
            .iter()
            .filter(|p| {
                p.max_distance >= DISTRICT
                    && matches!(
                        p.shape,
                        Shape::Box
                            | Shape::Shell
                            | Shape::Gable
                            | Shape::Hip
                            | Shape::Gambrel
                            | Shape::Tunnel
                            | Shape::Tube
                            | Shape::Lantern
                            | Shape::Mansard
                            | Shape::Spire
                            | Shape::Belfry
                            | Shape::Bay
                            | Shape::ShedRoof
                            | Shape::Dutch
                            | Shape::Jerkinhead
                            | Shape::Saltbox
                    )
            })
            .map(|p| {
                let [w, h, d, _] = p.data.scale;
                (
                    p.shape as usize,
                    p.data.origin.map(f32::to_bits),
                    [w, h, d].map(f32::to_bits),
                )
            })
            .collect();
        shapes.sort_unstable();
        shapes
    };
    let same_mesh = |a: &[Piece], b: &[Piece]| {
        a.len() == b.len()
            && a.iter().zip(b).all(|(x, y)| {
                x.shape == y.shape
                    && x.max_distance == y.max_distance
                    && bytemuck::bytes_of(&x.data) == bytemuck::bytes_of(&y.data)
            })
    };
    let mut city = crate::city::City::empty(1764);
    crate::scenarios::gallery(&mut city);
    let land = Land::generate(city.seed);
    assert_eq!(city.lots.len(), ZONES.len() * 20);
    for lot in &city.lots {
        let [auto, heritage, contemporary, garden] = STYLES.map(|style| {
            let mut parts = Vec::new();
            styled(&land, lot, &mut parts, style);
            parts
        });
        let mut default = Vec::new();
        develop(&land, lot, &mut default);
        assert!(same_mesh(&default, &auto), "default changed on {lot:?}");
        let variants = [&heritage, &contemporary, &garden];
        assert_eq!(variants.iter().filter(|v| same_mesh(v, &auto)).count(), 1);
        for parts in variants {
            assert_eq!(auto[0].data.origin, parts[0].data.origin);
            assert_eq!(auto[0].data.scale[..3], parts[0].data.scale[..3]);
            if matches!(lot.zone, Zone::Housing | Zone::Commerce | Zone::Office) {
                let ground = |pieces: &[Piece]| {
                    pieces
                        .iter()
                        .find(|p| {
                            p.max_distance == FAR
                                && (matches!(p.data.scale[3], BRICK | SIDING)
                                    || (SHOP..=window_display(15)).contains(&p.data.scale[3]))
                        })
                        .unwrap()
                        .data
                };
                let (a, b) = (ground(&auto), ground(parts));
                assert_eq!(a.origin, b.origin);
                assert_eq!(a.scale[..3], b.scale[..3]);
                let p = lot.plan();
                assert_eq!([b.scale[0], b.scale[2]], [p.width, p.depth]);
            }
        }
        let [h, c, g] = variants.map(|parts| geometry(parts));
        assert!(
            h != c && h != g && c != g,
            "same distant geometry on {lot:?}"
        );
    }
}

#[test]
fn residential_streets_vary_in_shape_even_with_identical_finishes() {
    use std::collections::HashSet;
    let land = Land::generate(1764);
    for (stage, minimum) in [(1, 6), (2, 4)] {
        for style in STYLES {
            let mut forms = HashSet::new();
            for address in 0..21 {
                let front = vec2(-421. + address as f32 * 25., -30.);
                let parcel = Parcel {
                    front,
                    pos: front + vec2(0., 20.65),
                    size: vec2(24.35, 28.),
                    yaw: 0.,
                };
                let mut lot = Lot::new(parcel, Zone::Housing, stage, 3);
                lot.seed = 7;
                lot.stage = stage;
                lot.wealth = 2;
                lot.age = 100;
                let mut parts = Vec::new();
                styled(&land, &lot, &mut parts, style);
                let silhouette: Vec<_> = parts
                    .iter()
                    .filter(|p| {
                        p.max_distance >= BLOCK
                            && p.data.scale[1] > 1.
                            && matches!(
                                p.shape,
                                Shape::Box
                                    | Shape::Shell
                                    | Shape::Gambrel
                                    | Shape::Gable
                                    | Shape::Hip
                                    | Shape::Saltbox
                                    | Shape::Dutch
                                    | Shape::Jerkinhead
                                    | Shape::Mansard
                            )
                    })
                    .map(|p| {
                        (
                            p.shape as usize,
                            (p.data.scale[0] * 10.) as u32,
                            (p.data.scale[1] * 10.) as u32,
                            p.data.origin[3] > 1.,
                        )
                    })
                    .collect();
                forms.insert(silhouette);
            }
            assert!(
                forms.len() >= minimum,
                "{style:?} only {} forms at stage {stage}",
                forms.len()
            );
        }
    }
}

#[test]
fn short_and_rotated_lots_keep_parking_and_loading_bays_clear() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut cars = 0;
    let mut factories = [0; 5];
    // Include the small plots left when an existing road becomes an avenue.
    for size in [vec2(23.35, 23.), vec2(26., 28.), vec2(31.75, 28.)] {
        for (seed, style) in (0..140).flat_map(|seed| STYLES.map(|s| (seed, s))) {
            let yaw = seed as f32 * 0.143;
            let pos = vec2(-122., 90.);
            let parcel = Parcel {
                pos,
                size,
                yaw,
                front: pos - Vec2::from_angle(yaw).perp() * (size.y * 0.5 + 10.65),
            };
            let center = |p: &Piece| parcel.local(vec2(p.data.origin[0], p.data.origin[2]));
            let half = |p: &Piece| {
                let [w, _, d, _] = p.data.scale;
                let axis = Vec2::from_angle(p.data.origin[3] - yaw);
                0.5 * (w * axis.abs() + d * axis.perp().abs())
            };
            for zone in [Zone::Housing, Zone::Commerce, Zone::Industry] {
                for stage in 1..=3 {
                    let mut lot = Lot::new(parcel, zone, stage, seed);
                    lot.stage = stage;
                    lot.age = 100;
                    lot.wealth = 1 + (seed % 3) as u8;
                    parts.clear();
                    styled(&land, &lot, &mut parts, style);
                    for part in &parts {
                        let [_, _, _, mat] = part.data.scale;
                        if matches!(mat, 11.1 | SOD)
                            || matches!(part.shape, Shape::Crown | Shape::Pine)
                        {
                            continue;
                        }
                        assert!(
                            part.data.scale[..3]
                                .iter()
                                .all(|d| d.is_finite() && *d > 0.)
                        );
                        let bound = center(part).abs() + half(part);
                        assert!(
                            (bound - size * 0.5).max_element() < 0.01,
                            "{zone:?} {} goes outside {size:?} at {:?} seed {seed} stage {stage} {:?}",
                            lot.variant(),
                            center(part),
                            part.data
                        );
                    }
                    for car in parts.iter().filter(|p| Shape::VEHICLES.contains(&p.shape)) {
                        cars += 1;
                        assert!(
                            parts.iter().any(|p| {
                                p.data.scale[3] == PAVEMENT
                                    && (p.data.origin[1] + p.data.scale[1] - car.data.origin[1])
                                        .abs()
                                        < 0.005
                                    && ((center(car) - center(p)).abs() + half(car) - half(p))
                                        .max_element()
                                        <= 0.
                            }),
                            "parked vehicle is not on its paving"
                        );
                        for other in &parts {
                            if std::ptr::eq(car, other)
                                || other.data.origin[1] >= car.data.origin[1] + car.data.scale[1]
                                || other.data.origin[1] + other.data.scale[1]
                                    < car.data.origin[1] + 0.1
                            {
                                continue;
                            }
                            let extent = match other.shape {
                                Shape::Crown | Shape::Pine => Vec2::splat(0.14),
                                _ => half(other),
                            };
                            let gap = (center(car) - center(other)).abs() - half(car) - extent;
                            assert!(
                                gap.max_element() > -0.01,
                                "{zone:?} {} parked car at {:?} overlaps {:?} at {:?} by {:?}, plot {size:?}, seed {seed}, stage {stage}",
                                lot.variant(),
                                center(car),
                                other.data,
                                center(other),
                                -gap
                            );
                        }
                    }
                    if zone == Zone::Industry {
                        let sign = parts.iter().find(|p| p.data.scale[3] == 17.).unwrap();
                        factories[lot.variant()] += 1;
                        for gate in parts.iter().filter(|p| p.data.scale[3] == ROLLER) {
                            if (center(gate).y - center(sign).y).abs() < 0.6 {
                                assert!(
                                    sign.data.origin[1] > gate.data.origin[1] + gate.data.scale[1],
                                    "industrial sign covers a loading door"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(cars > 500 && factories.iter().all(|n| *n > 20));
}

#[test]
fn occupied_floor_area_drives_capacity_and_level_of_detail() {
    for zone in ZONES {
        let mut avg = [[0.; 3]; 3];
        for stage in 1..=3 {
            for wealth in 1..=3 {
                for seed in 1..=80 {
                    let size = if zone == Zone::Farm {
                        vec2(70., 67.)
                    } else {
                        vec2(25., 28.)
                    };
                    let mut lot = Lot::new(
                        Parcel {
                            pos: Vec2::ZERO,
                            front: vec2(0., -21.),
                            size,
                            yaw: 0.,
                        },
                        zone,
                        stage,
                        seed,
                    );
                    assert_eq!(lot.capacity(), 0);
                    lot.stage = stage;
                    lot.wealth = wealth;
                    assert!(lot.capacity() > 0);
                    let plan = lot.plan();
                    assert!(
                        plan.width > 5.
                            && plan.depth > 5.
                            && plan.width < size.x
                            && plan.depth < size.y
                    );
                    avg[stage as usize - 1][wealth as usize - 1] += lot.capacity() as f32 / 80.;
                }
            }
        }
        for w in 0..3 {
            assert!(
                avg[0][w] < avg[1][w] && avg[1][w] < avg[2][w],
                "{zone:?} {avg:?}"
            );
        }
        if zone == Zone::Housing {
            assert!(
                avg[0][1] < 7. && (27.0..73.).contains(&avg[1][1]) && avg[2][1] > 130.,
                "{avg:?}"
            );
            assert!(
                avg.iter()
                    .all(|tier| tier[0] > tier[1] && tier[1] > tier[2])
            );
        }
    }
}

#[test]
fn silhouettes_persist_after_removing_small_details() {
    let mut city = crate::city::City::empty(1764);
    crate::scenarios::gallery(&mut city);
    let land = Land::generate(city.seed);
    for (lot, style) in city.lots.iter().flat_map(|lot| STYLES.map(|s| (lot, s))) {
        let mut modules = Vec::new();
        styled(&land, lot, &mut modules, style);
        let counts = [10., 1200., 2600., 14000.]
            .map(|d| modules.iter().filter(|v| v.max_distance > d).count());
        assert!(counts.windows(2).all(|a| a[0] >= a[1]) && counts[0] > counts[3] && counts[3] >= 2);
        assert!(
            modules
                .iter()
                .any(|p| p.max_distance > 15000. && p.data.scale[1] >= lot.plan().floor_height)
        );
        if lot.zone == Zone::Housing && lot.stage == 1 {
            let pad = modules[0].data;
            let wall = modules
                .iter()
                .find(|p| p.max_distance == FAR && matches!(p.data.scale[3], BRICK | SIDING))
                .unwrap()
                .data;
            assert!((pad.origin[1] + pad.scale[1] - wall.origin[1]).abs() < 0.001);
            for roof in modules
                .iter()
                .filter(|p| p.max_distance == FAR && p.data.scale[3] == SHINGLE)
            {
                assert!((wall.origin[1] + wall.scale[1] - roof.data.origin[1]).abs() < 0.001);
            }
        }
    }
}

#[test]
fn addresses_separate_neighbours_and_paths_reach_the_curb() {
    use std::collections::HashSet;
    let land = Land::generate(1764);
    let mut city = crate::city::City::empty(1764);
    crate::scenarios::gallery(&mut city);
    let mut industry = HashSet::new();
    let mut signage = Vec::new();
    for lot in &city.lots {
        let mut parts = Vec::new();
        develop(&land, lot, &mut parts);
        if lot.zone == Zone::Industry {
            industry.insert(lot.variant());
        }
        if lot.zone == Zone::Commerce {
            let label = parts
                .iter()
                .find(|p| p.data.scale[3] == 17.)
                .unwrap()
                .data
                .color[3];
            for &(other, previous) in &signage {
                let previous_front: Vec2 = other;
                if lot.parcel.front.distance(previous_front) < 31. && lot.stage < 3 {
                    assert_ne!(label, previous);
                }
            }
            signage.push((lot.parcel.front, label));
        }
        if lot.zone == Zone::Housing && lot.stage == 1 {
            let slope = parts.iter().find(|p| p.data.scale[3] == SOD).unwrap().data;
            let bottom = slope.origin[1] + slope.scale[1] - slope.scale[2] * 0.5 * slope.color[3];
            let lawn = bottom + slope.scale[2] * slope.color[3];
            assert!((bottom - crate::road::grade(&land, lot.parcel.front)).abs() < 0.03);
            assert!((lawn - surface(&land, lot.parcel)).abs() < 0.016);
        }
    }
    assert_eq!(signage.len(), 20);
    assert_eq!(industry.len(), 5);
}

#[test]
fn bus_shelters_and_metro_entrances_leave_the_sidewalk_clear() {
    use crate::city::{City, Service};
    use crate::road::RoadKind;
    let land = Land::generate(1764);
    for k in [Service::Bus, Service::Metro] {
        for kind in [RoadKind::Street, RoadKind::Avenue] {
            let mut c = City::empty(1764);
            c.road(&land, &[[vec2(-384., -128.), vec2(-128., -128.)]], kind)
                .unwrap();
            c.place(&land, vec2(-224., -126.), k).unwrap();
            let mut parts = Vec::new();
            facility(&land, &c.sites[0], &mut parts);
            for piece in parts {
                let p = piece.data;
                let center = p.origin[2] + 128. - kind.width() * 0.5;
                assert!(center - p.scale[2] * 0.5 > -0.05 && center + p.scale[2] * 0.5 < 1.62);
            }
        }
    }
}

#[test]
fn planted_rows_haylofts_and_packing_sheds_match_the_field() {
    let land = Land::generate(1764);
    let mut city = crate::city::City::empty(1764);
    crate::scenarios::gallery(&mut city);
    let mut seen = [false; 5];
    for (lot, style) in city
        .lots
        .iter()
        .filter(|l| l.zone == Zone::Farm)
        .flat_map(|lot| STYLES.map(|s| (lot, s)))
    {
        let mut parts = Vec::new();
        styled(&land, lot, &mut parts, style);
        let has = |s| parts.iter().any(|p| p.shape == s);
        let material = |m| parts.iter().any(|p| p.data.scale[3] == m);
        let kind = lot.variant();
        seen[kind] = true;
        match kind {
            0 => assert!(has(Shape::CropRow) && material(TANK)),
            1 => assert!(material(CANVAS) && has(Shape::Crown)),
            2 => assert!(material(VINES) && has(Shape::Hip)),
            3 => assert!(has(Shape::Gambrel) && material(HAY)),
            _ => assert!(has(Shape::CropRow) && has(Shape::Tunnel)),
        }
        if let Some(awning) = parts.iter().find(|p| p.data.scale[3] == CANVAS) {
            let canopy = awning.data;
            let mut supports = 0;
            for post in parts
                .iter()
                .filter(|p| p.data.scale[3] == TIMBER && p.data.scale[1] > 2.)
            {
                let offset = vec2(
                    post.data.origin[0] - canopy.origin[0],
                    post.data.origin[2] - canopy.origin[2],
                );
                let z = offset.dot(lot.parcel.along().perp());
                let bottom = canopy.origin[1] + z * canopy.color[3];
                let top = post.data.origin[1] + post.data.scale[1];
                assert!((bottom..=bottom + canopy.scale[1]).contains(&top));
                assert!(post.max_distance >= awning.max_distance);
                supports += 1;
            }
            assert_eq!(supports, 4);
        }
        for part in &parts {
            let [x, _, z, _] = part.data.origin;
            let a = lot.parcel.local(vec2(x, z));
            assert!(a.x.abs() <= lot.parcel.size.x * 0.5 + 0.01);
            assert!(a.y.abs() <= lot.parcel.size.y * 0.5 + 2.);
        }
    }
    assert!(seen.iter().all(|present| *present));
}

#[test]
fn redevelopment_keeps_foundations_and_removes_the_crane_at_completion() {
    let mut city = crate::city::City::empty(1764);
    crate::scenarios::gallery(&mut city);
    let land = Land::generate(city.seed);
    let mut cranes = 0;
    for style in STYLES {
        for lot in &mut city.lots {
            let steps = lot.build_steps();
            if steps == 0 {
                continue;
            }
            let mut base = None;
            let mut previous = 0.;
            for age in 0..=steps {
                lot.age = age;
                let mut parts = Vec::new();
                styled(&land, lot, &mut parts, style);
                let pad = parts[0].data;
                assert_eq!(pad.origin, *base.get_or_insert(pad.origin));
                let site = parts.iter().any(|v| v.shape == Shape::Crane);
                if site {
                    assert_eq!(lot.stage, 3);
                    assert!(age < steps);
                    cranes += 1;
                }
                let top = parts
                    .iter()
                    .filter(|p| p.max_distance == FAR && (3.0..4.0).contains(&p.data.scale[3]))
                    .map(|p| p.data.origin[1] + p.data.scale[1])
                    .fold(f32::MIN, f32::max);
                assert!(
                    top > previous,
                    "facade did not rise at step {age} of {steps} for {lot:?}"
                );
                previous = top;
                assert!(
                    parts
                        .iter()
                        .all(|p| p.data.scale[..3].iter().all(|s| *s > 0. && s.is_finite()))
                );
            }
        }
    }
    assert!(cranes > 0);
}

#[test]
fn projecting_balconies_meet_their_walls_after_setbacks_and_rotation() {
    let land = Land::generate(1764);
    let mut slabs = 0;
    let mut terraces = 0;
    for stage in [2, 3] {
        for (seed, style) in (1..=240).flat_map(|seed| STYLES.map(|s| (seed, s))) {
            let yaw = seed as f32 * 0.143;
            let pos = vec2(-74., 0.);
            let parcel = Parcel {
                pos,
                front: pos - Vec2::from_angle(yaw).perp() * 22.,
                size: vec2(25., 31.),
                yaw,
            };
            let mut lot = Lot::new(parcel, Zone::Housing, stage, seed);
            lot.age = 100;
            lot.stage = stage;
            let mut pieces = Vec::new();
            styled(&land, &lot, &mut pieces, style);
            if pieces.iter().any(|p| p.data.scale[3] == HEDGE) {
                terraces += 1;
            }
            let local = |p: &Piece| {
                let [x, y, z, _] = p.data.origin;
                let relative = parcel.local(vec2(x, z));
                vec3(relative.x, y, relative.y)
            };
            for s in &pieces {
                let [_, height, depth, mat] = s.data.scale;
                if mat != PLASTER || height > 0.22 || !(1.3..1.5).contains(&depth) {
                    continue;
                }
                slabs += 1;
                let at = local(s);
                assert!(
                    pieces.iter().any(|p| {
                        let [w, h, d, m] = p.data.scale;
                        let delta = at - local(p);
                        (3.0..4.).contains(&m)
                            && delta.x.abs() < w * 0.5
                            && (0.0..h).contains(&delta.y)
                            && (delta.z + d * 0.5).abs() < depth * 0.5
                    }),
                    "unsupported balcony at {at:?} on {seed}, stage {stage}"
                );
            }
        }
    }
    assert!(slabs > 1500 && terraces > 30);
}
