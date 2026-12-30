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
    [113, 68, 48],
    [89, 54, 39],
    [71, 43, 38],
    [62, 41, 37],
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
options!(FacialHair{None=>"Clean",Stubble=>"Stubble",Mustache=>"Moustache",Goatee=>"Goatee",Beard=>"Full beard"});
options!(Glasses{None=>"None",Round=>"Round",Square=>"Square",Sun=>"Shades"});
options!(Hat{None=>"None",Beanie=>"Beanie",Cap=>"Baseball cap",Sun=>"Sun hat",Band=>"Headband"});
options!(Shirt{Tee=>"T-shirt",Button=>"Button down",Knit=>"Knit sweater",Hoodie=>"Hoodie",Polo=>"Polo",Blazer=>"Blazer",Coat=>"Long coat",Overalls=>"Overalls",Sweater=>"Cardigan",Stripe=>"Striped top",Dress=>"Day dress"});
options!(Bottom{Jeans=>"Denim",Pants=>"Trousers",Cuff=>"Chinos",Shorts=>"Shorts",Skirt=>"Skirt",Long=>"Long skirt",Jog=>"Joggers"});
options!(Shoe{Sneaker=>"Trainers",Boot=>"Boots",Oxford=>"Lace-ups",Slip=>"Slip-on",Trainer=>"High tops"});
options!(Attire{Casual=>"Everyday",Shift=>"Work",Sleep=>"Sleep",Sport=>"Active",Party=>"Occasion"});
options!(Trait{
    Creative=>"Creative",Athletic=>"Athletic",Bookish=>"Bookish",Social=>"Outgoing",Shy=>"Reserved",Tidy=>"Orderly",Maker=>"Inventive",Foodie=>"Food lover",
    Outdoors=>"Outdoorsy",Driven=>"Ambitious",Music=>"Musical",Caring=>"Caring",Night=>"Night owl",Thrifty=>"Thrifty",Playful=>"Playful",Calm=>"Easygoing"
});
impl Trait {
    pub fn hint(self) -> &'static str {
        match self {
            Self::Creative => "Finds inspiration in art. Learns painting faster.",
            Self::Athletic => "Chooses exercise and builds fitness faster.",
            Self::Bookish => "Wants quiet reading and learns logic faster.",
            Self::Social => "Needs more company. Makes friends easily.",
            Self::Shy => "Enjoys solitude and tires less of being alone.",
            Self::Tidy => "Notices a mess and cleans it without being asked.",
            Self::Maker => "Tackles repairs and learns to craft quickly.",
            Self::Foodie => "Cooks from scratch. Meals lift their spirits.",
            Self::Outdoors => "Looks after plants and enjoys a day at the park.",
            Self::Driven => "Works towards promotions more quickly.",
            Self::Music => "Practises often and learns music faster.",
            Self::Caring => "Checks on loved ones and gives better care.",
            Self::Night => "Stays up late and needs less energy after dark.",
            Self::Thrifty => "Spends less on ingredients and day trips.",
            Self::Playful => "Loves games. Needs more fun during the day.",
            Self::Calm => "Recovers from bad news more easily.",
        }
    }
}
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
}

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
        (24 + self.roll(54)) as u8
    }
}

fn cloth(k: usize) -> Rgb {
    let [_, r, g, b] = super::catalogue::FINISHES[k].1.to_be_bytes();
    [r, g, b]
}
impl Look {
    pub fn new(dice: &mut Dice, age: u8) -> Self {
        let closet = std::array::from_fn(|i| {
            let formal = i == 1 || i == 4;
            let top = match i {
                1 => dice.pick(&[Shirt::Blazer, Shirt::Button, Shirt::Polo]),
                2 => Shirt::Knit,
                3 => Shirt::Tee,
                4 => dice.pick(&[Shirt::Blazer, Shirt::Dress, Shirt::Button]),
                _ => dice.pick(Shirt::ALL),
            };
            let bottom = if formal {
                Bottom::Pants
            } else if i == 2 || i == 3 {
                Bottom::Jog
            } else {
                dice.pick(Bottom::ALL)
            };
            Outfit {
                top,
                bottom,
                shoes: if formal {
                    Shoe::Oxford
                } else {
                    dice.pick(Shoe::ALL)
                },
                hat: if i == 3 { Hat::Band } else { Hat::None },
                main: cloth(dice.pick(&[
                    0, 3, 4, 5, 9, 10, 11, 13, 14, 15, 16, 20, 21, 23, 24, 27, 28,
                ])),
                fabric: cloth(dice.pick(&[1, 2, 6, 7, 12, 15, 16, 17, 18, 19, 29])),
                footwear: cloth(dice.pick(&[7, 17, 18, 19])),
                accent: cloth(dice.pick(&[0, 4, 16, 18, 19, 23])),
                earrings: dice.roll(3) == 0,
                watch: formal,
                necklace: dice.roll(4) == 0,
            }
        });
        Self {
            skin: dice.pick(SKIN),
            hair_tint: if age >= 65 {
                dice.pick(&HAIR[5..8])
            } else {
                dice.pick(&HAIR[..6])
            },
            eye: dice.pick(EYES),
            lip: [160, 83, 76],
            hair: dice.pick(Hair::ALL),
            beard: if age >= 20 && dice.roll(5) == 0 {
                dice.pick(FacialHair::ALL)
            } else {
                FacialHair::None
            },
            glasses: if dice.roll(4) == 0 {
                dice.pick(&[Glasses::Round, Glasses::Square])
            } else {
                Glasses::None
            },
            freckles: dice.roll(4) == 0,
            blush: false,
            height: dice.shape(),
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
        }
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
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub first: String,
    pub last: String,
    pub pronouns: String,
    pub age: u8,
    pub traits: [Trait; 3],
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
                if !traits[..i].contains(&t)
                    && !(t == Trait::Social && traits[..i].contains(&Trait::Shy)
                        || t == Trait::Shy && traits[..i].contains(&Trait::Social))
                {
                    traits[i] = t;
                    break;
                }
            }
        }
        Self {
            first: dice.pick(FIRST).to_string(),
            last: dice.pick(SURNAMES).to_string(),
            age,
            pronouns: dice.pick(&["she/her", "he/him", "they/them"]).into(),
            traits,
            dream: dice.pick(Dream::ALL),
            look: Look::new(dice, age),
        }
    }
    pub fn name(&self) -> String {
        format!("{} {}", self.first, self.last)
    }
    pub fn stage(&self) -> Stage {
        Stage::at(self.age)
    }
    pub fn has(&self, t: Trait) -> bool {
        self.traits.contains(&t)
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
        if self.traits[0] == self.traits[1]
            || self.traits[0] == self.traits[2]
            || self.traits[1] == self.traits[2]
        {
            return Err("Choose three different traits");
        }
        if self.has(Trait::Shy) && self.has(Trait::Social) {
            return Err("Choose either Outgoing or Reserved");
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
    pub deadline: Option<u64>,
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
            deadline: None,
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
    pub work: Career,
    pub autonomy: Policy,
    pub queue: VecDeque<Order>,
    pub task: Option<Task>,
    pub at: Spot,
    pub facing: u8,
    pub birthday: u16,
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
            work: Career::new(work),
            autonomy: Policy::Full,
            queue: VecDeque::new(),
            task: None,
            at,
            facing: 2,
            birthday: dice.roll(22) as u16,
            dreams: 0,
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
    pub fn alive(&self) -> bool {
        self.retired_at.is_none()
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
        let avg = self.needs.iter().sum::<f32>() / self.needs.len() as f32;
        let worst = self.needs.iter().copied().fold(100., f32::min);
        let feeling: i32 = self
            .memories
            .iter()
            .take(6)
            .map(|m| {
                let age = now.saturating_sub(m.when);
                let duration = if self.has(Trait::Calm) && m.feeling < 0 {
                    240
                } else {
                    720
                };
                (m.feeling as f32 * (1. - age as f32 / duration as f32).max(0.)) as i32
            })
            .sum();
        let health = if self.sick { 14 } else { 0 }
            + if self.hurting(now) {
                if self.has(Trait::Calm) { 4 } else { 9 }
            } else {
                0
            };
        ((avg * 0.72 + worst * 0.28) as i32 + feeling.clamp(-26, 23) - health).clamp(0, 100)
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
        let strength = match t {
            Talent::Cooking => Trait::Foodie,
            Talent::Craft | Talent::Tech => Trait::Maker,
            Talent::Garden => Trait::Outdoors,
            Talent::Art => Trait::Creative,
            Talent::Music => Trait::Music,
            Talent::Sport => Trait::Athletic,
            Talent::Social => Trait::Social,
            Talent::Logic => Trait::Bookish,
            Talent::Care => Trait::Caring,
        };
        let n = amount
            + if self.has(strength) { amount / 2 } else { 0 }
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
            && self.history.len() <= 48
            && self.recent.len() <= 14
            && self.recent.iter().all(|r| r.when <= now)
            && self.work.grade > 0
            && self.work.grade <= 10
            && (-100..=110).contains(&self.work.score)
            && self.queue.len() <= 8
            && self.facing < 4
            && self.birthday <= 365
            && self.perks.len() <= Perk::ALL.len()
    }
}
