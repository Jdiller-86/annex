//! One lot layout for the whole city. Every street side is divided the same
//! way whatever the player drags across it, so the plots drawn on the ground
//! are exactly the plots which a click, a brush or a rectangle will zone.
use super::{zoning::Cells, *};
use crate::{
    land::{COUNT, HALF},
    road::Edge,
};
use std::collections::HashMap;

/// Space between the pavement and the front of a lot.
pub(crate) const SETBACK: f32 = 1.65;
/// Ground left clear beside a crossing street. It fits an avenue, so that a
/// side street can still be widened after its corner lots have been zoned.
pub(crate) const CORNER: f32 = 9.35;
/// Lots stand this far apart. Half of it belongs to each neighbour.
pub(crate) const GAP: f32 = 0.65;
/// How far around the visible plots streets and lots can affect the layout.
const CONTEXT: f32 = 200.;
/// Below this a bend counts as straight and lots continue past the node.
const STRAIGHT: f32 = 0.02;
/// Up to this turn two street sides share the corner along its bisector.
const BEND: f32 = 1.2;

/// Frontage and depth of a lot.
pub(crate) fn module(farm: bool) -> Vec2 {
    if farm { vec2(64., 67.) } else { vec2(24., 28.) }
}

/// Frontages which owners look for, with how many want each of them. Small
/// homes stand close together beside a few large ones, and denser zones
/// gather enough street front for an apartment house, a tower or a works.
fn frontages(zone: Zone, density: u8) -> &'static [(f32, u32)] {
    match (zone, density) {
        (Zone::Farm, _) => &[],
        (Zone::Housing, 0 | 1) => &[(13.6, 2), (15.4, 4), (17.4, 3), (21., 2), (27.5, 1)],
        (Zone::Housing, 2) => &[(16., 2), (20., 3), (24., 3), (32., 2)],
        (Zone::Housing, _) => &[(24., 3), (30., 3), (38., 2)],
        (Zone::Commerce | Zone::Office, 0 | 1) => &[(16., 3), (20., 2), (24., 2), (33., 1)],
        (Zone::Commerce | Zone::Office, 2) => &[(20., 2), (26., 3), (34., 2)],
        (Zone::Commerce | Zone::Office, _) => &[(24., 2), (30., 3), (39., 2)],
        (Zone::Industry, _) => &[(24., 2), (31., 3), (42., 2)],
    }
}

/// The narrowest front which a new building of this kind looks for.
pub(crate) fn least(zone: Zone, density: u8) -> f32 {
    frontages(zone, density).first().map_or(0., |f| f.0)
}

/// An instruction for new detached homes. Once zoned, the parcel itself
/// records the choice, so changing brushes never moves existing boundaries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Frontage {
    #[default]
    Mixed,
    Narrow,
    Wide,
}

impl Frontage {
    fn widths(self, length: f32, key: u32) -> Vec<f32> {
        let (aim, min, max) = match self {
            Self::Narrow => (14.2_f32, 12.2_f32, 18.7_f32),
            Self::Wide => (29., 20.5, 34.),
            Self::Mixed => unreachable!(),
        };
        // Fit whole addresses. A lone short corner takes whatever is left.
        let n = (length / aim)
            .round()
            .max((length / max).ceil())
            .min((length / min).floor())
            .max(1.) as usize;
        let step = length / n as f32;
        let wiggle = (0.48 * (step - min).min(max - step)).clamp(0., 2.8);
        // Jitter only interior boundaries, keeping the kerb length exact.
        let mut previous = 0.;
        (1..=n)
            .map(|i| {
                let edge = if i == n {
                    length
                } else {
                    let noise = (hash(key ^ (i as u32 * 7919)) % 1024) as f32 / 511.5 - 1.;
                    i as f32 * step + wiggle * noise
                };
                let width = edge - previous;
                previous = edge;
                width
            })
            .collect()
    }
}

/// Share the street front of neighbouring plots among buildings of different
/// widths. The grid only says where a street can be built on.
pub(crate) fn subdivide(plots: Vec<Parcel>, zone: Zone, density: u8, seed: u32) -> Vec<Parcel> {
    subdivide_for(plots, zone, density, seed, Frontage::Mixed)
}

pub(crate) fn subdivide_for(
    plots: Vec<Parcel>,
    zone: Zone,
    density: u8,
    seed: u32,
    frontage: Frontage,
) -> Vec<Parcel> {
    let choices = frontages(zone, density);
    if choices.is_empty() {
        return plots;
    }
    let mut out = Vec::with_capacity(plots.len());
    for run in runs(plots) {
        let first = run[0];
        // Recover the street tangent from the original setback. Rebuilding
        // a westbound tangent from sin(π) displaces the last frontage of a
        // long straight run by several ULPs, even inside reserved road space.
        let tangent = (first.front - first.pos).perp();
        let u = if tangent.x == 0. || tangent.y == 0. {
            tangent.try_normalize().unwrap_or_else(|| first.along())
        } else {
            first.along()
        };
        let length: f32 = run.iter().map(|p| p.size.x + GAP).sum();
        let start = -(first.size.x + GAP) * 0.5;
        let key = hash(
            seed ^ pair(
                (first.pos.x / 3.).round() as i32,
                (first.pos.y / 3.).round() as i32,
            ),
        );
        let widths = if zone == Zone::Housing && density == 1 && frontage != Frontage::Mixed {
            frontage.widths(length, key)
        } else {
            mixed_widths(choices, length, key)
        };
        if widths.is_empty() {
            out.extend(run);
            continue;
        }
        let fit = length / widths.iter().sum::<f32>();
        let mut at = start;
        for width in widths {
            let width = width * fit;
            let shift = u * (at + width * 0.5);
            at += width;
            out.push(Parcel {
                pos: first.pos + shift,
                front: first.front + shift,
                size: vec2(width - GAP, first.size.y),
                yaw: first.yaw,
            });
        }
    }
    out
}

fn mixed_widths(choices: &[(f32, u32)], mut left: f32, key: u32) -> Vec<f32> {
    let smallest = choices[0].0;
    let largest = choices[choices.len() - 1].0;
    let total: u32 = choices.iter().map(|c| c.1).sum();
    let mut widths = Vec::new();
    while left >= smallest * 0.9 {
        let mut pick = hash(key ^ (widths.len() as u32 * 7919)) % total;
        let mut width = smallest;
        for &(w, share) in choices {
            if pick < share {
                width = w;
                break;
            }
            pick -= share;
        }
        // Never leave a strip which is too narrow for a neighbour.
        if left - width < smallest * 0.9 {
            width = if left <= largest * 1.15 {
                left
            } else {
                left * 0.5
            };
        }
        widths.push(width);
        left -= width;
    }
    widths
}

/// Plots which follow each other along one street front.
fn runs(plots: Vec<Parcel>) -> Vec<Vec<Parcel>> {
    const CELL: f32 = 6.;
    let cell = |p: Vec2| {
        let c = (p / CELL).floor();
        (c.x as i32, c.y as i32)
    };
    let mut index: HashMap<(i32, i32), Vec<usize>> = HashMap::with_capacity(plots.len());
    for (i, p) in plots.iter().enumerate() {
        index.entry(cell(p.pos)).or_default().push(i);
    }
    let mut taken = vec![false; plots.len()];
    let beside = |p: Parcel, side: f32, taken: &[bool]| {
        // Plots of one row differ little in width.
        [p.size.x, 24. - GAP].into_iter().find_map(|width| {
            let step = (p.size.x + width) * 0.5 + GAP;
            let (x, z) = cell(p.pos + p.along() * (step * side));
            (-1..=1)
                .flat_map(|i| (-1..=1).map(move |j| (x + i, z + j)))
                .filter_map(|c| index.get(&c))
                .flatten()
                .copied()
                .find(|&i| !taken[i] && joined(p, plots[i], side))
        })
    };
    let mut out = Vec::new();
    for i in 0..plots.len() {
        if taken[i] {
            continue;
        }
        taken[i] = true;
        let mut run = std::collections::VecDeque::from([plots[i]]);
        while let Some(j) = beside(run[run.len() - 1], 1., &taken) {
            taken[j] = true;
            run.push_back(plots[j]);
        }
        while let Some(j) = beside(run[0], -1., &taken) {
            taken[j] = true;
            run.push_front(plots[j]);
        }
        out.push(run.into());
    }
    out
}

/// Whether one parcel continues another to the right (1) or the left (-1).
pub(crate) fn joined(a: Parcel, b: Parcel, side: f32) -> bool {
    let step = (a.size.x + b.size.x) * 0.5 + GAP;
    (a.yaw - b.yaw).abs() < 0.002
        && (a.size.y - b.size.y).abs() < 0.1
        && (a.pos + a.along() * (step * side)).distance_squared(b.pos) < 0.12 * 0.12
}

/// A vacant place for one lot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    pub parcel: Parcel,
    /// Plots with the same number surround one block of streets. Along an
    /// open road it is one side of the road between two junctions.
    pub block: u32,
}

/// One side of a straight run of road, seen with the lots on its left.
struct Face {
    a: Vec2,
    along: Vec2,
    length: f32,
    half: f32,
    /// First directed edge, two for each edge of the network.
    start: usize,
    /// Edges of the run, and the gentle bends at its ends.
    edges: Vec<usize>,
    skip: [usize; 2],
    trim: [f32; 2],
}

/// Edges at every node which the survey can reach.
struct Arms<'a> {
    roads: &'a Roads,
    list: Vec<(usize, usize)>,
}

impl Arms<'_> {
    fn at(&self, node: usize) -> impl Iterator<Item = usize> + '_ {
        let first = self.list.partition_point(|&(n, _)| n < node);
        self.list[first..]
            .iter()
            .take_while(move |&&(n, _)| n == node)
            .map(|&(_, e)| e)
    }
    fn ends(&self, half: usize) -> (usize, usize) {
        let e = self.roads.edges[half / 2];
        if half.is_multiple_of(2) {
            (e.a, e.b)
        } else {
            (e.b, e.a)
        }
    }
    fn direction(&self, half: usize) -> Vec2 {
        let (a, b) = self.ends(half);
        (self.roads.nodes[b] - self.roads.nodes[a]).normalize_or_zero()
    }
    /// The road met first when turning to one side at the end of this one.
    /// `side` is 1 for the left and −1 for the right. The angle is positive
    /// when the road bends toward that side.
    fn turn(&self, half: usize, side: f32) -> Option<(usize, f32)> {
        let (_, node) = self.ends(half);
        let u = self.direction(half);
        let mut best: Option<(usize, f32)> = None;
        for e in self.at(node).filter(|&e| e != half / 2) {
            let next = e * 2 + usize::from(self.roads.edges[e].a != node);
            let w = self.direction(next);
            let angle = u.perp_dot(w).atan2(u.dot(w)) * side;
            if best.is_none_or(|(_, a)| angle > a) {
                best = Some((next, angle));
            }
        }
        best
    }
}

/// Part of a face covered by an oriented rectangle, in metres along it.
fn shadow(corners: [Vec2; 4], face: &Face, depth: f32) -> Option<[f32; 2]> {
    let (near, far) = (face.half + SETBACK + 0.1, face.half + SETBACK + depth - 0.1);
    let local = corners.map(|p| {
        let p = p - face.a;
        vec2(p.dot(face.along), p.dot(face.along.perp()))
    });
    let mut span = [f32::INFINITY, -f32::INFINITY];
    let mut include = |t: f32| {
        span[0] = span[0].min(t);
        span[1] = span[1].max(t);
    };
    for i in 0..4 {
        let (p, q) = (local[i], local[(i + 1) % 4]);
        if (near..=far).contains(&p.y) {
            include(p.x);
        }
        for level in [near, far] {
            if (p.y - level) * (q.y - level) < 0. {
                include(p.x + (q.x - p.x) * (level - p.y) / (q.y - p.y));
            }
        }
    }
    (span[0] < span[1]).then_some(span)
}

fn strip(a: Vec2, b: Vec2, half: f32, ends: [f32; 2]) -> [Vec2; 4] {
    let u = (b - a).normalize_or_zero();
    let side = u.perp() * half;
    let (a, b) = (a - u * ends[0], b + u * ends[1]);
    [a - side, b - side, b + side, a + side]
}

/// Lot corners including its share of the gap to each neighbour.
fn claim(p: Parcel) -> [Vec2; 4] {
    Parcel {
        size: p.size + vec2(GAP, 0.),
        ..p
    }
    .corners()
}

#[derive(Clone, Copy)]
enum Obstacle {
    Road(usize),
    Parcel(Parcel),
}

impl City {
    /// Every vacant lot between two corners of the map, in a stable order.
    pub fn plots(&self, land: &Land, low: Vec2, high: Vec2, farm: bool) -> Vec<Plot> {
        let module = module(farm);
        let (low, high) = (low.min(high), low.max(high));
        let pad = CONTEXT + module.y;
        let bounds = [low - pad, high + pad];
        let hits = |lo: Vec2, hi: Vec2| {
            (lo - bounds[1]).max_element() <= 0. && (bounds[0] - hi).max_element() <= 0.
        };
        let roads = &self.roads;
        let mut node = vec![false; roads.nodes.len()];
        let mut near = Vec::new();
        for (i, &e) in roads.edges.iter().enumerate() {
            let [a, b] = roads.ends(e);
            if hits(a.min(b), a.max(b)) {
                near.push(i);
                node[e.a] = true;
                node[e.b] = true;
            }
        }
        if near.is_empty() {
            return Vec::new();
        }
        // Junctions at the rim need all their arms to find the next corner.
        let mut list = Vec::with_capacity(near.len() * 2 + 16);
        for (i, e) in roads.edges.iter().enumerate() {
            for id in [e.a, e.b] {
                if node[id] {
                    list.push((id, i));
                }
            }
        }
        list.sort_unstable();
        let arms = Arms { roads, list };
        let degree = |id: usize| arms.at(id).count();

        let mut faces = self.faces(&arms, &near, module.y);
        // Long sides choose first. On an ordinary block the short sides then
        // find no room, and the lots of both long sides meet back to back.
        faces.sort_by_key(|f| (-((f.length / 4.).round() as i32), -(f.half as i32), f.start));

        let room = |v: Vec2| v.clamp(Vec2::splat(-HALF), Vec2::splat(HALF));
        let mut index = Cells::new(room(bounds[0]), room(bounds[1]), near.len() * 4);
        let mut last = usize::MAX;
        let mut obstacles: Vec<usize> = arms.list.iter().map(|&(_, e)| e).collect();
        obstacles.sort_unstable();
        for i in obstacles {
            if std::mem::replace(&mut last, i) == i {
                continue;
            }
            let [a, b] = roads.ends(roads.edges[i]);
            index.insert(a.min(b) - 18., a.max(b) + 18., Obstacle::Road(i));
        }
        let claimed = |index: &mut Cells<Obstacle>, p: Parcel| {
            let r = Vec2::splat(p.size.length() * 0.5 + GAP);
            index.insert(p.pos - r, p.pos + r, Obstacle::Parcel(p));
        };
        for p in self
            .lots
            .iter()
            .map(|l| l.parcel)
            .chain(self.sites.iter().map(|s| s.parcel))
        {
            let r = Vec2::splat(p.size.length() * 0.5);
            if hits(p.pos - r, p.pos + r) {
                claimed(&mut index, p);
            }
        }

        let mut plots = Vec::new();
        let mut blocked: Vec<[f32; 2]> = Vec::new();
        let mut blocks = HashMap::new();
        for face in &faces {
            let far = face.half + SETBACK + module.y;
            let end = face.a + face.along * face.length;
            let rear = face.along.perp() * far;
            let lo = face.a.min(end).min(face.a + rear).min(end + rear);
            let hi = face.a.max(end).max(face.a + rear).max(end + rear);
            if !hits(lo, hi) {
                continue;
            }
            blocked.clear();
            blocked.push([f32::NEG_INFINITY, face.trim[0]]);
            blocked.push([face.length - face.trim[1], f32::INFINITY]);
            index.visit(lo, hi, |item| {
                let corners = match item {
                    Obstacle::Parcel(p) => claim(p),
                    Obstacle::Road(i) => {
                        if face.edges.contains(&i) || face.skip.contains(&i) {
                            return;
                        }
                        let e = roads.edges[i];
                        let [a, b] = roads.ends(e);
                        let half = e.kind.width() * 0.5;
                        let parallel = (b - a).normalize_or_zero().dot(face.along).abs() > 0.8;
                        let margin = if parallel {
                            half + 0.6
                        } else {
                            (half + 3.).max(CORNER)
                        };
                        let ends = [e.a, e.b].map(|id| {
                            if e.kind == RoadKind::Street && degree(id) == 1 {
                                TURN_RADIUS + 0.5
                            } else {
                                0.
                            }
                        });
                        strip(a, b, margin, ends)
                    }
                };
                blocked.extend(shadow(corners, face, module.y));
            });
            blocked.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
            let first = plots.len();
            let mut from = f32::NEG_INFINITY;
            for &[start, stop] in &blocked {
                if start - from >= module.x - 0.3 {
                    let run = start - from;
                    let count = ((run + 0.3) / module.x).floor().max(1.);
                    let width = (run / count).min(module.x * 1.5);
                    let lead = from + (run - width * count) * 0.5;
                    for i in 0..count as usize {
                        let front = face.a + face.along * (lead + (i as f32 + 0.5) * width);
                        let parcel = Parcel {
                            pos: front + face.along.perp() * (face.half + SETBACK + module.y * 0.5),
                            front,
                            size: vec2(width - GAP, module.y),
                            yaw: face.along.to_angle(),
                        };
                        let clear = std::cell::Cell::new(true);
                        let r = Vec2::splat(module.length() * 0.6);
                        index.visit(front - r, front + r, |item| {
                            if let Obstacle::Road(i) = item {
                                let e = roads.edges[i];
                                let [a, b] = roads.ends(e);
                                if parcel.touches(a, b, e.kind.width() * 0.5 + 0.1) {
                                    clear.set(false);
                                }
                            }
                        });
                        if clear.get() && parcel.buildable(land) {
                            plots.push(Plot {
                                parcel,
                                block: *blocks
                                    .entry(face.start)
                                    .or_insert_with(|| block(&arms, face.start)),
                            });
                        }
                    }
                }
                from = from.max(stop);
            }
            for plot in &plots[first..] {
                claimed(&mut index, plot.parcel);
            }
        }
        plots.retain(|p| {
            (low - p.parcel.pos).max_element() <= 0. && (p.parcel.pos - high).max_element() <= 0.
        });
        plots
    }

    /// Both sides of every road that can have lots. A junction interrupts
    /// both of them, so that a side street can later continue across.
    fn faces(&self, arms: &Arms, near: &[usize], depth: f32) -> Vec<Face> {
        let roads = &self.roads;
        let open = |e: usize| roads.edges[e].frontage();
        let mut next = HashMap::new();
        let mut linked = std::collections::HashSet::new();
        for &e in near.iter().filter(|&&e| open(e)) {
            for half in [e * 2, e * 2 + 1] {
                if let Some((to, angle)) = arms.turn(half, 1.)
                    && angle.abs() < STRAIGHT
                    && open(to / 2)
                    && roads.edges[to / 2].kind == roads.edges[e].kind
                    && near.binary_search(&(to / 2)).is_ok()
                    && arms.at(arms.ends(half).1).count() == 2
                {
                    next.insert(half, to);
                }
            }
        }
        let mut faces = Vec::new();
        let mut run = |start: usize, linked: &mut std::collections::HashSet<usize>| {
            let (first, _) = arms.ends(start);
            let a = roads.nodes[first];
            let mut edges = vec![start / 2];
            let mut last = start;
            let mut nodes = vec![roads.nodes[arms.ends(start).1]];
            // Many tiny turns still make a bend. Break the run before its
            // middle leaves the line which the lots will stand on.
            while let Some(&to) = next.get(&last) {
                let b = roads.nodes[arms.ends(to).1];
                if edges.contains(&(to / 2)) || nodes.iter().any(|&p| distance(p, a, b) > 0.12) {
                    break;
                }
                linked.insert(to);
                nodes.push(b);
                edges.push(to / 2);
                last = to;
            }
            let b = roads.nodes[arms.ends(last).1];
            let half = roads.edges[start / 2].kind.width() * 0.5;
            let mut skip = [usize::MAX; 2];
            let mut trim = [0.; 2];
            // The left of this side is the right of the way back.
            for (i, turn) in [arms.turn(start ^ 1, -1.), arms.turn(last, 1.)]
                .into_iter()
                .enumerate()
            {
                let node = if i == 0 { first } else { arms.ends(last).1 };
                if turn.is_some() && arms.at(node).count() > 2 {
                    trim[i] = CORNER;
                }
                match turn {
                    None => trim[i] = CORNER,
                    Some((to, angle)) if angle.abs() < BEND && open(to / 2) => {
                        skip[i] = to / 2;
                        let corner = (half + SETBACK + depth) * (angle.max(0.) * 0.5).tan();
                        trim[i] = corner.max(trim[i]);
                    }
                    // Leave the outside of a corner open to a longer street.
                    Some((_, angle)) if angle < 0. => trim[i] = CORNER,
                    _ => {}
                }
            }
            faces.push(Face {
                a,
                along: (b - a).normalize_or_zero(),
                length: a.distance(b),
                half,
                start,
                edges,
                skip,
                trim,
            });
        };
        let targets: std::collections::HashSet<_> = next.values().copied().collect();
        let halves = || {
            near.iter()
                .filter(|&&e| open(e))
                .flat_map(|&e| [e * 2, e * 2 + 1])
        };
        for half in halves().filter(|h| !targets.contains(h)) {
            linked.insert(half);
            run(half, &mut linked);
        }
        // A run broken in the middle leaves its second half without a start.
        for half in halves() {
            if linked.insert(half) {
                run(half, &mut linked);
            }
        }
        faces
    }

    /// Slide a facility along its street to a tidy place: against its
    /// neighbour or the corner when close to one, else in steps of the grid.
    pub(crate) fn settle(&self, cursor: Vec2, kind: Service) -> Option<Vec2> {
        self.snap_site(cursor, kind, None)
    }
    pub(crate) fn snap_site(
        &self,
        cursor: Vec2,
        kind: Service,
        moving: Option<usize>,
    ) -> Option<Vec2> {
        let (id, _) = self.roads.closest(cursor, 88.)?;
        let edge = self.roads.edges[id];
        if !edge.frontage() {
            return None;
        }
        let size = kind.footprint();
        let [mut a, mut b] = self.roads.ends(edge);
        if (cursor - a).dot((b - a).perp()) < 0. {
            (a, b) = (b, a);
        }
        let along = (b - a).normalize();
        let half = edge.kind.width() * 0.5;
        let face = Face {
            a,
            along,
            length: a.distance(b),
            // Facilities stand a little closer to the road than lots.
            half: half - 0.35,
            start: id * 2,
            edges: vec![id],
            skip: [usize::MAX; 2],
            trim: [0.; 2],
        };
        let near = |p: Vec2| p.distance_squared(cursor) < 260. * 260.;
        let mut blocked = vec![];
        for (node, end) in [(edge.a, 0.), (edge.b, face.length)] {
            let at = if self.roads.nodes[node].distance_squared(a) < 0.01 {
                0.
            } else {
                end.max(face.length)
            };
            if self.dead_end(id, node) {
                blocked.push(if at == 0. {
                    [f32::NEG_INFINITY, 0.]
                } else {
                    [face.length, f32::INFINITY]
                });
            }
        }
        for (i, &e) in self.roads.edges.iter().enumerate() {
            let [c, d] = self.roads.ends(e);
            if i == id || distance(cursor, c, d) > 160. {
                continue;
            }
            let u = (d - c).normalize_or_zero();
            let beside = |p: Vec2| (p - a).dot(along.perp()).abs() < 0.5;
            if u.dot(along).abs() > 0.999 && beside(c) && beside(d) {
                continue;
            }
            let ends = [e.a, e.b].map(|node| {
                if e.kind == RoadKind::Street && self.dead_end(i, node) {
                    TURN_RADIUS
                } else {
                    0.
                }
            });
            let strip = strip(c, d, e.kind.width() * 0.5 + 1.3, ends);
            blocked.extend(shadow(strip, &face, size.y));
        }
        let lots = self.lots.iter().filter(|l| l.stage > 0).map(|l| l.parcel);
        for p in lots.chain(
            self.sites
                .iter()
                .enumerate()
                .filter(|(i, _)| Some(*i) != moving)
                .map(|(_, s)| s.parcel),
        ) {
            if near(p.pos) {
                blocked.extend(shadow(claim(p), &face, size.y));
            }
        }
        blocked.push([f32::INFINITY; 2]);
        blocked.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        let wanted = (cursor - a).dot(along);
        let mut from = f32::NEG_INFINITY;
        let mut best: Option<f32> = None;
        for [start, stop] in blocked {
            let (lo, hi) = (from + size.x * 0.5 + 0.35, start - size.x * 0.5 - 0.35);
            if lo <= hi {
                let c = wanted.clamp(lo, hi);
                let at = if c - lo < 5. {
                    lo
                } else if hi - c < 5. {
                    hi
                } else {
                    let anchor = if lo.is_finite() { lo } else { 0. };
                    (anchor + ((c - anchor) / 8.).round() * 8.).clamp(lo, hi)
                };
                if best.is_none_or(|b| (at - wanted).abs() < (b - wanted).abs()) {
                    best = Some(at);
                }
            }
            from = from.max(stop);
        }
        let at = best.filter(|at| (at - wanted).abs() < 30.)?;
        Some(a + along * at + along.perp() * (half + 2.))
    }

    /// The part of the city around an area, to try out a road on.
    pub(crate) fn around(&self, low: Vec2, high: Vec2, pad: f32) -> Self {
        let near = |lo: Vec2, hi: Vec2| {
            (lo - high).max_element() <= pad && (low - hi).max_element() <= pad
        };
        let mut part = Self::empty(self.seed);
        let mut ids = HashMap::new();
        for &e in &self.roads.edges {
            let [a, b] = self.roads.ends(e);
            if !near(a.min(b), a.max(b)) {
                continue;
            }
            let [a, b] = [e.a, e.b].map(|id| {
                *ids.entry(id).or_insert_with(|| {
                    part.roads.nodes.push(self.roads.nodes[id]);
                    part.roads.nodes.len() - 1
                })
            });
            part.roads.edges.push(Edge { a, b, ..e });
        }
        // Empty plots give way to a road, so they do not limit the trial.
        part.lots = self
            .lots
            .iter()
            .filter(|l| l.stage > 0 && near(l.parcel.pos, l.parcel.pos))
            .cloned()
            .collect();
        part.sites = self
            .sites
            .iter()
            .filter(|s| near(s.parcel.pos, s.parcel.pos))
            .cloned()
            .collect();
        part
    }

    /// Remove the zoning of empty plots.
    pub(crate) fn unzone(&mut self, mut ids: Vec<usize>) -> usize {
        ids.sort_unstable();
        ids.dedup();
        for &id in ids.iter().rev() {
            self.lots.swap_remove(id);
        }
        ids.len()
    }

    /// Zone the lots and plots of a plan.
    pub fn assign(&mut self, plan: ZonePlan, zone: Zone, density: u8) -> usize {
        let density = density.clamp(1, 3);
        let count = plan.len();
        for id in plan.changes {
            let lot = &mut self.lots[id];
            if lot.zone != zone {
                lot.stage = 0;
                lot.age = 0;
                lot.occupied = 0;
                lot.wealth = 1;
            }
            lot.zone = zone;
            lot.density = density;
            lot.stage = lot.stage.min(density);
            lot.occupied = lot.occupied.min(lot.capacity());
        }
        self.lots.extend(
            plan.new
                .into_iter()
                .map(|p| Lot::new(p, zone, density, self.seed)),
        );
        count
    }

    /// Roads near an area, for quick questions about access.
    pub(crate) fn access(&self, low: Vec2, high: Vec2) -> impl Fn(Vec2) -> bool + '_ {
        let mut index = Cells::new(low - 2., high + 2., COUNT);
        for (i, &e) in self.roads.edges.iter().enumerate() {
            let [a, b] = self.roads.ends(e);
            if e.frontage()
                && (a.min(b) - high).max_element() <= 2.
                && (low - a.max(b)).max_element() <= 2.
            {
                index.insert(a.min(b) - 1., a.max(b) + 1., i);
            }
        }
        move |front| {
            index.any(front, front, |i| {
                let [a, b] = self.roads.ends(self.roads.edges[i]);
                distance(front, a, b) <= 1.
            })
        }
    }
}

/// Follow the kerb around a block. Streets that never close, and the open
/// land around a whole town, keep each side of the road to itself.
fn block(arms: &Arms, start: usize) -> u32 {
    let mut half = start;
    let mut lowest = start;
    let mut area = 0.;
    for _ in 0..96 {
        let (a, b) = arms.ends(half);
        area += arms.roads.nodes[a].perp_dot(arms.roads.nodes[b]);
        half = arms.turn(half, 1.).map_or(half ^ 1, |(next, _)| next);
        if half == start {
            return if area > 0. {
                lowest as u32
            } else {
                start as u32 | 1 << 31
            };
        }
        lowest = lowest.min(half);
    }
    start as u32 | 1 << 31
}
