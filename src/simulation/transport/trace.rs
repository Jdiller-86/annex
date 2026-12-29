//! Route query for ONE selected link. Reuse the traffic assignment's
//! gradients and split ratios, without storing a path per trip or building.
//! The normal simulation and rendering loop pays nothing for a closed query.
use super::*;

/// Peak-hour vehicle equivalents. Employers share the destination total by
/// job count, since traffic ends at district hubs, not individual driveways.
pub(crate) struct Commutes {
    pub capacity: f32,
    pub commute: f32,
    pub trade: f32,
    pub local: f32,
    pub roads: Vec<f32>,
    pub lots: Vec<f32>,
}

impl Network {
    pub(crate) fn trace(&self, city: &City, selected: usize, border_share: f32) -> Commutes {
        let capacity = Self::peak_capacity(city.roads.edges[selected].kind);
        let trade = capacity * border_share;
        let mut roads = vec![0.; self.load.len()];
        let mut lots = vec![0.; self.lots.len()];
        let mut origin_share = vec![0.; self.origins.len()];
        let mut chance = vec![0.; self.origins.len()];
        let mut flow = vec![0.; self.origins.len()];
        let mut passed = vec![0.; self.origins.len()];
        let cars = vehicle_share(city);
        for route in &self.routes {
            if route.jobs == 0.
                || !route
                    .turns
                    .iter()
                    .any(|turn| turn.edge as usize == selected)
            {
                continue;
            }
            // A turn always moves closer to a hub. Walking backwards gives
            // the fraction of trips at each upstream node that use this link.
            chance.fill(0.);
            for &turn in route.turns.iter().rev() {
                let (from, to, edge) = turn.indices();
                let next = if edge == selected { 1. } else { chance[to] };
                chance[from] += next * turn.share;
            }
            for v in &route.order {
                let n = v.node;
                let attraction = route.jobs / v.denominator;
                origin_share[n] += chance[n] * attraction / self.weight[n];
                flow[n] = self.origins[n] * attraction / self.weight[n];
                passed[n] = 0.;
            }
            let mut total = 0.;
            for &turn in &route.turns {
                let (from, to, edge) = turn.indices();
                let trips = flow[from] * turn.share;
                flow[to] += trips;
                if edge == selected {
                    total += trips;
                    passed[to] += trips;
                    roads[edge] += trips * cars;
                } else {
                    // Add just the selected flow on both sides of the link.
                    // Acyclic gradients prevent the two terms overlapping.
                    let downstream = passed[from] * turn.share;
                    passed[to] += downstream;
                    roads[edge] += (trips * chance[to] + downstream) * cars;
                }
            }
            for &i in &route.employers {
                lots[i] = city.lots[i].occupied as f32 * total / route.jobs * cars;
            }
        }
        for (i, lot) in city.lots.iter().enumerate() {
            if lot.zone == Zone::Housing
                && let Some(link) = self.lots[i]
            {
                lots[i] = departing(lot.occupied, self.transit[i]) * origin_share[link.node] * cars;
            }
        }
        let commute = roads[selected];
        // The remainder is frontage access, deliveries, visitors and buses.
        // Regional traffic is already included in the published link load.
        let local = (self.load[selected] * capacity - trade - commute).max(0.);
        Commutes {
            capacity,
            commute,
            trade,
            local,
            roads,
            lots,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{Lot, Parcel};
    use glam::vec2;

    fn sample_city() -> City {
        let mut city = City::empty(1764);
        let [home, start, left, right, end, work] = [
            vec2(-180., 0.),
            Vec2::ZERO,
            vec2(100., 100.),
            vec2(100., -100.),
            vec2(200., 0.),
            vec2(380., 0.),
        ];
        city.roads.build(
            &[
                [home, start],
                [start, left],
                [start, right],
                [left, end],
                [right, end],
                [end, work],
            ],
            RoadKind::Street,
        );
        for (front, zone, occupied) in [
            (home, Zone::Housing, 250),
            (work, Zone::Commerce, 100),
            (work, Zone::Office, 200),
        ] {
            let parcel = Parcel {
                front,
                pos: front + Vec2::Y * 20.,
                size: vec2(30., 28.),
                yaw: 0.,
            };
            let mut lot = Lot::new(parcel, zone, 3, city.seed);
            lot.stage = 3;
            lot.occupied = occupied;
            city.lots.push(lot);
        }
        city
    }

    #[test]
    fn conditional_flow_traces_only_the_chosen_branch_and_both_ends() {
        let city = sample_city();
        let mut net = Network::new(&city);
        net.assign(&city);
        let query = net.trace(&city, 1, 0.);
        // Half of 90 trips take this arm. The other arm must stay dark.
        assert_eq!(query.roads, [45., 45., 0., 45., 0., 45.]);
        assert_eq!(query.lots, [45., 15., 30.]);
        assert_eq!(query.commute, 45.);
        assert!(query.local < 0.001);
        net.load[0] += 0.15;
        let query = net.trace(&city, 0, 0.15);
        assert_eq!(query.roads, [90., 45., 45., 45., 45., 90.]);
        assert!((query.local - 30.).abs() < 0.001);
        assert!((query.trade - 0.15 * 425.).abs() < 0.001);
        assert_eq!(query.lots, [90., 30., 60.]);
    }

    #[test]
    fn no_employers_leaves_residential_frontage_but_no_route() {
        let mut city = sample_city();
        city.lots.truncate(1);
        let mut net = Network::new(&city);
        net.assign(&city);
        let query = net.trace(&city, 0, 0.);
        assert_eq!(query.commute, 0.);
        assert!((query.local - 30.).abs() < 0.001);
        assert_eq!(query.lots, [0.]);
        assert!(query.roads.iter().all(|&n| n == 0.));
    }
}
