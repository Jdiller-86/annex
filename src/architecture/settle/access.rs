//! The window mesh, porch and path agree on the opening in plan. Here
//! we connect them vertically without extending a level pad over the site.
use super::*;

pub(super) struct Approach {
    pub(super) group: usize,
    // Door centre or leading edge of a covered porch in parcel space.
    start: Vec2,
    outward: f32,
    width: f32,
    sill: f32,
    paving: f32,
    deck: Option<usize>,
    // On a detached house the kit already reserved one or two treads
    // between the posts. Reuse their slots so later supports stay indexed.
    existing: std::ops::Range<usize>,
}

pub(super) fn survey(
    land: &Land,
    parcel: Parcel,
    masses: &[Mass],
    floors: &mut [Floor],
    parts: &[Piece],
    first: usize,
) -> Vec<Approach> {
    let mut routes = Vec::new();
    for mass in masses {
        let part = &parts[mass.part];
        let centre = (mass.lo + mass.hi) * 0.5;
        let mut add = |offset: f32,
                       back: bool,
                       width: f32,
                       sill: f32,
                       paving: f32,
                       existing: std::ops::Range<usize>| {
            // Keep the exact terrace index on the approach. A parcel may
            // carry several houses, each with its own door and garden.
            let deck = if back && part.near_wall() == Some(Shape::Entrances) {
                parts[first..]
                    .iter()
                    .position(|p| {
                        if p.mount != Mount::Terrace {
                            return false;
                        }
                        let (low, high) = footprint(parcel, p);
                        (low.x..high.x).contains(&(centre.x + offset))
                            && (low.y - mass.hi.y).abs() < 0.04
                    })
                    .map(|i| first + i)
            } else {
                None
            };
            let paving = if deck.is_some() { DECK_HEIGHT } else { paving };
            let start = vec2(centre.x + offset, if back { mass.hi.y } else { mass.lo.y });
            let route = Approach {
                group: mass.group,
                start,
                outward: if back { 1. } else { -1. },
                width,
                sill: sill + mass.base,
                paving,
                deck,
                existing,
            };
            let floor = &mut floors[mass.group];
            // Neither jamb can disappear into an uphill walk. The crest
            // farther under the building is handled by the floor survey.
            for x in [-0.5, 0., 0.5] {
                let h = land.height(parcel.locate(start + Vec2::X * x * width));
                floor.centre = floor.centre.max(h + paving - route.sill);
            }
            // On an uphill walk the paving under an existing porch step
            // can already be higher than the outer beam. Reserve the toe.
            let count = route.existing.len() as f32;
            if count > 0. {
                let toe = start + Vec2::Y * route.outward * 0.32 * count;
                let h = land.height(parcel.locate(toe));
                floor.centre = floor
                    .centre
                    .max(h + paving + 0.055 * (count + 1.) - route.sill);
            }
            routes.push(route);
        };
        match part.near_wall() {
            Some(Shape::Entrances) => {
                let offset = plans::entrance_x(part, true);
                add(offset, true, 2.12, 0.153, 0.047, 0..0);
            }
            Some(Shape::Portals) => {
                add(0., false, 3.12, 0.078, 0.075, 0..0);
                let offset =
                    plans::service_x(std::slice::from_ref(part), part.data.scale[0]).unwrap();
                add(offset, true, 1.69, 0.071, 0.016, 0..0);
            }
            Some(Shape::Lobby) if matches!(part.mount, Mount::Staff(_)) => {
                add(
                    part.staff_offset().unwrap(),
                    false,
                    1.69,
                    0.071,
                    0.016,
                    0..0,
                );
            }
            Some(Shape::Lobby) => {
                add(
                    0.,
                    part.data.scale[3] == SCHOOL_EXIT,
                    3.54,
                    0.079,
                    0.075,
                    0..0,
                );
            }
            _ if part.mount == Mount::Porch => {
                let Some((index, tread)) = parts
                    .iter()
                    .enumerate()
                    .skip(mass.part + 1)
                    .find(|(_, p)| p.mount == Mount::Tread)
                else {
                    continue;
                };
                let count = parts[index..]
                    .iter()
                    .take_while(|p| p.mount == Mount::Tread)
                    .count();
                let [x, _, z, _] = tread.data.origin;
                let at = parcel.local(vec2(x, z)).x;
                add(
                    at - centre.x,
                    false,
                    tread.data.scale[0],
                    part.data.scale[1],
                    0.055,
                    index..index + count,
                );
            }
            _ => (),
        }
    }
    routes
}

/// Make a horizontal slab. Its underside reaches below the two exposed
/// corners. A stair's next slab overlaps the riser by one centimetre.
fn slab(land: &Land, parcel: Parcel, centre: Vec2, size: Vec2, top: f32, mount: Mount) -> Piece {
    let low = [-0.5, 0.5]
        .into_iter()
        .flat_map(|x| [-0.5, 0.5].map(|y| vec2(x, y)))
        .map(|v| land.height(parcel.locate(centre + size * v)))
        .fold(top, f32::min)
        - 0.14;
    let mut p = Piece::new(
        Shape::Box,
        Instance::new(
            world(parcel.locate(centre), low),
            vec3(size.x, top - low, size.y),
            parcel.yaw,
            PAVEMENT,
            STONE,
            0.36,
        ),
        STREET,
    );
    p.mount = mount;
    p
}

#[derive(Clone, Copy)]
struct Flight {
    edge: Vec2,
    down: Vec2,
    width: f32,
    n: usize,
    rise: f32,
    run: f32,
}

impl Flight {
    fn depth(self) -> f32 {
        self.run / self.n.max(1) as f32
    }
    fn fit(mut self, land: &Land, parcel: Parcel, threshold: f32, paving: f32) -> Self {
        let space =
            ((parcel.size * 0.5 - self.down * self.edge).dot(self.down.abs()) - 0.09).max(0.);
        // On a falling street each additional tread exposes a little
        // more wall. Measure again at its foot until the last rise fits.
        for n in self.n..=40 {
            self.n = n;
            self.run = (0.32 * n as f32).min(space);
            let toe = parcel.locate(self.edge + self.down * self.run);
            self.rise = (threshold - land.height(toe) - paving) / (n + 1) as f32;
            if self.rise <= 0.176 {
                break;
            }
        }
        self
    }

    fn build(
        self,
        land: &Land,
        parcel: Parcel,
        top: f32,
        existing: &std::ops::Range<usize>,
        parts: &mut Vec<Piece>,
    ) {
        let across = self.down.perp();
        let depth = self.depth();
        let size = self.down.abs() * (depth + 0.02) + across.abs() * self.width;
        let centre = |j: usize| self.edge + self.down * ((j as f32 + 0.5) * depth);
        let height = |j: usize| top - (j + 1) as f32 * self.rise;
        for j in 0..self.n {
            let piece = slab(land, parcel, centre(j), size, height(j), Mount::Tread);
            if j < existing.len() {
                parts[existing.start + j] = piece;
            } else {
                parts.push(piece);
            }
        }
        if self.n < 3 || self.rise * (self.n as f32) < 0.44 {
            return;
        }
        let last = self.n - 1;
        let yaw = parcel.yaw - self.down.x.atan2(self.down.y);
        let length = depth * last as f32;
        let rails = parts.len();
        for s in [-1., 1.] {
            let offset = across * s * (self.width * 0.5 - 0.086);
            let post = |j| parcel.locate(centre(j) + offset);
            let at = post(0).lerp(post(last), 0.5);
            for j in 0..self.n {
                if j == 0 || j == last || (j % 4 == 0 && j + 1 < last) {
                    parts.push(Piece::new(
                        Shape::Box,
                        Instance::new(
                            world(post(j), height(j) - 0.035),
                            vec3(0.068, 0.934, 0.068),
                            yaw,
                            METAL,
                            CHARCOAL,
                            0.35,
                        ),
                        CLOSE,
                    ));
                }
            }
            let y = (height(0) + height(last)) * 0.5;
            for (lift, w, tint) in [(0.874, 0.076, STEEL), (0.476, 0.04, CHARCOAL)] {
                parts.push(Piece::new(
                    Shape::Box,
                    Instance::new(
                        world(at, y + lift),
                        vec3(w, w, length + 0.145),
                        yaw,
                        HANDRAIL,
                        tint,
                        -self.rise / depth,
                    ),
                    CLOSE,
                ));
            }
        }
        for rail in &mut parts[rails..] {
            rail.mount = Mount::Walk;
        }
    }
}

/// Top of a draped terrace. Its triangles are independent of the
/// terrain's. A short deck is a box, whose lid uses the other diagonal.
fn deck_at(land: &Land, parcel: Parcel, deck: &Piece, at: Vec2) -> f32 {
    let (lo, hi) = footprint(parcel, deck);
    let (origin, step) = if deck.shape == Shape::Ground {
        (lo, (hi - lo) / crate::mesh::COVER_CELLS as f32)
    } else {
        (vec2(lo.x, hi.y), vec2(hi.x - lo.x, lo.y - hi.y))
    };
    let uv = (at - origin) / step;
    let cell = uv.floor();
    let f = uv - cell;
    let flip = f.x + f.y > 1.;
    let w = if flip { Vec2::ONE - f } else { f };
    let p = origin + (cell + Vec2::splat(if flip { 1. } else { 0. })) * step;
    let delta = if flip { -step } else { step };
    let h = |q| land.height(parcel.locate(q));
    DECK_HEIGHT
        + h(p) * (1. - w.x - w.y)
        + h(p + Vec2::X * delta) * w.x
        + h(p + Vec2::Y * delta) * w.y
}

impl Approach {
    /// Leave the full width of the landing and its walk clear. On narrow
    /// terraces turn the seats lengthwise, on the side away from the door.
    /// A return flight can take the last free corner on a hillside.
    pub(super) fn seating(
        &self,
        land: &Land,
        parcel: Parcel,
        stairs: usize,
        parts: &mut Vec<Piece>,
    ) {
        let Some(deck) = self.deck else { return };
        let (lo, hi) = footprint(parcel, &parts[deck]);
        let seed = parts[deck].data.color[3];
        let left = self.start.x - lo.x;
        let right = hi.x - self.start.x;
        let sign = if left > right + 0.01 || ((left - right).abs() <= 0.01 && seed < 0.5) {
            -1.
        } else {
            1.
        };
        let inside = self.width * 0.5 + 0.24;
        // Leave space for the shade posts on either side of the terrace.
        let free = left.max(right) - inside - 0.41;
        let depth = hi.y - lo.y;
        let across = free >= 1.97;
        if free < 0.88 || depth < 1.93 {
            return;
        }
        let length = if across {
            1.89
        } else {
            (depth - 0.24).min(1.92)
        };
        let size = vec2(length, 0.77);
        let half = 0.5 * if across { size } else { vec2(size.y, size.x) };
        let x = self.start.x + sign * (inside + free * 0.5);
        let at = vec2(x, lo.y + if across { 0.41 * depth } else { 0.5 * depth });
        for stair in &parts[stairs..] {
            let (a, b) = footprint(parcel, stair);
            if (at - b - half).max(a - at - half).max_element() < 0.09 {
                return;
            }
        }
        let p = parcel.locate(at);
        let top = |q| deck_at(land, parcel, &parts[deck], q);
        let ground = top(at);
        // The seats are rigid. Sink their feet into the deck, and skip
        // surfaces too steep for a table even if a flight fits beside it.
        for corner in [half, -half, vec2(-half.x, half.y), vec2(half.x, -half.y)] {
            if (top(at + corner) - ground).abs() > 0.087 {
                return;
            }
        }
        let shade = match (seed * 37.).fract() {
            f if f < 0.23 => color(0x9c382a),
            f if f < 0.54 => color(0x25696b),
            f if f < 0.81 => color(0x345278),
            _ => color(0xd69d4b),
        };
        let shape = if (seed * 17.).fract() < 0.54 {
            Shape::Bistro
        } else {
            Shape::GardenSeat
        };
        let yaw = parcel.yaw
            + if across {
                0.
            } else {
                sign * std::f32::consts::FRAC_PI_2
            };
        parts.push(Piece::new(
            shape,
            Instance::new(
                world(p, ground - 0.113),
                vec3(length, 1.06, size.y),
                yaw,
                GARDEN_SEAT,
                shade,
                seed,
            ),
            CLOSE,
        ));
    }

    pub(super) fn fit(&self, land: &Land, parcel: Parcel, floor: f32, parts: &mut Vec<Piece>) {
        let available = parcel.size.y * 0.5 - self.outward * self.start.y - 0.09;
        let threshold = floor + self.sill;
        let minimum = self.existing.len();
        if minimum == 0 && threshold - land.height(parcel.locate(self.start)) - self.paving < 0.169
        {
            return;
        }
        if available < 0.14 {
            return;
        }
        let outward = Vec2::Y * self.outward;
        let mut landing = if minimum == 0 {
            (available * 0.3).min(0.89)
        } else {
            0.
        };
        let mut stairs = Flight {
            edge: self.start + outward * landing,
            down: outward,
            width: self.width,
            n: minimum,
            run: 0.,
            rise: 0.,
        }
        .fit(land, parcel, threshold, self.paving);
        // A steep slope and a short service yard can leave less than a
        // shoe length per step. Turn at a landing and descend along the
        // wall, on the side with room to run. Keep clear of canopy posts.
        if stairs.n > 0 && stairs.depth() < 0.25 {
            landing = available.min(if self.outward > 0. { 1.42 } else { 2.30 });
            let width = (landing - 0.13).min(1.19);
            let edge = self.start + outward * (landing - width * 0.5 - 0.035);
            let turn = |direction: f32| {
                let down = Vec2::X * direction;
                Flight {
                    edge: edge + down * 0.5 * self.width,
                    down,
                    width,
                    n: minimum,
                    run: 0.,
                    rise: 0.,
                }
                .fit(land, parcel, threshold, 0.016)
            };
            let a = turn(1.);
            let b = turn(-1.);
            stairs = if a.depth() > b.depth() || (a.depth() == b.depth() && a.n < b.n) {
                a
            } else {
                b
            };
        }
        if landing > 0. {
            parts.push(slab(
                land,
                parcel,
                self.start + outward * landing * 0.5,
                vec2(self.width, landing + 0.02),
                threshold,
                Mount::Landing,
            ));
        }
        stairs.build(land, parcel, threshold, &self.existing, parts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{hash, random};

    #[test]
    fn street_steps_stay_connected_on_rotated_buildable_sites() {
        let land = Land::generate(1764);
        let mut pieces = Vec::new();
        let (mut treads, mut deep, mut turned, mut sites) = (0, 0, 0, 0);
        let mut arrangements = [0; 4];
        for id in 0..64_000 {
            let seed = hash(id);
            let r = |k| random(seed ^ k);
            let yaw = r(1) * std::f32::consts::TAU;
            let pos = (vec2(r(2), r(3)) - 0.5) * 9200.;
            let zone =
                [Zone::Housing, Zone::Commerce, Zone::Housing, Zone::Office][id as usize % 4];
            let stage = if id % 4 == 0 { 1 } else { 2 };
            let w = if stage == 1 {
                11.85 + r(4) * 26.
            } else {
                18. + r(4) * 20.
            };
            let d = [23., 28., 32., 36.][(id / 19) as usize % 4];
            let parcel = Parcel {
                front: pos - Vec2::from_angle(yaw).perp() * (d * 0.5 + 6.65),
                pos,
                yaw,
                size: vec2(w, d),
            };
            if !parcel.buildable(&land) {
                continue;
            }
            sites += 1;
            let mut lot = Lot::new(parcel, zone, stage, seed);
            lot.stage = stage;
            lot.age = 1200;
            lot.wealth = 1 + (id % 3) as u8;
            pieces.clear();
            styled(&land, &lot, &mut pieces, Style::Auto);
            plant(&land, &lot, &mut pieces, 0, Style::Auto);
            settle(&land, parcel, &mut pieces, 0);
            for seat in pieces.iter().filter(|p| p.data.scale[3] == GARDEN_SEAT) {
                let (a, b) = footprint(parcel, seat);
                let deck = pieces
                    .iter()
                    .find(|p| {
                        if p.mount != Mount::Terrace {
                            return false;
                        }
                        let (lo, hi) = footprint(parcel, p);
                        (a - lo).min(hi - b).min_element() > 0.07
                    })
                    .expect("all legs on the same terrace");
                let (lo, _) = footprint(parcel, deck);
                let door = pieces
                    .iter()
                    .find_map(|p| {
                        if p.near_wall() != Some(Shape::Entrances) {
                            return None;
                        }
                        let (left, right) = footprint(parcel, p);
                        let x = (left.x + right.x) * 0.5 + plans::entrance_x(p, true);
                        ((lo.y - right.y).abs() < 0.04 && x >= lo.x).then_some(x)
                    })
                    .unwrap();
                assert!((door - b.x).max(a.x - door) > 1.27, "door blocked at {id}");
                let [x, y, z, _] = seat.data.origin;
                assert!(!seat.draped() && seat.max_distance <= deck.max_distance);
                let at = parcel.local(vec2(x, z));
                assert!((deck_at(&land, parcel, deck, at) - y - 0.113).abs() < 0.005);
                for corner in [a, b, vec2(a.x, b.y), vec2(b.x, a.y)] {
                    assert!((0.02..0.21).contains(&(deck_at(&land, parcel, deck, corner) - y)));
                }
                for obstacle in pieces.iter().filter(|p| {
                    matches!(p.mount, Mount::Tread | Mount::Landing | Mount::Support(_))
                }) {
                    let (lo, hi) = footprint(parcel, obstacle);
                    assert!(
                        (lo - b).max(a - hi).max_element() > 0.042,
                        "leg/Post clash at {id}"
                    );
                }
                arrangements[2 * usize::from(seat.shape == Shape::Bistro)
                    + usize::from(b.y - a.y > b.x - a.x)] += 1;
            }
            for step in pieces.iter().filter(|p| p.mount == Mount::Tread) {
                treads += 1;
                let (lo, hi) = footprint(parcel, step);
                assert!(
                    lo.y >= -d * 0.5 - 0.012 && hi.y <= d * 0.5 + 0.012,
                    "{id} {lo:?} {hi:?}"
                );
                assert!(
                    lo.x >= -w * 0.5 - 0.012 && hi.x <= w * 0.5 + 0.012,
                    "{id} {lo:?} {hi:?}"
                );
                let span = hi - lo;
                assert!(span.min_element() >= 0.25, "short tread at {id} {span:?}");
                turned += usize::from(span.x < span.y);
                let [x, y, z, _] = step.data.origin;
                let top = y + step.data.scale[1];
                assert!(
                    top > land.height(vec2(x, z)) && !step.draped(),
                    "buried tread at {id}"
                );
                deep += usize::from(top - y > 0.75);
                let mut connected = false;
                let middle = (lo + hi) * 0.5;
                for other in &pieces {
                    let [ox, mut start, oz, _] = other.data.origin;
                    let [_, mut h, _, mat] = other.data.scale;
                    let (a, b) = footprint(parcel, other);
                    if other.draped() {
                        start += land.height(vec2(x, z)) - land.height(vec2(ox, oz));
                        if other.shape == Shape::Ground {
                            h = 0.;
                        }
                    }
                    if start + h <= top + 0.001 || start > top + 1.88 {
                        continue;
                    }
                    if matches!(other.mount, Mount::Tread | Mount::Landing | Mount::Porch) {
                        let gap = (lo - b).max(a - hi).max_element();
                        connected |= gap < 0.01 && start + h - top < 0.179;
                    } else if mat != HANDRAIL
                        && other.mount != Mount::Plot
                        && (!matches!(other.shape, Shape::Crown | Shape::Pine)
                            || middle.distance((a + b) * 0.5) < 0.37)
                        && (middle - a).min(b - middle).min_element() > 0.035
                    {
                        panic!(
                            "obstruction at {id} {zone:?} {stage} {middle:?} material {mat} {:?}, height {h} over {} {:?}",
                            other.shape,
                            start + h - top,
                            other.mount
                        );
                    }
                }
                assert!(connected, "disconnected step at {id} {middle:?}");
            }
        }
        assert!(sites > 28_000);
        assert!(arrangements.iter().all(|&n| n > 70), "{arrangements:?}");
        assert!(treads > 88_000 && deep > 30_000 && turned > 4_000);
    }
}
