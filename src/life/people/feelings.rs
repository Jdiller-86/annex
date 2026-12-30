//! Momentary expression, lasting feelings and overall morale are related,
//! but a person can still concentrate on a book after a bad morning.
//! All views use the same per-minute intensity and expiry.
use super::*;
use crate::life::action::Act;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Emotion {
    Neutral,
    Happy,
    Sad,
    Angry,
    Afraid,
    Embarrassed,
    Flirty,
    Focused,
    Bored,
    Tired,
    Disgusted,
    Surprised,
}
impl Emotion {
    pub fn name(self) -> &'static str {
        match self {
            Self::Neutral => "Calm",
            Self::Happy => "Happy",
            Self::Sad => "Sad",
            Self::Angry => "Angry",
            Self::Afraid => "Anxious",
            Self::Embarrassed => "Embarrassed",
            Self::Flirty => "Romantic",
            Self::Focused => "Focused",
            Self::Bored => "Bored",
            Self::Tired => "Tired",
            Self::Disgusted => "Disgusted",
            Self::Surprised => "Surprised",
        }
    }
}

pub struct Influence<'a> {
    pub memory: &'a Memory,
    pub points: i32,
    pub remaining: u64,
    pub expression: Emotion,
}
#[derive(Clone, Copy)]
pub struct Mood {
    pub physical: i32,
    pub memories: i32,
    pub unwell: i32,
    pub grief: i32,
}
impl Mood {
    pub fn total(self) -> i32 {
        (self.physical + self.memories - self.unwell - self.grief).clamp(0, 100)
    }
}

impl Memory {
    fn expression(&self) -> Emotion {
        use Act::*;
        use Cause::*;
        use Emotion::*;
        if let Some(e) = self.reaction {
            return e;
        }
        match self.cause {
            Dispute => Angry,
            Loss | Absent => Sad,
            Declined => Embarrassed,
            Welcome | Promotion | Mastery(_) | Dream => Surprised,
            Moment(Flirt | Date | Propose | Marry) => Flirty,
            Moment(Joke) if self.feeling < 0 => Embarrassed,
            Moment(Split) => Sad,
            Moment(Learn | Write | Read | Observe | Paint | Practice) => Focused,
            _ if self.feeling < 0 => Afraid,
            _ if self.feeling > 0 => Happy,
            _ => Neutral,
        }
    }
}
impl Person {
    pub fn influences(&self, now: u64) -> impl Iterator<Item = Influence<'_>> {
        let good = if self.has(Trait::Optimist) { 1080 } else { 720 };
        let bad = if self.has(Trait::Calm) {
            240
        } else if self.has(Trait::Sensitive) {
            1080
        } else {
            720
        };
        self.memories.iter().take(6).filter_map(move |memory| {
            let duration: u64 = if memory.feeling < 0 {
                bad
            } else if memory.who.is_some() && self.has(Trait::Sentimental) {
                1200
            } else {
                good
            };
            let remaining = duration.saturating_sub(now.saturating_sub(memory.when));
            let points = i32::from(memory.feeling) * remaining as i32 / duration as i32;
            (points != 0).then(|| Influence {
                memory,
                points,
                // Report the final minute that still contributes a whole point.
                remaining: remaining + 1
                    - duration.div_ceil(u64::from(memory.feeling.unsigned_abs())),
                expression: memory.expression(),
            })
        })
    }
    pub fn mood_parts(&self, now: u64) -> Mood {
        let avg = self.needs.iter().sum::<f32>() / self.needs.len() as f32;
        let worst = self.needs.iter().copied().fold(100., f32::min);
        let memories = self
            .influences(now)
            .map(|i| i.points)
            .sum::<i32>()
            .clamp(-26, 23);
        Mood {
            physical: (avg * 0.72 + worst * 0.28) as i32,
            memories,
            unwell: if self.sick { 14 } else { 0 },
            grief: if self.hurting(now) {
                if self.has(Trait::Calm) { 4 } else { 9 }
            } else {
                0
            },
        }
    }
    pub fn emotion(&self, now: u64) -> Emotion {
        use Act::*;
        use Emotion::*;
        if let Some(a) = self
            .task
            .as_ref()
            .filter(|t| t.started && !t.away())
            .map(|t| t.order.act)
        {
            match a {
                Sleep | Nap => return Tired,
                Flirt | Date | Propose | Marry => return Flirty,
                Argue => return Angry,
                Joke | Dance | Party | Birthday => return Happy,
                Sorry => return Embarrassed,
                Learn | Read | Write | Code | Craft | Homework | Teach | Practice | Paint
                | Meal | Serve | Fix | Upgrade | Contract => return Focused,
                _ => {}
            }
        }
        if self.need(Need::Bladder) < 10. {
            return Afraid;
        }
        if self.need(Need::Rest) < 20. {
            return Tired;
        }
        if self.need(Need::Clean) < 15. || self.sick {
            return Disgusted;
        }
        if let Some(i) = self
            .influences(now)
            .filter(|i| i.points.abs() >= 4)
            .max_by_key(|i| {
                (
                    i.points.abs()
                        + if now.saturating_sub(i.memory.when) < 25 {
                            9
                        } else {
                            0
                        },
                    i.memory.when,
                )
            })
        {
            if i.expression == Surprised && now.saturating_sub(i.memory.when) > 25 {
                return Happy;
            }
            return i.expression;
        }
        if self.hurting(now) || self.need(Need::Company) < 20. {
            return Sad;
        }
        if self.need(Need::Fun) < 32. {
            return Bored;
        }
        match self.mood(now) {
            0..=36 => Sad,
            37..=69 => Neutral,
            _ => Happy,
        }
    }
}
