use super::*;
use crate::city::{City, SERVICES};
use crate::mesh::{Batches, Meshes};
use crate::road::RoadKind;
use glam::{Vec2, vec2};

fn bounds(parcel: Parcel, piece: &Piece) -> (Vec3, Vec3) {
    let [x, y, z, yaw] = piece.data.origin;
    let [w, h, d, _] = piece.data.scale;
    let axis = Vec2::from_angle(yaw - parcel.yaw);
    let size = if matches!(piece.shape, Shape::Crown | Shape::Pine) {
        Vec2::splat(w)
    } else {
        axis.abs() * w + axis.perp().abs() * d
    };
    let at = parcel.local(vec2(x, z));
    (vec3(at.x, y + h * 0.5, at.y), vec3(size.x, h, size.y) * 0.5)
}

// Follow contact through signs, posts, roof equipment and stacked parts.
// A prop must have a path to the ground at its *own* last visible range.
fn check_support(parts: &[Piece], site: &Site) {
    let bounds: Vec<_> = parts.iter().map(|p| bounds(site.parcel, p)).collect();
    for range in [FAR, DISTRICT, BLOCK, STREET, CLOSE] {
        let mut supported = vec![false; parts.len()];
        let mut changed = true;
        while changed {
            changed = false;
            for (i, &(at, half)) in bounds.iter().enumerate() {
                if supported[i] || parts[i].max_distance < range {
                    continue;
                }
                if i == 0
                    || at.y - half.y <= parts[0].data.origin[1] + parts[0].data.scale[1] + 0.002
                    || bounds.iter().enumerate().any(|(j, &(other, size))| {
                        supported[j] && ((at - other).abs() - half - size).max_element() < 0.004
                    })
                {
                    supported[i] = true;
                    changed = true;
                }
            }
        }
        for (i, piece) in parts.iter().enumerate() {
            assert!(
                piece.max_distance < range || supported[i],
                "{:?} unsupported at {range}: {:?}",
                site.kind,
                piece.data
            );
        }
    }
}

#[test]
fn service_details_fit_their_frontage_and_fade_with_distance() {
    let land = Land::generate(1764);
    for kind in SERVICES {
        let (far, district) = match kind {
            Service::Bus | Service::Metro => (0, 2),
            Service::Park => (1, 3),
            Service::Waste => (2, 3),
            Service::Water => (5, 9),
            Service::Wind => (3, 7),
            Service::Reactor => (6, 10),
            Service::Incinerator => (6, 8),
            Service::Pump => (5, 6),
            Service::HighSchool => (2, 6),
            Service::Garden => (7, 7),
            Service::Tower
            | Service::College
            | Service::Stadium
            | Service::TownHall
            | Service::Hospital => (4, 8),
            Service::Power => (7, 8),
            _ => (3, 5),
        };
        for angle in [0., 0.59, 1.57, 2.79] {
            let mut city = City::empty(1764);
            let center = vec2(-244., -122.);
            let u = Vec2::from_angle(angle);
            city.road(
                &land,
                &[[center - u * 64., center + u * 64.]],
                RoadKind::Street,
            )
            .unwrap();
            city.cash = kind.price();
            if kind.by_the_shore() {
                // This parcel exercises geometry at all four rotations. The
                // pump's shoreline restriction is tested on the real river.
                city.sites.push(Site {
                    kind,
                    parcel: Parcel {
                        front: center,
                        pos: center + u.perp() * (6.3 + kind.footprint().y * 0.5),
                        size: kind.footprint(),
                        yaw: angle,
                    },
                });
            } else {
                city.place(&land, center + u.perp() * 3., kind).unwrap();
            }
            let site = &city.sites[0];
            let parcel = site.parcel;
            let mut parts = Vec::new();
            facility(&land, site, &mut parts);
            check_support(&parts, site);
            let detail_count = |range| parts.iter().filter(|p| p.max_distance >= range).count();
            assert!(
                detail_count(FAR) <= far,
                "{kind:?} far {}",
                detail_count(FAR)
            );
            assert!(
                detail_count(DISTRICT) <= district,
                "{kind:?} district {}",
                detail_count(DISTRICT)
            );
            for p in &parts {
                let [w, h, d, m] = p.data.scale;
                assert!(w > 0. && h > 0. && d > 0.);
                if matches!(m, 11.1 | SOD) || matches!(p.shape, Shape::Crown | Shape::Pine) {
                    continue;
                }
                let (center, extent) = bounds(parcel, p);
                let (at, half) = (center.xz(), extent.xz());
                assert!(
                    at.x.abs() + half.x <= parcel.size.x * 0.5 + 0.01,
                    "{kind:?} at {at:?} {:?}",
                    p.data
                );
                if kind.transit() {
                    let setback = at.y + parcel.pos.distance(parcel.front) - 5.;
                    assert!(setback - half.y > -0.05 && setback + half.y < 1.62);
                } else {
                    assert!(
                        at.y.abs() + half.y <= parcel.size.y * 0.5 + 0.01,
                        "{kind:?} at {at:?} {:?}",
                        p.data
                    );
                }
            }
        }
    }
}

// Build on both sides of real streets and avenues, including oblique frontages.
fn sites(land: &Land, kind: Service) -> Vec<Site> {
    let mut sites = Vec::new();
    for i in 0..32 {
        let center = vec2(-465. + (i % 8) as f32 * 66., -211. + (i / 8) as f32 * 113.);
        let u = Vec2::from_angle(i as f32 * 0.379);
        let road = if i % 2 == 0 {
            RoadKind::Street
        } else {
            RoadKind::Avenue
        };
        let mut city = City::empty(land.seed);
        city.cash = 1_000_000;
        city.road(land, &[[center - u * 86., center + u * 86.]], road)
            .unwrap();
        for x in [-36., -12., 12., 36.] {
            for z in [-3., 3.] {
                city.place(land, center + u * x + u.perp() * z, kind)
                    .unwrap();
            }
        }
        sites.extend(city.sites);
    }
    sites
}

#[test]
fn parks_and_precincts_fit_the_original_mesh_and_lod_limits() {
    let land = Land::generate(1764);
    let mesh = Meshes::make();
    let mut parts = Vec::new();
    let mut batch = Batches::default();
    // Per-site maxima from the fountain park and the flat-roof station.
    // Check the static pieces and the actual nearby branching tree meshes.
    for (kind, limits, near) in [
        (
            Service::Park,
            [(42, 788), (34, 692), (20, 420), (3, 140), (1, 12)],
            16_900,
        ),
        (
            Service::Police,
            [(43, 1670), (32, 1538), (16, 182), (5, 60), (3, 36)],
            3684,
        ),
    ] {
        for site in sites(&land, kind) {
            parts.clear();
            facility(&land, &site, &mut parts);
            check_support(&parts, &site);
            let parcel = site.parcel;
            let label = if kind == Service::Police { 19. } else { 29. };
            assert!(parts.iter().any(|p| {
                p.data.scale[3] == 17. && p.data.color[3] == label && p.max_distance >= STREET
            }));
            for p in &parts {
                if matches!(p.data.scale[3], SOD | 11.1) {
                    continue;
                }
                let (at, half) = bounds(parcel, p);
                assert!(
                    (at.xz().abs() + half.xz() - parcel.size * 0.5).max_element() < 0.002,
                    "{site:?} escaped parcel: {:?}",
                    p.data
                );
            }
            for (range, (count, tris)) in [CLOSE, STREET, BLOCK, DISTRICT, FAR]
                .into_iter()
                .zip(limits)
            {
                let visible = parts.iter().filter(|piece| piece.max_distance >= range);
                let n = visible.clone().count();
                let cost = visible
                    .map(|p| mesh.spans[p.shape as usize].len() / 3)
                    .sum::<usize>();
                assert!(
                    n <= count && cost <= tris,
                    "{site:?} at {range}: {n} pieces, {cost} triangles"
                );
            }
            batch.clear();
            batch.extend(
                &parts,
                0.,
                world(parcel.pos, surface(&land, parcel) + 2.).into(),
                false,
            );
            let cost = batch
                .groups
                .iter()
                .zip(&mesh.spans)
                .map(|(g, span)| g.len() * span.len() / 3)
                .sum::<usize>();
            assert!(cost <= near, "{site:?} close: {cost}");
        }
    }
}

// Test standing room along the entire route from the front property line.
// A tree can shade the pavement, but its flared trunk must stay outside.
fn clear_approach(parts: &[Piece], parcel: Parcel, x: f32, width: f32, end: f32) {
    let level = parts[0].data.origin[1] + parts[0].data.scale[1];
    for p in parts {
        let (at, mut half) = bounds(parcel, p);
        if matches!(p.shape, Shape::Crown | Shape::Pine) {
            half *= vec3(0.24, 1., 0.24);
        }
        assert!(
            matches!(p.data.scale[3], SOD | 11.1)
                || at.y + half.y < level + 0.12
                || at.y - half.y > level + 2.31
                || at.z - half.z >= end - 0.002
                || (at.x - x).abs() >= half.x + width * 0.5 - 0.002,
            "obstructed approach {x} to {end} on {parcel:?}: {:?}",
            p.data
        );
    }
}

// Match just the landmark left after paths, signs and trees have faded.
// Return the form and the end of its accessible walking route.
fn landmark(parcel: Parcel, parts: &[Piece]) -> (usize, f32) {
    let visible = |shape| {
        parts
            .iter()
            .find(|p| p.max_distance == DISTRICT && p.shape == shape)
    };
    if let Some(rim) = visible(Shape::Tube) {
        let [w, _, d, _] = rim.data.scale;
        if w == d {
            let terrace = parts
                .iter()
                .find(|p| p.shape == Shape::Tube && p.data.scale[3] == PAVEMENT)
                .unwrap();
            assert!((terrace.data.scale[0] * 0.98 - w) * 0.5 >= 1.6);
            (0, -w * 0.5) // fountain
        } else {
            (1, parcel.size.y * 0.5) // bridge to rear exit
        }
    } else if visible(Shape::Tunnel).is_some() {
        let door = visible(Shape::Box).unwrap();
        assert_eq!(door.data.scale[3], GLAZED_LOBBY);
        assert_eq!(door.near_wall(), Some(Shape::Lobby));
        let (center, extent) = bounds(parcel, door);
        (2, center.z - extent.z) // conservatory
    } else {
        let court = visible(Shape::Box).unwrap();
        assert!(court.data.scale[2] > 18.);
        (3, court.data.scale[2] * 0.5) // past far baseline
    }
}

#[test]
fn park_addresses_give_four_landmarks_with_continuous_walks() {
    let land = Land::generate(1764);
    let mut seen = [[false; 4]; 3];
    let mut parts = Vec::new();
    let mut previous = [None; 2];
    for (i, site) in sites(&land, Service::Park).into_iter().enumerate() {
        let parcel = site.parcel;
        parts.clear();
        facility(&land, &site, &mut parts);
        let apron = parts.iter().find(|p| p.data.scale[3] == 11.1).unwrap();
        let (at, half) = bounds(parcel, apron);
        let top = at.y + half.y;
        let rise = half.z * apron.data.color[3];
        let level = surface(&land, parcel) + WALK_HEIGHT;
        assert!(half.x >= 1. && (top + rise - level).abs() < 0.02);
        assert!((top - rise - crate::road::grade(&land, parcel.front)).abs() < 0.035);
        let (form, end) = landmark(parcel, &parts);
        // Each road has four pairs, one park on either side at each stop.
        let side = i % 2;
        if i % 8 >= 2 {
            assert_ne!(
                previous[side],
                Some(form),
                "identical next-door parks on {site:?}"
            );
        }
        if side == 1 {
            assert_ne!(
                previous[0],
                Some(form),
                "identical facing parks on {site:?}"
            );
        }
        previous[side] = Some(form);
        seen[Style::Auto.family(land.seed, parcel.front) as usize][form] = true;
        clear_approach(&parts, parcel, at.x, 2., end);
        let mut spans = Vec::new();
        for p in &parts {
            let (c, h) = bounds(parcel, p);
            let edge = (c.x - at.x).abs() + 1.;
            if !matches!(p.data.scale[3], PAVEMENT | TIMBER)
                || p.max_distance < BLOCK
                || (c.y + h.y - level).abs() > 0.01
                || edge > h.x
            {
                continue;
            }
            // Stay inside the inscribed circle of the 16-sided terrace.
            let dz = if p.shape == Shape::Tube {
                ((h.x * 0.98).powi(2) - edge * edge).sqrt()
            } else {
                h.z
            };
            spans.push((c.z - dz, c.z + dz));
        }
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut reached = -parcel.size.y * 0.5;
        for (start, stop) in spans {
            if start <= reached + 0.002 {
                reached = reached.max(stop);
            }
        }
        assert!(
            reached >= end - 0.002,
            "gap at {reached} before {end} on {site:?}"
        );
    }
    assert!(seen.iter().flatten().all(|&v| v), "{seen:?}");
}

#[test]
fn both_patrol_bays_and_the_public_counter_open_onto_the_apron() {
    let land = Land::generate(1764);
    let mut seen = [[false; 2]; 3];
    for site in sites(&land, Service::Police) {
        let mut parts = Vec::new();
        facility(&land, &site, &mut parts);
        let parcel = site.parcel;
        let apron = parts.iter().find(|p| p.data.scale[3] == 11.1).unwrap();
        assert!(apron.data.scale[0] >= parcel.size.x);
        let door = parts.iter().find(|p| p.data.scale[3] == LOBBY).unwrap();
        let (lobby, half) = bounds(parcel, door);
        assert_eq!(door.near_wall(), Some(Shape::Lobby));
        assert!(half.x > 1.73 && half.y >= 1.53);
        assert!(!parts.iter().any(|p| p.data.scale[3] == GLASS));
        clear_approach(&parts, parcel, lobby.x, 2.6, lobby.z - half.z);
        let bays: Vec<_> = parts
            .iter()
            .filter(|p| p.shape == Shape::Sedan)
            .map(|p| bounds(parcel, p))
            .collect();
        assert_eq!(bays.len(), 2);
        let (a, b) = (bays[0].0.x, bays[1].0.x);
        assert!(a * b > 0. && (a - b).abs() >= 2.7);
        let family = Style::Auto.family(land.seed, parcel.front);
        seen[family as usize][usize::from(a > 0.)] = true;
        for (at, half) in bays {
            clear_approach(&parts, parcel, at.x, 2.7, at.z - half.z);
        }
    }
    assert!(seen.iter().flatten().all(|&v| v), "{seen:?}");
}

#[test]
fn front_and_playground_doors_are_openings_in_the_correct_wall() {
    let land = Land::generate(1764);
    for kind in [Service::Police, Service::Health, Service::School] {
        for site in sites(&land, kind) {
            let mut parts = Vec::new();
            facility(&land, &site, &mut parts);
            let mut entries = 0;
            for p in &parts {
                if p.near_wall() != Some(Shape::Lobby) {
                    continue;
                }
                let [w, h, _, material] = p.data.scale;
                let out = Vec2::from_angle(p.data.origin[3]);
                let dot = out.dot(site.parcel.along());
                assert!(w > 3.76 && h > 3.1);
                if material == SCHOOL_EXIT {
                    assert!(dot < -0.999);
                } else {
                    assert!(dot > 0.999);
                }
                entries += 1;
            }
            assert_eq!(entries, 1 + usize::from(kind == Service::School));
            assert!(
                !parts
                    .iter()
                    .any(|p| p.data.scale[3] == GLASS && p.data.scale[1] > 2.9)
            );
        }
    }
}

#[test]
fn institutional_entrances_are_outside_the_wings_and_facing_the_street() {
    use Service::*;
    let land = Land::generate(1764);
    for kind in [
        Hospital, HighSchool, College, PoliceHq, Library, Museum, TownHall, Stadium, Garden, Tower,
    ] {
        for yaw in [0., 0.89, 1.58, 3.07] {
            let pos = vec2(-244., -122.);
            let size = kind.footprint();
            let parcel = Parcel {
                pos,
                size,
                yaw,
                front: pos - Vec2::from_angle(yaw).perp() * (size.y * 0.5 + 6.3),
            };
            let site = Site { kind, parcel };
            let mut parts = Vec::new();
            facility(&land, &site, &mut parts);
            let mut count = 0;
            for entry in parts.iter().filter(|p| p.near_wall() == Some(Shape::Lobby)) {
                let (at, half) = bounds(parcel, entry);
                let front = at.z - half.z;
                assert!(half.x > 1.89 && half.y >= 1.56);
                assert!(Vec2::from_angle(entry.data.origin[3]).dot(parcel.along()) > 0.999);
                clear_approach(&parts, parcel, at.x, 3.46, front);
                for other in &parts {
                    if std::ptr::eq(entry, other) {
                        continue;
                    }
                    let (q, s) = bounds(parcel, other);
                    if (q.x - at.x).abs() > s.x + 1.73
                        || q.y - s.y >= at.y - half.y + 2.94
                        || q.y + s.y < at.y - half.y + 0.145
                    {
                        continue;
                    }
                    assert!(
                        q.z - s.z >= front + 0.239 || q.z + s.z <= front,
                        "{kind:?} at {yaw} has geometry across the door: {:?}",
                        other.data
                    );
                }
                count += 1;
            }
            assert_eq!(count, if kind == Garden { 3 } else { 1 }, "{kind:?}");
        }
    }
}

#[test]
fn clocks_nameplates_and_grounds_fit_the_same_institutions_after_settling() {
    use Service::*;
    let land = Land::generate(1764);
    let pos = vec2(-244., -122.);
    for (kind, name) in [
        (TownHall, "TOWN HALL"),
        (Museum, "MUSEUM"),
        (Garden, "GARDENS"),
        (Stadium, "STADIUM"),
        (Tower, "TOWER"),
        (Hospital, "HOSPITAL"),
        (College, "COLLEGE"),
        (Library, "LIBRARY"),
        (HighSchool, "SCHOOL"),
        (PoliceHq, "POLICE"),
        (FireHq, "FIRE"),
        (School, "SCHOOL"),
    ] {
        let size = kind.footprint();
        let yaw = 0.594;
        let parcel = Parcel {
            pos,
            size,
            yaw,
            front: pos - Vec2::from_angle(yaw).perp() * (6.3 + size.y * 0.5),
        };
        let site = Site { kind, parcel };
        let mut pieces = Vec::new();
        facility(&land, &site, &mut pieces);
        settle(&land, parcel, &mut pieces, 0);
        let count = |material| {
            pieces
                .iter()
                .filter(|p| p.data.scale[3] == material)
                .count()
        };
        let letters = crate::material::wordmark(name) as f32;
        assert!(
            pieces.iter().any(|p| p.data.scale[3] == 17.
                && p.data.color[3] == letters
                && p.max_distance >= STREET),
            "{kind:?}"
        );
        assert_eq!(
            count(CLOCK),
            usize::from(matches!(kind, TownHall | College))
        );
        assert_eq!(count(MATCH_CLOCK), 2 * usize::from(kind == Stadium));
        for (material, expected) in [(PITCH, kind == Stadium), (PRACTICE, kind == School)] {
            assert_eq!(count(material), usize::from(expected));
            if expected {
                let surface = pieces.iter().find(|p| p.data.scale[3] == material).unwrap();
                assert!(surface.draped() && !matches!(surface.mount, Mount::Plot | Mount::Paint));
            }
        }
    }
}

#[test]
fn visitor_parking_fits_a_drivable_side_strip_or_stays_out() {
    let land = Land::generate(1764);
    let parcel = Parcel {
        pos: vec2(-244., -122.),
        size: Service::Museum.footprint(),
        yaw: 0.,
        front: vec2(-244., -147.3),
    };
    let site = Site {
        kind: Service::Museum,
        parcel,
    };
    for (yard, side) in [
        ([13., 3., 4.], 0.),
        ([18., 12., 3.], -1.),
        ([14., 11., 13.], 1.),
    ] {
        let mut parts = Vec::new();
        civic_yard(&land, &site, yard, &mut parts);
        let strips: Vec<_> = parts
            .iter()
            .filter(|p| p.data.scale[3] == yard::PARKING)
            .collect();
        assert_eq!(strips.len(), usize::from(side != 0.));
        if let Some(strip) = strips.first() {
            let (at, half) = bounds(parcel, strip);
            assert!(at.x * side >= parcel.size.x * 0.5 + half.x - 0.002);
            assert!((at.z - half.z + parcel.size.y * 0.5).abs() < 0.002);
            assert!(
                parts.iter().any(|p| p.data.scale[3] == 11.1
                    && bounds(parcel, p).0.x * side > parcel.size.x * 0.5)
            );
        }
    }
}
