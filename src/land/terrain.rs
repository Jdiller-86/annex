//! Heightfields driven by signed distance to a watershed. Retain the
//! original basin calculations for exact reconstruction of earlier saves.
use super::{geography, noise, random, smooth};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Terrain {
    #[default]
    Basin,
    Sound,
    Highlands,
    Delta,
}
impl Terrain {
    pub const ALL: [Self; 4] = [Self::Basin, Self::Sound, Self::Highlands, Self::Delta];
    pub fn name(self) -> &'static str {
        match self {
            Self::Basin => "River basin",
            Self::Sound => "Island sound",
            Self::Highlands => "Highland lake",
            Self::Delta => "Tidal delta",
        }
    }
    pub fn description(self) -> [&'static str; 2] {
        match self {
            Self::Basin => [
                "Start on a broad river plain.",
                "Bridge two banks and reach the coast.",
            ],
            Self::Sound => [
                "A sheltered bay and offshore islands.",
                "Plan around headlands and deep water.",
            ],
            Self::Highlands => [
                "A lake cradled between long ridges.",
                "Link valley towns over narrow passes.",
            ],
            Self::Delta => [
                "Fertile flats split by tidal channels.",
                "Save room for farms and crossings.",
            ],
        }
    }
    pub fn original(t: &Self) -> bool {
        *t == Self::Basin
    }
}

struct Island {
    at: Vec2,
    axis: Vec2,
    heading: Vec2,
    radius: f32,
}
pub struct Watershed {
    seed: u32,
    terrain: Terrain,
    rotation: Vec2,
    phase: f32,
    islands: [Island; 8],
}
impl Watershed {
    pub fn new(seed: u32, terrain: Terrain) -> Self {
        let islands = std::array::from_fn(|i| {
            let r = |k: u32| random(seed ^ (765 + i as u32 * 43 + k));
            Island {
                at: vec2(
                    2210. + r(5) * 2550.,
                    (i as f32 - 3.5) * 1260. + (r(1) - 0.5) * 840.,
                ),
                axis: vec2(0.64 + r(8) * 0.72, 0.52 + r(12) * 0.41),
                heading: Vec2::from_angle(r(4) * 2.15),
                radius: 290. + r(9) * 546.,
            }
        });
        let rotation = Vec2::from_angle(random(seed ^ 935115) * std::f32::consts::TAU);
        let phase = random(seed) * std::f32::consts::TAU;
        Self {
            seed,
            terrain,
            rotation,
            phase,
            islands,
        }
    }
    pub fn sample(&self, p: Vec2) -> [f32; 4] {
        if self.terrain == Terrain::Basin {
            return geography(self.seed, p);
        }
        let q = self.rotation.rotate(p);
        let phase = self.phase;
        let n = |scale: f32, salt| noise(p / scale, self.seed ^ salt);
        let broad = n(1420., 1) - 0.5;
        let medium = n(460., 2) - 0.5;
        let micro = n(108., 3) - 0.5;
        let waves = broad * 690. + medium * 219. + micro * 52.;
        let rough = medium * 40. + micro * 16. + (n(44., 4) - 0.5) * 5.;
        let r = p.length();
        let crest = 1. - (2. * n(1140., 91) - 1.).abs();
        let ridge = (0.16 + crest * 0.70 + 0.22 * medium + 0.117 * micro + 0.046 * n(27., 9))
            .max(0.)
            .powi(2);
        let (shore, relief, moisture) = match self.terrain {
            Terrain::Basin => unreachable!(),
            Terrain::Sound => {
                let mut coast = 1560. - q.x - 780. * (q.y / 1270. + phase).sin() + waves * 2.04;
                for island in &self.islands {
                    let local = island.heading.rotate(q - island.at) * island.axis;
                    coast = coast.max(island.radius - local.length() + waves * 0.48);
                }
                let channel =
                    (q.y + 2070. + q.x * 0.22 + 280. * (phase + q.x / 604.).sin() + waves * 0.69)
                        .abs()
                        - (95. + 70. * n(582., 26));
                (
                    coast.min(channel),
                    smooth(1030., 4610., r) * (42. + 337. * ridge),
                    0.56,
                )
            }
            Terrain::Highlands => {
                let lake = vec2(q.x - 2075., q.y * 0.46 + 340. * (phase + q.x / 1020.).sin());
                let shoreline = (phase + q.y / 567.).sin() * 140.
                    + (q.y / 201. + phase).cos() * 77.
                    + (q.x / 167. - phase).cos() * 54.;
                let bay =
                    vec2((q.x - 2840.) * 0.57, q.y - 1350. + phase.sin() * 180.).length() - 483.;
                let island = 404. - vec2(q.x - 2080., (q.y + 622.) * 0.47).length() + waves * 0.58;
                let shore = (lake.length() - 1180. + waves * 1.16 + shoreline)
                    .min(bay + waves)
                    .max(island);
                let valley = q.y - 1580. + q.x * 0.17 + 350. * (q.x / 690. - phase).sin() + waves;
                let stream = valley.abs() - (48. + n(402., 22) * 59.) + (q.x - 1920.).max(0.);
                let gully =
                    (q.x + 2270. + q.y * 0.22 + (phase + q.y / 540.).cos() * 265. + waves).abs();
                let spine = smooth(1370., 5260., r + waves * 1.4);
                let slopes = smooth(105., 1640., gully) * smooth(240., 1720., valley.abs());
                (
                    shore.min(stream),
                    spine * (109. + 860. * ridge) * (0.16 + 0.84 * slopes),
                    0.48,
                )
            }
            Terrain::Delta => {
                let flow = q.y + 2350.;
                let s = (flow * 0.00073 + phase).sin() * 302. + waves * 0.56;
                let stem = 214. * (q.y * 0.0013 - phase).sin();
                let east = -1350. + s + 0.18 * flow + stem;
                let downstream = flow.max(0.);
                let bend = smooth(0., 1270., downstream);
                // At the fork both distributaries leave the same channel.
                let west =
                    east - 0.60 * downstream + bend * (298. * (q.y * 0.0015 + phase).cos() - stem);
                let outer =
                    east + 1.05 * downstream + bend * (288. * (q.y * 0.0011 + 0.71).cos() - stem);
                let split = (-flow).max(0.);
                let width = 66. + n(552., 51) * 76. + smooth(600., 4090., q.y) * 185.;
                let a = (q.x - west).abs() - width * 0.7 + split;
                let b = (q.x - east).abs() - width;
                let c = (q.x - outer).abs() * 0.76 - width * 0.84 + split;
                let coast = 3370. - q.y + waves * 1.48 + q.x * 0.16;
                let bars = (n(734., 64) - 0.725) * 2620. + medium * 98.;
                let d = coast.max(bars).min(a).min(b).min(c);
                (d, smooth(3200., 5720., -q.y + waves) * ridge * 204., 0.69)
            }
        };
        // Keep the starting point on a dry terrace. Vary the edge to avoid
        // imprinting a perfect circle into a river that grazes the centre.
        let d = shore.max((650. - r + 0.26 * waves).min(142.)) + (n(61., 6) - 0.5) * 10.;
        let slope = if self.terrain == Terrain::Delta {
            0.048
        } else {
            0.074
        };
        let floor = 10.1 + 8. * n(1240., 8) + 3.4 * n(590., 10) + 0.7 * micro + 0.21 * n(44., 13);
        let base = slope * d.clamp(-178., 126.) + smooth(0., 394., d) * (floor - 126. * slope);
        let h = base + smooth(5., 731., d) * (relief + smooth(600., 1420., r) * rough * 0.14);
        let wet = (moisture
            + 0.61 * broad
            + 0.33 * medium
            + 0.16 * micro
            + 0.23 * (1. - smooth(0., 245., d))
            - 0.00084 * h)
            .clamp(0.02, 0.99);
        [h, 0., 0., wet]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn varied_shores_leave_a_buildable_start() {
        for terrain in Terrain::ALL.into_iter().skip(1) {
            for seed in [0, 1, 1764, 16_357, u32::MAX] {
                let shape = Watershed::new(seed, terrain);
                let mut wet = 0;
                let mut dry = 0;
                for y in -50..50 {
                    for x in -50..50 {
                        let p = vec2(x as f32, y as f32) * 102.;
                        let [h, _, _, moisture] = shape.sample(p);
                        assert!(h.is_finite() && (0.0..=1.).contains(&moisture));
                        if p.length() < 430. {
                            assert!(h > 3.6, "{terrain:?} {seed} {p} {h}");
                        }
                        wet += usize::from(h < 0.);
                        dry += usize::from(h > 4. && h < 80.);
                    }
                }
                assert!(
                    wet > 310 && dry > 2100,
                    "{terrain:?} {seed} wet {wet} dry {dry}"
                );
            }
        }
    }
}
