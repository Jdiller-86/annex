//! A street's visual family is resolved once when the parcel is meshed.
//! Rents, job counts, build steps and the saved lot never depend on it.
use super::{Plan, color, hash};
use crate::land::noise;
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Style {
    #[default]
    Auto,
    Heritage,
    Contemporary,
    Garden,
}

/// Geometry always gets a concrete family, including on unassigned streets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Family {
    Heritage,
    Contemporary,
    Garden,
}

impl Style {
    pub(super) fn family(self, seed: u32, front: Vec2) -> Family {
        match self {
            Self::Heritage => Family::Heritage,
            Self::Contemporary => Family::Contemporary,
            Self::Garden => Family::Garden,
            Self::Auto => {
                // Competing smooth fields make irregular neighbourhoods a few
                // blocks wide. Sample the street centre, which survives widening
                // and is common to the two sides of a street.
                let p = front / 224.;
                let clay = noise(p, seed ^ 0x1827_91bd);
                let glass = noise(p, seed ^ 0xe7ac_456b);
                let grove = noise(p, seed ^ 0x95f6_87ce);
                if clay >= glass && clay >= grove {
                    Family::Heritage
                } else if glass >= grove {
                    Family::Contemporary
                } else {
                    Family::Garden
                }
            }
        }
    }
}

impl Family {
    /// Keep finishes in related pairs (wall and roof) with independent
    /// highlights. Retain a little of the local brick/stone and wealth tint.
    pub(super) fn finish(self, mut p: Plan, seed: u32) -> Plan {
        let (surfaces, paint) = match self {
            Self::Heritage => (
                [
                    (0xa6543c, 0x414753),
                    (0xe0bb88, 0x993f2b),
                    (0x873f32, 0x355858),
                    (0xc97750, 0x45434c),
                    (0xd7bc9e, 0x536067),
                    (0x984735, 0x784132),
                ],
                [0x274c49, 0x804031, 0x273e53, 0xb88a47, 0x65343a],
            ),
            Self::Contemporary => (
                [
                    (0xe3e7e6, 0x283540),
                    (0x536b7a, 0xbac9d1),
                    (0xf6f4ec, 0x3b4c53),
                    (0xb0c9cb, 0x28303b),
                    (0x424c57, 0xebedef),
                    (0xb5c0cd, 0x323843),
                ],
                [0x156d78, 0xb75b32, 0x204160, 0xba8432, 0x2b353e],
            ),
            Self::Garden => (
                [
                    (0xe9dabe, 0x415d4e),
                    (0x96a581, 0x456c62),
                    (0xf6e2b7, 0x59785c),
                    (0xd3975e, 0x385c58),
                    (0xe8e4d3, 0x59734a),
                    (0xdac3a4, 0x57706e),
                ],
                [0x386851, 0xb46b41, 0x487269, 0xb8913b, 0x72472e],
            ),
        };
        let (wall, tile) = surfaces[hash(seed ^ 0xb0a7) as usize % surfaces.len()];
        let accent = paint[hash(seed ^ 0xe2f9) as usize % paint.len()];
        p.wall = p.wall.lerp(color(wall), 0.80);
        p.tile = p.tile.lerp(color(tile), 0.86);
        p.accent = p.accent.lerp(color(accent), 0.81);
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    #[test]
    fn automatic_streets_are_local_seeded_and_reproducible() {
        let mut same = 0;
        let mut changed = 0;
        let mut counts = [0; 3];
        for x in -50..50 {
            for z in -50..50 {
                let front = vec2(x as f32 * 64., z as f32 * 64.);
                let family = Style::default().family(1764, front);
                counts[family as usize] += 1;
                same += i32::from(Style::Auto.family(1764, front + Vec2::X * 26.) == family);
                changed += i32::from(Style::Auto.family(5942, front) != family);
            }
        }
        assert!(same > 8_000 && changed > 5_000, "{same} {changed}");
        assert!(counts.iter().all(|&n| n > 2_000), "{counts:?}");
        for style in [
            Style::Auto,
            Style::Heritage,
            Style::Contemporary,
            Style::Garden,
        ] {
            let json = serde_json::to_string(&style).unwrap();
            assert_eq!(serde_json::from_str::<Style>(&json).unwrap(), style);
        }
    }
}
