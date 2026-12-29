use super::*;
use glam::{Vec2, vec2};

fn industrial_sites(style: Style, mut check: impl FnMut(&Lot, &[Piece])) {
    let mut parts = Vec::new();
    for size in [vec2(23.35, 23.), vec2(26., 28.), vec2(31.75, 28.)] {
        for i in 0..60 {
            let yaw = i as f32 * 0.253;
            let front = vec2(-280. + 25. * i as f32, -440.);
            let parcel = Parcel {
                front,
                pos: front + Vec2::from_angle(yaw).perp() * (size.y * 0.5 + 6.65),
                size,
                yaw,
            };
            for stage in 1..=3 {
                let mut lot = Lot::new(parcel, Zone::Industry, stage, 1764);
                lot.stage = stage;
                for wealth in 1..=3 {
                    lot.wealth = wealth;
                    parts.clear();
                    let family = style.family(1764, parcel.front);
                    Kit {
                        parcel,
                        elevation: 0.,
                        curb: 0.,
                        seed: lot.seed,
                        family,
                        parts: &mut parts,
                    }
                    .factory(family.finish(lot.plan(), lot.seed), &lot);
                    check(&lot, &parts);
                }
            }
        }
    }
}

#[test]
fn machine_hall_lights_face_north_and_rest_on_the_correct_pitch() {
    let mut counts = [0; 2];
    for style in [Style::Contemporary, Style::Heritage] {
        industrial_sites(style, |lot, parts| {
            let front = lot.parcel.yaw.cos();
            for (idx, part) in parts.iter().enumerate().filter(|(_, p)| {
                p.shape == Shape::ShedRoof && p.data.scale[3] == SEAM && p.max_distance == FAR
            }) {
                let [x, y, z, yaw] = part.data.origin;
                let [w, rise, d, _] = part.data.scale;
                let panel = &parts[idx + 1];
                let [gx, gy, gz, _] = panel.data.origin;
                let [width, height, _, mat] = panel.data.scale;
                assert_eq!(mat, ROOF_LIGHT);
                assert!(panel.max_distance >= DISTRICT && part.max_distance >= panel.max_distance);
                assert!(yaw.cos() >= -1e-5 && width < w && gy > y && gy + height < y + rise);
                let expected = vec2(x, z) - Vec2::from_angle(yaw).perp() * (0.5 * d);
                assert!(expected.distance(vec2(gx, gz)) < 0.001);
                counts[usize::from(front < 0.)] += 1;
            }
        });
    }
    assert!(counts.iter().all(|&count| count > 100), "{counts:?}");
}

#[test]
fn staff_and_loading_lanes_reach_the_street() {
    for style in STYLES {
        access(style);
    }
}

fn access(style: Style) {
    let mut loaded = 0;
    let mut vans = 0;
    industrial_sites(style, |lot, parts| {
        let local = |p: &Piece| lot.parcel.local(vec2(p.data.origin[0], p.data.origin[2]));
        let mut doors = 0;
        let mut freight = 0;
        for gate in parts {
            let [w, h, d, mat] = gate.data.scale;
            let mut center = local(gate);
            // Measure up to the dock bumpers or through the covered truck scale.
            let (end, half, height) = if let Some(offset) = gate.staff_offset() {
                doors += 1;
                let tag = gate.instance(gate.max_distance).tag;
                assert_eq!(tag >> 25, 2);
                assert_eq!(tag & (crate::overlay::ROADS - 1), gate.data.tag);
                let from_wall = (((tag >> 17) & 255) as f32 / 256. - 0.5) * w;
                assert_eq!(from_wall, offset);
                assert_eq!(gate.near_wall(), Some(Shape::Lobby));
                assert!(offset.abs() + 0.93 < w / 2. && h > 2.67 && d > 0.25);
                center.x += offset;
                // The opening extends 24 cm into the wall. The sill and
                // both jambs must stay clear of plinths and cargo too.
                (center.y - d * 0.5 + 0.239, 0.775, 2.52)
            } else if mat == ROLLER {
                freight += 1;
                if gate.data.origin[1] > 2. {
                    loaded += 1;
                }
                (center.y - 0.65, 1.58, 3.85)
            } else if lot.variant() == 2 && mat == METAL && w > 3. && h < 0.1 {
                freight += 1;
                (center.y + d * 0.5, 1.58, 4.3)
            } else {
                continue;
            };
            for part in parts {
                let [w, h, d, _] = part.data.scale;
                let bottom = part.data.origin[1];
                if std::ptr::eq(gate, part) || bottom >= height || bottom + h < 0.11 {
                    continue;
                }
                let pos = local(part);
                if pos.y - 0.5 * d >= end || (pos.x - center.x).abs() >= half + 0.5 * w {
                    continue;
                }
                // A van backed into a ground-level depot gate is the only
                // intentional use of the lane. Side cargo stays out of it.
                assert!(
                    lot.variant() == 1
                        && part.shape == Shape::Delivery
                        && mat == ROLLER
                        && gate.data.origin[1] < 0.1
                        && (pos.x - center.x).abs() < 0.01,
                    "site {}: obstructed approach to {center:?} by {:?} at {pos:?}, {lot:?}",
                    lot.variant(),
                    part.data
                );
                vans += 1;
            }
        }
        assert!(doors == 1 && freight > 0, "missing access on {lot:?}");
    });
    assert!(loaded > 0 && vans > 0);
}

#[test]
fn industrial_silhouettes_stay_within_the_previous_geometry_budget() {
    let mesh = crate::mesh::Meshes::make();
    for style in STYLES {
        let mut sites = 0;
        let mut triangles = [0; 5];
        industrial_sites(style, |_, parts| {
            sites += 1;
            for part in parts {
                let cost = mesh.spans[part.shape as usize].len() / 3;
                for (total, range) in triangles
                    .iter_mut()
                    .zip([CLOSE, STREET, BLOCK, DISTRICT, FAR])
                {
                    if part.max_distance >= range {
                        *total += cost;
                    }
                }
            }
        });
        println!(
            "{style:?} industry {:?}",
            triangles.map(|t| t as f32 / sites as f32)
        );
        // Mean triangles per industrial site before the yard redesign, rounded up.
        for (total, ceiling) in triangles.into_iter().zip([2079, 1842, 941, 288, 151]) {
            assert!(
                total <= ceiling * sites,
                "{style:?} triangle counts {triangles:?} over {sites} sites"
            );
        }
    }
}
