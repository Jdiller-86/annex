//! Problems drawn where they happen. Every failing frontage and overloaded
//! street becomes one located issue. A town with one problem gets one marker,
//! which points at a real building or road. It splits only across a city too
//! large to see at once, or right beside the buildings.
use super::*;
use crate::{
    city::City,
    simulation::{ADEQUATE, Simulation},
};
use glam::Vec2;
use std::collections::HashMap;

/// In order of urgency. A lot with several problems leads with the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trouble {
    Access,
    Power,
    Water,
    Traffic,
    Waste,
    Pollution,
    Health,
    School,
    Fire,
    Police,
}
pub const TROUBLES: [Trouble; 10] = [
    Trouble::Access,
    Trouble::Power,
    Trouble::Water,
    Trouble::Traffic,
    Trouble::Waste,
    Trouble::Pollution,
    Trouble::Health,
    Trouble::School,
    Trouble::Fire,
    Trouble::Police,
];
pub const CIVIC: [Trouble; 4] = [
    Trouble::School,
    Trouble::Health,
    Trouble::Fire,
    Trouble::Police,
];
/// Match the advisor: a handful of remote homes is not a service gap.
pub const UNDERSERVED: usize = 24;

impl Trouble {
    pub fn layer(self) -> Layer {
        match self {
            Self::Access | Self::Traffic => Layer::Traffic,
            Self::Power => Layer::Power,
            Self::Water => Layer::Water,
            Self::Waste => Layer::Waste,
            Self::Pollution => Layer::Pollution,
            Self::Health => Layer::Health,
            Self::School => Layer::School,
            Self::Fire => Layer::Fire,
            Self::Police => Layer::Police,
        }
    }
    pub fn critical(self) -> bool {
        self <= Self::Water
    }
    pub fn tint(self) -> Color {
        if self.critical() {
            Color::from_rgb(240, 82, 68)
        } else {
            Color::from_rgb(247, 178, 62)
        }
    }
    fn civic(layer: Layer) -> Self {
        match layer {
            Layer::Health => Self::Health,
            Layer::Fire => Self::Fire,
            Layer::Police => Self::Police,
            _ => Self::School,
        }
    }
    /// What the player reads beside one building.
    pub fn title(self) -> &'static str {
        match self {
            Self::Access => "No road access",
            Self::Power => "Not enough power",
            Self::Water => "Not enough water",
            Self::Traffic => "Traffic jam",
            Self::Waste => "Waste piling up",
            Self::Pollution => "Polluted homes",
            Self::Health => "Poor clinic access",
            Self::School => "Poor school access",
            Self::Fire => "Low fire cover",
            Self::Police => "Low police cover",
        }
    }
    fn effect(self) -> &'static str {
        match self {
            Self::Access => "Nobody can move in without a street.",
            Self::Power | Self::Water => "People leave and nothing new is built.",
            Self::Traffic => "Slow streets lower land value nearby.",
            Self::Waste => "Occupancy falls and growth stops.",
            Self::Pollution => "Dirty air keeps land value down.",
            Self::School => "Training slows and offices struggle to grow.",
            Self::Health => "Residents are more likely to get sick.",
            Self::Fire => "Buildings here face greater fire risk.",
            Self::Police => "Crime risk rises without patrols.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Lot(usize),
    Road(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Issue {
    pub kind: Trouble,
    pub place: Place,
    pub at: Vec2,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Critical,
    Off,
}
impl Filter {
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Critical,
            Self::Critical => Self::Off,
            Self::Off => Self::All,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Critical => "Urgent",
            Self::Off => "Hidden",
        }
    }
}

#[derive(Clone, Debug)]
struct Cluster {
    kind: Trouble,
    // The marker points at this issue: the worst, unless it is out of sight.
    lead: usize,
    members: std::ops::Range<usize>,
}

#[derive(Clone, Copy)]
struct Marker {
    center: Pos2,
    radius: f32,
    cluster: usize,
}

#[derive(Default)]
pub struct Board {
    pub filter: Filter,
    pub issues: Vec<Issue>,
    revision: Option<u64>,
    grouped: Option<(u64, i32, Filter, Layer)>,
    order: Vec<usize>,
    clusters: Vec<Cluster>,
    markers: Vec<Marker>,
    // Where each marker stood. It stays there while its problem lasts.
    stands: Vec<(Trouble, Place)>,
    roofs: HashMap<usize, f32>,
    roofs_at: u64,
    pub hover: Option<usize>,
    pressed: Option<usize>,
    /// An opened marker follows its building, not a cluster number that a
    /// simulation step or a zoom could reassign.
    pub open: Option<(Trouble, Place)>,
    // Neighbourhoods an alert or its Next button has already visited.
    tour: Option<(Trouble, Vec<(i32, i32)>)>,
}

/// About six city blocks. Fixing one spot normally helps all of it.
fn area(p: Vec2) -> (i32, i32) {
    let c = (p / 384.).floor();
    (c.x as i32, c.y as i32)
}

fn survey(city: &City, sim: &Simulation) -> Vec<Issue> {
    let mut issues = Vec::new();
    let civic = sim.stats.underserved > UNDERSERVED;
    for (i, (lot, c)) in city.lots.iter().zip(&sim.conditions).enumerate() {
        let mut add = |kind, weight| {
            issues.push(Issue {
                kind,
                place: Place::Lot(i),
                at: lot.parcel.pos,
                weight,
            })
        };
        if !c.access {
            add(Trouble::Access, 1.);
            continue;
        }
        for (kind, supply) in [Trouble::Power, Trouble::Water, Trouble::Waste]
            .into_iter()
            .zip(c.supply)
        {
            // Bare land produces no rubbish worth a warning.
            if supply < ADEQUATE && (kind != Trouble::Waste || lot.stage > 0) {
                add(kind, 1. - supply);
            }
        }
        if lot.zone == Zone::Housing && lot.stage > 0 {
            if c.pollution > 0.32 {
                add(Trouble::Pollution, c.pollution);
            }
            if civic
                && lot.occupied > 0
                && let Some(service) = c.service_gap(city)
            {
                add(
                    Trouble::civic(Layer::for_service(service)),
                    1. - c.reach(service),
                );
            }
        }
    }
    for (i, (edge, &load)) in city.roads.edges.iter().zip(&sim.network.load).enumerate() {
        if load > 1. {
            let [a, b] = city.roads.ends(*edge);
            issues.push(Issue {
                kind: Trouble::Traffic,
                place: Place::Road(i),
                at: (a + b) * 0.5,
                weight: load,
            });
        }
    }
    issues
}

impl Board {
    pub fn reset(&mut self) {
        *self = Self {
            filter: self.filter,
            ..Default::default()
        };
    }

    pub fn refresh(&mut self, city: &City, sim: &Simulation) {
        if self.revision == Some(sim.revision) {
            return;
        }
        let issues = survey(city, sim);
        self.revision = Some(sim.revision);
        if issues == self.issues {
            if let Some((revision, ..)) = &mut self.grouped {
                *revision = sim.revision;
            }
            return;
        }
        self.issues = issues;
        self.grouped = None;
        if let Some((kind, place)) = self.open
            && !self
                .issues
                .iter()
                .any(|i| i.kind == kind && i.place == place)
        {
            self.open = None;
        }
    }

    #[cfg(test)]
    pub fn count(&self, kind: Trouble) -> usize {
        self.issues.iter().filter(|i| i.kind == kind).count()
    }

    /// Groups and addresses actually drawn on the current frame.
    pub(crate) fn shown(&self, kind: Trouble) -> (usize, usize) {
        self.markers
            .iter()
            .map(|marker| &self.clusters[marker.cluster])
            .filter(|c| c.kind == kind)
            .fold((0, 0), |(n, homes), c| (n + 1, homes + c.members.len()))
    }

    fn visible(&self, kind: Trouble, layer: Layer) -> bool {
        match self.filter {
            Filter::Off => return false,
            Filter::Critical if !kind.critical() => return false,
            _ => {}
        }
        // A data map only answers its own question.
        layer == Layer::None || kind.layer() == layer
    }

    /// Join issues of a kind which lie close together. The groups depend on
    /// the zoom level alone, so markers hold still during a pan.
    /// Level zero keeps each building separate.
    fn group(&mut self, level: i32, layer: Layer) {
        let key = (self.revision.unwrap_or(0), level, self.filter, layer);
        if self.grouped == Some(key) {
            return;
        }
        self.grouped = Some(key);
        self.hover = None;
        self.order.clear();
        self.clusters.clear();
        let mut by_kind: Vec<_> = (0..self.issues.len())
            .filter(|&i| self.visible(self.issues[i].kind, layer))
            .collect();
        by_kind.sort_by_key(|&i| self.issues[i].kind);
        for same in by_kind.chunk_by(|&a, &b| self.issues[a].kind == self.issues[b].kind) {
            for mut members in self.neighbourhoods(same, level) {
                // Match the survey order within a cluster, regardless of the
                // spatial split. No second citywide sort or index is needed.
                members.sort_unstable();
                let start = self.order.len();
                self.order.extend(members);
                let chunk = &self.order[start..];
                let n = chunk.len();
                let center = chunk.iter().map(|&i| self.issues[i].at).sum::<Vec2>() / n as f32;
                let worst = chunk
                    .iter()
                    .map(|&i| self.issues[i].weight)
                    .fold(0., f32::max);
                let lead = chunk
                    .iter()
                    .copied()
                    .filter(|&i| self.issues[i].weight >= worst - 0.01)
                    .min_by(|&a, &b| {
                        let d = |i: usize| self.issues[i].at.distance_squared(center);
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap();
                let lead = chunk
                    .iter()
                    .copied()
                    .find(|&i| {
                        let issue = &self.issues[i];
                        self.stands.contains(&(issue.kind, issue.place))
                    })
                    .unwrap_or(lead);
                self.clusters.push(Cluster {
                    kind: self.issues[lead].kind,
                    lead,
                    members: start..start + n,
                });
            }
        }
        // Urgent, widespread and overloaded places claim screen space first.
        let issues = &self.issues;
        self.clusters.sort_by(|a, b| {
            let size = |c: &Cluster| match c.kind {
                Trouble::Traffic => issues[c.lead].weight * 8.,
                _ => c.members.len() as f32,
            };
            (!a.kind.critical())
                .cmp(&!b.kind.critical())
                .then(size(b).total_cmp(&size(a)))
                .then(a.lead.cmp(&b.lead))
        });
    }

    fn neighbourhoods(&self, same: &[usize], level: i32) -> Vec<Vec<usize>> {
        if level == 0 {
            return same.iter().map(|&i| vec![i]).collect();
        }
        // A gap of two blocks separates one town from the next. From higher
        // up, wider gaps close as well.
        let gap = (16 << level).max(240) as f32;
        let span = (128 << level).max(1100) as f32;
        let cell = |i: usize| {
            let c = (self.issues[i].at / gap).floor();
            (c.x as i32, c.y as i32)
        };
        let mut cells: std::collections::BTreeMap<(i32, i32), Vec<usize>> = Default::default();
        for &i in same {
            cells.entry(cell(i)).or_default().push(i);
        }
        let mut sets = Vec::new();
        while let Some((first, members)) = cells.pop_first() {
            let mut set = members;
            let mut open = vec![first];
            while let Some((x, y)) = open.pop() {
                for q in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (x + a, y + b))) {
                    if let Some(more) = cells.remove(&q) {
                        set.extend(more);
                        open.push(q);
                    }
                }
            }
            self.divide(set, span, &mut sets);
        }
        sets
    }

    /// Halve a group until each part fits comfortably in the picture.
    fn divide(&self, set: Vec<usize>, span: f32, out: &mut Vec<Vec<usize>>) {
        let at = |i: usize| self.issues[i].at;
        let lo = set.iter().map(|&i| at(i)).reduce(Vec2::min).unwrap();
        let hi = set.iter().map(|&i| at(i)).reduce(Vec2::max).unwrap();
        let size = hi - lo;
        if size.max_element() <= span {
            out.push(set);
            return;
        }
        let axis = usize::from(size.y > size.x);
        let middle = (lo[axis] + hi[axis]) * 0.5;
        let (a, b): (Vec<_>, Vec<_>) = set.into_iter().partition(|&i| at(i)[axis] < middle);
        self.divide(a, span, out);
        self.divide(b, span, out);
    }

    fn members(&self, cluster: usize) -> impl Iterator<Item = &Issue> {
        self.order[self.clusters[cluster].members.clone()]
            .iter()
            .map(|&i| &self.issues[i])
    }

    /// The marker which currently contains an opened building.
    fn holding(&self, kind: Trouble, place: Place) -> Option<usize> {
        self.clusters.iter().position(|c| {
            c.kind == kind
                && self.order[c.members.clone()]
                    .iter()
                    .any(|&i| self.issues[i].place == place)
        })
    }

    fn hit(&self, at: Pos2) -> Option<usize> {
        self.markers
            .iter()
            .find(|m| m.center.distance(at) <= m.radius + 3.)
            .map(|m| m.cluster)
    }

    /// One representative per neighbourhood, worst first, for touring a
    /// citywide problem without visiting the same block twice.
    pub fn stops(&self, kinds: &[Trouble]) -> Vec<Issue> {
        let mut areas: HashMap<(i32, i32), (f32, usize, usize)> = HashMap::new();
        for (i, issue) in self.issues.iter().enumerate() {
            if !kinds.contains(&issue.kind) {
                continue;
            }
            let area = areas.entry(area(issue.at)).or_insert((0., i, 0));
            area.2 += 1;
            if issue.weight > area.0 {
                (area.0, area.1) = (issue.weight, i);
            }
        }
        let mut list: Vec<_> = areas.into_values().collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.2.cmp(&a.2)).then(a.1.cmp(&b.1)));
        list.into_iter().map(|(_, i, _)| self.issues[i]).collect()
    }
}

/// Compact pictograms, drawn as strokes so they stay sharp at any DPI.
pub(super) fn glyph(p: &Painter, c: Pos2, kind: Trouble, s: f32, fg: Color) {
    let at = |x: f32, y: f32| c + vec2(x, y) * s;
    let stroke = Stroke::new(1.9 * s, fg);
    let path = |pts: &[(f32, f32)], closed: bool| {
        let pts = pts.iter().map(|&(x, y)| at(x, y)).collect();
        p.add(if closed {
            egui::Shape::closed_line(pts, stroke)
        } else {
            egui::Shape::line(pts, stroke)
        });
    };
    let solid = |pts: &[(f32, f32)]| {
        p.add(egui::Shape::convex_polygon(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            fg,
            Stroke::NONE,
        ));
    };
    match kind {
        Trouble::Power => {
            solid(&[(2.4, -9.), (-5.4, 1.6), (0.6, 1.6)]);
            solid(&[(-2.4, 9.), (5.4, -1.6), (-0.6, -1.6)]);
        }
        Trouble::Water => {
            p.circle_filled(at(0., 2.6), 5.2 * s, fg);
            solid(&[(0., -8.6), (4.75, 0.6), (-4.75, 0.6)]);
        }
        Trouble::Access => {
            path(&[(-3.4, -8.), (-6., 8.)], false);
            path(&[(3.4, -8.), (6., 8.)], false);
            path(&[(-8., 5.), (8., -5.)], false);
        }
        Trouble::Traffic => {
            // The back of a stopped car.
            path(&[(-5., -1.), (-3.6, -6.2), (3.6, -6.2), (5., -1.)], false);
            p.rect_filled(
                Rect::from_center_size(at(0., 1.8), vec2(15., 6.8) * s),
                2. * s,
                fg,
            );
            for x in [-4.8, 4.8] {
                p.rect_filled(
                    Rect::from_center_size(at(x, 6.2), vec2(3.2, 4.) * s),
                    0.8 * s,
                    fg,
                );
                p.circle_filled(at(x, 1.4), 1.4 * s, kind.tint());
            }
        }
        Trouble::Waste => {
            path(&[(-5., -3.6), (-3.8, 7.6), (3.8, 7.6), (5., -3.6)], true);
            path(&[(-7., -4.), (7., -4.)], false);
            path(&[(-2.2, -7.), (2.2, -7.)], false);
        }
        Trouble::Pollution => {
            for (x, y, r) in [(-4., 1.6, 3.9), (1., -2.4, 4.8), (5., 2., 3.5)] {
                p.circle_filled(at(x, y), r * s, fg);
            }
            p.rect_filled(
                Rect::from_center_size(at(0.4, 3.4), vec2(9.6, 4.2) * s),
                0,
                fg,
            );
        }
        Trouble::Health => {
            for size in [vec2(5., 15.), vec2(15., 5.)] {
                p.rect_filled(Rect::from_center_size(c, size * s), 1.2 * s, fg);
            }
        }
        Trouble::School => {
            solid(&[(0., -7.), (9., -2.4), (0., 2.2), (-9., -2.4)]);
            path(
                &[(-5., 0.8), (-5., 5.), (0., 7.2), (5., 5.), (5., 0.8)],
                false,
            );
        }
        Trouble::Fire => {
            solid(&[(0.6, -9.), (5.6, 1.2), (4.4, 6.), (-4.4, 6.), (-5.4, 0.6)]);
            p.circle_filled(at(0., 3.8), 5.2 * s, fg);
        }
        Trouble::Police => {
            solid(&[
                (0., -8.4),
                (7.2, -5.6),
                (6.4, 2.6),
                (0., 8.6),
                (-6.4, 2.6),
                (-7.2, -5.6),
            ]);
        }
    }
}

fn overload(x: f32) -> String {
    format!("{}%", (x * 100.).round() as i32)
}

fn compact(n: usize) -> String {
    if n < 1000 {
        n.to_string()
    } else {
        format!("{:.1}k", n as f32 / 1000.)
    }
}

pub(super) fn project(vp: glam::Mat4, near: f32, screen: Rect, p: glam::Vec3) -> Option<Pos2> {
    let clip = vp * p.extend(1.);
    (clip.w > near)
        .then(|| screen.center() + screen.size() * vec2(clip.x / clip.w, -clip.y / clip.w) * 0.5)
}

impl Game {
    fn roof(&mut self, place: Place, at: Vec2) -> f32 {
        if self.problems.roofs_at != self.scene.revision {
            self.problems.roofs.clear();
            self.problems.roofs_at = self.scene.revision;
        }
        let Place::Lot(i) = place else {
            return self.land.ground(at).y.max(0.) + 2.;
        };
        if let Some(&y) = self.problems.roofs.get(&i) {
            return y;
        }
        let tag = crate::overlay::LOTS + i as u32;
        let base = self.land.ground(at).y;
        let top = self.scene.chunks[crate::land::chunk_index(at)]
            .buildings
            .iter()
            .filter(|p| p.data.tag == tag)
            .map(|p| p.data.origin[1] + p.data.scale[1])
            .fold(base, f32::max);
        self.problems.roofs.insert(i, top);
        top
    }

    pub(super) fn problem_markers(&mut self, ui: &mut Ui, screen: Rect) {
        self.problems.markers.clear();
        self.problems.refresh(&self.city, &self.simulation);
        let layer = self.overlay;
        let busy = matches!(
            self.tools.pane,
            Pane::Districts | Pane::Transit | Pane::Region
        );
        if busy || self.problems.filter == Filter::Off {
            self.problems.hover = None;
            return;
        }
        // Level zero needs room for a marker on every building. A little
        // hysteresis stops groups from changing back and forth on a zoom.
        let metres = 2. * self.camera.distance * 24.5f32.to_radians().tan() / screen.height();
        let ideal = (metres * 200. / 32.).log2();
        let previous = self.problems.grouped.map(|(_, level, ..)| level);
        let level = match previous {
            Some(n) if (ideal - n as f32).abs() < 0.72 => n,
            _ => ideal.round().clamp(0., 9.) as i32,
        };
        self.problems.group(level.max(0), layer);
        let building = self.tools.current != Tool::Inspect;
        let p = ui.painter().clone();
        let pointer = (self.cursor != Vec2::NEG_ONE && !self.pan && !self.orbit)
            .then(|| pos2(self.cursor.x, self.cursor.y) / self.tools.pixels)
            .filter(|at| !self.tools.blocks.iter().any(|r| r.contains(*at)));
        let open = self
            .problems
            .open
            .and_then(|(kind, place)| self.problems.holding(kind, place));
        let mut queue: Vec<_> = (0..self.problems.clusters.len()).collect();
        if let Some(n) = open {
            queue.retain(|&i| i != n);
            queue.insert(0, n);
        }
        let pinned = self.tools.problem.map(|p| match p {
            crate::tools::Problem::Link { index, .. } => Place::Road(index),
            crate::tools::Problem::Parcel(_, i) => Place::Lot(i),
        });
        let size = (screen.size() * self.tools.pixels).round();
        let view = self.view([size.x as u32, size.y as u32]);
        let (vp, near) = (view.vp, view.near);
        let center = self.land.ground(self.camera.focus);
        let mut taken: Vec<Rect> = Vec::new();
        let mut shown = [0; TROUBLES.len()];
        self.problems.stands.clear();
        for id in queue {
            let c = self.problems.clusters[id].clone();
            if shown[c.kind as usize] >= if c.kind.critical() { 12 } else { 7 } {
                continue;
            }
            // A town wider than the picture keeps its marker in view.
            let focus = self.camera.focus;
            let inside = |at: Vec2| {
                let p = project(vp, near, screen, self.land.ground(at));
                p.is_some_and(|p| screen.shrink(60.).contains(p))
            };
            let mut stand = c.lead;
            if c.members.len() > 1 && !inside(self.problems.issues[stand].at) {
                let at = |i: usize| self.problems.issues[i].at;
                stand = self.problems.order[c.members.clone()]
                    .iter()
                    .copied()
                    .min_by(|&a, &b| {
                        let d = |i| at(i).distance_squared(focus);
                        d(a).total_cmp(&d(b))
                    })
                    .filter(|&i| inside(at(i)))
                    .unwrap_or(stand);
                self.problems.clusters[id].lead = stand;
            }
            let mut lead = self.problems.issues[stand];
            if open == Some(id)
                && let Some((_, place)) = self.problems.open
                && let Some(chosen) = self.problems.members(id).find(|i| i.place == place)
            {
                lead = *chosen;
            }
            if pinned == Some(lead.place) {
                continue;
            }
            let ground = self.land.ground(lead.at);
            // Reject the far side of the map before measuring its roofs.
            let Some(foot) = project(vp, near, screen, ground) else {
                continue;
            };
            // Distant streets shrink to nothing near the horizon. Their
            // markers would only pile up in a row along the top edge.
            let range = ground.distance(center);
            if !screen.expand(160.).contains(foot) || range > self.camera.distance * 1.9 {
                continue;
            }
            let y = self.roof(lead.place, lead.at);
            let Some(tip) = project(vp, near, screen, ground.with_y(y)) else {
                continue;
            };
            if self.tools.blocks.iter().any(|r| r.contains(tip)) {
                continue;
            }
            let n = c.members.len();
            let radius = if n == 1 {
                15.
            } else {
                (15. + (n as f32).log10() * 3.4).min(24.)
            };
            let home = tip - vec2(0., radius + 13.);
            let badge = if c.kind == Trouble::Traffic {
                Some(overload(lead.weight))
            } else {
                (n > 1).then(|| compact(n))
            }
            .map(|value| p.layout_no_wrap(value, FontId::proportional(12.), PAPER));
            let pill = badge.as_ref().map(|galley| {
                Rect::from_min_size(
                    pos2(radius * 0.5, -radius - 9.),
                    galley.size() + vec2(9., 2.),
                )
            });
            let spot = [0., radius * 2.2, -radius * 2.2]
                .into_iter()
                .find_map(|dx| {
                    let center = home + vec2(dx, 0.);
                    let mut bounds = Rect::from_center_size(center, vec2(2., 2.) * (radius + 2.));
                    if let Some(pill) = pill {
                        bounds |= pill.translate(center.to_vec2());
                    }
                    (screen.contains_rect(bounds)
                        && !self.tools.blocks.iter().any(|r| r.intersects(bounds))
                        && !taken.iter().any(|r| r.intersects(bounds)))
                    .then_some((center, bounds))
                });
            let Some((center, bounds)) = spot else {
                continue;
            };
            taken.push(bounds);
            let hovered = !building && pointer.is_some_and(|at| at.distance(center) <= radius + 3.);
            let focus = hovered || open == Some(id);
            let fade = |c: Color| if building { c.gamma_multiply(0.62) } else { c };
            let tint = fade(c.kind.tint());
            let ink = fade(INK);
            for (width, color) in [(4.5, ink), (2., tint)] {
                p.line_segment([center, tip], Stroke::new(width, color));
            }
            for (size, color) in [(8., ink), (5., tint)] {
                p.rect_filled(Rect::from_center_size(tip, vec2(size, size)), 0, color);
            }
            let plate = Rect::from_center_size(center, vec2(radius, radius) * 2.);
            if c.kind.critical() && !building {
                let beat = (self.seconds * 0.62 + stand as f32 * 0.137).fract();
                p.rect_stroke(
                    plate.expand(beat * 11.),
                    0,
                    Stroke::new(2., c.kind.tint().gamma_multiply(0.62 * (1. - beat))),
                    StrokeKind::Outside,
                );
            }
            let shadow = plate.translate(vec2(2., 3.)).expand(2.);
            p.rect_filled(shadow, 0, Color::from_black_alpha(80));
            if focus {
                p.rect_filled(plate.expand(3.), 0, PAPER);
            }
            tile(&p, plate.expand(1.), tint);
            let fg = if c.kind.critical() {
                Color::WHITE
            } else {
                Color::from_rgb(46, 32, 12)
            };
            glyph(&p, center, c.kind, radius / 17., fade(fg));
            if let (Some(galley), Some(pill)) = (badge, pill) {
                let pill = pill.translate(center.to_vec2());
                p.rect_filled(pill.expand(1.), 0, tint);
                p.rect_filled(pill, 0, ink);
                p.galley_with_override_text_color(
                    pill.center() - galley.size() * 0.5,
                    galley,
                    fade(PAPER),
                );
            }
            shown[c.kind as usize] += 1;
            self.problems.stands.push((lead.kind, lead.place));
            self.problems.markers.push(Marker {
                center,
                radius,
                cluster: id,
            });
            // Later markers then leave room for the open card.
            if open == Some(id) && !building {
                self.problem_card(ui, screen, id, true);
            }
        }
        self.problems.hover = pointer
            .filter(|_| !building)
            .and_then(|at| self.problems.hit(at));
        if self.problems.hover.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if let Some(id) = self.problems.hover.filter(|&id| open != Some(id)) {
            self.problem_card(ui, screen, id, false);
        }
    }

    fn advice(&self, issue: Issue) -> (String, String) {
        let sim = &self.simulation;
        match (issue.kind, issue.place) {
            (Trouble::Power | Trouble::Water | Trouble::Waste, Place::Lot(i)) => {
                let service = issue.kind.layer().service().unwrap();
                let Some((need, have)) = sim.network_usage(i, service.index()) else {
                    return (String::new(), "Reconnect this frontage.".into());
                };
                let units = self.city.council.yield_for(service)[service.index()];
                let n = need.saturating_sub(have).div_ceil(units).max(1);
                let noun = match service {
                    Service::Power => "power plant",
                    Service::Water => "water tower",
                    _ => "recycling centre",
                };
                (
                    format!("These streets need {}, have {}", number(need), number(have)),
                    format!("Add {} on connected roads.", counted(n as usize, noun)),
                )
            }
            (Trouble::Traffic, Place::Road(i)) => {
                let kind = self.city.roads.edges[i].kind;
                (
                    format!("{} at {} of capacity", kind.name(), overload(issue.weight)),
                    if kind == RoadKind::Street {
                        "Widen it, or give drivers another route.".into()
                    } else {
                        "Add transit or a parallel road.".into()
                    },
                )
            }
            (Trouble::Access, _) => (
                "The street in front is missing".into(),
                "Draw a street along these plots.".into(),
            ),
            (Trouble::Pollution, _) => (
                format!("Pollution is {} here", percent(issue.weight)),
                "Move industry, power and waste further away.".into(),
            ),
            (kind, _) => {
                let service = kind.layer().service().unwrap();
                (
                    format!(
                        "Local {} coverage {}",
                        kind.layer().name().to_lowercase(),
                        percent(1. - issue.weight)
                    ),
                    format!(
                        "Build a {} within {} m.",
                        match service {
                            Service::Police => "police station".into(),
                            _ => service.name().to_lowercase(),
                        },
                        service.radius()
                    ),
                )
            }
        }
    }

    fn problem_card(&mut self, ui: &mut Ui, screen: Rect, id: usize, open: bool) {
        let Some(marker) = self
            .problems
            .markers
            .iter()
            .copied()
            .find(|m| m.cluster == id)
        else {
            return;
        };
        let c = self.problems.clusters[id].clone();
        let mut issue = self.problems.issues[c.lead];
        if open
            && let Some((_, place)) = self.problems.open
            && let Some(chosen) = self.problems.members(id).find(|i| i.place == place)
        {
            issue = *chosen;
        }
        let n = c.members.len();
        let (detail, fix) = self.advice(issue);
        let title = if n == 1 {
            c.kind.title().to_owned()
        } else {
            let noun = match c.kind {
                Trouble::Traffic => "street",
                Trouble::Pollution
                | Trouble::Health
                | Trouble::School
                | Trouble::Fire
                | Trouble::Police => "home",
                _ => "plot",
            };
            format!("{}   ·   {}", c.kind.title(), counted(n, noun))
        };
        let height = if open { 142. } else { 106. };
        let size = vec2(316., height);
        // Prefer a side so the marker and the building under it stay in view.
        let gap = vec2(marker.radius + 34. + size.x * 0.5, 0.);
        let area = screen.shrink2(size * 0.5 + vec2(8., 8.));
        let Some(card) = [gap, -gap]
            .into_iter()
            .flat_map(|d| [0., 46., -46., 92.].map(|dy| marker.center + d + vec2(0., dy)))
            .map(|at| Rect::from_center_size(area.clamp(at), size))
            .find(|r| {
                !r.expand(4.).contains(marker.center)
                    && !self
                        .tools
                        .blocks
                        .iter()
                        .any(|b| b.expand(5.).intersects(*r))
            })
        else {
            return;
        };
        let p = ui.painter().clone();
        if open {
            self.card(ui, card);
        } else {
            panel(&p, card);
        }
        let x = card.left() + 16.;
        let y = card.top();
        title_bar(&p, card, y + 38.);
        let key = rect(x + 1., y + 10., 22., 22.);
        tile(&p, key, c.kind.tint());
        let fg = if c.kind.critical() { Color::WHITE } else { INK };
        glyph(&p, key.center(), c.kind, 0.52, fg);
        well(&p, rect(card.left() + 8., y + 42., card.width() - 16., 56.));
        label(&p, x + 31., y + 21., title, 16., PAPER);
        label(&p, x, y + 53., detail, 13.5, PAPER);
        label(&p, x, y + 70., c.kind.effect(), 13.5, SOFT);
        label(&p, x, y + 87., fix, 13.5, GOOD);
        if !open {
            return;
        }
        let action = match c.kind {
            Trouble::Access => "Draw a street",
            Trouble::Traffic => "Fix this road",
            Trouble::Pollution => "See pollution map",
            Trouble::Power => "Place power plant",
            Trouble::Water => "Place water tower",
            Trouble::Waste => "Place recycling",
            Trouble::Health => "Place clinic",
            Trouble::School => "Place school",
            Trouble::Fire => "Place fire station",
            Trouble::Police => "Place police",
        };
        let y = y + 102.;
        if button(ui, rect(x, y, 158., 30.), action, true, GOLD) {
            self.problems.open = None;
            self.show_problem(c.kind, issue.place);
            return;
        }
        let stops = self.problems.stops(&[c.kind]).len();
        if stops > 1 && button(ui, rect(x + 164., y, 72., 30.), "Next  ›", false, GOLD) {
            if let Some(issue) = self.next_stop(&[c.kind]) {
                self.visit(issue.kind, issue.place);
            }
            return;
        }
        if button(ui, rect(card.right() - 58., y, 44., 30.), "×", false, GOLD) {
            self.problems.open = None;
        }
    }

    /// The worst neighbourhood not yet visited. New trouble moves ahead of
    /// lesser places, and the tour starts again when every area was seen.
    pub(super) fn next_stop(&mut self, kinds: &[Trouble]) -> Option<Issue> {
        self.problems.refresh(&self.city, &self.simulation);
        let stops = self.problems.stops(kinds);
        let mut seen = match self.problems.tour.take() {
            Some((kind, seen)) if kind == kinds[0] => seen,
            _ => Vec::new(),
        };
        let fresh = stops.iter().find(|i| !seen.contains(&area(i.at)));
        if fresh.is_none() {
            seen.clear();
        }
        let issue = *fresh.or(stops.first())?;
        seen.push(area(issue.at));
        self.problems.tour = Some((kinds[0], seen));
        Some(issue)
    }

    pub(super) fn tour_status(&self, kinds: &[Trouble]) -> Option<String> {
        let (kind, seen) = self.problems.tour.as_ref()?;
        if *kind != kinds[0] {
            return None;
        }
        let total = self.problems.stops(kinds).len();
        (total > 1).then(|| {
            format!(
                "Area {} of {total}. Click for the next.",
                seen.len().min(total)
            )
        })
    }

    /// Show the data map, arm the tool which fixes this issue and pin the
    /// exact building or road it was raised for.
    pub(super) fn show_problem(&mut self, kind: Trouble, place: Place) {
        use crate::tools::Problem;
        let layer = kind.layer();
        self.overlay = layer;
        let i = match place {
            Place::Road(index) => {
                let edge = self.city.roads.edges[index];
                let ends = self.city.roads.ends(edge);
                self.tools.stroke = Mode::Line;
                let upgrade_cost = (edge.kind == RoadKind::Street)
                    .then(|| {
                        self.city
                            .road_plan(&self.land, &[ends], RoadKind::Avenue)
                            .ok()
                            .map(|plan| plan.cost)
                    })
                    .flatten();
                if self.city.tool_lock(Tool::Road(RoadKind::Avenue)).is_some() {
                    self.tools.choose(Tool::Road(RoadKind::Street));
                    self.tell("Draw a parallel street to share the traffic.");
                } else if upgrade_cost.is_some() {
                    self.tools.choose(Tool::Road(RoadKind::Avenue));
                    self.tell("Widen the marked street or add a parallel route.");
                } else {
                    self.tools.choose(Tool::Place(Service::Metro));
                    self.tell("Add metro stops by homes and jobs, or build a parallel route.");
                }
                self.tools.problem = Some(Problem::Link {
                    index,
                    upgrade_cost: upgrade_cost
                        .filter(|_| self.tools.current == Tool::Road(RoadKind::Avenue)),
                });
                return;
            }
            Place::Lot(i) => i,
        };
        let tool = if kind == Trouble::Access {
            self.tools.stroke = Mode::Line;
            Tool::Road(RoadKind::Street)
        } else {
            layer.service().map_or(Tool::Inspect, Tool::Place)
        };
        self.tools.choose(tool);
        self.tools.problem = Some(Problem::Parcel(layer, i));
    }

    pub(crate) fn show_worst_problem(&mut self) {
        if let Some(issue) = self.next_stop(&TROUBLES) {
            self.visit(issue.kind, issue.place);
            self.camera = self.goal;
        }
    }

    fn visit(&mut self, kind: Trouble, place: Place) {
        let at = match place {
            Place::Lot(i) => self.city.lots[i].parcel.pos,
            Place::Road(i) => {
                let [a, b] = self.city.roads.ends(self.city.roads.edges[i]);
                (a + b) * 0.5
            }
        };
        self.goal.focus = at;
        self.goal.distance = self.goal.distance.clamp(240., 520.);
        self.goal.pitch = self.goal.pitch.clamp(0.62, 1.1);
        self.goal.clamp();
        self.problems.open = Some((kind, place));
        if self.problems.filter == Filter::Off {
            self.problems.filter = Filter::All;
        }
    }

    /// Marker clicks belong to Inspect. An armed construction tool still
    /// builds on the land behind a marker.
    pub(crate) fn marker_mouse(&mut self, pressed: bool) -> bool {
        if self.tools.current != Tool::Inspect {
            self.problems.pressed = None;
            return false;
        }
        let hit = self
            .problems
            .hit(pos2(self.cursor.x, self.cursor.y) / self.tools.pixels);
        if pressed {
            self.problems.pressed = hit;
            return hit.is_some();
        }
        let started = self.problems.pressed.take();
        let Some(id) = started else {
            return false;
        };
        if hit != Some(id) {
            return true;
        }
        let c = self.problems.clusters[id].clone();
        let issue = self.problems.issues[c.lead];
        self.tools.selected = None;
        // A group opens in place and brings the camera close enough to see
        // which buildings are affected. A lone building stays where it is.
        if c.members.len() > 1 && self.goal.distance > 520. {
            self.goal.focus = issue.at;
            self.goal.distance = (self.goal.distance * 0.45).max(420.);
            self.goal.clamp();
        }
        self.problems.open = Some((c.kind, issue.place));
        self.problems.tour = None;
        true
    }

    /// Tint every affected frontage or street of the marker under the
    /// pointer, so its extent is visible on the ground.
    pub(crate) fn highlight_problems(&mut self) {
        let Some(id) = self.problems.hover.or_else(|| {
            let (kind, place) = self.problems.open?;
            self.problems.holding(kind, place)
        }) else {
            return;
        };
        if id >= self.problems.clusters.len() || self.tools.current != Tool::Inspect {
            return;
        }
        let tint = self.problems.clusters[id].kind.tint();
        let color = crate::construction::rgb([tint.r(), tint.g(), tint.b()]);
        for issue in self.problems.members(id).take(1500) {
            match issue.place {
                Place::Lot(i) => crate::construction::paint(
                    &mut self.dynamic,
                    &self.land,
                    self.city.lots[i].parcel,
                    color,
                ),
                Place::Road(i) => {
                    let edge = self.city.roads.edges[i];
                    let [a, b] = self.city.roads.ends(edge);
                    let side = (b - a).normalize_or_zero().perp() * edge.kind.width() * 0.5;
                    let w = (self.camera.distance / 380.).clamp(0.5, 6.);
                    crate::construction::outline(
                        &mut self.dynamic,
                        &self.land,
                        &[a + side, b + side, b - side, a - side],
                        w,
                        color,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Options;

    fn blackout() -> Game {
        let mut game = Game::new(&Options::parse());
        game.city = crate::play::starter(&game.land).unwrap();
        game.city.sites.retain(|s| s.kind != Service::Power);
        game.rebuild();
        game.camera = crate::play::Start::Town.camera();
        game.goal = game.camera;
        game.tools.choose(Tool::Inspect);
        game
    }

    #[test]
    fn every_dark_lot_belongs_to_exactly_one_marker_at_every_zoom() {
        let mut game = blackout();
        game.problems.refresh(&game.city, &game.simulation);
        let expected = game
            .simulation
            .conditions
            .iter()
            .filter(|c| c.access && c.supply[0] < ADEQUATE)
            .count();
        assert!(expected > 20);
        assert_eq!(game.problems.count(Trouble::Power), expected);
        for level in 0..=9 {
            game.problems.group(level, Layer::Power);
            let mut seen = vec![0; game.city.lots.len()];
            for id in 0..game.problems.clusters.len() {
                let lead = game.problems.issues[game.problems.clusters[id].lead];
                assert!(game.problems.members(id).any(|i| i.place == lead.place));
                for issue in game.problems.members(id) {
                    let Place::Lot(i) = issue.place else {
                        panic!("road on the power map")
                    };
                    seen[i] += 1;
                }
            }
            assert_eq!(seen.iter().sum::<usize>(), expected, "level {level}");
            assert!(seen.iter().all(|&n| n <= 1));
        }
        assert!(game.problems.clusters.len() < 5);
    }

    #[test]
    fn a_marker_click_opens_the_building_and_its_fix_arms_the_right_tool() {
        let mut game = blackout();
        let ctx = egui::Context::default();
        let size = [1366, 768];
        for _ in 0..2 {
            crate::hud::tests::frame(&mut game, &ctx, size, vec![]);
        }
        let marker = *game
            .problems
            .markers
            .iter()
            .find(|m| game.problems.clusters[m.cluster].kind == Trouble::Power)
            .expect("a visible blackout marker");
        game.cursor = glam::vec2(marker.center.x, marker.center.y) * game.tools.pixels;
        game.mouse(true, size);
        game.mouse(false, size);
        assert!(matches!(game.problems.open, Some((Trouble::Power, _))));
        assert!(game.tools.selected.is_none());
        game.camera = game.goal;
        let labels = crate::hud::tests::frame(&mut game, &ctx, size, vec![]);
        assert!(
            labels.iter().any(|s| s == "Place power plant"),
            "{labels:?}"
        );
        let (_, place) = game.problems.open.unwrap();
        game.show_problem(Trouble::Power, place);
        assert_eq!(game.tools.current, Tool::Place(Service::Power));
        assert_eq!(game.overlay, Layer::Power);
        // Restoring power removes the markers on the next refresh.
        game.city = crate::play::starter(&game.land).unwrap();
        game.rebuild();
        game.problems.refresh(&game.city, &game.simulation);
        assert_eq!(game.problems.count(Trouble::Power), 0);
        assert!(game.problems.open.is_none());
    }

    #[test]
    fn a_town_without_schools_raises_one_marker_and_a_far_town_its_own() {
        let mut board = Board::default();
        let mut home = |x: i32, z: i32| {
            board.issues.push(Issue {
                kind: Trouble::School,
                place: Place::Lot(board.issues.len()),
                at: glam::vec2(x as f32, z as f32),
                weight: 0.9,
            })
        };
        for x in 0..12 {
            for z in 0..7 {
                home(x * 48, z * 72);
            }
        }
        for level in 1..6 {
            board.group(level, Layer::None);
            assert_eq!(board.clusters.len(), 1, "level {level}");
        }
        for x in 0..5 {
            board.issues.push(Issue {
                at: glam::vec2(2600. + 30. * x as f32, 0.),
                place: Place::Lot(200 + x),
                ..board.issues[0]
            });
        }
        board.grouped = None;
        board.group(4, Layer::None);
        assert_eq!(board.clusters.len(), 2);
        // Its marker does not hop when another home becomes the worst.
        board.stands = vec![(Trouble::School, Place::Lot(3))];
        board.issues[40].weight = 1.;
        board.grouped = None;
        board.group(4, Layer::None);
        assert_eq!(board.clusters[0].lead, 3);
        board.group(0, Layer::None);
        assert_eq!(board.clusters.len(), 89);
    }

    #[test]
    fn filters_and_data_maps_only_show_their_own_problems() {
        let mut board = Board::default();
        assert!(board.visible(Trouble::Pollution, Layer::None));
        assert!(!board.visible(Trouble::Pollution, Layer::Power));
        assert!(board.visible(Trouble::Access, Layer::Traffic));
        board.filter = Filter::Critical;
        assert!(board.visible(Trouble::Water, Layer::None));
        assert!(!board.visible(Trouble::Traffic, Layer::None));
        board.filter = Filter::Off;
        assert!(TROUBLES.iter().all(|&k| !board.visible(k, Layer::None)));
        assert_eq!(Filter::All.next().next().next(), Filter::All);
    }
}
