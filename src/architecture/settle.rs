//! Lets a finished address down onto the land. Kits build in a level frame.
//! Here the lawns, drives, fences and planting take up the shape of the
//! ground, and only the buildings keep a level floor of their own. There is
//! no pad, so two neighbours always meet at the same height.
mod access;
use super::rooftops::footprint;
use super::*;
use glam::{Vec2, vec2};

/// Clearance for tinted map labels only. Objects sit on the terrain.
pub(crate) const MAP_LIFT: f32 = 0.10;
/// Rise of a pavement over the terrain, as laid by `road::grade`.
pub(crate) const KERB: f32 = 0.272;
/// Parts this close to a wall belong to the building.
const TOUCH: f32 = 0.42;

struct Mass {
    part: usize,
    shape: Shape,
    pool: bool,
    lo: Vec2,
    hi: Vec2,
    base: f32,
    top: f32,
    group: usize,
    low: f32,
}

#[derive(Clone, Copy)]
struct Floor {
    sum: f32,
    count: u32,
    highest: f32,
    roof: f32,
    centre: f32,
}

impl Floor {
    fn empty() -> Self {
        Self {
            sum: 0.,
            count: 0,
            highest: f32::MIN,
            roof: 0.,
            centre: f32::MIN,
        }
    }

    fn offset(self, level: f32) -> f32 {
        if self.count == 0 {
            return 0.;
        }
        let average = self.sum / self.count as f32;
        (0.5 * (average + self.highest)).max(self.centre + 0.018) - level
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    /// Lies on the ground and follows it.
    Cover,
    /// Stands on the ground.
    Loose,
    /// Part of a building, or carried by one.
    Built,
}

fn planted(shape: Shape) -> bool {
    matches!(
        shape,
        Shape::Crown
            | Shape::Pine
            | Shape::Scrub
            | Shape::Grass
            | Shape::Outcrop
            | Shape::PondStone
            | Shape::CropRow
            | Shape::Sedan
            | Shape::Estate
            | Shape::Delivery
            | Shape::Coach
    )
}

fn role(piece: &Piece, base: f32) -> Role {
    if matches!(piece.mount, Mount::Level | Mount::Porch) {
        return Role::Built;
    }
    let [w, h, d, material] = piece.data.scale;
    if matches!(piece.mount, Mount::Plot | Mount::Paint) || matches!(material, SOD | 11.1) {
        return Role::Cover;
    }
    if planted(piece.shape) || matches!(material, HEDGE | PARASOL | VEGETABLES) {
        return Role::Loose;
    }
    if matches!(material, POOL | SWIMMING_POOL) {
        return Role::Built;
    }
    let top = base + h;
    if piece.shape == Shape::Box && top <= 0.31 && base < 0.12 {
        Role::Cover
    } else if base < 0.35 && h > 0.3 && w.min(d) >= 1.2 {
        Role::Built
    } else {
        Role::Loose
    }
}

/// Water keeps its level.
const POOL: f32 = 15.9;

pub fn settle(land: &Land, parcel: Parcel, parts: &mut Vec<Piece>, first: usize) {
    let level = parts[first..]
        .iter()
        .find(|p| p.shape == Shape::Box && p.data.scale[1] == PAD_DEPTH)
        .map_or_else(|| surface(land, parcel), |p| p.data.origin[1] + PAD_DEPTH);
    let ground = |p: Vec2| land.height(p);
    let mut masses: Vec<Mass> = Vec::new();
    for (part, piece) in parts.iter().enumerate().skip(first) {
        let base = piece.data.origin[1] - level;
        if role(piece, base) == Role::Built {
            let (lo, hi) = footprint(parcel, piece);
            let group = masses.len();
            masses.push(Mass {
                part,
                shape: piece.shape,
                pool: piece.data.scale[3] == SWIMMING_POOL,
                lo,
                hi,
                base,
                top: base + piece.data.scale[1],
                group,
                low: f32::MAX,
            });
        }
    }
    // Walls, porches and wings which touch share one floor.
    for i in 0..masses.len() {
        for j in 0..i {
            let (a, b) = (&masses[i], &masses[j]);
            if a.group != b.group && (a.lo - b.hi).max(b.lo - a.hi).max_element() < TOUCH {
                let (from, to) = (a.group.max(b.group), a.group.min(b.group));
                for mass in &mut masses[..=i] {
                    if mass.group == from {
                        mass.group = to;
                    }
                }
            }
        }
    }
    // Only the connected footprint has a level floor. Keep it above
    // each wing's centre, even when the crest is under the building.
    let mut floors = vec![Floor::empty(); masses.len()];
    for mass in &mut masses {
        let floor = &mut floors[mass.group];
        floor.roof = floor.roof.max(mass.top);
        let readings = corners(mass).map(|p| ground(parcel.locate(p)));
        let [_, _, _, _, centre] = readings;
        floor.centre = floor.centre.max(centre);
        for h in readings {
            mass.low = mass.low.min(h);
            // A level pool cannot take the uphill cut through its water.
            // Raise its lip to the highest sample and extend only the pool
            // surround down to grade. The garden still follows the hill.
            if mass.pool {
                floor.centre = floor.centre.max(h);
            }
            floor.sum += h;
            floor.count += 1;
            floor.highest = floor.highest.max(h);
        }
    }
    // Reserve the door sills before committing the common floor. Work in
    // parcel space so a street on any bearing gets the same treatment.
    let approaches = access::survey(land, parcel, &masses, &mut floors, parts, first);
    let shift: Vec<f32> = floors.iter().map(|floor| floor.offset(level)).collect();
    for i in first..parts.len() {
        let (earlier, remaining) = parts.split_at_mut(i);
        let piece = &mut remaining[0];
        let base = piece.data.origin[1] - level;
        let at = vec2(piece.data.origin[0], piece.data.origin[2]);
        // Assign more distant coverage only to independent, grade-rooted
        // silhouettes. Trees on terraces must keep their planter's range.
        if base.abs() < 0.6 {
            let [_, height, depth, _] = piece.data.scale;
            let span = match piece.shape {
                Shape::Crown | Shape::Pine => (height * 465.).min(4250.),
                Shape::Sedan | Shape::Estate | Shape::Delivery | Shape::Coach => {
                    (depth * 426.).min(2650.)
                }
                _ => 0.,
            };
            piece.max_distance = piece.max_distance.max(span);
        }
        if let Mount::Support(offset) = piece.mount {
            let beam = &earlier[i - usize::from(offset)];
            // Sink the foot into the lowest corner. Warping a post with the
            // lawn would leave a gap under the roof on the downhill side.
            let [w, _, d, _] = piece.data.scale;
            let low = if w.max(d) < 0.5 {
                ground(at) - 0.08
            } else {
                let (lo, hi) = footprint(parcel, piece);
                [lo, hi, vec2(lo.x, hi.y), vec2(hi.x, lo.y)]
                    .into_iter()
                    .map(|q| ground(parcel.locate(q)))
                    .fold(ground(at), f32::min)
                    - 0.05
            };
            let top = beam.data.origin[1] + 0.02;
            piece.data.origin[1] = low.min(top - 0.05);
            piece.data.scale[1] = top - piece.data.origin[1];
            continue;
        }
        let kind = role(piece, base);
        if matches!(piece.data.scale[3], SOD | 11.1) && piece.shape == Shape::Box {
            // From the lawn up to the edge of the pavement, whatever the land
            // does along the way.
            let [_, height, extent, _] = piece.data.scale;
            let half = 0.5 * piece.data.color[3] * extent;
            let edge = base
                + height
                + half
                + if piece.mount == Mount::Plot {
                    MAP_LIFT
                } else {
                    0.
                };
            let sod = piece.data.scale[3] == SOD;
            let curb = if sod { KERB - 0.035 } else { KERB };
            piece.data.color[3] = (edge - curb) / extent;
            piece.data.scale[1] = 0.4;
            piece.data.origin[1] = land.height(at) + 0.5 * (edge + curb) - 0.4;
            piece.set_draped(true);
            continue;
        }
        if kind == Role::Cover {
            let [w, height, d, _] = piece.data.scale;
            let top = base + height;
            let map = piece.mount == Mount::Plot;
            if map || piece.mount == Mount::Paint || w.max(d) > 9. {
                piece.shape = Shape::Ground;
                piece.data.scale[1] = 0.1;
                piece.data.origin[1] = ground(at) + top + if map { MAP_LIFT } else { 0. };
            } else {
                piece.data.origin[1] = ground(at) + base;
            }
            piece.set_draped(true);
            continue;
        }
        // A rooftop planter and its tree share the building's level. Only
        // planting rooted at grade should follow the terrain underneath it.
        let foliage =
            matches!(piece.shape, Shape::Crown | Shape::Pine) || piece.data.scale[3] == HEDGE;
        if (foliage && base > 1.8) || (!planted(piece.shape) && !foliage) {
            let (lo, hi) = footprint(parcel, piece);
            let near = |m: &Mass| (lo - m.hi).max(m.lo - hi).max_element();
            // A canopy, its light and its sign can overlap a planter in
            // plan view. Only a building can carry an elevated fitting.
            let host = masses
                .iter()
                .filter(|m| base < 1.8 || floors[m.group].roof >= 1.8 || m.pool)
                .map(|m| (near(m), m))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((gap, mass)) = host
                && (kind == Role::Built || piece.mount == Mount::Wall || gap < TOUCH)
            {
                piece.data.origin[1] += shift[mass.group];
                if piece.data.scale[3] == SWIMMING_POOL || piece.mount == Mount::Porch {
                    let drop = (piece.data.origin[1] - mass.low + 0.12).max(0.);
                    piece.data.origin[1] -= drop;
                    piece.data.scale[1] += drop;
                }
                continue;
            }
        }
        piece.data.origin[1] += ground(at) - level;
        piece.set_draped(!matches!(piece.shape, Shape::Crown | Shape::Pine));
    }
    for a in approaches {
        let begin = parts.len();
        a.fit(land, parcel, level + shift[a.group], parts);
        a.seating(land, parcel, begin, parts);
    }
    // Footings close the gap where the land falls away under a wall.
    for mass in &masses {
        if mass.top < 1.8 || mass.base > 0.2 {
            continue;
        }
        let floor = level + shift[mass.group];
        let low = mass.low;
        let drop = floor + mass.base - low;
        if drop < 0.02 {
            continue;
        }
        let mid = parcel.locate((mass.lo + mass.hi) * 0.5);
        let size = mass.hi - mass.lo + 0.04;
        parts.push(Piece::new(
            if mass.shape == Shape::Bay {
                Shape::Bay
            } else {
                Shape::Box
            },
            Instance::new(
                world(mid, low - 0.2),
                vec3(size.x, drop + 0.2, size.y),
                parcel.yaw,
                PAVEMENT,
                STONE * 0.78,
                -0.3,
            ),
            BLOCK,
        ));
        if parts[mass.part].mount == Mount::Projection {
            parts.last_mut().unwrap().mount = Mount::Projection;
        }
    }
}

fn corners(mass: &Mass) -> [Vec2; 5] {
    let (lo, hi) = (mass.lo, mass.hi);
    [lo, hi, vec2(lo.x, hi.y), vec2(hi.x, lo.y), (lo + hi) * 0.5]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swimming_pool_lip_clears_the_slope_and_shade_is_on_the_deck() {
        let land = Land::generate(1764);
        let mut roofs = 0;
        let mut grade = 0f32;
        let mut parts = vec![];
        for id in 0..768u32 {
            let parcel = Parcel {
                pos: vec2(
                    -2700. + (id % 64) as f32 * 89.,
                    366. + 151. * (id / 64) as f32,
                ),
                front: vec2(0., -12.),
                size: vec2(22., 33.),
                yaw: id as f32 * 0.314,
            };
            let mut lot = Lot::new(parcel, Zone::Housing, 1, id);
            lot.stage = 1;
            lot.age = 100;
            lot.wealth = 3;
            parts.clear();
            styled(&land, &lot, &mut parts, Style::Auto);
            plant(&land, &lot, &mut parts, 0, Style::Auto);
            settle(&land, parcel, &mut parts, 0);
            let Some(pool) = parts.iter().find(|p| p.data.scale[3] == SWIMMING_POOL) else {
                continue;
            };
            assert!(!pool.draped());
            let (lo, hi) = footprint(parcel, pool);
            let bottom = pool.data.origin[1];
            let top = bottom + pool.data.scale[1];
            for c in [lo, hi, vec2(lo.x, hi.y), vec2(hi.x, lo.y), (lo + hi) * 0.5] {
                let at = land.height(parcel.locate(c));
                assert!(
                    bottom < at && at < top,
                    "pool at {id} cuts grade {bottom}..{top} at {at}"
                );
                grade = grade.max(top - at);
            }
            for p in &parts {
                let [x, y, z, _] = p.data.origin;
                let at = parcel.local(vec2(x, z));
                if matches!(p.shape, Shape::Crown | Shape::Pine) {
                    assert!(at.distance(at.clamp(lo, hi)) > 0.34, "tree in pool at {id}");
                }
                if p.shape == Shape::Parasol {
                    assert!(!p.draped() && p.max_distance <= pool.max_distance);
                    assert!((y + 0.003 - top).abs() < 0.003);
                    assert!((at - lo).min(hi - at).min_element() > 1.);
                    let offset = at - (lo + hi) * 0.5;
                    let dir = (pool.data.origin[3] - parcel.yaw).cos();
                    assert!((dir * offset.x - 0.5 * pool.data.scale[0] + 1.16).abs() < 0.01);
                    roofs += 1;
                }
            }
        }
        assert!(roofs > 60 && grade > 0.49, "{roofs} shades, {grade} m drop");
    }

    #[test]
    fn green_roofs_stay_level_with_the_floor_on_sloping_ground() {
        let land = Land::generate(1764);
        let mut variation = 0f32;
        for id in 0..128 {
            let pos = vec2(-3200. + id as f32 * 39., 340. + id as f32 * 14.);
            let parcel = Parcel {
                pos,
                front: pos - Vec2::Y * 21.,
                size: vec2(24., 28.),
                yaw: id as f32 * 0.17,
            };
            let mut parts = vec![];
            let mut kit = Kit::new(&land, parcel, id, &mut parts, Style::Garden);
            kit.block(Vec3::ZERO, vec3(16., 12., 14.), STONE, APARTMENT, FAR);
            let bed = vec3(3., 12., -2.);
            kit.block(bed, vec3(8., 0.5, 5.), STEEL, HEDGE, BLOCK);
            kit.tree_at(bed + vec3(1., 0.46, 0.), 3.5, 11);
            settle(&land, parcel, &mut parts, 0);
            let deck = parts[0].data.origin[1] + 12.;
            let [x, y, z, _] = parts[1].data.origin;
            variation = variation.max((land.height(vec2(x, z)) + 12. - deck).abs());
            assert!(!parts[1].draped() && !parts[2].draped());
            assert!((y - deck).abs() < 0.001 && (parts[2].data.origin[1] - y - 0.46).abs() < 0.001);
        }
        assert!(variation > 0.2);
    }

    #[test]
    fn sloping_yards_keep_their_posts_planted_and_awnings_level() {
        assert!(std::mem::size_of::<Piece>() <= 64);
        let land = Land::generate(1764);
        let mut count = 0;
        let mut difference = 0f32;
        let mut canopies = 0;
        let mut carports = 0;
        for id in 0..360u32 {
            let parcel = Parcel {
                pos: vec2(-2600. + 13. * id as f32, 340. + 6. * id as f32),
                front: vec2(-2600. + 13. * id as f32, 319. + 6. * id as f32),
                size: vec2(24., 28.),
                yaw: id as f32 * 0.314,
            };
            let mut lot = Lot::new(parcel, Zone::Housing, 1, id);
            lot.stage = 1;
            lot.wealth = (id % 3 + 1) as u8;
            lot.age = 100;
            let mut parts = Vec::new();
            styled(&land, &lot, &mut parts, Style::Auto);
            let previous = parts.clone();
            settle(&land, parcel, &mut parts, 0);
            for (i, p) in parts.iter().enumerate() {
                if let Mount::Support(distance) = p.mount {
                    let j = i - usize::from(distance);
                    let beam = &parts[j];
                    if beam.data.scale[3] == CANVAS {
                        assert_eq!(beam.data.color[3], 0.);
                    }
                    let [x, y, z, _] = p.data.origin;
                    let h = p.data.scale[1];
                    assert!(y <= land.height(vec2(x, z)));
                    assert!(
                        !beam.draped()
                            && !p.draped()
                            && (y + h - beam.data.origin[1] - 0.02).abs() < 0.001
                    );
                    difference = difference.max((h - previous[i].data.scale[1]).abs());
                    count += 1;
                    canopies += usize::from(beam.shape == Shape::ShedRoof);
                    carports += usize::from(beam.mount == Mount::Level);
                }
            }
        }
        assert!(
            count > 500 && difference > 0.3 && canopies > 40 && carports > 40,
            "supports {count}, changed by {difference}, canopies {canopies}, carports {carports}"
        );
    }

    #[test]
    fn lots_lie_on_the_land_and_only_buildings_stand_level() {
        let land = Land::generate(1764);
        for i in 0..60u32 {
            let parcel = Parcel {
                pos: vec2(-122. + i as f32 * 9., 90. - i as f32 * 4.),
                front: vec2(-122. + i as f32 * 9., 69. - i as f32 * 4.),
                size: vec2(20.35, 28.),
                yaw: 0.,
            };
            let zone = [Zone::Housing, Zone::Commerce, Zone::Industry][i as usize % 3];
            let mut lot = Lot::new(parcel, zone, 1 + (i / 3 % 3) as u8, i);
            lot.stage = lot.density;
            lot.age = 100;
            let mut parts = Vec::new();
            styled(&land, &lot, &mut parts, Style::Auto);
            settle(&land, parcel, &mut parts, 0);
            let pads = parts.iter().filter(|p| p.shape == Shape::Ground);
            assert!(pads.clone().count() > 0);
            for part in &parts {
                let [x, y, z, _] = part.data.origin;
                let [_, h, _, _] = part.data.scale;
                let ground = land.height(vec2(x, z));
                assert!(y + h > ground, "{zone:?} {i} buried {:?}", part.data);
                if part.shape == Shape::Ground {
                    // Plot labels and hard surfaces follow the same terrain.
                    assert!(part.draped() && y - ground < 0.45, "{:?}", part.data);
                }
            }
        }
    }
}
