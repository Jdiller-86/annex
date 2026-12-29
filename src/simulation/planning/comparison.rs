//! Compare three budget strategies at constant occupancy. This runs on
//! request, while the modal has the clock stopped. No simulation is cloned.
use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Plan {
    pub changes: Vec<Saving>,
    pub balance: i64,
    strain: i32,
}

impl Plan {
    pub(crate) fn preferred(options: &[Option<Self>; 3]) -> Option<usize> {
        options
            .iter()
            .enumerate()
            .filter_map(|(i, option)| option.as_ref().map(|p| (i, p)))
            .min_by_key(|(_, p)| score(p.balance, p.strain))
            .map(|(i, _)| i)
    }
}

fn score(balance: i64, strain: i32) -> Score {
    ((-balance).max(0), strain, balance.max(0))
}

type Score = (i64, i32, i64);
#[derive(Default)]
struct Candidate {
    chosen: Option<(Score, Plan)>,
}

impl Candidate {
    fn consider(&mut self, balance: i64, strain: i32, cuts: [Option<&Cut>; 3], rates: &[Saving]) {
        // Close as much of the gap as possible, then prefer modest changes,
        // then minimise unnecessary surpluses. No borrowing or reserve use.
        let score = score(balance, strain);
        if self.chosen.as_ref().is_some_and(|(best, _)| *best <= score) {
            return;
        }
        let mut changes: Vec<_> = cuts.into_iter().flatten().map(|c| c.saving).collect();
        if let Some(waste) = cuts[2] {
            for action in &mut changes {
                if let Remedy::Funding {
                    department: 0,
                    ref mut capacity,
                    ..
                } = action.change
                {
                    *capacity = capacity.saturating_sub(waste.power_loss.iter().sum());
                }
            }
        }
        changes.extend_from_slice(rates);
        self.chosen = Some((
            score,
            Plan {
                changes,
                balance,
                strain,
            },
        ));
    }
}

impl Simulation {
    /// The power plant and incinerator can each leave a safe margin in
    /// isolation but draw on the *same* reserve. Check their combined effect.
    fn safe_pair(&self, power: Option<&Cut>, waste: Option<&Cut>) -> bool {
        let (Some(a), Some(b)) = (power, waste) else {
            return true;
        };
        self.areas.iter().enumerate().all(|(i, (s, _))| {
            let lost = a.power_loss[i] + b.power_loss[i];
            lost == 0 || s.capacity[0] - lost as f32 >= 1.1 * s.demand_units(0) as f32
        })
    }

    /// Hold taxes, mix both levers, or hold department funding.
    pub(crate) fn compare_plans(&self, city: &City) -> [Option<Plan>; 3] {
        let net = self.stats.ledger.net();
        if net >= 0 {
            return [None, None, None];
        }
        let imports = self.region.borders.iter().any(|b| b.report.units > 0);
        let cuts: [_; 3] = std::array::from_fn(|dept| {
            if imports {
                Vec::new()
            } else {
                self.funding_choices(city, dept)
            }
        });
        let mut taxes = vec![(0i64, 0, Vec::<Saving>::new())];
        // At most three choices per sector: leave alone, +1 or +2.
        for i in 0..SECTORS {
            let n = taxes.len();
            for rate in self.rate_choices(city, i) {
                let Remedy::Rate(_, base) = rate.change else {
                    unreachable!()
                };
                let steps = i32::from(base - city.base_rate(i));
                // Keep tenants in a weak market. Every ten points of negative
                // demand after a rise add another step to its penalty.
                let market = Market::after_rate(&self.stats, city, i, base);
                let zone = [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Office][i];
                let risk = (-10. * market.pressure(zone)).max(0.).round() as i32;
                for j in 0..n {
                    let (income, score, chosen) = &taxes[j];
                    let mut changes = chosen.clone();
                    changes.push(rate);
                    // In a mixed plan one point of tax carries the same
                    // weight as three five-point funding steps.
                    taxes.push((
                        income + rate.monthly,
                        score + (3 * steps + risk).pow(2),
                        changes,
                    ));
                }
            }
        }
        let mut best: [Candidate; 3] = Default::default();
        let choices = |i: usize| std::iter::once(None).chain(cuts[i].iter().map(Some));
        for power in choices(0) {
            for waste in choices(2) {
                if !self.safe_pair(power, waste) {
                    continue;
                }
                for water in choices(1) {
                    let picked = [power, water, waste];
                    let mut decline = 0;
                    let mut saved = 0;
                    for c in picked.iter().flatten() {
                        if let Remedy::Funding {
                            department,
                            percent,
                            ..
                        } = c.saving.change
                        {
                            let steps = (city.council.funding[department] - percent) / 5;
                            decline += i32::from(steps).pow(2);
                            saved += c.saving.monthly;
                        }
                    }
                    for (income, pressure, changes) in &taxes {
                        let slot = match (saved > 0, *income > 0) {
                            (true, false) => 0,
                            // Never tack on a token cut or rate rise just to
                            // fill the mixed column. Either side on its own
                            // would already cover the shortfall.
                            (true, true) if net + saved >= 0 || net + income >= 0 => continue,
                            (true, true) => 1,
                            (false, true) => 2,
                            (false, false) => continue,
                        };
                        best[slot].consider(
                            net + saved + income,
                            decline + pressure,
                            picked,
                            changes,
                        );
                    }
                }
            }
        }
        best.map(|c| c.chosen.map(|(_, p)| p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comparing_does_not_spend_and_every_quote_matches_its_combined_ledger() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let city = crate::play::starter(&land).unwrap();
        let sim = Simulation::new(&city, &land);
        let net = sim.stats.ledger.net();
        assert!(net < 0);
        let plans = sim.compare_plans(&city).map(Option::unwrap);
        assert!(plans[0].balance < 0 && plans[1].balance >= 0);
        assert!(
            plans[0]
                .changes
                .iter()
                .all(|s| matches!(s.change, Remedy::Funding { .. }))
        );
        assert!(
            plans[2]
                .changes
                .iter()
                .all(|s| matches!(s.change, Remedy::Rate(..)))
        );
        for plan in plans {
            let mut next = city.clone();
            for item in plan.changes {
                next.adopt(item.change).unwrap();
            }
            let after = Simulation::new(&next, &land);
            assert_eq!(after.stats.ledger.net(), plan.balance);
            assert_eq!(after.stats.unmet, sim.stats.unmet);
            assert_eq!(next.cash, city.cash);
        }
        assert_eq!(sim.stats.ledger.net(), net);
    }
    #[test]
    fn mixed_plans_have_no_redundant_changes_even_when_a_rate_alone_would_cover_the_gap() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let city = crate::play::starter(&land).unwrap();
        let mut sim = Simulation::new(&city, &land);
        for gap in [1, 35, 50, 140, 185, 280, 417, 799, 830, 879, 1025] {
            sim.stats.ledger.roads += sim.stats.ledger.net() + gap;
            let options = sim.compare_plans(&city);
            let best = options[Plan::preferred(&options).unwrap()]
                .as_ref()
                .unwrap();
            for plan in options.iter().flatten() {
                assert!(best.balance.min(0) >= plan.balance.min(0));
                for change in &plan.changes {
                    assert!(plan.balance - change.monthly < 0, "gap {gap}, {plan:?}");
                }
            }
            if gap == 1 {
                assert!(options[1].is_none());
                assert_eq!(Plan::preferred(&options), Some(0));
            }
        }
    }

    #[test]
    fn shared_reserve_is_not_spent_twice() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let mut city = crate::play::starter(&land).unwrap();
        let mut sim = Simulation::new(&city, &land);
        let cut = |lost| Cut {
            saving: Saving {
                monthly: 1,
                change: Remedy::Rate(0, 9),
            },
            power_loss: vec![lost; sim.areas.len()],
        };
        let a = cut(1000);
        let b = cut(1000);
        let area = &mut sim.areas[0].0;
        let reserve = area.demand_units(0) as f32 * 1.1;
        area.capacity[0] = reserve + 1500.;
        assert!(sim.safe_pair(Some(&a), None));
        assert!(sim.safe_pair(None, Some(&b)));
        assert!(!sim.safe_pair(Some(&a), Some(&b)));
        city.council.funding[0] = 50;
        assert!(sim.funding_choices(&city, 0).is_empty());
    }
}
