use super::*;
use crate::city::{City, SERVICES};
use crate::road::RoadKind;
use glam::{Vec2, vec2};

// Follow contact through signs, posts, roof equipment and stacked parts.
// A prop must have a path to the ground at its *own* last visible range.
fn check_support(parts: &[Piece], site: &Site) {
    let p = site.parcel;
    let bounds: Vec<_> = parts
        .iter()
        .map(|piece| {
            let [x, y, z, yaw] = piece.data.origin;
            let [w, h, d, _] = piece.data.scale;
            let axis = Vec2::from_angle(yaw - p.yaw);
            let size = axis.abs() * w + axis.perp().abs() * d;
            let at = p.local(vec2(x, z));
            (vec3(at.x, y + h * 0.5, at.y), vec3(size.x, h, size.y) * 0.5)
        })
        .collect();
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
            city.place(&land, center + u.perp() * 3., kind).unwrap();
            let site = &city.sites[0];
            let parcel = site.parcel;
            let mut parts = Vec::new();
            facility(&land, site, &mut parts);
            check_support(&parts, site);
            assert!(
                parts.iter().filter(|p| p.max_distance == FAR).count() <= far,
                "{kind:?}"
            );
            assert!(
                parts.iter().filter(|p| p.max_distance >= DISTRICT).count() <= district,
                "{kind:?}"
            );
            for p in &parts {
                let [x, _, z, yaw] = p.data.origin;
                let [w, h, d, m] = p.data.scale;
                assert!(w > 0. && h > 0. && d > 0.);
                if matches!(m, 11.1 | SOD) || matches!(p.shape, Shape::Crown | Shape::Pine) {
                    continue;
                }
                let at = parcel.local(vec2(x, z));
                let axis = Vec2::from_angle(yaw - parcel.yaw);
                let half = (axis.abs() * w + axis.perp().abs() * d) * 0.5;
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
