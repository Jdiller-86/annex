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
    free: Vec<bool>,
}

pub(super) fn footprint(parcel: Parcel, piece: &Piece) -> (Vec2, Vec2) {
    let [x, _, z, yaw] = piece.data.origin;
    let [w, _, d, _] = piece.data.scale;
    let axis = Vec2::from_angle(yaw - parcel.yaw);
    let half = 0.5 * (axis.abs() * w + axis.perp().abs() * d);
    let mid = parcel.local(vec2(x, z));
    (mid - half, mid + half)
}

fn cells(lo: Vec2, hi: Vec2, inside: bool) -> impl Iterator<Item = usize> {
    let (a, b) = if inside {
        ((lo / CELL - 0.02).ceil(), (hi / CELL + 0.02).floor())
    } else {
        ((lo / CELL).floor(), (hi / CELL).ceil())
    };
    let clip =
        |v: Vec2| (v.as_ivec2() + EXTENT).clamp(glam::IVec2::ZERO, glam::IVec2::splat(2 * EXTENT));
    let (a, b) = (clip(a), clip(b));
    (a.y..b.y).flat_map(move |z| (a.x..b.x).map(move |x| z as usize * ROW + x as usize))
}

impl Roofs {
    fn survey(parcel: Parcel, elevation: f32, parts: &[Piece]) -> Self {
        let mut roofs = Self {
            height: vec![0.; ROW * ROW],
            free: vec![false; ROW * ROW],
        };
        let solid = |p: &Piece| {
            let [w, _, d, m] = p.data.scale;
            p.shape == Shape::Box
                && w.min(d) > 3.4
                && (m == PLASTER
                    || m == METAL
                    || m == SEAM
                    || m == PAVEMENT
                    || (3.0..4.).contains(&m))
        };
        for piece in parts.iter().filter(|p| solid(p)) {
            let top = piece.data.origin[1] + piece.data.scale[1] - elevation;
            if top < 3. {
                continue;
            }
            let (lo, hi) = footprint(parcel, piece);
            for i in cells(lo, hi, true) {
                if top > roofs.height[i] {
                    roofs.height[i] = top;
                    roofs.free[i] = true;
                }
            }
        }
        for piece in parts {
            let top = piece.data.origin[1] + piece.data.scale[1] - elevation;
            let (lo, hi) = footprint(parcel, piece);
            for i in cells(lo + 0.05, hi - 0.05, false) {
                if top > roofs.height[i] + 0.04 {
                    roofs.free[i] = false;
                }
            }
        }
        roofs
    }

    /// Claim a clear rectangle at one level, with a walkway around it.
    fn claim(&mut self, seed: u32, size: Vec2) -> Option<Vec3> {
        let span = (size / CELL).ceil().as_ivec2().max(glam::IVec2::ONE);
        for attempt in 0..14 {
            let id = hash(seed ^ (attempt * 7919));
            let x = (random(id) * (ROW as i32 - span.x) as f32) as usize;
            let z = (random(id ^ 57) * (ROW as i32 - span.y) as f32) as usize;
            let level = self.height[z * ROW + x];
            let clear = (0..span.y as usize).all(|j| {
                (0..span.x as usize).all(|i| {
                    let k = (z + j) * ROW + x + i;
                    self.free[k] && (self.height[k] - level).abs() < 0.03
                })
            });
            if clear {
                for j in 0..span.y as usize {
                    for i in 0..span.x as usize {
                        self.free[(z + j) * ROW + x + i] = false;
                    }
                }
                let mid = vec2(x as f32, z as f32) + span.as_vec2() * 0.5 - EXTENT as f32;
                return Some(vec3(mid.x * CELL, level, mid.y * CELL));
            }
        }
        None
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
    let mut kit = Kit::new(land, lot.parcel, hash(lot.seed ^ 0x70f5), parts, style);
    let plan = kit.family.finish(lot.plan(), lot.seed);
    let mut roofs = Roofs::survey(kit.parcel, kit.elevation, &kit.parts[first..]);
    let area = roofs.free.iter().filter(|&&f| f).count();
    if area < 6 {
        return;
    }
    let tall = plan.floors > 9;
    if kit.family == Family::Heritage
        && (3..26).contains(&plan.floors)
        && kit.r(1) < 0.62
        && let Some(at) = roofs.claim(kit.seed ^ 11, vec2(3., 3.))
    {
        kit.water_tank(at);
    }
    if plan.floors > 2
        && let Some(at) = roofs.claim(kit.seed ^ 12, vec2(3., 4.))
    {
        kit.stair_head(at, plan);
    }
    if tall && let Some(at) = roofs.claim(kit.seed ^ 13, vec2(3., 3.)) {
        kit.cooling_tower(at);
    }
    let count = (area as f32 / 13.).clamp(2., 11.) as u32;
    for i in 0..count {
        let seed = hash(kit.seed ^ (0x9e3 * (i + 3)));
        let roll = random(seed);
        let turned = random(seed ^ 5) < 0.5;
        let fit = |w: f32, d: f32| if turned { vec2(d, w) } else { vec2(w, d) };
        let (size, kind) = match roll {
            r if r < 0.30 => (fit(3., 2.), 0),
            r if r < 0.44 => (fit(5., 2.), 1),
            r if r < 0.58 => (fit(3., 2.), 2),
            r if r < 0.76 => (vec2(1., 1.), 3),
            r if r < 0.93 => (fit(3., 3.), 4),
            _ => (vec2(1., 1.), 5),
        };
        let Some(at) = roofs.claim(seed, size) else {
            continue;
        };
        match kind {
            0 => kit.air_handler(at, turned, seed),
            1 => kit.duct(at, turned),
            2 => kit.skylight(at, turned),
            3 => kit.vents(at, seed),
            4 => kit.patch(at, turned, seed),
            _ => kit.mast(at, seed),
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
    fn water_tank(&mut self, at: Vec3) {
        for x in [-0.82, 0.82] {
            for z in [-0.82, 0.82] {
                self.block(
                    at + vec3(x, 0., z),
                    vec3(0.16, 1.9, 0.16),
                    CHARCOAL,
                    METAL,
                    STREET,
                );
            }
        }
        for y in [0.85, 1.78] {
            self.block(
                at + Vec3::Y * y,
                vec3(1.84, 0.13, 1.84),
                CHARCOAL,
                METAL,
                STREET,
            );
        }
        let wood = color(0x7c5638).lerp(color(0x9a7a5c), self.r(77));
        self.tube(at + Vec3::Y * 1.9, 2.3, 2.5, wood, TIMBER, BLOCK);
        for y in [2.3, 3.0, 3.8] {
            self.tube(at + Vec3::Y * y, 2.36, 0.07, CHARCOAL, METAL, CLOSE);
        }
        self.piece(
            Shape::Hip,
            at + Vec3::Y * 4.4,
            vec3(2.6, 0.95, 2.6),
            color(0x4d4a48),
            SHINGLE,
            BLOCK,
        );
    }

    fn stair_head(&mut self, at: Vec3, p: Plan) {
        let wall = p.wall.lerp(STONE, 0.45);
        self.block(at, vec3(2.3, 2.5, 3.3), wall, PLASTER, BLOCK);
        self.block(
            at + Vec3::Y * 2.5,
            vec3(2.6, 0.16, 3.6),
            CHARCOAL,
            METAL,
            BLOCK,
        );
        self.block(
            at - Vec3::Z * 1.66,
            vec3(1.05, 2.05, 0.1),
            p.accent * 0.8,
            DOOR,
            CLOSE,
        );
    }

    fn cooling_tower(&mut self, at: Vec3) {
        self.block(at, vec3(2.5, 2.1, 2.5), STEEL * 1.1, SHED, BLOCK);
        self.tube(at + Vec3::Y * 2.1, 1.95, 0.42, STEEL * 0.8, METAL, STREET);
        self.tube(
            at + Vec3::Y * 2.44,
            1.6,
            0.09,
            CHARCOAL * 0.6,
            METAL,
            STREET,
        );
    }

    fn air_handler(&mut self, at: Vec3, turn: bool, seed: u32) {
        let tint = STEEL.lerp(WHITE, 0.25 + 0.4 * random(seed ^ 9));
        self.turned(at, vec3(2.5, 0.12, 1.5), turn, CHARCOAL, PLASTER, CLOSE);
        self.turned(
            at + Vec3::Y * 0.12,
            vec3(2.2, 1.05, 1.3),
            turn,
            tint,
            SHED,
            BLOCK,
        );
        for side in [-0.52, 0.52] {
            let axis = if turn { Vec3::Z } else { Vec3::X };
            self.tube(
                at + axis * side + Vec3::Y * 1.17,
                0.86,
                0.08,
                CHARCOAL * 0.7,
                METAL,
                STREET,
            );
        }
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
        for side in [-1.6, 0., 1.6] {
            self.turned(
                at + axis * side,
                vec3(0.12, 0.36, 0.7),
                turn,
                CHARCOAL,
                METAL,
                CLOSE,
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

    fn skylight(&mut self, at: Vec3, turn: bool) {
        self.turned(at, vec3(2.5, 0.34, 1.5), turn, STONE, PLASTER, STREET);
        self.turned(
            at + Vec3::Y * 0.3,
            vec3(2.2, 0.16, 1.2),
            turn,
            DARK_GLASS * 1.3,
            GLASS,
            STREET,
        );
        self.turned(
            at + Vec3::Y * 0.42,
            vec3(0.09, 0.08, 1.24),
            turn,
            STEEL,
            METAL,
            CLOSE,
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
