//! The portrait, wardrobe and the moving character in the room all use
//! this skeleton. The origin is between the feet when standing, the seat
//! when sitting, and the centre of the mattress when lying down.
use super::{
    figure::{self, BONES, Figure, Joint, Sculpture, rig},
    *,
};
use crate::life::{action::Act, people::*};
use std::sync::Arc;
mod acting;
mod book;
pub(super) mod brush;
mod carry;
pub(super) mod pair;
mod props;
mod service;
mod work;
use work::Project;
pub(super) mod strings;
pub use acting::Stance;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Feet,
    Chair,
    Bed,
}

#[derive(Clone, Copy)]
pub struct Pose {
    pub act: Option<Act>,
    pub item: Option<Form>,
    /// The ID and construction of the actual instrument on the stand.
    pub(in crate::life) instrument: Option<Instrument>,
    pub support: Support,
    /// Anchor of the plate or pot, in the person's local frame.
    pub service: Option<Vec3>,
    pub(in crate::life) canvas: Option<Canvas>,
    /// Station and location of the drawn-out stool through the sitting transition.
    pub(in crate::life) sewing: Option<(u32, Vec3)>,
    pub mattress: f32,
    pub beat: f32,
    pub energy: f32,
    pub walk: f32,
    /// Sole placements relative to the root, in metres, from the actual route.
    pub soles: Option<[Vec3; 2]>,
    /// Shared phase of the speaker and listener, and the height of their gaze.
    pub exchange: Option<(f32, f32)>,
    pub(in crate::life) pair: Option<Pair>,
    /// How far a blink has closed the eyes.
    pub blink: f32,
    pub detail: bool,
    /// Suppress glances and gestures while someone is fitting clothes or editing a feature.
    pub fitting: bool,
    pub emotion: Emotion,
    /// How strongly it shows.
    pub feeling: f32,
    /// Everyone has their own way of standing around.
    pub manner: u32,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            act: None,
            item: None,
            instrument: None,
            support: Support::Feet,
            service: None,
            canvas: None,
            sewing: None,
            mattress: 2.4,
            beat: 0.,
            energy: 0.872,
            walk: 0.,
            soles: None,
            exchange: None,
            pair: None,
            blink: 0.,
            detail: true,
            fitting: false,
            emotion: Emotion::Neutral,
            feeling: 1.,
            manner: 0,
        }
    }
}
impl Pose {
    pub fn fitting() -> Self {
        Self {
            fitting: true,
            ..Self::default()
        }
    }
    fn bite(self) -> f32 {
        crate::land::smooth(-0.16, 0.82, (self.beat * 0.8).sin())
    }
    fn talking(self) -> bool {
        matches!(
            self.act,
            Some(
                Act::Chat
                    | Act::Joke
                    | Act::Argue
                    | Act::Teach
                    | Act::Marry
                    | Act::Call
                    | Act::Sorry
                    | Act::Flirt
                    | Act::Propose
                    | Act::Care
            )
        )
    }
    fn sleeping(self) -> bool {
        matches!(self.act, Some(Act::Sleep | Act::Nap))
    }
}
fn offset(t: u8) -> f32 {
    (t as f32 / 100. - 0.5) * 2.
}

pub fn stature(bio: &Profile) -> f32 {
    let scale = match bio.stage() {
        Stage::Toddler => 0.442 + 0.031 * bio.age as f32,
        Stage::Child => 0.603 + 0.033 * (bio.age - 5) as f32,
        Stage::Teen => 0.896 + 0.018 * (bio.age - 13) as f32,
        Stage::Adult => 1.,
        Stage::Elder => 0.966,
    };
    (1. + offset(bio.look.height) * 0.113) * scale
}

fn body_scale(bio: &Profile) -> Vec3 {
    let k = stature(bio);
    let thick = 0.21 + k * 0.79;
    vec3(thick, k, thick)
}

pub fn body(bio: &Profile, attire: Attire, pose: Pose) -> Model {
    let look = bio.look.closet[attire as usize];
    dressed(bio, &look, pose, figure::sculpture(bio, &look), None)
}
/// The same person around a sculpture which is already at hand.
pub fn dressed(
    bio: &Profile,
    look: &Outfit,
    pose: Pose,
    sculpture: Arc<Sculpture>,
    blend: Option<(Pose, f32)>,
) -> Model {
    let rest = sculpture.rest;
    let stance = match blend {
        Some((from, u)) => Stance::between(bio, &rest, from, pose, u),
        None => Stance::new(bio, &rest, pose),
    };
    let lying = |p: Pose| f32::from(p.support == Support::Bed);
    let weight = blend.map_or_else(
        || lying(pose),
        |(from, u)| lying(from) * (1. - u) + lying(pose) * u,
    );
    let (before, u) = blend.unwrap_or((pose, 1.));
    let properties = if u >= 0.68 {
        pose
    } else if u <= 0.32 {
        before
    } else {
        Pose::default()
    };
    let mut m = Model::default();
    m.worn(look, &rest, &stance, properties);
    m.held(look, &rest, &stance, properties);
    let mut joints = stance.joints;
    if weight > 0. {
        let turn = Quat::from_rotation_x(-QUARTER * weight);
        let pivot = vec3(0., 0.918, 0.);
        let shift = pivot - turn * pivot - Vec3::Y * (0.784 * weight);
        for j in &mut joints {
            *j = j.then(turn, shift);
        }
        for p in &mut m.parts {
            p.at = turn * p.at + shift;
            p.rot = turn * p.rot;
        }
    }
    let standing = body_scale(bio);
    let thick = standing.x;
    let k = standing.y;
    let length = if pose.support == Support::Bed {
        pose.mattress
    } else {
        before.mattress
    };
    let scale = standing.lerp(vec3(thick, thick, k.min(length / 1.76)), weight);
    for p in &mut m.parts {
        p.at *= scale;
        p.size *= scale;
    }
    m.service(&rest, &stance, properties, scale);
    m.painting(&rest, &stance, properties, scale);
    m.workshop(&rest, &stance, properties, scale);
    if let Some(pair) = properties.pair {
        m.offer(pair);
    }
    m.figure = Some(Figure {
        sculpture,
        joints,
        scale,
        tone: figure::tone(bio, look, &stance),
    });
    m
}
