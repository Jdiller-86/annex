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
}

macro_rules! stock {
    ($($id:ident $room:ident $form:ident $style:ident $w:literal $d:literal $price:literal $q:literal $label:literal;)*)=>{
        #[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,Serialize,Deserialize)]
        pub enum Product { $($id,)* }
        pub const SHOP:&[Product]=&[$(Product::$id,)*];
        impl Product {
            pub const fn spec(self)->Spec {
                match self{$(Self::$id=>Spec{name:$label,room:Room::$room,form:Form::$form,style:Style::$style,size:[$w,$d],price:$price,quality:$q},)*}
            }
        }
    }
}

stock! {
    StudioSofa Living Sofa Simple 3 2 280 2 "Milo apartment sofa";
    Porto Living Sofa Oak 4 2 510 3 "Porto linen sofa";
    Parkside Living Sofa Classic 5 2 910 4 "Parkside button back";
    Longboat Living Sofa Loft 6 2 1160 4 "Longboat three seat";
    Crescent Living Sofa Arc 5 2 1740 5 "Crescent velvet lounge";
    Dune Living Sofa Reed 4 2 460 3 "Dune cane loveseat";
    Loam Living Sofa Studio 3 2 750 4 "Loam cloud loveseat";
    Regal Living Sofa Deluxe 6 2 2750 5 "Regent salon sofa";
    BookNook Living Armchair Simple 2 2 140 1 "Cove reading chair";
    Sable Living Armchair Classic 2 2 530 4 "Sable wing chair";
    Loop Living Armchair Arc 2 2 675 5 "Loop barrel chair";
    Strand Living Armchair Reed 2 2 290 3 "Strand lounge chair";
    Cantilever Living Armchair Loft 2 2 440 3 "Steel sling chair";
    Cushion Living Ottoman Arc 1 1 65 1 "Ripple pouf";
    Ottoman Living Ottoman Deluxe 2 1 280 3 "Saddle footstool";
    Cabin Living CoffeeTable Oak 2 1 105 2 "Cabin coffee bench";
    Flint Living CoffeeTable Loft 3 2 350 3 "Flint stone table";
    Cove Living CoffeeTable Arc 2 2 535 4 "Orbit tea table";
    Ledge Living Console Loft 3 1 230 2 "Edge media shelf";
    Tambour Living Console Classic 4 1 490 4 "Tambour sideboard";
    Hearth Living Fireplace Classic 3 1 950 4 "Linden mantel";
    Stove Living Fireplace Loft 2 2 610 3 "Foundry wood stove";
    Folding Sleep Bed Simple 2 4 220 1 "Cotton single";
    Single Sleep Bed Oak 2 4 460 3 "Ash platform bed";
    Sleigh Sleep Bed Classic 3 4 750 3 "Sleigh full bed";
    GardenBed Sleep Bed Reed 3 4 940 4 "Bay cane double";
    Queen Sleep Bed Studio 4 4 1190 4 "Moss upholstered queen";
    LoftBed Sleep Bed Loft 4 5 1590 4 "Dixon low platform";
    Suite Sleep Bed Arc 4 5 2410 5 "Suite channel bed";
    Canopy Sleep Bed Deluxe 4 5 3400 5 "Colonnade canopy bed";
    Trundle Sleep Daybed Reed 4 2 440 2 "Wicker day bed";
    Guest Sleep Daybed Oak 4 2 520 3 "Ferry guest bed";
    Step Sleep SideTable Simple 1 1 49 1 "Little night table";
    Spindle Sleep SideTable Classic 1 1 130 2 "Spindle bedside";
    Mushroom Sleep SideTable Arc 2 2 310 4 "Pebble nightstand";
    Shaker Sleep Dresser Oak 2 1 270 2 "Shaker drawers";
    Marble Sleep Dresser Deluxe 3 1 920 4 "Stone top dresser";
    Woven Sleep Wardrobe Reed 2 1 420 3 "Screen wardrobe";
    Alder Sleep Wardrobe Classic 3 2 760 4 "Alder armoire";
    GlassCloset Sleep Wardrobe Studio 4 2 1270 5 "Gallery closet";
    Boudoir Sleep Vanity Classic 3 1 590 3 "Pearl dressing table";
    Vanity Sleep Vanity Arc 2 1 840 4 "Halo vanity";
    Icebox Kitchen Fridge Simple 2 2 280 1 "Chill compact fridge";
    Cooler Kitchen Fridge Studio 2 2 730 3 "Ellis tall refrigerator";
    Butcher Kitchen Fridge Loft 3 2 1680 5 "Brushed steel French door";
    Retro Kitchen Fridge Arc 2 2 1210 4 "Sundae curved fridge";
    Ring Kitchen Cooker Simple 2 2 310 1 "Four ring range";
    Roast Kitchen Cooker Classic 2 2 890 3 "Bluebell enamel oven";
    Burner Kitchen Cooker Loft 3 2 1470 4 "Juniper restaurant range";
    Chef Kitchen Cooker Deluxe 3 2 2900 5 "Plate induction range";
    Birch Kitchen Counter Simple 2 1 105 1 "Birch counter";
    Block Kitchen Counter Oak 2 1 290 3 "Butcher block";
    Speckle Kitchen Counter Studio 2 1 580 4 "Terrazzo counter";
    Inset Kitchen Counter Classic 2 1 440 3 "Inset pantry worktop";
    Prep Kitchen Island Oak 3 2 390 2 "Preparation island";
    Peninsula Kitchen Island Deluxe 4 2 1260 4 "Travertine island";
    Basin Kitchen Sink Simple 2 1 140 1 "Steel kitchen sink";
    FarmSink Kitchen Sink Classic 2 1 480 3 "Farmhouse sink";
    DoubleSink Kitchen Sink Loft 3 1 680 4 "Twin bowl sink";
    Dish Kitchen Dishwasher Studio 2 1 570 3 "Swift dishwasher";
    Silent Kitchen Dishwasher Deluxe 2 1 1060 5 "Whisper dishwasher";
    Drip Kitchen Coffee Simple 1 1 59 1 "Morning drip brewer";
    Coffee Kitchen Coffee Loft 1 1 255 4 "Local espresso machine";
    Kettle Kitchen Kettle Classic 1 1 70 2 "Whistling kettle";
    Microwave Kitchen Microwave Simple 1 1 135 2 "Minute microwave";
    Toast Kitchen Toaster Arc 1 1 89 2 "Daybreak toaster";
    Lunch Dining Table Simple 2 2 110 1 "Window lunch table";
    FarmTable Dining Table Oak 4 2 390 3 "Orchard farmhouse table";
    Sol Dining Table Studio 4 2 620 3 "Sol oak dining table";
    Banquet Dining Table Deluxe 6 2 1490 5 "Borough banquet table";
    Diner Dining RoundTable Loft 2 2 190 2 "Bistro high table";
    Yearling Dining RoundTable Classic 3 3 490 3 "Round extension table";
    Tulip Dining RoundTable Arc 3 3 790 4 "Petal pedestal table";
    Stack Dining Chair Simple 1 1 43 1 "Stacking chair";
    Reed Dining Chair Reed 1 1 115 2 "Seagrass chair";
    Slat Dining Chair Oak 1 1 96 2 "Pine ladder chair";
    Upholstered Dining Chair Classic 1 1 180 3 "Piped dining chair";
    SideChair Dining Chair Arc 1 1 260 4 "Bend side chair";
    Stool Dining Stool Loft 1 1 72 2 "Workshop stool";
    Velvet Dining Stool Deluxe 1 1 176 3 "Plush counter stool";
    Pew Dining Bench Oak 3 1 198 2 "Harvest bench";
    Highball Dining Bar Classic 4 2 1290 4 "Seltzer drinks bar";
    WC Bath Toilet Simple 1 2 165 1 "Porcelain WC";
    Flush Bath Toilet Studio 1 2 445 3 "Sora low flow WC";
    Porcelain Bath Toilet Deluxe 1 2 930 5 "Crown washlet";
    Rinse Bath Shower Simple 2 2 295 1 "Corner shower";
    Rain Bath Shower Loft 2 2 690 3 "Slate rain shower";
    Spa Bath Shower Deluxe 3 2 1780 5 "Spa walk-in shower";
    Soak Bath Tub Simple 3 2 490 2 "Willow bath";
    Slipper Bath Tub Classic 4 2 1170 4 "Cast iron slipper bath";
    BasinBath Bath Tub Arc 4 2 2140 5 "Lagoon soaking tub";
    Wash Bath Basin Simple 1 1 90 1 "Cloakroom basin";
    VanitySink Bath Basin Oak 2 1 230 2 "Maple sink unit";
    Vessel Bath Basin Arc 2 1 470 4 "Stone vessel basin";
    Mirror Bath Mirror Simple 1 1 65 1 "Daily mirror";
    Gold Bath Mirror Arc 2 1 195 3 "Porthole mirror";
    TallMirror Bath Mirror Classic 2 1 240 3 "Full height mirror";
    Towels Bath Rail Loft 2 1 65 2 "Towel rail";
    Laundry Bath Washer Simple 2 2 360 2 "Whirl washer";
    Steam Bath Washer Deluxe 2 2 940 5 "Stacked laundry";
    Partition Bath Screen Reed 3 1 120 2 "Linen room divider";
    Draft Office Desk Simple 2 1 110 1 "Drafting desk";
    Courier Office Desk Oak 3 2 290 3 "Courier writing desk";
    Study Office Desk Loft 4 2 530 3 "Trestle work surface";
    Director Office Desk Deluxe 4 2 970 5 "Director desk";
    Type Office Computer Simple 2 1 560 1 "Desktop station";
    Terminal Office Computer Studio 3 2 1180 3 "Dawn workstation";
    Coder Office Computer Loft 4 2 2150 5 "Dual screen workstation";
    Pocket Office Laptop Simple 1 1 525 2 "Notebook";
    StudioBook Office Laptop Deluxe 1 1 1420 5 "Studio notebook";
    StudySeat Office Chair Loft 1 1 220 3 "Swivel task chair";
    Library Office Bookshelf Simple 2 1 125 1 "Paperback library";
    Atlas Office Bookshelf Oak 3 1 420 3 "Atlas bookcase";
    WallBooks Office Bookshelf Classic 4 1 860 4 "Literary wall";
    Map Office Globe Classic 1 1 195 2 "Terrestrial globe";
    Volumes Office Books Oak 1 1 34 1 "An armful of stories";
    Memo Office Board Simple 2 1 59 2 "Cork noticeboard";
    Paint Studio Easel Oak 2 2 185 2 "Field easel";
    Canvas Studio Easel Studio 2 2 630 5 "Atelier easel";
    Strings Studio Guitar Simple 1 1 170 1 "Acoustic guitar";
    Bass Studio Guitar Loft 1 1 660 4 "Electric guitar";
    Violin Studio Violin Classic 1 1 480 3 "Concert violin";
    Upright Studio Piano Classic 3 2 1350 3 "Chapel upright piano";
    Keys Studio Piano Studio 3 1 530 2 "Digital keys";
    Grand Studio Piano Deluxe 4 4 3900 5 "Nocturne baby grand";
    Rhythm Studio Drum Loft 3 3 860 3 "Warehouse drum kit";
    Stitch Studio Machine Classic 2 1 385 3 "Spool sewing station";
    Makers Studio Workbench Oak 3 2 420 3 "Woodworkers bench";
    Forge Studio Workbench Loft 4 2 1090 5 "Engineers workbench";
    Shutter Studio Camera Studio 1 1 385 3 "Photo tripod";
    Stargazer Studio Telescope Loft 2 2 585 3 "Ridge telescope";
    Tower Kids Bunk Oak 2 4 740 3 "Pine treehouse bunks";
    Captain Kids Bunk Studio 2 4 1050 4 "Captain twin bunks";
    Little Kids Bed Studio 2 4 315 2 "First adventure bed";
    Critter Kids Bed Arc 2 4 520 3 "Bunny headboard bed";
    Stow Kids Chest Studio 2 1 109 2 "Toy trunk";
    Play Kids Blocks Simple 2 2 75 2 "Wooden construction set";
    Village Kids Dollhouse Classic 2 1 255 3 "Little orchard house";
    Bear Kids Teddy Reed 1 1 39 2 "Maple teddy bear";
    Tracks Kids Train Oak 3 2 186 3 "Hillside rail set";
    Meadows Kids Playmat Studio 3 3 96 2 "Meadow play mat";
    Pony Kids Horse Classic 2 1 125 3 "Rocking pony";
    Crayon Kids Drawing Studio 2 2 172 3 "Junior craft table";
    Rocket Kids Slide Studio 2 4 375 3 "Comet slide";
    Swing Kids Swing Oak 4 3 510 4 "Cherry garden swing";
    Quiet Kids Bookshelf Studio 2 1 215 2 "First library";
    Rack Fitness Weights Loft 3 2 620 3 "Strength station";
    Bar Fitness Weights Simple 2 1 155 1 "Dumbbell rack";
    Ride Fitness Bike Studio 2 3 430 3 "Spin bicycle";
    Summit Fitness Bike Loft 2 3 970 4 "Summit trainer";
    Stride Fitness Treadmill Simple 2 4 680 2 "Pace treadmill";
    Incline Fitness Treadmill Deluxe 2 4 1450 5 "Incline runner";
    Bag Fitness Punchbag Loft 2 2 260 2 "Boxing bag";
    Mat Fitness Yoga Simple 2 4 49 1 "Stretch mat";
    Cork Fitness Yoga Reed 2 4 110 3 "Cork yoga mat";
    BasketBall Fitness Hoop Loft 3 3 495 4 "Driveway hoop";
    Picnic Garden Bench Oak 3 1 135 2 "Park slat bench";
    Iron Garden Bench Classic 3 1 260 3 "Iron garden bench";
    Chaise Garden Deckchair Reed 2 4 185 3 "West pier lounger";
    SunBed Garden Deckchair Deluxe 2 4 710 5 "Laguna sun bed";
    Deck Garden Chair Reed 1 1 95 2 "Patio chair";
    Bistro Garden RoundTable Loft 2 2 190 2 "Pavement café table";
    Coal Garden Grill Simple 2 2 215 2 "Kettle barbecue";
    Sunday Garden Grill Loft 3 2 690 4 "Sunday gas grill";
    Market Garden Planter Simple 2 1 70 1 "Kitchen herb box";
    Vegetables Garden Planter Oak 4 2 180 3 "Raised vegetable bed";
    Glasshouse Garden Greenhouse Studio 4 4 1250 5 "Hothouse nursery";
    Wildflower Garden Flower Reed 2 1 33 2 "Wildflower border";
    Rose Garden Flower Classic 2 2 96 3 "English rose urn";
    Maple Garden Tree Oak 3 3 295 3 "Japanese maple";
    Lemon Garden Tree Reed 2 2 145 2 "Meyer lemon tree";
    Olive Garden Tree Classic 3 3 335 3 "Old olive";
    Bird Garden Birdhouse Simple 1 1 54 2 "Sparrow feeder";
    Cascade Garden Fountain Classic 4 4 895 4 "Courtyard fountain";
    Shade Garden Parasol Reed 3 3 245 3 "Striped parasol";
    Can Garden Watering Classic 1 1 28 1 "Copper watering can";
    CabinTV Electronics Television Simple 2 1 330 1 "Channel television";
    Vision Electronics Television Studio 3 1 720 3 "Vision media centre";
    Cinema Electronics Television Deluxe 5 1 1980 5 "Panorama cinema";
    Movie Electronics Projector Loft 4 1 1280 4 "Screen projector";
    HiFi Electronics Speaker Studio 1 1 235 3 "Hi-fi speaker";
    Radio Electronics Radio Classic 1 1 95 2 "Marina radio";
    Player Electronics Turntable Loft 1 1 390 4 "Analog turntable";
    Vinyl Electronics Record Loft 1 1 48 1 "Rare vinyl crate";
    Console Electronics ConsoleGame Studio 1 1 320 3 "Arc home console";
    Phone Electronics Phone Classic 1 1 73 1 "Desk telephone";
    Fan Electronics Fan Loft 1 1 128 2 "Tower fan";
    Basket Storage Basket Reed 1 1 34 1 "Woven hamper";
    Hamper Storage Basket Studio 1 1 62 2 "Poplin bin";
    Hall Storage CoatStand Classic 1 1 91 2 "Oak hall tree";
    Hooks Storage CoatStand Loft 2 1 165 2 "Open garment rail";
    Drawer Storage Dresser Simple 2 1 105 1 "Basic drawers";
    Locker Storage Wardrobe Loft 2 1 225 2 "Steel lockers";
    Pine Storage Shelf Simple 2 1 86 1 "Pine shelf unit";
    Crate Storage Shelf Loft 3 1 245 3 "Industrial shelves";
    Larder Storage Cabinet Classic 2 1 390 3 "Larder cabinet";
    Curio Storage Cabinet Deluxe 3 1 810 4 "Curio display case";
    Shoes Storage Chest Oak 2 1 93 2 "Boot trunk";
    Quilt Storage Chest Classic 3 1 279 3 "Cedar blanket chest";
    Cone Lighting FloorLamp Simple 1 1 72 1 "Reading lamp";
    Tripod Lighting FloorLamp Oak 1 1 125 2 "Tripod lamp";
    Pole Lighting FloorLamp Arc 2 1 325 4 "Luna floor lamp";
    Silk Lighting FloorLamp Deluxe 1 1 480 4 "Silk column light";
    ShadeLamp Lighting Lamp Simple 1 1 48 1 "Bedside lamp";
    Pear Lighting Lamp Arc 1 1 145 3 "Pear table lamp";
    Banker Lighting Lamp Classic 1 1 210 3 "Library lamp";
    Sconce Lighting Sconce Loft 1 1 78 2 "Brass wall light";
    Frost Lighting Sconce Arc 1 1 160 3 "Frosted wall light";
    GlobeLight Lighting Pendant Simple 1 1 59 1 "Globe pendant";
    Rattan Lighting Pendant Reed 2 2 132 2 "Rattan pendant";
    Chandelier Lighting Pendant Classic 3 3 520 4 "Chandelier";
    Cluster Lighting Pendant Deluxe 3 2 740 5 "Orbit cluster";
    Beacon Lighting Lantern Classic 1 1 90 2 "Porch lantern";
    Glow Lighting Neon Studio 2 1 205 3 "Sunset neon";
    Wax Lighting Candle Reed 1 1 24 2 "Cedar candle";
    Stripe Decor Rug Simple 3 2 75 2 "Pavilion striped rug";
    Braided Decor Rug Reed 3 3 139 2 "Braided round rug";
    Parade Decor Carpet Classic 4 3 350 3 "Medallion rug";
    Salon Decor Carpet Deluxe 6 4 790 5 "Knot and wool carpet";
    LoopRug Decor Rug Arc 4 4 360 4 "Ripple circle rug";
    Welcome Decor Doormat Reed 2 1 20 1 "Coconut doormat";
    Landscape Decor Art Classic 3 1 250 3 "Hills at dusk";
    Valley Decor Art Oak 2 1 180 2 "Golden foothills";
    Clouds Decor Art Deluxe 4 1 760 5 "Coastal light";
    Colour Decor Print Studio 2 1 95 2 "Colour study";
    Geometry Decor Print Loft 2 1 175 3 "Three forms";
    Photo Decor Frame Classic 1 1 55 2 "Keepsake frame";
    Drapes Decor Blinds Reed 2 1 99 2 "Linen curtains";
    Shutters Decor Blinds Loft 2 1 144 3 "Wood blinds";
    Clock Decor Clock Classic 1 1 79 2 "Railway clock";
    Pothos Decor Pot Simple 1 1 37 1 "Trailing pothos";
    Palm Decor Pot Reed 2 2 119 3 "Kentia palm";
    Fiddle Decor Pot Studio 1 1 86 2 "Fiddle leaf fig";
    Vase Decor Vase Arc 1 1 56 2 "Stoneware vessel";
    Tulips Decor Vase Classic 1 1 88 3 "Tulip bouquet";
    Fruits Decor Bowl Oak 1 1 45 2 "Fruit bowl";
    Totem Decor Sculpture Oak 1 1 390 3 "Carved totem";
    Sphere Decor Sculpture Deluxe 2 2 1260 5 "Orb sculpture";
    Fish Decor Aquarium Studio 2 1 355 3 "Reef aquarium";
    Tank Decor Aquarium Deluxe 4 2 1090 5 "Lagoon aquarium";
    Check Leisure Chess Classic 2 2 245 3 "Tournament chess set";
    Coin Leisure Arcade Loft 2 2 695 3 "Midway arcade";
    Drop Leisure Pinball Studio 2 3 835 4 "Meteor pinball";
    Striker Leisure Foosball Oak 3 2 395 3 "Table football";
    Corner Leisure Pool Classic 5 3 1375 4 "Corner billiards";
    Dart Leisure Darts Loft 1 1 86 2 "Dartboard";
    Deal Leisure Cards Classic 2 2 225 3 "Cards table";
    Host Leisure Bar Deluxe 4 2 1670 5 "Clubroom bar";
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
