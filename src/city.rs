//! The authoritative editable city. Rendering and spatial analyses are derived.
use crate::{
    land::{Land, hash, inside, pair},
    road::{Edge, JOIN, RoadKind, Roads, TURN_RADIUS, distance, quote},
};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
mod zoning;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Zone {
    Housing,
    Commerce,
    Industry,
    Farm,
}
pub const ZONES: [Zone; 4] = [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Farm];
impl Zone {
    pub fn name(self) -> &'static str {
        match self {
            Self::Housing => "Residential",
            Self::Commerce => "Commercial",
            Self::Industry => "Industrial",
            Self::Farm => "Agriculture",
        }
    }
    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Housing => [97, 207, 132],
            Self::Commerce => [72, 168, 230],
            Self::Industry => [246, 187, 73],
            Self::Farm => [185, 210, 91],
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::Housing => 0,
            Self::Commerce => 1,
            Self::Industry => 2,
            Self::Farm => 3,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Service {
    Power,
    Water,
    Waste,
    Fire,
    Police,
    Health,
    School,
    Park,
    Bus,
    Metro,
}
pub const SERVICES: [Service; 10] = [
    Service::Power,
    Service::Water,
    Service::Waste,
    Service::Fire,
    Service::Police,
    Service::Health,
    Service::School,
    Service::Park,
    Service::Bus,
    Service::Metro,
];
impl Service {
    pub fn name(self) -> &'static str {
        match self {
            Self::Power => "Power plant",
            Self::Water => "Water tower",
            Self::Waste => "Recycling",
            Self::Fire => "Fire station",
            Self::Police => "Police",
            Self::Health => "Clinic",
            Self::School => "School",
            Self::Park => "Park",
            Self::Bus => "Bus stop",
            Self::Metro => "Metro",
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn price(self) -> i64 {
        [8000, 3500, 5200, 4500, 4400, 6000, 5500, 1200, 180, 6500][self.index()]
    }
    pub fn upkeep(self) -> i64 {
        [155, 70, 100, 80, 85, 115, 95, 22, 9, 140][self.index()]
    }
    pub fn transit(self) -> bool {
        matches!(self, Self::Bus | Self::Metro)
    }
    pub fn capacity(self) -> Option<u32> {
        [7200, 9400, 11900].get(self.index()).copied()
    }
    pub fn radius(self) -> f32 {
        [0., 0., 0., 580., 520., 650., 620., 295., 270., 600.][self.index()]
    }
}

/// Oriented site with local +Z pointing away from the road.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Parcel {
    pub pos: Vec2,
    pub front: Vec2,
    pub size: Vec2,
    pub yaw: f32,
}
impl Parcel {
    pub fn along(self) -> Vec2 {
        Vec2::from_angle(self.yaw)
    }
    pub fn local(self, p: Vec2) -> Vec2 {
        let axis = self.along();
        vec2((p - self.pos).dot(axis), (p - self.pos).dot(axis.perp()))
    }
    pub fn locate(self, xy: Vec2) -> Vec2 {
        let u = self.along();
        self.pos + u * xy.x + u.perp() * xy.y
    }
    pub fn contains(self, p: Vec2, margin: f32) -> bool {
        (self.local(p).abs() - self.size * 0.5).max_element() <= margin
    }
    pub(crate) fn turn_clearance(self, center: Vec2) -> f32 {
        if self.pos.distance_squared(center) > (self.size.length() * 0.5 + TURN_RADIUS).powi(2) {
            return TURN_RADIUS;
        }
        let delta = (self.local(center).abs() - self.size * 0.5).max(Vec2::ZERO);
        delta
            .length()
            .clamp(RoadKind::Street.width() * 0.5, TURN_RADIUS)
    }
    // A stop straddles its own kerb. Shallow, converging approaches inside
    // that carriageway share it. A distinct parallel street does not.
    fn blocks_stop(self, a: Vec2, b: Vec2, kind: RoadKind, frontage: RoadKind) -> bool {
        if !self.touches(a, b, kind.width() * 0.5 + 0.45) {
            return false;
        }
        let dir = (b - a).normalize();
        kind == RoadKind::Highway
            || self.along().dot(dir).abs() < 0.96
            || (self.front - a).perp_dot(dir).abs() >= frontage.width() * 0.5
    }
    pub fn corners(self) -> [Vec2; 4] {
        [vec2(-1., -1.), vec2(-1., 1.), vec2(1., 1.), vec2(1., -1.)]
            .map(|p| self.locate(p * self.size * 0.5))
    }
    pub fn overlaps(self, other: Self) -> bool {
        if self.pos.distance_squared(other.pos)
            > 0.5 * (self.size.length_squared() + other.size.length_squared())
        {
            return false;
        }
        let a = self.along();
        let b = other.along();
        let half = |axis: Vec2, u: Vec2, size: Vec2| {
            (u.dot(axis).abs() * size.x + u.perp().dot(axis).abs() * size.y) * 0.5
        };
        [a, a.perp(), b, b.perp()].iter().all(|&axis| {
            (self.pos - other.pos).dot(axis).abs()
                < half(axis, a, self.size) + half(axis, b, other.size) - 0.05
        })
    }
    pub fn buildable(self, land: &Land) -> bool {
        let center = land.height(self.pos);
        if center < 1.5 {
            return false;
        }
        self.corners().iter().all(|&p| {
            if !inside(p) {
                return false;
            }
            let height = land.height(p);
            height > 1. && (height - center).abs() < 2.2
        })
    }
    pub fn touches(self, a: Vec2, b: Vec2, pad: f32) -> bool {
        let s = self.size * 0.5 + pad;
        if distance(self.pos, a, b) > s.length() {
            return false;
        }
        let a = self.local(a);
        let b = self.local(b);
        if (a.min(b) - s).max_element() > 0. || (-a.max(b) - s).max_element() > 0. {
            return false;
        }
        let n = (b - a).perp();
        n.dot(a).abs() <= n.abs().dot(s)
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Lot {
    pub parcel: Parcel,
    pub zone: Zone,
    /// Allowed density, current development (zero means vacant) and wealth, each up to three.
    pub density: u8,
    pub stage: u8,
    pub wealth: u8,
    pub occupied: u32,
    pub age: u32,
    pub seed: u32,
}
impl Lot {
    pub fn new(parcel: Parcel, zone: Zone, density: u8, seed: u32) -> Self {
        let id = hash(
            seed ^ pair(
                (parcel.pos.x * 4.).round() as i32,
                (parcel.pos.y * 4.).round() as i32,
            ),
        );
        Self {
            parcel,
            zone,
            density,
            stage: 0,
            wealth: 1,
            occupied: 0,
            age: 0,
            seed: id,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Site {
    pub kind: Service,
    pub parcel: Parcel,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct City {
    pub seed: u32,
    pub roads: Roads,
    pub lots: Vec<Lot>,
    pub sites: Vec<Site>,
    #[serde(default, skip_serializing_if = "crate::district::Districts::is_empty")]
    pub districts: crate::district::Districts,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transit_lines: Vec<crate::transit::Line>,
    pub cash: i64,
    pub taxes: [u8; 3],
    pub tick: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub months: Vec<crate::simulation::monthly::Month>,
    #[serde(default, skip_serializing_if = "crate::region::closed")]
    pub trade: [crate::region::Agreement; 4],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<crate::career::Progress>,
}

pub struct SitePlan {
    pub parcel: Parcel,
    pub vacant: Vec<usize>,
}

pub struct RoadPlan {
    pub cost: i64,
    pub setbacks: Vec<(usize, Parcel)>,
    pub stops: Vec<(usize, Parcel)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DemolitionTarget {
    Site(usize),
    Lot(usize),
    Road(usize),
}

#[derive(Default)]
pub struct ZonePlan {
    pub changes: Vec<usize>,
    pub new: Vec<Parcel>,
}
impl ZonePlan {
    pub fn len(&self) -> usize {
        self.changes.len() + self.new.len()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Brush {
    pub a: Vec2,
    pub b: Vec2,
}
impl Brush {
    pub fn click(self) -> bool {
        self.a.distance_squared(self.b) < 7. * 7.
    }
    fn frontage_bounds(self) -> [Vec2; 2] {
        [self.a.min(self.b) - 96., self.a.max(self.b) + 96.]
    }
    pub fn covers(self, p: Vec2) -> bool {
        let margin = if self.click() { 0. } else { 6. };
        (self.a.min(self.b) - p).max_element() <= margin
            && (p - self.a.max(self.b)).max_element() <= margin
    }
}

impl City {
    /// The v1 file limits also bound the GPU's exact lot and street lookups.
    /// Enforce them before accepting an edit so the player can still save it.
    pub fn within_region_limits(&self) -> bool {
        self.roads.nodes.len() <= 500_000
            && self.roads.edges.len() <= 131_072
            && self.lots.len() < 131_072
            && self.sites.len() <= 100_000
    }

    pub fn empty(seed: u32) -> Self {
        Self {
            seed,
            roads: Roads::default(),
            lots: Vec::new(),
            sites: Vec::new(),
            districts: Default::default(),
            transit_lines: Vec::new(),
            cash: 180_000,
            taxes: [9; 3],
            tick: 0,
            months: Vec::new(),
            trade: Default::default(),
            progress: None,
        }
    }

    pub fn road(
        &mut self,
        land: &Land,
        lines: &[[Vec2; 2]],
        kind: RoadKind,
    ) -> Result<i64, &'static str> {
        let plan = self.road_plan(land, lines, kind)?;
        self.roads.build(lines, kind);
        for (i, p) in plan.setbacks {
            let lot = &mut self.lots[i];
            lot.parcel = p;
            lot.occupied = lot.occupied.min(lot.capacity());
        }
        for (i, p) in plan.stops {
            self.sites[i].parcel = p;
        }
        self.cash -= plan.cost;
        Ok(plan.cost)
    }

    pub fn road_plan(
        &self,
        land: &Land,
        lines: &[[Vec2; 2]],
        kind: RoadKind,
    ) -> Result<RoadPlan, &'static str> {
        self.roads.check_junction_clearance(lines, kind)?;
        let cost = quote(land, &self.roads, lines, kind)?;
        if cost > self.cash {
            return Err("Insufficient funds for this road");
        }
        self.road_impacts(land, lines, kind, cost)
    }

    // A regional survey can show how much to save up for a route. Only
    // road_plan authorizes construction against the current treasury.
    pub(crate) fn road_impacts(
        &self,
        land: &Land,
        lines: &[[Vec2; 2]],
        kind: RoadKind,
        cost: i64,
    ) -> Result<RoadPlan, &'static str> {
        let mut setbacks = Vec::new();
        let mut stops = Vec::new();
        // A curve or grid should scan citywide parcels once per gesture, not
        // once per chord. Include the largest saved site and a highway verge.
        let mut low = Vec2::splat(f32::INFINITY);
        let mut high = -low;
        for &[a, b] in lines {
            low = low.min(a).min(b);
            high = high.max(a).max(b);
        }
        let local = |p: Vec2| (low - p).max_element() <= 115. && (p - high).max_element() <= 115.;
        let lots: Vec<_> = self
            .lots
            .iter()
            .enumerate()
            .filter(|(_, l)| local(l.parcel.pos))
            .collect();
        let sites: Vec<_> = self
            .sites
            .iter()
            .enumerate()
            .filter(|(_, s)| local(s.parcel.pos))
            .collect();
        for (part, &[a, b]) in lines.iter().enumerate() {
            let length = a.distance(b);
            if length < JOIN {
                continue;
            }
            let axis = (b - a) / length;
            let strip = Parcel {
                pos: (a + b) * 0.5,
                front: a,
                size: vec2(length, kind.width()),
                yaw: axis.to_angle(),
            };
            let beside =
                |p: Parcel| p.along().dot(axis).abs() > 0.99998 && distance(p.front, a, b) < 0.25;
            let low = a.min(b) - 115.;
            let high = a.max(b) + 115.;
            let nearby = |p: Vec2| (low - p).max_element() <= 0. && (p - high).max_element() <= 0.;
            // A true street end needs more space than the straight deck.
            // Chords, block corners and snapped junctions have no turning head.
            let turns = [a, b].map(|p| {
                kind == RoadKind::Street
                    && !lines
                        .iter()
                        .enumerate()
                        .any(|(i, &[c, d])| i != part && distance(p, c, d) < JOIN)
                    && self.roads.closest(p, JOIN).is_none()
            });
            let blocks_turn = |p: Parcel| {
                (turns[0] && p.turn_clearance(a) < TURN_RADIUS)
                    || (turns[1] && p.turn_clearance(b) < TURN_RADIUS)
            };
            for &(i, lot) in &lots {
                let mut p = lot.parcel;
                if !nearby(p.pos) {
                    continue;
                }
                if kind == RoadKind::Highway && beside(p) {
                    return Err("Highways need clear frontage. Try an avenue.");
                }
                if blocks_turn(p) {
                    return Err("Leave room for the street turning head");
                }
                if !strip.overlaps(p) {
                    continue;
                }
                // Widen into the front setback only. Keep the rear boundary,
                // random seed, density, wealth and access point unchanged.
                if kind != RoadKind::Avenue || !beside(p) {
                    return Err("Clear obstructing plots first");
                }
                let extra = kind.width() * 0.5 + 1.65 - (p.pos.distance(p.front) - p.size.y * 0.5);
                if extra > 4.65 || p.size.y - extra < 23. {
                    return Err("This frontage is too shallow to widen");
                }
                p.pos += p.along().perp() * extra * 0.5;
                p.size.y -= extra;
                if !p.buildable(land) || strip.overlaps(p) {
                    return Err("No room to widen on this slope");
                }
                setbacks.push((i, p));
            }
            for &(i, site) in &sites {
                let mut p = site.parcel;
                if !nearby(p.pos) {
                    continue;
                }
                if blocks_turn(p) {
                    return Err("Leave room for the street turning head");
                }
                if site.kind.transit() && beside(p) && kind != RoadKind::Highway {
                    p.pos =
                        p.front + p.along().perp() * (kind.width() * 0.5 + p.size.y * 0.5 - 1.8);
                    if p.pos.distance_squared(site.parcel.pos) > 0.001 {
                        stops.push((i, p));
                    }
                } else if strip.overlaps(p) {
                    return Err("Move the obstructing facility first");
                }
            }
        }
        // Two adjacent pieces can meet at the same access point. The preview
        // and transaction must count each affected parcel only once.
        setbacks.sort_unstable_by_key(|&(id, _)| id);
        setbacks.dedup_by_key(|(id, _)| *id);
        stops.sort_unstable_by_key(|&(id, _)| id);
        stops.dedup_by_key(|(id, _)| *id);
        for &(idx, p) in &stops {
            let overlap_lots = lots.iter().any(|&(j, l)| {
                if !p.overlaps(l.parcel) {
                    return false;
                }
                !setbacks
                    .iter()
                    .any(|(id, new)| *id == j && !new.overlaps(p))
            });
            let overlap_site = sites.iter().any(|&(j, s)| {
                j != idx
                    && p.overlaps(
                        stops
                            .iter()
                            .find(|(id, _)| *id == j)
                            .map_or(s.parcel, |(_, p)| *p),
                    )
            });
            let overlap_road = self.roads.edges.iter().any(|&e| {
                let [a, b] = self.roads.ends(e);
                p.blocks_stop(a, b, e.kind, kind)
            }) || lines.iter().any(|&[a, b]| p.blocks_stop(a, b, kind, kind));
            if !p.buildable(land) || overlap_lots || overlap_site || overlap_road {
                return Err("Move the obstructing transit stop first");
            }
        }
        Ok(RoadPlan {
            cost,
            setbacks,
            stops,
        })
    }

    fn free(&self, parcel: Parcel) -> bool {
        !self.lots.iter().any(|l| l.parcel.overlaps(parcel))
            && !self.sites.iter().any(|s| s.parcel.overlaps(parcel))
    }

    fn clear_of_roads(&self, p: Parcel) -> bool {
        self.roads.edges.iter().all(|&edge| {
            let [a, b] = self.roads.ends(edge);
            !p.touches(a, b, edge.kind.width() * 0.5 + 0.1)
        })
    }

    /// Select candidate frontages, keeping the lots parallel with each road.
    /// A click paints one plot. A rectangle accepts both sides and whole blocks.
    pub fn zone(
        &mut self,
        land: &Land,
        brush: Brush,
        zone: Zone,
        density: u8,
    ) -> Result<usize, &'static str> {
        let density = density.clamp(1, 3);
        let plan = self.zone_plan(land, brush, zone, density)?;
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
        Ok(count)
    }

    /// Planning is read-only so the drag preview and the committed edit can
    /// use identical frontage, slope, occupancy and subdivision rules.
    pub fn zone_plan(
        &self,
        land: &Land,
        brush: Brush,
        zone: Zone,
        density: u8,
    ) -> Result<ZonePlan, &'static str> {
        let density = density.clamp(1, 3);
        let click = brush.click();
        let farm = zone == Zone::Farm;
        let mut plan = ZonePlan::default();
        // A demolished street can leave its lots behind. Only a street or
        // avenue at the original access point supports rezoning.
        let access = |front: Vec2, edge: Edge| {
            let [a, b] = self.roads.ends(edge);
            edge.frontage() && distance(front, a, b) <= 1.
        };
        for (i, lot) in self.lots.iter().enumerate() {
            if click {
                // Even a rotated corner is closer than the longer side.
                // Avoid computing the local axes for every lot in the city.
                let p = lot.parcel;
                if (p.pos - brush.b).abs().max_element() > p.size.max_element()
                    || !p.contains(brush.b, 0.)
                {
                    continue;
                }
                if farm != (lot.zone == Zone::Farm) {
                    return Err("Clear the plot before switching between urban land and farms");
                }
                if lot.zone == zone && lot.density == density {
                    return Err("This lot already has that zoning");
                }
                if !self.roads.edges.iter().any(|&e| access(p.front, e)) {
                    return Err("Restore street or avenue access before rezoning");
                }
                plan.changes.push(i);
                return Ok(plan);
            } else if farm == (lot.zone == Zone::Farm)
                && brush.covers(lot.parcel.pos)
                && (lot.zone != zone || lot.density != density)
            {
                plan.changes.push(i);
            }
        }
        let mut candidates = self.frontage_candidates(brush, farm);
        if candidates.len() + plan.changes.len() <= 5 {
            // A few point queries cost less than building temporary maps.
            plan.changes.retain(|&id| {
                let front = self.lots[id].parcel.front;
                self.roads.edges.iter().any(|&e| access(front, e))
            });
            for p in candidates {
                if !p.buildable(land)
                    || !self.free(p)
                    || !self.clear_of_roads(p)
                    || plan.new.iter().any(|other| p.overlaps(*other))
                {
                    continue;
                }
                plan.new.push(p);
                if click {
                    break;
                }
            }
        } else {
            let [low, high] = brush.frontage_bounds();
            // Saved lots can be up to 128 m wide and their access points
            // can lie up to 128 m from the centre.
            let local = |min: Vec2, max: Vec2| {
                (min - high).max_element() <= 128. && (low - max).max_element() <= 128.
            };
            // One road lookup serves both access and new-lot clearance.
            // Pad for a new parcel's diagonal radius and a highway verge.
            let radius: f32 = if farm { 56. } else { 22. };
            let pad = radius + 20.;
            let mut roads = zoning::Cells::new(low, high, candidates.len() + plan.changes.len());
            for (id, &e) in self.roads.edges.iter().enumerate() {
                let [a, b] = self.roads.ends(e);
                if local(a.min(b), a.max(b)) {
                    roads.insert(a.min(b) - pad, a.max(b) + pad, id);
                }
            }
            plan.changes.retain(|&id| {
                let front = self.lots[id].parcel.front;
                roads.any(front, front, |i| access(front, self.roads.edges[i]))
            });
            if !candidates.is_empty() {
                // Store each parcel only once. Include the largest local lot or
                // facility in the search radius, then test exact oriented overlap.
                let mut occupied = zoning::Cells::new(low, high, candidates.len());
                let mut reach = 2. * radius;
                for p in self
                    .lots
                    .iter()
                    .map(|l| l.parcel)
                    .chain(self.sites.iter().map(|s| s.parcel))
                {
                    if local(p.pos, p.pos) {
                        reach = reach.max(radius + p.size.length() * 0.5);
                        occupied.insert(p.pos, p.pos, p);
                    }
                }
                // Retain in place so a large drag only needs one parcel buffer.
                let mut click_filled = false;
                candidates.retain(|&p| {
                    if click_filled
                        || occupied.any(p.pos - reach, p.pos + reach, |other| p.overlaps(other))
                        || !p.buildable(land)
                        || roads.any(p.pos, p.pos, |i| {
                            let edge = self.roads.edges[i];
                            let [a, b] = self.roads.ends(edge);
                            p.touches(a, b, edge.kind.width() * 0.5 + 0.1)
                        })
                    {
                        return false;
                    }
                    click_filled = click;
                    occupied.insert(p.pos, p.pos, p);
                    true
                });
                plan.new = candidates;
            }
        }
        if plan.len() == 0 {
            Err("Drag across clear, level street or avenue frontage")
        } else {
            Ok(plan)
        }
    }

    // Preserve road, side and subdivision order. Only a click gives the
    // nearest candidate priority, retaining the original order on ties.
    fn frontage_candidates(&self, brush: Brush, farm: bool) -> Vec<Parcel> {
        let click = brush.click();
        let mut candidates = Vec::new();
        let [low, high] = brush.frontage_bounds();
        for &e in &self.roads.edges {
            if !e.frontage() {
                continue;
            }
            let [a, b] = self.roads.ends(e);
            if (a.min(b) - high).max_element() > 0. || (low - a.max(b)).max_element() > 0. {
                continue;
            }
            let len = a.distance(b);
            let dir = (b - a) / len;
            let (span, depth) = if farm { (64., 67.) } else { (24., 28.) };
            // Bend chords are shorter than a normal block. A full junction
            // setback on each end previously left them with no viable frontage.
            let margin = if !farm && len < 72. { 3.4 } else { 12. };
            let count = ((len - 2. * margin) / span).floor() as i32;
            if count < 1 {
                continue;
            }
            let width = ((len - 2. * margin) / count as f32).min(span * 1.35);
            for side in [1., -1.] {
                let axis = dir * side;
                let offset = axis.perp() * (e.kind.width() * 0.5 + depth * 0.5 + 1.65);
                let yaw = axis.to_angle();
                for j in 0..count {
                    let front = (a + b) * 0.5 + dir * (j as f32 + 0.5 - count as f32 * 0.5) * width;
                    let p = Parcel {
                        pos: front + offset,
                        front,
                        size: vec2(width - 0.65, depth),
                        yaw,
                    };
                    let hit = if click {
                        p.contains(brush.b, 5.)
                    } else {
                        brush.covers(p.pos)
                    };
                    if hit {
                        candidates.push(p);
                    }
                }
            }
        }
        if click {
            candidates.sort_by(|a, b| {
                a.pos
                    .distance_squared(brush.b)
                    .total_cmp(&b.pos.distance_squared(brush.b))
            });
        }
        candidates
    }

    pub fn site_at(
        &self,
        land: &Land,
        cursor: Vec2,
        kind: Service,
    ) -> Result<SitePlan, &'static str> {
        let (idx, front) = self
            .roads
            .closest(cursor, 88.)
            .ok_or("Place beside a road")?;
        let e = self.roads.edges[idx];
        if !e.frontage() {
            return Err("Use a street or avenue for access");
        }
        let [a, b] = self.roads.ends(e);
        let mut u = (b - a).normalize();
        if (cursor - front).dot(u.perp()) < 0. {
            u = -u;
        }
        let size = match kind {
            Service::Bus => vec2(5., 2.),
            // The entrance is compact enough for the reserved setback on an
            // already developed block. Existing larger stations remain valid.
            Service::Metro => vec2(8., 3.3),
            Service::Power | Service::Waste => vec2(32., 28.),
            Service::Water => vec2(16., 16.),
            _ => vec2(23., 25.),
        };
        // Projecting a cursor well beyond an end otherwise places a facility
        // half off the street, often right on its turning head.
        for (node, end) in [(e.a, a), (e.b, b)] {
            if front.distance(end) < size.x * 0.5 && self.dead_end(idx, node) {
                return Err("Move the site back from the road end");
            }
        }
        let space = if kind.transit() { -1.8 } else { 1.3 };
        let pos = front + u.perp() * (e.kind.width() * 0.5 + size.y * 0.5 + space);
        let p = Parcel {
            pos,
            front,
            size,
            yaw: u.to_angle(),
        };
        if !p.buildable(land) {
            return Err("Find level, dry land");
        }
        if self.sites.iter().any(|site| site.parcel.overlaps(p))
            || (!kind.transit() && !self.clear_of_roads(p))
        {
            return Err("Site occupied. Choose clear frontage.");
        }
        if kind.transit()
            && self.roads.edges.iter().enumerate().any(|(i, &road)| {
                if i == idx {
                    return false;
                }
                let [a, b] = self.roads.ends(road);
                p.blocks_stop(a, b, road.kind, e.kind)
            })
        {
            return Err("Move the stop away from the junction");
        }
        let mut vacant = Vec::new();
        for (i, lot) in self.lots.iter().enumerate() {
            if !lot.parcel.overlaps(p) {
                continue;
            }
            if lot.stage > 0 {
                return Err("Building in the way. Clear it first.");
            }
            vacant.push(i);
        }
        Ok(SitePlan { parcel: p, vacant })
    }

    pub fn place(&mut self, land: &Land, cursor: Vec2, kind: Service) -> Result<(), &'static str> {
        if self.cash < kind.price() {
            return Err("Insufficient funds for this facility");
        }
        let SitePlan { parcel, vacant } = self.site_at(land, cursor, kind)?;
        for i in vacant.into_iter().rev() {
            self.lots.swap_remove(i);
        }
        self.sites.push(Site { kind, parcel });
        self.cash -= kind.price();
        Ok(())
    }

    fn dead_end(&self, index: usize, node: usize) -> bool {
        !self
            .roads
            .edges
            .iter()
            .enumerate()
            .any(|(i, other)| i != index && (other.a == node || other.b == node))
    }

    pub(crate) fn demolition_target(&self, p: Vec2) -> Option<DemolitionTarget> {
        // A nearby transit entrance can be only 15 cm from a lot. Never
        // let a padded hit on it take priority over the actual clicked plot.
        let mut hit = None;
        let sites = self
            .sites
            .iter()
            .enumerate()
            .map(|(i, s)| (DemolitionTarget::Site(i), s.parcel));
        let lots = self
            .lots
            .iter()
            .enumerate()
            .map(|(i, l)| (DemolitionTarget::Lot(i), l.parcel));
        for (target, parcel) in sites.chain(lots) {
            if parcel.pos.distance_squared(p) > (parcel.size * 0.5 + 0.5).length_squared() {
                continue;
            }
            let gap = (parcel.local(p).abs() - parcel.size * 0.5).max_element();
            if gap <= 0. {
                return Some(target);
            }
            if gap <= 0.5 && hit.is_none() {
                hit = Some(target);
            }
        }
        if hit.is_some() {
            return hit;
        }

        // At a junction a narrower side street may have the closest
        // centreline even while the cursor is entirely on the wider road.
        let mut best = RoadKind::Highway.width() * 0.5 + 0.5;
        for (k, &edge) in self.roads.edges.iter().enumerate() {
            let [a, b] = self.roads.ends(edge);
            let d = distance(p, a, b);
            if d > best {
                continue;
            }
            if d <= edge.kind.width() * 0.5 + 0.5
                || (edge.kind == RoadKind::Street
                    && d <= TURN_RADIUS
                    && [edge.a, edge.b].iter().any(|&id| {
                        let center = self.roads.nodes[id];
                        let radius = center.distance(p);
                        radius <= TURN_RADIUS
                            && self.dead_end(k, id)
                            && self
                                .lots
                                .iter()
                                .map(|l| l.parcel)
                                .chain(self.sites.iter().map(|s| s.parcel))
                                .all(|parcel| radius <= parcel.turn_clearance(center))
                    }))
            {
                hit = Some(DemolitionTarget::Road(k));
                best = d;
            }
        }
        hit
    }

    pub fn demolish(&mut self, p: Vec2) -> Result<&'static str, &'static str> {
        match self.demolition_target(p) {
            Some(DemolitionTarget::Site(i)) => {
                self.sites.swap_remove(i);
                Ok(self.reindex_lines(i))
            }
            Some(DemolitionTarget::Lot(i)) => {
                self.lots.swap_remove(i);
                Ok("Lot cleared")
            }
            Some(DemolitionTarget::Road(i)) => {
                if let Some(part) = self.roads.edges[i].junction {
                    self.roads
                        .edges
                        .retain(|e| !e.junction.is_some_and(|m| m.anchor == part.anchor));
                    return Ok("Junction removed");
                }
                self.roads.edges.remove(i);
                Ok("Road removed")
            }
            None => Err("Choose a building, plot or road"),
        }
    }
}

#[cfg(test)]
mod zoning_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::road::{Stroke, paths};

    #[test]
    fn disconnected_frontage_cannot_be_rezoned_until_street_access_returns() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        let line = [[vec2(-120., 0.), vec2(120., 0.)]];
        city.road(&land, &line, RoadKind::Street).unwrap();
        let p = vec2(0., 20.);
        let click = Brush { a: p, b: p };
        city.zone(&land, click, Zone::Housing, 1).unwrap();
        assert!(city.zone_plan(&land, click, Zone::Housing, 0).is_err());
        city.demolish(Vec2::ZERO).unwrap();
        let detached = city.clone();
        assert!(city.zone(&land, click, Zone::Industry, 3).is_err());
        assert!(
            city.zone(
                &land,
                Brush {
                    a: p - 20.,
                    b: p + 20.
                },
                Zone::Industry,
                3
            )
            .is_err()
        );
        assert_eq!(city, detached);
        city.road(&land, &line, RoadKind::Street).unwrap();
        assert_eq!(city.zone(&land, click, Zone::Commerce, 3), Ok(1));
    }

    #[test]
    fn clearing_a_front_lot_does_not_remove_the_metro_or_miss_the_road_width() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        let line = [[vec2(-120., 0.), vec2(120., 0.)]];
        city.road(&land, &line, RoadKind::Street).unwrap();
        let p = vec2(0., 20.);
        city.zone(&land, Brush { a: p, b: p }, Zone::Housing, 1)
            .unwrap();
        let front = city.lots[0].parcel.front;
        city.place(&land, front + Vec2::Y * 4., Service::Metro)
            .unwrap();
        let inside_lot = front + Vec2::Y * 6.8;
        assert!(city.sites[0].parcel.contains(inside_lot, 0.5));
        assert_eq!(
            city.demolition_target(inside_lot),
            Some(DemolitionTarget::Lot(0))
        );
        assert_eq!(city.demolish(inside_lot), Ok("Lot cleared"));
        assert_eq!((city.lots.len(), city.sites.len()), (0, 1));
        assert!(city.demolish(vec2(50., 10.5)).is_err());
        assert_eq!(city.roads.edges.len(), 1);
        city.demolish(city.sites[0].parcel.pos).unwrap();
        city.road(&land, &line, RoadKind::Highway).unwrap();
        assert_eq!(city.demolish(vec2(50., 12.)), Ok("Road removed"));
    }

    #[test]
    fn demolition_at_a_tee_only_targets_roads_under_the_cursor() {
        let mut city = City::empty(1764);
        city.roads
            .build(&[[vec2(-120., 0.), vec2(120., 0.)]], RoadKind::Avenue);
        city.roads
            .build(&[[Vec2::ZERO, vec2(0., 120.)]], RoadKind::Street);
        let pick = vec2(6., 8.);
        let road = city.roads.closest(pick, 10.).unwrap().0;
        assert_eq!(city.roads.edges[road].kind, RoadKind::Street);
        let Some(DemolitionTarget::Road(target)) = city.demolition_target(pick) else {
            panic!("missing demolition preview")
        };
        assert_eq!(city.roads.edges[target].kind, RoadKind::Avenue);
        assert_eq!(city.demolish(pick), Ok("Road removed"));
        assert_eq!(city.demolition_target(pick), None);
        assert_eq!(city.roads.edges.len(), 2);
    }

    #[test]
    fn a_widened_stop_cannot_cross_the_neighbouring_kerb_or_another_proposed_road() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        let line = [vec2(-128., 0.), vec2(128., 0.)];
        city.road(&land, &[line], RoadKind::Street).unwrap();
        city.place(&land, vec2(0., 3.), Service::Bus).unwrap();
        let parallel = [vec2(-128., 14.), vec2(128., 14.)];
        let before = city.clone();
        let next = [vec2(-128., 18.), vec2(128., 18.)];
        assert!(city.road(&land, &[line, next], RoadKind::Avenue).is_err());
        assert_eq!(city, before);
        city.road(&land, &[parallel], RoadKind::Street).unwrap();
        let before = city.clone();
        assert!(city.road_plan(&land, &[line], RoadKind::Avenue).is_err());
        assert!(city.road(&land, &[line], RoadKind::Avenue).is_err());
        assert_eq!(city, before);
    }

    #[test]
    fn adjacent_widening_segments_adjust_each_lot_and_stop_once() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        let a = vec2(-120., 0.);
        let b = -a;
        city.road(&land, &[[a, b]], RoadKind::Street).unwrap();
        let p = vec2(0., 20.);
        city.zone(&land, Brush { a: p, b: p }, Zone::Housing, 1)
            .unwrap();
        let front = city.lots[0].parcel.front;
        city.place(&land, front + Vec2::Y * 3., Service::Bus)
            .unwrap();
        let split = [[a, front], [front, b]];
        let plan = city.road_plan(&land, &split, RoadKind::Avenue).unwrap();
        assert_eq!((plan.setbacks.len(), plan.stops.len()), (1, 1));
        let original = city.lots[0].parcel.corners();
        city.road(&land, &split, RoadKind::Avenue).unwrap();
        let new = city.lots[0].parcel;
        assert_eq!(new.corners()[1..3], original[1..3]);
        assert!(!new.overlaps(city.sites[0].parcel));
    }

    #[test]
    fn unsupported_facilities_and_new_turning_heads_over_lots_are_rejected() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        let short = [[vec2(-16., 0.), vec2(16., 0.)]];
        city.road(&land, &short, RoadKind::Street).unwrap();
        for service in [Service::Power, Service::Metro] {
            assert!(city.site_at(&land, vec2(30., 10.), service).is_err());
        }
        city.road(
            &land,
            &[[vec2(-128., 80.), vec2(128., 80.)]],
            RoadKind::Street,
        )
        .unwrap();
        let p = vec2(0., 100.);
        city.zone(&land, Brush { a: p, b: p }, Zone::Housing, 1)
            .unwrap();
        let center = city.lots[0].parcel.pos;
        let approach = [[center + Vec2::Y * 120., center + Vec2::Y * 18.]];
        let before = city.clone();
        assert!(city.road(&land, &approach, RoadKind::Street).is_err());
        assert_eq!(city, before);
    }
    #[test]
    fn parcel_spacing_and_rezoning() {
        let land = Land::generate(1764);
        let mut city = City::empty(1764);
        let a = vec2(-256., -192.);
        let b = vec2(256., 192.);
        let lines = paths(a, b, Stroke::Blocks, None);
        city.road(&land, &lines, RoadKind::Street).unwrap();
        let n = city.zone(&land, Brush { a, b }, Zone::Housing, 1).unwrap();
        assert!(n >= 128, "{n}");
        assert!(city.lots.iter().all(|l| city.clear_of_roads(l.parcel)));
        for (i, lot) in city.lots.iter().enumerate() {
            assert!(
                city.lots[..i]
                    .iter()
                    .all(|o| !o.parcel.overlaps(lot.parcel))
            );
        }
        let p = city.lots[0].parcel.pos;
        assert_eq!(
            city.zone(&land, Brush { a: p, b: p }, Zone::Commerce, 3),
            Ok(1)
        );
        assert_eq!(city.lots.len(), n);
        city.demolish(p).unwrap();
        assert_eq!(city.lots.len(), n - 1);
    }

    #[test]
    fn budgets_and_access_are_enforced() {
        let mut city = City::empty(123);
        let land = Land::generate(123);
        assert!(city.place(&land, Vec2::ZERO, Service::Power).is_err());
        let line = [[vec2(-120., 0.), vec2(120., 0.)]];
        city.road(&land, &line, RoadKind::Street).unwrap();
        city.place(&land, vec2(-65., 18.), Service::Power).unwrap();
        assert!(city.place(&land, vec2(-65., 18.), Service::Health).is_err());
        city.cash = 0;
        assert!(city.road(&land, &line, RoadKind::Avenue).is_err());
        assert_eq!(city.roads.edges[0].kind, RoadKind::Street);
        assert!(city.place(&land, vec2(65., -18.), Service::Park).is_err());
    }
}

#[cfg(test)]
mod bend_tests {
    use super::*;
    use crate::road::{Stroke, paths};
    #[test]
    fn continuous_bends_can_grow_frontages_without_road_overlap() {
        let land = Land::generate(1764);
        let mut city = City::empty(1764);
        let lines = paths(
            vec2(-576., -224.),
            vec2(-64., -48.),
            Stroke::Curve,
            Some(vec2(-154., -474.)),
        );
        city.road(&land, &lines, RoadKind::Avenue).unwrap();
        let n = city
            .zone(
                &land,
                Brush {
                    a: vec2(-704., -512.),
                    b: Vec2::ZERO,
                },
                Zone::Housing,
                2,
            )
            .unwrap();
        assert!(n >= 18, "Only {n} lots");
        for (i, l) in city.lots.iter().enumerate() {
            assert!(city.clear_of_roads(l.parcel));
            assert!(city.lots[..i].iter().all(|m| !l.parcel.overlaps(m.parcel)));
        }
    }
}
