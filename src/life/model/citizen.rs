//! The portrait, wardrobe and the moving character in the room all use
//! this skeleton. The origin is between the feet when standing, the seat
//! when sitting, and the centre of the mattress when lying down.
use super::*;
use crate::life::{action::Act, people::*};
mod face;
mod motion;
mod style;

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
    pub beat: f32,
    pub energy: f32,
    pub walk: f32,
    pub blink: bool,
    pub detail: bool,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            act: None,
            item: None,
            support: Support::Feet,
            beat: 0.,
            energy: 0.872,
            walk: 0.,
            blink: false,
            detail: true,
        }
    }
}
impl Pose {
    fn smiles(self) -> f32 {
        match self.act {
            Some(
                Act::Joke
                | Act::Hug
                | Act::Propose
                | Act::Marry
                | Act::Flirt
                | Act::Gift
                | Act::Birthday,
            ) => 1.,
            Some(Act::Argue | Act::Split) => -1.,
            _ => (self.energy * 2.49 - 1.1).clamp(-1., 1.),
        }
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

#[derive(Clone, Copy)]
struct Build {
    pose: Pose,
    look: Outfit,
    skin: Paint,
    top: Paint,
    trim: Paint,
    bottom: Paint,
    shoes: Paint,
    breadth: f32,
    hips: f32,
    weight: f32,
    hip: Vec3,
    shoulder: Vec3,
    head: Vec3,
}
impl Build {
    fn new(bio: &Profile, attire: Attire, pose: Pose) -> Self {
        let a = &bio.look;
        let look = a.closet[attire as usize];
        let shell = matches!(
            look.top,
            Shirt::Blazer | Shirt::Coat | Shirt::Knit | Shirt::Hoodie
        );
        let weight = 1. + offset(a.build) * 0.279 + if shell { 0.061 } else { 0. };
        let hips = 0.32 * (1. + offset(a.hips) * 0.213 + offset(a.build) * 0.138);
        let breadth = 0.389 * (1. + offset(a.breadth) * 0.164 + offset(a.build) * 0.158)
            + if shell { 0.022 } else { 0. };
        let t = pose.beat;
        let dy = match pose.support {
            Support::Feet => 0.915 + pose.walk * (0.018 * t.sin().abs() - 0.011),
            Support::Chair => 0.093,
            Support::Bed => 0.911,
        };
        let flex = match pose.act {
            Some(
                Act::Harvest
                | Act::Tend
                | Act::Clean
                | Act::Fix
                | Act::Plant
                | Act::Toy
                | Act::Upgrade,
            ) => 0.267 + 0.028 * t.sin(),
            Some(Act::Paint | Act::Meal | Act::Learn | Act::Observe | Act::Code | Act::Craft) => {
                0.069
            }
            Some(Act::Workout | Act::Stretch) if pose.item == Some(Form::Yoga) => {
                0.146 + 0.135 * (t * 0.42).sin()
            }
            Some(Act::Dance) => 0.097 * t.cos(),
            _ if matches!(pose.support, Support::Bed) => 0.,
            _ if bio.stage() == Stage::Elder => 0.068,
            _ if matches!(pose.support, Support::Chair) => -0.06,
            _ => 0.011 + pose.walk * 0.022,
        };
        let hip = vec3(0., dy, 0.);
        let vertical = 0.508 - f32::powi(flex, 2) * 0.88 + 0.006 * (t * 0.61).sin();
        let shoulder = hip
            + vec3(
                if pose.act == Some(Act::Dance) {
                    0.111 * t.sin()
                } else {
                    0.013 * pose.walk * t.cos()
                },
                vertical,
                flex,
            );
        let head = shoulder
            + vec3(
                0.,
                0.207,
                if pose.sleeping() {
                    0.026
                } else {
                    0.019 + flex * 0.18
                },
            );
        Self {
            pose,
            look,
            skin: Paint::from_rgb(a.skin, 8),
            top: Paint::from_rgb(look.main, SHIRT),
            trim: Paint::from_rgb(look.accent, 2),
            bottom: Paint::from_rgb(look.fabric, TROUSER),
            shoes: Paint::from_rgb(look.footwear, 6),
            breadth,
            hips,
            weight,
            hip,
            shoulder,
            head,
        }
    }
}

pub fn body(bio: &Profile, attire: Attire, pose: Pose) -> Model {
    let b = Build::new(bio, attire, pose);
    let mut m = Model::default();
    m.torso(b);
    m.arms(b);
    m.human_legs(b);
    let from = m.parts.len();
    m.face(bio, b);
    let bob = if pose.talking() {
        (pose.beat * 2.1).sin() * 0.081
    } else {
        0.018 * pose.beat.sin()
    };
    let pitch = if matches!(
        pose.act,
        Some(Act::Read | Act::Learn | Act::Meal | Act::Toy | Act::Write | Act::Homework)
    ) {
        0.274
    } else {
        0.012 - bob
    };
    let turn = if pose.sleeping() {
        0.541
    } else {
        0.123 * (pose.beat * 0.327).sin()
    };
    let head_scale = match bio.stage() {
        Stage::Toddler => 1.33,
        Stage::Child => 1.09,
        Stage::Teen => 0.955,
        _ => 0.9,
    };
    let rotation = Quat::from_rotation_y(turn) * Quat::from_rotation_x(pitch);
    for p in &mut m.parts[from..] {
        p.at = b.head + rotation * (p.at * head_scale);
        p.size *= head_scale;
        p.rot = rotation * p.rot;
    }
    if matches!(pose.support, Support::Bed) {
        m.transform(
            0,
            vec3(0., 0.918, 0.),
            Quat::from_rotation_x(-QUARTER),
            vec3(0., -0.784, 0.),
        );
    }
    let k = stature(bio);
    let thickness = (0.21 + k * 0.79) / k;
    let v = if matches!(pose.support, Support::Bed) {
        vec3(k * thickness, k * thickness, k)
    } else {
        vec3(k * thickness, k, k * thickness)
    };
    for p in &mut m.parts {
        p.at *= v;
        p.size *= v;
    }
    m
}
