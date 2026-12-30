//! Authored collections. A product's key is part of the save, its ordinal
//! is not. Footprints include the cabinet, never its use or approach space.
//! A finish is an option on a product and does not add catalogue entries.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Living,
    Sleep,
    Kitchen,
    Dining,
    Bath,
    Office,
    Studio,
    Kids,
    Fitness,
    Garden,
    Electronics,
    Storage,
    Lighting,
    Decor,
    Leisure,
}
pub const ROOMS: [Room; 15] = [
    Room::Living,
    Room::Sleep,
    Room::Kitchen,
    Room::Dining,
    Room::Bath,
    Room::Office,
    Room::Studio,
    Room::Kids,
    Room::Fitness,
    Room::Garden,
    Room::Electronics,
    Room::Storage,
    Room::Lighting,
    Room::Decor,
    Room::Leisure,
];
impl Room {
    pub fn name(self) -> &'static str {
        match self {
            Self::Living => "Lounge",
            Self::Sleep => "Bedroom",
            Self::Kitchen => "Kitchen",
            Self::Dining => "Dining",
            Self::Bath => "Bath",
            Self::Office => "Study",
            Self::Studio => "Creative",
            Self::Kids => "Children",
            Self::Fitness => "Fitness",
            Self::Garden => "Garden",
            Self::Electronics => "Tech",
            Self::Storage => "Storage",
            Self::Lighting => "Lights",
            Self::Decor => "Decor",
            Self::Leisure => "Games",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Sofa,
    Armchair,
    Bench,
    Ottoman,
    Stool,
    Chair,
    Table,
    RoundTable,
    Console,
    Desk,
    CoffeeTable,
    SideTable,
    Bed,
    Bunk,
    Daybed,
    Dresser,
    Wardrobe,
    Vanity,
    Bookshelf,
    Shelf,
    Basket,
    CoatStand,
    Cabinet,
    Chest,
    Fridge,
    Cooker,
    Counter,
    Island,
    Sink,
    Coffee,
    Kettle,
    Microwave,
    Toaster,
    Washer,
    Dishwasher,
    Toilet,
    Shower,
    Tub,
    Basin,
    Mirror,
    Rail,
    Screen,
    Computer,
    Laptop,
    Television,
    Speaker,
    Radio,
    ConsoleGame,
    Clock,
    Phone,
    Fan,
    Fireplace,
    Easel,
    Piano,
    Guitar,
    Drum,
    Violin,
    Machine,
    Workbench,
    Camera,
    Telescope,
    Turntable,
    Blocks,
    Dollhouse,
    Teddy,
    Train,
    Playmat,
    Horse,
    Drawing,
    Slide,
    Swing,
    Bike,
    Treadmill,
    Weights,
    Punchbag,
    Yoga,
    Hoop,
    Grill,
    Planter,
    Flower,
    Tree,
    Pot,
    Fountain,
    Birdhouse,
    Parasol,
    Deckchair,
    Greenhouse,
    Watering,
    FloorLamp,
    Lamp,
    Sconce,
    Pendant,
    Lantern,
    Neon,
    Candle,
    Rug,
    Carpet,
    Art,
    Print,
    Blinds,
    Vase,
    Bowl,
    Books,
    Globe,
    Sculpture,
    Aquarium,
    Frame,
    Doormat,
    Chess,
    Arcade,
    Foosball,
    Pool,
    Darts,
    Pinball,
    Cards,
    Board,
    Bar,
    Record,
    Projector,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Simple,
    Oak,
    Loft,
    Reed,
    Classic,
    Arc,
    Studio,
    Deluxe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Floor,
    Wall,
    Flat,
    Top,
    Ceiling,
}
impl Form {
    pub fn place(self) -> Place {
        use Form::*;
        match self {
            Mirror | Rail | Art | Print | Blinds | Frame | Sconce | Clock | Neon | Darts
            | Board => Place::Wall,
            Playmat | Rug | Carpet | Yoga | Doormat => Place::Flat,
            Lamp | Candle | Bowl | Vase | Books | Globe | Kettle | Toaster | Coffee | Microwave
            | Laptop | Radio | Phone | ConsoleGame | Turntable | Teddy | Speaker | Watering
            | Record => Place::Top,
            Pendant => Place::Ceiling,
            _ => Place::Floor,
        }
    }
    pub fn surface(self) -> Option<f32> {
        use Form::*;
        Some(match self {
            Table | RoundTable | Desk | Console => 0.76,
            Counter | Island | Dresser => 0.91,
            CoffeeTable | Chest => 0.44,
            SideTable => 0.55,
            _ => return None,
        })
    }
    pub fn powered(self) -> bool {
        use Form::*;
        matches!(
            self,
            Fridge
                | Cooker
                | Coffee
                | Microwave
                | Washer
                | Dishwasher
                | Kettle
                | Toaster
                | Computer
                | Laptop
                | Television
                | Turntable
                | Speaker
                | Radio
                | ConsoleGame
                | Treadmill
                | FloorLamp
                | Lamp
                | Sconce
                | Pendant
                | Neon
                | Arcade
                | Pinball
                | Machine
                | Projector
                | Fan
                | Aquarium
        )
    }
    pub fn plumbed(self) -> bool {
        matches!(
            self,
            Self::Sink
                | Self::Toilet
                | Self::Tub
                | Self::Shower
                | Self::Basin
                | Self::Washer
                | Self::Dishwasher
                | Self::Fountain
        )
    }
    pub fn garden(self) -> bool {
        use Form::*;
        matches!(
            self,
            Deckchair
                | Bench
                | Tree
                | Flower
                | Planter
                | Grill
                | Swing
                | Slide
                | Birdhouse
                | Watering
                | Hoop
                | Greenhouse
                | Lantern
                | Fountain
                | Parasol
                | Pot
                | Chair
                | RoundTable
                | Stool
                | Table
                | Telescope
                | Easel
                | Sculpture
                | Doormat
                | Yoga
                | Punchbag
                | Weights
                | Bike
                | Workbench
        )
    }
    pub fn seat(self) -> bool {
        matches!(
            self,
            Self::Sofa
                | Self::Armchair
                | Self::Chair
                | Self::Bench
                | Self::Deckchair
                | Self::Stool
                | Self::Ottoman
        )
    }
    pub fn bed(self) -> bool {
        matches!(self, Self::Bed | Self::Bunk | Self::Daybed)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub name: &'static str,
    pub room: Room,
    pub form: Form,
    pub price: i64,
    pub style: Style,
    /// Full width and depth in half metres
    pub size: [i16; 2],
    pub quality: u8,
    /// What sets this design apart from others of its form.
    pub cuts: &'static [Cut],
    /// A remark in the catalogue. The older designs keep theirs in `blurb`.
    pub line: &'static str,
}

/// The vocabulary of the workshop. `model::furniture` knows how to make each
/// of these; anything a design leaves out follows from its style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Cut {
    // Feet
    Turned, Tapered, Block, Hairpin, Sled, Bun, Cabriole, Skirted, Plinth, Castors, Crossed,
    Spool, Metal, Trestle, Pedestal, Slab, Rocker, Swivel, Drumbase,
    // Arms
    Track, Rolled, Sloped, Paddle, Slats, Plush, Armless,
    // Backs and headboards
    Loose, Tight, Tufted, Channel, Camel, Wing, Barrel, Caned, Spindle, Ladder, Splat,
    CrossBack, Windsor, Shell, Oval, Wire, Panel, Iron, Arched, Bookcase, Low, Sleigh, Posts,
    Tent, Racer, Boat, Cloudy, Crowned,
    // Dressing
    Mono, Piped, Nailed, Scatter, Bare, Throw, Quilt, Bolster,
    // Tops and fronts
    Round, Rect, Glass, Stone, Planks, Parquet, Shelved, Drawers, Flat, Framed, Louvre, Reeded,
    Beaded, Open, Cubes, Rungs, Doors, Knobs, Bars, Cups, Pulls, Mirrored, Tall, Wide,
    // Lamps
    Cone, Dome, Globe, Pleated, Empire, Lantern, Column, Gourd, Tripod, Arm, Stack, Stick, Ring,
    Bell, Cage, Paper, Sputnik, Banker, Mushroom, Critter,
    // Kitchens and baths, and pieces with a trick to them
    Basin, Bread, Fluting, Waterfall, Drums, Drape, Bow,
    // Ornaments with a shape of their own
    Wader, Chimes, Nested, Cloche,
    // Plants
    Palm, Fern, Fig, Rubber, Snake, Aloe, Cactus, Trailing, Bonsai, Orchid, Monstera, Lily, Bamboo,
    Topiary, Maple, Citrus, Olive, Cherry, Birch, Willow, Rose, Lavender, Tulip, Sunflower, Hedge,
    Daisy,
    // Cloth
    Linen, Velvet, Boucle, Corduroy, Knit, Quilted, Leather, Herringbone, Houndstooth, Ticking,
    Stripe, Check, Gingham, Tartan, Dots, Stars, Floral, Leaves, Damask, Chevron, Tiles, Ikat,
    Leopard,
    // Everything which is one of many of its kind: pictures, rugs, plants
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T,
}

macro_rules! stock {
    ($($id:ident $room:ident $form:ident $style:ident $w:literal $d:literal $price:literal $q:literal $label:literal $([$($cut:ident)*])? $($line:literal)?;)*)=>{
        #[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,Serialize,Deserialize)]
        pub enum Product { $($id,)* }
        pub const SHOP:&[Product]=&[$(Product::$id,)*];
        impl Product {
            pub const fn spec(self)->Spec {
                match self{$(Self::$id=>Spec{name:$label,room:Room::$room,form:Form::$form,style:Style::$style,size:[$w,$d],price:$price,quality:$q,cuts:&[$($(Cut::$cut),*)?],line:concat!($($line)?)},)*}
            }
        }
    }
}

stock! {
    StudioSofa Living Sofa Simple 3 2 280 2 "Milo apartment sofa" [Track Loose Linen];
    Porto Living Sofa Oak 4 2 510 3 "Porto linen sofa" [Paddle Loose Linen Scatter];
    Parkside Living Sofa Classic 5 2 910 4 "Parkside button back" [Rolled Tufted Leather Nailed Castors];
    Longboat Living Sofa Loft 6 2 1160 4 "Longboat three seat" [Slats Loose Leather];
    Crescent Living Sofa Arc 5 2 1740 5 "Crescent velvet lounge" [Channel Plush Velvet Mono];
    Dune Living Sofa Reed 4 2 460 3 "Dune cane loveseat" [Paddle Caned Linen];
    Loam Living Sofa Studio 3 2 750 4 "Loam cloud loveseat" [Plush Loose Boucle Mono Bun Scatter];
    Regal Living Sofa Deluxe 6 2 2750 5 "Regent salon sofa" [Camel Rolled Damask Nailed Cabriole];
    Penny Living Sofa Simple 3 2 340 2 "Penny loveseat" [Sloped Tight Gingham] "Two seats, one blanket, no compromise.";
    Futon Living Sofa Simple 4 2 395 2 "Dormer futon sofa" [Armless Loose Mono Plinth Corduroy] "It was a bed in its previous life.";
    Settle Living Sofa Oak 3 2 560 3 "Hearthside settle" [Paddle Spindle Check] "Upright, but with a kind heart.";
    Harbour Living Sofa Oak 5 2 830 3 "Harbour slipcover sofa" [Skirted Rolled Loose Ticking Throw] "The cover comes off. So do the crumbs.";
    Oxblood Living Sofa Classic 4 2 1280 4 "Oxblood club sofa" [Rolled Tufted Leather Nailed Bun] "Improves with every argument settled on it.";
    Chintz Living Sofa Classic 4 2 780 3 "Aunt Dahlia's sofa" [Rolled Tight Floral Skirted Scatter] "Every flower in the garden, and then some.";
    Tartan Living Sofa Classic 3 2 720 3 "Glen shooting-lodge settee" [Wing Rolled Tight Tartan] "Best enjoyed with rain at the window.";
    Foundry Living Sofa Loft 5 2 1090 4 "Foundry leather sofa" [Track Loose Leather Sled] "Broken in at no extra charge.";
    Rail Living Sofa Loft 4 2 870 3 "Railway sleeper sofa" [Slats Loose Houndstooth Metal] "Boards at any time. Departs reluctantly.";
    Pavilion Living Sofa Reed 5 2 690 3 "Pavilion cane sofa" [Slats Caned Leaves Scatter] "Let the evening in and leave it there.";
    Bubble Living Sofa Arc 4 2 1390 4 "Bubble bouclé sofa" [Plush Tight Boucle Plinth] "Looks like a cloud that took a job.";
    Halfmoon Living Sofa Arc 5 2 1880 5 "Half moon settee" [Rolled Oval Velvet] "Everyone can see everyone. Choose wisely.";
    Terrace Living Sofa Studio 5 2 990 4 "Terrace modular sofa" [Track Loose Plinth Linen Scatter] "Rearranges itself into a fort on request.";
    Tuxedo Living Sofa Studio 4 2 1130 4 "Tuxedo track-arm sofa" [Track Tight Herringbone Metal Piped] "Formal, but it has loosened its tie.";
    Marquis Living Sofa Deluxe 5 2 2980 5 "Marquis tufted sofa" [Rolled Tufted Velvet Nailed Turned] "It has been photographed more than you have.";
    Pagoda Living Sofa Deluxe 4 2 2320 5 "Pagoda silk settee" [Camel Rolled Ikat Cabriole] "Curves in places sofas do not have places.";
    Meridian Living Sofa Studio 6 2 1690 4 "Meridian long sofa" [Paddle Loose Corduroy Tapered Scatter] "Crosses at least one time zone.";
    Lazy Living Sofa Oak 4 2 620 3 "Lazy Sunday sofa" [Plush Loose Knit Throw Scatter] "No appointments accepted.";
    BookNook Living Armchair Simple 2 2 140 1 "Cove reading chair" [Track Loose Corduroy];
    Sable Living Armchair Classic 2 2 530 4 "Sable wing chair" [Wing Rolled Tight Herringbone Nailed];
    Loop Living Armchair Arc 2 2 675 5 "Loop barrel chair" [Barrel Channel Velvet];
    Strand Living Armchair Reed 2 2 290 3 "Strand lounge chair" [Paddle Loose Linen];
    Cantilever Living Armchair Loft 2 2 440 3 "Steel sling chair" [Slats Loose Leather Metal];
    Rocker Living Armchair Oak 2 2 260 2 "Porch rocker" [Rocker Paddle Spindle Check] "Keeps moving, gets nowhere, does not mind.";
    Nursery Living Armchair Simple 2 2 315 3 "Nursery glider" [Rocker Track Loose Dots] "Tested between two and four in the morning.";
    Chester Living Armchair Classic 2 2 690 4 "Smoking-room club chair" [Rolled Tufted Leather Nailed Bun] "Gives any opinion a little more weight.";
    Slipperchair Living Armchair Classic 2 2 240 2 "Boudoir slipper chair" [Armless Tufted Floral Skirted] "Low enough to find the other shoe.";
    Butterfly Living Armchair Loft 2 2 360 3 "Aviator lounge chair" [Track Loose Leather Sled Nailed] "Cleared for take-off, in theory.";
    Egg Living Armchair Arc 2 2 980 5 "Eggshell swivel chair" [Barrel Swivel Boucle] "Turn to face the window. Turn back. Repeat.";
    Papasan Living Armchair Reed 2 2 210 2 "Bowl chair" [Barrel Ikat Bun] "Easy in. The exit is under review.";
    Planter Living Armchair Reed 2 2 340 3 "Verandah planter's chair" [Paddle Caned Stripe] "Arms long enough for a drink at each end.";
    Wingback Living Armchair Deluxe 2 2 1120 5 "Ambassador wing chair" [Wing Rolled Tufted Damask Cabriole Nailed] "Ideal for delivering a verdict.";
    Cub Living Armchair Simple 2 2 185 2 "Little cub chair" [Barrel Leopard Tapered] "Small, round and always on your side.";
    Mitten Living Armchair Studio 2 2 430 3 "Mitten reading chair" [Plush Loose Knit Throw] "As close as furniture comes to a hug.";
    Scallop Living Armchair Arc 2 2 760 4 "Scallop shell chair" [Rolled Oval Velvet] "Washed up in the nicest possible sense.";
    Morris Living Armchair Oak 2 2 480 4 "Workshop recliner" [Slats Loose Leather Block] "Built by somebody who also needed a sit down.";
    Patchwork Living Armchair Reed 2 2 220 2 "Allotment armchair" [Sloped Loose Leaves Throw] "Smells faintly of tomatoes. In a good way.";
    Cushion Living Ottoman Arc 1 1 65 1 "Ripple pouf" [Round Channel Velvet];
    Ottoman Living Ottoman Deluxe 2 1 280 3 "Saddle footstool" [Tufted Leather Nailed Cabriole];
    Beanbag Living Ottoman Simple 1 1 45 1 "Knitted pouf" [Round Knit] "One size sits all.";
    Hassock Living Ottoman Classic 2 1 165 2 "Buttoned hassock" [Tufted Tartan Turned] "Kneel, perch or hide a jigsaw under it.";
    Stash Living Ottoman Studio 2 1 210 3 "Lift-top bench ottoman" [Bookcase Chevron] "Swallows blankets whole.";
    Camp Living Ottoman Loft 1 1 98 2 "Leather footstool" [Leather Crossed] "Retired from a long career of adventure.";
    Basketweave Living Ottoman Reed 1 1 58 1 "Seagrass pouf" [Caned Round] "For feet that would rather be at the beach.";
    Cabin Living CoffeeTable Oak 2 1 105 2 "Cabin coffee bench" [Planks Trestle];
    Flint Living CoffeeTable Loft 3 2 350 3 "Flint stone table" [Stone Metal];
    Cove Living CoffeeTable Arc 2 2 535 4 "Orbit tea table" [Round Pedestal];
    Raft Living CoffeeTable Reed 3 2 180 2 "Driftwood raft table" [Planks Sled Shelved] "Found its way to shore. Then to you.";
    Trunk Living CoffeeTable Classic 2 2 260 3 "Campaign coffee table" [Drawers Framed Turned] "Maps go in the drawer. So do the biscuits.";
    Drum Living CoffeeTable Arc 2 2 330 3 "Hammered drum table" [Drums Metal] "Resist the obvious temptation.";
    Plinth Living CoffeeTable Studio 3 2 640 4 "Terrazzo plinth table" [Stone Slab] "It took four people. It is staying there.";
    Bendtable Living CoffeeTable Studio 2 2 420 3 "Waterfall coffee table" [Waterfall Flat] "One bend at each end and nothing else to say.";
    Hairpin Living CoffeeTable Simple 2 1 78 1 "Hairpin coffee table" [Hairpin] "Holds itself together. Barely shows.";
    Gallery Living CoffeeTable Deluxe 3 2 980 5 "Gallery glass table" [Glass Metal Shelved] "Fingerprints are part of the exhibition.";
    Nest Living CoffeeTable Oak 2 2 240 3 "Nesting tea tables" [Round Tripod] "They come out when company does.";
    Ledge Living Console Loft 3 1 230 2 "Edge media shelf";
    Tambour Living Console Classic 4 1 490 4 "Tambour sideboard" [Louvre Turned];
    Rope Living Console Reed 3 1 245 2 "Boathouse console" [Caned Doors] "Keys go here. Keys never go here.";
    Fluted Living Console Arc 4 1 740 4 "Fluted curve sideboard" [Reeded Doors] "Runs a fingernail's worth of music.";
    Vinylwall Living Console Studio 4 1 590 3 "Listening-room credenza" [Louvre Tapered Wide] "Records left, regrets right.";
    Hallway Living Console Simple 2 1 95 1 "Hall table" [Open Shelved] "Where the post goes to be ignored.";
    Pietra Living Console Deluxe 4 1 1180 5 "Pietra console" [Stone Slab] "Admired by visitors, feared by movers.";
    Demilune Living Console Classic 3 1 420 3 "Turned hall console" [Turned Drawers Crossed] "Stands very straight for its age.";
    Hearth Living Fireplace Classic 3 1 950 4 "Linden mantel" [Fluting];
    Stove Living Fireplace Loft 2 2 610 3 "Foundry wood stove";
    Inglenook Living Fireplace Oak 4 2 1180 4 "Inglenook hearth" [Planks] "Room for a dog on either side.";
    Modernist Living Fireplace Studio 3 1 1390 4 "Slate hearth wall" [Stone Slab] "All of the fire and none of the fuss.";
    Rococo Living Fireplace Deluxe 4 1 2450 5 "Palazzo marble mantel" [Stone Fluting] "It expects a portrait above it. Yours.";
    Potbelly Living Fireplace Classic 2 2 540 3 "Potbelly stove" [Metal] "Hums along if you feed it.";
    Martini Living SideTable Arc 1 1 120 3 "Martini table" [Pedestal Metal] "Exactly one glass wide.";
    Toadstool Living SideTable Studio 1 1 95 2 "Toadstool side table" [Round Pedestal Tiles] "No fairies were displaced.";
    Stump Living SideTable Oak 1 1 70 1 "Woodland stump" [Drums Planks] "Its rings remember wetter years.";
    Caddy Living SideTable Loft 1 1 88 2 "Sofa-side caddy" [Sled Open] "Slides in close and keeps a secret.";
    Skirt Living SideTable Classic 1 1 66 1 "Skirted lamp table" [Round Skirted Throw] "What is under the cloth is nobody's business.";
    Pillar Living SideTable Deluxe 1 1 390 4 "Marble pillar table" [Stone Pedestal Fluting] "A ruin, but in excellent condition.";
    Folding Sleep Bed Simple 2 4 220 1 "Cotton single" [Spindle Bare];
    Single Sleep Bed Oak 2 4 460 3 "Ash platform bed" [Slats Check Throw];
    Sleigh Sleep Bed Classic 3 4 750 3 "Sleigh full bed" [Sleigh Quilt Quilted];
    GardenBed Sleep Bed Reed 3 4 940 4 "Bay cane double" [Caned Linen Throw];
    Queen Sleep Bed Studio 4 4 1190 4 "Moss upholstered queen" [Tufted Linen Scatter];
    LoftBed Sleep Bed Loft 4 5 1590 4 "Dixon low platform" [Low Herringbone];
    Suite Sleep Bed Arc 4 5 2410 5 "Suite channel bed" [Channel Velvet Bolster];
    Canopy Sleep Bed Deluxe 4 5 3400 5 "Colonnade canopy bed" [Posts Damask];
    Cottage Sleep Bed Classic 3 4 690 3 "Cottage iron bed" [Iron Floral Quilt] "The knobs unscrew. Do not ask how we know.";
    Attic Sleep Bed Simple 2 4 280 1 "Attic iron single" [Iron Stripe] "Squeaks only when someone is listening.";
    Monk Sleep Bed Oak 3 4 540 2 "Plank double" [Panel Flat Linen] "Everything a night needs and nothing else.";
    Archway Sleep Bed Studio 4 4 1080 4 "Archway bed" [Arched Linen Throw] "Sleep like a small, well-kept monument.";
    Librarian Sleep Bed Oak 4 5 1290 4 "Bookcase bed" [Bookcase Herringbone Throw] "The last chapter is always within reach.";
    Winged Sleep Bed Classic 4 5 1760 4 "Wingback bed" [Wing Houndstooth Nailed Scatter] "Keeps draughts and opinions off the pillow.";
    Conch Sleep Bed Arc 4 4 1980 5 "Conch shell bed" [Shell Velvet Bolster] "Hold it to your ear and hear yourself snore.";
    Camelback Sleep Bed Deluxe 4 5 2690 5 "Camelback velvet bed" [Camel Velvet Nailed Scatter] "One hump, as nature sometimes intended.";
    Latticebed Sleep Bed Reed 4 4 860 3 "Lattice bamboo bed" [Caned Leaves Throw] "Sways a little, but only in dreams.";
    Plume Sleep Bed Reed 4 5 1390 4 "Four-post reed bed" [Posts Ikat Throw] "A tent for people who own slippers.";
    Highland Sleep Bed Classic 4 4 990 3 "Highland panel bed" [Panel Tartan Quilt] "Three blankets as standard.";
    Quilted Sleep Bed Simple 3 4 430 2 "Patchwork double" [Slats Gingham Quilt] "Every square used to be a shirt.";
    Slumber Sleep Bed Studio 3 4 720 3 "Slumber bouclé bed" [Tufted Boucle Throw] "The mattress has already forgiven you.";
    Freight Sleep Bed Loft 3 4 640 3 "Freight-yard bed" [Iron Leather Metal] "Next stop, eight o'clock.";
    Trundle Sleep Daybed Reed 4 2 440 2 "Wicker day bed" [Caned Floral];
    Guest Sleep Daybed Oak 4 2 520 3 "Ferry guest bed" [Panel Check];
    Chaisebed Sleep Daybed Classic 4 2 780 4 "Garden-room chaise" [Rolled Floral] "Afternoon naps, with documentation.";
    Wirebed Sleep Daybed Loft 4 2 510 3 "Conservatory daybed" [Iron Leaves] "Curls like a fern and holds like an anchor.";
    Buttonbed Sleep Daybed Deluxe 4 2 1190 5 "Velvet daybed" [Tufted Velvet] "For lying down without giving up.";
    Step Sleep SideTable Simple 1 1 49 1 "Little night table" [Tapered Drawers];
    Spindle Sleep SideTable Classic 1 1 130 2 "Spindle bedside" [Spool Drawers];
    Mushroom Sleep SideTable Arc 2 2 310 4 "Pebble nightstand" [Drums];
    Keg Sleep SideTable Oak 1 1 112 2 "Barrel bedside" [Drums Planks Drawers] "Formerly full of something more exciting.";
    Tray Sleep SideTable Studio 1 1 84 2 "Slim night stand" [Metal Drawers] "One book, one glass, no excuses.";
    Slatside Sleep SideTable Reed 1 1 96 2 "Island bedside" [Louvre Drawers] "Slats let the gossip out.";
    Gilded Sleep SideTable Deluxe 2 1 460 4 "Gilded night commode" [Drawers Stone Cabriole] "Even your earplugs deserve better.";
    Shaker Sleep Dresser Oak 2 1 270 2 "Shaker drawers" [Knobs Framed];
    Marble Sleep Dresser Deluxe 3 1 920 4 "Stone top dresser" [Stone Pulls Cabriole];
    Lingerie Sleep Dresser Classic 2 1 340 3 "Tall linen chest" [Tall Knobs Turned] "Socks in the penthouse.";
    Apothecary Sleep Dresser Oak 3 1 460 3 "Apothecary chest" [Cups Wide] "Forty small answers to one large mess.";
    Rippled Sleep Dresser Arc 3 1 890 4 "Rippled dresser" [Reeded Bars] "Every drawer comes with a small wave.";
    Voyager Sleep Dresser Loft 2 1 390 3 "Voyager steel drawers" [Metal Pulls] "Dented by nothing more than turbulence.";
    Bungalow Sleep Dresser Reed 3 1 430 3 "Bungalow cane dresser" [Caned Tapered] "Your jumpers can finally breathe.";
    Mirrorball Sleep Dresser Deluxe 3 1 1240 5 "Mirrored dresser" [Mirrored Pulls Beaded] "Doubles your shirts at a glance.";
    Skyline Sleep Dresser Studio 3 1 610 3 "Colour-block dresser" [Flat Bars Block] "Loud on the outside. Folded on the inside.";
    Woven Sleep Wardrobe Reed 2 1 420 3 "Screen wardrobe" [Caned];
    Alder Sleep Wardrobe Classic 3 2 760 4 "Alder armoire" [Framed Drawers Crowned];
    GlassCloset Sleep Wardrobe Studio 4 2 1270 5 "Gallery closet" [Mirrored];
    Boothill Sleep Wardrobe Oak 3 2 690 3 "Barn door wardrobe" [Planks Rungs] "Slides open with a satisfying rumble.";
    Lattice Sleep Wardrobe Reed 3 2 640 3 "Louvred wardrobe" [Louvre Knobs] "Airs your linen privately.";
    Couture Sleep Wardrobe Deluxe 4 2 2280 5 "Couture armoire" [Mirrored Crowned Pulls Drawers] "Has more outfits than the city has parks.";
    Student Sleep Wardrobe Simple 2 1 190 1 "First flat wardrobe" [Flat Knobs] "Assembled in an evening. Straightened in a week.";
    Archrobe Sleep Wardrobe Arc 3 2 980 4 "Arched wardrobe" [Arched Pulls] "A cathedral for coats.";
    Boudoir Sleep Vanity Classic 3 1 590 3 "Pearl dressing table" [Arched Turned];
    Vanity Sleep Vanity Arc 2 1 840 4 "Halo vanity" [Round];
    Starlet Sleep Vanity Deluxe 3 1 1380 5 "Starlet dressing table" [Bell Tufted Pulls] "The bulbs warm up. So will you.";
    Sailor Sleep Vanity Simple 2 1 210 2 "Fold-away vanity" [Arched Tapered] "Shipshape by seven.";
    Triptych Sleep Vanity Classic 3 1 720 4 "Three-mirror vanity" [Wing Cabriole] "Finally, a second and third opinion.";
    Oval Sleep Vanity Reed 2 1 330 3 "Rattan vanity" [Round Caned] "Reflects well on everyone.";
    Icebox Kitchen Fridge Simple 2 2 280 1 "Chill compact fridge" [Low];
    Cooler Kitchen Fridge Studio 2 2 730 3 "Ellis tall refrigerator" [Metal];
    Butcher Kitchen Fridge Loft 3 2 1680 5 "Brushed steel French door" [Doors Metal];
    Retro Kitchen Fridge Arc 2 2 1210 4 "Sundae curved fridge" [Round];
    Milkman Kitchen Fridge Arc 2 2 1390 4 "Milk bar fridge" [Round Glass] "Hums in the key of ice cream.";
    Pantryman Kitchen Fridge Classic 3 2 1880 5 "Panelled larder fridge" [Doors Framed] "Pretends to be a cupboard. Fools most guests.";
    Deli Kitchen Fridge Loft 2 2 1140 4 "Glass-door deli fridge" [Glass Metal] "Everyone can see who finished the cake.";
    Freezer Kitchen Fridge Simple 2 2 420 2 "Top-box fridge freezer" [Flat] "Peas above, promises below.";
    Ring Kitchen Cooker Simple 2 2 310 1 "Four ring range";
    Roast Kitchen Cooker Classic 2 2 890 3 "Bluebell enamel oven";
    Burner Kitchen Cooker Loft 3 2 1470 4 "Juniper restaurant range";
    Chef Kitchen Cooker Deluxe 3 2 2900 5 "Plate induction range";
    Aga Kitchen Cooker Classic 3 2 2380 5 "Farmhouse range cooker" [Round Pulls] "Warms the pans, the kitchen and one cat.";
    Campus Kitchen Cooker Simple 2 2 240 1 "Two-shelf cooker" [Low] "Fluent in beans on toast.";
    Induct Kitchen Cooker Studio 2 2 960 4 "Glass-top oven" [Glass] "Boils water before you have found the tea.";
    Brigade Kitchen Cooker Deluxe 3 2 3250 5 "Brigade brass range" [Metal Pulls] "Answers to 'Chef'.";
    Enamel Kitchen Cooker Arc 2 2 830 3 "Mint enamel cooker" [Round] "Bakes everything slightly happier.";
    Birch Kitchen Counter Simple 2 1 105 1 "Birch counter" [Flat Knobs];
    Block Kitchen Counter Oak 2 1 290 3 "Butcher block" [Framed Planks];
    Speckle Kitchen Counter Studio 2 1 580 4 "Terrazzo counter" [Flat Bars];
    Inset Kitchen Counter Classic 2 1 440 3 "Inset pantry worktop" [Beaded Drawers];
    Trattoria Kitchen Counter Reed 2 1 260 2 "Trattoria worktop" [Tiles Louvre] "Flour on every surface, by design.";
    Tenement Kitchen Counter Simple 2 1 90 1 "Rental counter" [Flat Knobs Drawers] "It has seen three landlords and one fire.";
    Marbled Kitchen Counter Deluxe 2 1 880 5 "Carrara counter" [Stone Beaded Pulls] "Cold enough for pastry and pointed remarks.";
    Steel Kitchen Counter Loft 2 1 430 3 "Galley steel counter" [Metal Drawers Bars] "Wipes down like nothing ever happened.";
    Scullery Kitchen Counter Oak 2 1 320 3 "Scullery counter" [Planks Beaded Cups] "Knows where the good spoons are.";
    Pebble Kitchen Counter Arc 2 1 510 4 "Rounded reeded counter" [Reeded Stone] "No corners to bump. No excuses either.";
    Nordic Kitchen Counter Studio 2 1 390 3 "Fjord counter" [Flat Planks Bars] "So tidy it makes the toast nervous.";
    Prep Kitchen Island Oak 3 2 390 2 "Preparation island" [Planks Framed];
    Peninsula Kitchen Island Deluxe 4 2 1260 4 "Travertine island" [Stone Panel Pulls];
    Trolley Kitchen Island Loft 3 2 460 3 "Butcher's trolley island" [Planks Open Metal] "Goes where the onions are.";
    Taverna Kitchen Island Reed 3 2 520 3 "Tiled island" [Tiles Louvre] "Gathering place for hands and olives.";
    Showpiece Kitchen Island Deluxe 5 2 2360 5 "Showpiece island" [Stone Reeded Wide] "Technically a peninsula with ambition.";
    Baker Kitchen Island Classic 4 2 940 4 "Baker's island" [Stone Beaded Cups] "Cool top, warm company.";
    Basin Kitchen Sink Simple 2 1 140 1 "Steel kitchen sink" [Flat];
    FarmSink Kitchen Sink Classic 2 1 480 3 "Farmhouse sink";
    DoubleSink Kitchen Sink Loft 3 1 680 4 "Twin bowl sink";
    Belfast Kitchen Sink Oak 2 1 420 3 "Belfast sink" [Beaded Planks Cups] "Bathes vegetables and small dogs.";
    Courtyard Kitchen Sink Reed 2 1 250 2 "Courtyard sink" [Tiles Louvre] "The tap has a view.";
    Prepsink Kitchen Sink Deluxe 3 1 990 5 "Marble double sink" [Stone Beaded Pulls Wide] "Even the washing up feels like an occasion.";
    Undermount Kitchen Sink Studio 2 1 360 3 "Undermount sink" [Flat Stone Bars] "The crumbs have nowhere to hide.";
    Dish Kitchen Dishwasher Studio 2 1 570 3 "Swift dishwasher";
    Silent Kitchen Dishwasher Deluxe 2 1 1060 5 "Whisper dishwasher";
    Rinser Kitchen Dishwasher Simple 2 1 290 1 "Compact dishwasher" [Flat] "Loads differently for every member of the family.";
    Panelled Kitchen Dishwasher Classic 2 1 790 4 "Panelled dishwasher" [Beaded Pulls] "Behind that door, a small storm.";
    Steelwash Kitchen Dishwasher Loft 2 1 680 4 "Steel dishwasher" [Metal Bars] "Built for the shift after the shift.";
    Drip Kitchen Coffee Simple 1 1 59 1 "Morning drip brewer";
    Coffee Kitchen Coffee Loft 1 1 255 4 "Local espresso machine";
    Mokapot Kitchen Coffee Classic 1 1 42 2 "Stovetop moka pot" [Gourd Metal] "Gurgles when it is ready. So do we.";
    Barista Kitchen Coffee Deluxe 1 1 690 5 "Copper espresso machine" [Drumbase Metal] "More levers than a signal box.";
    Pourover Kitchen Coffee Studio 1 1 96 3 "Pour-over stand" [Gourd Glass] "Four minutes of standing very still.";
    Kettle Kitchen Kettle Classic 1 1 70 2 "Whistling kettle";
    Whistler Kitchen Kettle Simple 1 1 32 1 "Camping kettle" [Bare] "Dents are how it remembers holidays.";
    Glasskettle Kitchen Kettle Studio 1 1 88 3 "Glass kettle" [Glass] "Watched constantly. Boils anyway.";
    Teapot Kitchen Kettle Classic 1 1 54 2 "Sunday teapot" [Gourd] "Pours five cups if nobody is greedy.";
    Microwave Kitchen Microwave Simple 1 1 135 2 "Minute microwave";
    Retrowave Kitchen Microwave Arc 1 1 185 3 "Curved microwave" [Round] "Reheats the past beautifully.";
    Wavepro Kitchen Microwave Loft 1 1 260 4 "Steel microwave" [Metal] "Nine power levels. You will use one.";
    Toast Kitchen Toaster Arc 1 1 89 2 "Daybreak toaster";
    Fourslice Kitchen Toaster Loft 1 1 120 3 "Four-slot toaster" [Bread Metal] "Ends most breakfast disputes.";
    Crumpet Kitchen Toaster Classic 1 1 64 2 "Crumpet toaster" [Bread Round] "Wide slots for wide ambitions.";
    Lunch Dining Table Simple 2 2 110 1 "Window lunch table";
    FarmTable Dining Table Oak 4 2 390 3 "Orchard farmhouse table" [Planks Turned];
    Sol Dining Table Studio 4 2 620 3 "Sol oak dining table" [Tapered];
    Banquet Dining Table Deluxe 6 2 1490 5 "Borough banquet table" [Trestle];
    Sawhorse Dining Table Loft 4 2 480 3 "Workshop trestle table" [Trestle Planks Metal] "Dinner at one end, a bicycle at the other.";
    Refectory Dining Table Classic 5 2 880 4 "Refectory table" [Trestle Turned] "Seats a choir, or six cousins.";
    Gardenroom Dining Table Oak 3 2 240 2 "Garden-room table" [Crossed Planks] "Brings the picnic in from the rain.";
    Gather Dining Table Reed 4 2 430 3 "Caned dining table" [Caned Glass] "Everything tastes of holidays.";
    Slate Dining Table Studio 4 2 910 4 "Concrete dining table" [Stone Slab] "Will outlast the dinner party. And the house.";
    Floating Dining Table Arc 4 2 1120 4 "Oval pedestal table" [Pedestal] "One foot and perfect balance.";
    Marquetry Dining Table Deluxe 5 2 2180 5 "Marquetry dining table" [Parquet Cabriole] "A thousand small woods in agreement.";
    Breakfast Dining Table Simple 2 1 90 1 "Breakfast table" [Tapered] "Room for toast and one newspaper.";
    Mosaic Dining Table Reed 3 2 520 3 "Mosaic table" [Tiles Metal] "Somebody was very patient.";
    Diner Dining RoundTable Loft 2 2 190 2 "Bistro high table" [Metal];
    Yearling Dining RoundTable Classic 3 3 490 3 "Round extension table" [Turned Parquet];
    Tulip Dining RoundTable Arc 3 3 790 4 "Petal pedestal table" [Pedestal];
    Cardtable Dining RoundTable Classic 2 2 280 2 "Club pedestal table" [Turned] "Sticky rings from better evenings.";
    Glassround Dining RoundTable Studio 3 3 690 4 "Glass ring table" [Glass Ring] "Watch your knees. Everyone else can.";
    Drumtable Dining RoundTable Loft 3 3 560 3 "Cable-drum table" [Planks Drums] "Rolled in from the docks.";
    Marbleround Dining RoundTable Deluxe 3 3 1490 5 "Marble tulip table" [Stone Pedestal] "Nobody is ever at the head of it.";
    Rattanround Dining RoundTable Reed 2 2 230 2 "Verandah tea table" [Caned Tripod] "Holds a pot, two cups and a rumour.";
    Tripodtable Dining RoundTable Oak 2 2 210 2 "Tripod breakfast table" [Tripod Planks] "Three legs never wobble. It is geometry.";
    Stack Dining Chair Simple 1 1 43 1 "Stacking chair" [Splat Bare];
    Reed Dining Chair Reed 1 1 115 2 "Seagrass chair" [Caned];
    Slat Dining Chair Oak 1 1 96 2 "Pine ladder chair" [Ladder];
    Upholstered Dining Chair Classic 1 1 180 3 "Piped dining chair" [Oval Piped Velvet];
    SideChair Dining Chair Arc 1 1 260 4 "Bend side chair" [Shell];
    Splatback Dining Chair Classic 1 1 140 3 "Fiddleback chair" [Splat Cabriole Damask] "Plays nothing, but looks as if it could.";
    Crossback Dining Chair Oak 1 1 92 2 "Bistro cross-back chair" [CrossBack Caned] "Pairs with anything, including the wobbly one.";
    Windsor Dining Chair Oak 1 1 118 3 "Windsor chair" [Windsor Turned] "Fourteen sticks and one good idea.";
    Tolix Dining Chair Loft 1 1 84 2 "Canteen steel chair" [Slats Metal Bare] "Survived a decade of lunch hours.";
    Wirechair Dining Chair Studio 1 1 160 3 "Diamond wire chair" [Wire Sled] "Mostly air. Surprisingly supportive.";
    Bouclechair Dining Chair Arc 1 1 290 4 "Teddy dining chair" [Barrel Boucle Tapered] "Guests keep patting it.";
    Channelback Dining Chair Deluxe 1 1 340 5 "Channel-back chair" [Channel Velvet] "Sits up straight so you do not have to.";
    Schoolhouse Dining Chair Simple 1 1 38 1 "Schoolhouse chair" [Splat Bare Tapered] "Please do not lean back on two legs.";
    Harlequin Dining Chair Classic 1 1 210 3 "Tufted host chair" [Tufted Tartan Turned Nailed] "Reserved for whoever carves.";
    Canoe Dining Chair Reed 1 1 170 3 "Canoe cane armchair" [Caned Paddle] "Paddles included. Water is not.";
    Folk Dining Chair Simple 1 1 66 2 "Painted folk chair" [Ladder Gingham] "Somebody's grandmother approved the cushion.";
    Camelchair Dining Chair Deluxe 1 1 380 5 "Salon side chair" [Camel Damask Cabriole Nailed] "Only slightly judgemental.";
    Stool Dining Stool Loft 1 1 72 2 "Workshop stool" [Metal Leather];
    Velvet Dining Stool Deluxe 1 1 176 3 "Plush counter stool" [Turned Velvet Tight];
    Tractor Dining Stool Loft 1 1 96 2 "Tractor seat stool" [Swivel Bare] "Goes round fields. And round.";
    Saddle Dining Stool Oak 1 1 88 2 "Saddle bar stool" [Bare Tapered] "Shaped by many years of leaning on bars.";
    Counterback Dining Stool Studio 1 1 145 3 "Backrest bar stool" [Tight Linen Metal] "For conversations that run on.";
    Ladderstool Dining Stool Classic 1 1 124 3 "Tavern stool" [Ladder Turned Leather] "Knows when it is last orders.";
    Bucketstool Dining Stool Arc 1 1 210 4 "Tub bar stool" [Barrel Swivel Velvet] "Holds you like a good secret.";
    Canestool Dining Stool Reed 1 1 92 2 "Cane-top stool" [Caned Tapered] "Leaves a charming pattern on short trousers.";
    Pew Dining Bench Oak 3 1 198 2 "Harvest bench" [Bare];
    Church Dining Bench Oak 4 1 280 3 "Chapel pew" [Spindle] "Posture assured. Salvation extra.";
    Banquette Dining Bench Classic 3 1 420 3 "Buttoned banquette" [Tufted Leather] "Slide in. Order the pie.";
    Hallbench Dining Bench Studio 3 1 260 3 "Boot-room bench" [Bookcase Linen] "Boots below, sighs above.";
    Slabbench Dining Bench Loft 3 1 230 2 "Sawmill bench" [Bare Metal] "One tree, two legs, no nonsense.";
    Highball Dining Bar Classic 4 2 1290 4 "Seltzer drinks bar";
    WC Bath Toilet Simple 1 2 165 1 "Porcelain WC" [Planks];
    Flush Bath Toilet Studio 1 2 445 3 "Sora low flow WC";
    Porcelain Bath Toilet Deluxe 1 2 930 5 "Crown washlet";
    Throne Bath Toilet Classic 1 2 390 4 "High-cistern WC" [Planks] "Pull the chain and mean it.";
    Ecoflush Bath Toilet Loft 1 2 330 3 "Wall-panel WC" [Slab] "Two buttons. One is braver.";
    Rinse Bath Shower Simple 2 2 295 1 "Corner shower";
    Rain Bath Shower Loft 2 2 690 3 "Slate rain shower";
    Spa Bath Shower Deluxe 3 2 1780 5 "Spa walk-in shower";
    Hammam Bath Shower Reed 2 2 740 4 "Hammam tiled shower" [Tiles Dots] "Steam first, questions later.";
    Metro Bath Shower Classic 2 2 520 3 "Metro tile shower" [Tiles] "The next departure is in five minutes.";
    Rainwalk Bath Shower Studio 3 2 1290 4 "Open rain shower" [Bare] "Weather on demand.";
    Soak Bath Tub Simple 3 2 490 2 "Willow bath" [Slab];
    Slipper Bath Tub Classic 4 2 1170 4 "Cast iron slipper bath" [Cabriole];
    BasinBath Bath Tub Arc 4 2 2140 5 "Lagoon soaking tub" [Round];
    Barreltub Bath Tub Reed 3 2 860 4 "Cedar soaking tub" [Planks] "Deep enough to reconsider everything.";
    Mosaictub Bath Tub Loft 4 2 980 3 "Tiled built-in bath" [Tiles] "A swimming pool with modest goals.";
    Marbletub Bath Tub Deluxe 4 2 3180 5 "Carved stone bath" [Slab Stone] "The floor has been told to be brave.";
    Clawfoot Bath Tub Classic 3 2 930 4 "Clawfoot bath" [Cabriole] "It only looks as if it might walk off.";
    Wash Bath Basin Simple 1 1 90 1 "Cloakroom basin" [Pedestal];
    VanitySink Bath Basin Oak 2 1 230 2 "Maple sink unit" [Doors];
    Vessel Bath Basin Arc 2 1 470 4 "Stone vessel basin" [Gourd];
    Skirtbasin Bath Basin Reed 1 1 140 2 "Skirted basin" [Skirted Stripe] "Hides the pipes and the spare soap.";
    Stationbasin Bath Basin Loft 2 1 340 3 "Washroom steel basin" [Metal] "Wash hands. Return to work. Or do not.";
    Twinbasin Bath Basin Deluxe 3 1 1240 5 "Marble vanity" [Doors Stone Beaded Pulls] "His, hers, or simply more.";
    Slatbasin Bath Basin Studio 2 1 420 3 "Slatted basin unit" [Planks Reeded] "Breathes better than most spas.";
    Mirror Bath Mirror Simple 1 1 65 1 "Daily mirror" [Framed];
    Gold Bath Mirror Arc 2 1 195 3 "Porthole mirror" [Round];
    TallMirror Bath Mirror Classic 2 1 240 3 "Full height mirror" [Arched Tall];
    Sunburst Bath Mirror Classic 2 1 260 4 "Sunburst mirror" [Sputnik] "Good morning, whatever time it is.";
    Cabinetmirror Bath Mirror Simple 1 1 85 1 "Medicine mirror" [Doors] "Plasters, probably.";
    Ovalmirror Bath Mirror Deluxe 1 1 310 4 "Gilt oval mirror" [Oval Crowned] "Adds a frame to an already fine picture.";
    Cloudmirror Bath Mirror Arc 2 1 290 3 "Puddle mirror" [Cloudy] "The forecast is you, with sunny spells.";
    Archmirror Bath Mirror Studio 2 1 240 3 "Archway mirror" [Arched] "A door to a room exactly like this one.";
    Towels Bath Rail Loft 2 1 65 2 "Towel rail";
    Heatrail Bath Rail Studio 1 1 160 3 "Heated towel ladder" [Ladder] "The best two minutes of any winter.";
    Brassrail Bath Rail Classic 2 1 110 3 "Brass towel rail" [Tight] "Polished by grateful hands.";
    Laundry Bath Washer Simple 2 2 360 2 "Whirl washer";
    Steam Bath Washer Deluxe 2 2 940 5 "Stacked laundry";
    Bubblewash Bath Washer Arc 2 2 540 3 "Porthole washer" [Round] "Better plots than some television.";
    Industrial Bath Washer Loft 2 2 780 4 "Launderette washer" [Metal] "Takes coins, but only out of pockets.";
    Partition Bath Screen Reed 3 1 120 2 "Linen room divider" [Caned];
    Slatscreen Bath Screen Oak 3 1 145 2 "Slatted screen" [Slats] "Hides a corner without telling tales.";
    Foldscreen Bath Screen Classic 3 1 310 4 "Painted folding screen" [Arched Leaves] "Three panels of scenic discretion.";
    Louvrescreen Bath Screen Loft 3 1 220 3 "Shutter screen" [Louvre] "For dramatic silhouettes.";
    Draft Office Desk Simple 2 1 110 1 "Drafting desk";
    Courier Office Desk Oak 3 2 290 3 "Courier writing desk" [Tapered Drawers];
    Study Office Desk Loft 4 2 530 3 "Trestle work surface" [Trestle Wide];
    Director Office Desk Deluxe 4 2 970 5 "Director desk" [Doors Turned];
    Rolltop Office Desk Classic 3 2 740 4 "Rolltop bureau" [Doors Framed Turned] "Closes over any amount of paperwork.";
    Secretary Office Desk Oak 2 1 260 3 "Schoolmaster's desk" [Doors Knobs] "Smells of pencil shavings and report cards.";
    Glassdesk Office Desk Studio 3 2 680 4 "Glass-top desk" [Glass Crossed] "Transparent about how little gets done.";
    Hairpindesk Office Desk Simple 2 1 140 2 "Hairpin writing desk" [Hairpin Drawers] "Light on its feet, heavy on deadlines.";
    Vanguard Office Desk Arc 3 2 890 4 "Curved pedestal desk" [Slab Round] "No corners for ideas to get stuck in.";
    Canewriter Office Desk Reed 3 2 420 3 "Correspondent's desk" [Caned Tapered Drawers] "Filed from somewhere warmer.";
    Drafter Office Desk Loft 3 2 510 3 "Architect's trestle" [Trestle Planks Open] "Plans change. The table does not.";
    Chairman Office Desk Deluxe 5 2 1890 5 "Chairman's desk" [Doors Beaded Cabriole Leather] "There is a button under it. Do not press it.";
    Type Office Computer Simple 2 1 560 1 "Desktop station";
    Terminal Office Computer Studio 3 2 1180 3 "Dawn workstation";
    Coder Office Computer Loft 4 2 2150 5 "Dual screen workstation";
    Beige Office Computer Simple 2 1 420 1 "Beige tower station" [Drawers] "Dials up. Eventually.";
    Mission Office Computer Loft 4 2 2890 5 "Mission control desk" [Wide Metal] "All systems go. Mostly to videos of cats.";
    Heirloom Office Computer Classic 3 2 1390 3 "Study workstation" [Drawers Turned] "New tricks for an old desk.";
    Pocket Office Laptop Simple 1 1 525 2 "Notebook";
    StudioBook Office Laptop Deluxe 1 1 1420 5 "Studio notebook";
    Netbook Office Laptop Studio 1 1 380 1 "Pocket netbook" [Flat] "Small screen, wide horizons.";
    StudySeat Office Chair Loft 1 1 220 3 "Swivel task chair" [Swivel Tight Leather];
    Exec Office Chair Deluxe 1 1 490 5 "Executive swivel chair" [Swivel Tufted Leather] "Spins only after hours.";
    Captainchair Office Chair Classic 1 1 310 4 "Banker's swivel chair" [Swivel Slats Leather] "Creaks with authority.";
    Shellswivel Office Chair Arc 1 1 260 3 "Shell desk chair" [Swivel Shell] "Moulded to the average daydream.";
    Meshchair Office Chair Studio 1 1 340 4 "Mesh task chair" [Swivel Wire] "Adjusts in eleven ways you will never find.";
    Saddlestool Office Chair Oak 1 1 130 2 "Clerk's chair" [Splat Leather Bare] "Encourages brief correspondence.";
    Library Office Bookshelf Simple 2 1 125 1 "Paperback library";
    Atlas Office Bookshelf Oak 3 1 420 3 "Atlas bookcase";
    WallBooks Office Bookshelf Classic 4 1 860 4 "Literary wall";
    Rungshelf Office Bookshelf Loft 2 1 240 3 "Ladder bookshelf" [Ladder] "Leans in to hear the good bits.";
    Librarywall Office Bookshelf Deluxe 4 1 1790 5 "Library wall" [Crowned Arched Drawers] "At least one of these opens a passage.";
    Lowshelf Office Bookshelf Studio 3 1 190 2 "Low bookcase" [Low Flat] "The cat has already claimed the top.";
    Pipe Office Bookshelf Loft 3 1 330 3 "Pipe-and-plank bookcase" [Metal Planks] "Plumbed for fiction.";
    Reedshelf Office Bookshelf Reed 2 1 220 2 "Rattan bookcase" [Caned] "Paperbacks with sand still in them.";
    Map Office Globe Classic 1 1 195 2 "Terrestrial globe";
    Starglobe Office Globe Studio 1 1 280 3 "Star globe" [Metal] "Spin it to see where you are not.";
    Volumes Office Books Oak 1 1 34 1 "An armful of stories";
    Encyclopedia Office Books Classic 1 1 78 2 "Leather encyclopaedia" [Leather] "Correct about everything until recently.";
    Leaningbooks Office Books Studio 1 1 42 2 "Tower of novels" [Stack] "The one you want is at the bottom.";
    Bookends Office Books Loft 1 1 58 2 "Books between bookends" [Tall] "Held together by mutual support.";
    Memo Office Board Simple 2 1 59 2 "Cork noticeboard";
    Chalkboard Office Board Oak 2 1 85 2 "Chalkboard" [Slab] "Today's special is leftovers.";
    Whiteboard Office Board Loft 2 1 110 2 "Glass planning board" [Glass] "Every arrow points at somebody else.";
    Magnet Office Board Studio 2 1 72 2 "Magnetic board" [Metal] "Holds takeaway menus with conviction.";
    Paint Studio Easel Oak 2 2 185 2 "Field easel" [A];
    Canvas Studio Easel Studio 2 2 630 5 "Atelier easel" [L Doors];
    Tabletop Studio Easel Simple 2 2 120 1 "Student easel" [E] "Forgives most early work.";
    Studiogrand Studio Easel Deluxe 2 2 1120 5 "Portrait easel" [Doors O] "Hold still. No, stiller.";
    Strings Studio Guitar Simple 1 1 170 1 "Acoustic guitar";
    Bass Studio Guitar Loft 1 1 660 4 "Electric guitar";
    Dread Studio Guitar Classic 1 1 390 3 "Dreadnought guitar" [Bare] "Knows three chords and the truth.";
    Axe Studio Guitar Studio 1 1 980 5 "Twin-horn electric" [Metal] "Neighbours have requested the quiet one.";
    Twang Studio Guitar Oak 1 1 240 2 "Campfire guitar" [Planks] "Slightly smoky, always in tune by the second song.";
    Violin Studio Violin Classic 1 1 480 3 "Concert violin";
    Fiddlestick Studio Violin Oak 1 1 310 2 "Barn-dance fiddle" [Planks] "Speeds up toward the end. So does everyone.";
    Upright Studio Piano Classic 3 2 1350 3 "Chapel upright piano";
    Keys Studio Piano Studio 3 1 530 2 "Digital keys";
    Grand Studio Piano Deluxe 4 4 3900 5 "Nocturne baby grand";
    Honky Studio Piano Oak 3 2 980 2 "Saloon piano" [Planks] "Two keys stick. That is the charm.";
    Spinet Studio Piano Simple 3 2 720 1 "Parlour piano" [Tapered] "Lessons on Thursdays, regrettably.";
    Concert Studio Piano Deluxe 4 4 5600 5 "Concert grand" [Turned] "The room will need to be introduced to it.";
    Rhythm Studio Drum Loft 3 3 860 3 "Warehouse drum kit";
    Jazz Studio Drum Classic 3 3 1240 4 "Jazz kit" [Metal] "Brushes only after ten.";
    Stitch Studio Machine Classic 2 1 385 3 "Spool sewing station";
    Couturier Studio Machine Deluxe 2 1 890 5 "Couturier's machine" [Cabriole] "Hems as quietly as a whispered secret.";
    Buzz Studio Machine Simple 2 1 210 1 "First sewing table" [Tapered] "Curtains today. Trousers tomorrow.";
    Makers Studio Workbench Oak 3 2 420 3 "Woodworkers bench";
    Forge Studio Workbench Loft 4 2 1090 5 "Engineers workbench";
    Hobby Studio Workbench Simple 3 2 260 1 "Shed workbench" [Planks] "For fixing things until they are broken.";
    Potter Studio Workbench Reed 3 2 340 3 "Potting-shed bench" [Drawers] "Soil in the drawers is a feature.";
    Shutter Studio Camera Studio 1 1 385 3 "Photo tripod" [Tapered];
    Bellows Studio Camera Classic 1 1 520 4 "Field camera" [Leather] "Say cheese, slowly, for about a minute.";
    Stargazer Studio Telescope Loft 2 2 585 3 "Ridge telescope";
    Brassscope Studio Telescope Classic 2 2 890 5 "Observatory telescope" [Metal] "The neighbours are not that interesting. Look up.";
    Firstlight Studio Telescope Simple 2 2 230 1 "Beginner's telescope" [Tapered] "The moon, for a start.";
    Tower Kids Bunk Oak 2 4 740 3 "Pine treehouse bunks";
    Captain Kids Bunk Studio 2 4 1050 4 "Captain twin bunks";
    Fortbunk Kids Bunk Simple 2 4 690 3 "Fort bunk beds" [Tent Stars] "Password required after eight.";
    Dockyard Kids Bunk Loft 2 4 860 3 "Dockyard bunks" [Drawers Stripe] "Top bunk is captain. That is the law.";
    Little Kids Bed Studio 2 4 315 2 "First adventure bed" [Boat Stars];
    Critter Kids Bed Arc 2 4 520 3 "Bunny headboard bed" [Cloudy A Dots];
    Racecar Kids Bed Arc 2 4 640 4 "Racing car bed" [Racer Check] "Nought to asleep in nine seconds.";
    Shipbed Kids Bed Oak 2 4 590 3 "Tall ship bed" [Boat Stripe] "Sets sail just after the story.";
    Cloudbed Kids Bed Studio 2 4 480 3 "Cloud bed" [Cloudy Stars] "Light cover with a chance of dreaming.";
    Tiara Kids Bed Classic 2 4 720 4 "Storybook bed" [Crowned Floral] "Pea not included.";
    Tipi Kids Bed Reed 2 4 520 3 "Little lodge bed" [Tent Leaves] "Camping, minus the weather.";
    Stow Kids Chest Studio 2 1 109 2 "Toy trunk" [Stars];
    Pirate Kids Chest Oak 2 1 135 3 "Pirate chest" [Rolled Metal] "X marks the building blocks.";
    Circus Kids Chest Arc 2 1 118 2 "Circus toy box" [Tufted Stars] "Everything inside is louder than it looks.";
    Play Kids Blocks Simple 2 2 75 2 "Wooden construction set" [Cubes];
    Towers Kids Blocks Studio 2 2 58 1 "Stacking rings" [Ring] "Biggest at the bottom. A lesson for us all.";
    Keepblocks Kids Blocks Classic 2 2 94 3 "Castle blocks" [Tall] "Under siege from the youngest.";
    Village Kids Dollhouse Classic 2 1 255 3 "Little orchard house";
    Rowhouse Kids Dollhouse Studio 2 1 295 3 "Townhouse for dolls" [Flat] "Better plumbing than ours.";
    Manor Kids Dollhouse Deluxe 2 1 640 5 "Manor dollhouse" [Stone] "Tiny staff not included.";
    Bear Kids Teddy Reed 1 1 39 2 "Maple teddy bear" [A Boucle];
    Rabbit Kids Teddy Classic 1 1 42 2 "Clover the rabbit" [B Velvet] "Has never once been late.";
    Elephant Kids Teddy Studio 1 1 48 3 "Pocket the elephant" [C Corduroy] "Remembers everything you told it.";
    Dino Kids Teddy Arc 1 1 46 2 "Rex, who is shy" [D Boucle] "Extinct everywhere else.";
    Tracks Kids Train Oak 3 2 186 3 "Hillside rail set";
    Meadows Kids Playmat Studio 3 3 96 2 "Meadow play mat" [M];
    Roadmap Kids Playmat Simple 3 2 72 1 "Little town road mat" [N] "Traffic flows perfectly. Take notes.";
    Pony Kids Horse Classic 2 1 125 3 "Rocking pony";
    Dapple Kids Horse Deluxe 2 1 340 5 "Carousel horse" [Nailed] "Still hears the organ on quiet nights.";
    Crayon Kids Drawing Studio 2 2 172 3 "Junior craft table";
    Crafts Kids Drawing Simple 2 2 98 1 "Paint-splash table" [Tapered] "Pre-splashed for your convenience.";
    Rocket Kids Slide Studio 2 4 375 3 "Comet slide";
    Tunnel Kids Slide Oak 2 4 290 2 "Backyard slide" [Planks] "The queue is imaginary but very strict.";
    Swing Kids Swing Oak 4 3 510 4 "Cherry garden swing";
    Duo Kids Swing Loft 4 3 440 3 "Steel swing frame" [Bare Metal] "Higher. No, higher.";
    Quiet Kids Bookshelf Studio 2 1 215 2 "First library";
    Storytime Kids Bookshelf Simple 2 1 130 1 "Low picture-book shelf" [Low] "The best ones are chewed at the corners.";
    Rack Fitness Weights Loft 3 2 620 3 "Strength station";
    Bar Fitness Weights Simple 2 1 155 1 "Dumbbell rack";
    Garage Fitness Weights Oak 3 2 390 2 "Garage weight bench" [Planks] "Also holds laundry, traditionally.";
    Chromebells Fitness Weights Deluxe 2 1 380 4 "Chrome dumbbell tree" [Metal] "Beautiful. Heavy. Mostly beautiful.";
    Ride Fitness Bike Studio 2 3 430 3 "Spin bicycle";
    Summit Fitness Bike Loft 2 3 970 4 "Summit trainer";
    Commuter Fitness Bike Simple 2 3 260 1 "Basement bicycle" [Bare] "Ten thousand kilometres. Same basement.";
    Stride Fitness Treadmill Simple 2 4 680 2 "Pace treadmill";
    Incline Fitness Treadmill Deluxe 2 4 1450 5 "Incline runner";
    Jogger Fitness Treadmill Studio 2 4 890 3 "City jogger" [Flat] "Hills available on request.";
    Bag Fitness Punchbag Loft 2 2 260 2 "Boxing bag" [Tall];
    Speedball Fitness Punchbag Classic 2 2 210 3 "Free-standing bag" [Round] "Always gets back up. An example to us all.";
    Mat Fitness Yoga Simple 2 4 49 1 "Stretch mat";
    Cork Fitness Yoga Reed 2 4 110 3 "Cork yoga mat";
    Zen Fitness Yoga Deluxe 2 4 160 4 "Studio practice mat" [Flat] "Unrolls with serene indifference.";
    BasketBall Fitness Hoop Loft 3 3 495 4 "Driveway hoop";
    Picnic Garden Bench Oak 3 1 135 2 "Park slat bench" [Slats];
    Iron Garden Bench Classic 3 1 260 3 "Iron garden bench" [Iron];
    Lovers Garden Bench Classic 3 1 340 4 "Rose-garden bench" [CrossBack] "Two may sit. Three may gossip.";
    Stonebench Garden Bench Loft 3 1 390 3 "Stone garden bench" [Stone] "Cool in summer. Instructive in winter.";
    Woodland Garden Bench Reed 3 1 180 2 "Willow bench" [Spindle] "Partial to dappled shade.";
    Chaise Garden Deckchair Reed 2 4 185 3 "West pier lounger" [Slats Stripe];
    SunBed Garden Deckchair Deluxe 2 4 710 5 "Laguna sun bed" [Shell];
    Seaside Garden Deckchair Simple 2 4 95 1 "Seaside deckchair" [Slats Stripe Bare] "Pinches only the unwary.";
    Poolside Garden Deckchair Studio 2 4 460 4 "Poolside lounger" [Metal] "Five positions, all of them horizontal.";
    Hammocky Garden Deckchair Reed 2 4 310 3 "Rattan lounger" [Caned Leaves Throw] "Has cancelled your three o'clock.";
    Deck Garden Chair Reed 1 1 95 2 "Patio chair" [Slats];
    Adirondack Garden Chair Oak 1 1 130 3 "Lakeside chair" [Slats Paddle Bare] "Low, wide and in no hurry.";
    Ironchair Garden Chair Classic 1 1 150 3 "Wrought-iron chair" [Wire Metal Leaves] "Bring your own cushion. It did.";
    Bistro Garden RoundTable Loft 2 2 190 2 "Pavement café table" [Tapered];
    Parkcafe Garden RoundTable Classic 2 2 240 3 "Wrought café table" [Metal Tiles] "Small coffee, large afternoon.";
    Coal Garden Grill Simple 2 2 215 2 "Kettle barbecue";
    Sunday Garden Grill Loft 3 2 690 4 "Sunday gas grill";
    Smoker Garden Grill Oak 2 2 380 4 "Backyard smoker" [Round] "Dinner is in eleven hours.";
    Outdoorkitchen Garden Grill Deluxe 4 2 2190 5 "Outdoor kitchen" [Metal Wide] "The indoor kitchen is jealous.";
    Market Garden Planter Simple 2 1 70 1 "Kitchen herb box";
    Vegetables Garden Planter Oak 4 2 180 3 "Raised vegetable bed";
    Trellis Garden Planter Classic 2 1 130 2 "Trellis planter" [Ladder] "Gives the beans something to aim for.";
    Trough Garden Planter Loft 3 1 160 3 "Galvanised trough" [Metal] "Horses not included. Basil is.";
    Standing Garden Planter Studio 3 1 190 3 "Stand-up planter" [Tall] "Gardening without the groaning.";
    Glasshouse Garden Greenhouse Studio 4 4 1250 5 "Hothouse nursery";
    Wildflower Garden Flower Reed 2 1 33 2 "Wildflower border" [Daisy];
    Rose Garden Flower Classic 2 2 96 3 "English rose urn" [Rose Stone C];
    Lavender Garden Flower Reed 3 1 58 2 "Lavender border" [Lavender] "Bees have booked for the season.";
    Tulipbed Garden Flower Studio 2 2 84 3 "Tulip bed" [Tulip Framed E] "Stands to attention every spring.";
    Sunflowers Garden Flower Oak 2 1 62 2 "Sunflower row" [Sunflower] "Follows the sun. Ignores you.";
    Hedgerow Garden Flower Classic 3 1 110 3 "Clipped hedge" [Hedge] "Good fences need trimming.";
    Rosebed Garden Flower Deluxe 3 2 190 4 "Rose bed" [Rose Round D] "Named after someone's formidable aunt.";
    Lilyurn Garden Flower Deluxe 2 2 150 4 "Lily urn" [Lily Shell B] "Makes the drive feel longer.";
    Fernbed Garden Flower Loft 2 1 48 1 "Fern corner" [Fern] "Happiest where you cannot see it.";
    Cottagebed Garden Flower Simple 3 2 90 2 "Cottage border" [Daisy Framed F] "Planned to look unplanned.";
    Maple Garden Tree Oak 3 3 295 3 "Japanese maple" [Maple];
    Lemon Garden Tree Reed 2 2 145 2 "Meyer lemon tree" [Citrus Caned];
    Olive Garden Tree Classic 3 3 335 3 "Old olive" [Olive];
    Cherrytree Garden Tree Classic 3 3 380 4 "Cherry blossom tree" [Cherry] "Ten perfect days a year.";
    Birchtree Garden Tree Studio 3 3 260 3 "Silver birch" [Birch] "Peels politely.";
    Willowtree Garden Tree Reed 4 4 420 4 "Weeping willow" [Willow] "Not sad. Just relaxed.";
    Palmtree Garden Tree Arc 3 3 360 3 "Queen palm" [Palm] "Improves the weather by association.";
    Topiarytree Garden Tree Deluxe 2 2 240 4 "Clipped bay tree" [Topiary Stone] "Haircuts on the first of the month.";
    Bird Garden Birdhouse Simple 1 1 54 2 "Sparrow feeder" [Rect];
    Dovecote Garden Birdhouse Classic 1 1 160 3 "Dovecote" [Tall] "Rooms available. Cooing distance to seeds.";
    Birdbath Garden Birdhouse Deluxe 1 1 190 4 "Stone bird bath" [Stone] "Reservations open at dawn.";
    Cascade Garden Fountain Classic 4 4 895 4 "Courtyard fountain";
    Wallfountain Garden Fountain Studio 3 2 780 4 "Water wall" [Slab] "Turns the volume of the city down.";
    Pond Garden Fountain Reed 3 3 520 3 "Bubbling bowl" [Low] "Wishes accepted in small change.";
    Swanfountain Garden Fountain Deluxe 4 4 1680 5 "Swan fountain" [Critter] "Graceful above. Plumbing below.";
    Shade Garden Parasol Reed 3 3 245 3 "Striped parasol";
    Marketparasol Garden Parasol Oak 4 4 310 3 "Market umbrella" [Block] "Shade for a whole committee.";
    Beach Garden Parasol Arc 3 3 160 2 "Beach umbrella" [Stripe] "Waves sold separately.";
    Can Garden Watering Classic 1 1 28 1 "Copper watering can" [Metal];
    Tincan Garden Watering Loft 1 1 36 2 "Galvanised watering can" [Metal] "Leaks exactly as much as it should.";
    Patiotable Garden Table Oak 4 2 340 2 "Patio dining table" [Planks Crossed Wide] "Wasps by invitation only.";
    Mosaicpatio Garden Table Reed 3 2 460 3 "Courtyard mosaic table" [Tiles Metal Crossed] "Broken plates, happily married.";
    Stonelantern Garden Lantern Reed 1 1 140 3 "Stone garden lantern" [Stone] "Points the way to nowhere in particular.";
    Moonlantern Garden Lantern Studio 1 1 78 2 "Moon lantern" [Round Paper] "A smaller, nearer moon.";
    Stormlantern Garden Lantern Loft 1 1 64 2 "Storm lantern" [Tall Cage] "Has seen weather.";
    Lookout Garden Telescope Reed 2 2 340 2 "Harbour lookout" [Metal] "Ships, gulls, and the ice-cream van.";
    Gnome Garden Sculpture Simple 1 1 59 1 "Garden gnome" [Bell] "Moves slightly when you are not looking.";
    Flamingo Garden Sculpture Studio 1 1 44 1 "Lawn flamingo" [Wader] "Tasteful, in the plural.";
    Chimes Garden Sculpture Reed 1 1 88 2 "Standing wind chimes" [Chimes] "A little night music, weather willing.";
    Sundial Garden Sculpture Classic 1 1 230 3 "Column sundial" [Column] "Accurate, weather permitting.";
    CabinTV Electronics Television Simple 2 1 330 1 "Channel television" [Tapered];
    Vision Electronics Television Studio 3 1 720 3 "Vision media centre";
    Cinema Electronics Television Deluxe 5 1 1980 5 "Panorama cinema" [Slab];
    Consoletv Electronics Television Classic 3 1 540 2 "Walnut console television" [Tapered] "Three channels and a warm glow.";
    Wallscreen Electronics Television Studio 4 1 1390 4 "Slatwall cinema screen" [Slab] "The slats are for the sound. And for show.";
    Portable Electronics Television Arc 2 1 260 1 "Kitchen portable" [Tapered] "Best picture near the window.";
    Movie Electronics Projector Loft 4 1 1280 4 "Screen projector";
    Homecinema Electronics Projector Classic 4 1 980 3 "Reel-night projector" [Turned] "Bring popcorn. And patience.";
    HiFi Electronics Speaker Studio 1 1 235 3 "Hi-fi speaker";
    Bookshelfspeaker Electronics Speaker Classic 1 1 140 2 "Walnut bookshelf speakers" [Low] "Makes whispers sound expensive.";
    Orbspeaker Electronics Speaker Arc 1 1 310 4 "Orb speaker" [Round] "Fills the room from the middle out.";
    Stagestack Electronics Speaker Loft 1 1 520 5 "Stage monitors" [Tall] "Eleven is available.";
    Radio Electronics Radio Classic 1 1 95 2 "Marina radio" [Arched];
    Transistor Electronics Radio Arc 1 1 48 1 "Beach transistor" [Flat] "Cricket, static, cricket.";
    Wireless Electronics Radio Deluxe 1 1 240 4 "Cathedral wireless" [Arched] "Still picks up nineteen forty-eight.";
    Player Electronics Turntable Loft 1 1 390 4 "Analog turntable";
    Portableplayer Electronics Turntable Arc 1 1 160 2 "Suitcase record player" [Bare] "Has been to every party you missed.";
    Audiophile Electronics Turntable Deluxe 1 1 890 5 "Reference turntable" [Metal] "You can hear the drummer think.";
    Vinyl Electronics Record Loft 1 1 48 1 "Rare vinyl crate";
    Cratejazz Electronics Record Oak 1 1 62 2 "Crate of old jazz" [Planks] "Mostly blue. Occasionally green.";
    Console Electronics ConsoleGame Studio 1 1 320 3 "Arc home console";
    Cartridge Electronics ConsoleGame Simple 1 1 120 1 "Cartridge console" [Flat] "Blow on it. Everybody did.";
    Nextgen Electronics ConsoleGame Loft 1 1 540 5 "Upright games console" [Tall] "Needs a small update. Four hours.";
    Phone Electronics Phone Classic 1 1 73 1 "Desk telephone" [Round];
    Wallphone Electronics Phone Studio 1 1 92 2 "Cordless handset" [Flat] "Currently under a cushion.";
    Princess Electronics Phone Arc 1 1 110 3 "Gossip telephone" [Round] "The cord reaches the kitchen.";
    Fan Electronics Fan Loft 1 1 128 2 "Tower fan" [Tall];
    Columnfan Electronics Fan Studio 1 1 170 3 "Column fan" [Column] "A breeze with excellent posture.";
    Basket Storage Basket Reed 1 1 34 1 "Woven hamper" [Caned];
    Hamper Storage Basket Studio 1 1 62 2 "Poplin bin" [Linen];
    Knitbasket Storage Basket Simple 1 1 44 2 "Rope basket" [Knit] "Everything on the floor, but in one place.";
    Leatherbin Storage Basket Loft 1 1 92 3 "Leather hamper" [Leather] "The best-dressed socks in the house.";
    Wirebin Storage Basket Studio 1 1 39 1 "Wire basket" [Metal] "Hides absolutely nothing.";
    Slatbin Storage Basket Oak 1 1 56 2 "Slatted laundry box" [Louvre] "Patient until about Thursday.";
    Hall Storage CoatStand Classic 1 1 91 2 "Oak hall tree";
    Hooks Storage CoatStand Loft 2 1 165 2 "Open garment rail";
    Peg Storage CoatStand Oak 2 1 140 2 "Peg rail and bench" [Doors] "One peg per person. In principle.";
    Branch Storage CoatStand Reed 1 1 74 2 "Branch coat stand" [Planks] "Blooms with scarves every October.";
    Halltree Storage CoatStand Deluxe 2 1 590 5 "Grand hall stand" [Doors Tufted] "Every umbrella you ever lost ends up in one.";
    Drawer Storage Dresser Simple 2 1 105 1 "Basic drawers";
    Mudroom Storage Dresser Loft 3 1 340 3 "Locker drawers" [Metal Cups Wide] "Gloves. Other gloves. One glove.";
    Tallboy Storage Dresser Studio 2 1 310 3 "Slim tallboy" [Tall Flat] "Small footprint, big sock energy.";
    Locker Storage Wardrobe Loft 2 1 225 2 "Steel lockers";
    Pine Storage Shelf Simple 2 1 86 1 "Pine shelf unit";
    Crate Storage Shelf Loft 3 1 245 3 "Industrial shelves";
    Cubewall Storage Shelf Studio 3 1 240 2 "Cube shelving" [Cubes Low] "Nine little rooms with no rent.";
    Etagere Storage Shelf Deluxe 2 1 640 5 "Brass etagere" [Metal Glass] "Holds one vase and a great deal of air.";
    Islandshelf Storage Shelf Reed 2 1 160 2 "Island shelf" [Caned Low] "Shells to the left, driftwood to the right.";
    Archshelf Storage Shelf Arc 2 1 380 4 "Arched display shelf" [Arched] "Makes a jar look like an heirloom.";
    Leaning Storage Shelf Simple 2 1 98 1 "Leaning shelf" [Ladder] "Relaxed about the whole thing.";
    Dresserrack Storage Shelf Classic 3 1 520 3 "Plate-rack dresser" [Crowned Drawers] "The good plates are for looking at.";
    Larder Storage Cabinet Classic 2 1 390 3 "Larder cabinet";
    Curio Storage Cabinet Deluxe 3 1 810 4 "Curio display case";
    Hutch Storage Cabinet Oak 3 1 620 3 "Farmhouse hutch" [Doors Framed Planks] "Jam on the top shelf. Always the top shelf.";
    Filing Storage Cabinet Loft 2 1 210 2 "Filing cabinet" [Cubes Metal Pulls] "Filed under M, for miscellaneous.";
    Lacquer Storage Cabinet Arc 3 1 790 4 "Reeded drinks cabinet" [Reeded Doors Stone] "Opens at six. Sharpish.";
    Vitrine Storage Cabinet Studio 2 1 560 4 "Glass vitrine" [Glass Flat] "Dust it or it will tell people.";
    Jelly Storage Cabinet Reed 2 1 330 3 "Cane pantry cabinet" [Caned Knobs] "Ventilation for onions and secrets.";
    Marqueterie Storage Cabinet Deluxe 3 1 1480 5 "Mirrored bar cabinet" [Mirrored Pulls Cabriole] "Looks at you before you look in it.";
    Shoes Storage Chest Oak 2 1 93 2 "Boot trunk";
    Quilt Storage Chest Classic 3 1 279 3 "Cedar blanket chest";
    Steamer Storage Chest Classic 2 1 240 3 "Steamer trunk" [Rolled Leather Nailed] "Labels from cities you must build yourself.";
    Reedchest Storage Chest Reed 2 1 120 2 "Rattan chest" [Caned] "Creaks when opened. Good security.";
    Windowchest Storage Chest Simple 3 1 160 2 "Window-seat chest" [Tufted Linen] "Lid down, tea up.";
    Footlocker Storage Chest Loft 2 1 140 2 "Army footlocker" [Metal] "At ease.";
    Cone Lighting FloorLamp Simple 1 1 72 1 "Reading lamp" [Arm Cone];
    Tripod Lighting FloorLamp Oak 1 1 125 2 "Tripod lamp" [Tripod Drumbase];
    Pole Lighting FloorLamp Arc 2 1 325 4 "Luna floor lamp" [Stack Globe];
    Silk Lighting FloorLamp Deluxe 1 1 480 4 "Silk column light" [Column];
    Arcolamp Lighting FloorLamp Arc 2 2 540 5 "Arching floor lamp" [Arm Dome Stone] "Leans over to read your page.";
    Pharmacy Lighting FloorLamp Loft 1 1 190 3 "Pharmacy floor lamp" [Arm Cone Metal] "Prescribed for late chapters.";
    Papercolumn Lighting FloorLamp Reed 1 1 110 2 "Paper column lamp" [Column Paper] "Moonlight, folded flat.";
    Lampshelf Lighting FloorLamp Studio 1 1 175 3 "Shelf lamp" [Shelved Drumbase] "Holds your place, your cup and the light.";
    Treelamp Lighting FloorLamp Classic 1 1 240 3 "Turned standard lamp" [Turned Pleated] "Fringe benefits optional.";
    Halolamp Lighting FloorLamp Studio 1 1 320 4 "Halo floor lamp" [Ring] "Flatters everyone equally.";
    Bubbles Lighting FloorLamp Arc 1 1 380 4 "Stacked globe lamp" [Stack Globe] "Three bubbles that never popped.";
    Wickerlamp Lighting FloorLamp Reed 1 1 98 2 "Wicker lantern lamp" [Lantern] "Draws patterns on the ceiling for free.";
    Tentlamp Lighting FloorLamp Simple 1 1 84 1 "Tepee lamp" [Tent Paper] "Camping lights, city hours.";
    ShadeLamp Lighting Lamp Simple 1 1 48 1 "Bedside lamp" [Stick Drumbase];
    Pear Lighting Lamp Arc 1 1 145 3 "Pear table lamp" [Gourd Drumbase];
    Banker Lighting Lamp Classic 1 1 210 3 "Library lamp" [Banker];
    Mushroomlamp Lighting Lamp Arc 1 1 180 4 "Mushroom lamp" [Mushroom] "Glows softly. Do not eat.";
    Anglelamp Lighting Lamp Loft 1 1 92 2 "Workshop desk lamp" [Arm Cone] "Bows politely in all directions.";
    Columnlamp Lighting Lamp Deluxe 1 1 290 4 "Fluted column lamp" [Column Pleated] "Small ruin, large shade.";
    Goose Lighting Lamp Studio 1 1 135 3 "Rabbit night light" [Critter] "Also a little afraid of the dark.";
    Pebblestack Lighting Lamp Reed 1 1 88 2 "Stacked pebble lamp" [Stack Empire] "Balanced by someone very calm.";
    Cubelamp Lighting Lamp Simple 1 1 54 1 "Cube lamp" [Cubes] "Six sides and one good idea.";
    Tripodlamp Lighting Lamp Oak 1 1 78 2 "Little tripod lamp" [Tripod Drumbase] "The big one's nephew.";
    Clamlamp Lighting Lamp Classic 1 1 240 4 "Shell lamp" [Shell] "Opens around dusk.";
    Paperlantern Lighting Lamp Reed 1 1 46 1 "Paper cube lantern" [Lantern Paper] "Folded with great care, once.";
    Ringlamp Lighting Lamp Studio 1 1 210 4 "Eclipse lamp" [Ring] "Safe to look at directly.";
    Gingerjar Lighting Lamp Classic 1 1 160 3 "Ginger jar lamp" [Gourd Empire] "Contains no ginger.";
    Sconce Lighting Sconce Loft 1 1 78 2 "Brass wall light" [Arm Cone];
    Frost Lighting Sconce Arc 1 1 160 3 "Frosted wall light" [Shell Globe];
    Candlewall Lighting Sconce Classic 1 1 120 3 "Twin candle sconce" [Crowned] "For corridors with a past.";
    Torchere Lighting Sconce Deluxe 1 1 240 4 "Column wall light" [Column] "Holds a pose after dark.";
    Lanternwall Lighting Sconce Oak 1 1 86 2 "Coach-house lantern" [Lantern] "Welcomes everyone, including moths.";
    Ringwall Lighting Sconce Studio 1 1 190 4 "Ring wall light" [Ring] "A quiet halo for the hallway.";
    GlobeLight Lighting Pendant Simple 1 1 59 1 "Globe pendant" [Globe];
    Rattan Lighting Pendant Reed 2 2 132 2 "Rattan pendant" [Caned];
    Chandelier Lighting Pendant Classic 3 3 520 4 "Chandelier" [Crowned];
    Cluster Lighting Pendant Deluxe 3 2 740 5 "Orbit cluster" [Stack Globe];
    Sputnik Lighting Pendant Arc 2 2 480 4 "Starburst pendant" [Sputnik] "Launched in fifty-seven. Never came down.";
    Domepend Lighting Pendant Loft 1 1 140 2 "Factory dome pendant" [Dome] "Clocks in at dusk.";
    Paperball Lighting Pendant Simple 2 2 45 1 "Paper globe shade" [Paper] "Lightest thing you will ever dust.";
    Linear Lighting Pendant Studio 3 1 390 4 "Billiard bar pendant" [Boat] "Makes any table feel important.";
    Hoopring Lighting Pendant Deluxe 3 3 890 5 "Crystal ring chandelier" [Ring] "Counting the drops is a hobby in itself.";
    Cagebulb Lighting Pendant Loft 1 1 88 2 "Caged bulb pendant" [Cage] "For its own protection.";
    Wagon Lighting Pendant Oak 3 3 360 3 "Cartwheel chandelier" [Crowned Planks] "The cart did not need it any more.";
    Bellglass Lighting Pendant Classic 1 1 165 3 "Bell glass pendant" [Bell] "Rings only if you are tall.";
    Armspider Lighting Pendant Arc 3 3 620 4 "Spider-arm pendant" [Arm Cone] "Eight legs, no webs.";
    Beacon Lighting Lantern Classic 1 1 90 2 "Porch lantern" [Cage];
    Glow Lighting Neon Studio 2 1 205 3 "Sunset neon" [A];
    Starneon Lighting Neon Loft 2 1 215 3 "Neon shooting star" [G] "Make a wish. Then find the switch.";
    Coffeeneon Lighting Neon Oak 1 1 165 3 "Neon coffee cup" [H] "Open all hours, in spirit.";
    Heartneon Lighting Neon Arc 1 1 160 2 "Neon heart" [B] "Still on, even when nobody is home.";
    Boltneon Lighting Neon Loft 1 1 170 3 "Neon lightning bolt" [C] "Strikes the same place every night.";
    Cactusneon Lighting Neon Reed 1 1 180 3 "Neon cactus" [D] "Low water, high voltage.";
    Moonneon Lighting Neon Studio 1 1 175 3 "Neon moon" [E] "Always the same phase. Ours.";
    Drinkneon Lighting Neon Classic 1 1 190 3 "Neon cocktail" [F] "It is evening somewhere behind the glass.";
    Wax Lighting Candle Reed 1 1 24 2 "Cedar candle" [Stack];
    Candelabra Lighting Candle Classic 1 1 120 4 "Candelabra" [Crowned] "For dinner, duels and power cuts.";
    Tapers Lighting Candle Studio 1 1 36 2 "Trio of tapers" [Stick] "Tall, thin and slightly dramatic.";
    Jarcandle Lighting Candle Simple 1 1 18 1 "Jar candle" [Glass] "Smells of a forest that has been to university.";
    Tealights Lighting Candle Reed 1 1 22 1 "Tea-light bowl" [Round] "A tiny harbour at night.";
    Stripe Decor Rug Simple 3 2 75 2 "Pavilion striped rug" [B];
    Braided Decor Rug Reed 3 3 139 2 "Braided round rug" [Round O];
    Parade Decor Carpet Classic 4 3 350 3 "Medallion rug" [D];
    Salon Decor Carpet Deluxe 6 4 790 5 "Knot and wool carpet" [C];
    Persian Decor Carpet Deluxe 5 4 1480 5 "Garden-of-paradise carpet" [D] "There is one deliberate mistake. Keep looking.";
    Gallerycarpet Decor Carpet Studio 6 4 690 4 "Gallery carpet" [I] "Admission free. Shoes off.";
    Tribal Decor Carpet Reed 5 4 560 3 "Caravan carpet" [E] "Crossed two deserts to reach your lounge.";
    LoopRug Decor Rug Arc 4 4 360 4 "Ripple circle rug" [Round H];
    Trellisrug Decor Rug Studio 4 3 290 3 "Atlas trellis rug" [F] "Diamonds, all the way to the wall.";
    Kilim Decor Rug Reed 4 3 320 4 "Kilim rug" [E] "Every zigzag is on purpose.";
    Checker Decor Rug Arc 4 3 210 3 "Checkerboard rug" [G] "White to move.";
    Ombre Decor Rug Studio 4 3 260 3 "Ombré wool rug" [J] "Starts here. Ends somewhere paler.";
    Chevronrug Decor Rug Loft 4 3 240 3 "Chevron runner rug" [K] "Points at the biscuits.";
    Spiral Decor Rug Arc 3 3 230 3 "Spiral rug" [Round L] "Do not stare for long.";
    Blobs Decor Rug Studio 4 3 350 4 "Cut-out rug" [I] "Scissors, wool and a strong opinion.";
    Archrug Decor Rug Arc 3 2 190 3 "Archways rug" [R] "Three doors to the floor.";
    Sheepskin Decor Rug Oak 2 2 140 2 "Sheepskin" [Shell] "The sheep is fine. It grew another.";
    Hallrunner Decor Rug Classic 5 2 260 3 "Hall runner" [D] "Always arrives before you do.";
    Floralrug Decor Rug Classic 4 3 340 3 "Rose garden rug" [P] "Needs no watering. Please.";
    Plainrug Decor Rug Simple 4 3 95 1 "Plain wool rug" [A] "Shows restraint. And footprints.";
    Braidround Decor Rug Oak 3 3 150 2 "Rag-rug circle" [Round O Beaded] "Every shirt you ever loved.";
    Sunround Decor Rug Reed 4 4 280 3 "Jute sun rug" [Round H] "Warm underfoot, even in March.";
    Welcome Decor Doormat Reed 2 1 20 1 "Coconut doormat" [Q];
    Starmat Decor Doormat Studio 2 1 28 2 "Bold stripe doormat" [B] "Gets walked over. Rises above it.";
    Checkmat Decor Doormat Arc 2 1 32 2 "Checkerboard mat" [G] "Knights enter first.";
    Landscape Decor Art Classic 3 1 250 3 "Hills at dusk" [C];
    Valley Decor Art Oak 2 1 180 2 "Golden foothills" [P];
    Clouds Decor Art Deluxe 4 1 760 5 "Coastal light" [B Tall];
    Rainbowart Decor Art Studio 2 1 140 2 "After the rain" [H] "Ends just behind the sofa.";
    Nightcity Decor Art Loft 3 1 340 3 "City at one in the morning" [G] "Every lit window has a story. You wrote some.";
    Wavesart Decor Art Reed 2 1 220 3 "The third wave" [N] "The first two were practice.";
    Portraitart Decor Art Deluxe 1 1 980 5 "Portrait of a patron" [O Tall] "Follows you round the room. Politely.";
    Stilllife Decor Art Classic 2 1 310 4 "Still life with fruit" [L] "The fruit was eaten in 1911.";
    Abstractart Decor Art Arc 3 1 690 4 "Untitled, probably" [K] "Hang it either way up. We did.";
    Fieldart Decor Art Deluxe 3 1 1240 5 "Two rectangles, resting" [D] "Worth more than the wall.";
    Meadowart Decor Art Oak 2 1 160 2 "Wildflower meadow" [R] "Sneezing is optional.";
    Sunriseart Decor Art Studio 2 1 190 3 "First light" [P] "For people who will never see one.";
    Moonart Decor Art Classic 2 1 230 3 "Moon over the bay" [J] "The owl is just out of frame.";
    Colour Decor Print Studio 2 1 95 2 "Colour study" [D];
    Geometry Decor Print Loft 2 1 175 3 "Three forms" [E];
    Mapprint Decor Print Classic 2 1 120 3 "Old town map" [Q] "The river has since been corrected.";
    Catprint Decor Print Simple 1 1 35 1 "Cat, sitting" [S] "It was going to sit there anyway.";
    Fernprint Decor Print Reed 1 1 48 2 "Pressed fern print" [F] "Botany without the mud.";
    Gridprint Decor Print Loft 1 1 64 2 "Grid study no. 9" [M] "Nos. 1 to 8 were less straight.";
    Triangles Decor Print Arc 1 1 72 3 "Triangles, agreeing" [I] "A rare moment of consensus.";
    Trioprint Decor Print Studio 3 1 210 4 "Set of three prints" [Cubes] "Straighten one and the others sulk.";
    Gallerywall Decor Print Classic 3 1 340 4 "Gallery wall" [Stack] "Hung in one afternoon and one argument.";
    Photo Decor Frame Classic 1 1 55 2 "Keepsake frame" [T];
    Familyframe Decor Frame Oak 1 1 62 2 "Family photograph" [T Slab] "Everyone blinked but you.";
    Goldframe Decor Frame Deluxe 1 1 210 4 "Gilded keepsake frame" [O Crowned] "The frame cost more than the holiday.";
    Drapes Decor Blinds Reed 2 1 99 2 "Linen curtains" [Drape];
    Shutters Decor Blinds Loft 2 1 144 3 "Wood blinds" [Louvre];
    Romanblind Decor Blinds Studio 2 1 110 2 "Roman blind" [Pleated Linen] "Folds itself up out of respect.";
    Rollerblind Decor Blinds Simple 2 1 48 1 "Roller blind" [Rolled Stripe] "Occasionally leaves at speed.";
    Velvetdrapes Decor Blinds Deluxe 2 1 380 5 "Theatre drapes" [Drape Crowned Velvet] "Applause at nine, darkness at ten.";
    Floraldrapes Decor Blinds Classic 2 1 150 3 "Tie-back curtains" [Drape Bow Floral] "The bow does most of the work.";
    Voile Decor Blinds Reed 2 1 88 2 "Voile curtains" [Drape Tent] "Keeps out nothing but the glare.";
    Foldshutters Decor Blinds Oak 2 1 190 3 "Folding shutters" [Doors Louvre] "Opens like the first page.";
    Paperblind Decor Blinds Loft 2 1 76 2 "Paper blind" [Paper Rungs] "Shadows perform nightly.";
    Clock Decor Clock Classic 1 1 79 2 "Railway clock" [Round];
    Cuckoo Decor Clock Oak 1 1 165 3 "Cuckoo clock" [Crowned] "Has strong feelings about noon.";
    Starclock Decor Clock Arc 1 1 190 4 "Starburst clock" [Sputnik] "Time flies outward.";
    Kitcat Decor Clock Studio 1 1 84 2 "Cat clock" [Shell] "Its tail keeps better time than its eyes.";
    Squareclock Decor Clock Loft 1 1 72 2 "Factory square clock" [Cubes] "Always five minutes to home time.";
    Pothos Decor Pot Simple 1 1 37 1 "Trailing pothos" [Trailing];
    Palm Decor Pot Reed 2 2 119 3 "Kentia palm" [Palm Caned];
    Fiddle Decor Pot Studio 1 1 86 2 "Fiddle leaf fig" [Fig Tapered];
    Monstera Decor Pot Studio 2 2 95 3 "Swiss cheese plant" [Monstera Bare] "Bigger every time you look away.";
    Snakeplant Decor Pot Loft 1 1 54 2 "Snake plant" [Snake Metal] "Impossible to disappoint.";
    Cactuspot Decor Pot Reed 1 1 38 1 "Flowering cactus" [Cactus Stone] "Prefers its personal space.";
    Bonsaipot Decor Pot Deluxe 1 1 360 5 "Ancient bonsai" [Bonsai Bare] "Older than the house. Smaller than the cat.";
    Orchidpot Decor Pot Deluxe 1 1 180 4 "White orchid" [Orchid Fluting] "Three ice cubes and no eye contact.";
    Fernpot Decor Pot Classic 1 1 46 2 "Boston fern" [Fern Gourd] "Lives for a steamy bathroom.";
    Bamboopot Decor Pot Reed 2 2 130 3 "Bamboo screen pot" [Bamboo Caned] "Grows a storey if you let it.";
    Aloepot Decor Pot Simple 1 1 28 1 "Aloe" [Aloe Tapered] "First aid on a windowsill.";
    Lilypot Decor Pot Classic 1 1 64 3 "Peace lily" [Lily Shell] "Faints dramatically. Recovers by lunch.";
    Rubberpot Decor Pot Oak 1 1 78 2 "Rubber plant" [Rubber Knit] "Shiny, sturdy, stubborn.";
    Topiarypot Decor Pot Deluxe 1 1 220 4 "Three-ball topiary" [Topiary Shell] "A poodle, but quieter.";
    Vase Decor Vase Arc 1 1 56 2 "Stoneware vessel" [Gourd];
    Tulips Decor Vase Classic 1 1 88 3 "Tulip bouquet" [Floral Glass];
    Budvase Decor Vase Studio 1 1 34 1 "Bud vase pair" [Stack] "Room for exactly one good stem.";
    Pampas Decor Vase Reed 1 1 72 2 "Pampas jar" [Leaves Column] "Sheds a little. Regrets nothing.";
    Daffodils Decor Vase Simple 1 1 29 1 "Jug of daffodils" [Floral Shell] "Spring, by the handful.";
    Cotton Decor Vase Oak 1 1 58 2 "Cotton stems" [Dots Gourd] "Soft punctuation for a shelf.";
    Bottleship Decor Vase Classic 1 1 140 4 "Ship in a bottle" [Boat Glass] "Nobody will say how.";
    Celadon Decor Vase Deluxe 1 1 420 5 "Celadon urn" [Shell] "Survived two dynasties and one toddler.";
    Fruits Decor Bowl Oak 1 1 45 2 "Fruit bowl" [Bare];
    Glassbowl Decor Bowl Arc 1 1 84 3 "Art glass bowl" [Glass] "For keys, sweets or admiration.";
    Stackbowls Decor Bowl Studio 1 1 52 2 "Nested mixing bowls" [Nested] "The smallest one is for eggs.";
    Wirebowl Decor Bowl Loft 1 1 38 1 "Wire fruit bowl" [Wire] "Limes keep escaping.";
    Terrarium Decor Bowl Reed 1 1 96 3 "Glass cloche garden" [Cloche] "It has its own weather.";
    Totem Decor Sculpture Oak 1 1 390 3 "Carved totem" [Spool];
    Teatray Decor Bowl Deluxe 1 1 128 4 "Porcelain tea tray" [Tiles] "Steeped in tradition. And tea.";
    Cakestand Decor Bowl Classic 1 1 74 3 "Cake under glass" [Stack] "Evidence, preserved.";
    Sphere Decor Sculpture Deluxe 2 2 1260 5 "Orb sculpture" [Globe];
    Ringsculpt Decor Sculpture Studio 1 1 340 3 "Standing ring" [Ring] "It is about absence. Or doughnuts.";
    Bust Decor Sculpture Classic 1 1 620 4 "Portrait bust" [Shell] "Never interrupts.";
    Sail Decor Sculpture Reed 1 1 280 3 "Driftwood sail" [Boat] "Catches the light, mostly.";
    Cairn Decor Sculpture Loft 1 1 240 2 "Stone cairn" [Stack] "You are here.";
    Hound Decor Sculpture Deluxe 1 1 890 5 "Bronze hound" [Critter] "Good boy. Very heavy boy.";
    Fish Decor Aquarium Studio 2 1 355 3 "Reef aquarium";
    Tank Decor Aquarium Deluxe 4 2 1090 5 "Lagoon aquarium";
    Goldfishbowl Decor Aquarium Simple 1 1 74 1 "Goldfish bowl" [Round] "Every lap is brand new.";
    Cloudscreen Decor Screen Arc 3 1 260 3 "Paper screen" [Paper] "Turns a lamp into weather.";
    Check Leisure Chess Classic 2 2 245 3 "Tournament chess set" [Rect];
    Grandmaster Leisure Chess Deluxe 2 2 980 5 "Grandmaster's table" [Cabriole] "It has already seen your next move.";
    Parkchess Leisure Chess Loft 2 2 290 2 "Park chess table" [Metal] "Pigeons optional, advice inevitable.";
    Coin Leisure Arcade Loft 2 2 695 3 "Midway arcade";
    Racerarcade Leisure Arcade Arc 2 2 890 4 "Speedway arcade" [Racer] "No licence required.";
    Classicarcade Leisure Arcade Simple 2 2 480 2 "Corner-shop arcade" [Flat] "The high score is still 'BOB'.";
    Drop Leisure Pinball Studio 2 3 835 4 "Meteor pinball";
    Woodrail Leisure Pinball Classic 2 3 1290 5 "Wood-rail pinball" [Turned] "Tilts at the first unkind word.";
    Striker Leisure Foosball Oak 3 2 395 3 "Table football";
    Barfoosball Leisure Foosball Loft 3 2 640 4 "Bar football table" [Metal] "No spinning. That means you.";
    Corner Leisure Pool Classic 5 3 1375 4 "Corner billiards";
    Loungepool Leisure Pool Studio 5 3 1980 5 "Lounge billiards" [Velvet Tapered] "Shoots straighter than its owner.";
    Pubpool Leisure Pool Simple 5 3 860 2 "Pub pool table" [Block] "Slopes gently toward the regulars.";
    Dart Leisure Darts Loft 1 1 86 2 "Dartboard" [Doors];
    Pubdarts Leisure Darts Simple 1 1 42 1 "Bare dartboard" [Bare] "The wall round it tells the story.";
    Deal Leisure Cards Classic 2 2 225 3 "Cards table" [Round];
    Pokertable Leisure Cards Deluxe 3 3 890 5 "High-stakes card table" [Round Turned] "The house always tidies up.";
    Domino Leisure Cards Reed 2 2 160 2 "Courtyard card table" [Tapered] "Loser makes the lemonade.";
    Host Leisure Bar Deluxe 4 2 1670 5 "Clubroom bar";
    Tikibar Leisure Bar Reed 4 2 890 3 "Tiki bar" [Caned Planks] "Tiny umbrellas are compulsory.";
    Neonbar Leisure Bar Loft 4 2 1390 4 "Loft bar" [Metal Planks] "Shaken, stirred, occasionally spilled.";
}

pub const FINISHES: &[(&str, u32)] = &[
    ("Linen", 0xece2ce),
    ("Stone", 0xb4aba1),
    ("Oat", 0xd8b381),
    ("Clay", 0xba694e),
    ("Ochre", 0xe5a647),
    ("Cognac", 0x93533b),
    ("Nutmeg", 0x604133),
    ("Espresso", 0x38282a),
    ("Sand", 0xcfa976),
    ("Sage", 0x98ad8b),
    ("Bay", 0x527a6e),
    ("Peacock", 0x22676b),
    ("Pine", 0x2c5246),
    ("Ice", 0xadc7d0),
    ("Sea glass", 0x53a8af),
    ("Lake", 0x426c92),
    ("Indigo", 0x31415e),
    ("Ink", 0x282e38),
    ("Coal", 0x37383b),
    ("Cloud", 0xf5f4eb),
    ("Coral", 0xeb7767),
    ("Currant", 0x893c50),
    ("Blush", 0xe6a599),
    ("Fig", 0x774963),
    ("Iris", 0x9c8dbf),
    ("Lemon", 0xdccc64),
    ("Apple", 0x8aae4c),
    ("Poppy", 0xbf3e38),
    ("Royal", 0x365ebb),
    ("Aubergine", 0x49384f),
];
