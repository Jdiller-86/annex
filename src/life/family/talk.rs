//! Conversations have two points of view. The listener's temperament,
//! interests, recent experiences and the relationship shape their answer.
//! Suggestions and outcomes use the same rules. A conversation can go
//! differently if someone gets sick or upset before the pair sit down.
use super::*;

options!(Topic{
    Day=>"Ask about their day", Hobbies=>"Find common ground", Story=>"Tell a funny story",
    Ambition=>"Ask about a dream", Praise=>"Pay a compliment", Remember=>"Reminisce together",
    Thank=>"Say thank you", Secret=>"Share a secret", History=>"Talk about family",
    Debate=>"Debate an idea", Plans=>"Discuss the future", Banter=>"Tease gently",
    Listen=>"Listen to worries", Console=>"Offer comfort", Vent=>"Let off steam",
    Tip=>"Share a tip", Motivate=>"Give a pep talk", Peace=>"Clear the air"
});
impl Topic {
    pub fn minutes(self) -> u16 {
        use Topic::*;
        match self {
            Thank | Praise | Banter => 8,
            Story | Day | Motivate | Vent => 14,
            Hobbies | Ambition | Listen | Console | Secret => 24,
            History | Tip | Peace | Plans | Remember | Debate => 32,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Response {
    Close,
    Enjoy,
    Listen,
    Awkward,
    Offend,
    Repeat,
}
impl Response {
    fn effects(self) -> (i16, i16, i8, Emotion, Emotion) {
        use Emotion::*;
        match self {
            Self::Close => (13, 10, 12, Happy, Happy),
            Self::Enjoy => (10, 5, 8, Happy, Happy),
            Self::Listen => (4, 5, 4, Focused, Neutral),
            Self::Awkward => (-3, -2, -4, Embarrassed, Embarrassed),
            Self::Offend => (-10, -8, -9, Embarrassed, Angry),
            Self::Repeat => (0, 0, -2, Neutral, Bored),
        }
    }
    fn good(self) -> bool {
        matches!(self, Self::Close | Self::Enjoy | Self::Listen)
    }
}
pub struct Answer {
    pub result: Response,
    pub clue: &'static str,
    detail: String,
    skill: Option<Talent>,
}
impl Person {
    fn talent_to_share(&self, other: &Person) -> Option<Talent> {
        Talent::ALL
            .iter()
            .copied()
            .filter(|&t| self.level(t) > other.level(t))
            .max_by_key(|&t| self.level(t) - other.level(t))
    }
    fn shared_interest(&self, other: &Person) -> Option<Talent> {
        self.bio
            .personality()
            .map(|t| t.talent())
            .find(|&skill| other.bio.personality().any(|t| t.talent() == skill))
    }
    fn say(
        &mut self,
        who: Id,
        now: u64,
        text: String,
        topic: Topic,
        outcome: (i8, Emotion),
        place: Venue,
    ) {
        self.record(now, text, outcome.0, Cause::Talk(topic), Some(who), place);
        for current in [self.memories.front_mut(), self.history.front_mut()]
            .into_iter()
            .flatten()
        {
            if current.when == now && current.cause == Cause::Talk(topic) {
                current.reaction = Some(outcome.1);
            }
        }
    }
}

impl Topic {
    pub fn answer(self, a: &Person, b: &Person, now: u64) -> Answer {
        use Response::{Awkward, Close, Enjoy, Offend, Repeat};
        use Topic::*;
        let prior = b.bond(a.id);
        let trust = prior.map_or(0, |t| t.trust);
        let warmth = prior.map_or(0, |t| t.warmth);
        let close = trust >= 33;
        let knows = trust >= 17;
        let private = b.has(Trait::Private) || b.has(Trait::Shy);
        let stressed = b.mood(now) < 47 || b.sick || b.hurting(now);
        let tact = a.has(Trait::Listener) || a.has(Trait::Caring) || a.level(Talent::Social) >= 4;
        let conflict = b.shared(a.id).is_some_and(|m| m.cause == Cause::Dispute);
        let x = &a.bio.first;
        let y = &b.bio.first;
        let mut skill = None;
        let repeated = b.memories.iter().take(14).any(|m| {
            m.cause == Cause::Talk(self) && m.who == Some(a.id) && now.saturating_sub(m.when) < 240
        });
        let (result, clue, detail) = if repeated {
            (
                Repeat,
                "Try a new subject for a while",
                format!("{y} has heard this one already"),
            )
        } else {
            match self {
                Day if stressed => (
                    Close,
                    "They have had a difficult day",
                    format!("{y} opened up about a difficult day. {x} listened."),
                ),
                Day if b.work.trade == Trade::Student => (
                    Enjoy,
                    "Ask how school is going",
                    format!("{y} told {x} about the latest class project"),
                ),
                Day if b.work.days > 0 && b.work.day.delta > 0 => (
                    Enjoy,
                    "Work has been going well",
                    format!(
                        "{y} had a good day in {} and wanted to tell {x}",
                        b.work.trade.name().to_lowercase()
                    ),
                ),
                Day => (
                    Response::Listen,
                    "A gentle way to start",
                    format!("{x} and {y} caught up on the day"),
                ),
                Hobbies => {
                    if let Some(t) = a.shared_interest(b) {
                        skill = Some(t);
                        (
                            Close,
                            "You share an interest",
                            format!(
                                "{x} and {y} lost track of time talking about {}",
                                t.name().to_lowercase()
                            ),
                        )
                    } else {
                        (
                            Response::Listen,
                            "Find out what interests them",
                            format!(
                                "{y} would love to spend more time on {}",
                                b.bio.traits[0].talent().name().to_lowercase()
                            ),
                        )
                    }
                }
                Story if stressed && !tact => (
                    Awkward,
                    "They may need someone to listen",
                    format!("{y} didn't feel like laughing. {x} changed the subject."),
                ),
                Story if a.has(Trait::Witty) || b.has(Trait::Playful) => (
                    Close,
                    "A good audience for a joke",
                    format!("{y} made {x} tell the story all over again"),
                ),
                Story => (
                    Enjoy,
                    "Lighten the mood",
                    format!("{x} had {y} laughing by the end of the story"),
                ),
                Ambition if private && !knows => (
                    Awkward,
                    "Earn their trust first",
                    format!("{y} kept a personal goal to themselves"),
                ),
                Ambition => {
                    let dream = b.bio.dream;
                    let strength = if a.bio.dream == dream { Close } else { Enjoy };
                    (
                        strength,
                        "Learn what matters to them",
                        format!("“{}” is what {y} wants most", dream.name()),
                    )
                }
                Praise if warmth < 0 => (
                    Awkward,
                    "It may sound insincere",
                    format!("{y} wondered if {x} really meant it"),
                ),
                Praise => (
                    Enjoy,
                    "A little encouragement",
                    format!("{y} was glad {x} noticed the effort"),
                ),
                Remember => {
                    if let Some(event) = a.shared(b.id).and_then(|m| m.cause.reminder()) {
                        if conflict {
                            (
                                Offend,
                                "An argument is still fresh",
                                format!("{y} didn't want to relive that argument"),
                            )
                        } else {
                            (
                                Close,
                                "Bring up a shared memory",
                                format!("{y} {event}. It still means a lot to {x}."),
                            )
                        }
                    } else {
                        (
                            Response::Listen,
                            "Get to know each other better",
                            format!("{x} and {y} traded stories from growing up"),
                        )
                    }
                }
                Thank if prior.is_some_and(|v| v.favors != 0) || b.has(Trait::Generous) => (
                    Close,
                    "A chance to acknowledge a favour",
                    format!("{y} appreciated a heartfelt thank-you from {x}"),
                ),
                Thank => (
                    Enjoy,
                    "Show appreciation",
                    format!("{x} thanked {y} for making time"),
                ),
                Secret if !close => (
                    Awkward,
                    "Best saved for a close friend",
                    format!("{y} changed the subject. It was a little too personal."),
                ),
                Secret => (
                    Close,
                    "Confide in a trusted friend",
                    format!("{y} promised to keep {x}'s secret"),
                ),
                History if private && !close => (
                    Offend,
                    "They value their privacy",
                    format!("{y} asked {x} to leave family matters alone"),
                ),
                History if prior.is_some_and(|v| v.relation.family()) || b.has(Trait::Family) => (
                    Close,
                    "Share a family story",
                    format!("{x} and {y} shared some favourite family stories"),
                ),
                History => (
                    Response::Listen,
                    "Talk about growing up",
                    format!("{y} asked what home was like for {x}"),
                ),
                Debate if conflict || stressed || b.has(Trait::Sensitive) => (
                    Offend,
                    "This might turn into an argument",
                    format!("A debate between {x} and {y} grew heated"),
                ),
                Debate
                    if b.has(Trait::Outspoken)
                        || b.has(Trait::Scholar)
                        || b.has(Trait::Competitive) =>
                {
                    skill = Some(Talent::Logic);
                    (
                        Close,
                        "They enjoy a challenge",
                        format!("{x} and {y} each found a flaw in the other's argument"),
                    )
                }
                Debate => (
                    Response::Listen,
                    "Hear another point of view",
                    format!("{x} and {y} agreed to disagree"),
                ),
                Plans if !close && b.has(Trait::Anxious) => (
                    Awkward,
                    "A sensitive question for them",
                    format!("The future made {y} nervous"),
                ),
                Plans if prior.is_some_and(|b| b.relation.couple()) => (
                    Close,
                    "Discuss a shared future",
                    format!("{x} and {y} talked about the home they want to share"),
                ),
                Plans => (
                    Response::Listen,
                    "Compare hopes for the future",
                    format!("{y} and {x} made plans for the coming year"),
                ),
                Banter if !knows || stressed || b.has(Trait::Sensitive) => (
                    Offend,
                    "The joke might hurt",
                    format!("{y} felt picked on by {x}"),
                ),
                Banter => (
                    Enjoy,
                    "Trade jokes with someone you know",
                    format!("{y} gave as good as they got. Both laughed."),
                ),
                Listen if stressed || b.has(Trait::Anxious) => (
                    Close,
                    "There is a lot on their mind",
                    format!("Talking to {x} made {y}'s problems feel manageable"),
                ),
                Listen => (
                    Response::Listen,
                    "Give them time to talk",
                    format!("{y} felt heard by {x}"),
                ),
                Console if stressed && (!private || knows) => (
                    Close,
                    "They could use some support",
                    format!("{x} stayed with {y} until the worst of it passed"),
                ),
                Console if private && !knows => (
                    Awkward,
                    "Ask about their day first",
                    format!("{y} needed a little space"),
                ),
                Console => (
                    Response::Listen,
                    "Let them know you are there",
                    format!("{x} offered to help whenever {y} needs it"),
                ),
                Vent if !close && !b.has(Trait::Listener) => (
                    Awkward,
                    "They may feel overwhelmed",
                    format!("{y} got tired of hearing {x} complain"),
                ),
                Vent => (
                    Enjoy,
                    "Talk it through with a friend",
                    format!("{x} felt better after talking it out with {y}"),
                ),
                Tip => {
                    if let Some(t) = a.talent_to_share(b) {
                        skill = Some(t);
                        (
                            Close,
                            "Teach something you know well",
                            format!("{x} showed {y} a shortcut in {}", t.name().to_lowercase()),
                        )
                    } else {
                        (
                            Response::Listen,
                            "Trade ideas about learning",
                            format!("{x} and {y} compared study notes"),
                        )
                    }
                }
                Motivate if b.has(Trait::Independent) && !close => (
                    Awkward,
                    "They prefer doing things on their own",
                    format!("{y} would rather figure this out alone"),
                ),
                Motivate => (
                    Enjoy,
                    "Help with a work or school goal",
                    format!("{x} helped {y} set a goal for the next shift"),
                ),
                Peace if conflict && (knows || tact || a.has(Trait::Peacemaker)) => (
                    Close,
                    "A chance to repair trust",
                    format!("{x} and {y} finally understood what went wrong"),
                ),
                Peace if conflict => (
                    Awkward,
                    "A sincere apology might help",
                    format!("{y} was still too upset with {x}"),
                ),
                Peace => (
                    Response::Listen,
                    "Check in on the relationship",
                    format!("{x} made sure things were all right with {y}"),
                ),
            }
        };
        Answer {
            result,
            clue,
            detail,
            skill,
        }
    }
}

impl Household {
    pub(super) fn talk(&mut self, i: usize, id: Id, topic: Topic, now: u64) -> bool {
        let a = &self.members[i];
        let Some(b) = self.person(id) else {
            return false;
        };
        let actor = a.id;
        let answer = topic.answer(a, b, now);
        let common = answer.result;
        let good = common.good();
        let (mut warm, mut trust, feeling, me, them) = common.effects();
        let supports = matches!(topic, Topic::Listen | Topic::Console);
        let skill = a.level(Talent::Social) as i16;
        if good {
            warm += skill / 3 + i16::from(a.perk(Perk::Charm)) * 2;
            trust += i16::from(a.distinction(Talent::Social)) * 2;
            if supports && a.has(Trait::Listener) {
                trust += 4;
            }
        }
        let dispute = a.shared(id).is_some_and(|m| m.cause == Cause::Dispute);
        let mentor = a.has(Trait::Mentor);
        let text = answer.detail;
        let place = Venue::Address(self.address);
        let reply = if topic == Topic::Peace && dispute && good {
            Some(Cause::Mended)
        } else if common == Response::Offend {
            Some(Cause::Dispute)
        } else {
            None
        };
        let p = &mut self.members[i];
        p.bond_mut(id).adjust(warm, trust, 0, now);
        p.satisfy(Need::Company, if good { 24. } else { -4. });
        if let Some(t) = answer.skill {
            p.learn(t, 18, now);
        }
        if supports && good {
            p.learn(Talent::Care, 27, now);
        }
        if matches!(topic, Topic::Vent | Topic::Story | Topic::Hobbies) && good {
            p.satisfy(Need::Fun, 15.);
        }
        if let Some(cause) = reply {
            p.record(now, text.clone(), 0, cause, Some(id), place);
        }
        p.say(id, now, text.clone(), topic, (feeling, me), place);
        let q = self.person_mut(id).unwrap();
        q.bond_mut(actor).adjust(warm, trust, 0, now);
        q.satisfy(Need::Company, if good { 27. } else { -6. });
        if matches!(topic, Topic::Story | Topic::Hobbies | Topic::Banter) && good {
            q.satisfy(Need::Fun, 16.);
        }
        if let Some(t) = answer.skill {
            q.learn(
                t,
                if topic == Topic::Tip {
                    if mentor { 72 } else { 46 }
                } else {
                    22
                },
                now,
            );
        }
        if topic == Topic::Motivate && good && q.work.trade.shift().is_some() {
            q.work.score = (q.work.score + 4).min(100);
        }
        if let Some(cause) = reply {
            q.record(now, text.clone(), 0, cause, Some(actor), place);
        }
        let lift = if supports && good {
            q.satisfy(Need::Fun, 9.);
            3
        } else {
            0
        };
        q.say(
            actor,
            now,
            text.clone(),
            topic,
            (feeling + lift, them),
            place,
        );
        self.note(now, text);
        good
    }

    pub(super) fn conversation(&self, i: usize, id: Id, now: u64) -> Option<Topic> {
        let p = &self.members[i];
        let q = self.person(id)?;
        if p.bio.age < 6 || q.bio.age < 6 {
            return None;
        }
        let seed = hash(now as u32 ^ p.id as u32 ^ id as u32);
        let mut choices = [
            Topic::Day,
            Topic::Hobbies,
            Topic::Plans,
            Topic::Praise,
            Topic::Story,
            Topic::Ambition,
        ];
        choices.rotate_left(seed as usize % 6);
        if q.hurting(now) || q.sick || q.mood(now) < 40 {
            choices[0] = Topic::Listen;
        } else if p.has(Trait::Mentor) && p.talent_to_share(q).is_some() {
            choices[0] = Topic::Tip;
        } else if p.has(Trait::Loyal) && p.shared(q.id).is_some() {
            choices[0] = Topic::Remember;
        } else if p.has(Trait::Outspoken) && q.has(Trait::Competitive) {
            choices[0] = Topic::Debate;
        } else if seed % 5 < 2 {
            return None;
        }
        choices
            .into_iter()
            .find(|&v| v.answer(p, q, now).result.good())
    }
}
