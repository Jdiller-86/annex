//! An order names its target by identity. Walking, travel, time spent,
//! reservations and the committed cost all survive a save in mid-action.
use super::{
    Id,
    catalogue::{Form, Product},
    clock::DAY,
    house::{House, Item, Spot},
    neighborhood::Place,
    people::{Attire, Need, Perk, Person, Stage, Talent, Trade, Trait, options},
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

options!(Act {
    Walk=>"Go here",Sleep=>"Sleep",Nap=>"Take a nap",Rest=>"Relax",Meal=>"Cook a meal",Serve=>"Cook for everyone",Eat=>"Eat leftovers",Snack=>"Grab a snack",
    Drink=>"Make a drink",Bake=>"Bake a treat",Wash=>"Wash hands",Shower=>"Take a shower",Bath=>"Take a bath",Toilet=>"Use the toilet",Makeup=>"Get ready",
    Clean=>"Clean",Laundry=>"Do laundry",Dishes=>"Wash dishes",Fix=>"Repair",Upgrade=>"Improve efficiency",Toggle=>"Switch on / off",Wardrobe=>"Change outfit",
    Read=>"Read",Learn=>"Study",Write=>"Write a story",Code=>"Build an app",Contract=>"Complete a commission",Homework=>"Do homework",Practice=>"Practise music",
    Paint=>"Paint",Craft=>"Craft to sell",Photo=>"Take photos",Observe=>"Look through telescope",Plant=>"Plant seeds",Tend=>"Care for plants",Harvest=>"Harvest",
    Watch=>"Watch a show",Music=>"Listen to music",Game=>"Play a game",Toy=>"Play",Workout=>"Exercise",Stretch=>"Stretch",Dance=>"Dance",Fish=>"Feed fish",
    Admire=>"Take a closer look",Think=>"Daydream",Call=>"Phone a friend",Chat=>"Catch up",Joke=>"Tell a joke",Hug=>"Offer a hug",Argue=>"Argue",Sorry=>"Apologise",
    Flirt=>"Flirt",Date=>"Ask out",Propose=>"Propose",Marry=>"Celebrate wedding",Split=>"Break up",Teach=>"Help with homework",Care=>"Look after",Gift=>"Give a gift",
    Share=>"Share a meal",Duet=>"Play together",Invite=>"Invite over",Goodbye=>"Say goodbye",Join=>"Invite to move in",Favor=>"Ask to cover a shift",
    Shift=>"Go to work",School=>"Go to school",Leave=>"Take a day off",Groceries=>"Buy groceries",Hospital=>"Visit the clinic",WalkPark=>"Go to the park",Visit=>"Visit a neighbour",
    Research=>"Visit the library",Class=>"Take a course",Match=>"Join a match",Show=>"Attend an exhibition",Bus=>"Ride across town",Dine=>"Eat out",Shop=>"Browse the shops",
    Concert=>"Perform a concert",Party=>"Host a gathering",Birthday=>"Celebrate a birthday",Adopt=>"Welcome a child",Volunteer=>"Volunteer",Deliver=>"Order groceries",Takeaway=>"Order dinner"
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    None,
    Spot(Spot),
    Item(u32),
    Person(Id),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub act: Act,
    pub target: Target,
    pub automatic: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<super::family::Topic>,
    /// Ordinary (and older) commissions sell on completion.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep: bool,
}

impl Order {
    pub fn new(act: Act) -> Self {
        Self {
            act,
            target: Target::None,
            automatic: false,
            topic: None,
            keep: false,
        }
    }
    pub fn item(act: Act, id: u32) -> Self {
        Self {
            act,
            target: Target::Item(id),
            automatic: false,
            topic: None,
            keep: false,
        }
    }
    pub fn person(act: Act, id: Id) -> Self {
        Self {
            act,
            target: Target::Person(id),
            automatic: false,
            topic: None,
            keep: false,
        }
    }
    pub fn walk(p: Spot) -> Self {
        Self {
            act: Act::Walk,
            target: Target::Spot(p),
            automatic: false,
            topic: None,
            keep: false,
        }
    }
    pub fn conversation(id: Id, topic: super::family::Topic, call: bool) -> Self {
        Self {
            topic: Some(topic),
            ..Self::person(if call { Act::Call } else { Act::Chat }, id)
        }
    }
    pub fn for_home(mut self) -> Self {
        self.keep = true;
        self
    }
    pub fn project(self, house: &House) -> Option<Product> {
        if self.act != Act::Craft {
            return None;
        }
        match house.item(self.on()?)?.form() {
            Form::Workbench => Some(Product::Market),
            Form::Machine => Some(Product::Stripe),
            _ => None,
        }
    }
    pub fn label(self, house: &House) -> &'static str {
        if self.act == Act::Practice
            && let Some(item) = self.on().and_then(|id| house.item(id))
        {
            return match item.form() {
                Form::Piano => "Play piano",
                Form::Drum => "Play drums",
                Form::Guitar => "Play guitar",
                Form::Violin => "Play violin",
                _ => self.name(),
            };
        }
        match (self.project(house), self.keep) {
            (Some(Product::Market), true) => "Make & keep planter",
            (Some(Product::Market), false) => "Make & sell planter",
            (Some(Product::Stripe), true) => "Sew & keep rug",
            (Some(Product::Stripe), false) => "Sew & sell rug",
            _ => self.name(),
        }
    }
    pub fn name(self) -> &'static str {
        if self.act == Act::Craft && self.keep {
            return "Craft for home";
        }
        if self.act == Act::Paint {
            return if self.keep {
                "Paint for home"
            } else {
                "Paint to sell"
            };
        }
        self.topic.map_or(self.act.name(), |t| t.name())
    }
    pub fn duration(self, p: &Person) -> u16 {
        self.topic.map_or_else(|| self.act.time(p), |t| t.minutes())
    }
    pub fn coherent(self) -> bool {
        (!self.keep || (matches!(self.act, Act::Paint | Act::Craft) && self.on().is_some()))
            && (self.topic.is_none()
                || matches!(self.act, Act::Chat | Act::Call) && self.with().is_some())
    }
    pub fn auto(mut self) -> Self {
        self.automatic = true;
        self
    }
    pub fn on(self) -> Option<u32> {
        if let Target::Item(id) = self.target {
            Some(id)
        } else {
            None
        }
    }
    pub fn with(self) -> Option<Id> {
        if let Target::Person(id) = self.target {
            Some(id)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Seat {
    pub id: u32,
    pub slot: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task {
    /// Reserve a real chair as well as the table, computer or screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<Seat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meeting: Option<super::visits::Meeting>,
    #[serde(default)]
    pub scheduled: bool,
    pub order: Order,
    pub path: VecDeque<Spot>,
    pub stair_step: u8,
    pub started: bool,
    pub minutes: u16,
    pub elapsed: u16,
    pub travel: u16,
    pub paid: i64,
    pub place: Option<Place>,
    pub benefit: u8,
    pub slot: u8,
    pub began: u64,
    pub reason: String,
}
impl Task {
    /// Derive the same study for the wet canvas and the framed piece.
    /// The choice must survive a mid-stroke save and switching to the city.
    pub fn painting(&self, artist: Id) -> super::catalogue::Product {
        use super::catalogue::Product::*;
        const STUDIES: [super::catalogue::Product; 12] = [
            Landscape,
            Valley,
            Clouds,
            Rainbowart,
            Nightcity,
            Wavesart,
            Portraitart,
            Stilllife,
            Abstractart,
            Fieldart,
            Meadowart,
            Moonart,
        ];
        let key = self.began.wrapping_mul(0x9e37_79b9) ^ artist.wrapping_mul(0x85eb_ca6b);
        STUDIES[((key ^ (key >> 17)) % STUDIES.len() as u64) as usize]
    }

    pub fn occupies(&self, id: u32) -> Option<u8> {
        if self.order.on() == Some(id) {
            Some(self.slot)
        } else {
            self.seat.filter(|s| s.id == id).map(|s| s.slot)
        }
    }
    pub fn name(&self) -> &str {
        if self.scheduled || self.meeting.is_some() {
            &self.reason
        } else {
            self.order.name()
        }
    }
    pub fn label(&self, house: &House) -> &str {
        if self.scheduled || self.meeting.is_some() {
            self.name()
        } else {
            self.order.label(house)
        }
    }
    pub fn walking(&self) -> bool {
        !self.path.is_empty()
    }
    pub fn away(&self) -> bool {
        self.started && self.place.is_some()
    }
    pub fn remaining(&self) -> u16 {
        (self.path.len() as u16).div_ceil(2) + self.minutes.saturating_sub(self.elapsed)
    }
    pub fn progress(&self) -> f32 {
        self.elapsed as f32 / self.minutes.max(1) as f32
    }
    pub fn status(&self) -> &'static str {
        if self.walking() {
            return "Walking";
        }
        if self.away() {
            if self.elapsed < self.travel {
                return "On the way";
            }
            if self.elapsed + self.travel >= self.minutes {
                return "Heading home";
            }
            return self.place.unwrap().name();
        }
        self.order.name()
    }
}

pub fn uses(form: Form) -> &'static [Act] {
    use Act::*;
    match form {
        Form::Bed | Form::Bunk | Form::Daybed => &[Sleep, Nap, Rest, Read],
        Form::Sofa | Form::Armchair | Form::Bench | Form::Deckchair | Form::Ottoman => {
            &[Rest, Nap, Read, Think]
        }
        Form::Stool | Form::Chair => &[Rest, Read],
        Form::Table | Form::RoundTable | Form::CoffeeTable | Form::SideTable | Form::Console => {
            &[Eat, Read, Homework, Think]
        }
        Form::Fridge => &[Snack, Eat, Deliver],
        Form::Cooker | Form::Grill => &[Meal, Serve, Bake],
        Form::Microwave => &[Meal, Eat],
        Form::Toaster => &[Snack, Bake],
        Form::Counter | Form::Island => &[Snack],
        Form::Coffee | Form::Kettle | Form::Bar => &[Drink],
        Form::Sink | Form::Basin => &[Wash, Dishes],
        Form::Washer | Form::Basket => &[Laundry],
        Form::Dishwasher => &[Dishes],
        Form::Toilet => &[Toilet],
        Form::Shower => &[Shower],
        Form::Tub => &[Bath, Shower],
        Form::Mirror | Form::Vanity => &[Makeup, Wardrobe],
        Form::Dresser | Form::Wardrobe | Form::CoatStand | Form::Chest => &[Wardrobe],
        Form::Desk | Form::Bookshelf | Form::Books | Form::Shelf => &[Read, Learn, Homework, Write],
        Form::Laptop | Form::Computer => &[Code, Contract, Game, Write, Homework, Learn, Deliver],
        Form::Television | Form::Projector => &[Watch, Game, Workout],
        Form::Speaker | Form::Radio | Form::Turntable | Form::Record => &[Music, Dance],
        Form::ConsoleGame
        | Form::Arcade
        | Form::Foosball
        | Form::Pool
        | Form::Darts
        | Form::Pinball
        | Form::Chess
        | Form::Cards => &[Game],
        Form::Phone => &[Call, Deliver, Takeaway],
        Form::Piano | Form::Guitar | Form::Drum | Form::Violin => &[Practice],
        Form::Easel | Form::Drawing => &[Paint],
        Form::Machine | Form::Workbench => &[Craft],
        Form::Camera => &[Photo],
        Form::Telescope => &[Observe],
        Form::Globe => &[Learn],
        Form::Blocks
        | Form::Dollhouse
        | Form::Teddy
        | Form::Train
        | Form::Playmat
        | Form::Horse
        | Form::Slide
        | Form::Swing => &[Toy],
        Form::Bike | Form::Treadmill | Form::Weights | Form::Punchbag | Form::Hoop => &[Workout],
        Form::Yoga => &[Stretch, Workout],
        Form::Planter | Form::Greenhouse => &[Plant, Tend, Harvest],
        Form::Flower | Form::Tree | Form::Pot => &[Tend, Admire],
        Form::Birdhouse | Form::Aquarium => &[Fish, Admire],
        Form::FloorLamp
        | Form::Lamp
        | Form::Sconce
        | Form::Pendant
        | Form::Lantern
        | Form::Neon
        | Form::Candle
        | Form::Fireplace
        | Form::Fan => &[Toggle],
        Form::Board => &[Learn, Think],
        _ => &[Admire],
    }
}

pub fn slots(item: Item) -> u8 {
    let spec = item.product.spec();
    match spec.form {
        Form::Bed if spec.size[0] >= 3 => 2,
        Form::Bunk => 2,
        Form::Sofa => (spec.size[0] / 2).clamp(2, 3) as u8,
        Form::Table
        | Form::RoundTable
        | Form::Television
        | Form::Speaker
        | Form::Radio
        | Form::Projector => 4,
        Form::Bench => 2,
        _ => 1,
    }
}

pub const OUTINGS: &[Act] = &[
    Act::Groceries,
    Act::Dine,
    Act::WalkPark,
    Act::Hospital,
    Act::Visit,
    Act::Research,
    Act::Class,
    Act::Match,
    Act::Show,
    Act::Concert,
    Act::Volunteer,
    Act::Bus,
    Act::Shop,
];
pub const SOCIAL: &[Act] = &[
    Act::Chat,
    Act::Joke,
    Act::Hug,
    Act::Gift,
    Act::Share,
    Act::Duet,
    Act::Care,
    Act::Teach,
    Act::Favor,
    Act::Sorry,
    Act::Argue,
    Act::Flirt,
    Act::Date,
    Act::Propose,
    Act::Marry,
    Act::Split,
    Act::Join,
    Act::Goodbye,
];

impl Act {
    pub fn outfit(self) -> Option<Attire> {
        use Act::*;
        match self {
            Nap | Sleep => Some(Attire::Sleep),
            Workout | Stretch | Match | Shower | Bath => Some(Attire::Sport),
            Shift | School => Some(Attire::Shift),
            Party | Birthday | Date | Propose | Marry | Concert => Some(Attire::Party),
            _ => None,
        }
    }
    pub fn place(self, p: &Person) -> Option<Place> {
        use Act::*;
        Some(match self {
            Groceries | Dine | Shop => Place::Shop,
            Hospital => Place::Clinic,
            WalkPark => Place::Park,
            Visit => Place::Neighbour,
            Research => Place::Library,
            Class => Place::College,
            Match => Place::Stadium,
            Show => Place::Museum,
            Concert => Place::Museum,
            Volunteer => Place::Garden,
            Bus => Place::Bus,
            Shift => return p.work.trade.shift()?.place,
            School => {
                if p.bio.stage() == Stage::Teen {
                    Place::High
                } else {
                    Place::School
                }
            }
            _ => return None,
        })
    }
    pub fn talent(self, p: &Person) -> Option<Talent> {
        use Act::*;
        Some(match self {
            Meal | Serve | Bake | Drink | Dine => Talent::Cooking,
            Fish | Plant | Tend | Harvest | Volunteer => Talent::Garden,
            Game | Research | Observe | Read | Homework | Learn | Class | School => Talent::Logic,
            Care | Teach | Adopt => Talent::Care,
            Practice | Concert | Music | Duet => Talent::Music,
            Photo | Paint | Show | Write => Talent::Art,
            Workout | Match | Stretch | WalkPark | Dance => Talent::Sport,
            Chat | Joke | Hug | Call | Flirt | Visit | Party | Share | Gift | Date => {
                Talent::Social
            }
            Code | Contract => Talent::Tech,
            Upgrade | Fix | Craft => Talent::Craft,
            Shift => return Some(p.work.trade.shift()?.talent),
            _ => return None,
        })
    }
    pub fn time(self, p: &Person) -> u16 {
        use Act::*;
        match self {
            Walk => 1,
            Sleep => ((99. - p.need(Need::Rest)) * 5.2).clamp(65., 485.) as u16,
            Nap => 55,
            Rest => 27,
            Meal => 32,
            Serve => 49,
            Snack | Eat => 12,
            Drink => 10,
            Bake => 35,
            Wash => 6,
            Shower => 16,
            Bath => 38,
            Toilet => 7,
            Makeup => 14,
            Wardrobe => 4,
            Clean => 12,
            Laundry => 21,
            Dishes => 14,
            Fix => 34,
            Upgrade => 64,
            Toggle => 1,
            Read | Learn | Practice | Music | Observe | Game | Toy | Watch => 39,
            Write | Code | Craft | Paint => 74,
            Contract => 116,
            Homework => 45,
            Photo => 22,
            Plant => 28,
            Tend => 12,
            Harvest => 18,
            Workout => 49,
            Stretch => 25,
            Dance => 27,
            Fish => 7,
            Admire => 5,
            Think => 15,
            Chat => 22,
            Joke => 9,
            Hug => 5,
            Argue => 15,
            Sorry => 11,
            Flirt => 10,
            Date => 60,
            Propose => 21,
            Marry => 115,
            Split => 25,
            Teach | Care => 28,
            Gift => 6,
            Share => 33,
            Duet => 35,
            Invite => 12,
            Goodbye => 4,
            Join => 15,
            Favor => 9,
            Call => 15,
            Shift | School => p.work.trade.shift().map_or(60, |s| s.hours * 60),
            Leave => 3,
            Groceries => 37,
            Hospital => 38,
            WalkPark => 55,
            Visit => 60,
            Research => 65,
            Class => 99,
            Match => 80,
            Show => 65,
            Concert => 80,
            Bus => 40,
            Dine => 61,
            Shop => 40,
            Party => 110,
            Birthday => 75,
            Adopt => 110,
            Volunteer => 65,
            Deliver => 32,
            Takeaway => 25,
        }
    }
    pub fn price(self, p: &Person) -> i64 {
        use Act::*;
        let cost = match self {
            Drink => 2,
            Bake => 3,
            Upgrade if p.distinction(Talent::Craft) => 30,
            Upgrade => 60,
            Craft | Paint => 6,
            Plant => 5,
            Gift => 18,
            Date => 25,
            Propose => 90,
            Marry => 340,
            Groceries => 38,
            Hospital => 35,
            Class if p.distinction(Talent::Logic) => 22,
            Class => 45,
            Match => 6,
            Show => 9,
            Bus => 3,
            Dine => 21,
            Shop => 20,
            Party => 78,
            Birthday => 45,
            Adopt => 420,
            Deliver => 55,
            Takeaway => 17,
            _ => 0,
        };
        if p.has(Trait::Thrifty) || p.perk(Perk::Budget) {
            cost * 4 / 5
        } else {
            cost
        }
    }
    pub fn ingredients(self) -> u16 {
        match self {
            Self::Serve => 4,
            Self::Meal | Self::Snack | Self::Bake => 1,
            _ => 0,
        }
    }
    pub fn needs_meal(self) -> u16 {
        match self {
            Self::Share => 2,
            Self::Eat => 1,
            _ => 0,
        }
    }
    pub fn allowed_for(self, p: &Person) -> bool {
        use Act::*;
        let stage = p.bio.stage();
        match self {
            Flirt | Date | Propose | Marry | Split | Join | Adopt | Favor | Contract | Class => {
                stage.adult()
            }
            Shift => {
                stage.adult() && p.work.trade.shift().is_some() && p.work.trade != Trade::Student
            }
            School | Homework => stage.student(),
            Upgrade | Fix | Meal | Serve | Bake | Craft | Care | Teach | Leave | Gift
            | Groceries | Deliver | Takeaway | Party => stage.adult() || stage == Stage::Teen,
            Nap | Sleep | Toy | Toilet | Wash | Snack | Eat | Rest | Watch | Walk | Music | Hug
            | Chat | Birthday | Think | Shower | Wardrobe | Admire => true,
            _ => stage != Stage::Toddler,
        }
    }
    pub fn after_hours(self, now: u64) -> bool {
        use Act::*;
        let hour = now % DAY / 60;
        match self {
            Groceries | Dine | Shop => !(7..22).contains(&hour),
            Match | Show | Research | Class | Volunteer => !(8..19).contains(&hour),
            Visit | Invite | Call => !(7..22).contains(&hour),
            Concert => !(17..22).contains(&hour),
            _ => false,
        }
    }
    pub fn needs_operator(self) -> bool {
        !matches!(
            self,
            Self::Clean | Self::Fix | Self::Upgrade | Self::Toggle | Self::Admire | Self::Think
        )
    }
}
