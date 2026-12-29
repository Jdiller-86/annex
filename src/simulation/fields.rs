//! Coarse environmental and service maps. The renderer and lot model sample
//! the same cells, so the overlay legend has a physical meaning.
use super::transport::Network;
use crate::{
    city::{CHANNELS, City, Lot, Service, Zone},
    district::Bounds,
    land::{HALF, SIZE},
};
use glam::{Vec2, vec2};

pub const N: usize = 320;
const SCALE: f32 = SIZE / N as f32;
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub coverage: [f32; CHANNELS],
    pub noise: f32,
    pub pollution: f32,
    pub transit: f32,
}

pub fn index(pos: Vec2) -> usize {
    let q = ((pos + HALF) / SCALE)
        .floor()
        .clamp(Vec2::ZERO, Vec2::splat((N - 1) as f32));
    q.x as usize + N * q.y as usize
}

pub fn center(i: usize) -> Vec2 {
    (vec2((i % N) as f32, (i / N) as f32) + 0.5) * SCALE - HALF
}

pub(crate) fn strength(fraction: f32) -> f32 {
    (fraction * 1.26).clamp(0., 1.)
}

const WHOLE: Bounds = Bounds {
    left: 0,
    right: N - 1,
    top: 0,
    bottom: N - 1,
};

pub fn disc(p: Vec2, radius: f32, update: impl FnMut(usize, f32)) {
    disc_in(p, radius, WHOLE, update)
}

fn disc_in(p: Vec2, radius: f32, clip: Bounds, mut update: impl FnMut(usize, f32)) {
    let lo = index(p - radius);
    let hi = index(p + radius);
    let inv = 1. / (radius * radius);
    let left = (lo % N).max(clip.left);
    let right = (hi % N).min(clip.right);
    if left > right {
        return;
    }
    for y in (lo / N).max(clip.top)..=(hi / N).min(clip.bottom) {
        for x in left..=right {
            let i = x + y * N;
            let r2 = p.distance_squared(center(i)) * inv;
            if r2 < 1. {
                update(i, 1. - r2);
            }
        }
    }
}

impl Cell {
    pub fn civic(self) -> f32 {
        (self.coverage[0] + self.coverage[1] + self.coverage[2] + self.coverage[3]) * 0.25
    }
    pub fn park(self) -> f32 {
        self.coverage[4]
    }
    pub fn value(self, supply: [f32; 3], load: f32, waterfront: f32) -> f32 {
        let access = 0.12 * supply[0] + 0.11 * supply[1] + 0.07 * supply[2];
        let service = self.civic() * 0.32 + self.park() * 0.18 + self.transit * 0.05;
        let harms = self.pollution * 0.52 + ((load - 0.57) * 0.12).clamp(0., 0.23);
        (0.225 + access + service + 0.06 * waterfront - harms).clamp(0.02, 1.)
    }
}

pub struct Fields {
    pub cells: Vec<Cell>,
    pub waterfront: Vec<f32>,
    emitters: Vec<(Service, Vec2)>,
}

fn amenities<'a>(city: &'a City, net: &'a Network) -> impl Iterator<Item = (Service, Vec2)> + 'a {
    net.active_sites(city)
        .filter(|(kind, _)| kind.radius() > 0.)
}

fn emitters<'a>(city: &'a City, net: &'a Network) -> impl Iterator<Item = (Service, Vec2)> + 'a {
    net.active_sites(city)
        .filter(|(kind, _)| kind.smoke().is_some())
}

fn industrial_radius(stage: u8) -> f32 {
    195. + 22. * stage as f32
}

// A prevailing westerly breeze shifts the footprint slightly east.
fn downwind(p: Vec2, r: f32) -> Vec2 {
    p + vec2(0.14 * r, -0.04 * r)
}

const FARM_RADIUS: f32 = 110.;

#[derive(Default)]
pub(super) struct Emissions(Option<Bounds>);

impl Emissions {
    pub(super) fn changed(&mut self, lot: &Lot, previous: u8) {
        // The wider plume contains the smaller one, even after the wind
        // shift. Include the old footprint when a building is abandoned.
        let r = match lot.zone {
            Zone::Industry => industrial_radius(previous.max(lot.stage)),
            Zone::Farm => FARM_RADIUS,
            _ => return,
        };
        let p = downwind(lot.parcel.pos, r);
        let rect = Bounds::drag(p - r, p + r);
        let area = self.0.get_or_insert(rect);
        area.left = area.left.min(rect.left);
        area.right = area.right.max(rect.right);
        area.top = area.top.min(rect.top);
        area.bottom = area.bottom.max(rect.bottom);
    }
}

impl Fields {
    pub fn new(city: &City, net: &Network, land: &crate::land::Land) -> Self {
        let mut fields = Self {
            cells: vec![Cell::default(); N * N],
            waterfront: Vec::new(),
            emitters: emitters(city, net).collect(),
        };
        fields.coverage(city, net, false);
        fields.shore(city, None, land);
        fields.pollution(city);
        fields
    }

    pub(super) fn coverage(&mut self, city: &City, net: &Network, transit_only: bool) {
        let cells = &mut self.cells;
        for cell in &mut *cells {
            cell.transit = 0.;
            if !transit_only {
                cell.coverage = [0.; CHANNELS];
                cell.noise = 0.;
            }
        }
        if !transit_only {
            for (kind, pos) in net.active_sites(city) {
                if let Some((radius, amount)) = kind.noise() {
                    disc(pos, radius, |i, f| {
                        cells[i].noise = (cells[i].noise + amount * f * f).min(1.)
                    });
                }
            }
        }
        for (kind, pos) in amenities(city, net) {
            if transit_only && !kind.transit() {
                continue;
            }
            disc(pos, kind.radius(), |i, f| {
                let effect = strength(f);
                if kind.transit() {
                    cells[i].transit = cells[i].transit.max(effect);
                } else {
                    let c = &mut cells[i].coverage[kind.channel().unwrap()];
                    let funded = crate::council::output(city.council.funding_for(kind));
                    *c = (*c).max((effect * funded).min(1.));
                }
            });
        }
    }
    fn shore(&mut self, city: &City, old: Option<&City>, land: &crate::land::Land) {
        let ring: [Vec2; 8] = std::array::from_fn(|i| {
            Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * 122.
        });
        self.waterfront.resize(city.lots.len(), 0.);
        for (i, l) in city.lots.iter().enumerate() {
            let p = l.parcel.pos;
            if old
                .and_then(|c| c.lots.get(i))
                .is_some_and(|lot| lot.parcel.pos == p)
            {
                continue;
            }
            let shore = ring.iter().any(|&offset| land.height(p + offset) < 0.);
            self.waterfront[i] = if shore { 1. } else { 0. };
        }
    }

    // Connectivity affects service discs only at their sources. Plain road
    // edits therefore seldom invalidate a single environmental field.
    pub fn edit(
        &mut self,
        city: &City,
        net: &Network,
        old: &City,
        prev: &Network,
        land: &crate::land::Land,
    ) {
        if city.council.funding != old.council.funding
            || net.active_sites(city).ne(prev.active_sites(old))
        {
            self.coverage(city, net, false);
        }
        fn sources(city: &City) -> impl Iterator<Item = (Vec2, Zone, u8)> + '_ {
            city.lots
                .iter()
                .filter(|l| l.stage > 0 && matches!(l.zone, Zone::Industry | Zone::Farm))
                .map(|l| (l.parcel.pos, l.zone, l.stage))
        }
        let changed = emitters(city, net).ne(self.emitters.iter().copied());
        if changed {
            self.emitters.clear();
            self.emitters.extend(emitters(city, net));
        }
        if changed
            || city.districts != old.districts
            || sources(city).ne(sources(old))
            || city.council.runs(crate::council::Act::CleanIndustry)
                != old.council.runs(crate::council::Act::CleanIndustry)
        {
            self.pollution(city);
        }
        self.shore(city, Some(old), land);
    }

    pub fn pollution(&mut self, city: &City) {
        self.pollution_in(city, WHOLE);
    }

    pub(super) fn update_pollution(&mut self, city: &City, changes: Emissions) {
        if let Some(area) = changes.0 {
            self.pollution_in(city, area);
        }
    }

    fn pollution_in(&mut self, city: &City, area: Bounds) {
        // Replay every overlapping source in city order. Subtracting the
        // old contributions would accumulate floating-point error.
        let rows = (area.top..=area.bottom).map(|y| y * N + area.left..=y * N + area.right);
        for row in rows.clone() {
            for cell in &mut self.cells[row] {
                cell.pollution = 0.;
            }
        }
        let mut source = |p: Vec2, r: f32, amount: f32| {
            let controls = city.districts.rules(city.districts.at(p)).clean_air;
            let amount = if controls { amount * 0.55 } else { amount };
            disc_in(downwind(p, r), r, area, |i, f| {
                self.cells[i].pollution += amount * f * f * f
            });
        };
        for &(kind, pos) in &self.emitters {
            if let Some((r, amount)) = kind.smoke() {
                source(pos, r, amount);
            }
        }
        let industry = if city.council.runs(crate::council::Act::CleanIndustry) {
            0.7
        } else {
            1.
        };
        for lot in &city.lots {
            if lot.stage == 0 {
                continue;
            }
            let stage = lot.stage as f32;
            match lot.zone {
                Zone::Industry => source(
                    lot.parcel.pos,
                    industrial_radius(lot.stage),
                    (0.052 + 0.024 * stage) * industry,
                ),
                Zone::Farm => source(lot.parcel.pos, FARM_RADIUS, 0.028 * stage),
                _ => {}
            }
        }
        for row in rows {
            for c in &mut self.cells[row] {
                c.pollution = 1. - 1. / (1. + c.pollution);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kernels_decay_and_park_cannot_mask_source_pollution() {
        let mut cells = vec![Cell::default(); N * N];
        let p = center(index(Vec2::ZERO));
        disc(p, 256., |i, f| cells[i].pollution = f * f);
        let clean = cells[index(p + vec2(260., 0.))];
        let middle = cells[index(p + vec2(124., 0.))];
        let mut source = cells[index(p)];
        assert_eq!(clean.pollution, 0.);
        assert!(source.pollution > middle.pollution && middle.pollution > 0.);
        source.coverage[4] = 1.;
        assert!(clean.value([1.; 3], 0.2, 0.) > source.value([1.; 3], 0.2, 0.));
    }

    #[test]
    fn rebuilding_changed_plumes_matches_the_whole_map() {
        use crate::city::Parcel;

        let mut city = City::empty(1764);
        let corner = vec2(HALF - 55., -HALF + 60.);
        for (zone, pos) in [
            (Zone::Industry, Vec2::ZERO),
            (Zone::Farm, vec2(96., -32.)),
            (Zone::Industry, corner),
        ] {
            let parcel = Parcel {
                pos,
                front: pos + Vec2::Y * 20.,
                size: vec2(30., 28.),
                yaw: 0.,
            };
            city.lots.push(Lot::new(parcel, zone, 3, city.seed));
        }
        let new = || Fields {
            cells: vec![Cell::default(); N * N],
            waterfront: Vec::new(),
            emitters: vec![(Service::Power, vec2(-130., 12.)), (Service::Waste, corner)],
        };
        let (mut live, mut full) = (new(), new());
        live.pollution(&city);
        for stages in [
            [1, 1, 0],
            [2, 1, 0],
            [3, 2, 0],
            [3, 2, 3],
            [0, 2, 3],
            [0, 0, 0],
        ] {
            let mut changes = Emissions::default();
            for (lot, stage) in city.lots.iter_mut().zip(stages) {
                let previous = lot.stage;
                if stage != previous {
                    lot.stage = stage;
                    changes.changed(lot, previous);
                }
            }
            live.update_pollution(&city, changes);
            full.pollution(&city);
            assert!(live.cells == full.cells, "stages {stages:?}");
        }
    }
}
