//! Coarse environmental and service maps. The renderer and lot model sample
//! the same cells, so the overlay legend has a physical meaning.
use super::transport::Network;
use crate::{
    city::{City, Service, Zone},
    land::{HALF, SIZE},
};
use glam::{Vec2, vec2};

pub const N: usize = 320;
const SCALE: f32 = SIZE / N as f32;
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub coverage: [f32; 5],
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

pub fn disc(p: Vec2, radius: f32, mut update: impl FnMut(usize, f32)) {
    let lo = index(p - radius);
    let hi = index(p + radius);
    let inv = 1. / (radius * radius);
    for y in lo / N..=hi / N {
        for x in lo % N..=hi % N {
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
        .filter(|(kind, _)| matches!(kind, Service::Power | Service::Waste))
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
        if transit_only {
            for cell in &mut *cells {
                cell.transit = 0.;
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
                    let c = &mut cells[i].coverage[kind.index() - Service::Fire.index()];
                    *c = (*c).max(effect);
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
        if amenities(city, net).ne(amenities(old, prev)) {
            for cell in &mut self.cells {
                cell.coverage = [0.; 5];
                cell.transit = 0.;
            }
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
        if changed || city.districts != old.districts || sources(city).ne(sources(old)) {
            self.pollution(city);
        }
        self.shore(city, Some(old), land);
    }

    pub fn pollution(&mut self, city: &City) {
        for cell in &mut self.cells {
            cell.pollution = 0.;
        }
        let mut source = |p: Vec2, r: f32, amount: f32| {
            let controls = city.districts.rules(city.districts.at(p)).clean_air;
            let amount = if controls { amount * 0.55 } else { amount };
            // A prevailing westerly breeze shifts the footprint slightly east.
            disc(p + vec2(0.14 * r, -0.04 * r), r, |i, f| {
                self.cells[i].pollution += amount * f * f * f
            });
        };
        for &(kind, pos) in &self.emitters {
            match kind {
                Service::Power => source(pos, 365., 0.92),
                Service::Waste => source(pos, 245., 0.66),
                _ => {}
            }
        }
        for lot in &city.lots {
            if lot.stage == 0 {
                continue;
            }
            let stage = lot.stage as f32;
            match lot.zone {
                Zone::Industry => source(lot.parcel.pos, 195. + 22. * stage, 0.052 + 0.024 * stage),
                Zone::Farm => source(lot.parcel.pos, 110., 0.028 * stage),
                _ => {}
            }
        }
        for c in &mut self.cells {
            c.pollution = 1. - 1. / (1. + c.pollution);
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
}
