//! Owners of small neighbouring plots sell up together once the street is
//! zoned for something bigger. The two plots become one building site.
use super::{plots, *};
use std::collections::HashMap;

/// Sites started in one month. A street changes building by building.
const MONTHLY: usize = 6;

impl City {
    /// Join pairs of small plots whose owners are ready to rebuild. Returns
    /// the number of new building sites.
    pub(crate) fn join_plots(&mut self, ready: impl Fn(usize) -> bool) -> usize {
        let small = |l: &Lot| {
            l.zone != Zone::Farm
                && l.tenants() == 0
                && l.density > 1
                && l.stage <= 1
                && l.parcel.size.x < plots::least(l.zone, l.density) - 1.5
        };
        let cell = |p: Vec2| ((p.x / 24.).floor() as i32, (p.y / 24.).floor() as i32);
        let mut index: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, lot) in self.lots.iter().enumerate().filter(|(_, l)| small(l)) {
            index.entry(cell(lot.parcel.pos)).or_default().push(i);
        }
        let mut taken = std::collections::HashSet::new();
        let mut pairs = Vec::new();
        for (i, lot) in self.lots.iter().enumerate() {
            if pairs.len() == MONTHLY {
                break;
            }
            if !small(lot) || lot.stage == 0 || taken.contains(&i) || !ready(i) {
                continue;
            }
            let (x, z) = cell(lot.parcel.pos);
            let next = (-2..=2)
                .flat_map(|a| (-2..=2).map(move |b| (x + a, z + b)))
                .filter_map(|c| index.get(&c))
                .flatten()
                .copied()
                .find(|&j| {
                    let other = &self.lots[j];
                    j != i
                        && !taken.contains(&j)
                        && other.zone == lot.zone
                        && other.density == lot.density
                        && [1., -1.]
                            .into_iter()
                            .any(|side| plots::joined(lot.parcel, other.parcel, side))
                });
            if let Some(j) = next {
                taken.extend([i, j]);
                pairs.push((i, j));
            }
        }
        let mut gone = Vec::new();
        for &(i, j) in &pairs {
            let (a, b) = (&self.lots[i], &self.lots[j]);
            let (p, q) = (a.parcel, b.parcel);
            // Weigh by width, so that the outer edges stay where they were.
            let width = p.size.x + q.size.x + plots::GAP;
            let u = p.along() * (q.pos - p.pos).dot(p.along()).signum();
            let shift = u * ((width - p.size.x) * 0.5);
            let parcel = Parcel {
                pos: p.pos + shift,
                front: p.front + shift,
                size: vec2(width, p.size.y),
                yaw: p.yaw,
            };
            let mut lot = Lot::new(parcel, a.zone, a.density, self.seed);
            lot.stage = 2;
            lot.wealth = a.wealth.max(b.wealth);
            let residents = (a.occupied + b.occupied).max(1);
            lot.skill = ((a.occupied * u32::from(a.skill) + b.occupied * u32::from(b.skill))
                / residents) as u8;
            lot.occupied = (a.occupied + b.occupied).min(lot.capacity());
            self.lots[i] = lot;
            gone.push(j);
        }
        gone.sort_unstable();
        for &j in gone.iter().rev() {
            self.lots.swap_remove(j);
        }
        pairs.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{land::DEFAULT_SEED, road::Stroke};

    #[test]
    fn small_homes_zoned_up_become_wider_buildings_on_the_same_ground() {
        let land = Land::generate(DEFAULT_SEED);
        let mut city = City::empty(land.seed);
        let (a, b) = (vec2(-512., -400.), vec2(-128., -400.));
        city.roads.build(
            &crate::road::paths(a, b, Stroke::Line, None),
            RoadKind::Street,
        );
        let brush = Brush {
            a: a - 60.,
            b: b + 60.,
        };
        city.zone(&land, brush, Zone::Housing, 1).unwrap();
        for lot in &mut city.lots {
            lot.stage = 1;
            lot.occupied = 2;
        }
        assert_eq!(city.join_plots(|_| true), 0, "low density keeps its homes");
        city.zone(&land, brush, Zone::Housing, 3).unwrap();
        let area = |city: &City| -> f32 {
            city.lots
                .iter()
                .map(|l| (l.parcel.size.x + plots::GAP) * l.parcel.size.y)
                .sum()
        };
        let (count, before) = (city.lots.len(), area(&city));
        assert_eq!(city.join_plots(|_| false), 0);
        let joined = city.join_plots(|_| true);
        assert_eq!(joined, MONTHLY);
        assert_eq!(city.lots.len(), count - joined);
        assert!((area(&city) - before).abs() < 0.5);
        assert_eq!(city.lots.iter().filter(|l| l.stage == 2).count(), joined);
        for (i, a) in city.lots.iter().enumerate() {
            assert!(city.lots[..i].iter().all(|b| !a.parcel.overlaps(b.parcel)));
            assert!(a.parcel.buildable(&land));
        }
        while city.join_plots(|_| true) > 0 {}
        let wide = city.lots.iter().filter(|l| l.stage == 2);
        assert!(wide.clone().count() > MONTHLY);
        assert!(wide.clone().all(|l| l.parcel.size.x > 23.));
        assert!(wide.clone().all(|l| l.occupied == 4));
    }
}
