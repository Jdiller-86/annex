//! Compare actual future settlements with today's quote. Only the explicit
//! request for an outlook runs these copies of the simulation. They own no
//! scene, history of edits, saves, input, sound or real money.
use super::*;
use std::sync::{Arc, OnceLock};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Quarter {
    pub net: [i64; 3],
    pub grants: i64,
    pub relief: bool,
    pub lowest_cash: i64,
    pub closing_cash: i64,
    pub residents: u32,
    pub jobs: u32,
    /// Most affected plots at a single settlement, per utility.
    pub shortages: [usize; 3],
    /// Minimum funding to cover all three observed statements if possible.
    pub need_funding: [Option<u8>; 3],
}

impl Quarter {
    pub fn total(self) -> i64 {
        self.net.into_iter().sum()
    }

    fn simulate(mut city: City, land: &Land, cancelled: impl Fn() -> bool) -> Option<Self> {
        let mut sim = Simulation::new(&city, land);
        let mut result = Self {
            lowest_cash: city.cash,
            ..Self::default()
        };
        for net in &mut result.net {
            loop {
                if cancelled() {
                    return None;
                }
                sim.step(&mut city);
                if city.joins_due()
                    && let Some(old) = sim.combine(&mut city)
                {
                    sim.edit(&city, &old, land);
                }
                if city.tick.is_multiple_of(10) {
                    let before = city.cash;
                    let (_, relief) = city.credit_progress(sim.stats.population());
                    result.grants += city.cash - before;
                    result.relief |= relief;
                    result.lowest_cash = result.lowest_cash.min(city.cash);
                }
                if city.tick.is_multiple_of(MONTH) {
                    *net = sim.settled.unwrap().net();
                    for (k, (peak, now)) in
                        result.shortages.iter_mut().zip(sim.stats.unmet).enumerate()
                    {
                        if now > 0 {
                            let rate = sim.restore_supply(&city, k).map(|v| v.percent);
                            let prev = result.need_funding[k];
                            result.need_funding[k] = if *peak == 0 {
                                rate
                            } else {
                                prev.zip(rate).map(|(a, b)| a.max(b))
                            };
                        }
                        *peak = (*peak).max(now);
                    }
                    break;
                }
            }
        }
        result.closing_cash = city.cash;
        result.jobs = sim.stats.jobs();
        result.residents = sim.stats.population();
        Some(result)
    }
}

/// First row keeps the current budget. The others use the exact changes in
/// the review. A closed review drops its handle and cancels remaining work.
pub(crate) struct Outlook(Arc<OnceLock<[Option<Quarter>; 4]>>);

impl Outlook {
    pub fn start(city: &City, land: &Arc<Land>, plans: &[Option<Plan>; 3]) -> Self {
        let result = Arc::new(OnceLock::new());
        let sink = Arc::clone(&result);
        let city = city.clone();
        let land = Arc::clone(land);
        let plans = plans.clone();
        // One worker at a time per review. The existing bounded pool handles
        // any travel-time calculations. The render thread never waits here.
        let _ = std::thread::Builder::new()
            .name("Annex budget outlook".into())
            .spawn(move || {
                let cancelled = || Arc::strong_count(&sink) == 1;
                let mut rows = [None; 4];
                for (i, row) in rows.iter_mut().enumerate() {
                    if cancelled() {
                        return;
                    }
                    let mut next = city.clone();
                    if i > 0 {
                        let Some(plan) = &plans[i - 1] else { continue };
                        for action in &plan.changes {
                            next.adopt(action.change).expect("funding or tax rate");
                        }
                    }
                    *row = Quarter::simulate(next, &land, cancelled);
                }
                let _ = sink.set(rows);
            });
        Self(result)
    }

    pub fn rows(&self) -> Option<&[Option<Quarter>; 4]> {
        self.0.get()
    }

    pub fn failed(&self) -> bool {
        Arc::strong_count(&self.0) == 1 && self.rows().is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forecast_matches_three_live_statements_from_mid_month_including_final_loan_payment() {
        let land = Land::generate(crate::land::DEFAULT_SEED);
        let mut city = crate::play::starter(&land).unwrap();
        let mut live = Simulation::new(&city, &land);
        for _ in 0..77 {
            live.step(&mut city);
        }
        city.borrow(0).unwrap();
        city.council.loans[0].left = 2;
        live.council_changed(&city);
        let mut next = city.clone();
        let plans = live.compare_plans(&city);
        for item in &plans[Plan::preferred(&plans).unwrap()]
            .as_ref()
            .unwrap()
            .changes
        {
            next.adopt(item.change).unwrap();
        }
        let quarter = Quarter::simulate(next.clone(), &land, || false).unwrap();
        live.council_changed(&next);
        let mut worst = [0; 3];
        let mut reserve = next.cash;
        let initial = reserve;
        for expected in quarter.net {
            let before = next.cash;
            for _ in 0..(MONTH - next.tick % MONTH) {
                live.step(&mut next);
                if next.joins_due()
                    && let Some(previous) = live.combine(&mut next)
                {
                    live.edit(&next, &previous, &land);
                }
            }
            reserve = reserve.min(next.cash);
            for (peak, now) in worst.iter_mut().zip(live.stats.unmet) {
                *peak = (*peak).max(now);
            }
            assert_eq!(next.cash - before, expected);
        }
        assert!(next.council.loans.is_empty());
        assert_eq!(quarter.shortages, worst);
        assert_eq!(quarter.total(), next.cash - initial);
        assert_eq!(quarter.lowest_cash, reserve);
        assert_eq!(quarter.closing_cash, next.cash);
        assert_eq!(
            (quarter.residents, quarter.jobs),
            (live.stats.population(), live.stats.jobs())
        );
        assert!(Quarter::simulate(next, &land, || true).is_none());
    }
}
