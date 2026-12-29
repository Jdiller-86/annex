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
    /// An older address can survive a newer subdivision or a single plot
    /// can be rebuilt. The block still sets the dominant style. Never
    /// override a district chosen by its mayor, or depend on build order.
    pub(super) fn infill(self, address: u32) -> Self {
        if self != Self::Auto {
            return self;
        }
        match hash(address ^ 0x4a9e_3b07) % 10 {
            0 => Self::Heritage,
            1 => Self::Contemporary,
            2 => Self::Garden,
            _ => Self::Auto,
        }
    }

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
            // One limited set of stone, brick, metal and roof colours runs
            // through all three families, so mixed blocks sit together.
            Self::Heritage => (
                [
                    (0xa8614a, 0x4b4e55),
                    (0xd9bd94, 0x8a4a35),
                    (0x8d4a3b, 0x44504f),
                    (0xc08a63, 0x4a484b),
                    (0xcfbda0, 0x575d62),
                    (0x9a5643, 0x6e4a3b),
                ],
                [0x34504c, 0x7d4636, 0x33465a, 0xab8650, 0x633a3c],
            ),
            Self::Contemporary => (
                [
                    (0xd9d6cc, 0x3c464d),
                    (0x8f9ca3, 0x9da6a8),
                    (0xe6dfcf, 0x4a5357),
                    (0xb7bdb8, 0x3b4147),
                    (0x9c8f7f, 0x5b5a57),
                    (0xc2beb3, 0x454a50),
                ],
                [0x2f6b72, 0xa65f3d, 0x35506b, 0xa8803f, 0x3d4650],
            ),
            Self::Garden => (
                [
                    (0xddcfb2, 0x5c665c),
                    (0xa9a78c, 0x6d4f41),
                    (0xe3d3ae, 0x7c5442),
                    (0xc4966b, 0x4f5a58),
                    (0xd8d3c2, 0x5f6b56),
                    (0xcdb99b, 0x67564a),
                ],
                [0x4c6655, 0xa0664a, 0x536c70, 0xa5873f, 0x6b4a36],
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
    fn mixed_age_houses_respect_style_and_keep_a_local_majority() {
        let front = vec2(320., 160.);
        let mut same = 0;
        let mut counts = [0; 3];
        let local = Style::Auto.family(1764, front);
        for address in 0..1000 {
            let style = Style::Auto.infill(address);
            let f = style.family(1764, front);
            counts[f as usize] += 1;
            same += u32::from(f == local);
            for fixed in [Style::Heritage, Style::Garden, Style::Contemporary] {
                assert_eq!(fixed.infill(address), fixed);
            }
        }
        assert!((740..=860).contains(&same));
        assert!(counts.iter().all(|&n| n >= 60));
    }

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
