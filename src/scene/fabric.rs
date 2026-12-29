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
/// Clears trees and ground cover without expanding a paved block into
/// neighbouring lawns. The hard paving pass needs a value above 128.
const LANDSCAPED: u8 = 97;
const WIDE: usize = PAVING + 2 * MARGIN;
pub(crate) type Paving = Arc<[u8]>;

/// Separate ground use from the distance to a single address *before*
/// filtering. A paved cell beside another paved cell has full coverage,
/// including on a shared edge. Gardens never produce any concrete.
pub(crate) fn surface(cell: u8) -> [u8; 2] {
    [if cell > 128 { 255 } else { 0 }, cell.saturating_mul(4)]
}

const BUCKET: f32 = 64.;
const SPAN: usize = (SIZE / BUCKET) as usize;
const REAR: f32 = 27.;
const SIDE: f32 = 13.;

/// Metres of open ground past the rear and the two sides of a parcel.
/// Each strip is shared fairly between neighbours and stops at streets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Reach {
    pub yard: [f32; 3],
    /// Local -X and +X walls with another accessible street beside them.
    pub side_streets: [bool; 2],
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ground {
    Vacant,
    Garden,
    Paved,
}
impl Ground {
    pub fn of(lot: &Lot) -> Self {
        if lot.stage == 0 {
            Self::Vacant
        } else if urban(lot) {
            Self::Paved
        } else {
            Self::Garden
        }
    }
}

/// Public buildings join the block they stand in. Parks stay green and a
/// stop is part of its pavement.
pub(crate) fn civic(site: &Site) -> bool {
    site.kind != Service::Park && !site.kind.transit()
}

/// The fields, gardens and quadrangles remain open even in a paved
/// district. On service sites, let the surrounding blocks decide whether
/// the forecourt continues into the verges.
fn leafy(city: &City, site: &Site, chunks: &[Chunk]) -> bool {
    if site.kind.landscaped() {
        return true;
    }
    let (mut green, mut grey) = (0, 0);
    let lo = crate::land::chunk_index(site.parcel.pos - 85.);
    let hi = crate::land::chunk_index(site.parcel.pos + 85.);
    for row in lo / COUNT..=hi / COUNT {
        for col in lo % COUNT..=hi % COUNT {
            for run in &chunks[row * COUNT + col].lot_runs {
                let lot = &city.lots[run.id];
                if lot.stage > 0 && lot.parcel.pos.distance_squared(site.parcel.pos) < 85. * 85. {
                    if urban(lot) {
                        grey += 1;
                    } else {
                        green += 1;
                    }
                }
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
    frontage: bool,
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

    fn add(&mut self, corners: [Vec2; 4], owner: Option<u32>, frontage: bool) {
        let radius = corners[0].distance(corners[2]) * 0.5;
        let [x, z] = Self::bucket((corners[0] + corners[2]) * 0.5);
        let head = &mut self.heads[z * SPAN + x];
        self.next.push(*head);
        *head = self.items.len() as u32;
        self.items.push(Obstacle {
            corners,
            radius,
            owner,
            frontage,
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
                index.add(address.parcel.corners(), Some(id as u32), false);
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
                    index.add(
                        [from - side, from + side, to + side, to - side],
                        None,
                        edge.frontage(),
                    );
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
/// A coarse distance field makes a large drag one local edit. The distance
/// is measured to bucket centres and expanded by a half diagonal at query
/// time, so a yard at a bucket corner can never be missed.
const HALO: f32 = FELT + CLAIM + 110.;
const HALF_DIAGONAL: f32 = BUCKET * std::f32::consts::FRAC_1_SQRT_2;

struct Impact(Vec<f32>);

impl Impact {
    fn around(points: &[Vec2]) -> Self {
        let mut cells = vec![f32::INFINITY; SPAN * SPAN];
        for &p in points {
            let [left, top] = Index::bucket(p - (HALO + HALF_DIAGONAL));
            let [right, bottom] = Index::bucket(p + (HALO + HALF_DIAGONAL));
            let offset = p + (HALF - BUCKET * 0.5);
            for z in top..=bottom {
                let dy = z as f32 * BUCKET - offset.y;
                let row = &mut cells[z * SPAN..][left..=right];
                for (x, distance) in (left..=right).zip(row) {
                    let dx = x as f32 * BUCKET - offset.x;
                    *distance = distance.min(dx * dx + dy * dy);
                }
            }
        }
        Self(cells)
    }
    fn near(&self, p: Vec2, reach: f32) -> bool {
        let [x, z] = Index::bucket(p);
        self.0[z * SPAN + x] <= (reach + HALF_DIAGONAL).powi(2)
    }
}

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
    if city.roads != old.roads {
        // Splitting one street shifts the indices of thousands of distant
        // edges. Cancel identical footprints before walking changed streets.
        let mut changed = std::collections::HashSet::new();
        for roads in [&old.roads, &city.roads] {
            for &edge in &roads.edges {
                let [a, b] = roads.ends(edge);
                let key = [
                    a.x,
                    a.y,
                    b.x,
                    b.y,
                    edge.kind.width(),
                    f32::from(edge.frontage()),
                ]
                .map(f32::to_bits);
                if !changed.insert(key) {
                    changed.remove(&key);
                }
            }
        }
        for key in changed {
            let [x, y, u, v, _, _] = key.map(f32::from_bits);
            let (a, b) = (vec2(x, y), vec2(u, v));
            let steps = (a.distance(b) / 40.).ceil().max(1.) as usize;
            points.extend((0..=steps).map(|k| a.lerp(b, k as f32 / steps as f32)));
        }
    }
    if !points.is_empty() {
        // At metropolitan scale just visiting all changed buckets can cost
        // more than a full pass. Ordinary block drags stay well below this.
        let mask = (points.len() < 2500).then(|| Impact::around(&points));
        divide(city, land, &all, &mut reaches, mask.as_ref());
    }
    reaches
}

/// Divide the open ground around the given points, or everywhere.
fn divide(
    city: &City,
    land: &Land,
    all: &[Address],
    reaches: &mut [Reach],
    impact: Option<&Impact>,
) {
    let near = |p: Vec2, reach: f32| impact.is_none_or(|m| m.near(p, reach));
    let index = Index::new(city, all, |p| near(p, HALO));
    let local = impact.is_some() && index.items.len() < 100;
    let mut claims = vec![Reach::default(); all.len()];
    share(&mut claims, local, |i, claim| {
        let address = &all[i];
        *claim = {
            let mut reach = Reach::default();
            if !address.built || !near(address.parcel.pos, FELT + CLAIM) {
                return;
            }
            let sides = faces(address.parcel);
            reach.yard = [REAR, SIDE, SIDE];
            let mut roads = [f32::INFINITY; 2];
            let mut neighbours = [f32::INFINITY; 2];
            let extent = address.parcel.size.length() * 0.5 + REAR;
            index.near(address.parcel.pos, extent, |other| {
                for i in 0..3 {
                    let Some(gap) = sides[i].gap(other.corners) else {
                        continue;
                    };
                    if i > 0 && gap <= 11.5 {
                        // A cross street must actually pass the house. The
                        // end of the front road grazing a corner is not one.
                        if other.frontage {
                            let forward = other.corners[2] - other.corners[1];
                            let middle = Face {
                                half: sides[i].half * 0.47,
                                ..sides[i]
                            };
                            if forward.dot(sides[i].out).abs() < 0.58 * forward.length()
                                && let Some(d) = middle.gap(other.corners)
                            {
                                roads[i - 1] = roads[i - 1].min(d);
                            }
                        } else {
                            neighbours[i - 1] = neighbours[i - 1].min(gap);
                        }
                    }
                    let shared = other.owner.is_some_and(|id| all[id as usize].built);
                    let limit = if shared { gap * 0.5 - 0.15 } else { gap - 0.3 };
                    reach.yard[i] = reach.yard[i].min(limit.max(0.));
                }
            });
            reach.side_streets =
                std::array::from_fn(|n| roads[n] <= 11.5 && roads[n] < neighbours[n]);
            for i in 0..3 {
                reach.yard[i] = level(land, sides[i], reach.yard[i]);
            }
            reach
        };
    });
    // Yards from around a corner can claim the same ground. The address with
    // the larger key keeps it. Compare the first claims only, so the outcome
    // does not ripple along a street or depend on the order of evaluation.
    share(reaches, local, |i, result| {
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
fn share(out: &mut [Reach], local: bool, work: impl Fn(usize, &mut Reach) + Sync) {
    use rayon::prelude::*;
    if local || out.len() < 400 {
        out.iter_mut().enumerate().for_each(|(i, v)| work(i, v));
        return;
    }
    crate::jobs::pool().install(|| {
        out.par_iter_mut()
            .enumerate()
            .with_min_len(64)
            .for_each(|(i, v)| work(i, v));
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
        map[z * PAVING + x] >= LANDSCAPED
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
        // Read the finished yards in parallel. Publish only the changed
        // maps once all neighbours have been sampled from this same edit.
        use rayon::prelude::*;
        let paint = |k: usize| {
            let mut wide = [0u8; WIDE * WIDE];
            let (x, z) = (k % COUNT, k / COUNT);
            let corner = chunk_center(k) - CHUNK * 0.5 - MARGIN as f32 * CELL;
            let start = (corner / CELL).as_ivec2();
            debug_assert_eq!(start.as_vec2() * CELL, corner);
            let mut any = false;
            for row in z.saturating_sub(1)..=(z + 1).min(COUNT - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(COUNT - 1) {
                    for run in &self.chunks[row * COUNT + col].lot_runs {
                        if let Some(stamp) = &run.stamp {
                            any |= stamp.paint(&mut wide, start);
                        }
                    }
                }
            }
            let middle = chunk_center(k);
            for (site, &reach) in city.sites.iter().zip(&self.reaches[city.lots.len()..]) {
                let near = (site.parcel.pos - middle).abs().max_element() < CHUNK;
                if near && civic(site) {
                    // Even in a suburb the rear school court and side paths
                    // belong to the site. Do not grow wild plants through them.
                    let cover = if leafy(city, site, &self.chunks) {
                        LANDSCAPED
                    } else {
                        255
                    };
                    any |= stamp(&mut wide, corner, site.parcel, reach, cover);
                }
            }
            // Leftover corners between houses are mown, not paved.
            any |= !self.chunks[k].lot_runs.is_empty();
            let mut cells = [0; PAVING * PAVING];
            if any {
                self.close(k, &wide, &mut cells);
            }
            let next = any.then_some(cells.as_slice());
            (self.chunks[k].paving.as_deref() != next).then(|| (k, next.map(Arc::from)))
        };
        let changes: Vec<_> = crate::jobs::pool().install(|| {
            (0..around.len())
                .into_par_iter()
                .filter(|&k| around[k])
                .filter_map(paint)
                .collect()
        });
        for (k, next) in changes {
            let chunk = &mut self.chunks[k];
            chunk.paving = next;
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
        // One bit per 4 m cell. Keep the neighbouring eight cells on either
        // side so a block can finish seamlessly across a chunk boundary.
        const { assert!(PAVING == 64 && MARGIN == 8) };
        let x = k % COUNT;
        let z = k / COUNT;
        let mut barriers = [0u128; WIDE];
        let mut built = [0u128; WIDE];
        for (j, row) in wide.chunks(WIDE).enumerate() {
            let y = (z * PAVING + j).wrapping_sub(MARGIN);
            if y < COUNT * PAVING {
                let road = |col| {
                    let id: usize = y / PAVING * COUNT + col;
                    self.chunks[id].garden.barriers(y % PAVING) as u128
                };
                barriers[j] = road(x) << MARGIN;
                if x > 0 {
                    barriers[j] |= road(x - 1) >> (PAVING - MARGIN);
                }
                if x + 1 < COUNT {
                    barriers[j] |= road(x + 1) << (PAVING + MARGIN);
                }
            }
            for (i, block) in row.as_chunks::<8>().0.iter().enumerate() {
                let threshold = block.map(|v| u8::from(v > 128));
                let column_bits =
                    u64::from_le_bytes(threshold).wrapping_mul(0x0102040810204080) >> 56;
                built[j] |= (column_bits as u128) << (8 * i);
            }
            barriers[j] |= built[j];
        }

        for (row, out) in cells.chunks_mut(PAVING).enumerate() {
            let j = row + MARGIN;
            let mut rays = [Sight::default(); 4];
            for step in 1..=MARGIN {
                // Each ray sees only the first obstruction in that direction.
                let samples = [
                    (j, MARGIN + step),
                    (j, MARGIN - step),
                    (j + step, MARGIN),
                    (j - step, MARGIN),
                ];
                for (ray, (r, shift)) in rays.iter_mut().zip(samples) {
                    ray.see(
                        step,
                        (barriers[r] >> shift) as u64,
                        (built[r] >> shift) as u64,
                    );
                }
            }
            let [a, b, c, d] = rays.map(|r| r.blocked);
            let enclosed = (a & b & (c | d)) | (c & d & (a | b));
            let [e, f, g, h] = rays.map(|r| r.building);
            let two = (e & f) | (g & h) | ((e | f) & (g | h));
            let beside = rays.iter().fold(0u64, |x, r| x | r.near[0]);
            let street = ((barriers[j] & !built[j]) >> MARGIN) as u64;
            let fringe = beside & (street | (enclosed & two));
            let alley = rays[0].faces(rays[1]) | rays[2].faces(rays[3]);
            let mown = (a & b & c & d) | (enclosed & (e | f | g | h));
            let start = j * WIDE + MARGIN;
            for (i, v) in out.iter_mut().enumerate() {
                let bit = 1 << i;
                let grass = if mown & bit != 0 { MOWN } else { 0 };
                // Fill gaps only. A narrow garden between taller blocks
                // already has a surface and must not turn into an alley.
                let ground = wide[start + i];
                *v = if ground != 0 {
                    ground
                } else if (fringe | alley) & bit != 0 {
                    255
                } else {
                    grass
                };
            }
        }
    }

    /// Independent per-cell reference for the row calculation, including
    /// out-of-map cells, the narrowest alley and the outer lawn fringe.
    #[cfg(test)]
    fn close_reference(&self, k: usize, wide: &[u8], cells: &mut [u8]) {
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
                if value == 0 {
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
                        .as_chunks::<2>()
                        .0
                        .iter()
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

/// Lines of sight for an entire row. The four cumulative ranges capture
/// pairs of opposing paved edges up to five cells apart.
#[derive(Default, Clone, Copy)]
struct Sight {
    blocked: u64,
    building: u64,
    near: [u64; 4],
}

impl Sight {
    fn see(&mut self, distance: usize, barriers: u64, built: u64) {
        self.building |= built & !self.blocked;
        self.blocked |= barriers;
        if distance <= 4 {
            self.near[distance - 1] = self.building;
        }
    }

    fn faces(self, other: Self) -> u64 {
        (0..4).fold(0, |v, i| v | (self.near[i] & other.near[3 - i]))
    }
}

/// A lot straddling several chunks produces the same coverage samples in
/// each one. Keep the small rectangle they share. Level and wealth changes
/// reuse it, and a road or footprint edit creates a new one with the lot run.
#[derive(Debug, PartialEq, Clone)]
pub(crate) struct Stamp {
    origin: glam::IVec2,
    size: glam::IVec2,
    mask: Arc<[u8]>,
}

impl Ground {
    pub(crate) fn stamp(self, p: Parcel, reach: Reach) -> Option<Stamp> {
        let (reach, cover) = match self {
            Ground::Vacant => return None,
            Ground::Garden => (Reach::default(), MOWN),
            Ground::Paved => (reach, 255),
        };
        let tile = Outline::of(p, reach);
        let origin = ((tile.mid - tile.bounds) / CELL).floor().as_ivec2();
        let size = ((tile.mid + tile.bounds) / CELL).floor().as_ivec2() + 1 - origin;
        let mut mask = vec![0; (size.x * size.y) as usize];
        tile.fill(&mut mask, size.x as usize, origin.as_vec2() * CELL, cover);
        Some(Stamp {
            origin,
            size,
            mask: mask.into(),
        })
    }
}

impl Stamp {
    fn paint(&self, out: &mut [u8], start: glam::IVec2) -> bool {
        let offset = self.origin - start;
        let lo = offset.max(glam::IVec2::ZERO);
        let hi = (offset + self.size).min(glam::IVec2::splat(WIDE as i32));
        if hi.x <= lo.x || hi.y <= lo.y {
            return false;
        }
        let mut any = 0;
        let span = (hi.x - lo.x) as usize;
        for y in lo.y..hi.y {
            let src = ((y - offset.y) * self.size.x + lo.x - offset.x) as usize;
            let dst = y as usize * WIDE + lo.x as usize;
            for (target, &value) in out[dst..dst + span]
                .iter_mut()
                .zip(&self.mask[src..src + span])
            {
                *target = (*target).max(value);
                any |= value;
            }
        }
        any != 0
    }
}

struct Outline {
    mid: Vec2,
    bounds: Vec2,
    u: Vec2,
    half: Vec2,
    e: Vec2,
    strip: Vec2,
}

impl Outline {
    fn of(p: Parcel, reach: Reach) -> Self {
        // Finish just the strips laid by architecture::yard. Leave both
        // rear corners open until the neighbourhood pass in close().
        let [rear, left, right] = reach.yard;
        let seam = 0.45;
        let e = p.size * 0.5;
        let lo = vec2(-e.x - left - seam, -e.y - 2.4);
        let hi = vec2(e.x + right + seam, e.y + rear + seam);
        let strip = (lo + hi) * 0.5;
        let mid = p.locate(strip);
        let half = (hi - lo) * 0.5;
        let u = p.along();
        let bounds = u.abs() * half.x + u.perp().abs() * half.y + CELL * 1.5;
        Self {
            mid,
            bounds,
            u,
            half,
            e,
            strip,
        }
    }

    fn fill(self, cells: &mut [u8], width: usize, corner: Vec2, cover: u8) -> bool {
        let Self {
            mid,
            bounds,
            u,
            half,
            e,
            strip,
        } = self;
        let seam = 0.45;
        let signed = |q: Vec2| q.max(Vec2::ZERO).length() + q.max_element().min(0.);
        let first = ((mid - bounds - corner) / CELL).floor().max(Vec2::ZERO);
        let last = ((mid + bounds - corner) / CELL)
            .floor()
            .min(vec2(width as f32 - 1., (cells.len() / width) as f32 - 1.));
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
                let cell = &mut cells[z as usize * width + x as usize];
                *cell = (*cell).max(value.min(cover));
                any |= value > 0;
            }
        }
        any
    }
}

// Civic surfaces depend on the changing neighbourhood, so evaluate their
// coverage directly at the target instead of caching a residential tint.
fn stamp(cells: &mut [u8], corner: Vec2, p: Parcel, reach: Reach, cover: u8) -> bool {
    Outline::of(p, reach).fill(cells, WIDE, corner, cover)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::Brush;

    #[test]
    fn cached_masks_match_direct_paint_across_chunk_edges_and_lot_sizes() {
        for i in 0..650 {
            let offset = vec2(random(i * 3), random(i * 3 + 1)) * 184. - 92.;
            // Use exact chunk corners as the terrain does. Subtracting a
            // random offset from a rounded world position loses cell phase.
            let center = (vec2(random(i + 0xa9), random(i + 0x5fe)) * 38. - 19.).round() * CHUNK;
            let pos = center + offset;
            let p = Parcel {
                pos,
                front: pos - Vec2::Y * 20.,
                size: vec2(random(i + 0x339), random(i + 0xb11)) * 118. + 10.,
                yaw: random(i + 0xf34) * TAU,
            };
            for (ground, reach, cover) in [
                (Ground::Garden, Reach::default(), MOWN),
                (
                    Ground::Paved,
                    Reach {
                        yard: [REAR * random(i), SIDE * random(i + 2), SIDE * random(i + 1)],
                        ..Default::default()
                    },
                    255,
                ),
            ] {
                let cached = ground.stamp(p, reach).unwrap();
                for x in [-CHUNK, 0.] {
                    for y in [-CHUNK, 0.] {
                        let corner = center + vec2(x, y) - MARGIN as f32 * CELL;
                        let mut direct = [0u8; WIDE * WIDE];
                        let mut painted = direct;
                        let hit = stamp(&mut direct, corner, p, reach, cover);
                        let used = cached.paint(&mut painted, (corner / CELL).as_ivec2());
                        assert!(hit == used && direct == painted, "{i} {corner:?} {p:?}");
                    }
                }
            }
            assert!(Ground::Vacant.stamp(p, Reach::default()).is_none());
        }
    }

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
    fn only_the_exposed_elevation_takes_a_side_street() {
        use crate::{
            architecture::{Style, fit, settle},
            road::RoadKind,
        };
        let land = Land::generate(1764);
        for yaw in [0., 0.45, -1.03] {
            let along = Vec2::from_angle(yaw);
            let front = vec2(-138., 16.);
            let p = Parcel {
                front,
                pos: front + along.perp() * 20.65,
                size: vec2(25., 28.),
                yaw,
            };
            let mut lot = Lot::new(p, Zone::Commerce, 1, 56);
            lot.stage = 1;
            lot.wealth = 2;
            lot.age = 210;
            let mut row = City::empty(1764);
            row.roads.build(
                &[[front - 74. * along, front + 74. * along]],
                RoadKind::Street,
            );
            row.lots.push(lot);
            let original = survey(&row, &land);
            assert_eq!(original[0].side_streets, [false; 2]);
            for sign in [-1., 1.] {
                let mut corner = row.clone();
                let left = front + along * sign * 19.;
                corner
                    .roads
                    .build(&[[left, left + along.perp() * 76.]], RoadKind::Street);
                let reached = resurvey(&corner, &land, &row, &original);
                assert_eq!(reached, survey(&corner, &land));
                assert_eq!(reached[0].side_streets, [sign < 0., sign > 0.]);
                for zone in [Zone::Commerce, Zone::Housing] {
                    let mut lot = corner.lots[0].clone();
                    lot.zone = zone;
                    let mut parts = vec![];
                    fit(
                        &land,
                        &lot,
                        &mut parts,
                        Style::Heritage,
                        reached[0].side_streets,
                    );
                    settle(&land, p, &mut parts, 0);
                    let x =
                        |item: &Piece| p.local(vec2(item.data.origin[0], item.data.origin[2])).x;
                    if zone == Zone::Commerce {
                        let signs: Vec<_> = parts
                            .iter()
                            .filter(|part| part.data.scale[3] == 17.)
                            .collect();
                        assert_eq!(signs.len(), 2);
                        assert_eq!(signs[0].data.color, signs[1].data.color);
                        assert!(x(signs[1]) * sign > lot.plan().width * 0.5);
                        assert!(
                            (signs[1].data.origin[3] - yaw - sign * std::f32::consts::FRAC_PI_2)
                                .abs()
                                < 1e-5
                        );
                    } else {
                        let drive = parts
                            .iter()
                            .find(|p| p.data.scale[3] == 11.1 && p.data.scale[0] > 2.)
                            .unwrap();
                        assert!(x(drive) * sign < 0.);
                    }
                }
                assert_eq!(resurvey(&row, &land, &corner, &reached), original);
            }
        }
    }

    #[test]
    fn grass_and_playgrounds_keep_their_surface_between_paved_neighbours() {
        let land = Land::generate(1764);
        let mut scene = Scene::grow(&land);
        let city = City::empty(land.seed);
        scene.rebuild(&city, &land);
        let chunk = (COUNT + 1) * (COUNT / 2);
        let mut wide = [0; WIDE * WIDE];
        let mut cells = [0; PAVING * PAVING];
        let middle = PAVING / 2;
        let center = (middle + MARGIN) * (WIDE + 1);
        for column in [center - 1, center + 1] {
            wide[column] = 255;
        }
        for (surface, expected) in [(0, 255), (MOWN, MOWN), (LANDSCAPED, LANDSCAPED)] {
            wide[center] = surface;
            scene.close(chunk, &wide, &mut cells);
            assert_eq!(cells[middle * (PAVING + 1)], expected);
        }
        let center = chunk_center(chunk);
        for kind in [
            Service::School,
            Service::Sports,
            Service::College,
            Service::Garden,
            Service::Library,
        ] {
            let parcel = Parcel {
                pos: center,
                size: kind.footprint(),
                yaw: 0.,
                front: center - Vec2::Y * (6.3 + kind.footprint().y * 0.5),
            };
            assert!(leafy(&city, &Site { kind, parcel }, &scene.chunks));
        }
    }

    #[test]
    fn row_closure_matches_sight_lines_at_boundaries_and_across_town() {
        use crate::land::hash;
        let land = Land::generate(1764);
        let city = crate::play::starter(&land).unwrap();
        let mut scene = Scene::grow(&land);
        scene.rebuild(&city, &land);
        for n in [
            0,
            COUNT - 1,
            COUNT * (COUNT - 1),
            COUNT * COUNT - 1,
            (COUNT + 1) * (COUNT / 2),
            (COUNT + 1) * (COUNT / 2) - 1,
        ] {
            for s in 0..12u32 {
                let p = hash(s + n as u32);
                let c = chunk_center(n);
                scene.garden_stamp(
                    c + vec2((p % 301) as f32 - 150., ((p >> 9) % 301) as f32 - 150.),
                    vec2(31., 60.),
                    false,
                );
                let mut wide = [0u8; WIDE * WIDE];
                for (i, v) in wide.iter_mut().enumerate() {
                    let r = hash(i as u32 ^ p);
                    *v = if r % 24 < s { (r >> 24) as u8 } else { 0 };
                }
                let mut got = [0; PAVING * PAVING];
                let mut want = [0; PAVING * PAVING];
                scene.close(n, &wide, &mut got);
                scene.close_reference(n, &wide, &mut want);
                if let Some(i) = got.iter().zip(want).position(|(&a, b)| a != b) {
                    panic!("chunk {n} trial {s} cell {i}: {} vs {}", got[i], want[i]);
                }
            }
        }
    }

    #[test]
    fn dividing_a_frontage_leaves_the_same_ground_through_a_chunk_corner() {
        use crate::city::plots::GAP;
        // Unequal plots, a fraction of a cell out of phase with the grid.
        // A four-way chunk join sits in the middle of the frontage.
        for yaw in [0., 0.23, 0.78, 1.27, 1.96, -2.52] {
            let pos = vec2(1.43, -0.65);
            let whole = Parcel {
                pos,
                front: pos - Vec2::from_angle(yaw).perp() * 21.,
                size: vec2(48. - GAP, 28.),
                yaw,
            };
            let part = |offset: f32, width: f32| {
                let step = whole.along() * offset;
                Parcel {
                    pos: pos + step,
                    front: whole.front + step,
                    size: vec2(width - GAP, 28.),
                    yaw,
                }
            };
            for cover in [MOWN, LANDSCAPED, 255] {
                for dx in [-CHUNK, 0.] {
                    for dz in [-CHUNK, 0.] {
                        let corner = vec2(dx, dz) - CELL * MARGIN as f32;
                        let cast = |parcels: &[Parcel]| {
                            let mut mask = [0u8; WIDE * WIDE];
                            for &parcel in parcels {
                                assert!(stamp(&mut mask, corner, parcel, Reach::default(), cover));
                            }
                            mask.map(surface)
                        };
                        let a = cast(&[whole]);
                        let b = cast(&[part(-14., 20.), part(10., 28.)]);
                        assert!(a.iter().any(|&[_, tended]| tended == 255));
                        for (i, (first, second)) in a.iter().zip(b).enumerate() {
                            assert_eq!(
                                *first, second,
                                "cell {i} at {corner}, yaw {yaw}, cover {cover}"
                            );
                        }
                    }
                }
            }
        }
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
            ..Default::default()
        };
        assert!(stamp(&mut cells, corner, plot, reach, LANDSCAPED));
        assert_eq!(cells[center + 9 * WIDE], LANDSCAPED);
        assert!(cells.iter().all(|&n| n <= 128));
        assert!(stamp(&mut cells, corner, plot, reach, 255));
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
    fn a_whole_neighbourhood_and_its_undo_match_a_citywide_survey() {
        use crate::{
            land::DEFAULT_SEED,
            play::Start,
            road::{self, Block, RoadKind},
        };
        let land = Land::generate(DEFAULT_SEED);
        let before = Start::Valley.build(&land).unwrap();
        let a = vec2(-2432., -768.);
        let b = a + vec2(512., 384.);
        let street = RoadKind::Street;
        let mut streets = before.clone();
        let (lines, _) = road::blocks(a, b, Vec2::X, Block::Medium.size(street));
        streets.road(&land, &lines, street).unwrap();
        let mut homes = streets.clone();
        homes.zone(&land, Brush { a, b }, Zone::Housing, 3).unwrap();
        assert!(homes.lots.len() > before.lots.len() + 48);
        let mut current = survey(&before, &land);
        for pair in [&before, &streets, &homes, &streets, &before].windows(2) {
            let next = resurvey(pair[1], &land, pair[0], &current);
            assert!(next == survey(pair[1], &land));
            current = next;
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
