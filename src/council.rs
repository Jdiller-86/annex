//! What the council decides for the whole city: how well each department is
//! funded, who pays which tax rate, which programmes run and what is owed.
//! Everything starts at its ordinary value, and an ordinary council leaves no
//! trace in a save.
use crate::{
    city::{City, Zone},
    simulation::Stats,
};
use serde::{Deserialize, Serialize};

/// Homes, shops, industry with farms, and offices.
pub const SECTORS: usize = 4;
pub const SECTOR_NAMES: [&str; SECTORS] = ["Homes", "Shops", "Industry", "Offices"];
pub const CLASSES: [&str; 3] = ["Modest", "Middle", "Wealthy"];
/// Departments with a budget of their own. Transit lines set their own
/// timetable instead.
pub const DEPARTMENTS: [&str; 8] = [
    "Electricity",
    "Water",
    "Waste",
    "Fire service",
    "Police",
    "Health",
    "Education",
    "Parks and culture",
];
pub const FUNDING: std::ops::RangeInclusive<u8> = 50..=150;
pub const TOP_RATE: u8 = 20;
pub const SHADE: i8 = 4;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Council {
    /// Base rate for offices. The other three sectors predate the council.
    pub offices: u8,
    /// Points added to a sector's rate for each class of building.
    pub shades: [[i8; 3]; SECTORS],
    /// Percent of the ordinary budget.
    pub funding: [u8; 8],
    pub acts: Vec<Act>,
    pub loans: Vec<Loan>,
}

impl Default for Council {
    fn default() -> Self {
        Self {
            offices: 9,
            shades: [[0; 3]; SECTORS],
            funding: [100; 8],
            acts: vec![],
            loans: vec![],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    SmokeAlarms,
    NeighbourhoodWatch,
    HealthCampaign,
    ReadingProgramme,
    Recycling,
    EnergySaving,
    WaterMeters,
    CarSharing,
    QuietHours,
    CleanIndustry,
    BusinessSupport,
    TourismOffice,
}
pub const ACTS: [Act; 12] = [
    Act::SmokeAlarms,
    Act::NeighbourhoodWatch,
    Act::HealthCampaign,
    Act::ReadingProgramme,
    Act::Recycling,
    Act::EnergySaving,
    Act::WaterMeters,
    Act::CarSharing,
    Act::QuietHours,
    Act::CleanIndustry,
    Act::BusinessSupport,
    Act::TourismOffice,
];

impl Act {
    pub fn name(self) -> &'static str {
        match self {
            Self::SmokeAlarms => "Free smoke alarms",
            Self::NeighbourhoodWatch => "Neighbourhood watch",
            Self::HealthCampaign => "Health campaign",
            Self::ReadingProgramme => "Reading programme",
            Self::Recycling => "Doorstep recycling",
            Self::EnergySaving => "Energy saving",
            Self::WaterMeters => "Water meters",
            Self::CarSharing => "Car sharing",
            Self::QuietHours => "Quiet hours",
            Self::CleanIndustry => "Clean industry",
            Self::BusinessSupport => "Business support",
            Self::TourismOffice => "Tourism office",
        }
    }
    pub fn effect(self) -> &'static str {
        match self {
            Self::SmokeAlarms => "Homes are safer even far from a fire station.",
            Self::NeighbourhoodWatch => "A quarter less crime everywhere.",
            Self::HealthCampaign => "Better health in every home.",
            Self::ReadingProgramme => "Residents learn more at every school.",
            Self::Recycling => "20% less waste to collect.",
            Self::EnergySaving => "12% less electricity used.",
            Self::WaterMeters => "12% less water used.",
            Self::CarSharing => "8% fewer cars on every road.",
            Self::QuietHours => "Roads and works are 30% quieter. Shops lose a little trade.",
            Self::CleanIndustry => "Factories give off 30% less smoke. Fewer want to come.",
            Self::BusinessSupport => "More shops and offices want to open.",
            Self::TourismOffice => "A third more visitors.",
        }
    }
    /// Career rank at which it can first be passed.
    pub fn level(self) -> u8 {
        match self {
            Self::SmokeAlarms | Self::Recycling => 2,
            Self::NeighbourhoodWatch | Self::WaterMeters | Self::ReadingProgramme => 3,
            Self::EnergySaving | Self::HealthCampaign | Self::QuietHours => 4,
            Self::CarSharing | Self::BusinessSupport | Self::CleanIndustry => 5,
            Self::TourismOffice => 6,
        }
    }
    pub fn cost(self, s: &Stats) -> i64 {
        let people = i64::from(s.population());
        let jobs = i64::from(s.jobs());
        let works = i64::from(s.occupied[2]);
        // Hundredths of a dollar for each person concerned.
        let cents = match self {
            Self::SmokeAlarms => people * 5,
            Self::NeighbourhoodWatch | Self::ReadingProgramme => people * 6,
            Self::HealthCampaign | Self::Recycling => people * 7,
            Self::EnergySaving => people * 5 + jobs * 4,
            Self::WaterMeters => people * 3,
            Self::CarSharing => people * 5,
            Self::QuietHours => people * 2,
            Self::CleanIndustry => works * 26,
            Self::BusinessSupport => (jobs - works) * 13,
            Self::TourismOffice => 60_000 + people,
        };
        (cents / 100).max(25)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loan {
    pub offer: u8,
    /// Payments still to make.
    pub left: u16,
}

pub struct Offer {
    pub name: &'static str,
    pub amount: i64,
    pub months: u16,
    pub payment: i64,
    pub level: u8,
}
pub const OFFERS: [Offer; 3] = [
    Offer {
        name: "Town bank",
        amount: 40_000,
        months: 24,
        payment: 1_850,
        level: 0,
    },
    Offer {
        name: "Regional bank",
        amount: 150_000,
        months: 48,
        payment: 3_700,
        level: 3,
    },
    Offer {
        name: "City bond",
        amount: 600_000,
        months: 96,
        payment: 8_000,
        level: 5,
    },
];

impl Loan {
    pub fn offer(self) -> &'static Offer {
        &OFFERS[self.offer as usize]
    }
    /// What it takes to clear the debt today. The bank waives half of the
    /// interest which has not fallen due.
    pub fn settlement(self) -> i64 {
        let offer = self.offer();
        let left = i64::from(self.left);
        let owed = offer.payment * left;
        let capital = offer.amount * left / i64::from(offer.months);
        (owed + capital) / 2
    }
}

/// Output of a department for each percent of its budget. Extra money helps,
/// but never as much as the first dollar.
pub fn output(funding: u8) -> f32 {
    let f = f32::from(funding) * 0.01;
    if f <= 1. { f } else { 1. + (f - 1.) * 0.6 }
}

/// Homes, shops, industry with farms, offices.
pub fn sector(zone: Zone) -> usize {
    match zone {
        Zone::Housing => 0,
        Zone::Commerce => 1,
        Zone::Industry | Zone::Farm => 2,
        Zone::Office => 3,
    }
}

impl Council {
    pub fn funding_for(&self, service: crate::city::Service) -> u8 {
        self.funding
            .get(service.family().index())
            .copied()
            .unwrap_or(100)
    }
    pub fn upkeep(&self, service: crate::city::Service) -> i64 {
        (service.upkeep() * i64::from(self.funding_for(service)) + 50) / 100
    }
    pub fn yield_for(&self, service: crate::city::Service) -> [u32; 3] {
        let scale = output(self.funding_for(service));
        service.output().map(|n| (n as f32 * scale).round() as u32)
    }
    pub fn seats(&self, service: crate::city::Service) -> Option<u32> {
        service
            .serves()
            .map(|n| (n as f32 * output(self.funding_for(service))).round() as u32)
    }
    pub fn visitors(&self, service: crate::city::Service) -> u32 {
        let promotion = if self.runs(Act::TourismOffice) {
            4. / 3.
        } else {
            1.
        };
        (service.visitors() as f32 * output(self.funding_for(service)) * promotion).round() as u32
    }
    pub fn is_ordinary(&self) -> bool {
        *self == Self::default()
    }
    pub fn runs(&self, act: Act) -> bool {
        self.acts.contains(&act)
    }
    pub fn toggle(&mut self, act: Act) {
        if self.runs(act) {
            self.acts.retain(|&a| a != act);
        } else {
            self.acts.push(act);
            // One order for the same programmes, whichever came first.
            self.acts.sort_unstable_by_key(|&a| a as u8);
        }
    }
    pub fn repayments(&self) -> i64 {
        self.loans.iter().map(|l| l.offer().payment).sum()
    }
    pub fn loan(&self, offer: usize) -> Option<Loan> {
        self.loans
            .iter()
            .copied()
            .find(|l| l.offer as usize == offer)
    }
    pub fn valid(&self) -> bool {
        let sorted = self.acts.windows(2).all(|w| (w[0] as u8) < w[1] as u8);
        let mut offers = [0; OFFERS.len()];
        self.offices <= TOP_RATE
            && self
                .shades
                .iter()
                .flatten()
                .all(|s| (-SHADE..=SHADE).contains(s))
            && self.funding.iter().all(|f| FUNDING.contains(f))
            && sorted
            && self.loans.iter().all(|l| {
                let Some(count) = offers.get_mut(l.offer as usize) else {
                    return false;
                };
                *count += 1;
                *count == 1 && (1..=l.offer().months).contains(&l.left)
            })
    }
}

impl City {
    pub fn base_rate(&self, sector: usize) -> u8 {
        self.taxes
            .get(sector)
            .copied()
            .unwrap_or(self.council.offices)
    }
    pub fn base_rate_mut(&mut self, sector: usize) -> &mut u8 {
        if sector < 3 {
            &mut self.taxes[sector]
        } else {
            &mut self.council.offices
        }
    }
    /// The rate one class of building pays.
    pub fn rate(&self, sector: usize, class: usize) -> u8 {
        self.rate_at(sector, class, self.base_rate(sector))
    }
    pub(crate) fn rate_at(&self, sector: usize, class: usize, base: u8) -> u8 {
        base.saturating_add_signed(self.council.shades[sector][class])
            .min(TOP_RATE)
    }
    pub(crate) fn rates(&self) -> [[f32; 3]; SECTORS] {
        std::array::from_fn(|s| std::array::from_fn(|c| f32::from(self.rate(s, c))))
    }

    pub fn borrow(&mut self, offer: usize) -> Result<(), &'static str> {
        if self.council.loan(offer).is_some() {
            return Err("Repay this loan before you take it again");
        }
        let o = OFFERS.get(offer).ok_or("Unknown loan")?;
        if let Some(reason) = self.lock(o.level) {
            return Err(reason);
        }
        self.council.loans.push(Loan {
            offer: offer as u8,
            left: o.months,
        });
        self.cash += o.amount;
        Ok(())
    }
    pub fn repay(&mut self, offer: usize) -> Result<(), &'static str> {
        let loan = self.council.loan(offer).ok_or("Nothing is owed")?;
        if self.cash < loan.settlement() {
            return Err("There is not enough money to clear this loan");
        }
        self.cash -= loan.settlement();
        self.council.loans.retain(|l| l.offer as usize != offer);
        Ok(())
    }
    /// The monthly payment itself is on the ledger.
    pub(crate) fn count_down_loans(&mut self) {
        for loan in &mut self.council.loans {
            loan.left -= 1;
        }
        self.council.loans.retain(|l| l.left > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ordinary_council_is_absent_from_a_save_and_a_changed_one_returns() {
        let mut city = City::empty(3);
        assert!(!serde_json::to_string(&city).unwrap().contains("council"));
        city.council.toggle(Act::TourismOffice);
        city.council.toggle(Act::SmokeAlarms);
        city.council.shades[0][2] = 3;
        city.council.funding[6] = 130;
        city.borrow(1).unwrap();
        assert!(city.council.valid());
        let text = serde_json::to_string(&city).unwrap();
        assert_eq!(serde_json::from_str::<City>(&text).unwrap(), city);
        // The order in which programmes were passed makes no difference.
        let first = city.council.acts.clone();
        city.council.toggle(Act::SmokeAlarms);
        city.council.toggle(Act::SmokeAlarms);
        assert_eq!(city.council.acts, first);
        city.council.funding[0] = 20;
        assert!(!city.council.valid());
    }

    #[test]
    fn a_loan_costs_more_than_it_gives_and_can_be_cleared_early() {
        for (i, offer) in OFFERS.iter().enumerate() {
            let total = offer.payment * i64::from(offer.months);
            let interest = total as f32 / offer.amount as f32;
            assert!(
                (1.05..1.35).contains(&interest),
                "{} {interest}",
                offer.name
            );
            let mut city = City::empty(1);
            let cash = city.cash;
            city.borrow(i).unwrap();
            assert!(city.borrow(i).is_err());
            assert_eq!(city.cash, cash + offer.amount);
            let cost = city.council.loans[0].settlement();
            assert!(cost > offer.amount && cost < total);
            city.cash = cost - 1;
            assert!(city.repay(i).is_err());
            city.cash = cost;
            city.repay(i).unwrap();
            assert_eq!((city.cash, city.council.is_ordinary()), (0, true));
        }
        let mut city = City::empty(1);
        city.borrow(0).unwrap();
        for _ in 0..OFFERS[0].months {
            assert_eq!(city.council.repayments(), OFFERS[0].payment);
            city.count_down_loans();
        }
        assert!(city.council.loans.is_empty());
    }

    #[test]
    fn a_class_pays_its_own_rate_within_the_limits() {
        let mut city = City::empty(1);
        assert_eq!(city.rates(), [[9.; 3]; SECTORS]);
        city.taxes[0] = 2;
        city.council.shades[0] = [-4, 0, 4];
        city.council.offices = 19;
        city.council.shades[3] = [0, 1, 4];
        assert_eq!([0, 1, 2].map(|c| city.rate(0, c)), [0, 2, 6]);
        assert_eq!([0, 1, 2].map(|c| city.rate(3, c)), [19, 20, 20]);
        assert!(output(150) < 1.5 && output(150) > output(100));
        assert_eq!((output(100), output(50)), (1., 0.5));
    }
}
