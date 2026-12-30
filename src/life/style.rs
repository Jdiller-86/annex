//! Restyling. Any part of a piece of furniture can be given its own colour
//! and material, chosen from the same shelf for everything in the shop.
use serde::{Deserialize, Serialize};

/// Which part of a design a piece belongs to. Fittings which are never
/// restyled, such as glass, bulbs and dials, have none.
pub const PARTS: [&str; 4] = ["Main", "Frame", "Trim", "Accent"];

macro_rules! materials {
    ($($id:ident $name:literal $group:ident $kind:literal $print:literal;)*) => {
        /// The key is part of a save.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Stuff { #[default] $($id,)* }
        pub const STUFFS: &[Stuff] = &[$(Stuff::$id,)*];
        impl Stuff {
            pub fn name(self) -> &'static str { match self { $(Self::$id => $name,)* } }
            pub fn group(self) -> Group { match self { $(Self::$id => Group::$group,)* } }
            /// How the shader paints it, and the print on it.
            pub fn paint(self) -> (u8, u8) { match self { $(Self::$id => ($kind, $print),)* } }
        }
    };
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Cloth,
    Pattern,
    Solid,
}

/// The area and material that can actually be changed, taken directly from the model.
#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub struct Part {
    pub seen: bool,
    pub rgb: [u8; 3],
    pub recoat: bool,
    pub group: Option<Group>,
}
// The first entry keeps whatever the piece was designed with.
materials! {
    AsMade "As designed" Solid 0 0;
    Linen "Linen" Cloth 2 0;
    Velvet "Velvet" Cloth 2 6;
    Boucle "Bouclé" Cloth 2 15;
    Corduroy "Corduroy" Cloth 2 7;
    Knit "Chunky knit" Cloth 2 16;
    Quilted "Quilted" Cloth 2 19;
    Leather "Leather" Solid 6 0;
    Herringbone "Herringbone" Pattern 2 1;
    Houndstooth "Houndstooth" Cloth 2 21;
    Ticking "Ticking stripe" Cloth 2 2;
    Stripe "Broad stripe" Cloth 2 17;
    Check "Window check" Cloth 2 4;
    Gingham "Gingham" Pattern 2 8;
    Tartan "Tartan" Pattern 2 14;
    Dots "Polka dots" Pattern 2 5;
    Stars "Stars" Pattern 2 12;
    Floral "Cottage floral" Pattern 2 3;
    Leaves "Fern leaves" Pattern 2 13;
    Damask "Damask" Pattern 2 9;
    Chevron "Chevron" Pattern 2 10;
    Tiles "Geometric" Pattern 2 11;
    Ikat "Ikat" Pattern 2 18;
    Leopard "Leopard" Pattern 2 20;
    Timber "Natural timber" Solid 1 0;
    Painted "Satin paint" Solid 0 0;
    Lacquer "Gloss lacquer" Solid 4 0;
    Cane "Cane weave" Cloth 20 22;
    Wicker "Wicker" Solid 20 23;
    Marble "Marble" Solid 19 0;
    Terrazzo "Terrazzo" Solid 19 1;
    Concrete "Concrete" Solid 19 2;
    Granite "Granite" Solid 19 3;
    Metal "Brushed metal" Solid 3 0;
    Chrome "Polished metal" Solid 10 0;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Coat {
    pub rgb: [u8; 3],
    pub stuff: Stuff,
}
/// What the player changed about one piece, part by part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Look(pub [Option<Coat>; 4]);
impl Look {
    pub fn plain(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

impl Look {
    pub fn swatch(&self, base: u8) -> u8 {
        let Some(coat) = self.0[0] else { return base };
        let [r, g, b] = coat.rgb;
        let rgb = u32::from_be_bytes([0, r, g, b]);
        super::catalogue::FINISHES
            .iter()
            .position(|(_, value)| *value == rgb)
            .map_or(base, |i| i as u8)
    }
    /// A quick swatch in the shop changes just the primary dye.
    pub fn with_finish(mut self, finish: u8) -> Self {
        let [_, r, g, b] = super::catalogue::FINISHES[finish as usize].1.to_be_bytes();
        if let Some(p) = &mut self.0[0] {
            p.rgb = [r, g, b];
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{catalogue::SHOP, model::Model};
    #[test]
    fn design_options_touch_only_the_chosen_part() {
        let mut fixed = vec![];
        for &product in SHOP {
            let info = Model::finishes(product, 8);
            let base = Model::furniture(product, 8, true, 100);
            if info.iter().all(|p| !p.seen) {
                fixed.push(product);
            }
            for (i, p) in info.into_iter().enumerate() {
                if !p.seen {
                    continue;
                }
                let mut style = Look::default();
                style.0[i] = Some(Coat {
                    rgb: [19, 61, 157],
                    stuff: Stuff::Tartan,
                });
                let changed = Model::styled(product, 8, &style, true, 100);
                let mut diff = 0;
                assert_eq!(base.parts.len(), changed.parts.len());
                for (a, b) in base.parts.iter().zip(&changed.parts) {
                    assert_eq!((a.at, a.rot, a.size), (b.at, b.rot, b.size));
                    if a.paint.0 != b.paint.0 || a.paint.1 != b.paint.1 || a.extra != b.extra {
                        assert_eq!(a.paint.owner(), Some(i));
                        diff += 1;
                    }
                }
                assert!(diff > 0, "{product:?}, {i} no visible change");
            }
        }
        assert!(fixed.is_empty(), "No active design part for {fixed:?}");
        for group in [Group::Cloth, Group::Pattern, Group::Solid] {
            assert!(STUFFS.iter().filter(|s| s.group() == group).count() <= 12);
        }
    }
}
