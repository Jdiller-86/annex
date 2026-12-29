//! Plant, tanks, stair heads and masts for any flat roof. The finished
//! building is rasterised into a small height field, so equipment stands on
//! clear roof whatever the massing below. It never overlaps a penthouse,
//! a garden or a parapet, and new building types are dressed automatically.
use super::*;
use glam::{Vec2, vec2};

const CELL: f32 = 1.;
/// Half the widest site: a frontage with yards on every side.
const EXTENT: i32 = 34;
const ROW: usize = 2 * EXTENT as usize;

struct Roofs {
    height: Vec<f32>,
    open: [u128; ROW],
    long: [u128; ROW],
    rows: std::ops::Range<usize>,
}

struct Seat {
    at: Vec3,
    range: f32,
}

#[inline]
pub(super) fn footprint(parcel: Parcel, piece: &Piece) -> (Vec2, Vec2) {
    let [x, _, z, yaw] = piece.data.origin;
    let [w, _, d, _] = piece.data.scale;
    let half = if yaw == parcel.yaw {
        vec2(w, d) * 0.5
    } else {
        let axis = Vec2::from_angle(yaw - parcel.yaw);
        0.5 * (axis.abs() * w + axis.perp().abs() * d)
    };
    let mid = parcel.local(vec2(x, z));
    (mid - half, mid + half)
}

struct Patch {
    rows: std::ops::Range<usize>,
    columns: std::ops::Range<usize>,
    mask: u128,
}

fn patch(lo: Vec2, hi: Vec2, inside: bool) -> Option<Patch> {
    let (a, b) = if inside {
        ((lo / CELL - 0.02).ceil(), (hi / CELL + 0.02).floor())
    } else {
        ((lo / CELL).floor(), (hi / CELL).ceil())
    };
    let clip =
        |v: Vec2| (v.as_ivec2() + EXTENT).clamp(glam::IVec2::ZERO, glam::IVec2::splat(2 * EXTENT));
    let (a, b) = (clip(a), clip(b));
    if a.x >= b.x || a.y >= b.y {
        return None;
    }
    Some(Patch {
        rows: a.y as usize..b.y as usize,
        columns: a.x as usize..b.x as usize,
        mask: (1u128 << b.x) - (1u128 << a.x),
    })
}

impl Roofs {
    fn survey(parcel: Parcel, elevation: f32, parts: &[Piece]) -> Self {
        let mut roofs = Roofs {
            height: vec![0.; ROW * ROW],
            open: [0; ROW],
            long: [0; ROW],
            rows: std::ops::Range { start: ROW, end: 0 },
        };
        let mut lowest = f32::INFINITY;
        let mut highest = 0_f32;
        // Only a level slab can carry new equipment. A hip or a glasshouse
        // still reserves its full footprint in the second pass.
        for piece in parts {
            let [w, h, d, m] = piece.data.scale;
            if piece.shape != Shape::Box
                || piece.max_distance < BLOCK
                || w.min(d) < 3.25
                || !(matches!(m, PLASTER | METAL | SEAM | MEMBRANE | PAVEMENT)
                    || (BRICK..METAL).contains(&m))
            {
                continue;
            }
            let top = piece.data.origin[1] + h - elevation;
            if top < 3. {
                continue;
            }
            let (lo, hi) = footprint(parcel, piece);
            let Some(rect) = patch(lo, hi, true) else {
                continue;
            };
            roofs.rows.start = roofs.rows.start.min(rect.rows.start);
            roofs.rows.end = roofs.rows.end.max(rect.rows.end);
            let long = piece.max_distance >= DISTRICT;
            // The top plane of a tower and most decks occupy long runs of
            // cells. Only overlapped parts of a lower deck need comparisons.
            for row in rect.rows {
                let base = row * ROW;
                let slice = &mut roofs.height[base + rect.columns.start..base + rect.columns.end];
                let mut mask = rect.mask;
                if top > highest || roofs.open[row] & mask == 0 {
                    slice.fill(top);
                } else {
                    for (column, h) in rect.columns.clone().zip(slice) {
                        if top > *h {
                            *h = top;
                        } else {
                            mask &= !(1u128 << column);
                        }
                    }
                }
                roofs.open[row] |= mask;
                if long {
                    roofs.long[row] |= mask;
                } else {
                    roofs.long[row] &= !mask;
                }
            }
            lowest = lowest.min(top);
            highest = highest.max(top);
        }
        for piece in parts {
            let top = piece.data.origin[1] + piece.data.scale[1] - elevation;
            if top <= lowest + 0.025 {
                continue;
            }
            let (lo, hi) = footprint(parcel, piece);
            let Some(rect) = patch(lo + 0.01, hi - 0.01, false) else {
                continue;
            };
            for row in rect.rows {
                if top > highest + 0.025 {
                    roofs.open[row] &= !rect.mask;
                    continue;
                }
                let mut occupied = roofs.open[row] & rect.mask;
                while occupied != 0 {
                    let column = occupied.trailing_zeros() as usize;
                    occupied &= occupied - 1;
                    if top > roofs.height[row * ROW + column] + 0.025 {
                        roofs.open[row] &= !(1u128 << column);
                    }
                }
            }
        }
        roofs
    }

    fn area(&self) -> u32 {
        self.open.iter().map(|bits| bits.count_ones()).sum()
    }

    /// Intersect rows to enumerate actual seats for the unit. A clear
    /// rectangle spanning two levels is still unusable. Sort by height,
    /// then proximity to a seeded service axis, to leave an access aisle.
    fn claim(&mut self, seed: u32, size: Vec2) -> Option<Seat> {
        let span = (size / CELL).ceil().as_uvec2();
        let (w, d) = (span.x as usize, span.y as usize);
        let mask = (1u128 << w) - 1;
        let target = (Vec2::new(random(seed), random(seed ^ 57)) - 0.5) * 21.
            + Vec2::splat(EXTENT as f32)
            - size * 0.5;
        let mut best = None;
        let mut score = f32::NEG_INFINITY;
        for z in self.rows.start..self.rows.end.saturating_sub(d - 1) {
            let mut fits = self.open[z..z + d].iter().fold(!0u128, |a, b| a & b);
            let columns = fits;
            for dx in 1..w {
                fits &= columns >> dx;
            }
            while fits != 0 {
                let x = fits.trailing_zeros() as usize;
                fits &= fits - 1;
                let at = vec2(x as f32, z as f32);
                let level = self.height[z * ROW + x];
                let rank = level * 14. - at.distance_squared(target);
                if rank > score
                    && (z..z + d).all(|row| {
                        let first = row * ROW + x;
                        self.height[first..first + w]
                            .iter()
                            .all(|h| (h - level).abs() < 0.012)
                    })
                {
                    best = Some((x, z, level));
                    score = rank;
                }
            }
        }
        let (x, z, level) = best?;
        let occupied = mask << x;
        for row in &mut self.open[z..z + d] {
            *row &= !occupied;
        }
        let wide = self.long[z..z + d].iter().all(|r| r & occupied == occupied);
        let mid = vec2(x as f32, z as f32) + span.as_vec2() * 0.5 - EXTENT as f32;
        Some(Seat {
            at: vec3(mid.x * CELL, level, mid.y * CELL),
            range: if wide { DISTRICT } else { BLOCK },
        })
    }
}

/// Dress the flat roofs among one address's pieces. Buildings still under
/// construction are left to their cranes.
pub fn dress(land: &Land, lot: &Lot, parts: &mut Vec<Piece>, first: usize, style: Style) {
    if lot.zone == Zone::Farm
        || (lot.zone == Zone::Housing && lot.stage == 1)
        || lot.age < lot.build_steps()
    {
        return;
    }
    let mut kit = Kit::new(
        land,
        lot.parcel,
        hash(lot.seed ^ 0x70f5),
        parts,
        style.infill(lot.seed),
    );
    let plan = kit.family.finish(lot.plan(), lot.seed);
    let mut roofs = Roofs::survey(kit.parcel, kit.elevation, &kit.parts[first..]);
    let area = roofs.area();
    if area < 4 {
        return;
    }
    // A roof has a programme. Keep the main roof lights, plant banks and
    // adjacent service runs parallel, even on very irregular floor plans.
    let turn = plan.depth > plan.width;
    let industrial = lot.zone == Zone::Industry;
    let glass = industrial || (kit.family == Family::Contemporary && kit.r(3) < 0.55);
    let garden = !industrial && kit.family == Family::Garden;
    let bay = if turn { vec2(4., 7.) } else { vec2(7., 4.) };
    if (glass || garden)
        && let Some(seat) = roofs.claim(kit.seed ^ 10, bay)
    {
        if garden {
            kit.planting_bed(seat, turn);
        } else {
            kit.clerestory(seat, turn, industrial);
        }
    } else if kit.family == Family::Heritage
        && (3..26).contains(&plan.floors)
        && kit.r(1) < 0.59
        && let Some(seat) = roofs.claim(kit.seed ^ 11, Vec2::splat(3.))
    {
        kit.water_tank(seat);
    } else if plan.floors > 2
        && let Some(seat) = roofs.claim(kit.seed ^ 12, vec2(3., 4.))
    {
        kit.stair_head(seat, plan);
    }
    if (plan.floors > 9 || industrial)
        && kit.r(44) < 0.68
        && let Some(seat) = roofs.claim(kit.seed ^ 13, Vec2::splat(3.))
    {
        kit.cooling_tower(seat);
    }
    let count = (area / 21).clamp(1, 7);
    for i in 0..count {
        let seed = hash(kit.seed ^ (0x9e3 * (i + 3)));
        let fit = |w: f32, d: f32| if turn { vec2(d, w) } else { vec2(w, d) };
        let roll = random(seed);
        if ((i == 0 && !garden && kit.r(46) < 0.58) || roll < 0.22)
            && let Some(seat) = roofs.claim(seed, fit(4., 2.))
        {
            kit.air_handler(seat, turn, seed);
        } else if roll < 0.45
            && let Some(seat) = roofs.claim(seed, fit(5., 1.))
        {
            kit.duct(seat.at, turn);
        } else if roll < 0.75
            && let Some(seat) = roofs.claim(seed, fit(3., 2.))
        {
            kit.skylight(seat, turn);
        } else if roll < 0.84
            && let Some(seat) = roofs.claim(seed, Vec2::splat(3.))
        {
            kit.patch(seat.at, turn, seed);
        } else if roll > 0.95
            && i < 2
            && let Some(seat) = roofs.claim(seed, vec2(2., 1.))
        {
            kit.mast(seat.at, seed);
        } else if let Some(seat) = roofs.claim(seed, Vec2::ONE) {
            kit.vents(seat.at, seed);
        }
    }
}

impl Kit<'_> {
    fn turned(&mut self, at: Vec3, size: Vec3, turn: bool, tint: Vec3, material: f32, lod: f32) {
        let size = if turn {
            vec3(size.z, size.y, size.x)
        } else {
            size
        };
        self.block(at, size, tint, material, lod);
    }

    /// Cedar tank with a shallow cone on a braced steel frame.
    fn water_tank(&mut self, Seat { at, range }: Seat) {
        for x in [-0.82, 0.82] {
            for z in [-0.82, 0.82] {
                self.block(
                    at + vec3(x, 0., z),
                    vec3(0.16, 1.9, 0.16),
                    CHARCOAL,
                    METAL,
                    range,
                );
            }
        }
        for y in [0.85, 1.78] {
            self.block(
                at + Vec3::Y * y,
                vec3(1.84, 0.13, 1.84),
                CHARCOAL,
                METAL,
                if y > 1. { range } else { STREET },
            );
        }
        let wood = color(0x7c5638).lerp(color(0x9a7a5c), self.r(77));
        self.tube(at + Vec3::Y * 1.9, 2.3, 2.5, wood, TIMBER, range);
        for y in [2.3, 3.0, 3.8] {
            self.tube(at + Vec3::Y * y, 2.36, 0.07, CHARCOAL, METAL, CLOSE);
        }
        self.piece(
            Shape::Hip,
            at + Vec3::Y * 4.4,
            vec3(2.6, 0.95, 2.6),
            color(0x4d4a48),
            SHINGLE,
            range,
        );
    }

    fn stair_head(&mut self, Seat { at, range }: Seat, p: Plan) {
        let wall = p.wall.lerp(STONE, 0.45);
        self.block(at, vec3(2.3, 2.5, 3.3), wall, PLASTER, range);
        self.block(
            at + Vec3::Y * 2.5,
            vec3(2.6, 0.16, 3.6),
            CHARCOAL,
            METAL,
            range,
        );
        self.block(
            at - Vec3::Z * 1.66,
            vec3(1.05, 2.05, 0.1),
            p.accent * 0.8,
            DOOR,
            CLOSE,
        );
    }

    /// A raised clerestory over a hall or a glazed lantern over an office.
    fn clerestory(&mut self, Seat { at, range }: Seat, turn: bool, industrial: bool) {
        let sill = if industrial { 0.87 } else { 0.36 };
        self.turned(at, vec3(6.43, sill, 3.18), turn, STEEL, METAL, range);
        let size = vec3(6.73, 0.87 + 0.7 * self.r(18), 3.44);
        let glass = color(0x3f6576).lerp(color(0x729695), self.r(16));
        self.piece(
            if industrial { Shape::Gable } else { Shape::Hip },
            at + Vec3::Y * sill,
            size,
            glass,
            ROOF_LIGHT,
            range,
        );
        if turn {
            self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::FRAC_PI_2;
        }
    }

    fn planting_bed(&mut self, Seat { at, range }: Seat, turn: bool) {
        let leaves = color(0x547042).lerp(color(0x889a52), self.r(19));
        self.turned(at, vec3(6.84, 0.51, 3.81), turn, leaves, TERRACE, range);
        let axis = if turn { Vec3::Z } else { Vec3::X };
        let side = if self.r(23) < 0.5 { -1. } else { 1. };
        let bed = at + axis * (2.37 * side) + Vec3::Y * 0.51;
        self.turned(
            bed,
            vec3(1.31, 0.78, 2.79),
            turn,
            leaves * 0.67,
            HEDGE,
            BLOCK,
        );
    }

    fn cooling_tower(&mut self, Seat { at, range }: Seat) {
        self.block(at, vec3(2.55, 2.18, 2.55), STEEL * 1.24, CHILLER, range);
    }

    fn air_handler(&mut self, Seat { at, range }: Seat, turn: bool, seed: u32) {
        let tint = STEEL.lerp(WHITE, 0.07 + 0.44 * random(seed ^ 9));
        self.turned(at, vec3(3.59, 1.35, 1.83), turn, tint, CHILLER, range);
    }

    fn duct(&mut self, at: Vec3, turn: bool) {
        let axis = if turn { Vec3::Z } else { Vec3::X };
        let tint = STEEL * 1.18;
        self.turned(
            at + Vec3::Y * 0.34,
            vec3(4.5, 0.52, 0.62),
            turn,
            tint,
            METAL,
            STREET,
        );
        for side in [-1.6, 1.6] {
            self.turned(
                at + axis * side,
                vec3(0.18, 0.36, 0.7),
                turn,
                CHARCOAL,
                METAL,
                STREET,
            );
        }
        self.turned(
            at + axis * 1.95 + Vec3::Y * 0.86,
            vec3(0.62, 0.66, 0.62),
            turn,
            tint,
            METAL,
            STREET,
        );
    }

    fn skylight(&mut self, Seat { at, range }: Seat, turn: bool) {
        self.turned(
            at,
            vec3(2.7, 0.55, 1.66),
            turn,
            DARK_GLASS * 1.32,
            ROOF_LIGHT,
            range,
        );
    }

    fn vents(&mut self, at: Vec3, seed: u32) {
        let h = 0.5 + 0.8 * random(seed ^ 3);
        self.tube(at, 0.34, h, STEEL, METAL, STREET);
        self.tube(at + Vec3::Y * h, 0.56, 0.16, CHARCOAL, METAL, STREET);
        self.tube(
            at + vec3(0.36, 0., -0.3),
            0.17,
            h * 0.72,
            STONE,
            PLASTER,
            CLOSE,
        );
    }

    /// Repaired roofing felt. Slight changes of tone keep a wide roof from
    /// reading as one blank sheet.
    fn patch(&mut self, at: Vec3, turn: bool, seed: u32) {
        let tone = 0.36 + 0.26 * random(seed ^ 21);
        self.turned(
            at,
            vec3(2.7, 0.035, 2.2),
            turn,
            vec3(tone, tone * 0.985, tone * 0.95),
            PLASTER,
            STREET,
        );
    }

    fn mast(&mut self, at: Vec3, seed: u32) {
        let h = 3.2 + 3.4 * random(seed ^ 31);
        self.block(at, vec3(0.5, 0.2, 0.5), CHARCOAL, METAL, CLOSE);
        self.tube(at, 0.11, h, STEEL, METAL, STREET);
        for (y, w) in [(0.94, 1.2), (0.84, 0.9), (0.74, 1.4)] {
            self.block(
                at + Vec3::Y * h * y,
                vec3(w, 0.05, 0.05),
                STEEL,
                METAL,
                CLOSE,
            );
        }
        self.tube(
            at + vec3(0.18, h * 0.45, 0.),
            0.72,
            0.1,
            WHITE,
            PLASTER,
            CLOSE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roof(parcel: Parcel, at: Vec3, range: f32) -> Piece {
        let pos = parcel.locate(at.xz());
        Piece::new(
            Shape::Box,
            Instance::new(
                world(pos, at.y - 0.3),
                vec3(4., 0.3, 4.),
                parcel.yaw,
                MEMBRANE,
                STEEL,
                0.5,
            ),
            range,
        )
    }

    #[test]
    fn a_single_small_roof_in_the_far_corner_is_always_found() {
        let parcel = Parcel {
            pos: vec2(-4291., 3366.),
            front: vec2(-4291., 3336.),
            size: vec2(60., 60.),
            yaw: 1.783,
        };
        let at = vec3(22., 9., -17.);
        let parts = [roof(parcel, at, BLOCK)];
        for seed in 0..64 {
            let mut roofs = Roofs::survey(parcel, 0., &parts);
            assert_eq!(roofs.area(), 16);
            let seat = roofs.claim(seed, Vec2::splat(4.)).unwrap();
            assert!(seat.at.distance(at) < 0.001);
            assert_eq!(seat.range, BLOCK);
            assert_eq!(roofs.area(), 0);
            assert!(roofs.claim(seed, Vec2::ONE).is_none());
        }
    }

    #[test]
    fn no_seat_spans_different_storeys_or_outlives_its_slab() {
        let parcel = Parcel {
            pos: Vec2::ZERO,
            front: -Vec2::Y * 32.,
            size: vec2(60., 60.),
            yaw: 0.,
        };
        let mut parts = [
            roof(parcel, vec3(-2., 5., 0.), DISTRICT),
            roof(parcel, vec3(2., 7., 0.), BLOCK),
        ];
        let span = vec2(8., 4.);
        let mut roofs = Roofs::survey(parcel, 0., &parts);
        assert!(roofs.claim(9, span).is_none());
        assert_eq!(roofs.area(), 32);
        parts[1].data.origin[1] = parts[0].data.origin[1];
        let mut roofs = Roofs::survey(parcel, 0., &parts);
        assert_eq!(roofs.claim(9, span).unwrap().range, BLOCK);
        // A short-lived canopy obstructs the deck but cannot carry plant.
        let blocker = roof(parcel, vec3(-2., 7., 0.), STREET);
        let mut roofs = Roofs::survey(parcel, 0., &[parts[0], blocker]);
        assert!(roofs.claim(1, Vec2::ONE).is_none());
        let mut roofs = Roofs::survey(parcel, 0., &parts[..1]);
        assert_eq!(roofs.claim(1, Vec2::ONE).unwrap().range, DISTRICT);
    }

    #[test]
    fn a_plant_room_masks_only_the_lower_of_two_overlapping_decks() {
        let parcel = Parcel {
            pos: Vec2::ZERO,
            front: -Vec2::Y * 32.,
            size: Vec2::splat(60.),
            yaw: 0.,
        };
        let main = roof(parcel, vec3(0., 8., 0.), DISTRICT);
        let lower = roof(parcel, vec3(-3., 5., 0.), BLOCK);
        // Four columns of high roof, three exposed columns of low roof.
        // The projecting room spans two of those three and two of the four.
        let room = roof(parcel, vec3(-2., 6., 0.), STREET);
        for pieces in [
            [main, lower, room],
            [lower, main, room],
            [room, lower, main],
        ] {
            let mut roofs = Roofs::survey(parcel, 0., &pieces);
            assert_eq!(roofs.area(), 20);
            let seat = roofs.claim(0, Vec2::splat(4.)).unwrap();
            assert!(seat.at.distance(vec3(0., 8., 0.)) < 0.001);
            assert_eq!(seat.range, DISTRICT);
            let side = roofs.claim(0, vec2(1., 4.)).unwrap();
            assert!(side.at.distance(vec3(-4.5, 5., 0.)) < 0.001);
            assert_eq!(side.range, BLOCK);
            assert_eq!(roofs.area(), 0);
        }
    }

    #[test]
    fn equipment_stands_on_clear_roof_inside_the_building() {
        let land = Land::generate(1764);
        let mut dressed = 0;
        let mut added = 0;
        for i in 0..240u32 {
            let zone = [Zone::Housing, Zone::Commerce, Zone::Industry][i as usize % 3];
            let stage = 2 + (i / 3 % 2) as u8;
            let parcel = Parcel {
                pos: vec2(-122., 90.),
                front: vec2(-122., 69.),
                size: vec2(24.35, 28.),
                yaw: i as f32 * 0.31,
            };
            let mut lot = Lot::new(parcel, zone, stage, i);
            lot.stage = stage;
            lot.age = 100;
            lot.wealth = 1 + (i % 3) as u8;
            let mut parts = Vec::new();
            styled(&land, &lot, &mut parts, Style::Auto);
            let first = parts.len();
            dress(&land, &lot, &mut parts, 0, Style::Auto);
            let (building, props) = parts.split_at(first);
            dressed += usize::from(!props.is_empty());
            added += props.len();
            let ground = surface(&land, parcel);
            for prop in props {
                let (lo, hi) = footprint(parcel, prop);
                let base = prop.data.origin[1];
                assert!(base > ground + 2.9);
                assert!(lo.abs().max(hi.abs()).cmple(parcel.size * 0.5 + 0.01).all());
                for piece in building {
                    let (a, b) = footprint(parcel, piece);
                    let [_, y, _, _] = piece.data.origin;
                    let top = y + piece.data.scale[1];
                    let apart = (a - hi).max(lo - b).max_element() > -0.12;
                    assert!(
                        apart || top <= base + 0.06 || y >= base + prop.data.scale[1],
                        "{zone:?} {i} {:?} meets {:?}",
                        prop.data,
                        piece.data
                    );
                }
            }
        }
        assert!(dressed > 150, "{dressed}");
        assert!(added < 240 * 26, "{added}");
    }
}
