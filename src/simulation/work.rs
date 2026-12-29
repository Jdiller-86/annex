//! Opportunities the household can actually reach. Match residents and
//! employers on the same connected streets, then count how many additional
//! matches a connection could make. Do not count a citywide lack of jobs
//! or workers twice. District travel times reuse the traffic gradients.
use super::Access;
use crate::city::Zone;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MarketArea {
    pub residents: u32,
    pub jobs: u32,
}

impl MarketArea {
    pub fn workers(self) -> u32 {
        // Same participation ratio (one worker per 1.92 residents) as RCI.
        ((u64::from(self.residents) * 100 + 96) / 192) as u32
    }

    fn surplus(self, housing: bool) -> u32 {
        let (workers, jobs) = (self.workers(), self.jobs);
        if housing {
            workers.saturating_sub(jobs)
        } else {
            jobs.saturating_sub(workers)
        }
    }
}

#[derive(Default)]
pub(crate) struct Labour {
    pub areas: Vec<MarketArea>,
    pub nearby: Vec<u32>,
    pub separated: u32,
    surplus: [u32; 2],
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Work {
    /// Positions at districts with a hub within five free-flow road minutes.
    pub nearby: u32,
    /// Share of this side of the market lost to a broken road connection.
    pub separated: f32,
    /// Shortfall in local choices for households with longer journeys.
    pub distance: f32,
    /// Citywide demand can also leave part of this network looking for
    /// workers or for jobs even after every possible connection is built.
    pub short: bool,
}

impl Labour {
    pub fn begin(&mut self, components: usize, nodes: usize) {
        self.areas.clear();
        self.areas.resize(components, Default::default());
        self.nearby.clear();
        self.nearby.resize(nodes, 0);
    }

    pub fn balance(&mut self) {
        self.surplus = [0; 2];
        for &area in &self.areas {
            self.surplus[0] += area.surplus(true);
            self.surplus[1] += area.surplus(false);
        }
        self.separated = self.surplus[0].min(self.surplus[1]);
    }

    pub fn reach(&self, link: Access, zone: Zone) -> Work {
        let area = self.areas[link.component];
        let housing = zone == Zone::Housing;
        let pool = if housing { area.workers() } else { area.jobs };
        // Allocate the unmatched part proportionally across competing
        // networks. A handful of isolated settlers can still get started.
        let separated = if self.separated == 0 {
            0.
        } else {
            let fraction = self.separated as f32 / self.surplus[usize::from(!housing)] as f32;
            fraction * area.surplus(housing) as f32 / pool.max(60) as f32
        };
        let nearby = self.nearby[link.node];
        // Only the commute to an existing job centre counts as distance.
        // Lack of jobs is already represented by demand and local matching.
        let target = (area.workers() / 3).min(area.jobs).min(400);
        let distance = if housing && target > 0 {
            target.saturating_sub(nearby) as f32 / target.max(100) as f32
        } else {
            0.
        };
        Work {
            nearby,
            separated,
            distance,
            short: area.surplus(housing) > pool / 3,
        }
    }
}

impl Work {
    pub fn held_back(self) -> bool {
        self.separated > 0.35
    }
    pub fn limited(self) -> bool {
        self.short || self.distance > 0.5 || self.separated > 0.05
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn link(k: usize) -> Access {
        Access {
            node: k,
            edge: k,
            component: k,
        }
    }

    #[test]
    fn a_link_matches_workers_but_fast_service_is_needed_for_a_short_trip() {
        use crate::{
            city::{City, Lot, Parcel},
            road::RoadKind,
            simulation::Network,
        };
        use glam::{Vec2, vec2};
        let mut city = City::empty(1764);
        let a = Vec2::ZERO;
        let b = vec2(3050., 0.);
        city.roads.build(
            &[[a - vec2(48., 0.), a], [b, b + vec2(48., 0.)]],
            RoadKind::Street,
        );
        for (front, zone, people) in [(a, Zone::Housing, 960), (b, Zone::Commerce, 500)] {
            let parcel = Parcel {
                front,
                pos: front + vec2(0., 20.),
                size: vec2(32., 28.),
                yaw: 0.,
            };
            let mut lot = Lot::new(parcel, zone, 3, city.seed);
            lot.occupied = people;
            lot.stage = 3;
            city.lots.push(lot);
        }
        let mut net = Network::new(&city);
        net.assign(&city);
        let report = |n: &Network| n.work.reach(n.lots[0].unwrap(), Zone::Housing);
        assert_eq!(net.work.separated, 500);
        assert!(report(&net).held_back());
        assert_eq!(report(&net).nearby, 0);
        let old = city.clone();
        city.roads.build(&[[a, b]], RoadKind::Street);
        net = net.after_edit(&city, &old);
        net.assign(&city);
        assert_eq!(net.work.separated, 0);
        assert_eq!(report(&net).nearby, 0);
        assert!(report(&net).limited() && !report(&net).held_back());
        let slow = city.clone();
        city.roads
            .edges
            .iter_mut()
            .skip(2)
            .for_each(|edge| edge.kind = RoadKind::Avenue);
        net = net.after_edit(&city, &slow);
        net.assign(&city);
        assert_eq!(report(&net).nearby, 500);
        assert!(!report(&net).limited());
        net = net.after_edit(&old, &city);
        net.assign(&old);
        assert!(report(&net).held_back());
        assert_eq!(net.work.separated, 500);
    }

    #[test]
    fn lost_matches_exclude_citywide_unemployment_and_hiring_gaps() {
        let mut labour = Labour::default();
        labour.begin(4, 4);
        labour.areas[0] = MarketArea {
            residents: 1920,
            jobs: 200,
        };
        labour.areas[1] = MarketArea {
            residents: 960,
            jobs: 100,
        };
        labour.areas[2] = MarketArea {
            residents: 192,
            jobs: 700,
        };
        labour.balance();
        assert_eq!(labour.separated, 600);
        let first = labour.reach(link(0), Zone::Housing);
        assert!((first.separated - 0.4).abs() < 0.00001);
        assert!(first.held_back());
        assert_eq!(labour.reach(link(0), Zone::Office).separated, 0.);
        assert!((labour.reach(link(2), Zone::Commerce).separated - 6. / 7.).abs() < 0.00001);
        assert_eq!(labour.reach(link(3), Zone::Housing), Work::default());
        labour.areas[2].jobs = 50;
        labour.balance();
        assert_eq!(labour.separated, 0);
        assert_eq!(labour.reach(link(0), Zone::Housing).separated, 0.);
    }
}
