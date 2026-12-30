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
    Solid,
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
    Leather "Leather" Cloth 6 0;
    Herringbone "Herringbone" Cloth 2 1;
    Houndstooth "Houndstooth" Cloth 2 21;
    Ticking "Ticking stripe" Cloth 2 2;
    Stripe "Broad stripe" Cloth 2 17;
    Check "Window check" Cloth 2 4;
    Gingham "Gingham" Cloth 2 8;
    Tartan "Tartan" Cloth 2 14;
    Dots "Polka dots" Cloth 2 5;
    Stars "Stars" Cloth 2 12;
    Floral "Cottage floral" Cloth 2 3;
    Leaves "Fern leaves" Cloth 2 13;
    Damask "Damask" Cloth 2 9;
    Chevron "Chevron" Cloth 2 10;
    Tiles "Geometric" Cloth 2 11;
    Ikat "Ikat" Cloth 2 18;
    Leopard "Leopard" Cloth 2 20;
    Timber "Natural timber" Solid 1 0;
    Painted "Satin paint" Solid 0 0;
    Lacquer "Gloss lacquer" Solid 4 0;
    Cane "Cane weave" Solid 20 22;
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
