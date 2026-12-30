//! The same identity travels with a person through a move, a new job,
//! a birthday, a wardrobe change and a new family relationship.
use super::{
    Id,
    action::{Order, Task},
    clock::DAY,
    house::Spot,
};
use crate::land::hash;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

mod faces;
pub use faces::{FaceStyle, PORTRAITS};
mod feelings;
pub use feelings::Emotion;
mod history;
pub use history::{Cause, Memory, Venue};
pub type Rgb = [u8; 3];
pub const SKIN: &[Rgb] = &[
    [246, 212, 184],
    [231, 181, 150],
    [237, 192, 152],
    [220, 167, 118],
    [194, 136, 91],
    [172, 116, 77],
    [162, 96, 60],
    [140, 86, 63],
    [122, 76, 54],
    [104, 65, 47],
    [90, 57, 45],
    [78, 50, 42],
];
pub const HAIR: &[Rgb] = &[
    [32, 28, 26],
    [67, 44, 32],
    [116, 73, 48],
    [174, 102, 61],
    [226, 189, 133],
    [218, 210, 182],
    [135, 129, 118],
    [242, 237, 220],
    [145, 60, 54],
    [51, 67, 91],
    [103, 65, 102],
    [40, 109, 108],
];
pub const EYES: &[Rgb] = &[
    [86, 56, 40],
    [69, 106, 126],
    [80, 108, 80],
    [125, 92, 52],
    [55, 41, 35],
    [43, 104, 111],
    [130, 149, 168],
    [123, 142, 94],
];

macro_rules! options {
    ($name:ident { $($v:ident => $s:literal),* $(,)? })=>{
        #[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,Hash)]
        pub enum $name {$($v,)*}
        impl $name {
            pub const ALL:&[Self]=&[$(Self::$v,)*];
            pub fn name(self)->&'static str{match self{$(Self::$v=>$s,)*}}
        }
    }
}
pub(super) use options;

options!(Stage{Toddler=>"Toddler", Child=>"Child",Teen=>"Teen",Adult=>"Adult",Elder=>"Elder"});
impl Stage {
    pub fn at(age: u8) -> Self {
        match age {
            0..=4 => Self::Toddler,
            5..=12 => Self::Child,
            13..=17 => Self::Teen,
            18..=64 => Self::Adult,
            _ => Self::Elder,
        }
    }
    pub fn adult(self) -> bool {
        matches!(self, Self::Adult | Self::Elder)
    }
    pub fn student(self) -> bool {
        matches!(self, Self::Child | Self::Teen)
    }
}

options!(Hair{Crop=>"Close crop",Wave=>"Waves",Part=>"Side part",Coils=>"Short coils",Bob=>"Bob",Curl=>"Round curls",Bun=>"Top knot",Pony=>"Ponytail",Braid=>"Braids",Long=>"Long layers",Pixie=>"Pixie",Fringe=>"Fringe",Locks=>"Locs",Fade=>"Fade",Bald=>"Shaved",Twin=>"Two puffs"});
impl Hair {
    /// What people of this build and age often wear. Anything is allowed.
    fn usual(dice: &mut Dice, frame: u8, age: u8) -> Self {
        use Hair::*;
        if dice.roll(12) == 0 {
            return dice.pick(Self::ALL);
        }
        if frame < 50 {
            dice.pick(&[
                Wave, Bob, Curl, Bun, Pony, Braid, Long, Pixie, Fringe, Locks, Twin, Long, Bob,
            ])
        } else if age >= 60 {
            dice.pick(&[Crop, Part, Fade, Bald, Wave])
        } else {
            dice.pick(&[Crop, Wave, Part, Coils, Curl, Fade, Locks, Part, Crop])
        }
    }
}
options!(FacialHair{None=>"Clean",Stubble=>"Stubble",Mustache=>"Moustache",Goatee=>"Goatee",Beard=>"Full beard"});
options!(Glasses{None=>"None",Round=>"Round",Square=>"Square",Sun=>"Shades"});
options!(Hat{None=>"None",Beanie=>"Beanie",Cap=>"Baseball cap",Sun=>"Sun hat",Band=>"Headband"});
options!(Shirt{Tee=>"T-shirt",Button=>"Button down",Knit=>"Knit sweater",Hoodie=>"Hoodie",Polo=>"Polo",Blazer=>"Blazer",Coat=>"Long coat",Overalls=>"Overalls",Sweater=>"Cardigan",Stripe=>"Striped top",Dress=>"Day dress"});
options!(Bottom{Jeans=>"Denim",Pants=>"Trousers",Cuff=>"Chinos",Shorts=>"Shorts",Skirt=>"Skirt",Long=>"Long skirt",Jog=>"Joggers"});
// Order is the cloth material index shared with the shader.
options!(Print{Solid=>"Solid",Stripe=>"Stripes",Pin=>"Pinstripe",Check=>"Plaid",Dot=>"Polka dots",Flower=>"Floral",Twill=>"Twill",Rib=>"Rib knit",Band=>"Chest band",Chevron=>"Chevron",Weave=>"Herringbone",Side=>"Side stripe"});
impl Print {
    pub fn fits(self, top: bool) -> bool {
        match self {
            Self::Band | Self::Chevron => top,
            Self::Side => !top,
            _ => true,
        }
    }
}
options!(Shoe{Sneaker=>"Trainers",Boot=>"Boots",Oxford=>"Lace-ups",Slip=>"Slip-on",Trainer=>"High tops",Socks=>"Socks"});
options!(Attire{Casual=>"Everyday",Shift=>"Work",Sleep=>"Sleep",Sport=>"Active",Party=>"Occasion"});
mod personality;
pub use personality::Trait;
options!(Dream{Artist=>"Exhibit my work",Chef=>"Feed the neighbourhood",Community=>"Bring people together",Family=>"A happy household",Career=>"Lead a team",Athlete=>"Reach peak fitness",Scholar=>"Master a subject",Musician=>"Play a concert",Builder=>"Make a home",Gardener=>"Grow a harvest"});
options!(Talent{Cooking=>"Cooking",Craft=>"Handiness",Art=>"Art",Music=>"Music",Sport=>"Fitness",Garden=>"Gardening",Social=>"Conversation",Logic=>"Logic",Tech=>"Computing",Care=>"Caregiving"});
options!(Need{Food=>"Hunger",Rest=>"Energy",Clean=>"Hygiene",Bladder=>"Bladder",Company=>"Social",Fun=>"Fun",Health=>"Health"});
options!(Kin{Stranger=>"Acquaintance",Friend=>"Friend",Housemate=>"Housemate",Partner=>"Partner",Spouse=>"Spouse",Parent=>"Parent",Child=>"Child",Sibling=>"Sibling",Grand=>"Grandparent",Grandchild=>"Grandchild",Relative=>"Relative"});
impl Kin {
    pub fn opposite(self) -> Self {
        match self {
            Self::Parent => Self::Child,
            Self::Child => Self::Parent,
            Self::Grand => Self::Grandchild,
            Self::Grandchild => Self::Grand,
            x => x,
        }
    }
    pub fn family(self) -> bool {
        matches!(
            self,
            Self::Parent
                | Self::Child
                | Self::Grand
                | Self::Grandchild
                | Self::Sibling
                | Self::Relative
        )
    }
    pub fn couple(self) -> bool {
        matches!(self, Self::Partner | Self::Spouse)
    }
}
options!(Trade{
    None=>"Looking for work",Student=>"Student",Care=>"Healthcare",Teacher=>"Education",Chef=>"Kitchen",Retail=>"Retail",Office=>"Business",Factory=>"Engineering",Farm=>"Agriculture",Arts=>"Arts",Sport=>"Athletics",Civil=>"Public service",Freelance=>"Independent",Retired=>"Retired"
});
options!(Policy{Full=>"Independent",Help=>"Essentials",Manual=>"My directions"});
options!(Perk{Focus=>"Quick study",Rested=>"Deep sleep",Charm=>"Warm welcome",Budget=>"Smart shopper",Vital=>"Resilient"});
impl Perk {
    pub fn effect(self) -> &'static str {
        match self {
            Self::Focus => "Build skills 40% faster",
            Self::Rested => "Recover more energy in bed",
            Self::Charm => "Gain extra friendship",
            Self::Budget => "Save on daily activities",
            Self::Vital => "Stay healthier in poor air",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Outfit {
    pub top: Shirt,
    pub bottom: Bottom,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_print: Option<Print>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom_print: Option<Print>,
    pub shoes: Shoe,
    pub hat: Hat,
    pub main: Rgb,
    pub fabric: Rgb,
    pub footwear: Rgb,
    pub accent: Rgb,
    pub earrings: bool,
    pub watch: bool,
    pub necklace: bool,
}

impl Outfit {
    /// Previous saves describe a garment by its cut and colours. Resolve
    /// that design once before a dye change, so recolouring never rerolls it.
    pub fn prints(&self) -> (Print, Print) {
        use Print::*;
        let seed = self.main.iter().chain(&self.accent).fold(7u32, |h, &c| {
            h.wrapping_mul(31).wrapping_add(u32::from(c) >> 2)
        });
        let pick = |list: &[Print]| list[(seed >> 3) as usize % list.len()];
        let upper = self
            .top_print
            .filter(|p| p.fits(true))
            .unwrap_or_else(|| match self.top {
                Shirt::Stripe => Stripe,
                Shirt::Button => pick(&[Pin, Check, Check, Solid]),
                Shirt::Dress => pick(&[Flower, Dot, Flower, Check]),
                Shirt::Tee => pick(&[Solid, Solid, Dot, Stripe, Band]),
                Shirt::Polo => pick(&[Solid, Stripe, Solid]),
                Shirt::Knit => pick(&[Rib, Chevron, Rib]),
                Shirt::Sweater => Rib,
                Shirt::Blazer => pick(&[Solid, Pin, Weave]),
                Shirt::Coat => pick(&[Weave, Solid]),
                Shirt::Hoodie => Solid,
                Shirt::Overalls => pick(&[Stripe, Solid, Check]),
            });
        let lower = self
            .bottom_print
            .filter(|p| p.fits(false))
            .unwrap_or_else(|| match self.bottom {
                Bottom::Jeans => Twill,
                Bottom::Skirt | Bottom::Long => pick(&[Flower, Check, Dot, Solid]),
                Bottom::Jog => Side,
                _ => Solid,
            });
        (upper, lower)
    }
    pub fn recolored(&mut self, previous: Self) {
        if (previous.main, previous.accent) == (self.main, self.accent) {
            return;
        }
        let (a, b) = previous.prints();
        if previous.top == self.top {
            self.top_print.get_or_insert(a);
        }
        if previous.bottom == self.bottom {
            self.bottom_print.get_or_insert(b);
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Look {
    pub skin: Rgb,
    pub hair_tint: Rgb,
    pub eye: Rgb,
    pub lip: Rgb,
    pub hair: Hair,
    pub beard: FacialHair,
    pub glasses: Glasses,
    pub freckles: bool,
    pub blush: bool,
    pub height: u8,
    pub breadth: u8,
    pub build: u8,
    pub hips: u8,
    pub jaw: u8,
    pub cheeks: u8,
    pub nose: u8,
    pub lips: u8,
    pub eyebrows: u8,
    pub eye_size: u8,
    pub eye_gap: u8,
    pub closet: [Outfit; 5],
    pub wearing: Attire,
    /// Homes saved before these existed take them from the sliders above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<Features>,
}

macro_rules! features {
    ($($name:ident),*) => {
        /// Finer choices about a face and a body, each from 0 to 100.
        #[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
        #[serde(default)]
        pub struct Features {
            $(pub $name: u8,)*
            pub width: u8,
            pub opening: u8,
            pub lip_balance: u8,
            pub liner: u8,
            pub shadow: u8,
            pub gloss: u8,
            pub streaks: u8,
            pub shadow_tint: Rgb,
            pub streak: Rgb,
        }
        impl Default for Features {
            fn default() -> Self {
                Self {
                    $($name: 50,)*
                    width: 50,
                    opening: 50,
                    lip_balance: 50,
                    liner: 0,
                    shadow: 0,
                    gloss: 12,
                    streaks: 0,
                    shadow_tint: [122, 84, 92],
                    streak: [214, 170, 112],
                }
            }
        }
        impl Features {
            /// Everything which changes a shape. The rest is only paint.
            pub fn shape(&self) -> Vec<u8> {
                vec![$(self.$name,)* self.width, self.opening, self.lip_balance]
            }
            fn valid(&self) -> bool {
                self.shape().iter().all(|v| *v <= 100)
                    && [self.liner, self.shadow, self.gloss, self.streaks].iter().all(|v| *v <= 100)
            }
            fn roll(dice: &mut Dice) -> Self {
                Self { $($name: dice.shape(),)* ..Self::default() }
            }
        }
    }
}
// The first is soft at 0 and strong at 100.
features!(
    frame, tone, chest, length, chin, brow, bridge, wings, tip, mouth, tilt, depth, ears, arch
);

pub struct Dice(pub u32);
impl Dice {
    pub fn roll(&mut self, n: u32) -> u32 {
        self.0 = hash(self.0.wrapping_add(0x9311b763));
        self.0 % n
    }
    pub fn pick<T: Copy>(&mut self, options: &[T]) -> T {
        options[self.roll(options.len() as u32) as usize]
    }
    fn shape(&mut self) -> u8 {
        // Two throws, so that extremes are rare.
        (14 + self.roll(37) + self.roll(37)) as u8
    }
}

/// Colours which look well together: top, trousers or skirt, and a second
/// colour for prints and trimmings.
const OUTFITS: &[[u32; 3]] = &[
    [0x3f5a7a, 0xc9b896, 0xe8e2d4],
    [0xe9e3d6, 0x2f3d55, 0xb5473c],
    [0x8d3b3e, 0x3a4048, 0xe2cfae],
    [0x56705a, 0xbfae8c, 0xf0e8d4],
    [0xd99a3d, 0x34465f, 0xf5ecd8],
    [0x7a93a8, 0x46403c, 0xf2efe6],
    [0xc97f6c, 0x4b5a6a, 0xf3e3d0],
    [0x2d3a45, 0x8a8378, 0xc79a4a],
    [0xb9c4b4, 0x5c4a3c, 0x54705f],
    [0xd8b7ae, 0x5d6472, 0x8c4a58],
    [0x6b4a66, 0x2e3440, 0xd9c0cf],
    [0x9fb4c4, 0x3b4a66, 0xf4f0e8],
    [0xefe9dd, 0x7b5b42, 0x3e6a70],
    [0x2f6a6c, 0xd3c6ad, 0xe9b872],
    [0xa65a3a, 0x3f4a3f, 0xf0dcc0],
    [0x4a4e57, 0x24282f, 0xa9b6c4],
    [0xe2cd8f, 0x44566e, 0x7d8f63],
    [0x89a07c, 0x4a4036, 0xf3ead2],
    [0xc35a5e, 0xe6ddcb, 0x33405a],
    [0x5a6fa0, 0x2b303c, 0xe7d8b8],
    [0xf1d9d2, 0x8a6f86, 0xb35d74],
    [0x3c4f41, 0xa98c62, 0xd9d2bd],
];
fn rgb(c: u32) -> Rgb {
    let [_, r, g, b] = c.to_be_bytes();
    [r, g, b]
}
impl Look {
    pub fn new(dice: &mut Dice, age: u8) -> Self {
        let adult = age >= 13;
        // Mostly soft or strong, and now and then somewhere between.
        let frame = match dice.roll(9) {
            0..=3 => 14 + dice.roll(24),
            4..=7 => 62 + dice.roll(26),
            _ => 40 + dice.roll(20),
        } as u8;
        let soft = frame < 50;
        let closet = std::array::from_fn(|i| {
            use Shirt::*;
            let formal = i == 1 || i == 4;
            // Anybody may wear anything. Some choices are simply more usual.
            let free = dice.roll(14) == 0;
            let top = match i {
                1 if soft => dice.pick(&[Blazer, Button, Sweater, Dress]),
                1 => dice.pick(&[Blazer, Button, Polo]),
                2 => dice.pick(&[Tee, Knit, Stripe]),
                3 => dice.pick(&[Tee, Hoodie]),
                4 if soft => dice.pick(&[Dress, Dress, Blazer, Button]),
                4 => dice.pick(&[Blazer, Button, Blazer]),
                _ if free => dice.pick(Shirt::ALL),
                _ if soft => dice.pick(&[
                    Tee, Button, Knit, Sweater, Stripe, Dress, Overalls, Blazer, Hoodie,
                ]),
                _ => dice.pick(&[
                    Tee, Button, Knit, Hoodie, Polo, Stripe, Blazer, Coat, Sweater,
                ]),
            };
            let bottom = match i {
                2 | 3 => dice.pick(&[Bottom::Jog, Bottom::Shorts]),
                1 | 4 if soft => dice.pick(&[Bottom::Pants, Bottom::Skirt]),
                1 | 4 => Bottom::Pants,
                _ if free => dice.pick(Bottom::ALL),
                _ if soft => dice.pick(&[
                    Bottom::Jeans,
                    Bottom::Skirt,
                    Bottom::Cuff,
                    Bottom::Long,
                    Bottom::Pants,
                    Bottom::Jeans,
                ]),
                _ => dice.pick(&[
                    Bottom::Jeans,
                    Bottom::Cuff,
                    Bottom::Pants,
                    Bottom::Shorts,
                    Bottom::Jeans,
                ]),
            };
            let [main, fabric, accent] = dice.pick(OUTFITS).map(rgb);
            Outfit {
                top,
                bottom,
                top_print: None,
                bottom_print: None,
                shoes: if formal {
                    dice.pick(&[Shoe::Oxford, Shoe::Slip])
                } else if i == 3 {
                    Shoe::Sneaker
                } else {
                    let daytime = dice.pick(&[
                        Shoe::Sneaker,
                        Shoe::Boot,
                        Shoe::Oxford,
                        Shoe::Slip,
                        Shoe::Trainer,
                    ]);
                    if i == 2 { Shoe::Socks } else { daytime }
                },
                hat: if i == 3 && dice.roll(3) == 0 {
                    Hat::Band
                } else {
                    Hat::None
                },
                main,
                fabric: if bottom == Bottom::Jeans {
                    rgb(dice.pick(&[0x3b4f6e, 0x2b3a54, 0x5f7690, 0x33373f]))
                } else {
                    fabric
                },
                footwear: rgb(
                    dice.pick(&[0x5a3a28, 0x2a2624, 0x8a6240, 0xd8d2c6, 0x3f4756, 0x6d2f2c])
                ),
                accent,
                earrings: dice.roll(10) < (if soft { 6 } else { 1 }) && i != 2,
                watch: (formal || dice.roll(4) == 0) && i != 2,
                necklace: dice.roll(10) < (if soft { 3 } else { 1 }) && i != 2,
            }
        });
        let tan = dice.roll(SKIN.len() as u32) as usize;
        let dark = tan >= 5 && dice.roll(12) > 0;
        let mut look = Self {
            skin: SKIN[tan],
            hair_tint: if age >= 65 {
                dice.pick(&HAIR[5..8])
            } else if dark {
                dice.pick(&[HAIR[0], HAIR[0], HAIR[1]])
            } else {
                dice.pick(&HAIR[..6])
            },
            eye: if dark {
                dice.pick(&[EYES[0], EYES[4], EYES[4], EYES[3]])
            } else {
                dice.pick(EYES)
            },
            lip: [160, 83, 76],
            hair: Hair::usual(dice, frame, age),
            beard: if age >= 20 && frame > 55 && dice.roll(5) < 2 {
                dice.pick(FacialHair::ALL)
            } else {
                FacialHair::None
            },
            glasses: if dice.roll(6) == 0 {
                dice.pick(&[Glasses::Round, Glasses::Square])
            } else {
                Glasses::None
            },
            freckles: tan < 5 && dice.roll(4) == 0,
            blush: soft && adult && dice.roll(3) == 0,
            height: (dice.shape() as i32 + (frame as i32 - 50) / 3).clamp(0, 100) as u8,
            breadth: dice.shape(),
            build: dice.shape(),
            hips: dice.shape(),
            jaw: dice.shape(),
            cheeks: dice.shape(),
            nose: dice.shape(),
            lips: dice.shape(),
            eyebrows: dice.shape(),
            eye_size: dice.shape(),
            eye_gap: dice.shape(),
            closet,
            wearing: Attire::Casual,
            face: Some(Features {
                frame,
                liner: if soft && adult {
                    dice.roll(60) as u8
                } else {
                    0
                },
                shadow: if soft && adult && dice.roll(2) == 0 {
                    20 + dice.roll(35) as u8
                } else {
                    0
                },
                gloss: if soft { 20 + dice.roll(50) as u8 } else { 6 },
                ..Features::roll(dice)
            }),
        };
        // Keep face sampling independent of the sequence of names, traits and kin.
        FaceStyle::generate(&mut look, Dice(hash(dice.0 ^ 0x7163fb2d)));
        look
    }
    pub fn valid(&self) -> bool {
        [
            self.height,
            self.breadth,
            self.build,
            self.hips,
            self.jaw,
            self.cheeks,
            self.nose,
            self.lips,
            self.eyebrows,
            self.eye_size,
            self.eye_gap,
        ]
        .iter()
        .all(|v| *v <= 100)
            && self.face.is_none_or(|f| f.valid())
    }
    /// The finer features, or for an older save, some which follow from the
    /// sliders and never change.
    pub fn features(&self) -> Features {
        self.face.unwrap_or_else(|| {
            let seed = [self.jaw, self.nose, self.cheeks, self.eye_gap]
                .iter()
                .fold(self.height as u32, |h, &v| h.wrapping_mul(101) + v as u32);
            let frame = 50 + (self.breadth as i32 - self.hips as i32) * 3 / 5;
            Features {
                frame: frame.clamp(8, 92) as u8,
                ..Features::roll(&mut Dice(seed))
            }
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub first: String,
    pub last: String,
    pub pronouns: String,
    pub age: u8,
    pub traits: [Trait; 3],
    #[serde(default)]
    pub extra_traits: [Option<Trait>; 2],
    pub dream: Dream,
    pub look: Look,
}

pub const FIRST: &[&str] = &[
    "Ana", "Mirek", "Leo", "Aria", "Toby", "Lena", "Sam", "Ali", "Jo", "Jules", "Su", "Emil",
    "Val", "Piper", "Luca", "Marta", "Luis", "Nia", "Sora", "Alex", "Ira", "Han", "Avery", "Brook",
    "Cleo", "Bea", "Kit", "Cameron", "Ren", "Theo", "Omar", "Malik", "Amara", "Arlo", "Issa",
    "Ivy", "Rin", "June", "Alba", "Remy", "Blair", "Asha", "Mika", "Gus", "Lou", "Dara", "Mina",
    "Max", "Iris", "Ellis", "Nico", "Maya", "Oscar", "Amani", "Greta", "Rory", "Lola", "Sophie",
    "Ada", "Flor", "Lily", "Eden", "Mei", "Kiran",
];
pub const SURNAMES: &[&str] = &[
    "Ortega", "Clarke", "Lin", "Kim", "Okafor", "Khan", "Patel", "Santos", "Reed", "Rossi", "Mori",
    "Hayes", "Sato", "Kimani", "Hill", "Marin", "Lim", "Rose", "Chen", "Mendes", "Silva", "Wells",
    "Park", "Kumar", "Brown", "Ivers", "James", "Fox", "Rivers", "Alves", "Grant", "Nguyen",
    "Davis", "Moreau", "Vega", "King", "Dubois", "Bowen", "Scott", "Baker",
];

impl Profile {
    pub fn new(dice: &mut Dice, age: u8) -> Self {
        let mut traits = [Trait::Calm; 3];
        for i in 0..3 {
            loop {
                let t = dice.pick(Trait::ALL);
                if traits[..i]
                    .iter()
                    .all(|&other| t != other && !t.conflicts(other))
                {
                    traits[i] = t;
                    break;
                }
            }
        }
        let look = Look::new(dice, age);
        // Usual rather than certain. The player is free to change either.
        let pronouns = match (dice.roll(100), look.features().frame) {
            (0..=11, _) => "they/them",
            (12..=17, 0..50) | (18.., 50..) => "he/him",
            _ => "she/her",
        };
        Self {
            first: dice.pick(FIRST).to_string(),
            last: dice.pick(SURNAMES).to_string(),
            age,
            pronouns: pronouns.into(),
            traits,
            extra_traits: [None, None],
            dream: dice.pick(Dream::ALL),
            look,
        }
    }
    pub fn name(&self) -> String {
        format!("{} {}", self.first, self.last)
    }
    pub fn stage(&self) -> Stage {
        Stage::at(self.age)
    }
    pub fn has(&self, t: Trait) -> bool {
        self.traits.contains(&t) || self.extra_traits.contains(&Some(t))
    }
    pub fn valid(&self) -> Result<(), &'static str> {
        if [&self.first, &self.last, &self.pronouns].iter().any(|s| {
            s.trim().is_empty() || s.chars().count() > 24 || s.chars().any(char::is_control)
        }) {
            return Err("Use 1–24 characters for each name and pronouns");
        }
        if self.age > 105 || !self.look.valid() {
            return Err("Choose an age and body measurements within range");
        }
        for i in 0..5 {
            let Some(t) = self.trait_at(i) else {
                continue;
            };
            if (0..i).any(|j| self.trait_at(j).is_some_and(|q| t == q || t.conflicts(q))) {
                return Err("Choose different traits that fit together");
            }
        }
        Ok(())
    }
}

/// Relation is how the observer describes the other person.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bond {
    pub other: Id,
    pub relation: Kin,
    pub warmth: i16,
    pub trust: i16,
    pub romance: i16,
    pub favors: i16,
    pub last_met: u64,
}
impl Bond {
    pub fn new(other: Id, relation: Kin) -> Self {
        let warm = if relation.couple() {
            75
        } else if relation.family() {
            65
        } else if relation == Kin::Stranger {
            14
        } else {
            38
        };
        Self {
            other,
            relation,
            warmth: warm,
            trust: warm - 4,
            romance: if relation.couple() { 61 } else { 0 },
            favors: 0,
            last_met: 0,
        }
    }
    pub fn adjust(&mut self, warmth: i16, trust: i16, romance: i16, now: u64) {
        self.warmth = (self.warmth + warmth).clamp(-100, 100);
        self.trust = (self.trust + trust).clamp(-100, 100);
        self.romance = (self.romance + romance).clamp(0, 100);
        self.last_met = now;
        if self.relation == Kin::Stranger && self.warmth >= 35 {
            self.relation = Kin::Friend;
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Career {
    pub trade: Trade,
    pub grade: u8,
    pub score: i16,
    pub days: u32,
    pub missed: u16,
    pub last_shift: Option<u64>,
    pub leave: u8,
    #[serde(default)]
    pub day: super::family::Workday,
}

impl Career {
    pub fn new(trade: Trade) -> Self {
        Self {
            trade,
            grade: 1,
            score: 30,
            days: 0,
            missed: 0,
            last_shift: None,
            leave: 2,
            day: Default::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActRecord {
    pub act: super::action::Act,
    pub when: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Person {
    pub id: Id,
    pub bio: Profile,
    pub bonds: Vec<Bond>,
    pub memories: VecDeque<Memory>,
    #[serde(default)]
    pub history: VecDeque<Memory>,
    #[serde(default)]
    pub recent: VecDeque<ActRecord>,
    pub needs: [f32; 7],
    pub skills: [u32; 10],
    #[serde(default)]
    pub practice: [super::family::Practice; 10],
    pub work: Career,
    pub autonomy: Policy,
    pub queue: VecDeque<Order>,
    pub task: Option<Task>,
    pub at: Spot,
    pub facing: u8,
    pub birthday: u16,
    #[serde(default)]
    pub wishes: super::family::Wishes,
    #[serde(default)]
    pub projects: super::family::Board,
    pub dreams: u16,
    pub points: u16,
    pub perks: Vec<Perk>,
    pub aspiration: u16,
    pub last_goal: u64,
    pub last_idle: u64,
    pub last_meal: u64,
    pub sick: bool,
    pub retired_at: Option<u64>,
    pub outfit_lock: bool,
}

impl Person {
    pub fn new(id: Id, bio: Profile, at: Spot, job: Trade, now: u64) -> Self {
        let work = match bio.stage() {
            Stage::Toddler => Trade::None,
            Stage::Child | Stage::Teen => Trade::Student,
            Stage::Elder => Trade::Retired,
            _ => job,
        };
        let mut dice = Dice(hash(id as u32));
        let needs = std::array::from_fn(|i| match i {
            6 => 94.,
            1 if now % DAY >= 1200 => 32.,
            _ => 54. + dice.roll(40) as f32,
        });
        let skills = std::array::from_fn(|_| dice.roll(if bio.age < 10 { 20 } else { 160 }));
        Self {
            id,
            bio,
            bonds: Vec::new(),
            memories: VecDeque::new(),
            history: VecDeque::new(),
            recent: VecDeque::new(),
            needs,
            skills,
            practice: Default::default(),
            work: Career::new(work),
            autonomy: Policy::Full,
            queue: VecDeque::new(),
            task: None,
            at,
            facing: 2,
            birthday: dice.roll(22) as u16,
            dreams: 0,
            wishes: Default::default(),
            projects: Default::default(),
            points: 0,
            perks: Vec::new(),
            aspiration: 0,
            last_goal: now,
            last_idle: now.saturating_sub(60),
            last_meal: now.saturating_sub(135),
            sick: false,
            retired_at: None,
            outfit_lock: false,
        }
    }
    pub fn has(&self, t: Trait) -> bool {
        self.bio.has(t)
    }
    pub fn need(&self, n: Need) -> f32 {
        self.needs[n as usize]
    }
    pub fn satisfy(&mut self, n: Need, v: f32) {
        let v = self.need(n) + v;
        self.needs[n as usize] = v.clamp(0., 100.);
    }
    pub fn bond(&self, other: Id) -> Option<&Bond> {
        self.bonds.iter().find(|b| b.other == other)
    }
    pub fn bond_mut(&mut self, other: Id) -> &mut Bond {
        if let Some(i) = self.bonds.iter().position(|b| b.other == other) {
            return &mut self.bonds[i];
        }
        self.bonds.push(Bond::new(other, Kin::Stranger));
        self.bonds.last_mut().unwrap()
    }
    pub fn perk(&self, k: Perk) -> bool {
        self.perks.contains(&k)
    }
    pub fn mood(&self, now: u64) -> i32 {
        self.mood_parts(now).total()
    }
    pub fn feeling(&self, now: u64) -> &'static str {
        if self.sick {
            return "Unwell";
        }
        if self.need(Need::Food) < 12. {
            return "Famished";
        }
        if self.need(Need::Rest) < 12. {
            return "Exhausted";
        }
        if self.need(Need::Company) < 15. {
            return "Lonely";
        }
        if self.hurting(now) && self.mood(now) < 62 {
            return "Grieving";
        }
        match self.mood(now) {
            0..=28 => "Miserable",
            29..=45 => "Tense",
            46..=60 => "Okay",
            61..=76 => "Content",
            77..=89 => "Happy",
            _ => "Thriving",
        }
    }
    pub fn repeated(&self, act: super::action::Act, now: u64, within: u64) -> bool {
        self.recent
            .iter()
            .any(|r| r.act == act && now.saturating_sub(r.when) < within)
    }
    pub fn level(&self, t: Talent) -> u8 {
        ((self.skills[t as usize] as f32 / 100.).sqrt() as u8).min(10)
    }
    pub fn learn(&mut self, t: Talent, amount: u32, now: u64) -> bool {
        let related = self.bio.personality().any(|v| v.talent() == t);
        let n = amount
            + if related { amount / 2 } else { 0 }
            + if self.perk(Perk::Focus) {
                amount * 2 / 5
            } else {
                0
            };
        let start = self.level(t);
        self.skills[t as usize] = self.skills[t as usize].saturating_add(n).min(10000);
        let end = self.level(t);
        if end > start {
            self.record(
                now,
                format!("Reached {} level {end}", t.name()),
                6,
                if end >= 10 {
                    Cause::Mastery(t)
                } else {
                    Cause::Daily
                },
                None,
                Venue::Home,
            );
            self.points = self.points.saturating_add(10);
        }
        end > start
    }
    pub fn outfit(&self) -> Attire {
        if !self.outfit_lock
            && let Some(task) = &self.task
            && let Some(style) = task.order.act.outfit()
        {
            return style;
        }
        self.bio.look.wearing
    }
    pub fn valid(&self, now: u64) -> bool {
        self.bio.valid().is_ok()
            && self.needs.iter().all(|v| (0.0..=100.).contains(v))
            && self.skills.iter().all(|&v| v <= 10000)
            && self.bonds.len() <= 2048
            && self.bonds.iter().all(|b| {
                (-100..=100).contains(&b.warmth)
                    && (-100..=100).contains(&b.trust)
                    && (0..=100).contains(&b.romance)
                    && (-100..=100).contains(&b.favors)
            })
            && self.memories.len() <= 28
            && self
                .memories
                .iter()
                .chain(&self.history)
                .all(|m| m.valid(now))
            && self.wishes.valid(now)
            && self.projects.valid(now)
            && self
                .practice
                .iter()
                .zip(Talent::ALL)
                .all(|(b, &t)| b.valid(t, now))
            && self.history.len() <= 48
            && self.recent.len() <= 14
            && self.recent.iter().all(|r| r.when <= now)
            && self.work.day.valid()
            && self.work.grade > 0
            && self.work.grade <= 10
            && (-100..=110).contains(&self.work.score)
            && self.queue.len() <= 8
            && self.queue.iter().all(|o| o.coherent())
            && self.task.as_ref().is_none_or(|t| t.order.coherent())
            && self.facing < 4
            && self.birthday <= 365
            && self.perks.len() <= Perk::ALL.len()
    }
}

#[cfg(test)]
mod cloth_tests {
    use super::*;
    #[test]
    fn earlier_designs_and_deliberately_selected_prints_survive_a_dye_change() {
        let mut dice = Dice(13);
        for age in [3, 10, 15, 35, 69] {
            let l = Look::new(&mut dice, age);
            for mut o in l.closet {
                let json = serde_json::to_value(o).unwrap();
                assert!(json.get("top_print").is_none() && json.get("bottom_print").is_none());
                let old: Outfit = serde_json::from_value(json).unwrap();
                o.main = [92, 33, 162];
                o.accent = [241, 239, 105];
                o.recolored(old);
                assert_eq!(o.prints(), old.prints());
                o.top_print = Some(Print::Flower);
                o.bottom_print = Some(Print::Pin);
                let saved = serde_json::to_string(&o).unwrap();
                let mut restored: Outfit = serde_json::from_str(&saved).unwrap();
                restored.accent = [34, 11, 52];
                restored.recolored(o);
                assert_eq!(restored.prints(), (Print::Flower, Print::Pin));
            }
        }
    }
}
