//! The public planting strip lies between the back of the sidewalk and
//! the first private garden. Roots stay within that strip. Shade reaches
//! over the walk, with headroom for passing traffic and pedestrians.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Clearance {
    pub at: Vec2,
    pub radius: f32,
}

/// Test a short run of alternative root positions together. Each box is
/// transformed just once for the whole run, including on rotated streets.
fn opening(
    lot: &Lot,
    level: f32,
    pieces: &[Piece],
    reserved: &[Clearance],
    centre: Vec2,
    span: f32,
    wanted: f32,
) -> Option<(Vec2, f32)> {
    let parcel = lot.parcel;
    let reach = (span * 0.5 - 2.4).clamp(0., 3.84);
    let mut options = [0., -0.50, 0.50, -1., 1.].map(|t| {
        let at = centre + Vec2::X * (t * reach);
        let radius = (span * 0.5 - (t * reach).abs() - 0.14).min(wanted);
        (at, radius)
    });
    let middle = parcel.locate(centre);
    for item in reserved {
        if item.at.distance_squared(middle) > (reach + wanted + item.radius).powi(2) {
            continue;
        }
        let pos = parcel.local(item.at);
        for (at, room) in &mut options {
            *room = room.min(at.distance(pos) - item.radius);
        }
    }
    for part in pieces {
        if matches!(part.mount, Mount::Plot | Mount::Paint) {
            continue;
        }
        let [w, h, d, m] = part.data.scale;
        let base = part.data.origin[1] - level;
        if base > 12.5 || m == SOD || m == LAWN {
            continue;
        }
        let other = vec2(part.data.origin[0], part.data.origin[2]);
        // The doorway can be set back well beyond the planting strip.
        // Check it before the root-distance cull, including shared lots.
        if part.shape == Shape::Shell || matches!(part.mount, Mount::Drawing(0..=127)) {
            let doorway = parcel.local(other).x + plans::entrance_x(part, false);
            for (at, r) in &mut options {
                *r = r.min((at.x - doorway).abs() - 0.63);
            }
        }
        if other.distance_squared(middle) > (wanted + reach + 0.72 * (w + d)).powi(2) {
            continue;
        }
        if tree(part) {
            let pos = parcel.local(other);
            // Foliage can meet, but the trunks never occupy one tree pit.
            for (at, r) in &mut options {
                let gap = at.distance(pos);
                *r = r.min((gap - w * 0.29) * 1.21);
            }
            continue;
        }
        let (lo, hi) = rooftops::footprint(parcel, part);
        for (at, radius) in &mut options {
            let delta = (*at).distance((*at).clamp(lo, hi));
            let needed = if m == 11.1 { 0.91 } else { 0.66 };
            if delta < needed {
                *radius = 0.;
            } else if base + h > 2.22 && m != 11.1 {
                *radius = radius.min(delta - 0.26);
            }
        }
    }
    options
        .into_iter()
        .filter(|&(_, r)| r >= 2.08)
        .max_by(|&(a, r), &(b, s)| {
            let score = |p: Vec2, r: f32| r - 0.19 * (p.x - centre.x).abs();
            score(a, r).total_cmp(&score(b, s))
        })
}

pub(crate) fn plant_verge(
    land: &Land,
    lot: &Lot,
    pieces: &mut Vec<Piece>,
    first: usize,
    reserved: &[Clearance],
) {
    if !matches!(lot.zone, Zone::Housing | Zone::Commerce | Zone::Office)
        || lot.stage == 0
        || lot.age < lot.build_steps()
    {
        return;
    }
    let parcel = lot.parcel;
    let width = parcel.size.x;
    let gap = parcel.pos.distance(parcel.front) - parcel.size.y * 0.5;
    let avenue = gap > 9.5;
    let verge = gap - if avenue { 9. } else { 5. };
    if !(1.3..=2.4).contains(&verge) {
        return;
    }
    let street = parcel.street() ^ land.seed;
    let old = crate::land::noise(parcel.front / 221., land.seed ^ 0xd239);
    let leafy = lot.zone == Zone::Housing;
    let shade = 0.52 + 0.42 * old + 0.18 * f32::from(avenue) + 0.14 * f32::from(leafy);
    let species = if random(street ^ 0x76ae) < 0.79 {
        Species::Oak
    } else {
        Species::Birch
    };
    let pitch = if avenue { 10.5 } else { 12.6 };
    let count = (width / pitch).round().max(1.) as u32;
    let span = width / count as f32;
    let level = surface(land, parcel);
    for n in 0..count {
        let seed = hash(lot.seed ^ (n + 0x4dd0));
        if random(seed ^ 15) > shade {
            continue;
        }
        let centre = vec2(
            (n as f32 + 0.5) * span - width * 0.5,
            -0.5 * (parcel.size.y + verge),
        );
        let radius = (2.64 + 1.05 * old + 0.51 * random(seed ^ 22)).min(3.89);
        let Some((at, r)) = opening(lot, level, &pieces[first..], reserved, centre, span, radius)
        else {
            continue;
        };
        let pos = parcel.locate(at);
        if land.height(pos) < 1.15 {
            continue;
        }
        let h = (r * 2.21 + 2.53 + random(seed ^ 12) * 1.68).min(12.4);
        let tint = match species {
            Species::Oak => color(0x214f26).lerp(color(0x628534), random(seed ^ 24)),
            _ => color(0x51732c).lerp(color(0x88a243), random(seed ^ 45)),
        };
        if !leafy {
            pieces.push(Piece::new(
                Shape::Box,
                Instance::new(
                    world(pos, level),
                    vec3(1.42, 0.07, 1.12),
                    parcel.yaw,
                    HEDGE,
                    color(0x483c2d),
                    0.,
                ),
                STREET,
            ));
        }
        pieces.push(Piece::new(
            Shape::Crown,
            Instance::new(
                world(pos, level),
                vec3(2. * r, h, 2. * r),
                random(seed ^ 34) * std::f32::consts::TAU,
                species.material(),
                tint,
                random(seed ^ 46),
            ),
            BLOCK,
        ));
    }
}
