//! Street planting is part of a rebuilt address. Reuse the layout of the
//! garden and the positions of its paved areas, bays, porches and trees.
//! A narrow pavement can take the edge of the canopy, never the roots.
mod frontage;
pub(crate) mod verge;

use super::*;
use glam::{Vec2, vec2};

/// A stretch of street shares its shop line. Only a deep, low frontage
/// can take a drive-in court. On shorter plots the entrance stays on
/// the street and the spare depth goes to a service lane behind the shop.
#[derive(Clone, Copy)]
pub(super) struct Approach {
    pub depth: f32,
    pub parking: bool,
}

impl Approach {
    pub fn new(lot: &Lot, p: Plan) -> Self {
        let street = lot.parcel.street();
        let yard = lot.parcel.size.y - p.depth;
        let variation = random(lot.seed ^ 4);
        let avenue = lot.parcel.pos.distance(lot.parcel.front) - lot.parcel.size.y * 0.5 > 9.5;
        let block_line = 4.05 + 0.87 * random(street ^ 71) + 0.54 * f32::from(avenue);
        let setback = block_line + 0.52 * (variation - 0.5);
        let high = lot.stage == 3;
        if lot.zone == Zone::Housing {
            let depth = if high {
                (setback + 0.75 * variation).max(3.2)
            } else {
                (yard * (0.37 + variation * 0.39)).max(3.)
            }
            .min(yard - 1.2);
            return Self {
                depth,
                parking: !high && depth > 6.57,
            };
        }
        let deep = !high
            && p.floors <= 5
            && yard >= 12.5
            && (random(street ^ 0xcb4) < if avenue { 0.46 } else { 0.23 }
                || random(lot.seed ^ 0xf91) < 0.12);
        let depth = if deep {
            (yard - 1.25 - variation).max(11.2)
        } else {
            setback.min(yard - 1.2)
        };
        Self {
            depth,
            parking: deep,
        }
    }
}

fn tree(piece: &Piece) -> bool {
    matches!(piece.shape, Shape::Crown | Shape::Pine)
}

fn centre(parcel: Parcel, part: &Piece) -> Vec2 {
    let [x, _, z, _] = part.data.origin;
    parcel.local(vec2(x, z))
}

/// Radius at branch height. Keep a clear trunk site for new plantings and
/// respect the original raised planters when sizing a tree already there.
fn room(kit: &Kit<'_>, first: usize, at: Vec2, existing: Option<usize>) -> f32 {
    let half = kit.parcel.size * 0.5;
    let mut radius = (half.x - at.x.abs())
        .min(half.y - at.y)
        .min(half.y + at.y + 1.14)
        - 0.12;
    for (id, p) in kit.parts.iter().enumerate().skip(first) {
        if Some(id) == existing {
            continue;
        }
        let [w, h, _, m] = p.data.scale;
        let bottom = p.data.origin[1] - kit.elevation;
        if matches!(p.mount, Mount::Paint | Mount::Plot)
            || (h == PAD_DEPTH && bottom < -1.)
            || m == SOD
            || m == LAWN
            || bottom > 13.
        {
            continue;
        }
        if tree(p) {
            radius = radius.min(centre(kit.parcel, p).distance(at) - w * 0.5 - 0.16);
            continue;
        }
        let top = bottom + h;
        if existing.is_some() && top < 2. {
            continue;
        }
        let (lo, hi) = rooftops::footprint(kit.parcel, p);
        // A path can pass under overhanging branches. Keep the crown
        // off the door itself when viewed straight along the approach.
        if p.shape == Shape::Shell && (at.y < lo.y || at.y > hi.y) {
            let rear = at.y > hi.y;
            let doorway = (lo.x + hi.x) * 0.5 + plans::entrance_x(p, rear);
            let margin = if rear { 0.86 } else { 0.64 };
            radius = radius.min((at.x - doorway).abs() - margin);
        }
        let gap = at.distance(at.clamp(lo, hi));
        if existing.is_none() && bottom < 2. && gap < 0.74 {
            return 0.;
        }
        if top >= 2. {
            radius = radius.min(gap - 0.23);
        }
    }
    radius.max(0.)
}

fn grow(piece: &mut Piece, diameter: f32, height: f32) {
    let [width, h, _, _] = piece.data.scale;
    // An oak in a tight court grows a little more upright than a lawn tree.
    let breadth = (height * width / h).min(diameter);
    piece.data.scale[0] = width.max(breadth);
    piece.data.scale[2] = piece.data.scale[0];
    piece.data.scale[1] = h.max(height.min(breadth * 2.18));
}

pub fn plant(land: &Land, lot: &Lot, parts: &mut Vec<Piece>, first: usize, style: Style) {
    if !matches!(lot.zone, Zone::Housing | Zone::Commerce | Zone::Office)
        || lot.age < lot.build_steps()
    {
        return;
    }
    let mut kit = Kit::new(land, lot.parcel, lot.seed, parts, style.infill(lot.seed));
    let detached = lot.zone == Zone::Housing && lot.stage == 1;
    if !detached {
        kit.entrance(lot, first);
    }
    let line = lot.parcel.street() ^ land.seed;
    let leafy = crate::land::noise(lot.parcel.front / 173., land.seed ^ 0x6b48);
    let mature = 8.45 + 3.86 * leafy + 2.2 * random(line ^ 0x948);
    // Existing front and rear gardens get first use of the available light.
    // A tree up on a terrace stays at the scale of its container.
    for i in first..kit.parts.len() {
        let p = &kit.parts[i];
        if !tree(p) || (p.data.origin[1] - kit.elevation).abs() > 0.6 {
            continue;
        }
        let at = centre(kit.parcel, p);
        let diameter = 2. * room(&kit, first, at, Some(i));
        let h = mature * (0.83 + kit.r(0x4985 + (i - first) as u32) * 0.39);
        grow(&mut kit.parts[i], diameter, h);
    }
    // Each address on a shared frontage can have a different garden.
    let density = 0.57
        + 0.38 * leafy
        + 0.18 * f32::from(kit.family == Family::Garden)
        + 0.17 * f32::from(detached);
    for home in lot.homes() {
        let seed = home.seed ^ 0x850f;
        let e = home.parcel.size * 0.5;
        let x = kit.parcel.local(home.parcel.pos).x;
        let dir = if random(seed ^ 21) < 0.5 { 1. } else { -1. };
        if detached && random(seed ^ 27) < 0.32 + 0.54 * leafy {
            // Look for a shade tree beside the patio, away from sheds,
            // garages and the neighbouring lot. Leave small plots alone.
            for side in [dir, -dir] {
                let at = vec2(x + side * (e.x - 3.68), e.y - 3.78);
                let diameter = 2. * room(&kit, first, at, None);
                if diameter >= 4.5 {
                    kit.tree(at.x, at.y, 4.8, seed ^ 0x1234);
                    grow(
                        kit.parts.last_mut().unwrap(),
                        diameter,
                        (mature * 1.24).min(12.7),
                    );
                    break;
                }
            }
        }
        if random(seed) > density {
            continue;
        }
        let paired = home.parcel.pos.distance(home.parcel.front) - e.y > 9.
            || (e.x > 10.5 && random(line ^ 23) < 0.75);
        for (i, side) in [dir, -dir].into_iter().enumerate() {
            let at = vec2(
                x + side * (e.x - 2.55 - random(seed ^ 85) * 0.72),
                -e.y + 1.43 + random(seed ^ 78) * 0.69,
            );
            let diameter = 2. * room(&kit, first, at, None);
            if diameter < 3.3 {
                continue;
            }
            if !detached {
                // A small planting well cut into the paved forecourt.
                kit.block(
                    vec3(at.x, 0., at.y),
                    vec3(1.32, 0.14, 1.32),
                    color(0x494630),
                    HEDGE,
                    STREET,
                );
            }
            // Most of a street shares a species, with younger infill trees.
            let species = if random(seed ^ 29) < 0.75 {
                line
            } else {
                seed ^ i as u32
            };
            kit.tree(at.x, at.y, 3.9, kit.seed ^ species);
            let height = mature * (0.88 + 0.26 * random(seed ^ 0x159));
            grow(kit.parts.last_mut().unwrap(), diameter, height);
            if !paired {
                break;
            }
        }
    }
}
