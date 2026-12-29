//! Crossroads, two years after Alder Bend. The Market Line still runs on
//! its opening timetable. The central overpass has room for a pair of ramps.
use super::*;
use crate::{
    architecture::Style,
    camera::Camera,
    district::{Area, Bounds, Policies},
    land::HALF,
    region::{Agreement, Side},
    road::interchange::{Design, Layout},
    transit::{Level, Line, Mode},
};

const BELT: f32 = -1792.;
const MARKET: Vec2 = vec2(BELT, 96.);

fn camera(focus: Vec2, yaw: f32, pitch: f32, distance: f32) -> Camera {
    Camera {
        focus,
        yaw,
        pitch,
        distance,
    }
}

pub fn view() -> Camera {
    camera(vec2(-1780., 636.), -0.42, 0.375, 803.)
}

pub fn flyover() -> Camera {
    camera(vec2(BELT, -640.), -1.30, 0.33, 254.)
}

pub fn market() -> Camera {
    // Leave room below the interchange for the junction toolbar.
    camera(MARKET + vec2(-32., 64.), -0.5, 0.85, 800.)
}

pub fn approach() -> Camera {
    camera(vec2(BELT, -834.), 3.08, 0.114, 133.)
}

pub fn causeway() -> Camera {
    camera(vec2(-3460., 4096.), -1.332, 0.141, 694.)
}

fn months(city: &mut City, land: &Land, n: u64) {
    let mut sim = Simulation::new(city, land);
    for _ in 0..MONTH * n {
        sim.step(city);
    }
}

const SPINE: [Vec2; 2] = [vec2(BELT, -1664.), vec2(BELT, 1120.)];

/// Use the construction paths for the picker without simulating the whole sample.
pub fn highway() -> &'static [[Vec2; 2]] {
    use std::sync::OnceLock;
    static ROADS: OnceLock<Vec<[Vec2; 2]>> = OnceLock::new();
    ROADS.get_or_init(|| {
        let (curves, bridges) = approaches();
        std::iter::once(SPINE)
            .chain(curves.into_iter().flatten())
            .chain(bridges)
            .collect()
    })
}

type Segment = [Vec2; 2];

fn approaches() -> ([Vec<Segment>; 6], [Segment; 2]) {
    // Sweep around the range to Rainier and follow the river to Alder
    // Pass. Keep each long, straight bridge between its approach curves.
    let coast = [vec2(-2912., 3904.), vec2(-3936., 4240.)];
    let river = [vec2(-1440., -2144.), vec2(-240., -2784.)];
    let curves = [
        (vec2(BELT, 1120.), vec2(BELT, 2352.), vec2(-1952., 2736.)),
        (vec2(-1952., 2736.), vec2(-2352., 3712.), coast[0]),
        (coast[1], vec2(-4576., 4448.), vec2(-HALF, 3936.)),
        (vec2(BELT, -1664.), vec2(BELT, -1960.), river[0]),
        (river[1], vec2(920., -3408.), vec2(920., -4728.)),
        (vec2(920., -4728.), vec2(936., -4936.), vec2(922., -HALF)),
    ]
    .map(|(a, control, b)| paths(a, b, Stroke::Curve, Some(control)));
    (curves, [coast, river])
}

fn expressway(city: &mut City, land: &Land) -> Result<(), String> {
    use RoadKind::*;
    city.road(land, &[SPINE], Highway)?;
    for (design, z, west, east) in [
        (Design::Ramps, -1376., BELT, -1088.),
        (Design::Diamond, -640., -2432., -1248.),
        (Design::Overpass, MARKET.y, -2512., -832.),
        (Design::Diamond, 832., -2336., -576.),
    ] {
        let p = vec2(BELT, z);
        city.road(land, &[[vec2(west, z), vec2(east, z)]], Avenue)
            .map_err(|e| format!("Boulevard at {z}: {e}"))?;
        Layout::at(&city.roads, design, p, p + Vec2::X * 64., true)
            .build(city, land)
            .map_err(|e| format!("{} at {z}: {e}", design.name()))?;
    }
    let (curves, bridges) = approaches();
    for curve in curves {
        city.road(land, &curve, Highway)
            .map_err(|e| format!("Highway at {:?}: {e}", curve[0][0]))?;
    }
    city.road(land, &bridges, Highway)?;
    city.trade[Side::North as usize] = Agreement::Export;
    city.trade[Side::West as usize] = Agreement::Export;
    Ok(())
}

fn yards(city: &mut City, land: &Land) -> Result<(), String> {
    use Service::*;
    let mut streets = vec![];
    for x in [-1552., -1184.] {
        streets.push([vec2(x, -1552.), vec2(x, -640.)]);
    }
    for z in [-1552., -1168., -960., -800.] {
        streets.push([vec2(-1552., z), vec2(-1184., z)]);
    }
    city.road(land, &streets, RoadKind::Street)
        .map_err(|e| format!("Yards: {e}"))?;
    for x in [-1504., -1416., -1328., -1240.] {
        for (kind, z) in [
            (Power, -1528.),
            (Power, -1352.),
            (Power, -1144.),
            (Power, -936.),
            (Water, -1392.),
            (Waste, -1192.),
            (Waste, -984.),
        ] {
            city.place(land, vec2(x, z), kind)
                .map_err(|e| format!("{} [{x},{z}]: {e}", kind.name()))?;
        }
    }
    city.zone(
        land,
        Brush {
            a: vec2(-1610., -1600.),
            b: vec2(-1152., -720.),
        },
        Zone::Industry,
        2,
    )?;
    Ok(())
}

fn parliament(city: &mut City, land: &Land) -> Result<(), String> {
    use RoadKind::*;

    // The new civic centre has two rings and eight spokes. Keep the
    // arterial streets continuous through the gardens in the middle.
    let plaza = vec2(-1280., MARKET.y);
    city.road(land, &[[vec2(plaza.x, -640.), vec2(plaza.x, 832.)]], Avenue)
        .map_err(|e| format!("Civic spine: {e}"))?;
    let at = |i: usize, r: f32| {
        plaza + Vec2::from_angle((i % 16) as f32 * std::f32::consts::TAU / 16.) * r
    };
    let mut streets = vec![];
    for i in 0..16 {
        for r in [160., 304.] {
            streets.push([at(i, r), at(i + 1, r)]);
        }
    }
    for (i, corner) in [
        (2, vec2(-832., 512.)),
        (6, vec2(-1552., 512.)),
        (10, vec2(-1552., -336.)),
        (14, vec2(-832., -224.)),
    ] {
        streets.extend([[at(i, 160.), at(i, 304.)], [at(i, 304.), corner]]);
    }
    for x in [-1552., -1416.] {
        streets.push([vec2(x, -640.), vec2(x, -336.)]);
    }
    for z in [-496., -336.] {
        streets.push([vec2(-1552., z), vec2(-1280., z)]);
    }
    streets.push([vec2(-832., -224.), vec2(-832., 832.)]);
    for z in [512., 672.] {
        streets.push([vec2(-1552., z), vec2(-832., z)]);
    }
    for x in [-1552., -1416., -1120., -976.] {
        streets.push([vec2(x, 512.), vec2(x, 832.)]);
    }
    city.road(land, &streets, Street)
        .map_err(|e| format!("Rings: {e}"))?;
    Ok(())
}

fn westgate(city: &mut City, land: &Land) -> Result<(), String> {
    // Follow the hillside in two sweeps. The short connecting streets
    // meet the curves at existing vertices, avoiding tiny slivers of road.
    let mut streets = vec![];
    for north in [true, false] {
        let mut last: Option<[Vec2; 3]> = None;
        for [top, mid, bottom] in [
            [-2000., -2016., -2000.],
            [-2144., -2160., -2112.],
            [-2288., -2336., -2224.],
            [-2432., -2512., -2336.],
        ] {
            let centre = vec2(mid, MARKET.y);
            let (from, to, handle) = if north {
                (vec2(top, -640.), centre, vec2(top - 48., -264.))
            } else {
                (centre, vec2(bottom, 832.), vec2(mid - 24., 560.))
            };
            let arc = paths(from, to, Stroke::Curve, Some(handle));
            let junctions = [1, 2, 3].map(|k| arc[k * arc.len() / 4][0]);
            streets.extend(arc);
            if let Some(previous) = last {
                streets.extend([0, 1, 2].map(|i| [previous[i], junctions[i]]));
            }
            last = Some(junctions);
        }
    }
    city.road(land, &streets, RoadKind::Street)
        .map_err(|e| format!("Terraces: {e}"))?;
    Ok(())
}

fn settle(city: &mut City, land: &Land) -> Result<(), String> {
    use Service::*;

    for (kind, x, z) in [
        (Park, -1336., 72.),
        (Park, -1224., 120.),
        (School, -1304., -22.),
        (Fire, -1256., -8.),
        (Police, -1304., 186.),
        (Health, -1256., 207.),
        (Park, -1416., -416.),
        (School, -1480., -520.),
        (Fire, -1320., -472.),
        (Police, -1464., -360.),
        (Health, -1360., -360.),
        (Park, -894., 536.),
        (Park, -1360., 696.),
        (School, -1344., 536.),
        (Fire, -1184., 648.),
        (Police, -1224., 536.),
        (Health, -1360., 648.),
        (Park, -2080., -616.),
        (School, -2220., -616.),
        (Fire, -2344., -616.),
        (Police, -2056., 72.),
        (Health, -2088., 120.),
        (Park, -2240., 120.),
        (School, -2056., 808.),
        (Fire, -2176., 808.),
        (Health, -2272., 856.),
        (Park, -2176., 856.),
        (Metro, -2220., -649.),
        (Metro, -1448., -952.),
        (Metro, -2216., 87.),
        (Metro, -1384., 88.),
        (Metro, -824., 352.),
        (Metro, 1830., 504.),
        (Bus, -2352., -634.),
        (Bus, -2072., -648.),
        (Bus, -1496., -634.),
        (Bus, -2160., 840.),
        (Bus, -1384., 824.),
        (Bus, -928., 840.),
    ] {
        city.place(land, vec2(x, z), kind)
            .map_err(|e| format!("{} at [{x}, {z}]: {e}", kind.name()))?;
    }
    for (kind, density, a, b) in [
        (Zone::Housing, 2, vec2(-1600., -706.), vec2(-1152., -256.)),
        (Zone::Housing, 3, vec2(-1600., -256.), vec2(-760., 896.)),
        (Zone::Housing, 2, vec2(-912., -256.), vec2(-760., 586.)),
        (Zone::Housing, 2, vec2(-1600., 592.), vec2(-760., 896.)),
        (Zone::Office, 3, vec2(-1352., -192.), vec2(-1208., 400.)),
        (Zone::Commerce, 3, vec2(-1584., 32.), vec2(-832., 160.)),
        (Zone::Housing, 2, vec2(-2600., -704.), vec2(-1984., 920.)),
        (Zone::Housing, 3, vec2(-2352., -396.), vec2(-1984., 400.)),
        (Zone::Commerce, 2, vec2(-2472., -696.), vec2(-1984., -582.)),
        (Zone::Commerce, 2, vec2(-2400., 32.), vec2(-1984., 160.)),
        (Zone::Housing, 1, vec2(-2600., 620.), vec2(-1984., 920.)),
    ] {
        city.zone(land, Brush { a, b }, kind, density)
            .map_err(|e| format!("{} at {a:?}: {e}", kind.name()))?;
    }

    let district = &mut city.districts;
    for (name, style, rules, a, b) in [
        (
            "Cooper Yards",
            Style::Heritage,
            Policies {
                clean_air: true,
                ..Default::default()
            },
            vec2(-1664., -1632.),
            vec2(-1152., -288.),
        ),
        (
            "Parliament Circle",
            Style::Garden,
            Policies {
                reuse: true,
                ..Default::default()
            },
            vec2(-1792., -288.),
            vec2(-736., 960.),
        ),
        (
            "Westgate",
            Style::Contemporary,
            Policies {
                grants: true,
                ..Default::default()
            },
            vec2(-2592., -736.),
            vec2(-1792., 576.),
        ),
        (
            "Hazel Downs",
            Style::Garden,
            Policies {
                low_rise: true,
                ..Default::default()
            },
            vec2(-2592., 576.),
            vec2(-1792., 960.),
        ),
    ] {
        let id = district.create(Bounds::drag(a, b - 1.))?;
        district.areas[id] = Some(Area {
            name: name.into(),
            style,
            rules,
        });
    }
    Ok(())
}

fn connect(city: &mut City) -> Result<(), String> {
    use crate::simulation::Network;
    // Extend Alder's existing stops into two east-west corridors. Charge
    // one month up front for each new service, as in Game::line_quote.
    let network = Network::new(city);
    for (name, mode, north, level) in [
        ("Foundry Express", Mode::Metro, true, Level::Frequent),
        ("Market Line", Mode::Metro, false, Level::Limited),
        ("Crosstown", Mode::Bus, true, Level::Frequent),
        ("Orchard Local", Mode::Bus, false, Level::Regular),
    ] {
        let mut stops: Vec<_> = city
            .sites
            .iter()
            .enumerate()
            .filter(|(_, s)| s.kind == mode.service() && (s.parcel.front.y < 0.) == north)
            .map(|(i, _)| i)
            .collect();
        let x = |i: usize| city.sites[i].parcel.front.x;
        stops.sort_by(|&a, &b| x(a).total_cmp(&x(b)));
        let line = Line {
            name: name.into(),
            mode,
            stops,
            color: city.transit_lines.len() as u8,
            level,
        };
        line.validate(city)?;
        let charge = line.operating_cost(&network.line_path(city, &line)?);
        if city.cash < charge {
            return Err(format!("Cannot fund {name}"));
        }
        city.cash -= charge;
        city.transit_lines.push(line);
    }
    Ok(())
}

pub fn build(land: &Land) -> Result<City, String> {
    if land.seed != DEFAULT_SEED || land.terrain != crate::land::Terrain::Basin {
        return Err(format!(
            "Crossroads requires the default river basin and seed {DEFAULT_SEED}"
        ));
    }
    // Alder's surplus pays for the highway. The two export agreements
    // then help fund utilities and neighbourhoods before residents arrive.
    let mut city = super::alder::build(land)?;
    months(&mut city, land, 8);
    expressway(&mut city, land)?;

    // Accumulate the capital for the second phase before breaking ground.
    months(&mut city, land, 14);
    yards(&mut city, land)?;
    parliament(&mut city, land)?;
    westgate(&mut city, land)?;
    settle(&mut city, land)?;
    connect(&mut city)?;

    months(&mut city, land, 10);
    Ok(city)
}

#[cfg(test)]
#[test]
fn crossroads_sustains_trade_and_can_relieve_the_market_line() {
    use crate::road::interchange::Part;
    let land = Land::generate(DEFAULT_SEED);
    let mut city = build(&land).unwrap();
    let mut sim = Simulation::new(&city, &land);
    assert!(city.within_region_limits() && city.districts.valid());
    assert!(city.districts.areas.iter().flatten().count() >= 15);
    assert!(sim.stats.occupied.iter().all(|&n| n > 0));
    assert_eq!(sim.network.components, 1);
    assert_eq!(sim.stats.disconnected, 0);
    assert!(sim.network.sites.iter().all(Option::is_some));

    city.roads.validate_junctions().unwrap();
    let degrees = city.roads.degrees();
    let mut crossings = Vec::new();
    for (i, &edge) in city.roads.edges.iter().enumerate() {
        let [a, b] = city.roads.ends(edge);
        if edge.junction.is_none() {
            assert!(a.distance(b) > 10., "Short link {a:?} to {b:?}");
        }
        for node in [edge.a, edge.b] {
            if degrees[node] == 1 {
                let p = city.roads.nodes[node];
                assert!(land.height(p) > 2., "Road ends in water at {p:?}");
                assert!(edge.kind != RoadKind::Highway || Side::at(p).is_some());
            }
        }
        if let Some(Part::Main(design)) = edge.part() {
            assert!(sim.region.load[i] > 0.);
            crossings.push(design);
        }
        if matches!(edge.part(), Some(Part::Lower | Part::Ramp)) {
            assert!(sim.network.load[i] > 0.);
        }
    }
    assert_eq!(
        crossings.iter().filter(|&&d| d == Design::Diamond).count(),
        2
    );
    assert!(crossings.contains(&Design::Ramps) && crossings.contains(&Design::Overpass));
    for side in [Side::North, Side::West] {
        let gate = sim.region.main_gate(side).unwrap();
        let report = sim.region.borders[side as usize].report;
        assert_eq!(city.roads.edges[gate.edge].kind, RoadKind::Highway);
        assert!(sim.region.load[gate.edge] > 0. && report.trips > 0 && report.bill.net() > 0);
    }

    city.validate_lines().unwrap();
    for mode in [Mode::Bus, Mode::Metro] {
        assert_eq!(
            city.transit_lines.iter().filter(|l| l.mode == mode).count(),
            2
        );
    }
    let runs = &sim.network.lines.runs;
    assert_eq!(runs.len(), 4);
    for run in runs {
        assert!(run.path.is_ok() && run.cost > 0 && run.riders > 100.);
        assert!(run.residents > 0 && run.jobs > 0);
    }

    // Compare the same trips at the same occupancy, before the next growth step.
    let overloaded = |s: &Simulation| s.network.load.iter().filter(|&&n| n > 1.).count();
    let mut trial = city.clone();
    trial.transit_lines.clear();
    let automatic = Simulation::new(&trial, &land);
    assert!(overloaded(&sim) < overloaded(&automatic));
    connect(&mut trial).unwrap();
    assert_eq!(city.cash - trial.cash, sim.network.lines.cost());
    let i = trial
        .transit_lines
        .iter()
        .position(|l| l.name == "Market Line")
        .unwrap();
    assert!(runs[i].left > 100.);
    trial.transit_lines[i].level = Level::Frequent;
    let faster = Simulation::new(&trial, &land);
    assert!(faster.network.lines.runs[i].left < 1.);
    assert!(overloaded(&faster) < overloaded(&sim) && faster.stats.ledger.net() > 0);

    let mut retrofit = city.clone();
    let quote = Layout::at(&city.roads, Design::Diamond, MARKET, MARKET, true);
    let cost = quote.build(&mut retrofit, &land).unwrap();
    assert_eq!(city.cash - retrofit.cash, cost);
    assert!(cost > 0 && retrofit.cash > 0);
    retrofit.roads.validate_junctions().unwrap();

    let solvent = |city: &City, sim: &Simulation| {
        assert!(sim.stats.population() >= 100_000 && sim.stats.developed > 3_000);
        assert!(city.cash > 0 && sim.stats.ledger.net() > 0);
        assert_eq!(sim.stats.unmet, [0; 3]);
    };
    solvent(&city, &sim);
    for _ in 0..12 {
        let cash = city.cash;
        for _ in 0..MONTH {
            sim.step(&mut city);
        }
        assert_eq!(city.cash - cash, sim.stats.ledger.net());
        solvent(&city, &sim);
    }
}
