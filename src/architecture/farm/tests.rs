use super::*;

#[test]
fn gallery_farms_keep_their_geometry_budget() {
    let mut city = crate::city::City::empty(1764);
    crate::scenarios::gallery(&mut city);
    let land = Land::generate(city.seed);
    let mesh = crate::mesh::Meshes::make();
    let mut pieces = Vec::new();
    for style in STYLES {
        pieces.clear();
        for lot in city.lots.iter().filter(|l| l.zone == Zone::Farm) {
            styled(&land, lot, &mut pieces, style);
        }
        // Cost of the original twenty gallery farms, rounded up. Count the
        // emitted tree instances here, before the renderer substitutes branches.
        // Separate the expensive crop mesh from the normal street detail bands.
        assert!(
            pieces.len() <= 2132,
            "{style:?} {} farm parts",
            pieces.len()
        );
        let bands = [0., 119., CLOSE, STREET, BLOCK, DISTRICT];
        for (distance, limit) in bands
            .into_iter()
            .zip([920_000, 32_000, 25_000, 12_000, 3700, 2500])
        {
            let triangles = pieces
                .iter()
                .filter(|p| p.max_distance > distance)
                .map(|p| mesh.spans[p.shape as usize].len() / 3)
                .sum::<usize>();
            println!(
                "{style:?} farms {} parts at {distance} m, {triangles} triangles",
                pieces.len()
            );
            assert!(
                triangles <= limit,
                "{style:?} {distance} m: {triangles} triangles"
            );
        }
    }
}

#[test]
fn rotated_farms_keep_their_plantings_and_equipment_clear() {
    use glam::{Vec2, vec2};
    let land = Land::generate(1764);
    let mut pieces = Vec::new();
    let mut tested = [[false; 3]; 5];
    // Narrowest frontage after widening to an avenue, gallery and widest plot.
    for size in [vec2(63.35, 62.45), vec2(74., 67.), vec2(85.75, 67.)] {
        for (seed, style) in (0..96).flat_map(|seed| STYLES.map(|s| (seed, s))) {
            let yaw = seed as f32 * 0.173;
            let pos = vec2(-445., -422.);
            let parcel = Parcel {
                yaw,
                size,
                pos,
                front: pos - Vec2::from_angle(yaw).perp() * (size.y * 0.5 + 10.65),
            };
            let local = |p: &Piece| parcel.local(vec2(p.data.origin[0], p.data.origin[2]));
            let half = |p: &Piece| {
                let [w, _, d, _] = p.data.scale;
                if matches!(p.shape, Shape::Crown | Shape::Pine) {
                    return Vec2::splat(w * 0.5);
                }
                let u = Vec2::from_angle(p.data.origin[3] - yaw);
                0.5 * (w * u.abs() + d * u.perp().abs())
            };
            let clear = |a: &Piece, b: &Piece| {
                ((local(a) - local(b)).abs() - half(a) - half(b)).max_element() > -0.002
            };
            for stage in 1..=3 {
                let mut lot = Lot::new(parcel, Zone::Farm, 3, seed);
                lot.stage = stage;
                pieces.clear();
                styled(&land, &lot, &mut pieces, style);
                tested[lot.variant()][stage as usize - 1] = true;
                let base = pieces[0].data.origin[1] + pieces[0].data.scale[1];
                let plots: Vec<_> = pieces
                    .iter()
                    .filter(|p| {
                        matches!(p.data.scale[3], FIELD | 9.1) && p.max_distance == DISTRICT
                    })
                    .collect();
                assert_eq!(plots.len(), 2);
                let [a, b] = [plots[0], plots[1]];
                assert!((local(a).x - local(b).x).abs() - half(a).x - half(b).x > 4.);
                let apron = pieces.iter().find(|p| p.data.scale[3] == 11.1).unwrap();
                let gate = local(apron).x;
                assert!(
                    pieces.iter().any(|p| {
                        let at = local(p);
                        p.data.scale[3] == PAVEMENT
                            && (at.x - gate).abs() + half(apron).x <= half(p).x + 0.002
                            && (at.y - half(p).y + size.y * 0.5).abs() < 0.002
                    }),
                    "no paving at the gate on {lot:?}"
                );
                for p in &pieces {
                    let [_, h, _, material] = p.data.scale;
                    assert!(p.data.scale[..3].iter().all(|s| s.is_finite() && *s > 0.));
                    let bound = local(p).abs() + half(p) - size * 0.5;
                    assert!(
                        bound.x < 0.002 && (matches!(material, 11.1 | SOD) || bound.y < 0.002),
                        "escaped parcel at {bound:?}: {:?} {lot:?}",
                        p.data
                    );
                    if material == PAVEMENT {
                        assert!(clear(p, a) && clear(p, b), "yard planted over on {lot:?}");
                    }
                    if material == HEDGE && local(p).y < 0. {
                        assert!((local(p).x - gate).abs() > half(p).x + half(apron).x);
                    }
                    if matches!(p.shape, Shape::Gable | Shape::Hip | Shape::Gambrel) {
                        let bottom = p.data.origin[1];
                        assert!(
                            pieces.iter().any(|q| {
                                q.shape == Shape::Box
                                    && q.max_distance >= p.max_distance
                                    && q.data.origin[1] < bottom
                                    && q.data.origin[1] + q.data.scale[1] >= bottom - 0.002
                                    && !clear(p, q)
                            }),
                            "roof outlives its supports on {lot:?}"
                        );
                    }
                    if p.shape == Shape::Tunnel
                        || p.shape == Shape::CropRow
                        || material == ROLLER
                        || material == VINES
                        || material == HAY
                        || Shape::VEHICLES.contains(&p.shape)
                    {
                        assert!(
                            pieces.iter().any(|support| {
                                let slab = support.data;
                                support.max_distance >= p.max_distance
                                    && (slab.origin[1] + slab.scale[1] - p.data.origin[1]).abs()
                                        < 0.002
                                    && ((local(support) - local(p)).abs() + half(p) - half(support))
                                        .max_element()
                                        < 0.002
                            }),
                            "unsupported {:?} at {:?} on {lot:?}",
                            p.shape,
                            p.data
                        );
                    }
                    if material == TANK || Shape::VEHICLES.contains(&p.shape) {
                        for other in &pieces {
                            if std::ptr::eq(other, p)
                                || other.data.origin[1] > base + YARD + h
                                || other.data.origin[1] + other.data.scale[1] < base + YARD + 0.02
                                || other.data.scale[3] == METAL
                            {
                                continue;
                            }
                            assert!(
                                clear(p, other),
                                "collision {:?} {:?} on {lot:?}",
                                p.data,
                                other.data
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(tested.iter().flatten().all(|present| *present));
}
