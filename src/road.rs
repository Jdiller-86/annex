//! Street strokes split at crossings. Interchanges own their internal
//! connections and meet ordinary roads at the ends of their approaches.
pub(crate) mod interchange;
use crate::land::{Land, inside};
use crate::spatial::Buckets;
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub(crate) const JOIN: f32 = 0.4;
pub(crate) const TURN_RADIUS: f32 = 8.5;
/// Squares of the building grid.
pub(crate) const GRID: f32 = 8.;
const ALIGN: f32 = 0.08;
const OVERLAP: &str = "Roads overlap. Snap to the existing road or leave more room.";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RoadKind {
    #[default]
    Street,
    Avenue,
    Highway,
}
impl RoadKind {
    pub fn width(self) -> f32 {
        match self {
            Self::Street => 10.,
            Self::Avenue => 18.,
            Self::Highway => 26.,
        }
    }
    pub fn cost(self) -> f32 {
        match self {
            Self::Street => 5.,
            Self::Avenue => 12.,
            Self::Highway => 23.,
        }
    }
    pub fn upkeep(self, metres: f32) -> f32 {
        metres * self.cost() * 0.0036
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Street => "Street",
            Self::Avenue => "Avenue",
            Self::Highway => "Highway",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Stroke {
    #[default]
    Line,
    Curve,
    Blocks,
}

/// City blocks sized so that lots meet back to back and side to side.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Block {
    Short,
    #[default]
    Medium,
    Long,
    Farm,
}
pub const BLOCKS: [Block; 4] = [Block::Short, Block::Medium, Block::Long, Block::Farm];
impl Block {
    pub fn name(self) -> &'static str {
        ["Short", "Medium", "Long", "Farm"][self as usize]
    }
    /// Lots along each of the two long sides.
    pub fn lots(self) -> usize {
        [3, 4, 7, 3][self as usize]
    }
    /// Distance between street centres. Avenues take 8 m more.
    pub fn size(self, kind: RoadKind) -> Vec2 {
        let size = [
            vec2(96., 72.),
            vec2(128., 72.),
            vec2(192., 72.),
            vec2(216., 152.),
        ][self as usize];
        size + (kind.width() - RoadKind::Street.width()).max(0.)
    }
}

/// Whole blocks from a corner toward the cursor. The streets keep an exact
/// spacing, so every block has room for two full rows of lots.
pub fn blocks(a: Vec2, p: Vec2, axis: Vec2, size: Vec2) -> (Vec<[Vec2; 2]>, [usize; 2]) {
    let drag = vec2((p - a).dot(axis), (p - a).dot(axis.perp()));
    let count = (drag.abs() / size)
        .round()
        .clamp(Vec2::ONE, Vec2::splat(64.));
    let reach = count * size;
    let sign = vec2(1f32.copysign(drag.x), 1f32.copysign(drag.y));
    // Start from the same corner whichever way the player drags.
    let low = (reach * sign).min(Vec2::ZERO);
    let at = |x: f32, y: f32| a + axis * (low.x + x) + axis.perp() * (low.y + y);
    let [nx, nz] = [count.x as usize, count.y as usize];
    let mut lines = Vec::with_capacity(nx + nz + 2);
    for j in 0..=nz {
        let y = j as f32 * size.y;
        lines.push([at(0., y), at(reach.x, y)]);
    }
    for j in 0..=nx {
        let x = j as f32 * size.x;
        lines.push([at(x, 0.), at(x, reach.y)]);
    }
    (lines, [nx, nz])
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub kind: RoadKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub junction: Option<interchange::Member>,
}

impl Edge {
    pub fn frontage(self) -> bool {
        self.kind != RoadKind::Highway && self.junction.is_none()
    }

    pub fn part(self) -> Option<interchange::Part> {
        self.junction.map(|member| member.part)
    }
}

#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Roads {
    pub nodes: Vec<Vec2>,
    pub edges: Vec<Edge>,
}

// A crossing can snap onto two nearby junctions already linked by a short
// street. Membership is undirected. Drawing and simulation still iterate
// the ordered edge list, never the hash table.
struct BuildIndex {
    nodes: Buckets<usize>,
    links: HashSet<(usize, usize)>,
}

fn link(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

pub fn project(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let v = b - a;
    a + v * ((p - a).dot(v) / v.length_squared().max(0.001)).clamp(0., 1.)
}

pub fn distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    project(p, a, b).distance(p)
}

/// Sample from the region centre outward. This keeps shore endpoints and
/// the rounding of a drawn bend consistent on a reverse drag.
pub(crate) fn outward([a, b]: [Vec2; 2]) -> [Vec2; 2] {
    if (a.length_squared(), a.x, a.y) > (b.length_squared(), b.x, b.y) {
        [b, a]
    } else {
        [a, b]
    }
}

/// A bend is the handle of a quadratic Bézier, set by the third cursor position.
pub fn paths(a: Vec2, b: Vec2, stroke: Stroke, bend: Option<Vec2>) -> Vec<[Vec2; 2]> {
    if !a.is_finite() || !b.is_finite() || a.distance_squared(b) < 16. {
        return Vec::new();
    }
    match stroke {
        Stroke::Line => vec![[a, b]],
        Stroke::Curve => {
            let c = bend.unwrap_or((a + b) * 0.5 + (b - a).perp() * 0.32);
            if !c.is_finite() {
                return Vec::new();
            }
            // A handle on the chord gives a straight street. Beyond an end it
            // would double back over itself and charge for a phantom spur.
            if (c - a).perp_dot((b - a).normalize()).abs() < ALIGN {
                return if (c - a).dot(c - b) > 0. {
                    Vec::new()
                } else {
                    vec![[a, b]]
                };
            }
            // On a hairpin the quadratic has its smallest radius where
            // its half-tangent lerps closest to zero. Below half a street
            // width even the narrowest road folds back through its kerb.
            let u = c - a;
            let v = b - c;
            if u.dot(v) < 0. {
                let tangent = project(Vec2::ZERO, u, v);
                if 2. * tangent.length_squared() < RoadKind::Street.width() * 0.5 * u.distance(v) {
                    return Vec::new();
                }
            }
            let count = (((a.distance(c) + b.distance(c)) / 52.).ceil() as usize).clamp(3, 280);
            let mut lines = Vec::with_capacity(count);
            let mut last = a;
            for i in 1..count {
                let t = i as f32 / count as f32;
                let p = a.lerp(c, t).lerp(c.lerp(b, t), t);
                if p.distance_squared(last) >= JOIN * JOIN && p.distance_squared(b) >= JOIN * JOIN {
                    lines.push([last, p]);
                    last = p;
                }
            }
            lines.push([last, b]);
            lines
        }
        Stroke::Blocks => {
            // A rectangle has no direction. Build the same rows and
            // columns in the same order from any of its four corners.
            let (a, b) = (a.min(b), a.max(b));
            let diff = b - a;
            if !inside(a) || !inside(b) || diff.x < 72. || diff.y < 64. {
                return Vec::new();
            }
            let nx = (diff.x / 128.).round().max(1.) as usize;
            // Two rows of lots back to back need 69.3 m between the streets.
            let nz = (diff.y / 70.).floor().max(1.) as usize;
            let mut lines = Vec::with_capacity(nx + nz + 2);
            for j in 0..=nz {
                let z = a.y + diff.y * j as f32 / nz as f32;
                lines.push([vec2(a.x, z), vec2(b.x, z)]);
            }
            for j in 0..=nx {
                let x = a.x + diff.x * j as f32 / nx as f32;
                lines.push([vec2(x, a.y), vec2(x, b.y)]);
            }
            lines
        }
    }
}

pub fn grade(land: &Land, p: Vec2) -> f32 {
    (land.height(p) + 0.26).max(3.6)
}

#[derive(Clone, Copy)]
enum Contact {
    Aligned,
    Crossing(Vec2),
    Joined,
    Nearby { gap: f32, parallel: bool },
}

/// Compare the separation over the shared span only. An aligned portion
/// is convertible. A short link between snapped crossings may instead be
/// skew: keep it and its class, without charging for a duplicate.
fn shared_span(
    a: Vec2,
    b: Vec2,
    axis: Vec2,
    len: f32,
    c: Vec2,
    d: Vec2,
) -> Option<(Span, Contact)> {
    let delta = d - c;
    let across = delta.perp_dot(axis);
    let along = delta.dot(axis);
    let parallel = across.abs() <= 0.025 * along.abs() && along != 0.;
    let follows = across.abs() <= along.abs() && along != 0.;
    let offset = (c - a).perp_dot(axis);
    let far = (d - a).perp_dot(axis);
    let joined = offset.abs() < JOIN && far.abs() < JOIN;
    if !follows && !joined {
        return None;
    }
    let u = (c - a).dot(axis);
    let v = (d - a).dot(axis);
    let start = u.min(v).max(0.);
    let end = u.max(v).min(len);
    if start >= end {
        return None;
    }
    let gap = if follows {
        let gap = |at: f32| (offset + (at - u) * (across / along)).abs();
        gap(start).max(gap(end))
    } else {
        f32::INFINITY
    };
    // A drag through a nearby junction can inherit a small kink. If one
    // end is aligned and the heading matches, it is still upgradeable.
    let joined = joined && distance(c, a, b) < JOIN && distance(d, a, b) < JOIN;
    let shared_end = joined && offset.abs().min(far.abs()) < ALIGN;
    let (from, to) = if along >= 0. { (c, d) } else { (d, c) };
    let mut span = Span {
        start,
        end,
        from: if start == 0. { a } else { from },
        to: if end == len { b } else { to },
    };
    let contact = if parallel && (gap < ALIGN || shared_end) {
        Contact::Aligned
    } else if joined {
        Contact::Joined
    } else if follows {
        // At a shallow crossing, the cut and a nearby junction may share
        // a short section. Reuse or convert it in this gesture, so both
        // the quote and construction see the same length and class.
        if parallel
            && offset.abs().min(far.abs()) < JOIN
            && let Some(cut) = crossing(a, b, c, d, [JOIN; 2])
            && cut.distance_squared(c).min(cut.distance_squared(d)) >= JOIN * JOIN
        {
            let at = (cut - a).dot(axis).clamp(start, end);
            if start > 0. && at - start >= JOIN && distance(from, a, b) < JOIN {
                span.end = at;
                span.to = cut;
                return Some((span, Contact::Crossing(cut)));
            }
            if end < len && end - at >= JOIN && distance(to, a, b) < JOIN {
                span.start = at;
                span.from = cut;
                return Some((span, Contact::Crossing(cut)));
            }
        }
        Contact::Nearby { gap, parallel }
    } else {
        return None;
    };
    Some((span, contact))
}

fn crossing(a: Vec2, b: Vec2, c: Vec2, d: Vec2, reach: [f32; 2]) -> Option<Vec2> {
    let u = b - a;
    let v = d - c;
    let cross = u.perp_dot(v);
    let mut hit = None;
    if cross.abs() > 0.00001 * u.length() * v.length() {
        let t = (c - a).perp_dot(v) / cross;
        let r = (c - a).perp_dot(u) / cross;
        if (-1e-5..=1.00001).contains(&t) && (-1e-5..=1.00001).contains(&r) {
            hit = Some(c + v * r.clamp(0., 1.));
        }
    }
    // Project a shared bend or grid endpoint onto the retained link. A
    // near-tangent chord can otherwise form a tiny loop around its raw hit.
    for (p, radius) in [a, b].into_iter().zip(reach) {
        let q = project(p, c, d);
        if p.distance_squared(q) < radius * radius {
            if let Some(cut) = hit
                && (cut.distance_squared(p) < 0.01 * 0.01
                    || [c, d].into_iter().any(|end| {
                        q.distance_squared(end) < JOIN * JOIN
                            && p.distance_squared(end) >= JOIN * JOIN
                    }))
            {
                return Some(cut);
            }
            return Some(q);
        }
    }
    hit.or_else(|| [c, d].into_iter().find(|&p| distance(p, a, b) < JOIN))
}

/// Retain the actual ends as well as distances along the drag. Projecting
/// back from a rounded distance can change the number of bridge samples.
#[derive(Clone, Copy)]
struct Span {
    start: f32,
    end: f32,
    from: Vec2,
    to: Vec2,
}

/// Union intervals from split links and repeated parts of the same stroke.
/// A sliver shorter than the node merge distance cannot form a new link.
fn covers_line(parts: &mut Vec<Span>, len: f32) -> bool {
    parts.sort_unstable_by(|a, b| a.start.total_cmp(&b.start));
    parts.dedup_by(|next, prior| {
        if next.start - prior.end < JOIN {
            if next.end > prior.end {
                prior.end = next.end;
                prior.to = next.to;
            }
            true
        } else {
            false
        }
    });
    matches!(parts.as_slice(), [span] if span.start < JOIN && len - span.end < JOIN)
}

/// Price each unbuilt stretch as if it had been dragged on its own. An
/// already paid approach must not shift the samples on a bridge or slope.
pub(crate) fn span_cost(land: &Land, line: [Vec2; 2], kind: RoadKind) -> Result<f64, &'static str> {
    let [a, b] = outward(line);
    let len = a.distance(b);
    if len < JOIN {
        return Ok(0.);
    }
    let parts = (len / 12.).ceil() as usize;
    let step = len / parts as f32;
    let mut last = grade(land, a);
    let mut units = 0usize;
    for i in 1..=parts {
        let p = a.lerp(b, i as f32 / parts as f32);
        let h = grade(land, p);
        if (h - last).abs() > step * 0.23 + 0.15 {
            return Err("Slope too steep. Follow the contour.");
        }
        // Fifths keep the 3.8× bridge rate exact up to the final division.
        units += if land.height(p) < 1. { 19 } else { 5 };
        last = h;
    }
    // Count samples before multiplying. Adding a rounded step repeatedly
    // could push an exact whole-dollar price up by one at checkout.
    Ok(f64::from(kind.cost()) * f64::from(len) * units as f64 / (5 * parts) as f64)
}

pub fn quote(
    land: &Land,
    roads: &Roads,
    lines: &[[Vec2; 2]],
    kind: RoadKind,
) -> Result<i64, &'static str> {
    if lines.is_empty() {
        return Err("Drag a longer road");
    }
    let mut low = Vec2::splat(f32::INFINITY);
    let mut high = -low;
    for &[a, b] in lines {
        if !a.is_finite() || !b.is_finite() || !inside(a) || !inside(b) {
            return Err("Road leaves the map");
        }
        low = low.min(a).min(b);
        high = high.max(a).max(b);
    }
    // Cull the rest of the city once for a whole grid or bend. Earlier
    // segments in this edit also count as coverage for later ones.
    let pad = (kind.width() + RoadKind::Highway.width()) * 0.5;
    let mut nearby = Vec::new();
    for &e in &roads.edges {
        let [a, b] = roads.ends(e);
        if (low - a.max(b)).max_element() <= pad && (a.min(b) - high).max_element() <= pad {
            nearby.push((a, b, e.kind));
        }
    }
    let mut cost = 0.;
    let mut covered = Vec::new();
    let mut aligned = Vec::new();
    let mut joined = Vec::new();
    let mut overlaps = Vec::new();
    let mut pavement = Vec::new();
    let existing = nearby.len();
    for run in lines.chunk_by(|a, b| a[1] == b[0]) {
        let mut leaves_deck = false;
        let mut hidden = false;
        for &line in run {
            let [a, b] = outward(line);
            let len = a.distance(b);
            if len < JOIN {
                continue;
            }
            // Repainting the same class is free, including just the shared edge
            // of two neighbourhood grids. Upgrades pay the replacement price.
            let axis = (b - a) / len;
            covered.clear();
            aligned.clear();
            joined.clear();
            overlaps.clear();
            pavement.clear();
            for (i, &(c, d, other)) in nearby.iter().enumerate() {
                let Some((span, contact)) = shared_span(a, b, axis, len, c, d) else {
                    continue;
                };
                match contact {
                    Contact::Aligned | Contact::Crossing(_) => {
                        aligned.push(span);
                        if other == kind {
                            covered.push(span);
                        }
                    }
                    Contact::Joined => joined.push(span),
                    Contact::Nearby { gap, parallel } => {
                        if i < existing && gap < other.width() * 0.5 {
                            pavement.push(span);
                        }
                        if parallel
                            && gap < (kind.width() + other.width()) * 0.5
                            && span.end - span.start >= JOIN
                        {
                            overlaps.push(span);
                        }
                    }
                }
            }
            // A skew link beside a directly selected edge must not mask its
            // replacement price or prevent a click-to-convert upgrade.
            if !joined.is_empty() && !covers_line(&mut aligned, len) {
                covered.extend_from_slice(&joined);
                aligned.extend_from_slice(&joined);
            }
            if covers_line(&mut covered, len) {
                continue;
            }
            // A curve may start tangent to an existing road. Allow the shared
            // approach only if the bend actually emerges from the old deck.
            // Independent grid rows must each clear the pavement on their own.
            if !covers_line(&mut aligned, len) {
                pavement.extend_from_slice(&aligned);
                if covers_line(&mut pavement, len) {
                    hidden = true;
                } else {
                    leaves_deck = true;
                }
            }
            // A diverging bend can share an approach, and adjoining blocks can
            // share a verge. Reject disconnected roads hidden in another road
            // throughout their length, including across several split links.
            if covers_line(&mut overlaps, len)
                && !nearby
                    .iter()
                    .any(|&(c, d, _)| distance(a, c, d) < ALIGN || distance(b, c, d) < ALIGN)
            {
                return Err(OVERLAP);
            }
            nearby.push((a, b, kind));
            let mut from = a;
            for span in &covered {
                cost += span_cost(land, [from, span.from], kind)?;
                from = span.to;
            }
            cost += span_cost(land, [from, b], kind)?;
        }
        if hidden && !leaves_deck {
            return Err(OVERLAP);
        }
    }
    if cost <= 0. {
        Err("This road already exists")
    } else {
        Ok(cost.ceil() as i64)
    }
}

impl Roads {
    pub fn ends(&self, e: Edge) -> [Vec2; 2] {
        [self.nodes[e.a], self.nodes[e.b]]
    }

    pub fn closest(&self, p: Vec2, max: f32) -> Option<(usize, Vec2)> {
        self.closest_in(p, max, 0..self.edges.len())
    }

    pub fn index(&self, padding: f32) -> crate::spatial::Buckets<usize> {
        let mut buckets = crate::spatial::Buckets::new();
        for (i, &e) in self.edges.iter().enumerate() {
            let [a, b] = self.ends(e);
            buckets.insert(a.min(b) - padding, a.max(b) + padding, i);
        }
        buckets
    }

    pub fn closest_in(
        &self,
        p: Vec2,
        max: f32,
        edges: impl Iterator<Item = usize>,
    ) -> Option<(usize, Vec2)> {
        let mut best = max * max;
        let mut hit = None;
        for k in edges {
            let [a, b] = self.ends(self.edges[k]);
            let q = project(p, a, b);
            let d = p.distance_squared(q);
            if d <= best {
                hit = Some((k, q));
                best = d;
            }
        }
        hit
    }

    pub fn snap(&self, p: Vec2, grid: bool, range: f32) -> Vec2 {
        let q = if grid { (p / GRID).round() * GRID } else { p };
        let mut best = f32::INFINITY;
        let mut node = None;
        let mut road = None;
        let mut closest = (true, f32::INFINITY);
        let mut degrees = None;
        for &e in &self.edges {
            let [a, b] = self.ends(e);
            let half = e.kind.width() * 0.5;
            let reach = range.max(half);
            let terminal = e.part() == Some(interchange::Part::Arm);
            let pad =
                reach.max(if terminal { 14. } else { TURN_RADIUS }) + if grid { 8. } else { 0. };
            if (a.min(b) - p).max_element() > pad || (p - a.max(b)).max_element() > pad {
                continue;
            }
            for (id, pt) in [(e.a, a), (e.b, b)] {
                let d = pt.distance_squared(p);
                if d >= best {
                    continue;
                }
                // A street end has a wider turning circle. Check its degree
                // only in the thin ring beyond the ordinary snap range.
                let turn = d >= range * range
                    && e.kind == RoadKind::Street
                    && (d <= TURN_RADIUS * TURN_RADIUS
                        || (grid && pt.distance_squared(q) <= TURN_RADIUS * TURN_RADIUS))
                    && degrees.get_or_insert_with(|| self.degrees())[id] == 1;
                let tip = terminal && id == e.b && d <= 14. * 14.;
                if d < range * range || tip || (turn && d <= TURN_RADIUS * TURN_RADIUS) {
                    best = d;
                    node = Some(pt);
                } else if turn && (true, d) < closest {
                    closest = (true, d);
                    road = Some(pt);
                }
            }
            if node.is_some() {
                continue;
            }
            // At close zoom the cursor's snap range can be narrower than
            // the deck. Prefer the road under the pointer, then a road the
            // grid would otherwise land on without actually joining it.
            let d = project(p, a, b).distance_squared(p);
            let fallback = d > reach * reach;
            if (fallback, d) <= closest {
                let projected = project(q, a, b);
                if !fallback || (grid && q.distance_squared(projected) <= half * half) {
                    closest = (fallback, d);
                    road = Some(projected);
                }
            }
        }
        node.or(road).unwrap_or(q)
    }

    fn existing_node(&self, index: &Buckets<usize>, p: Vec2) -> Option<usize> {
        index
            .at(p)
            .iter()
            .find(|&&i| self.nodes[i].distance_squared(p) < JOIN * JOIN)
            .copied()
    }

    fn node(&mut self, index: &mut Buckets<usize>, p: Vec2) -> usize {
        if let Some(i) = self.existing_node(index, p) {
            return i;
        }
        index.insert(p - JOIN, p + JOIN, self.nodes.len());
        self.nodes.push(p);
        self.nodes.len() - 1
    }

    fn chain(
        &mut self,
        index: &mut BuildIndex,
        [start, end]: [Vec2; 2],
        points: &mut Vec<Vec2>,
        kind: RoadKind,
        reused: &[(f32, f32)],
    ) {
        let axis = (end - start).normalize();
        points.sort_by(|a, b| (*a - start).dot(axis).total_cmp(&(*b - start).dot(axis)));
        // Prefer an established junction to a nearby raw endpoint. Two
        // cuts resolving to different existing nodes must both survive.
        points.dedup_by(|next, prior| {
            if next.distance_squared(*prior) >= JOIN * JOIN {
                return false;
            }
            let a = self.existing_node(&index.nodes, *prior);
            let b = self.existing_node(&index.nodes, *next);
            if a.is_none() && b.is_some() {
                *prior = *next;
            }
            a.is_none() || b.is_none() || a == b
        });
        for pair in points.windows(2) {
            // Overlapping links stay in their original position in the edge
            // list. Do not subdivide unchanged frontage when extending it.
            let mid = ((pair[0] + pair[1]) * 0.5 - start).dot(axis);
            if reused.iter().any(|&(lo, hi)| (lo..=hi).contains(&mid)) {
                continue;
            }
            let a = self.node(&mut index.nodes, pair[0]);
            let b = self.node(&mut index.nodes, pair[1]);
            if a != b && index.links.insert(link(a, b)) {
                self.edges.push(Edge {
                    a,
                    b,
                    kind,
                    junction: None,
                });
            }
        }
    }

    pub fn build(&mut self, lines: &[[Vec2; 2]], kind: RoadKind) {
        // One transient index for the whole gesture, including crossings
        // introduced by earlier grid lines. Buckets preserve node order.
        let mut index = BuildIndex {
            nodes: Buckets::new(),
            links: HashSet::with_capacity(self.edges.len()),
        };
        for &e in &self.edges {
            index.links.insert(link(e.a, e.b));
            // A rigid extension point may be a few centimetres from a
            // retired node. Bind a snapped stroke to the live port first.
            if e.part() == Some(interchange::Part::Arm) {
                let p = self.nodes[e.b];
                index.nodes.insert(p - JOIN, p + JOIN, e.b);
            }
        }
        for (i, &p) in self.nodes.iter().enumerate() {
            index.nodes.insert(p - JOIN, p + JOIN, i);
        }
        let mut old = Vec::new();
        let mut cuts = Vec::new();
        let mut split = Vec::new();
        let mut reused = Vec::new();
        for (i, &[a, b]) in lines.iter().enumerate() {
            let u = b - a;
            let len = u.length();
            if !len.is_finite() || len < JOIN {
                continue;
            }
            let axis = u / len;
            // A shared endpoint follows its adjoining chord or grid line
            // when that line merges with a nearby link. A free end gets
            // just enough tolerance for projection on map-length diagonals.
            let reach = [a, b].map(|p| {
                if lines
                    .iter()
                    .enumerate()
                    .any(|(j, &[c, d])| i != j && distance(p, c, d) < JOIN)
                {
                    JOIN
                } else {
                    0.01
                }
            });
            cuts.clear();
            cuts.extend([a, b]);
            reused.clear();
            std::mem::swap(&mut self.edges, &mut old);
            self.edges.reserve(old.len() + 4);
            for e in old.drain(..) {
                let [c, d] = self.ends(e);
                if e.junction.is_some() {
                    // Ordinary strokes can join the tips but may never split
                    // the deck, attach to a slip road or change its class.
                    if e.part() == Some(interchange::Part::Arm) && distance(d, a, b) < JOIN {
                        cuts.push(d);
                    }
                    self.edges.push(e);
                    continue;
                }
                if (a.min(b) - c.max(d)).max_element() > JOIN
                    || (c.min(d) - a.max(b)).max_element() > JOIN
                {
                    self.edges.push(e);
                    continue;
                }
                split.clear();
                let overlap = shared_span(a, b, axis, len, c, d)
                    .filter(|&(_, contact)| !matches!(contact, Contact::Nearby { .. }));
                if let Some((span, contact)) = overlap {
                    reused.push((span.start, span.end));
                    for p in [c, d] {
                        if distance(p, a, b) < JOIN {
                            cuts.push(p);
                        }
                    }
                    if let Contact::Crossing(cut) = contact {
                        cuts.push(cut);
                        split.push(cut);
                    } else if kind == e.kind || matches!(contact, Contact::Joined) {
                        self.edges.push(e);
                        continue;
                    } else {
                        for p in [a, b] {
                            let q = project(p, c, d);
                            if q.distance_squared(c) >= JOIN * JOIN
                                && q.distance_squared(d) >= JOIN * JOIN
                            {
                                split.push(q);
                            }
                        }
                    }
                } else if let Some(p) = crossing(a, b, c, d, reach) {
                    cuts.push(p);
                    if p.distance_squared(c) >= JOIN * JOIN && p.distance_squared(d) >= JOIN * JOIN
                    {
                        split.push(p);
                    }
                }
                let first = self.edges.len();
                if split.is_empty() {
                    self.edges.push(e);
                } else {
                    index.links.remove(&link(e.a, e.b));
                    split.extend([c, d]);
                    self.chain(&mut index, [c, d], &mut split, e.kind, &[]);
                }
                if kind != e.kind && (overlap.is_some() || !split.is_empty()) {
                    for part in &mut self.edges[first..] {
                        let (p, q) = (self.nodes[part.a], self.nodes[part.b]);
                        let convert = if let Some((span, _)) = overlap {
                            (span.start..=span.end).contains(&((p + q) * 0.5 - a).dot(axis))
                        } else {
                            // A cut snapping to an existing junction can
                            // align a piece of an otherwise skew approach.
                            distance(p, a, b) < JOIN
                                && distance(q, a, b) < JOIN
                                && matches!(
                                    shared_span(a, b, axis, len, p, q),
                                    Some((_, Contact::Aligned))
                                )
                        };
                        if convert {
                            part.kind = kind;
                        }
                    }
                }
            }
            self.chain(&mut index, [a, b], &mut cuts, kind, &reused);
        }
    }

    /// Neighbour and edge index for each approach. Shared between the
    /// intersection meshes, traffic lights and analytic vehicle streams.
    pub fn adjacency(&self) -> Vec<Vec<(usize, usize)>> {
        let mut ends = vec![Vec::new(); self.nodes.len()];
        for (i, e) in self.edges.iter().enumerate() {
            ends[e.a].push((e.b, i));
            ends[e.b].push((e.a, i));
        }
        ends
    }

    /// Distance to the first unobstructed cross section on each approach.
    /// At a skew crossing, intersect the outer kerb lines to find the point
    /// beyond which the markings and the signal pole are clear of both roads.
    pub fn clearances(&self, ends: &[Vec<(usize, usize)>]) -> Vec<[f32; 2]> {
        let mut out = vec![[0.; 2]; self.edges.len()];
        for (node, arms) in ends.iter().enumerate() {
            let base = arms
                .iter()
                .map(|&(_, id)| self.edges[id].kind.width() * 0.5)
                .fold(0., f32::max);
            for &(to, id) in arms {
                let edge = self.edges[id];
                let mut distance = base;
                if arms.len() > 2 {
                    let u = (self.nodes[to] - self.nodes[node]).normalize();
                    for &(other, next) in arms {
                        if next == id {
                            continue;
                        }
                        let v = (self.nodes[other] - self.nodes[node]).normalize();
                        let cos = u.dot(v);
                        if cos > 0. {
                            let clearance =
                                (self.edges[next].kind.width() + cos * edge.kind.width()) * 0.5
                                    / u.perp_dot(v).abs().max(0.12);
                            distance = distance.max(clearance.min(42.));
                        }
                    }
                }
                out[id][usize::from(edge.b == node)] = distance;
            }
        }
        out
    }
    pub fn degrees(&self) -> Vec<usize> {
        let mut degree = vec![0; self.nodes.len()];
        for e in &self.edges {
            degree[e.a] += 1;
            degree[e.b] += 1;
        }
        degree
    }
}

#[cfg(test)]
mod edits;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{Brush, City, Zone};

    #[test]
    fn close_zoom_and_grid_rounding_connect_across_the_whole_deck() {
        for (kind, offset) in [(RoadKind::Avenue, 8.), (RoadKind::Highway, 12.)] {
            let mut roads = Roads::default();
            roads.build(&[[Vec2::ZERO, vec2(144., 0.)]], kind);
            for grid in [false, true] {
                let end = roads.snap(vec2(65., offset), grid, 6.);
                assert_eq!(end, vec2(if grid { 64. } else { 65. }, 0.));
                let mut connected = roads.clone();
                connected.build(&[[vec2(64., 96.), end]], RoadKind::Street);
                assert!(connected.degrees().contains(&3));
            }
        }
        let mut roads = Roads::default();
        roads.build(&[[vec2(0., -3.), vec2(160., -3.)]], RoadKind::Street);
        let cursor = vec2(32., 3.5);
        assert_eq!(roads.snap(cursor, false, 6.), cursor);
        assert_eq!(roads.snap(cursor, true, 6.), vec2(32., -3.));
    }

    #[test]
    fn snapped_tee_near_the_far_end_of_a_diagonal_connects_in_either_direction() {
        let mut trunk = Roads::default();
        trunk.build(
            &[[vec2(-4231., -2176.), vec2(3217., 1664.)]],
            RoadKind::Avenue,
        );
        let end = trunk.snap(vec2(2776., 1433.), false, 6.);
        let start = end + vec2(-12., 10.);
        for line in [[start, end], [end, start]] {
            let mut roads = trunk.clone();
            roads.build(&[line], RoadKind::Street);
            assert_eq!(roads.edges.len(), 3);
            let tee = roads.degrees().iter().position(|&d| d == 3).unwrap();
            assert!(roads.nodes[tee].distance(end) < 0.01);
        }
    }

    #[test]
    fn almost_collinear_upgrade_uses_the_original_alignment_and_frontages() {
        let land = Land::generate(1764);
        let mut city = City::empty(1764);
        let line = [[Vec2::ZERO, vec2(192., 0.)]];
        city.road(&land, &line, RoadKind::Street).unwrap();
        let brush = Brush {
            a: vec2(75., 15.),
            b: vec2(140., 30.),
        };
        city.zone(&land, brush, Zone::Housing, 2).unwrap();
        let upgrade = [[vec2(64., 0.03), vec2(160., -0.03)]];
        city.road(&land, &upgrade, RoadKind::Avenue).unwrap();
        assert_eq!(city.roads.edges.len(), 3);
        assert!(city.roads.nodes.iter().all(|p| p.y == 0.));
        for lot in &city.lots {
            let (edge, _) = city.roads.closest(lot.parcel.front, 0.01).unwrap();
            assert_eq!(city.roads.edges[edge].kind, RoadKind::Avenue);
            assert!(city.roads.edges.iter().all(|&e| {
                let [a, b] = city.roads.ends(e);
                !lot.parcel.touches(a, b, e.kind.width() * 0.5)
            }));
        }
        let before = city.clone();
        assert!(city.road(&land, &upgrade, RoadKind::Avenue).is_err());
        assert_eq!(city, before);
    }

    #[test]
    fn collapsed_blocks_and_overlapping_parallel_roads_are_not_charged() {
        let land = Land::generate(1764);
        let mut city = City::empty(1764);
        city.road(&land, &[[Vec2::ZERO, vec2(240., 0.)]], RoadKind::Avenue)
            .unwrap();
        let before = city.clone();
        for lines in [
            paths(vec2(-256., 0.), vec2(-32., 8.), Stroke::Blocks, None),
            vec![[vec2(0., 0.2), vec2(240., 0.2)]],
            vec![[vec2(30., 12.), vec2(180., 12.)]],
            paths(
                vec2(0., -96.),
                vec2(120., -96.),
                Stroke::Curve,
                Some(vec2(360., -96.)),
            ),
            paths(
                vec2(0., -96.),
                vec2(120., -96.),
                Stroke::Curve,
                Some(vec2(360., -92.)),
            ),
        ] {
            assert!(
                city.road(&land, &lines, RoadKind::Street).is_err(),
                "{lines:?}"
            );
            assert_eq!(city, before);
        }
    }

    #[test]
    fn dragging_a_grid_from_any_corner_keeps_its_price_and_frontage_order() {
        let land = Land::generate(1764);
        let roads = Roads::default();
        let a = vec2(401.1314, -1045.9896);
        let b = vec2(1232.7502, 5.0270996);
        let c = vec2(a.x, b.y);
        let d = vec2(b.x, a.y);
        let expected = paths(a, b, Stroke::Blocks, None);
        let price = quote(&land, &roads, &expected, RoadKind::Avenue).unwrap();
        for (from, to) in [(b, a), (c, d), (d, c)] {
            let drawn = paths(from, to, Stroke::Blocks, None);
            assert_eq!(drawn, expected);
            assert_eq!(quote(&land, &roads, &drawn, RoadKind::Avenue), Ok(price));
        }
    }

    #[test]
    fn reversing_an_interactive_bend_keeps_its_geometry_and_price_after_undo() {
        use crate::{
            game::{Game, Options},
            tools::Tool,
        };
        let mut game = Game::new(&Options::parse());
        game.tools.choose(Tool::Road(RoadKind::Avenue));
        game.tools.stroke = Stroke::Curve;
        let a = vec2(1018.4022, -485.06165);
        let b = vec2(1870.9954, 816.8734);
        let handle = vec2(1534.9274, 300.39856);
        let original = game.city.clone();
        game.tools.curve = Some([a, b]);
        game.apply_tool(a, handle);
        let built = game.city.clone();
        assert!(built.cash < original.cash);
        game.undo();
        assert_eq!(game.city, original);
        game.tools.curve = Some([b, a]);
        game.apply_tool(b, handle);
        assert_eq!(game.city, built);
    }

    #[test]
    fn shore_crossings_and_shared_strokes_have_consistent_prices() {
        let land = Land::generate(1764);
        let roads = Roads::default();
        let bank = (0..1540)
            .map(|x| vec2(x as f32, 0.))
            .find(|&p| land.height(p) < 1.)
            .unwrap();
        let water = bank + vec2(40., 0.);
        let price = |lines: &[[Vec2; 2]]| quote(&land, &roads, lines, RoadKind::Street).unwrap();
        assert_eq!(price(&[[Vec2::ZERO, water]]), price(&[[water, Vec2::ZERO]]));
        let a = vec2(-1024., -1152.);
        let b = vec2(-1328., -2640.);
        let bend = Some(vec2(-896., -1696.));
        for (from, to) in [(a, b), (b, a)] {
            let arc = paths(from, to, Stroke::Curve, bend);
            assert_eq!(quote(&land, &roads, &arc, RoadKind::Avenue), Ok(23128));
        }
        let start = vec2(-192., 0.);
        let middle = vec2(-48., 0.);
        assert_eq!(
            price(&[[start, middle], [vec2(-96., 0.), Vec2::ZERO]]),
            price(&[[start, Vec2::ZERO]])
        );
    }

    #[test]
    fn a_bend_grazing_a_grid_corner_does_not_duplicate_the_short_link() {
        let mut roads = Roads::default();
        roads.build(
            &paths(vec2(-640., -288.), vec2(0., 288.), Stroke::Blocks, None),
            RoadKind::Street,
        );
        let bend = paths(
            vec2(-256., 32.),
            vec2(-560., -192.),
            Stroke::Curve,
            Some(vec2(-172.42969, -190.26233)),
        );
        roads.build(&bend, RoadKind::Avenue);
        let land = Land::generate(1764);
        assert_eq!(
            quote(&land, &roads, &bend, RoadKind::Avenue),
            Err("This road already exists")
        );
        let mut pairs = HashSet::new();
        for e in &roads.edges {
            assert!(
                pairs.insert(link(e.a, e.b)),
                "duplicate {:?}",
                roads.ends(*e)
            );
        }
        let mut again = roads.clone();
        again.build(&bend, RoadKind::Avenue);
        assert_eq!(again, roads);
    }

    #[test]
    fn regional_grid_has_one_node_per_crossing_and_one_link_per_span() {
        let mut roads = Roads::default();
        let a = vec2(-4096., -4080.);
        let b = -a;
        let lines = paths(a, b, Stroke::Blocks, None);
        let start = std::time::Instant::now();
        roads.build(&lines, RoadKind::Street);
        eprintln!("regional grid build {:?}", start.elapsed());
        assert_eq!(roads.nodes.len(), 65 * 117);
        assert_eq!(roads.edges.len(), 64 * 117 + 65 * 116);
        assert_eq!(
            roads.degrees().iter().filter(|&&n| n == 4).count(),
            63 * 115
        );
    }

    #[test]
    fn binned_junctions_give_the_same_access_as_all_edges() {
        let mut roads = Roads::default();
        roads.build(
            &paths(vec2(-768., -640.), vec2(768., 640.), Stroke::Blocks, None),
            RoadKind::Avenue,
        );
        roads.build(
            &[[vec2(-1100., -850.), vec2(1810., 1540.)]],
            RoadKind::Street,
        );
        let bins = roads.index(1.01);
        for p in roads.nodes.iter().copied().chain(
            roads
                .edges
                .iter()
                .map(|e| roads.nodes[e.a].lerp(roads.nodes[e.b], 0.62)),
        ) {
            for q in [p, p + vec2(0.7, 0.7), p - Vec2::X, p + Vec2::Y * 2.] {
                assert_eq!(
                    roads.closest(q, 1.),
                    roads.closest_in(q, 1., bins.at(q).iter().copied())
                );
            }
        }
    }
    #[test]
    fn skew_crossing_holds_each_crosswalk_beyond_the_neighbouring_kerb() {
        let mut g = Roads::default();
        let road = vec2(120., 0.);
        let diagonal = Vec2::from_angle(0.39) * 120.;
        g.build(&[[-road, road]], RoadKind::Avenue);
        g.build(&[[diagonal, Vec2::ZERO]], RoadKind::Street);
        let arms = g.adjacency();
        let cuts = g.clearances(&arms);
        let junction = arms.iter().position(|a| a.len() == 3).unwrap();
        for &(to, id) in &arms[junction] {
            let dir = g.nodes[to].normalize();
            let approach = cuts[id][usize::from(g.edges[id].b == junction)];
            if dir.x < 0. {
                assert_eq!(approach, 9.);
                continue;
            }
            assert!(approach > 30.);
            // Both ends of the near stripe are outside every other approach.
            for side in [-1., 1.] {
                let point =
                    dir * (approach + 0.6) + dir.perp() * side * g.edges[id].kind.width() * 0.5;
                for &(next, other) in &arms[junction] {
                    if id != other {
                        assert!(
                            distance(point, Vec2::ZERO, g.nodes[next])
                                > g.edges[other].kind.width() * 0.5
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn crossing_tee_snap_and_partial_upgrade() {
        let mut g = Roads::default();
        g.build(
            &[
                [vec2(0., 0.), vec2(256., 0.)],
                [vec2(128., -120.), vec2(128., 120.)],
            ],
            RoadKind::Street,
        );
        assert_eq!(g.nodes.len(), 5);
        assert_eq!(g.edges.len(), 4);
        assert!(g.degrees().contains(&4));
        let snap = g.snap(vec2(66., -3.), true, 9.);
        assert_eq!(snap, vec2(64., 0.));
        g.build(&[[vec2(64., -64.), snap]], RoadKind::Street);
        assert!(g.degrees().contains(&3));
        g.build(&[[vec2(32., 0.), vec2(192., 0.)]], RoadKind::Avenue);
        assert_eq!(
            g.edges
                .iter()
                .filter(|e| e.kind == RoadKind::Avenue)
                .count(),
            3
        );
        let length: f32 = g
            .edges
            .iter()
            .map(|e| g.nodes[e.a].distance(g.nodes[e.b]))
            .sum();
        assert!((length - 560.).abs() < 0.1);
    }
    #[test]
    fn attached_curve_and_connected_blocks() {
        let mut g = Roads::default();
        g.build(
            &paths(Vec2::ZERO, vec2(512., 384.), Stroke::Blocks, None),
            RoadKind::Street,
        );
        assert_eq!(g.nodes.len(), 30);
        assert_eq!(g.edges.len(), 49);
        let v = paths(
            Vec2::ZERO,
            vec2(-350., 210.),
            Stroke::Curve,
            Some(vec2(-250., -140.)),
        );
        assert_eq!(v.first().unwrap()[0], Vec2::ZERO);
        assert_eq!(v.last().unwrap()[1], vec2(-350., 210.));
        g.build(&v, RoadKind::Avenue);
        assert_eq!(g.degrees().iter().filter(|d| **d == 1).count(), 1);
    }
    #[test]
    fn bridge_decks_stay_above_water_and_cost_more() {
        let land = Land::generate(1764);
        let line = [[vec2(0., 0.), vec2(1540., 0.)]];
        let cost = quote(&land, &Roads::default(), &line, RoadKind::Street).unwrap();
        assert!(cost > 1540 * 5);
        for i in 0..1540 {
            assert!(grade(&land, vec2(i as f32, 0.)) >= 3.6);
        }
    }
}
