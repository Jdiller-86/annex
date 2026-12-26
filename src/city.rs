//! The authoritative editable city. Rendering and spatial analyses are derived.
use crate::{
    land::{Land, hash, inside, pair},
    road::{RoadKind, Roads, distance, quote},
};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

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
        self.corners()
            .iter()
            .all(|&p| inside(p) && land.height(p) > 1. && (land.height(p) - center).abs() < 2.2)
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
    pub cash: i64,
    pub taxes: [u8; 3],
    pub tick: u64,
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
    pub fn covers(self, p: Vec2) -> bool {
        let margin = if self.click() { 0. } else { 6. };
        (self.a.min(self.b) - p).max_element() <= margin
            && (p - self.a.max(self.b)).max_element() <= margin
    }
}

impl City {
    pub fn empty(seed: u32) -> Self {
        Self {
            seed,
            roads: Roads::default(),
            lots: Vec::new(),
            sites: Vec::new(),
            cash: 180_000,
            taxes: [9; 3],
            tick: 0,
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
        let cost = quote(land, &self.roads, lines, kind)?;
        if cost > self.cash {
            return Err("Insufficient funds for this road");
        }
        let mut setbacks = Vec::new();
        let mut stops = Vec::new();
        for &[a, b] in lines {
            let length = a.distance(b);
            if length < 0.4 {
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
            for (i, lot) in self.lots.iter().enumerate() {
                let mut p = lot.parcel;
                if !nearby(p.pos) {
                    continue;
                }
                if kind == RoadKind::Highway && beside(p) {
                    return Err("Highways need clear frontage. Try an avenue.");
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
            for (i, site) in self.sites.iter().enumerate() {
                let mut p = site.parcel;
                if !nearby(p.pos) {
                    continue;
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
        for &(idx, p) in &stops {
            let overlap_lots = self.lots.iter().enumerate().any(|(j, l)| {
                if !p.overlaps(l.parcel) {
                    return false;
                }
                !setbacks
                    .iter()
                    .any(|(id, new)| *id == j && !new.overlaps(p))
            });
            let overlap_site = self.sites.iter().enumerate().any(|(j, s)| {
                j != idx
                    && p.overlaps(
                        stops
                            .iter()
                            .find(|(id, _)| *id == j)
                            .map_or(s.parcel, |(_, p)| *p),
                    )
            });
            if !p.buildable(land) || overlap_lots || overlap_site {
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
        let mut plan = ZonePlan::default();
        for (i, lot) in self.lots.iter().enumerate() {
            // A field is several urban lots wide and deep. A change between
            // the two requires clearing land before subdividing it again.
            if (zone == Zone::Farm) != (lot.zone == Zone::Farm) {
                if brush.click() && lot.parcel.contains(brush.b, 0.) {
                    return Err("Clear the plot before switching between urban land and farms");
                }
                continue;
            }
            let hit = if brush.click() {
                lot.parcel.contains(brush.b, 0.)
            } else {
                brush.covers(lot.parcel.pos)
            };
            if hit && (lot.zone != zone || lot.density != density) {
                plan.changes.push(i);
                if brush.click() {
                    return Ok(plan);
                }
            } else if hit && brush.click() {
                return Err("This lot already has that zoning");
            }
        }
        let mut candidates = Vec::new();
        let low = brush.a.min(brush.b) - 96.;
        let high = brush.a.max(brush.b) + 96.;
        for &e in &self.roads.edges {
            if e.kind == RoadKind::Highway {
                continue;
            }
            let [a, b] = self.roads.ends(e);
            if (a.min(b) - high).max_element() > 0. || (low - a.max(b)).max_element() > 0. {
                continue;
            }
            let len = a.distance(b);
            let dir = (b - a) / len;
            let farm = zone == Zone::Farm;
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
                for j in 0..count {
                    let front = (a + b) * 0.5 + dir * (j as f32 + 0.5 - count as f32 * 0.5) * width;
                    let p = Parcel {
                        pos: front + offset,
                        front,
                        size: vec2(width - 0.65, depth),
                        yaw: axis.to_angle(),
                    };
                    if (brush.click() && p.contains(brush.b, 5.))
                        || (!brush.click() && brush.covers(p.pos))
                    {
                        candidates.push(p);
                    }
                }
            }
        }
        if brush.click() {
            candidates.sort_by(|a, b| {
                a.pos
                    .distance_squared(brush.b)
                    .total_cmp(&b.pos.distance_squared(brush.b))
            });
        }
        if candidates.len() <= 5 {
            for parcel in candidates {
                if !parcel.buildable(land)
                    || !self.free(parcel)
                    || !self.clear_of_roads(parcel)
                    || plan.new.iter().any(|p| p.overlaps(parcel))
                {
                    continue;
                }
                plan.new.push(parcel);
                if brush.click() {
                    break;
                }
            }
        } else {
            // Conservative expansion covers the maximum corner radius of a new
            // farm parcel plus the width of a highway, even at a bucket border.
            let mut occupied = crate::spatial::Buckets::new();
            let radius = if zone == Zone::Farm { 56. } else { 22. };
            let insert = |bins: &mut crate::spatial::Buckets<Parcel>, p: Parcel| {
                let r = p.size.length() * 0.5 + radius;
                bins.insert(p.pos - r, p.pos + r, p);
            };
            for p in self
                .lots
                .iter()
                .map(|l| l.parcel)
                .chain(self.sites.iter().map(|s| s.parcel))
            {
                if (p.pos - high).max_element() <= 128. && (low - p.pos).max_element() <= 128. {
                    insert(&mut occupied, p);
                }
            }
            let edges = self.roads.index(radius + 20.);
            for p in candidates {
                if !p.buildable(land) || occupied.at(p.pos).iter().any(|other| p.overlaps(*other)) {
                    continue;
                }
                if edges.at(p.pos).iter().any(|&i| {
                    let edge = self.roads.edges[i];
                    let [a, b] = self.roads.ends(edge);
                    p.touches(a, b, edge.kind.width() * 0.5 + 0.1)
                }) {
                    continue;
                }
                plan.new.push(p);
                insert(&mut occupied, p);
                if brush.click() {
                    break;
                }
            }
        }
        if plan.len() == 0 {
            Err("Drag across clear, level street or avenue frontage")
        } else {
            Ok(plan)
        }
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
        if e.kind == RoadKind::Highway {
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
                (b - a).normalize().dot(u).abs() < 0.96
                    && p.touches(a, b, road.kind.width() * 0.5 + 0.45)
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

    pub fn demolish(&mut self, p: Vec2) -> Result<&'static str, &'static str> {
        if let Some(i) = self.sites.iter().position(|s| s.parcel.contains(p, 1.5)) {
            self.sites.swap_remove(i);
            return Ok("Facility removed");
        }
        if let Some(i) = self.lots.iter().position(|l| l.parcel.contains(p, 0.4)) {
            self.lots.swap_remove(i);
            return Ok("Lot cleared");
        }
        if let Some((k, _)) = self.roads.closest(p, 11.) {
            self.roads.edges.remove(k);
            return Ok("Road removed");
        }
        Err("Choose a building, plot or road")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::road::{Stroke, paths};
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
