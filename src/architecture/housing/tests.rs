use super::*;
use crate::mesh::Meshes;
use glam::{Vec2, vec2};

fn sample(i: u32, zone: Zone, stage: u8, wealth: u8) -> Lot {
    let yaw = (i / 32) as f32 * 0.478;
    let along = Vec2::from_angle(yaw);
    let mut size = [
        vec2(23.35, 23.),
        vec2(26., 28.),
        vec2(31.75, 28.),
        vec2(24.35, 28.),
    ][i as usize % 4];
    // Every other house stands on one of the narrow plots.
    if zone == Zone::Housing && stage == 1 && i % 8 > 3 {
        size.x = [11.9, 13.2, 15.4, 18.6][i as usize % 4];
    }
    let front =
        along * (26. * (i % 32) as f32 - 416.) + along.perp() * (48. * (i / 32) as f32 - 230.);
    let parcel = Parcel {
        front,
        pos: front + along.perp() * (size.y * 0.5 + 6.65),
        size,
        yaw,
    };
    let mut lot = Lot::new(parcel, zone, stage, i + 1764);
    lot.stage = stage;
    lot.wealth = wealth;
    lot.age = 100;
    lot
}

#[test]
fn several_houses_on_one_frontage_share_a_single_info_view_footprint() {
    let land = Land::generate(1764);
    for count in 1..=3 {
        let mut lot = sample(104, Zone::Housing, 1, 1);
        lot.parcel.size.x = 12.5 * count as f32;
        lot.density = 3;
        assert_eq!(lot.homes().count(), count);
        let mut parts = Vec::new();
        develop(&land, &lot, &mut parts);
        let pads: Vec<_> = parts
            .iter()
            .filter(|p| p.mount == Mount::Plot && p.data.scale[3] == LAWN)
            .collect();
        assert_eq!(pads.len(), 1);
        let pad = pads[0].data;
        assert_eq!(vec2(pad.scale[0], pad.scale[2]), lot.parcel.size);
        assert_eq!(vec2(pad.origin[0], pad.origin[2]), lot.parcel.pos);
    }
}

#[test]
fn street_planting_respects_roofs_walks_and_the_kerb() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut trees = [0; 3];
    let mut grown = 0;
    let mut high = 0;
    for (k, zone) in [Zone::Housing, Zone::Commerce, Zone::Office]
        .into_iter()
        .enumerate()
    {
        for n in 0..768 {
            let style = STYLES[(n / 11) as usize % 4];
            let mut lot = sample(n, zone, (n % 3 + 1) as u8, (n / 4 % 3 + 1) as u8);
            if lot.parcel.size.x > 28. && n % 2 == 0 {
                lot.density = 3;
            }
            if n % 5 == 0 {
                lot.age = 0;
            }
            if n % 7 == 0 {
                lot.parcel.pos += lot.parcel.along().perp() * 4.;
            }
            let parcel = lot.parcel;
            let half = parcel.size * 0.5;
            let level = surface(&land, parcel);
            parts.clear();
            styled(&land, &lot, &mut parts, style);
            let before = parts.clone();
            plant(&land, &lot, &mut parts, 0, style);
            if lot.age < lot.build_steps() {
                assert_eq!(parts.len(), before.len());
            }
            for (id, p) in parts.iter().enumerate() {
                if !matches!(p.shape, Shape::Crown | Shape::Pine) {
                    continue;
                }
                let [x, y, z, _] = p.data.origin;
                let [w, h, _, _] = p.data.scale;
                if let Some(old) = before.get(id) {
                    assert_eq!(old.data.origin, p.data.origin);
                    if y > level + 1.8 {
                        assert_eq!(old.data.scale, p.data.scale);
                        high += 1;
                    }
                    if old.data.scale[0] == w {
                        continue;
                    }
                    assert!(old.data.scale[0] < w && old.data.scale[1] <= h);
                    grown += 1;
                } else {
                    trees[k] += 1;
                    assert!(h >= 3.9 && w >= 1.7);
                }
                let at = parcel.local(vec2(x, z));
                let radius = w * 0.5;
                assert!(
                    at.x.abs() + radius <= half.x && at.y + radius <= half.y,
                    "tree at {at}, radius {radius}, bounds {half}, {zone:?} lot {n}"
                );
                assert!(at.y >= -half.y && at.y - radius >= -half.y - 1.14);
                for other in &before {
                    if other.data.origin == p.data.origin {
                        continue;
                    }
                    let [_, height, _, material] = other.data.scale;
                    let base = other.data.origin[1] - level;
                    if base >= h
                        || base + height < 0.001
                        || matches!(material, LAWN | SOD)
                        || matches!(other.shape, Shape::Crown | Shape::Pine)
                    {
                        continue;
                    }
                    let (lo, hi) = rooftops::footprint(parcel, other);
                    let gap = at.distance(at.clamp(lo, hi));
                    // 11.1 is the sloping apron onto the kerb. It settles
                    // into the terrain, and branches can shade it.
                    if base + height >= 2. && material != 11.1 {
                        assert!(
                            gap > radius,
                            "tree {id} at {at:?} r={radius} h={h} gap={gap} to {:?} on {lot:?}",
                            other.data
                        );
                    }
                    if id >= before.len() && base < 2. {
                        assert!(gap > 0.7, "tree in path on {lot:?}");
                    }
                }
            }
        }
    }
    assert!(
        trees.into_iter().all(|n| n > 30) && grown > 90,
        "{trees:?} new, {grown} mature, {high} elevated"
    );
}

#[test]
fn glazed_and_service_crowns_stand_inside_their_oval_drums() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut count = [0; 3];
    for i in 0..240 {
        let lot = sample(i, Zone::Office, 3, 2);
        parts.clear();
        let mut kit = Kit::new(&land, lot.parcel, lot.seed, &mut parts, Style::Contemporary);
        let plan = kit.family.finish(lot.plan(), lot.seed);
        let b = kit.building(plan, &lot);
        kit.rotunda(b, Vec3::Y * plan.floor_height * 2.);
        let deck = parts
            .iter()
            .rev()
            .find(|p| p.data.scale[3] == DRUM)
            .unwrap();
        let [w, h, d, _] = deck.data.scale;
        let mut kind = 0;
        let mut machines = 0;
        for p in &parts {
            match p.data.scale[3] {
                LANTERN => {
                    assert_eq!(kind, 0);
                    kind = 1;
                }
                CHILLER => {
                    assert_ne!(kind, 1);
                    kind = 2;
                    machines += 1;
                }
                _ => continue,
            }
            assert!(p.max_distance == DISTRICT && p.max_distance <= deck.max_distance);
            assert!((p.data.origin[1] - deck.data.origin[1] - h).abs() < 0.001);
            // Transform the drum into a unit circle. Both the outer
            // corner of a cabinet and the entire oval foot of the lantern
            // must clear the rim, including the flats between vertices.
            let axes = vec2(w, d);
            let offset = lot.parcel.local(vec2(p.data.origin[0], p.data.origin[2])) / axes;
            let half = 0.5 * vec2(p.data.scale[0], p.data.scale[2]) / axes;
            let edge = if p.shape == Shape::Lantern {
                offset.length() + half.max_element()
            } else {
                (offset.abs() + half).length()
            };
            assert!(edge < 0.44);
        }
        assert_eq!(machines, if kind == 2 { 2 } else { 0 });
        assert_eq!(deck.data.color[3] >= 1., kind != 0);
        count[kind] += 1;
    }
    assert!(count.iter().all(|&n| n >= 20), "{count:?}");
}

#[test]
fn stepped_shoulders_reach_the_planned_height_and_have_room_for_the_next_tier() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut crowns = [0; 3];
    for style in [Style::Heritage, Style::Contemporary] {
        for i in 0..256 {
            let lot = sample(i, Zone::Office, 3, 3);
            let plan = lot.plan();
            if plan.floors < 21 {
                continue;
            }
            parts.clear();
            let mut kit = Kit::new(&land, lot.parcel, lot.seed, &mut parts, style);
            let b = kit.building(kit.family.finish(plan, lot.seed), &lot);
            let datum = kit.elevation;
            let podium = 2 + i % 3;
            kit.stepped_tower(b, Vec3::Y * podium as f32 * plan.floor_height, podium);
            let mut floor = datum + plan.floor_height * podium as f32;
            let mut room = lot.parcel.size * 0.5;
            let mut centre = Vec2::ZERO;
            for part in parts.iter().filter(|piece| piece.max_distance == FAR) {
                let (lo, hi) = bounds(&lot, part);
                let half = (hi - lo).xz() * 0.5;
                let at = (lo + hi).xz() * 0.5;
                assert!(((at - centre).abs() + half).cmplt(room).all());
                assert!((lo.y - floor).abs() < 0.001);
                let levels = (hi.y - lo.y) / plan.floor_height;
                assert!((levels.round() - levels).abs() < 0.001);
                centre = at;
                room = half;
                floor = hi.y;
            }
            assert!((floor - datum - plan.floor_height * plan.floors as f32).abs() < 0.001);
            let cap = parts
                .iter()
                .find(|piece| matches!(piece.shape, Shape::Spire | Shape::Mansard));
            let index = match cap.map(|piece| piece.shape) {
                Some(Shape::Spire) => 0,
                Some(Shape::Mansard) => 1,
                _ => 2,
            };
            crowns[index] += 1;
        }
    }
    assert!(crowns.iter().all(|&count| count > 18), "{crowns:?}");
}

/// Hold the floor plan, finish seed, orientation and wealth fixed. Ignore
/// colour, order, location, fins and trim when comparing the upper volumes.
#[test]
fn high_rises_have_distinct_district_profiles_at_equal_height() {
    use std::collections::HashSet;

    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for zone in [Zone::Housing, Zone::Commerce] {
        for style in [Style::Heritage, Style::Contemporary, Style::Garden] {
            let minimum = if zone == Zone::Housing { 7 } else { 9 };
            for i in 0..32 {
                let mut profiles = HashSet::new();
                let mut lot = sample(i, zone, 3, 2);
                let podium = lot.plan().floor_height * 1.5;
                for _ in 0..40 {
                    lot.parcel.front.x += 25.;
                    lot.parcel.pos.x += 25.;
                    parts.clear();
                    styled(&land, &lot, &mut parts, style);
                    let ground = bounds(&lot, &parts[0]).1.y;
                    let mut profile = vec![];
                    for piece in parts.iter().filter(|p| p.max_distance >= DISTRICT) {
                        let [w, h, d, _] = piece.data.scale;
                        if piece.data.origin[1] > ground + podium && w.min(h).min(d) > 1. {
                            profile.push((
                                piece.shape as usize,
                                [w, h, d].map(|x| (x * 10.).round() as i32),
                            ));
                        }
                    }
                    profile.sort_unstable();
                    profiles.insert(profile);
                }
                assert!(
                    profiles.len() >= minimum,
                    "{style:?} {zone:?} sample {i} has only {} profiles",
                    profiles.len()
                );
            }
            println!("{style:?} {zone:?} at least {minimum} profiles on each of 32 plans");
        }
    }
}

#[test]
fn prominent_roofs_belong_to_spaced_sites_and_align_with_the_last_floor() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for (style, shape, material) in [
        (Style::Heritage, Shape::Belfry, BELFRY),
        (Style::Contemporary, Shape::ShedRoof, ATRIUM),
    ] {
        let mut found = 0;
        let mut octagonal = 0;
        let mut adjacent = false;
        // Adjacent plots on parallel streets, including the origin.
        for row in -16..16 {
            for col in -16..16 {
                let mut lot = sample(0, Zone::Office, 3, 3);
                lot.parcel.pos = vec2((30 * col) as f32, (41 * row) as f32);
                lot.parcel.front = lot.parcel.pos - vec2(0., 20.);
                lot.parcel.yaw = 0.;
                lot.parcel.size = vec2(26., 28.);
                lot.seed = hash(pair(col, row) ^ 109317);
                parts.clear();
                styled(&land, &lot, &mut parts, style);
                let occupied = lot.plan();
                let ceiling =
                    bounds(&lot, &parts[0]).1.y + occupied.floors as f32 * occupied.floor_height;
                let crown = parts
                    .iter()
                    .find(|p| p.shape == shape && p.data.scale[3] == material);
                if let Some(c) = crown {
                    assert!(occupied.floors >= 21 && c.max_distance >= DISTRICT);
                    assert!((c.data.origin[1] - ceiling).abs() < 0.35);
                    assert!(!adjacent || col == -16);
                    found += 1;
                }
                adjacent = crown.is_some();
                for part in parts
                    .iter()
                    .filter(|p| p.shape == Shape::Bay && p.data.scale[3] == 3.9)
                {
                    assert!((part.data.origin[1] + part.data.scale[1] - ceiling).abs() < 0.001);
                    octagonal += 1;
                }
            }
        }
        assert!((9..88).contains(&found), "{style:?} {found}");
        assert!(octagonal > 21, "{style:?} {octagonal}");
    }
}

#[test]
fn tower_finishes_preserve_the_apron_and_are_confined_to_high_rises() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut reference = Vec::new();
    for zone in [Zone::Housing, Zone::Commerce] {
        for (style, family) in [
            (Style::Heritage, 1.),
            (Style::Contemporary, 2.),
            (Style::Garden, 3.),
        ] {
            for i in 0..64 {
                for stage in [2, 3] {
                    let lot = sample(i, zone, stage, 2);
                    parts.clear();
                    styled(&land, &lot, &mut parts, style);
                    reference.clear();
                    Kit::new(&land, lot.parcel, lot.seed, &mut reference, style)
                        .pad(STONE, PAVEMENT);
                    for (expected, actual) in reference.iter().zip(&parts) {
                        assert_eq!(actual.data.origin, expected.data.origin);
                        assert_eq!(actual.data.scale, expected.data.scale);
                    }
                    assert_eq!(parts[1].data.color[3], reference[1].data.color[3]);
                    assert_eq!(parts[0].data.color[3] < 0., stage == 3);
                    for part in parts
                        .iter()
                        .filter(|p| (BRICK..METAL).contains(&p.data.scale[3]))
                    {
                        let tag = part.data.color[3];
                        assert_eq!(tag.abs().floor(), if stage == 3 { family } else { 0. });
                        assert_eq!(tag < 0., stage == 3 && zone == Zone::Housing);
                    }
                }
            }
        }
    }
}

#[test]
fn corner_towers_light_both_stair_faces_and_keep_a_solid_lift_wall() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for zone in [Zone::Housing, Zone::Commerce] {
        let mut cores = 0;
        let mut spans = std::collections::HashSet::new();
        for i in 0..1024 {
            let lot = sample(i, zone, 3, 1 + (i % 3) as u8);
            parts.clear();
            styled(&land, &lot, &mut parts, Style::Contemporary);
            let Some(core) = parts.iter().find(|p| {
                let [w, h, d, m] = p.data.scale;
                p.max_distance == FAR && m == METAL && w.min(d) > 4. && h > 15.
            }) else {
                continue;
            };
            let (lo, hi) = bounds(&lot, core);
            let plan = lot.plan();
            let roof = bounds(&lot, &parts[0]).1.y + plan.floor_height * plan.floors as f32;
            assert!(hi.y > roof + 1.);
            let outside = if hi.x.abs() > lo.x.abs() { hi.x } else { lo.x };
            let mut rear = false;
            let mut side = false;
            for strip in parts.iter().filter(|p| {
                let [w, _, d, m] = p.data.scale;
                p.max_distance == DISTRICT && m == CURTAIN && w.min(d) < 0.7
            }) {
                let (a, b) = bounds(&lot, strip);
                assert!((a.y - lo.y).abs() < 0.002 && (b.y - roof).abs() < 0.002);
                assert_eq!(
                    strip.data.color[3].is_sign_negative(),
                    zone == Zone::Housing
                );
                let centre = (a + b) * 0.5;
                if (centre.z - hi.z).abs() < 0.002 {
                    assert!(a.x > lo.x && b.x < hi.x);
                    let fraction = (b.x - a.x) / (hi.x - lo.x);
                    assert!((0.2..0.5).contains(&fraction));
                    spans.insert((fraction * 100.).round() as i32);
                    rear = true;
                }
                if (centre.x - outside).abs() < 0.002 {
                    assert!(a.z > lo.z && b.z < hi.z);
                    assert!((0.1..0.5).contains(&((b.z - a.z) / (hi.z - lo.z))));
                    side = true;
                }
            }
            assert!(
                rear && side,
                "{zone:?} sample {i} has an unbroken lift wall"
            );
            cores += 1;
        }
        println!(
            "{zone:?} checked {cores} cores, {} stair widths",
            spans.len()
        );
        assert!(cores > 80 && spans.len() >= 3);
    }
}

#[test]
fn fine_porch_details_stay_local_and_the_frame_survives_the_fade() {
    use crate::mesh::Batches;
    let land = Land::generate(1764);
    let meshes = Meshes::make();
    let mut batches = Batches::default();
    let mut pieces = Vec::new();
    let mut triangles = 0;
    let mut panels = 0;
    // Garden style gives every house a planted canopy and a veranda.
    const N: usize = 1024;
    for i in 0..N {
        let lot = sample(i as u32, Zone::Housing, 1, 2);
        let front = lot.parcel.front;
        pieces.clear();
        styled(&land, &lot, &mut pieces, Style::Garden);
        let measure = |shape: Shape, batch: &Batches| batch.groups[shape as usize].len();
        let eye = world(front, land.height(front) + 2.);
        batches.clear();
        batches.extend(&pieces, 0., eye.into(), false);
        let frame = measure(Shape::Balustrade, &batches);
        let fine = measure(Shape::Spindles, &batches);
        assert!(fine >= frame);
        assert_eq!(measure(Shape::Vine, &batches), 1);
        panels += fine;
        for shape in [Shape::Spindles, Shape::Vine, Shape::Balustrade] {
            triangles += measure(shape, &batches) * (meshes.spans[shape as usize].len() / 3);
        }
        batches.clear();
        batches.extend(&pieces, JOINERY, (eye + Vec3::Y * 300.).into(), false);
        assert_eq!(measure(Shape::Spindles, &batches), 0);
        assert_eq!(measure(Shape::Vine, &batches), 0);
        assert_eq!(measure(Shape::Balustrade, &batches), frame);
    }
    assert!(panels > N);
    assert!(
        triangles < 400 * N,
        "{triangles} porch triangles for {N} lots"
    );
}

#[test]
fn mean_instances_and_triangles_stay_within_the_original_budgets() {
    const N: u32 = 1024;
    let land = Land::generate(1764);
    let meshes = Meshes::make();
    let mut parts = Vec::new();
    let mut excess = Vec::new();
    // Pre-redesign means rounded up, from close detail through the skyline.
    // The mesh spans count a tree's distant proxy, as submitted at block range.
    for (zone, stage, max_parts, max_tris) in [
        (
            Zone::Housing,
            1,
            [54, 37, 20, 6, 3],
            [1210, 801, 204, 64, 33],
        ),
        (
            Zone::Housing,
            2,
            [43, 35, 22, 11, 6],
            [760, 618, 240, 118, 64],
        ),
        (
            Zone::Housing,
            3,
            [73, 60, 34, 21, 8],
            [996, 841, 427, 266, 85],
        ),
        (
            Zone::Commerce,
            1,
            [61, 33, 19, 8, 4],
            [2124, 1105, 202, 78, 38],
        ),
        (
            Zone::Commerce,
            2,
            [36, 29, 19, 9, 5],
            [920, 687, 242, 133, 81],
        ),
        (
            Zone::Commerce,
            3,
            [41, 38, 27, 17, 7],
            [896, 839, 387, 263, 120],
        ),
    ] {
        for style in STYLES {
            for wealth in 1..=3 {
                let mut counts = [0u32; 5];
                let mut tris = [0u32; 5];
                for seed in 0..N {
                    let lot = sample(seed, zone, stage, wealth);
                    parts.clear();
                    styled(&land, &lot, &mut parts, style);
                    for p in &parts {
                        for (i, range) in [CLOSE, STREET, BLOCK, DISTRICT, FAR]
                            .into_iter()
                            .enumerate()
                        {
                            if p.max_distance >= range {
                                let shape = if let Some(wall) = p.near_wall()
                                    && range == CLOSE
                                {
                                    wall
                                } else {
                                    p.shape
                                };
                                counts[i] += 1;
                                tris[i] += meshes.spans[shape as usize].len() as u32 / 3;
                            }
                        }
                    }
                }
                println!(
                    "{style:?} {zone:?} {stage} {wealth} {:?} {:?}",
                    counts.map(|x| x as f32 / N as f32),
                    tris.map(|x| x as f32 / N as f32)
                );
                if (0..5).any(|i| counts[i] > max_parts[i] * N || tris[i] > max_tris[i] * N) {
                    excess.push(format!(
                        "{style:?} {zone:?} stage {stage} wealth {wealth} over {N} lots: {counts:?} instances, {tris:?} triangles"
                    ));
                }
            }
        }
    }
    assert!(excess.is_empty(), "{}", excess.join("\n"));
}

// Conservative parcel-local bounds. Include rotated ridges and both edges
// of the sloping canvas, which the vertex shader offsets about its centre.
fn bounds(lot: &Lot, part: &Piece) -> (Vec3, Vec3) {
    let [x, y, z, yaw] = part.data.origin;
    let [w, h, d, mat] = part.data.scale;
    let pos = lot.parcel.local(vec2(x, z));
    let axis = Vec2::from_angle(yaw - lot.parcel.yaw);
    let span = if matches!(part.shape, Shape::Crown | Shape::Pine) {
        // Tree meshes stay within their planting radius at every yaw.
        Vec2::splat(w)
    } else {
        w * axis.abs() + d * axis.perp().abs()
    };
    let fall = if mat == CANVAS {
        part.data.color[3].abs() * d
    } else {
        0.
    };
    let center = vec3(pos.x, y + h * 0.5, pos.y);
    let half = vec3(span.x, h + fall, span.y) * 0.5;
    (center - half, center + half)
}

#[test]
fn main_street_follows_the_building_line_and_has_a_clear_entrance() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut courts = 0;
    let mut rows = 0;
    let mut cars = 0;
    let mut scoped = 0;
    for zone in [Zone::Commerce, Zone::Office] {
        for i in 0..2400 {
            let style = STYLES[(i / 9) as usize % 4];
            let mut lot = sample(i, zone, (i % 3 + 1) as u8, (i / 3 % 3 + 1) as u8);
            if i % 7 == 0 {
                // Avenue upgrade takes ground from the front.
                lot.parcel.pos += lot.parcel.along().perp() * 2.;
                lot.parcel.size.y -= 4.;
            }
            let p = lot.plan();
            let half = lot.parcel.size * 0.5;
            let approach = streetscape::Approach::new(&lot, p);
            parts.clear();
            styled(&land, &lot, &mut parts, style);
            assert!(
                parts.iter().all(|piece| piece.data.scale[..3]
                    .iter()
                    .all(|&size| size.is_finite() && size > 0.)),
                "Invalid storefront geometry for {zone:?}, seed {i}, {style:?}"
            );
            let first = parts.len();
            plant(&land, &lot, &mut parts, 0, style);
            let level = surface(&land, lot.parcel);
            let front = -half.y + approach.depth;
            let added = &parts[first..];
            let path = &added[0];
            let (start, end) = bounds(&lot, path);
            assert_eq!(path.data.scale[3], PAVEMENT);
            assert!((start.z + half.y).abs() < 0.002 && end.z >= front);
            assert!(start.x <= -1.2 && end.x >= 1.2);
            let bays = added
                .iter()
                .filter(|part| part.data.scale[3] == yard::PARKING)
                .count();
            if approach.parking {
                assert!(approach.depth >= 11.2 && bays == 2);
                courts += 1;
            } else {
                assert_eq!(bays, 0);
                assert!(approach.depth <= 5.75);
            }
            rows += usize::from(added.iter().any(|part| part.data.scale[3] == SHOP));
            for part in added {
                let (a, b) = bounds(&lot, part);
                if part.data.scale[3] == 11.1 {
                    continue;
                }
                assert!(
                    a.x >= -half.x - 0.01 && b.x <= half.x + 0.01 && b.z <= half.y + 0.01,
                    "extension outside lot, {i} {style:?} {:?} {:?} through {:?} on {half:?}",
                    part.data,
                    a,
                    b
                );
                if !matches!(part.shape, Shape::Crown | Shape::Pine) {
                    assert!(a.z >= -half.y - 0.01);
                }
                if !Shape::VEHICLES.contains(&part.shape) {
                    continue;
                }
                cars += 1;
                assert!(approach.parking && a.z > -half.y + 3. && b.z < front - 2.3);
                for other in &parts {
                    if std::ptr::eq(part, other) || other.mount == Mount::Plot {
                        continue;
                    }
                    let (lo, hi) = bounds(&lot, other);
                    if hi.y <= level + 0.08
                        || lo.y >= b.y
                        || matches!(other.shape, Shape::Crown | Shape::Pine)
                    {
                        continue;
                    }
                    let overlap = hi.min(b) - lo.max(a);
                    assert!(
                        overlap.min_element() <= 0.01,
                        "parked car {:?} on {i} meets {:?} by {overlap:?}",
                        part.data,
                        other.data
                    );
                }
            }
            // Keep the middle of the crossing clear all the way to the door.
            for piece in &parts {
                if matches!(piece.mount, Mount::Plot | Mount::Paint) || piece.data.scale[3] == 11.1
                {
                    continue;
                }
                let (lo, hi) = bounds(&lot, piece);
                if hi.y <= level + 0.12 || lo.y >= level + 2.1 || lo.z >= front - 0.58 {
                    continue;
                }
                if matches!(piece.shape, Shape::Crown | Shape::Pine) {
                    assert!((lo.x + hi.x).abs() >= 2.35);
                } else {
                    assert!(
                        hi.x <= -1.05 || lo.x >= 1.05,
                        "blocked entrance {i}, {style:?}, {zone:?}, {:?}",
                        piece.data
                    );
                }
            }
            scoped += 1;
        }
    }
    assert!(
        courts > 25 && rows > 200 && cars > 100 && scoped == 4800,
        "{courts} courts {rows} rows {cars} parked cars"
    );
}

#[test]
fn sloping_roofs_support_their_openings_chimneys_and_corner_bays() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut count = [0; 3];
    for style in [Style::Heritage, Style::Garden] {
        for i in 0..1024 {
            let lot = sample(i, Zone::Housing, 1, 1 + (i % 3) as u8);
            parts.clear();
            styled(&land, &lot, &mut parts, style);
            let wall = parts
                .iter()
                .find(|p| matches!(p.data.scale[3], BRICK | SIDING) && p.max_distance == FAR)
                .unwrap();
            let (lo, hi) = bounds(&lot, wall);
            for (j, part) in parts.iter().enumerate() {
                let (a, b) = bounds(&lot, part);
                match part.data.scale[3] {
                    CHIMNEY => {
                        let pots = &parts[j + 1];
                        let (c, d) = bounds(&lot, pots);
                        assert_eq!(pots.shape, Shape::ChimneyCap);
                        assert!(c.y < b.y && d.y > b.y && c.x < a.x && d.x > b.x);
                        assert!(a.x > lo.x && a.z > lo.z && b.x < hi.x && b.z < hi.z);
                        assert!(a.y <= hi.y && b.y > hi.y);
                        count[0] += 1;
                    }
                    DORMER => {
                        let sill = part.data.color[3];
                        assert!(sill > 0. && sill + 0.38 < part.data.scale[1]);
                        assert!((hi.y - a.y).abs() < 0.001 && a.x > lo.x && b.x < hi.x);
                        let (c, d) = bounds(&lot, &parts[j + 1]);
                        assert!(c.y < b.y && c.z < a.z && c.x < a.x && d.x > b.x);
                        count[1] += 1;
                    }
                    ORIEL => {
                        let cap = &parts[j + 1];
                        let (c, d) = bounds(&lot, cap);
                        assert_eq!(cap.shape, Shape::Turret);
                        assert!(c.y < b.y && c.y > hi.y && c.x < a.x && d.x > b.x);
                        assert!(a.z < lo.z && b.z > lo.z && b.y > hi.y);
                        assert!(c.x > -lot.parcel.size.x * 0.5 && d.x < lot.parcel.size.x * 0.5);
                        let door = parts.iter().find(|p| p.data.scale[3] == DOOR).unwrap();
                        let (u, v) = bounds(&lot, door);
                        assert!(b.x < u.x || a.x > v.x);
                        count[2] += 1;
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(count.iter().all(|&n| n > 100), "{count:?}");
}

#[test]
fn doors_use_the_actual_plan_bays_and_leave_no_window_insert() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut seen = [0; 4];
    for style in STYLES {
        for i in 0..1024 {
            let lot = sample(i, Zone::Housing, 1, 1 + (i % 3) as u8);
            parts.clear();
            styled(&land, &lot, &mut parts, style);
            let wall = parts.iter().find(|p| p.shape == Shape::Shell).unwrap();
            let entry = parts.iter().find(|p| p.data.scale[3] == DOOR).unwrap();
            assert!(entry.data.scale[1] < 0.05);
            let (lo, hi) = bounds(&lot, wall);
            let (a, b) = bounds(&lot, entry);
            let tag = wall.instance(FAR).tag;
            assert_eq!(tag >> 25, 3);
            let index = ((tag >> 17) & 63) as usize;
            let mirrored = tag & (1 << 23) != 0;
            let closed = tag & (1 << 24) != 0;
            seen[usize::from(mirrored) + 2 * usize::from(closed)] += 1;
            let [cols, _, front, back] = plans::elevations()[index * 3];
            let t = wall.data.color[3];
            let pitch = if wall.data.scale[3] == BRICK && t < 0.48 {
                2.59
            } else {
                2.9 + t * 0.78
            };
            let bays = (wall.data.scale[0] / pitch).round().max(2.) as u32;
            for (rear, door) in [(false, front & 255), (true, back & 255)] {
                let column = (2 * door + 1) * bays / (2 * cols);
                let column = if !rear && closed {
                    column.max(bays.div_ceil(2))
                } else {
                    column
                };
                let column = if mirrored { bays - column - 1 } else { column };
                let x = lo.x + (column as f32 + 0.5) * wall.data.scale[0] / bays as f32;
                if !rear {
                    assert!(((a.x + b.x) * 0.5 - x).abs() < 0.001);
                    assert!(a.z < lo.z && b.z > lo.z);
                }
                let face = if rear { hi.z } else { lo.z };
                for part in &parts {
                    if !matches!(part.data.scale[3], GLASS | CURTAIN) {
                        continue;
                    }
                    let (left, right) = bounds(&lot, part);
                    assert!(
                        left.x > x + 0.6
                            || right.x < x - 0.6
                            || left.z > face + 0.32
                            || right.z < face - 0.32
                            || left.y > lo.y + 2.65,
                        "door obstructed in sample {i} {style:?} by {:?}",
                        part.data
                    );
                }
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 100), "{seen:?}");
}

#[test]
fn detached_stairs_open_onto_the_walk_between_the_posts() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for style in STYLES {
        for i in 0..1024 {
            let lot = sample(i, Zone::Housing, 1, 1 + (i % 3) as u8);
            parts.clear();
            styled(&land, &lot, &mut parts, style);
            // A short path across to the drive is not the one to the door.
            let walk = parts
                .iter()
                .filter(|p| {
                    let [w, h, _, m] = p.data.scale;
                    m == PAVEMENT && h == 0.055 && w < 2.
                })
                .max_by(|a, b| bounds(&lot, a).1.z.total_cmp(&bounds(&lot, b).1.z))
                .unwrap();
            let (walk_lo, walk_hi) = bounds(&lot, walk);
            let door = parts.iter().find(|p| p.data.scale[3] == DOOR).unwrap();
            let (door_lo, door_hi) = bounds(&lot, door);
            let mut steps: Vec<_> = parts
                .iter()
                .filter(|p| p.data.scale[3] == PAVEMENT && p.data.scale[2] == 0.35)
                .map(|p| bounds(&lot, p))
                .collect();
            steps.sort_by(|a, b| a.0.z.total_cmp(&b.0.z));
            let (lo, hi) = steps[0];
            assert!(walk_lo.x >= lo.x && walk_hi.x <= hi.x && walk_hi.z >= lo.z);
            let mut previous = walk_hi;
            for (min, max) in steps {
                assert!(min.z <= previous.z && (0.08..0.18).contains(&(max.y - previous.y)));
                assert!((min.x - lo.x).abs() < 0.001 && (max.x - hi.x).abs() < 0.001);
                previous = max;
            }
            assert!((0.08..0.18).contains(&(door_lo.y - previous.y)));
            assert!((lo.x..hi.x).contains(&((door_lo.x + door_hi.x) * 0.5)));

            // Keep the full tread width open through the front of the porch,
            // including the wider tops of masonry piers and the handrails.
            let bottom = vec3(lo.x, door_lo.y + 0.01, lo.z);
            let top = vec3(hi.x, door_lo.y + 2.1, previous.z + 0.55);
            for p in &parts {
                let (min, max) = bounds(&lot, p);
                let overlap = top.min(max) - bottom.max(min);
                assert!(
                    overlap.min_element() < 0.002,
                    "{style:?} sample {i} stair blocked by {:?} at {min:?}..{max:?}",
                    p.data
                );
            }
        }
    }
}

#[test]
fn detached_front_gardens_leave_the_drive_walk_and_landing_free() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for style in STYLES {
        for wealth in 1..=3 {
            let mut planted = 0;
            let mut outlines = [false; 2];
            for i in 0..512 {
                let mut lot = sample(i, Zone::Housing, 1, wealth);
                lot.density = 1;
                parts.clear();
                styled(&land, &lot, &mut parts, style);
                let pieces: Vec<_> = parts.iter().map(|p| (p, bounds(&lot, p))).collect();
                let (_, (_, pad)) = pieces[0];
                let curb = -0.5 * lot.parcel.size.y;
                // A shared walk has two narrow legs. The driveway reaches the
                // kerb, unlike the carport pad which supports its own posts.
                let surfaces: Vec<_> = pieces
                    .iter()
                    .copied()
                    .filter(|(p, (lo, _))| {
                        let [w, h, d, m] = p.data.scale;
                        m == PAVEMENT
                            && h == 0.055
                            && (w.min(d) < 2. || (lo.z - curb).abs() < 0.001)
                    })
                    .collect();
                let &(drive, (left, right)) = surfaces
                    .iter()
                    .find(|(p, (lo, _))| p.data.scale[0] > 2.4 && (lo.z - curb).abs() < 0.001)
                    .unwrap();
                let &(_, (step_min, step_max)) = pieces
                    .iter()
                    .filter(|(p, _)| p.data.scale[3] == PAVEMENT && p.data.scale[2] == 0.35)
                    .min_by(|(_, a), (_, b)| a.0.z.total_cmp(&b.0.z))
                    .unwrap();
                let drive_x = (left.x + right.x) * 0.5;
                let stair_x = (step_min.x + step_max.x) * 0.5;
                let mut border = false;
                for &(p, (lo, hi)) in &pieces {
                    let mat = p.data.scale[3];
                    if hi.y <= pad.y + 0.06
                        || lo.y > pad.y + 2.1
                        || matches!(mat, PAVEMENT | SOD | 11.1)
                    {
                        continue;
                    }
                    for &(surface, (min, max)) in &surfaces {
                        // The overhead door closes onto the driveway. Neither
                        // it nor a parked car is allowed onto either walkway.
                        if std::ptr::eq(drive, surface)
                            && (mat == ROLLER || Shape::VEHICLES.contains(&p.shape))
                        {
                            continue;
                        }
                        let overlap = hi.min(max) - lo.max(min);
                        assert!(
                            overlap.x.min(overlap.z) < 0.002,
                            "{style:?} wealth {wealth} sample {i} obstructs {min:?}..{max:?} with {:?} at {lo:?}..{hi:?}",
                            p.data
                        );
                    }
                    let center = (lo + hi) * 0.5;
                    if (p.shape == Shape::Scrub || mat == HEDGE)
                        && center.z < step_min.z
                        && (center.x - stair_x) * (center.x - drive_x) < 0.
                    {
                        border = true;
                        outlines[usize::from(p.data.scale[0] > p.data.scale[2])] = true;
                        assert!(p.max_distance <= STREET && lo.z >= curb && hi.z < step_min.z);
                    }
                }
                planted += usize::from(border);
            }
            // Half of the houses are narrow, with less room beside the drive.
            assert!(
                planted > 330,
                "{style:?} wealth {wealth}: only {planted} planted frontages"
            );
            assert_eq!(
                outlines,
                [true, true],
                "{style:?} wealth {wealth}: repeated planting orientation"
            );
        }
    }
}

#[test]
fn detached_front_plantings_have_support_and_clear_the_porch() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for style in STYLES {
        for i in 0..1024 {
            let lot = sample(i, Zone::Housing, 1, 1 + (i % 3) as u8);
            parts.clear();
            styled(&land, &lot, &mut parts, style);
            let pieces: Vec<_> = parts.iter().map(|p| (p, bounds(&lot, p))).collect();
            let (_, (door, _)) = pieces
                .iter()
                .find(|(p, _)| p.data.scale[3] == DOOR)
                .unwrap();
            for &(p, (lo, hi)) in &pieces {
                if !matches!(p.shape, Shape::Scrub | Shape::Pine | Shape::Crown) || lo.z > door.z {
                    continue;
                }
                let root = vec3((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
                let mut supported = false;
                for &(q, (min, max)) in &pieces {
                    if matches!(q.shape, Shape::Scrub | Shape::Crown | Shape::Pine) {
                        continue;
                    }
                    // Shrubs sink a little into mulch and planter tops.
                    if q.shape == Shape::Box
                        && q.max_distance >= p.max_distance
                        && (max.y - root.y).abs() < 0.025
                        && min.cmple(root).all()
                        && (max + Vec3::Y * 0.001).cmpge(root).all()
                    {
                        supported = true;
                    } else {
                        let overlap = hi.min(max) - lo.max(min);
                        assert!(
                            overlap.min_element() < 0.002,
                            "{style:?} sample {i} {:?} at {lo:?}..{hi:?} clips {:?} at {min:?}..{max:?}",
                            p.shape,
                            q.data
                        );
                    }
                }
                assert!(
                    supported,
                    "{style:?} sample {i}: unsupported root at {root:?}"
                );
            }
        }
    }
}

#[test]
fn details_have_a_path_to_the_pad_after_each_fade() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for zone in [Zone::Housing, Zone::Commerce] {
        for stage in 1..=3 {
            for style in STYLES {
                for i in 0..256 {
                    let lot = sample(i, zone, stage, 1 + (i % 3) as u8);
                    parts.clear();
                    styled(&land, &lot, &mut parts, style);
                    dress(&land, &lot, &mut parts, 0, style);
                    parts.retain(|p| {
                        !matches!(p.data.scale[3], SOD | 11.1 | 14.)
                            && !matches!(p.shape, Shape::Crown | Shape::Pine)
                    });
                    let boxes: Vec<_> = parts.iter().map(|p| bounds(&lot, p)).collect();
                    let mut seen = vec![false; parts.len()];
                    seen[0] = true;
                    let mut stack = vec![0];
                    while let Some(a) = stack.pop() {
                        let (lo, hi) = boxes[a];
                        for (b, &(min, max)) in boxes.iter().enumerate() {
                            // Every support must last at least as long as its detail.
                            if seen[b] || parts[b].max_distance > parts[a].max_distance {
                                continue;
                            }
                            if (lo - max).max(min - hi).max_element() < 0.004 {
                                seen[b] = true;
                                stack.push(b);
                            }
                        }
                    }
                    if let Some(j) = seen.iter().position(|v| !v) {
                        panic!(
                            "{style:?} {zone:?} stage {stage} sample {i} disconnected {:?} at {:?} range {}",
                            parts[j].data, boxes[j], parts[j].max_distance
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn roof_trees_root_in_persistent_planters_and_clear_the_next_storey() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for zone in [Zone::Housing, Zone::Commerce] {
        for style in [Style::Garden, Style::Contemporary] {
            let mut plantings = 0;
            for stage in 1..=3 {
                for i in 0..1024 {
                    let lot = sample(i, zone, stage, 1 + (i % 3) as u8);
                    parts.clear();
                    styled(&land, &lot, &mut parts, style);
                    let pad = parts[0].data;
                    for tree in parts.iter().filter(|p| {
                        matches!(p.shape, Shape::Crown | Shape::Pine)
                            && p.data.origin[1] > pad.origin[1] + pad.scale[1] + 1.
                    }) {
                        let (lo, hi) = bounds(&lot, tree);
                        let root = vec3((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
                        let mut bed = false;
                        for p in &parts {
                            if std::ptr::eq(tree, p) {
                                continue;
                            }
                            let (min, max) = bounds(&lot, p);
                            if p.data.scale[3] == HEDGE
                                && min.cmple(root).all()
                                && max.cmpge(root).all()
                            {
                                assert!(p.max_distance >= tree.max_distance);
                                bed = true;
                            } else {
                                let overlap = hi.min(max) - lo.max(min);
                                assert!(
                                    overlap.min_element() < 0.004,
                                    "{zone:?} {stage} / {i}: crown {lo:?}..{hi:?} clips {:?}: {min:?}..{max:?}",
                                    p.shape
                                );
                            }
                        }
                        assert!(bed, "root {root:?} outside planting bed on {lot:?}");
                        plantings += 1;
                    }
                }
            }
            let minimum = if style == Style::Garden { 1024 } else { 100 };
            assert!(plantings > minimum, "{zone:?} {style:?}: {plantings} trees");
        }
    }
}

#[test]
fn shop_sign_faces_clear_the_canopy_and_floor_courses() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut labels = std::collections::HashSet::new();
    for stage in 1..=3 {
        for style in STYLES {
            for i in 0..256 {
                let lot = sample(i, Zone::Commerce, stage, 1 + (i % 3) as u8);
                parts.clear();
                styled(&land, &lot, &mut parts, style);
                let sign = parts.iter().find(|p| p.data.scale[3] == 17.).unwrap();
                let (lo, hi) = bounds(&lot, sign);
                labels.insert(sign.data.color[3] as u32);
                for p in parts
                    .iter()
                    .filter(|p| p.shape == Shape::Box && p.data.scale[3] != 17.)
                {
                    let (min, max) = bounds(&lot, p);
                    let overlap = hi.min(max) - lo.max(min);
                    if overlap.x > 0.01 && overlap.y > 0.03 && max.z > lo.z {
                        assert!(
                            min.z > lo.z + 0.01,
                            "{style:?} sample {i} stage {stage} sign covered by {:?}",
                            p.data
                        );
                    }
                }
            }
        }
    }
    assert_eq!(labels.len(), 18);
}

#[test]
fn residential_wealth_changes_street_geometry_even_without_materials() {
    let land = Land::generate(1764);
    for stage in 1..=3 {
        for style in STYLES {
            for i in 0..72 {
                let shape = [1, 2, 3].map(|wealth| {
                    let lot = sample(i, Zone::Housing, stage, wealth);
                    let mut parts = Vec::new();
                    styled(&land, &lot, &mut parts, style);
                    parts
                        .into_iter()
                        .filter(|p| p.max_distance >= STREET)
                        .map(|p| {
                            (
                                p.shape,
                                p.data.origin,
                                [p.data.scale[0], p.data.scale[1], p.data.scale[2]],
                            )
                        })
                        .collect::<Vec<_>>()
                });
                assert!(
                    shape[0] != shape[1] && shape[0] != shape[2] && shape[1] != shape[2],
                    "{style:?} stage {stage} sample {i}"
                );
            }
        }
    }
}

#[test]
fn ground_storey_owns_both_doors_on_every_planned_block() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    for zone in [Zone::Office, Zone::Housing, Zone::Commerce] {
        for seed in 0..1024 {
            let lot = sample(seed, zone, 2 + (seed % 2) as u8, 1 + (seed % 3) as u8);
            parts.clear();
            let style = STYLES[seed as usize % 4];
            styled(&land, &lot, &mut parts, style);
            plant(&land, &lot, &mut parts, 0, style);
            let mut walls = parts
                .iter()
                .filter(|p| p.near_wall() == Some(Shape::Portals));
            let wall = walls.next().expect("missing ground facade");
            assert!(walls.next().is_none());
            let [width, height, _, material] = wall.data.scale;
            let expected = match zone {
                Zone::Housing => BRICK,
                Zone::Commerce if lot.stage < 3 => {
                    let sign = parts.iter().find(|p| p.data.scale[3] == 17.).unwrap();
                    window_display(sign.data.color[3] as usize)
                }
                _ => SHOP,
            };
            assert_eq!(material, expected);
            assert!(width > 3.76 && height >= 3.1);
            let public = wall.instance(FAR).tag;
            assert_eq!(public >> 24, 2);
            let exit = plans::service_x(&parts, width).unwrap();
            assert!(exit.abs() + 0.92 < width * 0.5);
            let (lo, hi) = bounds(&lot, wall);
            for piece in &parts {
                if !matches!(piece.data.scale[3], GLASS | DOOR) {
                    continue;
                }
                let (left, right) = bounds(&lot, piece);
                if left.y > lo.y + 2.8 || right.y < lo.y {
                    continue;
                }
                for (x, z, r) in [(0., lo.z, 1.73), (exit, hi.z, 0.775)] {
                    assert!(
                        left.x > x + r
                            || right.x < x - r
                            || left.z > z + 0.11
                            || right.z < z - 0.11,
                        "covered opening on {zone:?} {seed}: {:?}",
                        piece.data
                    );
                }
            }
        }
    }
}

#[test]
fn street_and_garden_foliage_leaves_the_approach_open() {
    let land = Land::generate(1764);
    let mut parts = Vec::new();
    let mut visible = [0; 2];
    let mut trees = 0;
    for seed in 0..2048 {
        let mut lot = sample(seed, Zone::Housing, 1, 1 + (seed % 3) as u8);
        if seed % 5 == 0 {
            lot.density = 3;
        }
        let style = STYLES[seed as usize % 4];
        parts.clear();
        styled(&land, &lot, &mut parts, style);
        plant(&land, &lot, &mut parts, 0, style);
        crate::architecture::plant_verge(&land, &lot, &mut parts, 0, &[]);
        for wall in parts.iter().filter(|p| p.shape == Shape::Shell) {
            let (lo, hi) = bounds(&lot, wall);
            let center = (lo + hi) * 0.5;
            for tree in parts
                .iter()
                .filter(|p| matches!(p.shape, Shape::Crown | Shape::Pine))
            {
                let (left, right) = bounds(&lot, tree);
                let trunk = (left + right) * 0.5;
                let rear = trunk.z > hi.z;
                if !rear && trunk.z >= lo.z {
                    continue;
                }
                let x = center.x + plans::entrance_x(wall, rear);
                let clearance = (trunk.x - x).abs() - tree.data.scale[0] * 0.5;
                assert!(
                    clearance >= 0.61,
                    "{seed} {style:?} rear {rear} door at {x}, tree at {trunk}, gap {clearance}"
                );
                visible[usize::from(rear)] += 1;
            }
        }
        trees += parts
            .iter()
            .filter(|p| matches!(p.shape, Shape::Crown | Shape::Pine))
            .count();
    }
    assert!(
        trees >= 3000 && visible[0] > 1000 && visible[1] > 400,
        "{trees} {visible:?}"
    );
}
