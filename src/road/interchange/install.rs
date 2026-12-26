use super::*;
use crate::{
    city::City,
    land::{Land, inside},
    road::{JOIN, crossing},
};
use std::collections::HashSet;

const BLOCKED: &str = "Leave the junction clear. Connect at the ends of the approaches.";
const TERRAIN: &str = "Choose flatter, dry ground for the whole junction";
const CORRIDOR: &str = "Use a straight highway and a perpendicular street or avenue";
const INVALID: &str = "Invalid highway junction";

type Result<T> = std::result::Result<T, &'static str>;

pub struct Plan {
    pub cost: i64,
    pub reused: i64,
    pub upgrade: Option<usize>,
    cuts: Vec<usize>,
    // Old node, local terminal and class. Each cut keeps the pieces
    // outside the footprint, even when it passes through both ends.
    tails: Vec<(usize, usize, RoadKind)>,
    nodes: Vec<usize>,
}

fn close([a, b]: [Vec2; 2], [c, d]: [Vec2; 2], gap: f32) -> bool {
    if (a.min(b) - c.max(d)).max_element() > gap || (c.min(d) - a.max(b)).max_element() > gap {
        return false;
    }
    distance(a, c, d)
        .min(distance(b, c, d))
        .min(distance(c, a, b))
        .min(distance(d, a, b))
        < gap
        || crossing(a, b, c, d, [0.; 2]).is_some()
}

fn interferes(roads: &Roads, e: Edge, line: [Vec2; 2], kind: RoadKind) -> bool {
    let [a, b] = roads.ends(e);
    let gap = (kind.width() + e.kind.width()) * 0.5 + 1.;
    if !close([a, b], line, gap) {
        return false;
    }
    // At a terminal allow continuations and perpendicular T-junctions,
    // but not a second, near-parallel strip running back along the arm.
    if e.part() == Some(Part::Arm) {
        let dir = (b - a).normalize();
        let [c, d] = line;
        if (c - b).dot(dir).min((d - b).dot(dir)) >= -ALIGN && distance(b, c, d) < ALIGN {
            return false;
        }
    }
    true
}

impl Roads {
    pub(crate) fn check_junction_clearance(
        &self,
        lines: &[[Vec2; 2]],
        kind: RoadKind,
    ) -> Result<()> {
        if !lines.is_empty()
            && self.edges.iter().any(|&e| {
                e.junction.is_some() && lines.iter().any(|&line| interferes(self, e, line, kind))
            })
        {
            return Err(BLOCKED);
        }
        Ok(())
    }
}

impl Layout {
    // Return the class and low/high terminal IDs for a matching corridor.
    // A ramp pair has no through road on the local side.
    fn corridor(&self, [a, b]: [Vec2; 2]) -> Option<(RoadKind, [usize; 2], Vec2)> {
        for (axis, kind) in [
            (self.axis, RoadKind::Highway),
            (self.axis.perp(), self.cross),
        ] {
            if (a - self.center).perp_dot(axis).abs() > ALIGN
                || (b - self.center).perp_dot(axis).abs() > ALIGN
            {
                continue;
            }
            let mut ends = [usize::MAX; 2];
            for &e in &self.graph.edges {
                if e.part() != Some(Part::Arm) {
                    continue;
                }
                let v = self.graph.nodes[e.b] - self.center;
                if v.perp_dot(axis).abs() < ALIGN {
                    ends[usize::from(v.dot(axis) > 0.)] = e.b;
                    if self.design == Design::Ramps && kind != RoadKind::Highway {
                        ends[0] = e.a;
                    }
                }
            }
            if !ends.contains(&usize::MAX) {
                return Some((kind, ends, axis));
            }
        }
        None
    }

    // A T may have been drawn in short strokes or split by a since-removed
    // street. Follow only pavement continuous with the centre, so a separate
    // road inside the triangle can never be swallowed by an extension.
    fn old_stem(&self, roads: &Roads) -> f32 {
        if self.design != Design::Ramps {
            return 0.;
        }
        let axis = self.axis.perp();
        let limit = self.design.dimensions().1;
        let mut spans = Vec::new();
        for &e in &roads.edges {
            if e.kind != self.cross || e.junction.is_some() {
                continue;
            }
            let [a, b] = roads.ends(e).map(|p| p - self.center);
            if a.perp_dot(axis).abs().max(b.perp_dot(axis).abs()) > ALIGN {
                continue;
            }
            let (a, b) = (a.dot(axis), b.dot(axis));
            if a.min(b) >= -ALIGN && a.min(b) < limit {
                spans.push((a.min(b), a.max(b)));
            }
        }
        spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut end: f32 = 0.;
        for (a, b) in spans {
            if a > end + ALIGN {
                break;
            }
            end = end.max(b);
        }
        end.min(limit)
    }

    fn cut(
        &self,
        roads: &Roads,
        i: usize,
        plan: &mut Plan,
        credit: &mut f64,
        old_stem: f32,
    ) -> Result<bool> {
        let edge = roads.edges[i];
        let line = roads.ends(edge);
        let Some((kind, ends, axis)) = self.corridor(line) else {
            return Ok(false);
        };
        let [lo, hi] = ends.map(|n| (self.graph.nodes[n] - self.center).dot(axis));
        let [mut a, mut b] = line.map(|p| (p - self.center).dot(axis));
        let [mut left, mut right] = [edge.a, edge.b];
        if a > b {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut left, &mut right);
        }
        let stem = self.design == Design::Ramps && kind != RoadKind::Highway;
        let retired = stem && a >= -ALIGN && a < old_stem - ALIGN;
        let overlap = (b.min(hi) - a.max(lo)).max(0.);
        if overlap < ALIGN && !retired {
            return Ok(false);
        }
        if edge
            .junction
            .is_some_and(|m| Some(m.anchor) != plan.upgrade)
        {
            return Err(BLOCKED);
        }
        if edge.kind != kind {
            return Err(CORRIDOR);
        }
        if stem && a < lo - ALIGN && !retired {
            return Err("Use a ramp pair on one side only, or choose Diamond");
        }
        for (gap, node, end) in [(lo - a, left, ends[0]), (b - hi, right, ends[1])] {
            if stem && node == left {
                continue;
            }
            if gap > ALIGN {
                if gap < JOIN {
                    return Err("Move the junction slightly to avoid a very short link");
                }
                plan.tails.push((node, end, kind));
            }
        }
        plan.cuts.push(i);
        *credit += f64::from(overlap) * f64::from(kind.cost());
        Ok(true)
    }

    pub fn plan(&self, city: &City, land: &Land) -> Result<Plan> {
        if self.cross == RoadKind::Highway && self.design != Design::Overpass {
            return Err("Choose Overpass to cross two highways");
        }
        for &edge in &self.graph.edges {
            let [a, b] = self.graph.ends(edge);
            if !a.is_finite() || !b.is_finite() {
                return Err(CORRIDOR);
            }
            let len = a.distance(b);
            if len < JOIN {
                return Err(CORRIDOR);
            }
            let v = (b - a).normalize().perp() * (edge.kind.width() * 0.5 + 1.);
            let samples = (len / 8.).ceil() as usize;
            let mut last = land.height(a);
            let mut last_deck = last;
            for j in 0..=samples {
                let p = a.lerp(b, j as f32 / samples as f32);
                let h = land.height(p);
                let deck = if edge.raised() {
                    h + lift(p.distance(self.center))
                } else {
                    h
                };
                if !inside(p - v) || !inside(p + v) {
                    return Err("Move the junction inside the map");
                }
                if h < 4.
                    || (h - last).abs() > 0.09 * len / samples as f32
                    || (deck - last_deck).abs() > 0.125 * len / samples as f32
                    || [p + v, p - v]
                        .iter()
                        .any(|&q| land.height(q) < 3.5 || (land.height(q) - h).abs() > 0.75)
                {
                    return Err(TERRAIN);
                }
                last = h;
                last_deck = deck;
            }
        }

        let roads = &city.roads;
        // A diamond contains the whole smaller overpass. Replace just
        // that group while the normal cuts retain outside connections,
        // checking all additional land before changing a single link.
        let upgrade = if self.design == Design::Diamond {
            roads.overpass_near(self.center, ALIGN).map(|(id, _)| id)
        } else {
            None
        };
        let mut plan = Plan {
            cost: self.price,
            reused: 0,
            upgrade,
            cuts: Vec::new(),
            tails: Vec::new(),
            nodes: vec![usize::MAX; self.graph.nodes.len()],
        };
        let local = |a: Vec2, b: Vec2| {
            (a.min(b) - self.center).max_element() < 384.
                && (self.center - a.max(b)).max_element() < 384.
        };
        let mut credit = if upgrade.is_some() {
            DECK_COST as f64
        } else {
            0.
        };
        let old_stem = self.old_stem(roads);
        let stem = self.center + self.axis.perp() * old_stem;
        for (i, &e) in roads.edges.iter().enumerate() {
            let [a, b] = roads.ends(e);
            if !local(a, b) || self.cut(roads, i, &mut plan, &mut credit, old_stem)? {
                continue;
            }
            if self.design == Design::Ramps
                && e.kind != RoadKind::Highway
                && distance(self.center, a, b) < ALIGN
            {
                return Err("Drag toward the existing street or choose Diamond for a crossing");
            }
            if old_stem > 0. && close([self.center, stem], [a, b], JOIN) {
                return Err("Leave the old T-junction clear of other streets");
            }
            for &piece in &self.graph.edges {
                if interferes(&self.graph, piece, [a, b], e.kind) {
                    return Err("Road in the way. Choose a clear, straight stretch.");
                }
                if e.junction.is_some() && interferes(roads, e, self.graph.ends(piece), piece.kind)
                {
                    return Err(BLOCKED);
                }
                // A perpendicular street can already run exactly through a
                // terminal. Cut it into a T even if it has no node there.
                let p = self.graph.nodes[piece.b];
                if piece.part() == Some(Part::Arm)
                    && distance(p, a, b) < ALIGN
                    && p.distance(a).min(p.distance(b)) >= ALIGN
                {
                    if e.junction.is_some() || p.distance(a).min(p.distance(b)) < JOIN {
                        return Err(BLOCKED);
                    }
                    plan.cuts.push(i);
                    plan.tails.extend([e.a, e.b].map(|n| (n, piece.b, e.kind)));
                }
            }
        }
        for p in city
            .lots
            .iter()
            .map(|l| l.parcel)
            .chain(city.sites.iter().map(|s| s.parcel))
        {
            if local(p.pos, p.pos)
                && ((old_stem > 0. && distance(p.front, self.center, stem) <= 1.)
                    || self.graph.edges.iter().any(|&e| {
                        let [a, b] = self.graph.ends(e);
                        p.touches(a, b, e.kind.width() * 0.5 + 0.1) || distance(p.front, a, b) <= 1.
                    }))
            {
                return Err("Clear plots and facilities from the junction first");
            }
        }

        for (id, &p) in roads.nodes.iter().enumerate() {
            if local(p, p)
                && let Some(i) = self
                    .graph
                    .nodes
                    .iter()
                    .position(|n| p.distance_squared(*n) < ALIGN * ALIGN)
            {
                plan.nodes[i] = id;
            }
        }
        let extra = plan.nodes.iter().filter(|&&id| id == usize::MAX).count();
        if roads.nodes.len() + extra > 500_000
            || roads.edges.len() - plan.cuts.len() + plan.tails.len() + self.graph.edges.len()
                > 131_072
        {
            return Err("Region limit reached. Clear some space first.");
        }
        plan.reused = credit.round() as i64;
        plan.cost -= plan.reused;
        if plan.cost <= 0 || plan.cost > city.cash {
            return Err("Insufficient funds for this junction");
        }
        Ok(plan)
    }

    pub fn build(&self, city: &mut City, land: &Land) -> Result<i64> {
        let mut plan = self.plan(city, land)?;
        let roads = &mut city.roads;
        for (id, &p) in plan.nodes.iter_mut().zip(&self.graph.nodes) {
            if *id == usize::MAX {
                *id = roads.nodes.len();
                roads.nodes.push(p);
            }
        }
        let mut i = 0;
        let mut cuts = plan.cuts.into_iter().peekable();
        roads.edges.retain(|_| {
            let keep = cuts.next_if_eq(&i).is_none();
            i += 1;
            keep
        });
        for (a, terminal, kind) in plan.tails {
            let b = plan.nodes[terminal];
            roads.edges.push(Edge {
                a,
                b,
                kind,
                junction: None,
            });
        }
        for mut e in self.graph.edges.iter().copied() {
            e.a = plan.nodes[e.a];
            e.b = plan.nodes[e.b];
            e.junction.as_mut().unwrap().anchor = plan.nodes[0];
            roads.edges.push(e);
        }
        city.cash -= plan.cost;
        Ok(plan.cost)
    }
}

impl Roads {
    /// Only the optional groups carry additional v1 invariants. Check
    /// topology as well as coordinates so a malformed member cannot leave
    /// a gap, join the two grades or reserve unrelated roads for deletion.
    pub(crate) fn validate_junctions(&self) -> Result<()> {
        if !self.edges.iter().any(|e| e.junction.is_some()) {
            return Ok(());
        }
        let degrees = self.degrees();
        let mut seen = HashSet::new();
        for group in self
            .edges
            .chunk_by(|a, b| a.junction.map(|m| m.anchor) == b.junction.map(|m| m.anchor))
        {
            let first = group[0];
            let Some(member) = first.junction else {
                continue;
            };
            let Part::Main(design) = member.part else {
                return Err(INVALID);
            };
            if member.anchor != first.a || !seen.insert(first.a) {
                return Err(INVALID);
            }
            let [a, b] = self.ends(first);
            let cross = group
                .iter()
                .find(|e| e.kind != RoadKind::Highway && e.part() != Some(Part::Ramp))
                .map_or(RoadKind::Highway, |e| e.kind);
            if cross == RoadKind::Highway && design != Design::Overpass {
                return Err(INVALID);
            }
            let expected = Layout::new(design, (a + b) * 0.5, (b - a).normalize(), cross).graph;
            if group.len() != expected.edges.len() {
                return Err(INVALID);
            }
            let mut bindings = vec![None; expected.nodes.len()];
            for (&e, &model) in group.iter().zip(&expected.edges) {
                if model.kind != e.kind || model.part() != e.part() {
                    return Err(INVALID);
                }
                for (actual, local) in [(e.a, model.a), (e.b, model.b)] {
                    if self.nodes[actual].distance(expected.nodes[local]) > 0.06
                        || bindings[local]
                            .replace(actual)
                            .is_some_and(|old| old != actual)
                    {
                        return Err(INVALID);
                    }
                }
            }
            for (i, n) in expected.degrees().into_iter().enumerate() {
                if n > 1 && degrees[bindings[i].ok_or(INVALID)?] != n {
                    return Err(INVALID);
                }
            }
        }
        Ok(())
    }
}
