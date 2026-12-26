use super::*;

#[test]
fn a_tight_frontage_trims_only_the_turning_apron_and_undo_restores_it() {
    use crate::city::{Brush, Zone};
    let land = Land::generate(1764);
    let mut original = City::empty(land.seed);
    let street = [vec2(-16., 0.), vec2(16., 0.)];
    original.road(&land, &[street], RoadKind::Street).unwrap();
    let mut scene = Scene::grow(&land);
    scene.rebuild(&original, &land);
    let turns = |s: &Scene| {
        s.chunks
            .iter()
            .flat_map(|c| &c.parts)
            .filter(|part| part.data.scale[3] == 7.25)
            .map(|part| part.data.scale[0] * 0.5)
            .collect::<Vec<_>>()
    };
    assert_eq!(turns(&scene), [TURN_RADIUS; 2]);
    let mut zoned = original.clone();
    let p = vec2(0., 20.);
    zoned
        .zone(&land, Brush { a: p, b: p }, Zone::Housing, 1)
        .unwrap();
    scene.edit(&zoned, &land, &original);
    let radii = turns(&scene);
    assert_eq!(
        radii,
        street.map(|end| zoned.lots[0].parcel.turn_clearance(end))
    );
    assert!(radii.iter().all(|r| (5.0..TURN_RADIUS).contains(r)));
    assert!(zoned.demolish(vec2(-24., 0.)).is_err());
    scene.rebuild(&zoned, &land);
    assert_eq!(turns(&scene), radii);
    scene.edit(&original, &land, &zoned);
    assert_eq!(turns(&scene), [TURN_RADIUS; 2]);
}

#[test]
fn bridge_parapets_leave_the_intersection_open() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let center = vec2(0., 4740.);
    for dir in [Vec2::X, Vec2::Y] {
        city.roads.build(
            &[[center - dir * 260., center + dir * 260.]],
            RoadKind::Avenue,
        );
    }
    let mut scene = Scene::grow(&land);
    scene.rebuild(&city, &land);
    let mut rails = 0;
    for part in scene.chunks.iter().flat_map(|c| &c.parts) {
        let [x, _, z, yaw] = part.data.origin;
        let [length, _, width, material] = part.data.scale;
        if material == 7.1 && width == 0.32 {
            rails += 1;
            let offset = (vec2(x, z) - center).dot(Vec2::from_angle(yaw));
            assert!(
                offset.abs() - length * 0.5 >= 9.,
                "rail crosses the junction at {x}, {z}"
            );
        }
    }
    assert!(rails > 60);
}

#[test]
fn local_split_removal_and_undo_preserve_distant_road_tags_and_geometry() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    for origin in [vec2(-512., -512.), vec2(1800., 512.), vec2(0., 4608.)] {
        city.roads.build(
            &[[origin - Vec2::X * 320., origin + Vec2::X * 320.]],
            RoadKind::Avenue,
        );
    }
    let mut scene = Scene::grow(&land);
    let mut reference = Scene::grow(&land);
    scene.rebuild(&city, &land);
    let mut check = |old: &City, new: &City| {
        scene.edit(new, &land, old);
        reference.rebuild(new, &land);
        for (a, b) in scene.chunks.iter().zip(&reference.chunks) {
            assert_eq!(a.construction, b.construction);
            assert!(a.same_garden(b));
            assert!(
                a.trees
                    .iter()
                    .zip(&b.trees)
                    .all(|(a, b)| a.cleared == b.cleared)
            );
            assert_eq!(a.parts.len(), b.parts.len());
            for (a, b) in a.parts.iter().zip(&b.parts) {
                assert_eq!(a.shape, b.shape);
                assert_eq!(a.max_distance, b.max_distance);
                assert_eq!(bytemuck::bytes_of(&a.data), bytemuck::bytes_of(&b.data));
            }
        }
    };
    let mut split = city.clone();
    split.roads.build(
        &[[vec2(-512., -640.), vec2(-512., -320.)]],
        RoadKind::Street,
    );
    check(&city, &split);
    let mut cleared = split.clone();
    cleared.demolish(vec2(-640., -512.)).unwrap();
    check(&split, &cleared);
    check(&cleared, &split);
    check(&split, &city);
}

#[test]
fn redeveloping_only_changed_lots_matches_a_full_rebuild_after_renumbering() {
    use crate::{play, simulation::Simulation};

    let land = Land::generate(1764);
    let mut city = play::starter(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    let mut scene = Scene::grow(&land);
    scene.rebuild(&city, &land);
    let mut reference = Scene::grow(&land);
    let mut changes = 0;
    for step in 0..25 {
        if step == 5 {
            let previous = city.clone();
            city.demolish(city.lots[2].parcel.pos).unwrap();
            scene.edit(&city, &land, &previous);
            sim.edit(&city, &previous, &land);
        }
        // Include several economic steps per draw, to exercise a building
        // which completes a floor and then transitions to its final mesh.
        for _ in 0..=9 + 10 * (step % 3) {
            sim.step(&mut city);
        }
        changes += sim.redeveloped.iter().filter(|&&changed| changed).count();
        scene.redevelop(&city, &land, &sim.redeveloped);
        sim.redeveloped.fill(false);
        reference.update_lots(&city, &land, &[true; COUNT * COUNT]);
        for (a, b) in scene.chunks.iter().zip(&reference.chunks) {
            assert_eq!(a.lot_runs, b.lot_runs, "step {step}");
            assert_eq!(a.buildings.len(), b.buildings.len());
            for (l, r) in a.buildings.iter().zip(&b.buildings) {
                assert_eq!(l.shape, r.shape);
                assert_eq!(l.max_distance, r.max_distance);
                assert_eq!(bytemuck::bytes_of(&l.data), bytemuck::bytes_of(&r.data));
            }
        }
    }
    assert!(changes > city.lots.len());
}
