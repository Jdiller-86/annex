//! A second stress layout covering the lowland, both banks and the coast.
//! Extra roads and outlying towns are paid for from the original city's
//! surplus, then occupied by the same economic model as the core.
use super::*;

pub fn view() -> crate::camera::Camera {
    crate::camera::Camera {
        focus: vec2(-714., 3310.),
        distance: 574.,
        yaw: 0.48,
        pitch: 0.62,
    }
}

pub fn footprint(city: &City) -> [u32; 2] {
    let mut low = Vec2::splat(f32::INFINITY);
    let mut high = Vec2::splat(f32::NEG_INFINITY);
    for l in city.lots.iter().filter(|l| l.stage > 0) {
        low = low.min(l.parcel.pos);
        high = high.max(l.parcel.pos);
    }
    (high - low).max(Vec2::ZERO).round().as_uvec2().to_array()
}

pub const TOWNS: [(Vec2, f32); 10] = [
    (vec2(-2528., -2176.), 0.13),
    (vec2(-1328., -2640.), 0.06),
    (vec2(2048., -2544.), 2.86),
    (vec2(2112., -1232.), 0.21),
    (vec2(2536., 1592.), 2.42),
    (vec2(2032., 3104.), 0.54),
    (vec2(-896., 3296.), 0.09),
    (vec2(-2144., 2864.), 1.87),
    (vec2(-1840., 1760.), 2.77),
    (vec2(-2432., 384.), 1.74),
];

pub const LINKS: &[(Vec2, usize, Vec2)] = &[
    (vec2(-1920., -1056.), 0, vec2(-2672., -1584.)),
    (vec2(-1024., -1152.), 1, vec2(-896., -1696.)),
    (vec2(1664., 0.), 2, vec2(1136., -1600.)),
    (vec2(2304., 0.), 3, vec2(2576., -480.)),
    (vec2(2304., 576.), 4, vec2(2752., 992.)),
    (TOWNS[4].0, 5, vec2(1704., 2224.)),
    (vec2(-640., 1152.), 6, vec2(-64., 2704.)),
    (TOWNS[8].0, 7, vec2(-2544., 2352.)),
    (vec2(-1664., 1152.), 8, vec2(-1824., 1280.)),
    (vec2(-1920., 384.), 9, vec2(-2144., 240.)),
];

fn avenue(city: &mut City, land: &Land, a: Vec2, b: Vec2, c: Vec2) -> Result<(), String> {
    city.road(land, &paths(a, b, Stroke::Curve, Some(c)), RoadKind::Avenue)
        .map_err(|s| format!("Avenue from {a:?} to {b:?}: {s}"))?;
    Ok(())
}

fn town(city: &mut City, land: &Land, index: usize) -> Result<(), String> {
    let (origin, angle) = TOWNS[index];
    let dir = Vec2::from_angle(angle);
    let at = |x, z| origin + dir * x + dir.perp() * z;
    let length = 432. + (index % 3) as f32 * 32.;
    let middle = length * 0.5;
    let end = at(length, 0.);
    let mut streets = vec![[origin, end]];
    for sign in [-1., 1.] {
        let wide = if index % 3 == 1 { 171. } else { 142. };
        let arch = at(middle, wide * sign);
        let handle = at(middle, 2. * sign * wide);
        if matches!(index, 3 | 8) || (index == 5 && sign < 0.) {
            // Hill villages follow a spine, with short branches.
            for x in [48., middle, length - 44.] {
                let z = sign * (156. + 0.17 * x);
                streets.push([at(x, 0.), at(x, z)]);
            }
            let z = sign * 105.;
            streets.push([at(48., z), at(length - 44., z)]);
            continue;
        }
        let mut arc = paths(origin, end, Stroke::Curve, Some(handle));
        if index.is_multiple_of(3) && sign < 0. {
            arc = vec![
                [origin, at(72., -144.)],
                [at(72., -144.), at(length - 96., -144.)],
                [at(length - 96., -144.), end],
            ];
        }
        streets.extend(arc);
        if (index + 1).is_multiple_of(3) && sign > 0. {
            streets.extend(paths(
                at(middle, 0.),
                at(length + 42., 214.),
                Stroke::Curve,
                Some(at(middle, 238.)),
            ));
        } else {
            streets.push([at(middle, 0.), arch + dir.perp() * (sign * 112.)]);
        }
        if index.is_multiple_of(2) && sign < 0. {
            streets.push([at(112., -220.), at(length - 64., -220.)]);
        }
    }
    city.road(land, &streets, RoadKind::Street)
        .map_err(|s| format!("Street loop {index}: {s}"))?;
    // Place the local centre before zoning. Keep utilities together at the
    // industrial end, and leave steep plots and junctions empty.
    for (service, x, z) in [
        (Service::Park, 105., -20.),
        (Service::School, 158., 21.),
        (Service::Power, length - 115., 20.),
        (Service::Waste, length - 163., 20.),
        (Service::Water, length - 110., -15.),
        (Service::Fire, 117., 20.),
        (Service::Police, 165., -18.),
        (Service::Health, length - 162., -21.),
        (Service::Bus, 73., 5.),
        (Service::Bus, length - 90., -5.),
    ] {
        // A denied site has no cost. Neighbouring towns can share capacity.
        let _ = city.place(land, at(x, z), service);
    }
    let cover = |p: Vec2, r: Vec2| Brush { a: p - r, b: p + r };
    city.zone(
        land,
        cover(at(middle, 0.), vec2(345., 335.)),
        Zone::Housing,
        if matches!(index, 1 | 3 | 7) { 2 } else { 1 },
    )
    .map_err(|s| format!("Town {index}: {s}"))?;
    city.zone(
        land,
        cover(at(middle, 0.), vec2(113., 79.)),
        Zone::Commerce,
        if index % 3 == 1 { 2 } else { 1 },
    )?;
    city.zone(land, cover(end, vec2(119., 89.)), Zone::Industry, 2)?;
    Ok(())
}

// Ridge roads follow passable slopes. Northern frontage resumes on the
// opposite side of a narrow river crossing.
pub const OUTPOSTS: [&[Vec2]; 4] = [
    &[TOWNS[0].0, vec2(-3808., -2600.), vec2(-4096., -2664.)],
    &[TOWNS[2].0, vec2(928., -3344.), vec2(872., -4704.)],
    &[
        TOWNS[3].0,
        vec2(3288., -1904.),
        vec2(3720., -1880.),
        vec2(3760., -1856.),
        vec2(3760., -1736.),
        vec2(3784., -1760.),
        vec2(3832., -1736.),
        vec2(3880., -1736.),
        vec2(3928., -1688.),
        vec2(3952., -1712.),
        vec2(4024., -1664.),
        vec2(4048., -1736.),
        vec2(4216., -1688.),
        vec2(4264., -1736.),
        vec2(4464., -1792.),
    ],
    &[TOWNS[5].0, vec2(2240., 4000.), vec2(1952., 4000.)],
];

/// Side lanes are long enough for working fields on both verges.
fn lowland_farms(city: &mut City, land: &Land) -> Result<(), String> {
    let mut lanes = vec![[vec2(-1152., 1152.), vec2(-1152., 2928.)]];
    for i in 0..6 {
        let z = 2048. + i as f32 * 176.;
        let end = if i < 4 { -528. } else { -768. };
        lanes.push([vec2(-1656., z), vec2(end, z)]);
    }
    city.road(land, &lanes, RoadKind::Street)?;
    for i in 0..6 {
        let z = 2048. + i as f32 * 176.;
        city.zone(
            land,
            Brush {
                a: vec2(-1728., z - 84.),
                b: vec2(-442., z + 84.),
            },
            Zone::Farm,
            1 + i % 3,
        )?;
    }
    Ok(())
}

pub fn build(land: &Land) -> Result<City, String> {
    let mut city = stress(land)?;
    for &(a, i, c) in LINKS {
        avenue(&mut city, land, a, TOWNS[i].0, c)?;
    }
    for road in OUTPOSTS {
        let lines: Vec<_> = road.windows(2).map(|p| [p[0], p[1]]).collect();
        city.road(land, &lines, RoadKind::Street)
            .map_err(|e| format!("Ridge road from {:?}: {e}", road[0]))?;
    }
    lowland_farms(&mut city, land)?;
    for index in 0..TOWNS.len() {
        town(&mut city, land, index)?;
    }
    for (a, b) in [
        (vec2(-4400., -2800.), vec2(-2912., -2216.)),
        (vec2(720., -4784.), vec2(1190., -3200.)),
        (vec2(2790., -2016.), vec2(4560., -1570.)),
        (vec2(1744., 3590.), vec2(2352., 4208.)),
    ] {
        city.zone(land, Brush { a, b }, Zone::Housing, 1)?;
    }
    let mut sim = Simulation::new(&city, land);
    for _ in 0..9 * MONTH {
        sim.step(&mut city);
    }
    if sim.stats.population() < 100000 || sim.network.components != 1 {
        return Err(format!(
            "Valley: {} people in {} components",
            sim.stats.population(),
            sim.network.components
        ));
    }
    Ok(city)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outlying_towns_share_a_network_across_the_basin() {
        let land = Land::generate(DEFAULT_SEED);
        let city = build(&land).expect("buildable valley");
        let sim = Simulation::new(&city, &land);
        println!("Footprint {:?}", footprint(&city));
        report(&city, &sim, 23);
        for (d, r) in [
            (-Vec2::X, 3800.),
            (Vec2::X, 3800.),
            (-Vec2::Y, 4000.),
            (Vec2::Y, 3600.),
        ] {
            assert!(
                city.lots
                    .iter()
                    .any(|l| l.stage > 0 && l.occupied > 0 && l.parcel.pos.dot(d) > r),
                "Missing settlement beyond {r} m toward {d:?}"
            );
        }
        assert!(footprint(&city).iter().all(|&size| size > 8000));
        assert!(
            city.lots
                .iter()
                .filter(|l| l.stage > 0 && l.zone == Zone::Farm)
                .count()
                > 170
        );
        assert!(sim.stats.population() >= 145000 && sim.network.components == 1);
        assert!(city.cash > 0 && sim.stats.developed > 3800);
    }
}
