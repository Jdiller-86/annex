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
            let start = vec2(centre.x + offset, if back { mass.hi.y } else { mass.lo.y });
            let route = Approach {
                group: mass.group,
                start,
                outward: if back { 1. } else { -1. },
                width,
                sill: sill + mass.base,
                paving,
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
                let patio = parts[first..].iter().any(|p| {
                    if p.mount != Mount::Terrace {
                        return false;
                    }
                    let (low, high) = footprint(parcel, p);
                    (low.x..high.x).contains(&(centre.x + offset))
                        && (low.y - mass.hi.y).abs() < 0.04
                });
                add(
                    offset,
                    true,
                    2.12,
                    0.153,
                    if patio { 0.16 } else { 0.047 },
                    0..0,
                );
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
    }
}

impl Approach {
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
                    top > land.height(vec2(x, z)) && !step.drape,
                    "buried tread at {id}"
                );
                deep += usize::from(top - y > 0.75);
                let mut connected = false;
                let middle = (lo + hi) * 0.5;
                for other in &pieces {
                    let [ox, mut start, oz, _] = other.data.origin;
                    let [_, mut h, _, mat] = other.data.scale;
                    let (a, b) = footprint(parcel, other);
                    if other.drape {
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
        assert!(treads > 88_000 && deep > 30_000 && turned > 4_000);
    }
}
