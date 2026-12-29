//! Spatial fields and exact per-lot / per-road values share one lookup texture.
//! Narrow frontages never inherit the colour of the neighbouring property.
use crate::{
    city::{City, Service},
    simulation::{
        ADEQUATE, Simulation,
        fields::{Cell, N},
    },
};

pub const WIDTH: usize = 512;
pub const HEIGHT: usize = N + 512;
pub const ROADS: u32 = 131072;
pub const LOTS: u32 = 1;
/// Civic picking IDs use the high bit. Their map colours fit in the
/// otherwise empty columns to the right of the 320 × 320 terrain field.
pub const PROVIDER: [u8; 4] = [76, 164, 255, 245];
pub const SITES: u32 = 1 << 31;
pub const ORIGIN: [u8; 4] = [53, 226, 150, 240];
pub const DESTINATION: [u8; 4] = [87, 163, 255, 240];
pub const CORRIDOR: [u8; 4] = [255, 181, 44, 255];
pub const SELECTED: [u8; 4] = [255; 4];

/// Isolate exactly the journeys through the selected link. Scale each type
/// independently so a small neighbourhood is legible next to a major artery.
pub fn commutes(city: &City, trips: &crate::simulation::Commutes, selected: usize) -> Vec<[u8; 4]> {
    let mut out = vec![[0; 4]; WIDTH * HEIGHT];
    let mut peak = [0f32; 2];
    let sector = |l: &crate::city::Lot| usize::from(l.zone != crate::city::Zone::Housing);
    for (l, &flow) in city.lots.iter().zip(&trips.lots) {
        let max = &mut peak[sector(l)];
        *max = max.max(flow);
    }
    let highlight = |mut tint: [u8; 4], n: f32, top: f32| {
        if n < 0.005 {
            return [0; 4];
        }
        tint[3] = (65. + 185. * (n / top).min(1.).sqrt()) as u8;
        tint
    };
    for (i, (lot, &n)) in city
        .lots
        .iter()
        .zip(&trips.lots)
        .take(ROADS as usize - 1)
        .enumerate()
    {
        let j = sector(lot);
        out[WIDTH * N + LOTS as usize + i] = highlight([ORIGIN, DESTINATION][j], n, peak[j]);
    }
    for (i, &n) in trips.roads.iter().take(ROADS as usize).enumerate() {
        out[WIDTH * N + ROADS as usize + i] = if i == selected {
            SELECTED
        } else if n < 0.005 {
            [80, 89, 105, 200]
        } else {
            highlight(CORRIDOR, n, trips.commute)
        };
    }
    out
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Layer {
    #[default]
    None,
    Zoning,
    Traffic,
    Power,
    Water,
    Waste,
    Value,
    Pollution,
    Fire,
    Police,
    Health,
    School,
    Parks,
    Transit,
    HighSchool,
    College,
    Culture,
    Skills,
    Noise,
    Crime,
    Wellbeing,
    Approval,
    Work,
    Growth,
}
pub const LAYERS: [Layer; 24] = [
    Layer::None,
    Layer::Zoning,
    Layer::Traffic,
    Layer::Power,
    Layer::Water,
    Layer::Waste,
    Layer::Value,
    Layer::Pollution,
    Layer::Fire,
    Layer::Police,
    Layer::Health,
    Layer::School,
    Layer::Parks,
    Layer::Transit,
    Layer::HighSchool,
    Layer::College,
    Layer::Culture,
    Layer::Skills,
    Layer::Noise,
    Layer::Crime,
    Layer::Wellbeing,
    Layer::Approval,
    Layer::Work,
    Layer::Growth,
];

pub fn scale(v: f32) -> [u8; 4] {
    let t = v.clamp(0., 1.) * 2.;
    let colors = [[234., 68., 69.], [255., 187., 56.], [44., 208., 152.]];
    let i = usize::from(t >= 1.);
    let blend = t - i as f32;
    let channel = |k: usize| (colors[i][k] * (1. - blend) + colors[i + 1][k] * blend) as u8;
    [channel(0), channel(1), channel(2), 225]
}

pub fn growth_color(potential: crate::simulation::Potential) -> [u8; 4] {
    use crate::simulation::Potential::*;
    match potential {
        Ready => scale(1.),
        Building => scale(0.5),
        AtLimit => PROVIDER,
        Blocked => scale(0.),
    }
}

fn service_level(ratio: f32) -> [u8; 4] {
    // Only use green above the same adequacy threshold as the advisor.
    scale(if ratio >= ADEQUATE {
        1.
    } else {
        if ratio > 0. { 0.5 } else { 0. }
    })
}
fn traffic_level(load: f32) -> [u8; 4] {
    scale(((1. - load) * 2.).clamp(0., 1.))
}
impl Layer {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "Natural",
            Self::Zoning => "Zoning",
            Self::Traffic => "Traffic",
            Self::Power => "Power",
            Self::Water => "Water",
            Self::Waste => "Waste",
            Self::Value => "Land value",
            Self::Pollution => "Pollution",
            Self::Fire => "Fire",
            Self::Police => "Police",
            Self::Health => "Health",
            Self::School => "Education",
            Self::Parks => "Parks",
            Self::Transit => "Transit",
            Self::HighSchool => "High school",
            Self::College => "College",
            Self::Culture => "Culture",
            Self::Skills => "Skills",
            Self::Noise => "Noise",
            Self::Crime => "Crime",
            Self::Wellbeing => "Public health",
            Self::Approval => "Approval",
            Self::Work => "Job access",
            Self::Growth => "Growth",
        }
    }
    pub fn resident_view(self) -> bool {
        matches!(self, Self::Skills | Self::Approval | Self::Wellbeing)
    }
    pub fn for_service(service: Service) -> Self {
        use crate::city::{COLLEGE, CULTURE, HIGH};
        match service.channel() {
            Some(HIGH) => Self::HighSchool,
            Some(COLLEGE) => Self::College,
            Some(CULTURE) => Self::Culture,
            _ if service.transit() => Self::Transit,
            _ => LAYERS
                .into_iter()
                .find(|l| l.service() == Some(service.family()))
                .expect("service map"),
        }
    }

    /// One source of truth for the building tint and the clickable map pin.
    /// Waste-to-energy stations feed both networks.
    pub fn provider(self, facility: Service) -> bool {
        match self {
            Self::Transit => facility.transit(),
            Self::Power => facility.output()[0] > 0,
            _ => self == Self::for_service(facility),
        }
    }
    pub fn service(self) -> Option<Service> {
        Some(match self {
            Self::Power => Service::Power,
            Self::Water => Service::Water,
            Self::Waste => Service::Waste,
            Self::Fire => Service::Fire,
            Self::Police => Service::Police,
            Self::Health => Service::Health,
            Self::School => Service::School,
            Self::Parks => Service::Park,
            Self::Transit => Service::Bus,
            Self::HighSchool => Service::HighSchool,
            Self::College => Service::College,
            Self::Culture => Service::Library,
            _ => return None,
        })
    }

    fn field(self, cell: Cell) -> f32 {
        match self {
            Self::Pollution => 1. - cell.pollution * 1.58,
            Self::Transit => cell.transit,
            Self::Value => cell.value([0.; 3], 0., 0.),
            _ => self
                .service()
                .and_then(Service::channel)
                .map_or(0., |s| cell.coverage[s]),
        }
    }

    pub fn pixels(self, city: &City, sim: &Simulation) -> Vec<[u8; 4]> {
        let mut out = vec![[0; 4]; WIDTH * HEIGHT];
        if self == Self::None {
            return out;
        }
        if self.service().and_then(Service::channel).is_some()
            || matches!(self, Self::Pollution | Self::Transit | Self::Value)
        {
            for (i, &cell) in sim.fields.cells.iter().enumerate() {
                let mut tint = scale(self.field(cell));
                tint[3] = if self == Self::Pollution {
                    (42. + cell.pollution * 250.).min(210.) as u8
                } else if self == Self::Value {
                    94
                } else if self.field(cell) < 0.01 {
                    48
                } else {
                    165
                };
                out[i % N + (i / N) * WIDTH] = tint;
            }
        }
        for (i, (lot, c)) in city.lots.iter().zip(&sim.conditions).enumerate() {
            if i >= ROADS as usize - 1 {
                break;
            }
            if self.resident_view() && (lot.zone != crate::city::Zone::Housing || lot.occupied == 0)
            {
                continue;
            }
            let tint = match self {
                Self::Zoning => {
                    let [r, g, b] = lot.zone.color();
                    [r, g, b, 239]
                }
                Self::Traffic => {
                    if c.access {
                        let mut tint = traffic_level(c.traffic);
                        tint[3] = 57;
                        tint
                    } else {
                        scale(0.)
                    }
                }
                Self::Power | Self::Water | Self::Waste => {
                    service_level(c.supply[self.service().unwrap().index()])
                }
                Self::Growth => growth_color(sim.development(city, i).0),
                Self::Work if !c.access || c.work.separated > 0. => {
                    if lot.zone == crate::city::Zone::Housing {
                        scale(0.)
                    } else {
                        PROVIDER
                    }
                }
                Self::Work => scale(if c.work.limited() { 0.5 } else { 1. }),
                Self::Value => scale(c.value),
                Self::Transit => scale(c.transit * 2.25),
                Self::Approval => scale(c.approval),
                Self::Crime => scale(1. - c.crime * 1.8),
                Self::Wellbeing => scale(c.health),
                Self::Skills => scale(f32::from(lot.skill) / 100.),
                Self::Noise => scale(1. - c.noise * 1.4),
                Self::Pollution => scale(1. - c.pollution * 1.58),
                _ => scale(c.reach(self.service().unwrap())),
            };
            out[WIDTH * N + LOTS as usize + i] = tint;
        }
        for (i, site) in city.sites.iter().take((WIDTH - N) * N).enumerate() {
            if self.provider(site.kind) {
                out[WIDTH * (i / (WIDTH - N)) + N + i % (WIDTH - N)] =
                    if sim.network.sites[i].is_some() {
                        PROVIDER
                    } else {
                        scale(0.)
                    };
            }
        }
        if self == Self::Traffic {
            for (i, &load) in sim.network.load.iter().take(ROADS as usize).enumerate() {
                out[WIDTH * N + ROADS as usize + i] = traffic_level(load);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{city::Zone, land::Land};
    #[test]
    fn advisor_and_heat_maps_agree_on_problems() {
        assert_eq!(service_level(1.), scale(1.));
        assert_eq!(service_level(ADEQUATE), scale(1.));
        for ratio in [0., 0.52, 0.73, 0.95, 0.969] {
            let [r, g, _, _] = service_level(ratio);
            assert!(r > g, "{ratio}");
        }
        assert_eq!(traffic_level(1.07), scale(0.));
        assert_eq!(traffic_level(0.2), scale(1.));
    }
    #[test]
    fn lookup_values_are_identical_to_simulation() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        crate::scenarios::gallery(&mut city);
        let sim = Simulation::new(&city, &land);
        let water = Layer::Water.pixels(&city, &sim);
        let value = Layer::Value.pixels(&city, &sim);
        let zones = Layer::Zoning.pixels(&city, &sim);
        assert_eq!(water.len(), WIDTH * HEIGHT);
        for (i, lot) in city.lots.iter().enumerate() {
            let tag = WIDTH * N + 1 + i;
            assert_eq!(water[tag], scale(0.));
            assert_eq!(value[tag], scale(sim.conditions[i].value));
            assert_eq!(zones[tag][..3], lot.zone.color());
        }
        assert_eq!(city.lots[0].zone, Zone::Housing);
    }
}

#[cfg(test)]
mod city_maps {
    use super::*;
    use crate::{
        camera::Camera,
        land::Land,
        play,
        scene::{Scene, Visible},
    };
    #[test]
    fn every_colour_index_matches_its_service_and_location() {
        let land = Land::generate(1764);
        let city = play::stress(&land).unwrap();
        let sim = Simulation::new(&city, &land);
        assert!(sim.stats.peak_traffic > 1.);
        assert!(sim.conditions.iter().any(|c| c.transit > 0.3));
        let start = WIDTH * N;
        for layer in LAYERS {
            use Layer::*;
            let texture = layer.pixels(&city, &sim);
            if layer == None {
                assert!(texture.iter().all(|&c| c == [0; 4]));
                continue;
            }
            for (i, (l, c)) in city.lots.iter().zip(&sim.conditions).enumerate() {
                if matches!(layer, Skills | Approval | Wellbeing)
                    && (l.zone != crate::city::Zone::Housing || l.occupied == 0)
                {
                    assert_eq!(texture[start + LOTS as usize + i], [0; 4]);
                    continue;
                }
                let expected = match layer {
                    None => unreachable!(),
                    Zoning => {
                        let [r, g, b] = l.zone.color();
                        [r, g, b, 239]
                    }
                    Traffic if c.access => {
                        let [r, g, b, _] = traffic_level(c.traffic);
                        [r, g, b, 57]
                    }
                    Traffic => scale(0.),
                    Power => service_level(c.supply[0]),
                    Water => service_level(c.supply[1]),
                    Waste => service_level(c.supply[2]),
                    Value => scale(c.value),
                    Pollution => scale(1. - c.pollution * 1.58),
                    Fire => scale(c.coverage[0]),
                    Police => scale(c.coverage[1]),
                    Health => scale(c.coverage[2]),
                    School => scale(c.coverage[3]),
                    Parks => scale(c.coverage[4]),
                    Transit => scale(sim.network.transit[i] * 2.25),
                    HighSchool => scale(c.coverage[5]),
                    College => scale(c.coverage[6]),
                    Culture => scale(c.coverage[7]),
                    Noise => scale(1. - c.noise * 1.4),
                    Crime => scale(1. - c.crime * 1.8),
                    Wellbeing => scale(c.health),
                    Skills => scale(l.skill as f32 / 100.),
                    Approval => scale(c.approval),
                    Work if !c.access || c.work.separated > 0. => {
                        if l.zone == crate::city::Zone::Housing {
                            scale(0.)
                        } else {
                            PROVIDER
                        }
                    }
                    Work if c.work.limited() => scale(0.5),
                    Work => scale(1.),
                    Growth => growth_color(sim.development(&city, i).0),
                };
                assert_eq!(
                    texture[start + LOTS as usize + i],
                    expected,
                    "{layer:?} at lot {i}"
                );
            }
            for (i, &load) in sim.network.load.iter().enumerate() {
                assert_eq!(
                    texture[start + ROADS as usize + i],
                    if layer == Traffic {
                        traffic_level(load)
                    } else {
                        [0; 4]
                    }
                );
            }
        }
        let mut scene = Scene::grow(&land);
        scene.rebuild(&city, &land);
        let mut batch = Visible::default();
        scene.build(
            &land,
            &Camera::map().view(&land, [1366, 768]),
            &mut batch,
            Layer::Traffic,
        );
        let mut lots = vec![false; city.lots.len()];
        let mut roads = vec![false; city.roads.edges.len()];
        let mut addresses = vec![0; city.lots.len()];
        for fill in batch
            .active()
            .iter()
            .flat_map(|b| &b.groups[crate::mesh::Shape::MapPlot as usize])
        {
            assert!(
                fill.lod_end < 0.,
                "traffic fill must follow the terrain {fill:?}"
            );
            if (LOTS..ROADS).contains(&fill.tag) {
                let id = (fill.tag - LOTS) as usize;
                let parcel = city.lots[id].parcel;
                assert_eq!([fill.origin[0], fill.origin[2]], parcel.pos.to_array());
                assert_eq!([fill.scale[0], fill.scale[2]], parcel.size.to_array());
                addresses[id] += 1;
            }
        }
        assert!(addresses.iter().all(|&count| count == 1));
        for part in batch
            .active()
            .iter()
            .flat_map(|b| b.groups.iter().flatten())
        {
            if (LOTS..ROADS).contains(&part.tag) {
                lots[(part.tag - LOTS) as usize] = true;
                assert!(part.scale[1] <= 2.5 && part.lod_end < 0.);
            } else if (ROADS..SITES).contains(&part.tag) {
                roads[(part.tag - ROADS) as usize] = true;
            }
        }
        assert!(lots.iter().all(|v| *v) && roads.iter().all(|v| *v));
    }
}
