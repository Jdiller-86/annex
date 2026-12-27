//! Short sloping road sections live with their fitted meshes, so the
//! normal chunk rebuild also handles construction, demolition and undo.
#[cfg(test)]
mod tests;

use super::EYE_HEIGHT;
use crate::{
    land::{COUNT, chunk_index, smooth},
    mesh::Instance,
    road::interchange::lift,
    scene::Chunk,
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2};
use serde::{Deserialize, Serialize};

pub(crate) struct Deck {
    center: Vec2,
    axis: Vec2,
    half: Vec2,
    top: f32,
    grade: f32,
    opening: Option<Vec3>,
}

impl Deck {
    pub(crate) fn new(surface: Instance, axis: Vec2, opening: Option<Vec3>) -> Self {
        let [x, base, z, _] = surface.origin;
        let [length, height, width, _] = surface.scale;
        Self {
            center: vec2(x, z),
            axis,
            half: vec2(length, width) * 0.5,
            top: base + height,
            grade: surface.color[3],
            opening,
        }
    }
}

// Ease in outside the shoulder, with full clearance by the time any of
// the near plane can overlap the deck. The largest road section is 19x26 m.
const BLEND: f32 = 8.;
const HALF_DIAGONAL: f32 = 17.;
// The fittings below the slab reach down 1.76 m. The outer sections
// beyond the last beam rest on retaining walls (see Scene::flyover).
const GIRDER: f32 = 1.8;
const WALL: f32 = 96.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Level {
    Upper,
    Lower,
}

#[derive(Clone, Copy)]
struct Track {
    crossing: Vec2,
    eye: Vec2,
    inferred: Level,
}

/// Keep the chosen level until the lens leaves the span. The previous
/// frame is never saved. Only an ambiguous choice needs to survive a cut.
#[derive(Clone, Copy)]
pub(crate) struct Contact {
    level: Level,
    track: Option<Track>,
}

impl Contact {
    pub(crate) fn restore(level: Level) -> Self {
        Self { level, track: None }
    }

    pub(crate) fn saved(self) -> Option<Level> {
        self.track
            .is_none_or(|t| t.inferred != self.level)
            .then_some(self.level)
    }

    fn enter(
        deck: &Deck,
        opening: Vec3,
        eye: Vec3,
        target: Vec3,
        radius: f32,
        previous: Option<Self>,
    ) -> Self {
        let crossing = opening.xz();
        let at = eye.xz();
        // On a cut or reload use the pivot and orbit radius, independent
        // of yaw. A pivot beside the highway or over the flat centre can
        // look through the opening. Leave a section before the solid wall.
        let pivot = target.xz() - crossing;
        let across = deck.axis.perp_dot(pivot).abs();
        let along = deck.axis.dot(pivot).abs();
        let orbit = at.distance(target.xz());
        let crosses =
            across > deck.half.y || (along < 16. && orbit < across + deck.half.y + radius + BLEND);
        let reach = along + orbit + radius;
        let low_end = opening.y - lift(0.) + lift(reach);
        let below =
            crosses && reach < WALL - 16. && eye.y + radius < (opening.y - GIRDER).min(low_end);
        let inferred = if below { Level::Lower } else { Level::Upper };
        let last = previous.filter(|c| {
            c.track.is_none_or(|t| {
                t.crossing == crossing && t.eye.distance_squared(at) < (2. * BLEND).powi(2)
            })
        });
        Self {
            level: last.map_or(inferred, |c| c.level),
            track: Some(Track {
                crossing,
                eye: at,
                inferred,
            }),
        }
    }
}

pub(super) fn clearance(
    chunks: &[Chunk],
    eye: Vec3,
    target: Vec3,
    radius: f32,
    floor: f32,
    previous: Option<Contact>,
) -> (f32, Option<Contact>) {
    let reach = HALF_DIAGONAL + radius + BLEND;
    let lo = chunk_index(eye.xz() - reach);
    let hi = chunk_index(eye.xz() + reach);
    let mut above = 0_f32;
    let mut below = 0_f32;
    let mut contact: Option<Contact> = None;
    for z in lo / COUNT..=hi / COUNT {
        for x in lo % COUNT..=hi % COUNT {
            for deck in &chunks[z * COUNT + x].decks {
                let delta = eye.xz() - deck.center;
                let local = vec2(delta.dot(deck.axis), deck.axis.perp_dot(delta));
                let gap = (local.abs() - deck.half).max(Vec2::ZERO);
                if gap.length_squared() >= (BLEND + radius).powi(2) {
                    continue;
                }
                let along = local.x.clamp(-deck.half.x, deck.half.x);
                let top = deck.top + along * deck.grade;
                let margin = radius * (1. + deck.grade.abs());
                let blend = smooth(BLEND, 0., gap.length() - radius);
                // Include the parapet in the clearance as the lens grows.
                let rise = top + EYE_HEIGHT.max(margin + 1.) - eye.y;
                above = above.max(rise * blend);
                if let Some(opening) = deck.opening {
                    let active = contact.get_or_insert_with(|| {
                        Contact::enter(deck, opening, eye, target, radius, previous)
                    });
                    // Duck under a descending beam without losing terrain
                    // clearance. Ease out again past the far shoulder.
                    let ceiling = top - GIRDER - margin;
                    below = below.min((ceiling - eye.y) * blend);
                    if (deck.center - opening.xz()).dot(deck.axis).abs() >= WALL
                        || floor > ceiling
                        || eye.y >= top + EYE_HEIGHT
                    {
                        active.level = Level::Upper;
                    }
                }
            }
        }
    }
    let offset = if contact.is_some_and(|c| c.level == Level::Lower) {
        below
    } else {
        above
    };
    (offset, contact)
}
