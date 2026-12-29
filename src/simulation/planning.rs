//! Compare small changes against the current ledger. Re-run after each
//! choice. These are monthly estimates with present occupancy and routes,
//! never guaranteed revenue after households and firms react.
use super::*;
use crate::council::Act;
mod comparison;
pub(crate) use comparison::Plan;
mod outlook;
pub(crate) use outlook::Outlook;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Remedy {
    Funding {
        department: usize,
        percent: u8,
        capacity: u32,
    },
    Rate(usize, u8),
    Retire(usize),
    Suspend(Act),
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Saving {
    pub monthly: i64,
    pub change: Remedy,
}

/// Power is the one output shared across two different departments.
/// Keep its changes by road network when trying two cuts together.
struct Cut {
    saving: Saving,
    power_loss: Vec<u32>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Restoration {
    pub percent: u8,
    pub cost: i64,
    pub capacity: u32,
}

impl Simulation {
    /// Find the smallest funded step that fully serves every connected
    /// network at the observed occupancy. Imports can be repriced and
    /// disconnected buildings need a road, so do not quote either case.
    pub(crate) fn restore_supply(&self, city: &City, dept: usize) -> Option<Restoration> {
        let now = city.council.funding[dept];
        if self.stats.unmet[dept] == 0
            || now >= 150
            || self.stats.disconnected > 0
            || self.region.borders.iter().any(|b| b.report.units > 0)
        {
            return None;
        }
        let mut proposal = city.council.clone();
        let mut delta = vec![0; self.areas.len()];
        let sites: Vec<_> = city
            .sites
            .iter()
            .zip(&self.network.sites)
            .filter(|(site, _)| site.kind.family().index() == dept)
            .map(|(s, a)| {
                (
                    s.kind,
                    a.map(|v| v.component),
                    city.council.yield_for(s.kind)[dept],
                )
            })
            .collect();
        for step in (now + 5..155).step_by(5) {
            let percent = step.min(150);
            proposal.funding[dept] = percent;
            delta.fill(0);
            let mut cost = 0;
            for &(kind, area, before) in &sites {
                cost += proposal.upkeep(kind);
                if let Some(i) = area {
                    delta[i] += proposal.yield_for(kind)[dept] - before;
                }
            }
            if self.areas.iter().zip(&delta).all(|((area, _), gain)| {
                area.capacity[dept] as u32 + gain >= area.demand_units(dept)
            }) {
                return Some(Restoration {
                    percent,
                    cost: cost - self.stats.departmental[dept],
                    capacity: self.stats.supply.capacity[dept] as u32 + delta.iter().sum::<u32>(),
                });
            }
        }
        None
    }

    /// A department may serve several isolated networks. Keep a 10% reserve
    /// on *each* of them, without relying on imports or cutting a second
    /// output (waste to energy) below the same reserve.
    fn funding_choices(&self, city: &City, dept: usize) -> Vec<Cut> {
        let s = &self.stats;
        let budget = city.council.funding[dept];
        if budget <= 50 || s.departmental[dept] == 0 {
            return Vec::new();
        }
        let mut proposal = city.council.clone();
        let mut delta = vec![[0u32; 3]; self.areas.len()];
        let mut choices = Vec::new();
        for cut in (5..=budget - 50).step_by(5) {
            proposal.funding[dept] = budget - cut;
            delta.fill([0; 3]);
            let mut cost = 0;
            for (site, link) in city.sites.iter().zip(&self.network.sites) {
                if site.kind.family().index() != dept {
                    continue;
                }
                cost += proposal.upkeep(site.kind);
                if let Some(a) = link {
                    let before = city.council.yield_for(site.kind);
                    let after = proposal.yield_for(site.kind);
                    for i in 0..3 {
                        delta[a.component][i] += before[i] - after[i];
                    }
                }
            }
            let safe = delta.iter().zip(&self.areas).all(|(lost, (area, _))| {
                (0..3).all(|i| {
                    lost[i] == 0
                        || (area.capacity[i] - lost[i] as f32) >= area.demand_units(i) as f32 * 1.1
                })
            });
            if !safe {
                break;
            }
            let monthly = s.departmental[dept] - cost;
            if monthly > 0 {
                let saving = Saving {
                    monthly,
                    change: Remedy::Funding {
                        department: dept,
                        percent: budget - cut,
                        capacity: (s.supply.capacity[dept] as u32)
                            .saturating_sub(delta.iter().map(|v| v[dept]).sum::<u32>()),
                    },
                };
                choices.push(Cut {
                    saving,
                    power_loss: delta.iter().map(|d| d[0]).collect(),
                });
                // If the deficit is small, keep as much output as possible.
                if monthly >= -s.ledger.net() {
                    break;
                }
            }
        }
        choices
    }

    fn rate_choices(&self, city: &City, i: usize) -> Vec<Saving> {
        let s = &self.stats;
        let base = city.base_rate(i);
        let limit = 11u8.saturating_sub(base).min(2);
        let mut choices = Vec::new();
        for increase in 1..=limit {
            let monthly = s.tax_yield(city, i, increase as i8) - s.ledger.receipts[i];
            if monthly <= 0 {
                continue;
            }
            let next = base + increase;
            // Avoid further depressing a sector with few interested tenants.
            if next > 9 && s.market.bids[i].iter().all(|&b| b < -0.15) {
                break;
            }
            choices.push(Saving {
                monthly,
                change: Remedy::Rate(i, next),
            });
            if monthly >= -s.ledger.net() {
                break;
            }
        }
        choices
    }

    pub(crate) fn savings(&self, city: &City) -> Vec<Saving> {
        let mut result = Vec::new();
        let s = &self.stats;
        let gap = -s.ledger.net();
        if gap <= 0 {
            return result;
        }
        // Imported supply is repriced per unit. Avoid promising savings if a
        // change could put a town on a more expensive regional contract.
        if self.region.borders.iter().all(|b| b.report.units == 0) {
            for dept in 0..3 {
                if let Some(cut) = self.funding_choices(city, dept).last() {
                    result.push(cut.saving);
                }
            }
        }
        for &loan in &city.council.loans {
            // Never consume the operating reserve just to improve the books.
            if city.cash - loan.settlement() >= s.ledger.costs() * 2 {
                result.push(Saving {
                    monthly: loan.offer().payment,
                    change: Remedy::Retire(loan.offer as usize),
                });
            }
        }
        if city.council.runs(Act::TourismOffice) && s.visitors == 0 {
            result.push(Saving {
                monthly: Act::TourismOffice.cost(s),
                change: Remedy::Suspend(Act::TourismOffice),
            });
        }
        // Conservative options first. Rank by deficit covered, then give the
        // smallest adjustment capable of closing the gap on its own.
        let rank = |v: &Saving| (v.monthly < gap, v.monthly.abs_diff(gap));
        result.sort_by_key(rank);
        let mut rates: Vec<_> = (0..SECTORS)
            .filter_map(|i| self.rate_choices(city, i).pop())
            .collect();
        rates.sort_by_key(rank);
        result.extend(rates);
        result
    }
}

impl City {
    pub(crate) fn adopt(&mut self, change: Remedy) -> Result<(), &'static str> {
        match change {
            Remedy::Retire(i) => return self.repay(i),
            Remedy::Rate(i, rate) => *self.base_rate_mut(i) = rate,
            Remedy::Funding {
                department,
                percent,
                ..
            } => self.council.funding[department] = percent,
            Remedy::Suspend(act) => self.council.acts.retain(|&a| a != act),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restoring_supply_uses_the_lowest_sufficient_step_and_the_actual_bill() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let mut city = crate::play::starter(&land).unwrap();
        city.council.funding[0] = 50;
        let mut live = Simulation::new(&city, &land);
        for _ in 0..MONTH {
            live.step(&mut city);
        }
        let budget = live.stats.ledger.net();
        let repair = live.restore_supply(&city, 0).expect("electricity shortage");
        let mut restored = city.clone();
        restored.council.funding[0] = repair.percent;
        live.council_changed(&restored);
        assert_eq!(live.stats.ledger.net(), budget - repair.cost);
        assert_eq!(live.stats.unmet[0], 0);
        assert_eq!(live.stats.supply.capacity[0] as u32, repair.capacity);
        assert!(live.restore_supply(&restored, 0).is_none());
        restored.council.funding[0] -= 5;
        live.council_changed(&restored);
        assert!(live.areas.iter().any(|(a, _)| a.capacity[0] < a.demand[0]));
    }

    #[test]
    fn each_recommendation_matches_the_actual_next_budget_and_preserves_supply() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let mut city = crate::play::starter(&land).unwrap();
        city.borrow(0).unwrap();
        city.council.toggle(Act::TourismOffice);
        let sim = Simulation::new(&city, &land);
        let list = sim.savings(&city);
        assert!(list.iter().any(|v| matches!(v.change, Remedy::Rate(_, _))));
        assert!(
            list.iter()
                .any(|v| matches!(v.change, Remedy::Funding { .. }))
        );
        for Saving { monthly, change } in list {
            let mut next = city.clone();
            next.adopt(change).unwrap();
            let other = Simulation::new(&next, &land);
            assert_eq!(
                other.stats.ledger.net() - sim.stats.ledger.net(),
                monthly,
                "{change:?}"
            );
            match change {
                Remedy::Funding {
                    department,
                    capacity,
                    ..
                } => assert_eq!(capacity, other.stats.supply.capacity[department] as u32),
                Remedy::Rate(i, rate) => assert_eq!(
                    economy::Market::after_rate(&sim.stats, &city, i, rate),
                    other.stats.market
                ),
                _ => {}
            }
            assert_eq!(other.stats.unmet, sim.stats.unmet);
            assert!(monthly > 0);
        }
        let mut empty = City::empty(land.seed);
        empty.borrow(0).unwrap();
        let result = Simulation::new(&empty, &land).savings(&empty);
        assert!(
            !result
                .iter()
                .any(|v| matches!(v.change, Remedy::Rate(_, _)))
        );
    }
}
