//! Editable planar network. Roads are split at every crossing, including
//! T-junctions. Points, not transient edge indices, anchor frontage and stops.
use crate::land::{Land, inside};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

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

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub kind: RoadKind,
}

#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Roads {
    pub nodes: Vec<Vec2>,
    pub edges: Vec<Edge>,
}

pub fn project(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let v = b - a;
    a + v * ((p - a).dot(v) / v.length_squared().max(0.001)).clamp(0., 1.)
}

pub fn distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    project(p, a, b).distance(p)
}

/// A bend is the handle of a quadratic Bézier, set by the third cursor position.
pub fn paths(a: Vec2, b: Vec2, stroke: Stroke, bend: Option<Vec2>) -> Vec<[Vec2; 2]> {
    if a.distance_squared(b) < 16. {
        return Vec::new();
    }
    match stroke {
        Stroke::Line => vec![[a, b]],
        Stroke::Curve => {
            let c = bend.unwrap_or((a + b) * 0.5 + (b - a).perp() * 0.32);
            let count = (((a.distance(c) + b.distance(c)) / 52.).ceil() as usize).clamp(3, 280);
            let at = |i| {
                let t = i as f32 / count as f32;
                a.lerp(c, t).lerp(c.lerp(b, t), t)
            };
            (0..count).map(|i| [at(i), at(i + 1)]).collect()
        }
        Stroke::Blocks => {
            let diff = b - a;
            if diff.x.abs() < 72. || diff.y.abs() < 64. {
                return vec![[a, b]];
            }
            let nx = (diff.x.abs() / 128.).round().max(1.) as usize;
            let nz = (diff.y.abs() / 96.).round().max(1.) as usize;
            let mut lines = Vec::new();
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

pub fn quote(
    land: &Land,
    roads: &Roads,
    lines: &[[Vec2; 2]],
    kind: RoadKind,
) -> Result<i64, &'static str> {
    if lines.is_empty() {
        return Err("Drag a longer road");
    }
    let mut cost = 0.;
    for &[a, b] in lines {
        if !inside(a) || !inside(b) {
            return Err("Road leaves the map");
        }
        let len = a.distance(b);
        if len < 0.4 {
            continue;
        }
        // Repainting the same class is free, including just the shared edge
        // of two neighbourhood grids. Upgrades pay the replacement price.
        let axis = (b - a) / len;
        let mut covered = Vec::new();
        for &e in &roads.edges {
            if e.kind != kind {
                continue;
            }
            let [c, d] = roads.ends(e);
            if (c - a).perp_dot(axis).abs() > 0.08 || (d - a).perp_dot(axis).abs() > 0.08 {
                continue;
            }
            let u = (c - a).dot(axis);
            let v = (d - a).dot(axis);
            let start = u.min(v).max(0.);
            let end = u.max(v).min(len);
            if start < end {
                covered.push((start, end));
            }
        }
        let parts = (len / 12.).ceil().max(1.) as usize;
        let step = len / parts as f32;
        let mut last = grade(land, a);
        for i in 1..=parts {
            let p = a.lerp(b, i as f32 / parts as f32);
            let h = grade(land, p);
            if (h - last).abs() > step * 0.23 + 0.15 {
                return Err("Slope too steep. Follow the contour.");
            }
            let end = i as f32 * step;
            let prev = (i - 1) as f32 * step;
            let reused: f32 = covered
                .iter()
                .map(|(u, v)| (end.min(*v) - prev.max(*u)).max(0.))
                .sum();
            if step - reused > 0.001 {
                cost += kind.cost() * (step - reused) * if land.height(p) < 1. { 3.8 } else { 1. };
            }
            last = h;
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
        let q = if grid { (p / 16.).round() * 16. } else { p };
        let mut best = range * range;
        let mut node = None;
        for e in &self.edges {
            for pt in self.ends(*e) {
                if pt.distance_squared(p) < best {
                    best = pt.distance_squared(p);
                    node = Some(pt);
                }
            }
        }
        if let Some(pt) = node {
            return pt;
        }
        if let Some((k, _)) = self.closest(p, range) {
            let [a, b] = self.ends(self.edges[k]);
            return project(q, a, b);
        }
        q
    }

    fn node(&mut self, p: Vec2) -> usize {
        if let Some(i) = self.nodes.iter().position(|v| v.distance_squared(p) < 0.16) {
            return i;
        }
        self.nodes.push(p);
        self.nodes.len() - 1
    }

    fn chain(
        &mut self,
        start: Vec2,
        end: Vec2,
        points: &mut Vec<Vec2>,
        kind: RoadKind,
        replace: bool,
    ) {
        let v = end - start;
        points.sort_by(|a, b| a.dot(v).total_cmp(&b.dot(v)));
        points.dedup_by(|a, b| a.distance_squared(*b) < 0.16);
        for pair in points.windows(2) {
            let a = self.node(pair[0]);
            let b = self.node(pair[1]);
            if a == b {
                continue;
            }
            if replace
                && let Some(e) = self
                    .edges
                    .iter_mut()
                    .find(|e| (e.a == a && e.b == b) || (e.a == b && e.b == a))
            {
                e.kind = kind;
                continue;
            }
            self.edges.push(Edge { a, b, kind });
        }
    }

    pub fn build(&mut self, lines: &[[Vec2; 2]], kind: RoadKind) {
        for &[a, b] in lines {
            let u = b - a;
            if u.length_squared() < 0.16 {
                continue;
            }
            let mut cuts = vec![a, b];
            let old = std::mem::take(&mut self.edges);
            self.edges = Vec::with_capacity(old.len() + 4);
            for e in old {
                let [c, d] = self.ends(e);
                if (a.min(b) - c.max(d)).max_element() > 0.1
                    || (c.min(d) - a.max(b)).max_element() > 0.1
                {
                    self.edges.push(e);
                    continue;
                }
                let v = d - c;
                let cross = u.perp_dot(v);
                let mut split = Vec::new();
                if cross.abs() > 0.00001 * u.length() * v.length() {
                    let t = (c - a).perp_dot(v) / cross;
                    let r = (c - a).perp_dot(u) / cross;
                    if (-1e-5..=1.00001).contains(&t) && (-1e-5..=1.00001).contains(&r) {
                        let p = c + v * r.clamp(0., 1.);
                        cuts.push(p);
                        if p.distance_squared(c) >= 0.16 && p.distance_squared(d) >= 0.16 {
                            split.push(p);
                        }
                    }
                } else if (c - a).perp_dot(u).abs() / u.length() < 0.09 {
                    for p in [a, b] {
                        if distance(p, c, d) < 0.1 {
                            split.push(p);
                        }
                    }
                    for p in [c, d] {
                        if distance(p, a, b) < 0.1 {
                            cuts.push(p);
                        }
                    }
                }
                if split.is_empty() {
                    self.edges.push(e);
                } else {
                    split.extend([c, d]);
                    self.chain(c, d, &mut split, e.kind, false);
                }
            }
            self.chain(a, b, &mut cuts, kind, true);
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
mod tests {
    use super::*;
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
        assert_eq!(g.nodes.len(), 25);
        assert_eq!(g.edges.len(), 40);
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
