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
mod props;
mod service;
pub use acting::Stance;

#[derive(Clone, Copy, Debug)]
pub enum Support {
    Feet,
    Chair,
    Bed,
}

#[derive(Clone, Copy)]
pub struct Pose {
    pub act: Option<Act>,
    pub item: Option<Form>,
    pub support: Support,
    /// Anchor of the plate or pot, in the person's local frame.
    pub service: Option<Vec3>,
    pub mattress: f32,
    pub beat: f32,
    pub energy: f32,
    pub walk: f32,
    /// How far a blink has closed the eyes.
    pub blink: f32,
    pub detail: bool,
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
            support: Support::Feet,
            service: None,
            mattress: 2.4,
            beat: 0.,
            energy: 0.872,
            walk: 0.,
            blink: 0.,
            detail: true,
            emotion: Emotion::Neutral,
            feeling: 1.,
            manner: 0,
        }
    }
}
impl Pose {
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

pub fn body(bio: &Profile, attire: Attire, pose: Pose) -> Model {
    let look = bio.look.closet[attire as usize];
    dressed(bio, &look, pose, figure::sculpture(bio, &look))
}
/// The same person around a sculpture which is already at hand.
pub fn dressed(bio: &Profile, look: &Outfit, pose: Pose, sculpture: Arc<Sculpture>) -> Model {
    let rest = figure::rest(bio);
    let stance = Stance::new(bio, &rest, pose);
    let mut m = Model::default();
    m.worn(bio, look, &rest, &stance, pose);
    m.held(look, &rest, &stance, pose);
    let mut joints = stance.joints;
    if matches!(pose.support, Support::Bed) {
        let turn = Quat::from_rotation_x(-QUARTER);
        let pivot = vec3(0., 0.918, 0.);
        let shift = pivot - turn * pivot - Vec3::Y * 0.784;
        for j in &mut joints {
            *j = j.then(turn, shift);
        }
        for p in &mut m.parts {
            p.at = turn * p.at + shift;
            p.rot = turn * p.rot;
        }
    }
    let k = stature(bio);
    let thick = 0.21 + k * 0.79;
    let scale = if matches!(pose.support, Support::Bed) {
        vec3(thick, thick, k.min(pose.mattress / 1.76))
    } else {
        vec3(thick, k, thick)
    };
    for p in &mut m.parts {
        p.at *= scale;
        p.size *= scale;
    }
    m.service(&rest, &stance, pose, scale);
    m.figure = Some(Figure {
        sculpture,
        joints,
        scale,
        tone: figure::tone(bio, look, &stance),
    });
    m
}
