//! The built-up ground between city parcels. Every urban address finishes the
//! land behind and beside it, out to the nearest street or half way to its
//! neighbour, so that a block has back lots and courts instead of a meadow.
//! Nothing here reserves land. A later road or parcel simply takes it over.
use super::*;
use crate::city::{City, Lot, Parcel, Service, Site, Zone};
use crate::land::HALF;
use std::sync::Arc;

/// Paving cells along one side of a chunk, each 4 m square.
pub const PAVING: usize = 64;
const CELL: f32 = CHUNK / PAVING as f32;
/// Cells searched beyond a chunk to close the gaps between built-up blocks.
const MARGIN: usize = 8;
/// Short grass between houses, below the level at which paving begins.
const MOWN: u8 = 80;
const WIDE: usize = PAVING + 2 * MARGIN;
pub(crate) type Paving = Arc<[u8]>;

const BUCKET: f32 = 64.;
const SPAN: usize = (SIZE / BUCKET) as usize;
const REAR: f32 = 27.;
const SIDE: f32 = 13.;

/// Metres of open ground past the rear and the two sides of a parcel.
/// Each strip is shared fairly between neighbours and stops at streets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Reach {
    pub yard: [f32; 3],
}

/// Houses stand in gardens and farms in fields. Everything else has pavement
/// around it. A house redeveloped as apartments loses its garden.
pub(crate) fn urban(lot: &Lot) -> bool {
    match lot.zone {
        Zone::Housing => lot.stage > 1,
        Zone::Commerce | Zone::Office | Zone::Industry => lot.stage > 0,
        Zone::Farm => false,
    }
}

/// Public buildings join the block they stand in. Parks stay green and a
/// stop is part of its pavement.
pub(crate) fn civic(site: &Site) -> bool {
    site.kind != Service::Park && !site.kind.transit()
}

/// Most of the neighbours are houses in gardens. A clinic among them keeps to
/// its own forecourt, and the ground around it stays green.
fn leafy(city: &City, site: &Site) -> bool {
    let (mut green, mut grey) = (0, 0);
    for lot in &city.lots {
        if lot.stage > 0 && lot.parcel.pos.distance_squared(site.parcel.pos) < 85. * 85. {
            if urban(lot) {
                grey += 1;
            } else {
                green += 1;
            }
        }
    }
    green > grey
}

/// One parcel which takes part in the division of a block. The key settles
/// conflicts and never depends on the order of parcels in the city.
#[derive(PartialEq)]
struct Address {
    parcel: Parcel,
    built: bool,
    key: (u32, u32, u32),
}

fn addresses(city: &City) -> Vec<Address> {
    let address = |parcel: Parcel, built, seed| Address {
        parcel,
        built,
        key: (seed, parcel.pos.x.to_bits(), parcel.pos.y.to_bits()),
    };
    let lots = city
        .lots
        .iter()
        .map(|l| address(l.parcel, l.zone != Zone::Farm, l.seed));
    let sites = city.sites.iter().map(|s| address(s.parcel, civic(s), 0));
    lots.chain(sites).collect()
}

#[derive(Clone, Copy)]
struct Obstacle {
    corners: [Vec2; 4],
    radius: f32,
    owner: Option<u32>,
}

/// A direction out of a parcel: the middle of that face, its outward axis and
/// half the width of the strip in front of it.
#[derive(Clone, Copy)]
struct Face {
    origin: Vec2,
    out: Vec2,
    half: f32,
}

fn faces(p: Parcel) -> [Face; 3] {
    let u = p.along();
    let v = u.perp();
    let e = p.size * 0.5;
    [(v, e.y, e.x), (-u, e.x, e.y), (u, e.x, e.y)].map(|(out, reach, half)| Face {
        origin: p.pos + out * reach,
        out,
        half,
    })
}

impl Face {
    fn rect(self, depth: f32) -> [Vec2; 4] {
        let side = self.out.perp() * self.half;
        let end = self.origin + self.out * depth;
        [
            self.origin - side,
            self.origin + side,
            end + side,
            end - side,
        ]
    }

    /// Distance from this face to a convex outline crossing its strip.
    fn gap(self, corners: [Vec2; 4]) -> Option<f32> {
        let axis = self.out.perp();
        let half = self.half - 0.05;
        let local =
            corners.map(|c| vec2((c - self.origin).dot(axis), (c - self.origin).dot(self.out)));
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let mut take = |z: f32| {
            lo = lo.min(z);
            hi = hi.max(z);
        };
        for i in 0..4 {
            let (a, b) = (local[i], local[(i + 1) % 4]);
            if a.x.abs() <= half {
                take(a.y);
            }
            for x in [-half, half] {
                if (a.x - x) * (b.x - x) < 0. {
                    take(a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x));
                }
            }
        }
        (hi > 0.05).then_some(lo.max(0.))
    }
}

struct Index {
    heads: Vec<u32>,
    next: Vec<u32>,
    items: Vec<Obstacle>,
}

impl Index {
    fn bucket(p: Vec2) -> [usize; 2] {
        let at = ((p + HALF) / BUCKET).clamp(Vec2::ZERO, Vec2::splat(SPAN as f32 - 1.));
        [at.x as usize, at.y as usize]
    }

    fn add(&mut self, corners: [Vec2; 4], owner: Option<u32>) {
        let radius = corners[0].distance(corners[2]) * 0.5;
        let [x, z] = Self::bucket((corners[0] + corners[2]) * 0.5);
        let head = &mut self.heads[z * SPAN + x];
        self.next.push(*head);
        *head = self.items.len() as u32;
        self.items.push(Obstacle {
            corners,
            radius,
            owner,
        });
    }

    /// Visit whatever could lie within a distance of a point.
    fn near(&self, p: Vec2, reach: f32, mut visit: impl FnMut(&Obstacle)) {
        let [x, z] = Self::bucket(p);
        for row in z.saturating_sub(2)..=(z + 2).min(SPAN - 1) {
            for col in x.saturating_sub(2)..=(x + 2).min(SPAN - 1) {
                let mut at = self.heads[row * SPAN + col];
                while at != u32::MAX {
                    let item = &self.items[at as usize];
                    let middle = (item.corners[0] + item.corners[2]) * 0.5;
                    if middle.distance_squared(p) < (reach + item.radius).powi(2) {
                        visit(item);
                    }
                    at = self.next[at as usize];
                }
            }
        }
    }

    fn new(city: &City, addresses: &[Address], keep: impl Fn(Vec2) -> bool) -> Self {
        let mut index = Self {
            heads: vec![u32::MAX; SPAN * SPAN],
            next: Vec::new(),
            items: Vec::new(),
        };
        for (id, address) in addresses.iter().enumerate() {
            if keep(address.parcel.pos) {
                index.add(address.parcel.corners(), Some(id as u32));
            }
        }
        for &edge in &city.roads.edges {
            let [a, b] = city.roads.ends(edge);
            let length = a.distance(b);
            if length < 0.1 {
                continue;
            }
            let u = (b - a) / length;
            let side = u.perp() * (edge.kind.width() * 0.5 + 0.12);
            let count = (length / BUCKET).ceil().max(1.) as usize;
            for i in 0..count {
                let [from, to] = [i, i + 1].map(|k| a + u * (length * k as f32 / count as f32));
                if keep((from + to) * 0.5) {
                    index.add([from - side, from + side, to + side, to - side], None);
                }
            }
        }
        index
    }
}

/// A change is felt this far away: an outline can shorten a neighbour's yard,
/// and that yard can give way to another one around a corner.
const CLAIM: f32 = 150.;
const FELT: f32 = CLAIM + 110.;
/// Beyond this many separate changes a complete survey is quicker.
const LOCAL: usize = 48;

/// Reaches of all lots, then all sites. The result depends on geometry alone,
/// never on parcel order, so an edit and a fresh load agree and growth within
/// a parcel cannot move a boundary.
pub(crate) fn survey(city: &City, land: &Land) -> Vec<Reach> {
    let all = addresses(city);
    let mut reaches = vec![Reach::default(); all.len()];
    divide(city, land, &all, &mut reaches, None);
    reaches
}

/// Survey again around whatever differs from an earlier city.
pub(crate) fn resurvey(city: &City, land: &Land, old: &City, before: &[Reach]) -> Vec<Reach> {
    let all = addresses(city);
    let prior = addresses(old);
    if prior.len() != before.len() {
        return survey(city, land);
    }
    let mut points = Vec::new();
    let mut reaches = vec![Reach::default(); all.len()];
    // Lots and sites are numbered separately. Line each list up with its own.
    let split = [(0, 0), (city.lots.len(), old.lots.len())];
    let ends = [(city.lots.len(), old.lots.len()), (all.len(), prior.len())];
    for ((a, b), (c, d)) in split.into_iter().zip(ends) {
        let (now, then) = (&all[a..c], &prior[b..d]);
        for i in 0..now.len().max(then.len()) {
            let (n, t) = (now.get(i), then.get(i));
            if n == t {
                reaches[a + i] = before[b + i];
            } else {
                points.extend([n, t].into_iter().flatten().map(|v| v.parcel.pos));
            }
        }
    }
    let edge = |city: &City, i: usize| {
        let edge = *city.roads.edges.get(i)?;
        Some((city.roads.ends(edge), edge.kind.width()))
    };
    for i in 0..city.roads.edges.len().max(old.roads.edges.len()) {
        let (now, then) = (edge(city, i), edge(old, i));
        if now != then {
            for ([a, b], _) in [now, then].into_iter().flatten() {
                let steps = (a.distance(b) / 40.).ceil().max(1.) as usize;
                points.extend((0..=steps).map(|k| a.lerp(b, k as f32 / steps as f32)));
            }
        }
        if points.len() > LOCAL {
            return survey(city, land);
        }
    }
    if !points.is_empty() {
        divide(city, land, &all, &mut reaches, Some(&points));
    }
    reaches
}

/// Divide the open ground around the given points, or everywhere.
fn divide(
    city: &City,
    land: &Land,
    all: &[Address],
    reaches: &mut [Reach],
    points: Option<&[Vec2]>,
) {
    let near = |p: Vec2, reach: f32| {
        points.is_none_or(|v| v.iter().any(|q| q.distance_squared(p) < reach * reach))
    };
    let index = Index::new(city, all, |p| near(p, FELT + CLAIM + 110.));
    let mut claims = vec![Reach::default(); all.len()];
    share(&mut claims, |i, claim| {
        let address = &all[i];
        *claim = {
            let mut reach = Reach::default();
            if !address.built || !near(address.parcel.pos, FELT + CLAIM) {
                return;
            }
            let sides = faces(address.parcel);
            reach.yard = [REAR, SIDE, SIDE];
            let extent = address.parcel.size.length() * 0.5 + REAR;
            index.near(address.parcel.pos, extent, |other| {
                for i in 0..3 {
                    let Some(gap) = sides[i].gap(other.corners) else {
                        continue;
                    };
                    let shared = other.owner.is_some_and(|id| all[id as usize].built);
                    let limit = if shared { gap * 0.5 - 0.15 } else { gap - 0.3 };
                    reach.yard[i] = reach.yard[i].min(limit.max(0.));
                }
            });
            for i in 0..3 {
                reach.yard[i] = level(land, sides[i], reach.yard[i]);
            }
            reach
        };
    });
    // Yards from around a corner can claim the same ground. The address with
    // the larger key keeps it. Compare the first claims only, so the outcome
    // does not ripple along a street or depend on the order of evaluation.
    share(reaches, |i, result| {
        let address = &all[i];
        if !near(address.parcel.pos, FELT) {
            return;
        }
        let mut reach = claims[i];
        if reach.yard == [0.; 3] {
            *result = reach;
            return;
        }
        let sides = faces(address.parcel);
        let extent = address.parcel.size.length() * 0.5 + 2. * REAR;
        index.near(address.parcel.pos, extent, |other| {
            let Some(j) = other.owner.map(|j| j as usize) else {
                return;
            };
            let rival = &all[j];
            if rival.key <= address.key {
                return;
            }
            for (face, depth) in faces(rival.parcel).into_iter().zip(claims[j].yard) {
                if depth <= 0. {
                    continue;
                }
                let rect = face.rect(depth);
                for (side, yard) in sides.iter().zip(&mut reach.yard) {
                    if let Some(gap) = side.gap(rect) {
                        *yard = yard.min((gap - 0.3).max(0.));
                    }
                }
            }
        });
        *result = reach;
    });
}

/// Fill in every address, dividing a large city among a few threads.
fn share(out: &mut [Reach], work: impl Fn(usize, &mut Reach) + Sync) {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    if out.len() < 400 {
        out.iter_mut().enumerate().for_each(|(i, v)| work(i, v));
        return;
    }
    let size = out.len().div_ceil(workers);
    std::thread::scope(|scope| {
        for (n, part) in out.chunks_mut(size).enumerate() {
            let work = &work;
            scope.spawn(move || {
                for (i, v) in part.iter_mut().enumerate() {
                    work(n * size + i, v);
                }
            });
        }
    });
}

/// Stop a level yard before the hillside falls away or reaches the water.
fn level(land: &Land, face: Face, mut depth: f32) -> f32 {
    while depth > 1. {
        let heights = face.rect(depth).map(|p| land.height(p));
        let low = heights.into_iter().fold(f32::MAX, f32::min);
        let high = heights.into_iter().fold(f32::MIN, f32::max);
        if low > 1.4 && high - low < 3.4 {
            break;
        }
        depth -= 3.;
    }
    depth.max(0.)
}

impl Chunk {
    pub(crate) fn paved(&self, k: usize, p: Vec2) -> bool {
        let Some(map) = &self.paving else {
            return false;
        };
        let at = (p - (chunk_center(k) - CHUNK * 0.5)) / CELL;
        let [x, z] = [at.x, at.y].map(|v| (v as usize).min(PAVING - 1));
        map[z * PAVING + x] > 96
    }
    /// Ground cover cells are 16 m across. Any pavement clears the whole cell.
    pub(super) fn paved_rows(&self) -> [u16; 16] {
        let mut rows = [0; 16];
        if let Some(map) = &self.paving {
            for (i, &v) in map.iter().enumerate() {
                if v > 60 {
                    rows[i / PAVING / 4] |= 1 << (i % PAVING / 4);
                }
            }
        }
        rows
    }
}

impl Scene {
    /// Redraw the paving map in and around the given chunks. Lot runs already
    /// hold each chunk's addresses, so only neighbours have to be searched.
    pub(crate) fn pave(&mut self, city: &City, dirty: &[bool]) {
        let mut around = vec![false; dirty.len()];
        for k in (0..dirty.len()).filter(|&k| dirty[k]) {
            let (x, z) = (k % COUNT, k / COUNT);
            for row in z.saturating_sub(1)..=(z + 1).min(COUNT - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(COUNT - 1) {
                    around[row * COUNT + col] = true;
                }
            }
        }
        let mut wide = vec![0u8; WIDE * WIDE];
        let mut cells = vec![0u8; PAVING * PAVING];
        for k in (0..dirty.len()).filter(|&k| around[k]) {
            let (x, z) = (k % COUNT, k / COUNT);
            let corner = chunk_center(k) - CHUNK * 0.5 - MARGIN as f32 * CELL;
            wide.fill(0);
            let mut any = false;
            for row in z.saturating_sub(1)..=(z + 1).min(COUNT - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(COUNT - 1) {
                    for &(id, _) in &self.chunks[row * COUNT + col].lot_runs {
                        let lot = &city.lots[id];
                        if urban(lot) {
                            any |= stamp(&mut wide, corner, lot.parcel, self.reaches[id]);
                        }
                    }
                }
            }
            let middle = chunk_center(k);
            for (site, &reach) in city.sites.iter().zip(&self.reaches[city.lots.len()..]) {
                let near = (site.parcel.pos - middle).abs().max_element() < CHUNK;
                if near && civic(site) && !leafy(city, site) {
                    any |= stamp(&mut wide, corner, site.parcel, reach);
                }
            }
            // Leftover corners between houses are mown, not paved.
            any |= !self.chunks[k].lot_runs.is_empty();
            if any {
                self.close(k, &wide, &mut cells);
            }
            let chunk = &mut self.chunks[k];
            let next = any.then_some(cells.as_slice());
            if chunk.paving.as_deref() == next {
                continue;
            }
            chunk.paving = next.map(Arc::from);
            chunk.garden.replant();
            for i in 0..chunk.trees.len() {
                chunk.trees[i].paved = chunk.paved(k, chunk.trees[i].point());
            }
        }
    }
}

impl Scene {
    /// Pave small leftovers. A cell enclosed by buildings and streets on at
    /// least three sides is part of the city, even where nothing is zoned.
    fn close(&self, k: usize, wide: &[u8], cells: &mut [u8]) {
        const BUILT: u8 = 2;
        const STREET: u8 = 1;
        let (cx, cz) = ((k % COUNT) as i32, (k / COUNT) as i32);
        let side = PAVING as i32;
        let range = 0..COUNT as i32;
        let mut walls = [0u8; WIDE * WIDE];
        for (i, wall) in walls.iter_mut().enumerate() {
            if wide[i] > 128 {
                *wall = BUILT;
                continue;
            }
            let (x, z) = (
                (i % WIDE) as i32 - MARGIN as i32,
                (i / WIDE) as i32 - MARGIN as i32,
            );
            let (col, row) = (cx + x.div_euclid(side), cz + z.div_euclid(side));
            if range.contains(&col)
                && range.contains(&row)
                && self.chunks[row as usize * COUNT + col as usize]
                    .garden
                    .occupied(x.rem_euclid(side) as usize, z.rem_euclid(side) as usize)
            {
                *wall = STREET;
            }
        }
        for z in 0..PAVING {
            for x in 0..PAVING {
                let at = (z + MARGIN) * WIDE + x + MARGIN;
                let mut value = wide[at];
                if value < 255 {
                    let (mut closed, mut built) = (0, 0);
                    let mut gap = [0; 4];
                    for (dir, stride) in [1, -1, WIDE as isize, -(WIDE as isize)]
                        .into_iter()
                        .enumerate()
                    {
                        for step in 1..=MARGIN as isize {
                            let wall = walls[(at as isize + step * stride) as usize];
                            if wall != 0 {
                                closed += 1;
                                if wall == BUILT {
                                    built += 1;
                                    gap[dir] = step;
                                }
                                break;
                            }
                        }
                    }
                    // Close a service alley only between two facing paved
                    // edges, never across open land which merely sees three
                    // distant walls. A verge can extend one cell past a yard.
                    let alley = gap
                        .chunks_exact(2)
                        .any(|pair| pair[0] != 0 && pair[1] != 0 && pair[0] + pair[1] <= 5);
                    let fringe =
                        gap.contains(&1) && (walls[at] == STREET || (closed >= 3 && built >= 2));
                    if alley || fringe {
                        value = 255;
                    } else if closed == 4 || (closed >= 3 && built > 0) {
                        value = value.max(MOWN);
                    }
                }
                cells[z * PAVING + x] = value;
            }
        }
    }
}

fn stamp(cells: &mut [u8], corner: Vec2, p: Parcel, reach: Reach) -> bool {
    // Finish only the strips that are actually laid by architecture::yard.
    // The two rear corners are open ground, including when they extend
    // beyond the outermost building. Enclosed gaps are filled in close().
    let [rear, left, right] = reach.yard;
    let seam = 0.45;
    let e = p.size * 0.5;
    let lo = vec2(-e.x - left - seam, -e.y - 2.4);
    let hi = vec2(e.x + right + seam, e.y + rear + seam);
    let mid = p.locate((lo + hi) * 0.5);
    let half = (hi - lo) * 0.5;
    let u = p.along();
    let bounds = u.abs() * half.x + u.perp().abs() * half.y + CELL * 1.5;
    let strip = (lo + hi) * 0.5;
    let signed = |q: Vec2| q.max(Vec2::ZERO).length() + q.max_element().min(0.);
    let first = ((mid - bounds - corner) / CELL).floor().max(Vec2::ZERO);
    let last = ((mid + bounds - corner) / CELL)
        .floor()
        .min(Vec2::splat(WIDE as f32 - 1.));
    let mut any = false;
    for z in first.y as i32..=last.y as i32 {
        for x in first.x as i32..=last.x as i32 {
            let d = corner + (vec2(x as f32, z as f32) + 0.5) * CELL - mid;
            let local = vec2(d.dot(u), d.dot(u.perp()));
            let q = local.abs() - half;
            let position = local + strip;
            let across = q.y.max(position.y - e.y - seam);
            let along = position.x.abs() - e.x - seam;
            let outside = signed(vec2(q.x, across)).min(signed(vec2(along, q.y)));
            let value = ((0.5 - outside / (2. * CELL)).clamp(0., 1.) * 255.) as u8;
            let cell = &mut cells[z as usize * WIDE + x as usize];
            *cell = (*cell).max(value);
            any |= value > 0;
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::Brush;

    fn yards(city: &City, reaches: &[Reach]) -> Vec<(usize, Parcel)> {
        let mut out = Vec::new();
        for (id, (address, reach)) in addresses(city).iter().zip(reaches).enumerate() {
            for (face, &depth) in faces(address.parcel).iter().zip(&reach.yard) {
                if depth > 0.2 {
                    let u = face.out.perp();
                    out.push((
                        id,
                        Parcel {
                            pos: face.origin + face.out * depth * 0.5,
                            front: face.origin,
                            size: vec2(face.half * 2., depth) - 0.12,
                            yaw: u.to_angle(),
                        },
                    ));
                }
            }
        }
        out
    }

    #[test]
    fn paving_follows_the_actual_side_and_rear_strips_without_covering_empty_corners() {
        let mut cells = [0; WIDE * WIDE];
        let center = (WIDE / 2) * WIDE + WIDE / 2;
        let corner = -Vec2::splat((WIDE as f32 * 0.5 + 0.5) * CELL);
        let plot = Parcel {
            pos: Vec2::ZERO,
            front: vec2(0., -20.),
            size: vec2(24., 28.),
            yaw: 0.,
        };
        let reach = Reach {
            yard: [REAR, SIDE, SIDE],
        };
        assert!(stamp(&mut cells, corner, plot, reach));
        for i in [center, center - 5, center + 5, center + 9 * WIDE] {
            assert!(cells[i] > 128, "drive, rear or side passage missing");
        }
        for i in [center + 9 * WIDE - 5, center + 9 * WIDE + 5, center + 7] {
            assert!(cells[i] < 128, "paving leaked into the meadow");
        }
    }

    #[test]
    fn yards_fill_blocks_without_crossing_streets_or_neighbours() {
        let land = Land::generate(1764);
        let city = crate::play::grow(&land, 3, false).unwrap();
        let reaches = survey(&city, &land);
        let yards = yards(&city, &reaches);
        assert!(yards.len() > 60, "{}", yards.len());
        for (i, &(id, yard)) in yards.iter().enumerate() {
            for lot in &city.lots {
                assert!(!yard.overlaps(lot.parcel), "{id} {yard:?}");
            }
            for site in &city.sites {
                assert!(!yard.overlaps(site.parcel));
            }
            for &edge in &city.roads.edges {
                let [a, b] = city.roads.ends(edge);
                assert!(!yard.touches(a, b, edge.kind.width() * 0.5 - 0.1));
            }
            for &(other, rival) in &yards[i + 1..] {
                assert!(other == id || !yard.overlaps(rival), "{id} {other}");
            }
        }
    }

    #[test]
    fn edits_and_undo_leave_the_same_paving_as_a_fresh_load() {
        let land = Land::generate(1764);
        let original = crate::play::starter(&land).unwrap();
        let mut zoned = original.clone();
        let brush = Brush {
            a: vec2(-640., 0.),
            b: vec2(0., 56.),
        };
        zoned.zone(&land, brush, Zone::Commerce, 3).unwrap();
        for lot in &mut zoned.lots[original.lots.len()..] {
            lot.stage = 2;
        }
        let same = |a: &Scene, b: &Scene| {
            assert!(a.reaches == b.reaches);
            for (a, b) in a.chunks.iter().zip(&b.chunks) {
                assert!(a.paving == b.paving);
                assert!(
                    a.trees
                        .iter()
                        .zip(&b.trees)
                        .all(|(a, b)| a.paved == b.paved)
                );
                assert_eq!(a.buildings.len(), b.buildings.len());
            }
        };
        let mut scene = Scene::grow(&land);
        let mut reference = Scene::grow(&land);
        scene.rebuild(&original, &land);
        scene.edit(&zoned, &land, &original);
        reference.rebuild(&zoned, &land);
        assert!(reference.chunks.iter().any(|c| c.paving.is_some()));
        same(&scene, &reference);
        scene.edit(&original, &land, &zoned);
        reference.rebuild(&original, &land);
        same(&scene, &reference);
    }
}
