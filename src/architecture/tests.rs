use super::*;
use crate::city::ZONES;
use glam::{Vec2, vec2};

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
    for lot in &city.lots {
        let mut modules = Vec::new();
        develop(&land, lot, &mut modules);
        let counts = [10., 1200., 2600., 14000.]
            .map(|d| modules.iter().filter(|v| v.max_distance > d).count());
        assert!(counts.windows(2).all(|a| a[0] >= a[1]) && counts[0] > counts[3] && counts[3] >= 2);
        assert!(
            modules
                .iter()
                .any(|p| p.max_distance > 15000. && p.data.scale[1] >= lot.plan().floor_height)
        );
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
    for lot in city.lots.iter().filter(|l| l.zone == Zone::Farm) {
        let mut parts = Vec::new();
        develop(&land, lot, &mut parts);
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
            develop(&land, lot, &mut parts);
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
    assert!(cranes > 0);
}

#[test]
fn projecting_balconies_meet_their_walls_after_setbacks_and_rotation() {
    let land = Land::generate(1764);
    let mut slabs = 0;
    let mut terraces = 0;
    for stage in [2, 3] {
        for seed in 1..=240 {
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
            develop(&land, &lot, &mut pieces);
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
