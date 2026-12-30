//! A trait carries its description and the activities and skills that
//! back it. Residents choose from the ordinary actions available at home.
use super::*;
use crate::life::action::Act;

macro_rules! personality{
    ($($id:ident $label:literal $talent:ident [$($act:ident),+] $hint:literal;)*)=>{
        options!(Trait{$($id=>$label,)*});
        impl Trait{
            pub fn talent(self)->Talent {match self{$(Self::$id=>Talent::$talent,)*}}
            pub fn interests(self)->&'static [Act] {match self{$(Self::$id=>&[$(Act::$act),+],)*}}
            pub fn hint(self)->&'static str{match self{$(Self::$id=>$hint,)*}}
        }
    }
}
personality! {
    // Basics
    Creative "Creative" Art [Paint, Photo, Show, Write] "Finds inspiration in galleries and learns to paint faster.";
    Athletic "Athletic" Sport [Match, Workout, Stretch] "Chooses exercise and builds fitness quickly.";
    Bookish "Bookish" Logic [Research, Read, Learn] "Wants quiet reading and learns logic faster.";
    Social "Outgoing" Social [Dance, Visit, Chat] "Needs more company and makes friends easily.";
    Shy "Reserved" Logic [Write, Think, Observe] "Enjoys solitude. Prefers a quiet room for studying.";
    Tidy "Orderly" Craft [Clean, Laundry, Dishes] "Notices a mess and tackles household chores independently.";
    Maker "Inventive" Craft [Craft, Code, Fix, Observe] "Tackles repairs and learns to craft quickly.";
    Foodie "Food lover" Cooking [Bake, Meal, Dine] "Cooks from scratch and gets more pleasure from a good meal.";
    Outdoors "Outdoorsy" Garden [Volunteer, WalkPark, Tend] "Enjoys gardening and a day at the park.";
    Driven "Ambitious" Tech [Learn, Contract, Code] "Pursues promotions and takes on more work.";
    Music "Musical" Music [Practice, Music, Dance] "Practises often and improves quickly on an instrument.";
    Caring "Caring" Care [Volunteer, Care, Teach] "Checks on loved ones and gives better care.";
    Night "Night owl" Tech [Code, Game, Observe] "Stays up late and has more energy after dark.";
    Thrifty "Thrifty" Craft [Fix, Upgrade, Harvest] "Spends less on ingredients and day trips.";
    Playful "Playful" Social [Game, Toy, Match, Joke] "Loves games and needs more fun in the day.";
    Calm "Easygoing" Care [Stretch, Fish, Admire] "Bad experiences fade sooner. Tends to defuse conflict.";
    // Interests
    Photographer "Photographer" Art [Photo, Show, WalkPark] "Looks for new subjects and gains art skill behind the camera.";
    Author "Writer" Art [Write, Read, Research] "Turns quiet afternoons into stories and studies at the library.";
    Baker "Baker" Cooking [Bake, Serve, Dishes] "Enjoys making treats to share and learns recipes quickly.";
    Gardener "Green thumb" Garden [Plant, Tend, Harvest] "Looks for things to grow and learns more from every harvest.";
    Stargazer "Stargazer" Logic [Observe, Read, Think] "Enjoys the night sky, reflection and learning through observation.";
    Inventor "Tinkerer" Tech [Upgrade, Fix, Craft] "Upgrades appliances and likes making things by hand.";
    Dancer "Dancer" Sport [Dance, Music, Stretch] "Happiest on a dance floor. Learns fitness from movement.";
    Gamer "Gamer" Tech [Game, Code, Watch] "Chooses games to unwind and enjoys making software.";
    Scholar "Researcher" Logic [Research, Class, Learn] "Likes classes and library trips. Learns logic quickly.";
    ArtLover "Art lover" Art [Show, Admire, Paint] "Visits exhibitions and looks for art at home.";
    Naturalist "Naturalist" Garden [WalkPark, Fish, Observe] "Enjoys the park, aquariums and observing the world.";
    Performer "Performer" Music [Concert, Practice, Duet] "Likes an audience and practises for public performances.";
    Explorer "Explorer" Logic [Bus, Show, WalkPark] "Explores the city by bus and seeks out new places.";
    SportFan "Sports fan" Sport [Match, Watch, Workout] "Seeks out games around town and watches sports at home.";
    Chef "Home chef" Cooking [Serve, Meal, Bake] "Prefers cooking a big meal for everyone.";
    Collector "Collector" Art [Shop, Admire, Photo] "Browses shops and appreciates decorative objects.";
    // Company
    Warm "Warm" Social [Hug, Call, Chat] "Likes familiar faces and puts friends at ease with a hug.";
    Witty "Witty" Social [Joke, Visit, Game] "Tells jokes and can rescue a conversation that starts badly.";
    Romantic "Romantic" Social [Date, Flirt, Dine] "Enjoys dates and warms to romance with trusted adults.";
    Private "Private" Logic [Read, Think, Write] "Values personal space. Crowds and prying questions can embarrass them.";
    Generous "Generous" Care [Gift, Share, Volunteer] "Likes helping neighbours and sharing home-cooked food.";
    Mentor "Mentor" Care [Teach, Care, Research] "Offers help with schoolwork. Builds caregiving skill quickly.";
    Family "Family minded" Care [Share, Care, Serve] "Makes time for relatives and looks for ways to care for them.";
    Peacemaker "Peacemaker" Social [Sorry, Hug, Stretch] "Tries to settle disputes and responds well to sincere apologies.";
    Outspoken "Outspoken" Social [Argue, Chat, Class] "Enjoys a lively debate but can lose patience during a disagreement.";
    Loyal "Loyal" Care [Call, Visit, Gift] "Maintains old friendships and prefers promises they can keep.";
    Hospitable "Host" Cooking [Invite, Serve, Bake] "Welcomes friends and wants food ready for visitors.";
    Competitive "Competitive" Sport [Match, Game, Workout] "Likes a challenge, especially against another player.";
    Listener "Listener" Care [Chat, Call, Read] "Makes space for another person's troubles and practises patience.";
    Independent "Independent" Craft [Craft, Code, Think] "Prefers solo projects and needs less social time.";
    Sentimental "Sentimental" Art [Photo, Gift, Write] "Keeps reminders of important days. Cherishes friends for longer.";
    Charitable "Civic minded" Care [Volunteer, WalkPark, Care] "Looks for community projects and opportunities to help.";
    // Habits
    Morning "Early riser" Sport [Stretch, Workout, WalkPark] "Has energy early in the morning and likes starting the day outdoors.";
    Homebody "Homebody" Cooking [Read, Watch, Bake] "Relaxes at home more often than going into town.";
    Optimist "Optimist" Social [Dance, Chat, Think] "Sees the good in a day. Pleasant experiences linger.";
    Sensitive "Sensitive" Care [Read, Music, Fish] "Feels disappointment deeply and looks for soothing pastimes.";
    Bold "Bold" Tech [Fix, Observe, Class] "Tries unfamiliar things. Unlikely to dread a first meeting.";
    Anxious "Cautious" Logic [Read, Learn, Think] "Worries about awkward encounters and likes familiar activities.";
    Methodical "Methodical" Logic [Learn, Dishes, Code] "Prefers careful study and a tidy work space.";
    LaidBack "Unhurried" Art [Rest, Watch, Think] "Takes time to unwind. Enjoys relaxing without a goal.";
    Perfectionist "Perfectionist" Craft [Clean, Practice, Craft] "Practises until the details feel right. Dislikes untidy rooms.";
    Dreamer "Dreamer" Art [Think, Write, Paint] "Daydreams and turns ideas into art.";
    Energetic "Energetic" Sport [Workout, Dance, Match] "Enjoys active breaks and can keep going for longer.";
    LightSleeper "Light sleeper" Care [Nap, Rest, Read] "Loses sleep near loud activities and may nap during the day.";
    FrugalCook "Resourceful" Cooking [Eat, Harvest, Tend] "Uses leftovers and home-grown ingredients before buying food.";
    QuietTech "Quiet worker" Tech [Code, Contract, Read] "Enjoys solo work but loses focus near noise.";
    Traditional "Traditional" Craft [Craft, Serve, Fish] "Values a home-made meal and takes pleasure in handwork.";
    Adventurous "Adventurous" Sport [WalkPark, Class, Match] "Seeks active outings and enjoys testing new skills.";
}

impl Trait {
    pub fn conflicts(self, t: Self) -> bool {
        use Trait::*;
        let pair = |a, b| (self == a && t == b) || (self == b && t == a);
        pair(Social, Shy)
            || pair(Night, Morning)
            || pair(Private, Social)
            || pair(Independent, Social)
            || pair(Anxious, Bold)
            || pair(Outspoken, Peacemaker)
            || pair(Sensitive, Calm)
            || pair(LaidBack, Driven)
            || pair(Homebody, Explorer)
    }
}

impl Profile {
    pub fn personality(&self) -> impl Iterator<Item = Trait> + '_ {
        self.traits
            .iter()
            .chain(self.extra_traits.iter().flatten())
            .copied()
    }
    pub fn trait_at(&self, slot: usize) -> Option<Trait> {
        if slot < 3 {
            Some(self.traits[slot])
        } else {
            self.extra_traits[slot - 3]
        }
    }
    pub fn assign_trait(&mut self, slot: usize, t: Trait) -> Result<(), &'static str> {
        if (0..5).any(|i| {
            i != slot
                && self
                    .trait_at(i)
                    .is_some_and(|other| t == other || t.conflicts(other))
        }) {
            return Err("Select the conflicting trait to replace it first");
        }
        if slot < 3 {
            self.traits[slot] = t;
        } else {
            self.extra_traits[slot - 3] = Some(t);
        }
        Ok(())
    }
    pub fn enjoys(&self, act: Act) -> bool {
        self.personality().any(|t| t.interests().contains(&act))
    }
}
