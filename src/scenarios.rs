//! Hand-authored layouts using the same original procedural lots as the game.
use crate::{
    camera::Camera,
    city::{City, Lot, Parcel, Service, ZONES, Zone},
    land::Land,
    road::RoadKind,
};
use glam::{Vec2, vec2};
use std::f32::consts::PI;

pub const GALLERY_CENTERS: [Vec2; 5] = [
    vec2(-383., -25.),
    vec2(0., -25.),
    vec2(0., -520.),
    vec2(-527., -520.),
    vec2(0., -211.),
];

const MAIN: f32 = -183.;

pub fn gallery(city: &mut City) {
    // A central utility street serves all ten test rows through normal
    // network analysis. The district stays playable if the clock is resumed.
    city.roads
        .build(&[[vec2(MAIN, -655.), vec2(MAIN, 85.)]], RoadKind::Street);
    for (z, zone) in ZONES.into_iter().enumerate() {
        let center = GALLERY_CENTERS[z];
        let farm = zone == Zone::Farm;
        let cell = if farm { vec2(77., 75.) } else { vec2(29., 32.) };
        let plot = if farm { vec2(74., 67.) } else { vec2(26., 28.) };
        let offset = cell.y + 6.;
        for road in [-1., 1.] {
            let mid = center + Vec2::Y * road * offset;
            let len = cell.x * 2.5 + 16.;
            let left = (mid.x - len).min(MAIN);
            let right = (mid.x + len).max(MAIN);
            city.roads
                .build(&[[vec2(left, mid.y), vec2(right, mid.y)]], RoadKind::Street);
            for side in [-1., 1.] {
                for k in 0..5 {
                    let front = mid + Vec2::X * (k as f32 - 2.) * cell.x;
                    let parcel = Parcel {
                        pos: front + Vec2::Y * side * (plot.y * 0.5 + 6.1),
                        front,
                        size: plot,
                        yaw: if side < 0. { PI } else { 0. },
                    };
                    let tier = if road < 0. && side < 0. {
                        3
                    } else if road > 0. && side > 0. {
                        1
                    } else {
                        2
                    };
                    let mut lot = Lot::new(parcel, zone, tier, city.seed);
                    lot.stage = tier;
                    lot.wealth = 1 + ((k + u8::from(side > 0.) + u8::from(road > 0.)) % 3);
                    lot.occupied = lot.capacity();
                    lot.age = 1400;
                    city.lots.push(lot);
                }
            }
        }
    }
}

pub fn supplied_gallery(city: &mut City, land: &Land) {
    gallery(city);
    for (i, service) in [Service::Power, Service::Water, Service::Waste]
        .into_iter()
        .enumerate()
    {
        city.place(land, vec2(MAIN + 18., -426. + i as f32 * 63.), service)
            .expect("gallery service frontage");
    }
    city.place(land, vec2(MAIN - 20., -220.), Service::Power)
        .unwrap();
}

/// Reproducible exterior study for each card in the construction tray.
pub fn portrait(name: &str, city: &mut City) -> Option<Camera> {
    let id: usize = name.strip_prefix("facility-")?.parse().ok()?;
    let kind = *crate::city::SERVICES.get(id)?;
    let center = vec2(-244., -122.);
    let size = kind.footprint();
    let front = center + Vec2::Y * (6.3 + size.y * 0.5);
    city.roads.build(
        &[[front - vec2(100., 0.), front + vec2(100., 0.)]],
        RoadKind::Street,
    );
    city.sites.push(crate::city::Site {
        kind,
        parcel: Parcel {
            pos: center,
            front,
            size,
            yaw: PI,
        },
    });
    use Service::*;
    let (distance, pitch): (f32, f32) = match kind {
        Wind => (98., 0.39),
        Reactor => (114., 0.46),
        Incinerator => (94., 0.39),
        Tower => (386., 0.34),
        Stadium => (110., 0.68),
        Hospital => (73., 0.46),
        FireHq | TownHall => (78., 0.46),
        Plaza | Garden | Sports | Solar | Landfill => (size.x * 1.32, 0.65),
        _ => (size.max_element() * 1.46, 0.48),
    };
    let aim = match kind {
        Tower => 63.,
        Wind => 18.,
        FireHq => 8.,
        Incinerator => 14.,
        College => 10.,
        TownHall => 10.,
        Hospital => 10.,
        PoliceHq => 6.,
        _ => 0.,
    };
    let yaw = 0.49_f32;
    Some(Camera {
        focus: center - vec2(yaw.sin(), yaw.cos()) * (aim / pitch.tan()),
        distance,
        pitch,
        yaw,
    })
}

pub fn gallery_camera(name: &str) -> Option<Camera> {
    let (focus, distance, pitch, yaw) = match name {
        "gallery" => (vec2(-280., -312.), 1085., 1.18, -0.25),
        "renewal" => (GALLERY_CENTERS[0] + vec2(5., -67.), 224., 0.54, -0.63),
        "houses" => (GALLERY_CENTERS[0] + vec2(0., -28.), 308., 0.72, -0.42),
        "offices" => (GALLERY_CENTERS[4] + vec2(0., -50.), 385., 0.68, 0.37),
        "shops" => (GALLERY_CENTERS[1] + vec2(0., -62.), 367., 0.67, 0.37),
        "works" => (GALLERY_CENTERS[2], 228., 0.75, -0.53),
        "farms" => (GALLERY_CENTERS[3], 587., 0.82, -0.48),
        "harvest" => (GALLERY_CENTERS[3] + vec2(154., 134.), 24., 0.14, -0.267),
        "farmyard" => (GALLERY_CENTERS[3] + vec2(-10., 92.), 130., 0.245, 1.959),
        "porch" => (GALLERY_CENTERS[0] + vec2(0., 55.), 23., 0.235, 2.96),
        "avenue" => (GALLERY_CENTERS[1] + vec2(-30., 39.), 82., 0.13, 1.52),
        "retail" => (GALLERY_CENTERS[1] + vec2(-30., 48.), 26., 0.088, 2.018),
        "yard" => (GALLERY_CENTERS[2] + vec2(0., -46.), 72., 0.245, 0.64),
        _ => return None,
    };
    Some(Camera {
        focus,
        distance,
        pitch,
        yaw,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{architecture, mesh::Shape, simulation::Simulation};
    use std::collections::HashSet;

    #[test]
    fn gallery_has_twenty_varied_accessible_buildings_per_use() {
        let mut city = City::empty(1764);
        let land = Land::generate(city.seed);
        supplied_gallery(&mut city, &land);
        let sim = Simulation::new(&city, &land);
        assert_eq!(sim.network.components, 1);
        assert_eq!(sim.stats.unmet, [0; 3]);
        for zone in ZONES {
            let lots: Vec<_> = city.lots.iter().filter(|l| l.zone == zone).collect();
            assert_eq!(lots.len(), 20);
            let mut palettes = HashSet::new();
            let mut footprints = HashSet::new();
            let mut props = HashSet::new();
            for lot in lots {
                let plan = lot.plan();
                assert!(lot.parcel.buildable(&land), "{:?}", lot.parcel);
                assert!(city.roads.closest(lot.parcel.front, 0.15).is_some());
                assert!(plan.width < lot.parcel.size.x && plan.depth < lot.parcel.size.y);
                let mut modules = Vec::new();
                architecture::develop(&land, lot, &mut modules);
                assert!(
                    modules
                        .iter()
                        .all(|p| p.data.scale[..3].iter().all(|d| d.is_finite() && *d > 0.))
                );
                assert!(
                    modules
                        .iter()
                        .any(|p| p.shape == Shape::Box && p.max_distance > 15000.)
                );
                palettes.insert((plan.wall * 255.).as_uvec3());
                footprints.insert((
                    (plan.width * 10.) as u32,
                    (plan.depth * 10.) as u32,
                    plan.floors,
                ));
                props.insert(modules.len());
            }
            assert!(
                palettes.len() >= 12 && footprints.len() >= 19 && props.len() >= 3,
                "{zone:?}: {} colors, {} silhouettes, {} module counts",
                palettes.len(),
                footprints.len(),
                props.len()
            );
        }
    }
}
