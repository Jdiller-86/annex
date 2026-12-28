//! A reproducible mayor's playthrough. It pays the normal prices and runs the
//! production simulation. There are no direct edits to wealth, people or jobs.
use crate::{
    city::{Brush, City, Service, Zone},
    land::{DEFAULT_SEED, Land},
    road::{RoadKind, Stroke, paths},
    simulation::{MONTH, Simulation},
};
use glam::{Vec2, vec2};
pub mod alder;
pub mod crossroads;
pub mod valley;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Start {
    #[default]
    Empty,
    Town,
    City,
    Metropolis,
    Valley,
    Alder,
    Crossroads,
}
impl Start {
    pub fn build(self, land: &Land) -> Result<City, String> {
        match self {
            Self::Empty => Ok(City::empty(land.seed)),
            Self::Town => starter(land),
            Self::City => stress(land),
            Self::Metropolis => metropolis(land, false),
            Self::Valley => valley::build(land),
            Self::Alder => alder::build(land),
            Self::Crossroads => crossroads::build(land),
        }
    }
    pub fn street(self) -> crate::camera::Camera {
        use crate::camera::Camera;
        match self {
            Self::Crossroads => Camera {
                focus: vec2(-1280., 260.),
                distance: 30.,
                pitch: 0.076,
                yaw: std::f32::consts::PI,
            },
            Self::Alder => Camera {
                focus: vec2(-669., -640.),
                ..Camera::street()
            },
            Self::Town => Camera {
                focus: vec2(-401., -288.),
                ..Camera::street()
            },
            _ => Camera::street(),
        }
    }

    pub fn camera(self) -> crate::camera::Camera {
        use crate::camera::Camera;
        match self {
            Self::Empty => Camera::default(),
            Self::Valley => valley::view(),
            Self::Alder => alder::view(),
            Self::Crossroads => crossroads::view(),
            Self::Town => Camera {
                focus: vec2(-320., -288.),
                distance: 858.,
                pitch: 0.75,
                yaw: -0.36,
            },
            _ => Camera {
                focus: vec2(-822., -240.),
                distance: 1420.,
                pitch: 0.71,
                yaw: 0.62,
            },
        }
    }
}

pub const DISTRICTS: [(i32, i32); 20] = [
    (-1, -1),
    (-2, -1),
    (-1, 0),
    (-2, 0),
    (-3, -1),
    (-3, 0),
    (-1, -2),
    (-2, -2),
    (-3, -2),
    (-1, 1),
    (-2, 1),
    (-3, 1),
    (-4, -1),
    (-4, 0),
    (-4, -2),
    (-4, 1),
    (-1, 2),
    (-2, 2),
    (-3, 2),
    (-4, 2),
];

/// A repeatable plan shared by the high-population replay and the GPU
/// interaction test. Each action is reachable with one gesture in the HUD.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    Road(Vec2, Vec2, RoadKind, Stroke),
    Place(Vec2, Service),
    Zone(Vec2, Vec2, Zone, u8),
}

pub fn draft(a: Vec2, n: usize) -> Vec<Action> {
    let mut actions = vec![
        Action::Road(a, a + vec2(640., 576.), RoadKind::Street, Stroke::Blocks),
        Action::Road(
            a + vec2(0., 288.),
            a + vec2(640., 288.),
            RoadKind::Avenue,
            Stroke::Line,
        ),
        Action::Road(
            a + vec2(384., 0.),
            a + vec2(384., 576.),
            RoadKind::Avenue,
            Stroke::Line,
        ),
    ];
    for (kind, x, y) in [
        (Service::Power, 544., 550.),
        (Service::Water, 604., 550.),
        (Service::Waste, 466., 550.),
        (Service::Health, 312., 267.),
        (Service::School, 204., 310.),
        (Service::Fire, 438., 309.),
        (Service::Police, 318., 310.),
        (Service::Park, 162., 167.),
        (Service::Park, 340., 409.),
        (Service::Bus, 83., 282.),
        (Service::Bus, 560., 282.),
    ] {
        actions.push(Action::Place(a + vec2(x, y), kind));
    }
    if n > 0 {
        for (kind, x, y) in [
            (Service::Power, 546., 527.),
            (Service::Water, 603., 527.),
            (Service::Waste, 466., 527.),
            (Service::Metro, 390., 180.),
            (Service::Park, 481., 115.),
        ] {
            actions.push(Action::Place(a + vec2(x, y), kind));
        }
    }
    let medium = if n == 0 { 3 } else { 2 };
    let high = if n % 5 == 4 { 2 } else { 3 };
    let outer = if n > 1 && !n.is_multiple_of(3) {
        1
    } else {
        medium
    };
    for (x, y, w, h, use_, density) in [
        (0., 0., 128., 576., Zone::Housing, outer),
        (128., 0., 256., 576., Zone::Housing, high),
        (384., 0., 128., 216., Zone::Housing, medium),
        (384., 216., 128., 360., Zone::Commerce, high),
        (512., 0., 128., 288., Zone::Commerce, medium),
        (512., 288., 128., 288., Zone::Industry, 3),
    ] {
        let low = a + vec2(x, y);
        actions.push(Action::Zone(low, low + vec2(w, h), use_, density));
    }
    actions
}

fn district(city: &mut City, land: &Land, a: Vec2, n: usize) -> Result<(), &'static str> {
    for action in draft(a, n) {
        match action {
            Action::Road(p, q, kind, mode) => {
                city.road(land, &paths(p, q, mode, None), kind)?;
            }
            Action::Place(p, kind) => city.place(land, p, kind)?,
            Action::Zone(a, b, z, density) => {
                city.zone(land, Brush { a, b }, z, density)?;
            }
        }
    }
    Ok(())
}

fn far_bank(city: &mut City, land: &Land) -> Result<(), &'static str> {
    city.road(land, &[[Vec2::ZERO, vec2(1664., 0.)]], RoadKind::Highway)?;
    district(city, land, vec2(1664., 0.), 21)?;
    for j in 0..3 {
        let p = vec2(1664., 768. + j as f32 * 192.);
        city.road(
            land,
            &[[p - Vec2::Y * 192., p], [p, p + Vec2::X * 608.]],
            RoadKind::Street,
        )?;
        city.zone(
            land,
            Brush {
                a: p - vec2(0., 85.),
                b: p + vec2(608., 85.),
            },
            Zone::Farm,
            1 + j as u8,
        )?;
    }
    Ok(())
}

fn report(city: &City, sim: &Simulation, delivered: usize) {
    let s = &sim.stats;
    let mut counts = [0; 4];
    for l in &city.lots {
        counts[l.stage as usize] += 1;
    }
    println!(
        "districts={delivered} month={} residents={} jobs={} developed={} zones={} stages={counts:?} cash={} net={} demand={:.2?} power={:.0}/{:.0} peak_load={:.2} connected_components={}",
        city.tick / MONTH,
        s.population(),
        s.jobs(),
        s.developed,
        city.lots.len(),
        city.cash,
        s.ledger.net(),
        s.rci,
        s.supply.demand[0],
        s.supply.capacity[0],
        s.peak_traffic,
        sim.network.components
    );
}

pub fn grow(land: &Land, limit: usize, verbose: bool) -> Result<City, String> {
    if land.seed != DEFAULT_SEED {
        return Err(format!("This reproducible layout uses seed {DEFAULT_SEED}"));
    }
    let mut city = City::empty(land.seed);
    let mut sim = Simulation::new(&city, land);
    for n in 0..limit {
        let min_funds = if n == DISTRICTS.len() {
            240_000
        } else {
            130_000
        };
        for _ in 0..60 {
            if city.cash >= min_funds {
                break;
            }
            for _ in 0..MONTH {
                sim.step(&mut city);
            }
        }
        if city.cash < min_funds {
            return Err(format!(
                "Could not fund district {}. Balance {}",
                n + 1,
                city.cash
            ));
        }
        let built = if let Some(&(x, z)) = DISTRICTS.get(n) {
            district(&mut city, land, vec2((x * 640) as f32, (z * 576) as f32), n)
        } else {
            far_bank(&mut city, land)
        };
        built.map_err(|e| format!("District {}: {e}", n + 1))?;
        sim = Simulation::new(&city, land);
        let months = if n == 0 {
            5
        } else if n + 1 == limit {
            10
        } else {
            3
        };
        for t in 0..months * MONTH {
            sim.step(&mut city);
            if verbose && n == 0 && (t + 1) % MONTH == 0 {
                report(&city, &sim, n + 1);
            }
        }
        if verbose && n > 0 {
            report(&city, &sim, n + 1);
        }
    }
    Ok(city)
}

pub fn starter(land: &Land) -> Result<City, String> {
    let mut city = City::empty(land.seed);
    district(&mut city, land, vec2(-640., -576.), 0)?;
    let mut sim = Simulation::new(&city, land);
    for _ in 0..MONTH {
        sim.step(&mut city);
    }
    Ok(city)
}

pub fn stress(land: &Land) -> Result<City, String> {
    let mut city = grow(land, 12, false)?;
    far_bank(&mut city, land)?;
    let mut sim = Simulation::new(&city, land);
    for _ in 0..6 * MONTH {
        sim.step(&mut city);
    }
    if sim.stats.developed < 3000 || sim.stats.population() < 100_000 || sim.network.components != 1
    {
        return Err(format!("Stress fixture invalid: {:?}", sim.stats));
    }
    Ok(city)
}

pub fn expansion(land: &Land, verbose: bool) -> Result<City, String> {
    let mut city = grow(land, DISTRICTS.len() + 1, verbose)?;
    // Finance expansion of utility capacity from accumulated operating revenue.
    for &(x, z) in &DISTRICTS {
        let a = vec2((x * 640) as f32, (z * 576) as f32);
        for (kind, dx, dz) in [
            (Service::Power, 544., 450.),
            (Service::Power, 604., 450.),
            (Service::Power, 464., 404.),
            (Service::Water, 464., 450.),
            (Service::Waste, 544., 404.),
            (Service::Water, 607., 404.),
        ] {
            let p = a + vec2(dx, dz);
            // Clear only land selected for the new facility.
            let original = city.clone();
            let affected: Vec<_> = city
                .lots
                .iter()
                .filter(|lot| lot.parcel.pos.distance(p) <= 34.)
                .map(|lot| lot.parcel.pos)
                .collect();
            for pos in affected {
                city.demolish(pos)?;
            }
            if city.place(land, p, kind).is_err() {
                city = original;
            }
        }
    }
    for &(x, z) in DISTRICTS.iter().take(12) {
        let a = vec2((x * 640) as f32, (z * 576) as f32);
        let _ = city.zone(
            land,
            Brush {
                a,
                b: a + vec2(128., 576.),
            },
            Zone::Housing,
            3,
        );
    }
    Ok(city)
}

pub fn metropolis(land: &Land, verbose: bool) -> Result<City, String> {
    let mut city = expansion(land, verbose)?;
    let mut sim = Simulation::new(&city, land);
    for _ in 0..20 * MONTH {
        sim.step(&mut city);
    }
    if verbose {
        report(&city, &sim, 21);
    }
    if sim.stats.developed < 3000 || sim.stats.population() < 300_000 || sim.network.components != 1
    {
        return Err(format!("Scale or graph check failed: {:?}", sim.stats));
    }
    Ok(city)
}
