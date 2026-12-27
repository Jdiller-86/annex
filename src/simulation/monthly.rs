//! A bounded, read-only series of actual settlements. Nothing in the
//! simulation uses the history to calculate the next month's outcome.
use super::{MONTH, Simulation};
use crate::city::City;
use serde::{Deserialize, Serialize};

pub const KEEP: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Month {
    pub residents: u32,
    pub jobs: u32,
    pub revenue: i64,
    pub costs: i64,
    pub congested: u32,
    pub riders: u32,
    pub rates: [u8; 3],
    pub demand: [i8; 3],
}

impl Month {
    pub fn net(self) -> i64 {
        self.revenue - self.costs
    }

    pub fn valid(self) -> bool {
        (0..=1_000_000_000_000_000).contains(&self.revenue)
            && (0..=1_000_000_000_000_000).contains(&self.costs)
            && self.congested <= 131_072
            && self.rates.into_iter().all(|v| v <= 20)
            && self.demand.into_iter().all(|v| (-100..=100).contains(&v))
    }
}

impl City {
    pub fn valid_months(&self) -> bool {
        self.months.len() <= KEEP
            && self.months.len() as u64 <= self.tick / MONTH
            && self.months.iter().all(|v| v.valid())
    }

    pub(super) fn close_month(&mut self, sim: &Simulation) {
        let s = &sim.stats;
        let network = &sim.network;
        let month = Month {
            residents: s.population(),
            jobs: s.jobs(),
            revenue: s.ledger.revenue(),
            costs: s.ledger.costs(),
            congested: network.load.iter().filter(|&&v| v > 1.).count() as u32,
            riders: network
                .lines
                .runs
                .iter()
                .map(|run| run.riders)
                .sum::<f32>()
                .round() as u32,
            rates: self.taxes,
            demand: s.rci.map(|v| (v * 100.).round() as i8),
        };
        debug_assert!(month.valid());
        self.cash += month.net();
        // At 24 records a contiguous array keeps charting straightforward
        // and shifts less than 1 KiB once per game month.
        if self.months.len() == KEEP {
            self.months.remove(0);
        }
        self.months.push(month);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        land::{DEFAULT_SEED, Land},
        play::Start,
    };

    #[test]
    fn settlements_are_consecutive_independent_of_the_live_preview() {
        let land = Land::generate(DEFAULT_SEED);
        let mut city = Start::Town.build(&land).unwrap();
        let mut sim = Simulation::new(&city, &land);
        for month in 0..KEEP + 8 {
            city.taxes[0] = 7 + (month % 7) as u8;
            let cash = city.cash;
            let prev = city.months.clone();
            sim.refresh(&city);
            for _ in 1..MONTH {
                sim.step(&mut city);
            }
            assert_eq!(city.months, prev);
            sim.step(&mut city);
            assert!(city.valid_months());
            let last = city.months.last().unwrap();
            assert_eq!(last.net(), city.cash - cash);
            assert_eq!(last.net(), sim.settled.unwrap().net());
            assert_eq!(last.residents, sim.stats.population());
            assert_eq!(last.rates, city.taxes);
            assert_eq!(
                &city.months[..city.months.len() - 1],
                &prev[usize::from(prev.len() == KEEP)..]
            );
        }
        assert_eq!(city.months.len(), KEEP);
        assert_eq!(city.months[0].rates[0], 8);
        let raw = serde_json::to_vec(&city).unwrap();
        let loaded: City = serde_json::from_slice(&raw).unwrap();
        assert_eq!(city.months, loaded.months);
        let mut copy = loaded;
        copy.months[4].costs = i64::MIN;
        assert!(!copy.valid_months());
    }
}
