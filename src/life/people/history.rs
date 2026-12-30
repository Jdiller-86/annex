//! Keep context for conversations and decisions even after short-term mood
//! modifiers have passed. Daily repetitions cannot evict family milestones.
use super::*;
use crate::life::{Address, action::Act, neighborhood::Place};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    #[default]
    Daily,
    Moment(Act),
    Promotion,
    Dream,
    Wish,
    Talk(crate::life::family::Topic),
    NewHome,
    Grow,
    Welcome,
    Loss,
    Attended,
    Absent,
    Covered,
    Lent,
    Repaid,
    Helped,
    Declined,
    Celebration,
    Mastery(Talent),
    Badge(Talent),
    Career,
    Colleague,
    Community,
    Mended,
    Dispute,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Venue {
    #[default]
    Home,
    Address(Address),
    Town(Place),
}
impl Venue {
    pub fn label(self) -> String {
        match self {
            Self::Home => "Home".into(),
            Self::Address(a) => a.title(),
            Self::Town(p) => p.name().into(),
        }
    }
}

impl Cause {
    fn weight(self) -> u8 {
        match self {
            Self::Welcome
            | Self::Loss
            | Self::Moment(Act::Marry | Act::Split | Act::Join | Act::Propose) => 4,
            Self::Grow | Self::NewHome | Self::Attended | Self::Absent | Self::Mastery(_) => 3,
            Self::Community
            | Self::Badge(_)
            | Self::Promotion
            | Self::Career
            | Self::Celebration
            | Self::Dream => 2,
            Self::Moment(Act::Visit | Act::Share) => 1,
            Self::Daily | Self::Wish | Self::Talk(_) | Self::Moment(_) => 0,
            _ => 1,
        }
    }
    pub fn reminder(self) -> Option<&'static str> {
        Some(match self {
            Self::Attended => "showed up for the school concert",
            Self::Absent => "missed the school concert",
            Self::Covered => "called in a favour",
            Self::Lent => "helped out before payday",
            Self::Repaid => "kept a promise on payday",
            Self::Moment(Act::Marry) => "still remembers the wedding",
            Self::Moment(Act::Visit) => "remembers coming over for a visit",
            Self::Moment(Act::Share) => "remembers sharing a meal",
            Self::Colleague => "knows you from work or school",
            Self::Mended => "made peace after an argument",
            Self::Helped => "was there when it mattered",
            Self::Dispute => "still remembers the row",
            Self::Celebration => "remembers the last celebration",
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Memory {
    pub when: u64,
    pub text: String,
    pub feeling: i8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reaction: Option<Emotion>,
    #[serde(default)]
    pub who: Option<Id>,
    #[serde(default)]
    pub place: Venue,
    #[serde(default)]
    pub cause: Cause,
}

impl Memory {
    pub fn valid(&self, now: u64) -> bool {
        self.when <= now
            && self.text.len() <= 512
            && self.feeling.unsigned_abs() <= 100
            && !matches!(self.place,Venue::Address(a) if !a.at.is_finite())
    }
}

impl Person {
    pub fn remember(&mut self, now: u64, text: impl Into<String>, feeling: i8) {
        self.record(now, text, feeling, Cause::Daily, None, Venue::Home);
    }
    pub fn record(
        &mut self,
        now: u64,
        text: impl Into<String>,
        feeling: i8,
        cause: Cause,
        who: Option<Id>,
        place: Venue,
    ) {
        let m = Memory {
            when: now,
            text: text.into(),
            feeling,
            reaction: None,
            who,
            place,
            cause,
        };
        if cause.weight() > 0 {
            self.history.push_front(m.clone());
            // Reserve an album of 48. Retain variety in a long life. A
            // friend's first favour matters more than the fiftieth one.
            let limit = if cause.weight() == 1 {
                3
            } else if cause.weight() == 2 {
                6
            } else {
                48
            };
            if let Some((k, _)) = self
                .history
                .iter()
                .enumerate()
                .filter(|(_, entry)| entry.cause == cause && entry.who == who)
                .nth(limit)
            {
                self.history.remove(k);
            }
            if self.history.len() > 48 {
                let k = self
                    .history
                    .iter()
                    .enumerate()
                    .rev()
                    .min_by_key(|(_, m)| m.cause.weight())
                    .unwrap()
                    .0;
                self.history.remove(k);
            }
        }
        self.memories.push_front(m);
        self.memories.truncate(28);
    }
    pub fn shared(&self, other: Id) -> Option<&Memory> {
        self.history
            .iter()
            .find(|m| m.who == Some(other) && m.cause.reminder().is_some())
    }
    pub fn hurting(&self, now: u64) -> bool {
        self.history
            .iter()
            .take(6)
            .any(|m| m.cause == Cause::Loss && now.saturating_sub(m.when) < 3 * DAY)
    }
}
