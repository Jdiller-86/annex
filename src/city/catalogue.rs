//! Everything the city can own, with one row per facility. The first ten rows
//! are the families that older saves and the coverage maps are built around.
//! Later rows belong to one of those families and serve the same need on a
//! different scale.
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Service {
    Power,
    Water,
    Waste,
    Fire,
    Police,
    Health,
    School,
    Park,
    Bus,
    Metro,
    Wind,
    Solar,
    Reactor,
    Pump,
    Landfill,
    Incinerator,
    FireHq,
    PoliceHq,
    Hospital,
    HighSchool,
    College,
    Library,
    Plaza,
    Sports,
    Garden,
    TownHall,
    Museum,
    Stadium,
    Tower,
}
use Service::*;

pub const FAMILIES: [Service; 10] = [
    Power, Water, Waste, Fire, Police, Health, School, Park, Bus, Metro,
];
pub const SERVICES: [Service; 29] = [
    Power,
    Water,
    Waste,
    Fire,
    Police,
    Health,
    School,
    Park,
    Bus,
    Metro,
    Wind,
    Solar,
    Reactor,
    Pump,
    Landfill,
    Incinerator,
    FireHq,
    PoliceHq,
    Hospital,
    HighSchool,
    College,
    Library,
    Plaza,
    Sports,
    Garden,
    TownHall,
    Museum,
    Stadium,
    Tower,
];

/// Coverage maps kept for every cell of the region.
pub const CHANNELS: usize = 8;
pub const HIGH: usize = 5;
pub const COLLEGE: usize = 6;
pub const CULTURE: usize = 7;

struct Facility {
    name: &'static str,
    /// What it does for the city, in one short sentence.
    purpose: &'static str,
    price: i64,
    upkeep: i64,
    size: [f32; 2],
    family: Service,
    /// Power, water and waste handled each month.
    output: [u32; 3],
    radius: f32,
    /// How many residents it can look after before it is overrun.
    serves: u32,
    /// Reach and strength of the smoke and smell it gives off.
    smoke: [f32; 2],
    noise: [f32; 2],
    /// Visitors drawn from outside the city each month.
    visitors: u32,
}

const PLAIN: Facility = Facility {
    name: "",
    purpose: "",
    price: 0,
    upkeep: 0,
    size: [23., 25.],
    family: Park,
    output: [0; 3],
    radius: 0.,
    serves: 0,
    smoke: [0.; 2],
    noise: [0.; 2],
    visitors: 0,
};

const CATALOGUE: [Facility; 29] = [
    Facility {
        name: "Power plant",
        purpose: "Cheap electricity. Smoke drifts over anything nearby.",
        price: 8000,
        upkeep: 155,
        size: [32., 28.],
        family: Power,
        output: [7200, 0, 0],
        smoke: [365., 0.92],
        noise: [120., 0.3],
        ..PLAIN
    },
    Facility {
        name: "Water tower",
        purpose: "Fresh water anywhere along the network.",
        price: 3500,
        upkeep: 70,
        size: [16., 16.],
        family: Water,
        output: [0, 9400, 0],
        ..PLAIN
    },
    Facility {
        name: "Recycling",
        purpose: "Collects and sorts the city's waste.",
        price: 5200,
        upkeep: 100,
        size: [32., 28.],
        family: Waste,
        output: [0, 0, 11900],
        smoke: [245., 0.66],
        noise: [110., 0.25],
        ..PLAIN
    },
    Facility {
        name: "Fire station",
        purpose: "Keeps the streets around it safe from fire.",
        price: 4500,
        upkeep: 80,
        family: Fire,
        radius: 580.,
        serves: 14_000,
        noise: [80., 0.15],
        ..PLAIN
    },
    Facility {
        name: "Police",
        purpose: "Brings down crime in the streets around it.",
        price: 4400,
        upkeep: 85,
        family: Police,
        radius: 520.,
        serves: 12_000,
        ..PLAIN
    },
    Facility {
        name: "Clinic",
        purpose: "Keeps people well close to home.",
        price: 6000,
        upkeep: 115,
        family: Health,
        radius: 650.,
        serves: 9_000,
        ..PLAIN
    },
    Facility {
        name: "School",
        purpose: "First step to a skilled workforce.",
        price: 5500,
        upkeep: 95,
        family: School,
        radius: 620.,
        serves: 8_000,
        ..PLAIN
    },
    Facility {
        name: "Park",
        purpose: "Raises land value and gives people a place to meet.",
        price: 1200,
        upkeep: 22,
        radius: 295.,
        ..PLAIN
    },
    Facility {
        name: "Bus stop",
        purpose: "Join stops into a bus line.",
        price: 180,
        upkeep: 9,
        size: [5., 2.],
        family: Bus,
        radius: 270.,
        ..PLAIN
    },
    Facility {
        name: "Metro",
        purpose: "Join stations into a fast line under the streets.",
        price: 6500,
        upkeep: 140,
        // The entrance is compact enough for the reserved setback on an
        // already developed block. Existing larger stations remain valid.
        size: [8., 3.3],
        family: Metro,
        radius: 600.,
        ..PLAIN
    },
    Facility {
        name: "Wind turbine",
        purpose: "Clean power in small amounts. Hums to its neighbours.",
        price: 2600,
        upkeep: 26,
        size: [14., 14.],
        family: Power,
        output: [1100, 0, 0],
        noise: [150., 0.45],
        ..PLAIN
    },
    Facility {
        name: "Solar farm",
        purpose: "Silent, clean power that needs a lot of land.",
        price: 14_000,
        upkeep: 120,
        size: [46., 40.],
        family: Power,
        output: [5200, 0, 0],
        ..PLAIN
    },
    Facility {
        name: "Reactor",
        purpose: "Enough clean power for a metropolis.",
        price: 240_000,
        upkeep: 3100,
        size: [66., 56.],
        family: Power,
        output: [150_000, 0, 0],
        noise: [160., 0.3],
        ..PLAIN
    },
    Facility {
        name: "Pumping station",
        purpose: "Draws a great deal of water. Must stand by the shore.",
        price: 11_000,
        upkeep: 190,
        size: [20., 22.],
        family: Water,
        output: [0, 40_000, 0],
        noise: [90., 0.2],
        ..PLAIN
    },
    Facility {
        name: "Landfill",
        purpose: "The cheapest way to lose waste. Nobody wants to live near it.",
        price: 2400,
        upkeep: 60,
        size: [46., 40.],
        family: Waste,
        output: [0, 0, 5200],
        smoke: [330., 1.05],
        ..PLAIN
    },
    Facility {
        name: "Waste-to-energy",
        purpose: "Burns a big city's waste and turns it into power.",
        price: 38_000,
        upkeep: 620,
        size: [36., 34.],
        family: Waste,
        output: [6000, 0, 60_000],
        smoke: [340., 0.8],
        noise: [140., 0.35],
        ..PLAIN
    },
    Facility {
        name: "Fire headquarters",
        purpose: "Covers a whole quarter with ladder crews.",
        price: 26_000,
        upkeep: 360,
        size: [36., 30.],
        family: Fire,
        radius: 980.,
        serves: 55_000,
        noise: [110., 0.2],
        ..PLAIN
    },
    Facility {
        name: "Police headquarters",
        purpose: "Detectives and patrols for a whole quarter.",
        price: 28_000,
        upkeep: 390,
        size: [36., 30.],
        family: Police,
        radius: 900.,
        serves: 50_000,
        ..PLAIN
    },
    Facility {
        name: "Hospital",
        purpose: "Beds and specialists for tens of thousands.",
        price: 42_000,
        upkeep: 640,
        size: [46., 36.],
        family: Health,
        radius: 1050.,
        serves: 48_000,
        noise: [90., 0.15],
        ..PLAIN
    },
    Facility {
        name: "High school",
        purpose: "Prepares people for offices and modern industry.",
        price: 14_000,
        upkeep: 240,
        size: [38., 34.],
        family: School,
        radius: 950.,
        serves: 22_000,
        ..PLAIN
    },
    Facility {
        name: "College",
        purpose: "Trains the specialists that high towers and laboratories hire.",
        price: 65_000,
        upkeep: 900,
        size: [62., 50.],
        family: School,
        radius: 1700.,
        serves: 90_000,
        visitors: 300,
        ..PLAIN
    },
    Facility {
        name: "Library",
        purpose: "Culture and quiet study for a neighbourhood.",
        price: 9000,
        upkeep: 110,
        size: [25., 25.],
        family: School,
        radius: 620.,
        serves: 16_000,
        ..PLAIN
    },
    Facility {
        name: "Plaza",
        purpose: "A paved square for busy streets.",
        price: 900,
        upkeep: 12,
        size: [16., 16.],
        radius: 190.,
        ..PLAIN
    },
    Facility {
        name: "Sports ground",
        purpose: "A pitch and courts for the whole district.",
        price: 6500,
        upkeep: 70,
        size: [56., 44.],
        radius: 440.,
        noise: [100., 0.2],
        ..PLAIN
    },
    Facility {
        name: "Botanical garden",
        purpose: "Glasshouses and lawns that draw visitors.",
        price: 18_000,
        upkeep: 140,
        size: [60., 54.],
        radius: 580.,
        visitors: 450,
        ..PLAIN
    },
    Facility {
        name: "Town hall",
        purpose: "The seat of the council. People are proud to live nearby.",
        price: 45_000,
        upkeep: 420,
        size: [38., 34.],
        radius: 760.,
        visitors: 250,
        ..PLAIN
    },
    Facility {
        name: "City museum",
        purpose: "Culture for the city and a reason to visit it.",
        price: 70_000,
        upkeep: 560,
        size: [46., 38.],
        radius: 820.,
        visitors: 1300,
        ..PLAIN
    },
    Facility {
        name: "Stadium",
        purpose: "Match days fill the shops, and the streets.",
        price: 160_000,
        upkeep: 1500,
        size: [76., 66.],
        radius: 900.,
        noise: [280., 0.55],
        visitors: 3200,
        ..PLAIN
    },
    Facility {
        name: "Observation tower",
        purpose: "The landmark on every postcard.",
        price: 320_000,
        upkeep: 1900,
        size: [32., 32.],
        radius: 1200.,
        visitors: 5200,
        ..PLAIN
    },
];

/// What a facility adds to its culture map, as opposed to a park's.
fn cultural(kind: Service) -> bool {
    matches!(kind, Library | TownHall | Museum | Stadium | Tower)
}

impl Service {
    fn facility(self) -> &'static Facility {
        &CATALOGUE[self.index()]
    }
    pub fn name(self) -> &'static str {
        self.facility().name
    }
    pub fn purpose(self) -> &'static str {
        self.facility().purpose
    }
    /// These places have lawns of their own. Paths, play surfaces and
    /// access roads define the hard landscape within them.
    pub(crate) fn landscaped(self) -> bool {
        matches!(
            self,
            Park | School
                | Wind
                | Solar
                | Garden
                | Sports
                | HighSchool
                | College
                | Library
                | TownHall
                | Museum
                | Tower
        )
    }
    /// Its row in the catalogue, and its picture.
    pub fn index(self) -> usize {
        self as usize
    }
    /// The need it answers.
    pub fn family(self) -> Service {
        self.facility().family
    }
    /// Which of the three networks it feeds.
    pub fn utility(self) -> Option<usize> {
        Some(self.family().index()).filter(|&i| i < 3)
    }
    pub fn price(self) -> i64 {
        self.facility().price
    }
    pub fn upkeep(self) -> i64 {
        self.facility().upkeep
    }
    /// What the owner pays for moving it to another site.
    pub fn removal(self) -> i64 {
        self.price() / 4
    }
    pub fn transit(self) -> bool {
        matches!(self, Self::Bus | Self::Metro)
    }
    /// One of a kind. A second one would not be a landmark.
    pub fn landmark(self) -> bool {
        matches!(self, TownHall | Museum | Stadium | Tower)
    }
    pub fn by_the_shore(self) -> bool {
        self == Pump
    }
    /// Frontage and depth of the facility's site.
    pub fn footprint(self) -> Vec2 {
        let [w, d] = self.facility().size;
        vec2(w, d)
    }
    pub fn output(self) -> [u32; 3] {
        self.facility().output
    }
    /// What it adds to its own network at normal funding.
    pub fn capacity(self) -> Option<u32> {
        self.utility().map(|k| self.output()[k])
    }
    pub fn radius(self) -> f32 {
        self.facility().radius
    }
    pub fn serves(self) -> Option<u32> {
        Some(self.facility().serves).filter(|&n| n > 0)
    }
    pub fn smoke(self) -> Option<(f32, f32)> {
        let [reach, amount] = self.facility().smoke;
        (reach > 0.).then_some((reach, amount))
    }
    pub fn noise(self) -> Option<(f32, f32)> {
        let [reach, amount] = self.facility().noise;
        (reach > 0.).then_some((reach, amount))
    }
    pub fn visitors(self) -> u32 {
        self.facility().visitors
    }
    /// The coverage map it paints.
    pub fn channel(self) -> Option<usize> {
        match self {
            HighSchool => Some(HIGH),
            College => Some(COLLEGE),
            _ if cultural(self) => Some(CULTURE),
            _ if self.utility().is_some() || self.transit() => None,
            _ => Some(self.family().index() - Fire.index()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_facility_answers_one_need_and_is_listed_once() {
        for (i, kind) in SERVICES.into_iter().enumerate() {
            assert_eq!(kind.index(), i);
            assert!(!kind.name().is_empty() && kind.purpose().ends_with('.'));
            assert!(FAMILIES.contains(&kind.family()), "{kind:?}");
            assert!(kind.price() > 0 && kind.upkeep() > 0);
            let useful = kind.capacity().is_some_and(|n| n > 0)
                || kind.channel().is_some()
                || kind.transit();
            assert!(useful, "{kind:?} does nothing");
            assert_eq!(kind.utility().is_some(), kind.radius() == 0., "{kind:?}");
        }
        for (i, kind) in FAMILIES.into_iter().enumerate() {
            assert_eq!((kind.index(), kind.family()), (i, kind));
        }
    }

    #[test]
    fn larger_facilities_are_better_value_only_once_they_are_needed() {
        for (small, large) in [
            (Fire, FireHq),
            (Police, PoliceHq),
            (Health, Hospital),
            (Power, Reactor),
            (Water, Pump),
            (Waste, Incinerator),
        ] {
            let units = |k: Service| k.serves().or(k.capacity()).unwrap() as f32;
            assert!(large.price() >= 3 * small.price());
            assert!(
                units(large) / large.upkeep() as f32 > units(small) / small.upkeep() as f32 * 0.75
            );
        }
    }
}
