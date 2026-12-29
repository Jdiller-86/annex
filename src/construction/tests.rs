use super::*;

#[test]
fn mixed_width_tee_keeps_the_back_walk_and_transverse_street_width() {
    let mut roads = crate::road::Roads::default();
    let axis = Vec2::from_angle(0.57);
    roads.build(&[[-axis * 90., axis * 90.]], RoadKind::Street);
    roads.build(&[[Vec2::ZERO, axis.perp() * 80.]], RoadKind::Avenue);
    let ends = roads.adjacency();
    let node = ends.iter().position(|v| v.len() == 3).unwrap();
    let deck = roads::crossing(&roads, &ends[node], Vec2::ZERO, axis.perp()).unwrap();
    assert_eq!(deck.size, vec2(10., 18.));
    assert_eq!(deck.arms, [9., 0., 5., 5.]);
    let id = ends[node]
        .iter()
        .find(|&&(_, id)| roads.edges[id].kind == RoadKind::Avenue)
        .unwrap()
        .1;
    let approaches = roads::approaches(&roads, &ends, id, roads.clearances(&ends)[id]);
    let entry = &approaches[usize::from(roads.edges[id].b == node)];
    assert!(entry.crossing && entry.paint > 9.);
    assert!(entry.corners.iter().all(|&w| (w - 5.).abs() < 0.001));
}

#[test]
fn lane_drops_only_mark_the_wide_approach_and_remove_the_extra_turning_circle() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let mut scene = Scene::grow(&land);
    for (x, kind) in [(-25., RoadKind::Avenue), (25., RoadKind::Street)] {
        let p = vec2(x, 0.);
        city.roads.build(&[[p, p - Vec2::Y * 99.]], kind);
        city.roads
            .build(&[[p + Vec2::Y * 99., p]], RoadKind::Highway);
    }
    scene.rebuild(&city, &land);
    let mut merges = 0;
    for part in scene.chunks.iter().flat_map(|c| &c.parts) {
        let data = part.data;
        assert_ne!(data.scale[3], 7.22);
        if data.scale[3] != 7. {
            continue;
        }
        let [x, _, z, _] = data.origin;
        let target = data.color[2] as u32 >> 21;
        if (0.0..13.).contains(&z) {
            assert_eq!(target, if x < 0. { 2 } else { 1 });
            assert_eq!(data.scale[2], RoadKind::Highway.width());
            merges += 1;
        } else {
            assert_eq!(target, 0);
        }
    }
    assert_eq!(merges, 2);
}

#[test]
fn highway_end_cap_meets_the_last_section_at_its_rendered_height() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let a = vec2(0., -115.);
    let b = Vec2::ZERO;
    city.roads.build(&[[a, b]], RoadKind::Highway);
    let mut scene = Scene::grow(&land);
    scene.rebuild(&city, &land);
    let pieces = || scene.chunks.iter().flat_map(|c| &c.parts).map(|p| p.data);
    let cap = pieces()
        .find(|p| p.scale[3] == 7.2 && p.origin[2] == b.y)
        .unwrap();
    let road = pieces()
        .find(|p| p.scale[3] == 7. && p.origin[2].abs() < 10.)
        .unwrap();
    let height = road.origin[1] + road.scale[1] + road.color[3] * (b.y - road.origin[2]);
    let lap = cap.origin[1] + cap.scale[1] - height;
    assert!((0.001..0.01).contains(&lap), "terminal offset {lap} m");
}

#[test]
fn fitting_the_deck_preserves_the_far_joint_and_painted_stop_position() {
    let mut road = Instance::new(
        vec3(9., 5., 0.),
        vec3(18., 1., 10.),
        0.,
        7.,
        vec3(9.1, -2000., 0.),
        0.012,
    );
    road.tag = crate::overlay::ROADS + 17;
    let start = |r: Instance| r.origin[0] - r.scale[0] * 0.5;
    let end = |r: Instance| r.origin[0] + r.scale[0] * 0.5;
    let height = |r: Instance, x| r.origin[1] + r.scale[1] + r.color[3] * (x - r.origin[0]);
    let fitted = roads::fit_deck(road, Vec2::X, [Some((9., 6.04)), None], [-0.0175, 42.]);
    assert!(start(fitted) > 8.96 && start(fitted) < 9.);
    assert!((height(fitted, start(fitted)) - 6.04).abs() < 0.0001);
    assert!((end(fitted) - end(road)).abs() < 0.0001);
    assert!((height(fitted, end(fitted)) - height(road, end(road))).abs() < 0.0001);
    assert!((start(fitted) + fitted.color[0] - road.color[0]).abs() < 0.0001);
    assert_eq!(fitted.tag, road.tag);
    for joins in [[Some((9., 8.)), None], [Some((9., 6.)), Some((9., 6.))]] {
        let uncut = roads::fit_deck(road, Vec2::X, joins, [-0.0175; 2]);
        assert_eq!(bytemuck::bytes_of(&uncut), bytemuck::bytes_of(&road));
    }
}

#[test]
fn skew_sidewalk_cuts_follow_their_own_corners_and_lamp_phase() {
    let mut roads = crate::road::Roads::default();
    let axis = Vec2::from_angle(1.1);
    roads.build(&[[-Vec2::X * 96., Vec2::X * 96.]], RoadKind::Avenue);
    roads.build(&[[-axis * 96., axis * 96.]], RoadKind::Street);
    let ends = roads.adjacency();
    let clearances = roads.clearances(&ends);
    for (id, &edge) in roads.edges.iter().enumerate() {
        if edge.kind != RoadKind::Avenue {
            continue;
        }
        let a = roads::approaches(&roads, &ends, id, clearances[id]);
        let terminal = usize::from(a[1].crossing);
        let corners = a[terminal].corners;
        let [lo, hi] = [corners[terminal], corners[1 - terminal]];
        assert!(hi > lo + 8., "expected an independent cut on each side");
        let cuts = if terminal == 0 { [0., 77.] } else { [77., 0.] };
        let bits = roads::markings(&a, 17, cuts[0], cuts[1], 19.) as u32;
        assert_eq!(bits & 7, 5);
        assert_eq!(bits >> 19, 1 << terminal);
        for (i, reach) in corners.into_iter().enumerate() {
            let cut = (bits >> (3 + i * 8)) & 255;
            assert_eq!((cut >> 7) as usize, terminal);
            assert!(((cut & 127) as f32 * 0.25 - reach).abs() <= 0.125);
        }
    }
}

#[test]
fn a_tight_frontage_trims_only_the_turning_apron_and_undo_restores_it() {
    use crate::city::Zone;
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
    // Older saves can have a lot closer to a street end than new zoning.
    let parcel = Parcel {
        pos: vec2(0., 20.65),
        front: Vec2::ZERO,
        size: vec2(25., 28.),
        yaw: 0.,
    };
    zoned
        .lots
        .push(crate::city::Lot::new(parcel, Zone::Housing, 1, land.seed));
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
fn highway_medians_clear_junctions_and_stays_land_on_the_parapets() {
    let land = Land::generate(1764);
    let mut city = City::empty(land.seed);
    let center = vec2(0., 4740.);
    for dir in [Vec2::X, Vec2::Y] {
        city.roads.build(
            &[[center - dir * 260., center + dir * 260.]],
            RoadKind::Highway,
        );
    }
    let mut scene = Scene::grow(&land);
    scene.rebuild(&city, &land);
    let mut barriers = 0;
    let mut cables = 0;
    for part in scene.chunks.iter().flat_map(|c| &c.parts) {
        let [x, y, z, yaw] = part.data.origin;
        let [length, _, width, material] = part.data.scale;
        if material != 7.1 {
            continue;
        }
        let axis = Vec2::from_angle(yaw);
        let offset = vec2(x, z) - center;
        if width == 0.46 {
            barriers += 1;
            assert!(part.max_distance < 500.);
            assert!(part.data.tag >= crate::overlay::ROADS);
            assert!(offset.dot(axis).abs() - length * 0.5 >= 14.5);
            assert!(offset.dot(axis.perp()).abs() < 0.005);
        } else if width == 0.18 {
            cables += 1;
            let edge = RoadKind::Highway.width() * 0.5 - 0.15;
            assert!((offset.dot(axis.perp()).abs() - edge).abs() < 0.005);
            let foot = y - (length - 0.02) * 0.5 * part.data.color[3].abs();
            assert!((foot - 4.25).abs() < 0.01);
        }
    }
    assert!(barriers > 0 && cables > 0);
}

#[test]
fn public_trees_keep_driveways_stops_and_lamps_clear_on_angled_streets() {
    let land = Land::generate(1764);
    let mut n = 0;
    let mut angled = 0;
    let mut parts = Vec::new();
    for start in [crate::play::Start::Town, crate::play::Start::Alder] {
        let city = start.build(&land).unwrap();
        let mut scene = Scene::grow(&land);
        scene.rebuild(&city, &land);
        for lot in city.lots.iter().filter(|lot| lot.stage > 0) {
            let p = lot.parcel;
            let half = p.size * 0.5;
            let reserved = &scene.chunks[chunk_index(p.pos)].clearances;
            parts.clear();
            crate::architecture::develop(&land, lot, &mut parts);
            crate::architecture::plant(&land, lot, &mut parts, 0, crate::architecture::Style::Auto);
            let last = parts.len();
            crate::architecture::plant_verge(&land, lot, &mut parts, 0, reserved);
            for t in parts[last..].iter().filter(|t| t.shape == Shape::Crown) {
                let pos = vec2(t.data.origin[0], t.data.origin[2]);
                let at = p.local(pos);
                let r = t.data.scale[0] * 0.5;
                let edge = p.pos.distance(p.front) - half.y;
                let curb = if edge > 9.5 { 9. } else { 5. };
                let path = at.y + p.pos.distance(p.front) - curb;
                assert!(path > 0.59 && at.y < -half.y - 0.59 && at.x.abs() + r < half.x);
                assert!(
                    reserved
                        .iter()
                        .all(|s| s.at.distance(pos) > r + s.radius - 0.002)
                );
                assert!(
                    city.sites
                        .iter()
                        .filter(|s| s.kind.transit())
                        .all(|s| !s.parcel.contains(pos, 0.7))
                );
                for piece in &parts[..last] {
                    if piece.mount == Mount::Plot || piece.data.scale[3] != 11.1 {
                        continue;
                    }
                    let other = p.local(vec2(piece.data.origin[0], piece.data.origin[2]));
                    assert!((other.x - at.x).abs() > piece.data.scale[0] * 0.5 + 0.89);
                }
                n += 1;
                angled += usize::from((p.yaw * 2.).sin().abs() > 0.1);
            }
        }
    }
    assert!(
        n > 100 && angled > 20,
        "{n} street trees, {angled} on angled frontages"
    );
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
            assert_eq!(a.clearances, b.clearances);
            assert_eq!(a.kerbs, b.kerbs);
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
fn district_styles_survive_interrupted_refresh_undo_and_renumbering() {
    use crate::{
        district::{Bounds, Style},
        game::{Game, Options},
        tools::Tool,
    };
    let mut g = Game::new(&Options::parse());
    g.city = crate::play::starter(&g.land).unwrap();
    g.rebuild();
    g.district_change(|d| {
        d.create(Bounds::drag(Vec2::splat(-1056.), Vec2::splat(800.)))
            .unwrap();
    });
    assert!(
        g.scene.style_queue.is_empty(),
        "default styles must not dirty a chunk"
    );
    let start = g.city.clone();
    let mut reference = Scene::grow(&g.land);
    let compare = |g: &Game, reference: &mut Scene| {
        reference.rebuild(&g.city, &g.land);
        for (a, b) in g.scene.chunks.iter().zip(&reference.chunks) {
            assert_eq!(a.lot_runs, b.lot_runs);
            assert_eq!(a.buildings.len(), b.buildings.len());
            for (l, r) in a.buildings.iter().zip(&b.buildings) {
                assert_eq!(l.shape, r.shape);
                assert_eq!(l.max_distance, r.max_distance);
                assert_eq!(bytemuck::bytes_of(&l.data), bytemuck::bytes_of(&r.data));
            }
        }
    };
    let switch = |game: &mut Game, style| {
        game.district_change(|d| d.areas[0].as_mut().unwrap().style = style);
    };
    switch(&mut g, Style::Heritage);
    let n = g.scene.style_queue.len();
    assert!(n > 2);
    g.scene.refresh_styles(&g.city, &g.land, false);
    assert!((1..n).contains(&g.scene.style_queue.len()));
    switch(&mut g, Style::Contemporary);
    g.scene.refresh_styles(&g.city, &g.land, false);
    g.undo();
    assert_eq!(
        g.city.districts.style_at(g.city.lots[0].parcel.pos),
        Style::Heritage
    );
    g.scene.refresh_styles(&g.city, &g.land, true);
    assert!(g.scene.style_queue.is_empty());
    assert_eq!(g.city.lots, start.lots);
    compare(&g, &mut reference);
    switch(&mut g, Style::Garden);
    g.scene.refresh_styles(&g.city, &g.land, false);
    let site = g.city.lots[0].parcel.pos;
    g.tools.choose(Tool::Remove);
    g.apply_tool(site, site);
    assert_eq!(g.city.lots.len() + 1, start.lots.len());
    for _ in 0..n {
        g.scene.refresh_styles(&g.city, &g.land, false);
    }
    assert!(g.scene.style_queue.is_empty());
    compare(&g, &mut reference);
    g.undo();
    assert_eq!(g.city.lots, start.lots);
    g.undo();
    g.undo();
    assert_eq!(g.city, start);
    g.scene.refresh_styles(&g.city, &g.land, true);
    compare(&g, &mut reference);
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
        scene.publish_growth(&city);
        sim.redeveloped.fill(false);
        // The reference also needs the lamps, traffic signals and stops
        // from the street survey. Recreate the entire scene on every step.
        reference.rebuild(&city, &land);
        for (a, b) in scene.chunks.iter().zip(&reference.chunks) {
            assert_eq!(a.lot_runs, b.lot_runs, "step {step}");
            assert_eq!(a.clearances, b.clearances, "step {step}");
            assert!(a.paving == b.paving, "step {step}");
            assert!(a.reflection == b.reflection, "reflection at step {step}");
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

#[test]
fn a_plot_sale_cannot_drop_other_construction_or_publish_old_ids() {
    use crate::{
        city::{Brush, Zone},
        game::{Game, Options},
    };
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    let first = game.city.lots.len();
    let (a, b) = (vec2(-1536., 64.), vec2(-1152., 64.));
    game.city.roads.build(&[[a, b]], RoadKind::Street);
    let brush = Brush {
        a: a - 48.,
        b: b + 48.,
    };
    game.city.zone(&game.land, brush, Zone::Housing, 1).unwrap();
    for l in &mut game.city.lots[first..] {
        l.stage = 1;
        l.age = 100;
        l.occupied = 3;
    }
    game.city.zone(&game.land, brush, Zone::Housing, 3).unwrap();
    game.rebuild();
    let count = game.city.lots.len();
    for (lot, changed) in game.city.lots[..first]
        .iter_mut()
        .zip(&mut game.simulation.redeveloped)
    {
        lot.stage = 2.min(lot.density);
        lot.age = 0;
        *changed = true;
    }
    // Isolate the presentation test from market and service availability.
    let sim = &mut game.simulation;
    sim.stats.occupied[0] = 2000;
    sim.stats.market.bids.fill([0.7; 3]);
    for c in &mut sim.conditions[first..] {
        c.access = true;
        c.supply = [1.; 3];
        c.value = 0.85;
        c.traffic = 0.;
    }
    game.join_plots();
    assert!(game.city.lots.len() < count);
    assert!(!game.scene.growing);
    let mut reference = Scene::grow(&game.land);
    let same = |game: &Game, reference: &mut Scene| {
        reference.rebuild(&game.city, &game.land);
        for (c, d) in game.scene.chunks.iter().zip(&reference.chunks) {
            assert_eq!(c.lot_runs, d.lot_runs);
            assert_eq!(c.buildings.len(), d.buildings.len());
            assert!(c.paving == d.paving);
            assert!(c.reflection == d.reflection);
            for (x, y) in c.buildings.iter().zip(&d.buildings) {
                assert_eq!(x.shape, y.shape);
                assert_eq!(bytemuck::bytes_of(&x.data), bytemuck::bytes_of(&y.data));
            }
        }
    };
    same(&game, &mut reference);
    let old = game.scene.revision;
    for l in &mut game.city.lots {
        l.age += 1;
    }
    game.scene
        .redevelop(&game.city, &game.land, &vec![true; game.city.lots.len()]);
    assert!(game.scene.growing);
    assert_eq!(game.scene.revision, old);
    game.scene.refresh_styles(&game.city, &game.land, true);
    assert_eq!(game.scene.revision, old + 1);
    same(&game, &mut reference);
}
