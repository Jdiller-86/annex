//! Road surfaces, junctions, earthworks, lot pads and tool previews.
mod affected;
mod interchange;
pub(crate) mod kerb;
mod roads;
#[cfg(test)]
mod tests;
use crate::{
    city::{City, Lot, Parcel},
    land::{COUNT, Land, chunk_index, world},
    mesh::{Batches, Instance, Mount, Piece, Shape},
    road::{Edge, RoadKind, TURN_RADIUS, distance, grade, interchange::Part},
    scene::{
        LotRun, Scene,
        fabric::{Ground, Reach},
    },
};
use affected::Affected;
use glam::{Vec2, Vec3, vec2, vec3};
pub(crate) use interchange::{highlight_junction, preview_junction};

pub const FAR: f32 = 100_000.;
/// Ground material of a zoned plot which is waiting for its first building.
pub(crate) const VACANT: f32 = 8.;
pub const ASPHALT: Vec3 = vec3(0.245, 0.26, 0.28);
pub const CONCRETE: Vec3 = vec3(0.65, 0.635, 0.58);
pub const PREVIEW: Vec3 = vec3(0.36, 0.88, 0.93);
pub fn rgb(c: [u8; 3]) -> Vec3 {
    Vec3::from(c.map(|x| x as f32 / 255.))
}

pub fn surface(land: &Land, parcel: Parcel) -> f32 {
    parcel
        .corners()
        .iter()
        .map(|p| land.height(*p))
        .fold(land.height(parcel.pos), f32::max)
        + 0.15
}

fn plot(
    land: &Land,
    lot: &Lot,
    parts: &mut Vec<Piece>,
    style: crate::architecture::Style,
    reach: Reach,
) {
    if lot.stage > 0 {
        crate::architecture::fit(land, lot, parts, style, reach.side_streets);
        return;
    }
    let p = lot.parcel;
    let ground = Instance::new(
        world(p.pos, land.height(p.pos) + crate::architecture::MAP_LIFT),
        vec3(p.size.x, 0.1, p.size.y),
        p.yaw,
        VACANT,
        rgb(lot.zone.color()),
        lot.density as f32,
    );
    let mut plot = Piece::new(Shape::Ground, ground, FAR);
    plot.set_draped(true);
    plot.mount = Mount::Plot;
    parts.push(plot);
    // The traffic map expects the first piece to be the site footprint.
    crate::scene::fallow(land, p, parts);
}

fn append_plot(
    city: &City,
    land: &Land,
    id: usize,
    reach: Reach,
    (clearances, kerbs): (&[crate::architecture::Clearance], &[kerb::Section]),
    pieces: &mut Vec<Piece>,
    finishes: Option<&dyn Fn(usize) -> crate::architecture::Cladding>,
) -> usize {
    let lot = &city.lots[id];
    let start = pieces.len();
    let style = city.districts.style_at(lot.parcel.pos);
    if let Some(overrides) = finishes {
        crate::architecture::cottages(land, lot, pieces, style, reach.side_streets, overrides);
    } else {
        plot(land, lot, pieces, style, reach);
    }
    if lot.stage > 0 {
        crate::architecture::plant(land, lot, pieces, start, style);
        crate::architecture::plant_verge(land, lot, pieces, start, clearances);
        crate::architecture::back_lot(land, lot, reach.yard, pieces, style);
        crate::architecture::dress(land, lot, pieces, start, style);
        crate::architecture::settle(land, lot.parcel, pieces, start);
        kerb::fit(land, kerbs, pieces, start);
    }
    for piece in &mut pieces[start..] {
        piece.data.tag = crate::overlay::LOTS + id as u32;
    }
    pieces.len() - start
}

/// Finish-only drafts use the same district, site, decorations, terrain
/// fit and lot tags as a normal city rebuild. Run once on a changed draft.
#[cfg(feature = "households")]
pub(crate) fn refinish(
    city: &City,
    land: &Land,
    scene: &Scene,
    id: usize,
    finishes: impl Fn(usize) -> crate::architecture::Cladding,
) -> Vec<Piece> {
    let c = &scene.chunks[chunk_index(city.lots[id].parcel.pos)];
    let mut parts = Vec::new();
    append_plot(
        city,
        land,
        id,
        scene.reaches[id],
        (&c.clearances, &c.kerbs),
        &mut parts,
        Some(&finishes),
    );
    parts
}

pub(crate) fn deck_level(land: &Land, p: Vec2, edge: Vec2) -> f32 {
    grade(land, p)
        .max(land.height(p + edge) + 0.15)
        .max(land.height(p - edge) + 0.15)
}

/// Roads consist of short, sloped instanced sections. An elevated span
/// is used automatically when the dry-land profile drops into water.
pub fn sections(
    land: &Land,
    a: Vec2,
    b: Vec2,
    width: f32,
    emit: impl FnMut(Instance, bool, usize),
) {
    profile(land, a, b, width, false, emit)
}

/// Both the vehicle sampler and road meshes must follow these very same
/// piecewise-linear heights, including when traversing the link backwards.
pub(crate) fn link_sections(
    land: &Land,
    a: Vec2,
    b: Vec2,
    edge: Edge,
    emit: impl FnMut(Instance, bool, usize),
) {
    profile(land, a, b, edge.kind.width(), edge.raised(), emit)
}

fn profile(
    land: &Land,
    a: Vec2,
    b: Vec2,
    width: f32,
    raised: bool,
    mut emit: impl FnMut(Instance, bool, usize),
) {
    let length = a.distance(b);
    if length < 0.1 {
        return;
    }
    let u = (b - a) / length;
    let count = if raised {
        (length / 16.).round().max(1.) as usize
    } else {
        (length / 19.).ceil() as usize
    };
    let step = length / count as f32;
    let height = |p: Vec2| {
        let level = deck_level(land, p, u.perp() * width * 0.5);
        if raised {
            level + crate::road::interchange::lift(p.distance((a + b) * 0.5))
        } else {
            level
        }
    };
    let mut last = height(a);
    for j in 0..count {
        let end = a + u * (j + 1) as f32 * step;
        let center = end - u * step * 0.5;
        let next = height(end);
        let y = (last + next) * 0.5;
        let elevated = land.height(center) < 2.6;
        let thick = if raised {
            0.68
        } else if elevated {
            0.76
        } else {
            // On the downhill side a wide kerb can be well above grade.
            // Close its retaining wall under both ends and the mid-span,
            // leaving the open underside of a real bridge unchanged.
            let edge = u.perp() * (0.5 * width);
            let low = |p: Vec2| land.height(p - edge).min(land.height(p + edge));
            let drop = (last - low(end - u * step))
                .max(next - low(end))
                .max(y - low(center));
            (drop + 0.38).max(1.3)
        };
        let data = Instance::new(
            world(center, y - thick),
            vec3(step + 0.035, thick, width),
            u.to_angle(),
            7.,
            ASPHALT,
            (next - last) / step,
        );
        emit(data, elevated, j);
        last = next;
    }
}

impl Scene {
    fn clear_trees(&mut self, lo: Vec2, hi: Vec2, hit: impl Fn(Vec2) -> bool) {
        let first = chunk_index(lo);
        let last = chunk_index(hi);
        for j in first / COUNT..=last / COUNT {
            for i in first % COUNT..=last % COUNT {
                for t in &mut self.chunks[j * COUNT + i].trees {
                    if hit(t.point()) {
                        t.cleared = true;
                    }
                }
            }
        }
    }

    fn push(&mut self, active: &Affected, shape: Shape, data: Instance, max_distance: f32) {
        let chunk = chunk_index(vec2(data.origin[0], data.origin[2]));
        if !active.contains(chunk) {
            return;
        }
        self.chunks[chunk]
            .parts
            .push(Piece::new(shape, data, max_distance));
    }

    pub fn rebuild(&mut self, city: &City, land: &Land) {
        self.growing = false;
        self.growth.clear();
        let mut dirty = [true; COUNT * COUNT];
        self.rebuild_roads(city, land, &Affected::ALL, &mut dirty);
        self.reaches = crate::scene::fabric::survey(city, land);
        self.update_lots(city, land, &dirty);
        self.pave(city, &dirty);
    }

    /// A build action touches only the chunks containing changed or renumbered
    /// parcels. Removing a plot swaps the last one into the gap, so even the
    /// lookup texture tags of the other buildings stay valid.
    pub fn edit(&mut self, city: &City, land: &Land, old: &City) {
        self.publish_growth(old);
        let mut dirty = [false; COUNT * COUNT];
        let mut active = Affected::roads(&old.roads, &city.roads, &mut self.chunks);
        let mut changed = |prior: Option<Parcel>, next: Option<Parcel>| {
            for p in [prior, next].into_iter().flatten() {
                dirty[chunk_index(p.pos)] = true;
            }
            if prior != next {
                if let Some(parcel) = prior {
                    active.parcel(parcel);
                }
                if let Some(parcel) = next {
                    self.clear_parcel(parcel);
                }
            }
        };
        let styled = city.districts.style_change(&old.districts);
        for i in 0..city.lots.len().max(old.lots.len()) {
            let before = old.lots.get(i);
            let after = city.lots.get(i);
            if before != after
                || styled
                    && after.is_some_and(|l| {
                        city.districts.style_at(l.parcel.pos)
                            != old.districts.style_at(l.parcel.pos)
                    })
            {
                changed(before.map(|v| v.parcel), after.map(|v| v.parcel));
            }
        }
        for i in 0..city.sites.len().max(old.sites.len()) {
            let before = old.sites.get(i);
            let after = city.sites.get(i);
            if before != after {
                changed(before.map(|v| v.parcel), after.map(|v| v.parcel));
            }
        }
        if active.any() || city.lots.len() != old.lots.len() || dirty.contains(&true) {
            // Survey and street meshing read the same committed geometry but
            // have independent outputs. Join before placing any changed yards.
            let prior = std::mem::take(&mut self.reaches);
            let survey = || crate::scene::fabric::resurvey(city, land, old, &prior);
            let reaches = if active.any() && city.lots.len() >= 1000 {
                crate::jobs::pool()
                    .join(
                        || self.rebuild_roads(city, land, &active, &mut dirty),
                        survey,
                    )
                    .1
            } else {
                if active.any() {
                    self.rebuild_roads(city, land, &active, &mut dirty);
                }
                survey()
            };
            let (now, civic) = reaches.split_at(city.lots.len());
            let (before, civic_before) = prior.split_at(old.lots.len());
            for (lot, (id, reach)) in city.lots.iter().zip(now.iter().enumerate()) {
                if before.get(id) != Some(reach) {
                    dirty[chunk_index(lot.parcel.pos)] = true;
                }
            }
            for (site, (id, reach)) in city.sites.iter().zip(civic.iter().enumerate()) {
                if civic_before.get(id) != Some(reach) {
                    dirty[chunk_index(site.parcel.pos)] = true;
                }
            }
            self.reaches = reaches;
        }
        self.update_lots(city, land, &dirty);
        for (k, chunk) in dirty.iter_mut().enumerate() {
            *chunk |= active.contains(k);
        }
        self.pave(city, &dirty);
    }

    fn clear_parcel(&mut self, p: Parcel) {
        let r = p.size.length() * 0.5 + 4.;
        self.clear_trees(p.pos - r, p.pos + r, |point| p.contains(point, 3.));
        self.clear_ground(p.pos, r);
        self.garden_parcel(p);
        // A tight frontage or a new dead end after demolition can leave
        // less space for the turning circle. Keep the full street width
        // while clipping the extra apron to the nearest property boundary.
        let reach = p.size.length() * 0.5 + TURN_RADIUS;
        let lo = chunk_index(p.pos - reach);
        let hi = chunk_index(p.pos + reach);
        for z in lo / COUNT..=hi / COUNT {
            for x in lo % COUNT..=hi % COUNT {
                for part in &mut self.chunks[z * COUNT + x].parts {
                    if part.data.scale[3] == 7.25 {
                        let [x, _, z, _] = part.data.origin;
                        let width = part.data.scale[0].min(2. * p.turn_clearance(vec2(x, z)));
                        part.data.scale[0] = width;
                        part.data.scale[2] = width;
                    }
                }
            }
        }
    }

    fn rebuild_roads(&mut self, city: &City, land: &Land, active: &Affected, dirty: &mut [bool]) {
        // A tree can stand across a chunk boundary from its address. Register
        // street furniture in every chunk that could own that frontage.
        let mut reserved = vec![Vec::new(); self.chunks.len()];
        let mut reserve = |at: Vec2, radius: f32| {
            let lo = chunk_index(at - 30.);
            let hi = chunk_index(at + 30.);
            for row in lo / COUNT..=hi / COUNT {
                for col in lo % COUNT..=hi % COUNT {
                    let k = row * COUNT + col;
                    if active.contains(k) {
                        reserved[k].push(crate::architecture::Clearance { at, radius });
                    }
                }
            }
        };
        self.has_flyover = city.roads.edges.iter().any(|edge| edge.raised());
        for (id, c) in self.chunks.iter_mut().enumerate() {
            if !active.contains(id) {
                continue;
            }
            c.parts.clear();
            c.decks.clear();
            c.construction.fill(0);
            c.reset_garden();
            for t in &mut c.trees {
                t.cleared = false;
            }
        }
        let ends = city.roads.adjacency();
        let clearances = city.roads.clearances(&ends);
        let degrees: Vec<_> = ends.iter().map(Vec::len).collect();
        let exits: Vec<_> = ends
            .iter()
            .enumerate()
            .map(|(n, arms)| {
                arms.len() == 1
                    && crate::region::Side::at(city.roads.nodes[n])
                        .is_some_and(|side| side.accepts(city.roads.nodes[arms[0].0]))
            })
            .collect();
        let mut diameters = vec![0f32; degrees.len()];
        let mut headings = vec![0.; degrees.len()];
        let mut masks = vec![0; degrees.len()];
        for (id, &e) in city.roads.edges.iter().enumerate() {
            let [a, b] = city.roads.ends(e);
            for (i, u) in [(e.a, b - a), (e.b, a - b)] {
                let bulb = degrees[i] == 1 && !exits[i] && e.kind == RoadKind::Street;
                let w = if bulb {
                    TURN_RADIUS * 2.
                } else {
                    e.kind.width()
                };
                if w > diameters[i] {
                    diameters[i] = w;
                    headings[i] = u.to_angle();
                    masks[i] = crate::overlay::ROADS + id as u32;
                }
            }
        }
        let crossings: Vec<_> = ends
            .iter()
            .enumerate()
            .map(|(node, arms)| {
                if arms.len() > 2 {
                    roads::crossing(
                        &city.roads,
                        arms,
                        city.roads.nodes[node],
                        Vec2::from_angle(headings[node]),
                    )
                } else {
                    None
                }
            })
            .collect();
        for (edge_id, &e) in city.roads.edges.iter().enumerate() {
            let [a, b] = city.roads.ends(e);
            let mut outside = None;
            if e.part() == Some(Part::Ramp)
                && let Some(&(to, _)) = ends[e.a]
                    .iter()
                    .find(|&&(_, i)| matches!(city.roads.edges[i].part(), Some(Part::Main(_))))
            {
                let side = (city.roads.nodes[to] - a).perp_dot(b - a).signum();
                outside = Some(side);
                self.ramp_lamps(active, land, &city.roads, edge_id, side);
            }
            if !active.intersects(a, b, 44.) {
                continue;
            }
            let w = e.kind.width();
            let pad = w * 0.5 + if e.junction.is_some() { 7. } else { 4. };
            self.clear_trees(a.min(b) - pad, a.max(b) + pad, |p| distance(p, a, b) < pad);
            let u = (b - a).normalize();
            let v = u.perp();
            let len = (b - a).length();
            let mut approaches =
                roads::approaches(&city.roads, &ends, edge_id, clearances[edge_id]);
            let merges = [e.a, e.b].map(|node| city.roads.free_merge(&ends[node]));
            for (at, merge) in merges.into_iter().enumerate() {
                if exits[[e.a, e.b][at]] {
                    approaches[at].crossing = false;
                    approaches[at].paint = -2000.;
                } else if merge {
                    approaches[at].crossing = false;
                    if e.kind == RoadKind::Highway {
                        // A single-sided ramp pair needs a median break
                        // for the turn across the opposing carriageway.
                        let node = [e.a, e.b][at];
                        approaches[at].paint = if ends[node].len() == 3 { 6.4 } else { -2000. };
                    }
                }
            }
            if merges[0] && e.part() == Some(Part::Arm) {
                self.exit_sign(active, land, a, b, &ends[e.a], &city.roads);
            }
            let setbacks = approaches.each_ref().map(|a| a.paint);
            let joins = [e.a, e.b].map(|node| {
                let reach = crossings[node].as_ref()?.reach(u, w)?;
                // End the asphalt just below the 5 cm cap to avoid
                // coplanar fragments in the small overlap at the seam.
                Some((reach, grade(land, city.roads.nodes[node]) + 0.044))
            });
            if e.kind != RoadKind::Highway && len > 28. {
                for (id, dir) in [(e.a, u), (e.b, -u)] {
                    let stop = clearances[edge_id][usize::from(id == e.b)];
                    if degrees[id] < 3 || stop + 9. > len || city.roads.free_merge(&ends[id]) {
                        continue;
                    }
                    let center = city.roads.nodes[id];
                    let q = center + dir * (stop + 4.6) - dir.perp() * (w * 0.5 - 0.72);
                    let yaw = dir.to_angle();
                    let h = grade(land, q);
                    reserve(q, 1.08);
                    self.push(
                        active,
                        Shape::Signal,
                        Instance::new(
                            world(q, h - 0.65),
                            crate::mesh::street::SIGNAL_SIZE,
                            yaw,
                            16.,
                            vec3(0.084, 0.103, 0.11),
                            f32::from(dir.y.abs() > dir.x.abs()),
                        ),
                        640.,
                    );
                }
            }
            let opening = e.raised().then(|| {
                let center = (a + b) * 0.5;
                let height =
                    deck_level(land, center, v * (w * 0.5)) + crate::road::interchange::lift(0.);
                world(center, height)
            });
            let mut span = Vec::new();
            link_sections(land, a, b, e, |data, bridge, j| {
                let mut data = data;
                data.tag = crate::overlay::ROADS + edge_id as u32;
                let traveled = vec2(data.origin[0], data.origin[2]).distance(a);
                let half = data.scale[0] * 0.5;
                let start = traveled - half;
                let end = len - traveled - half;
                data.color[0] = setbacks[0] - start;
                data.color[1] = setbacks[1] - end;
                let mut surface = roads::fit_deck(data, u, joins, [start, end]);
                surface.color[2] = roads::markings(
                    &approaches,
                    j,
                    setbacks[0] - surface.color[0],
                    setbacks[1] - surface.color[1],
                    surface.scale[0],
                );
                if e.part() == Some(Part::Ramp) {
                    self.ramp_detail(active, &mut surface, &approaches, [start, end], outside);
                }
                if e.raised() {
                    self.flyover(active, land, surface, (traveled - len * 0.5).abs());
                }
                if bridge || e.raised() {
                    let chunk = chunk_index(vec2(surface.origin[0], surface.origin[2]));
                    if active.contains(chunk) {
                        self.chunks[chunk]
                            .decks
                            .push(crate::camera::Deck::new(surface, u, opening));
                    }
                }
                self.push(active, Shape::Box, surface, FAR);
                let [x, base, z, yaw] = data.origin;
                let p = vec2(x, z);
                let clearance = 0.5 * data.scale[0].hypot(w) + 2.;
                self.clear_ground(p, clearance);
                self.garden_stamp(p, Vec2::splat(clearance + 2.2), false);
                let h = base + data.scale[1];
                if e.kind == RoadKind::Highway {
                    // The concrete divider sits within the painted island.
                    // Stop short of the swept area at both ends, including
                    // skew crossings and the last few metres of a dead end.
                    let left = (surface.color[0] + 1.6).max(0.);
                    let right = (surface.color[1] + 1.6).max(0.);
                    let length = surface.scale[0] - left - right;
                    if length > 0.1 {
                        let shift = (left - right) * 0.5;
                        let [x, base, z, _] = surface.origin;
                        let height = base + surface.scale[1] + shift * surface.color[3];
                        let mut barrier = Instance::new(
                            world(vec2(x, z) + u * shift, height - 0.09),
                            vec3(length, 0.87, 0.46),
                            yaw,
                            7.1,
                            CONCRETE,
                            surface.color[3],
                        );
                        barrier.tag = data.tag;
                        self.push(active, Shape::Box, barrier, 465.);
                    }
                }
                if bridge {
                    // Leave the same opening in bridge parapets as in the
                    // approach markings. A whole rail across a T or crossing
                    // would physically block the turning lanes. Keep cable
                    // anchors and towers off those approach sections too.
                    let [left, right] = [0, 1].map(|i| {
                        if approaches[i].crossing {
                            data.color[i].max(0.)
                        } else {
                            0.
                        }
                    });
                    if left == 0. && right == 0. {
                        span.push(data);
                    }
                    if j % 2 == 0 {
                        self.push(
                            active,
                            Shape::Box,
                            Instance::new(
                                world(p, -9.),
                                vec3(2.3, h + 8.3, w * 0.65),
                                yaw,
                                0.,
                                CONCRETE,
                                0.,
                            ),
                            FAR,
                        );
                        self.wake(active, land, p, vec2(2.3, w * 0.65), yaw);
                    }
                    let rail = data.scale[0] - left - right;
                    if rail > 0.05 {
                        let shift = (left - right) * 0.5;
                        for side in [-1., 1.] {
                            let pos = p + u * shift + v * side * (w * 0.5 - 0.15);
                            self.push(
                                active,
                                Shape::Box,
                                Instance::new(
                                    world(pos, h + shift * data.color[3] - 0.16),
                                    vec3(rail, 1., 0.32),
                                    yaw,
                                    7.1,
                                    CONCRETE,
                                    data.color[3],
                                ),
                                2600.,
                            );
                        }
                    }
                }
                if !bridge && !span.is_empty() {
                    self.river_span(active, land, &span);
                    span.clear();
                }
                if j % 3 == 1
                    && e.kind != RoadKind::Highway
                    && e.part() != Some(Part::Ramp)
                    && (e.part() != Some(Part::Lower) || (traveled - len * 0.5).abs() > 20.)
                    && traveled > setbacks[0] + 3.
                    && len - traveled > setbacks[1] + 3.
                {
                    let side = if j % 2 == 0 { -1. } else { 1. };
                    let q = p + v * side * (w * 0.5 - 1.436);
                    reserve(q, 0.35);
                    // The head faces the traffic lane on either side. The
                    // whole assembly shares the same cull and shadow range.
                    let (base, turn) = crate::mesh::street::fixture(q, u, side);
                    self.push(
                        active,
                        Shape::StreetLamp,
                        Instance::new(
                            world(base, h - 0.2),
                            crate::mesh::street::LAMP_SIZE,
                            turn,
                            crate::mesh::street::LIGHT,
                            if e.kind == RoadKind::Avenue {
                                vec3(0.94, 0.958, 1.)
                            } else {
                                vec3(1., 0.865, 0.601)
                            },
                            0.,
                        ),
                        950.,
                    );
                }
            });
            self.river_span(active, land, &span);
        }
        for (k, &p) in city.roads.nodes.iter().enumerate() {
            if degrees[k] == 1 && diameters[k] == TURN_RADIUS * 2. {
                reserve(p, TURN_RADIUS + 0.46);
            }
            if degrees[k] == 0
                || exits[k]
                || !active.contains(chunk_index(p))
                || city.roads.free_merge(&ends[k])
            {
                continue;
            }
            let w = diameters[k];
            let h = grade(land, p);
            // Only an actual street dead end needs a turning bulb. Through
            // intersections use the heading and surface of the larger approach.
            let ramp_bend =
                degrees[k] == 2 && city.roads.edges[ends[k][0].1].part() == Some(Part::Ramp);
            let kind = if degrees[k] == 1 && w == TURN_RADIUS * 2. {
                7.25
            } else if degrees[k] == 2 && !ramp_bend {
                7.22
            } else {
                7.2
            };
            // Fit a rectangular deck to the overlap. A skew through-road
            // already fills the centre, so keep its cap inside the lanes.
            let axis = Vec2::from_angle(headings[k]);
            let overlap = &crossings[k];
            let mut size = Vec2::splat(w);
            let mut tint = ASPHALT;
            let mut trim = if degrees[k] == 1 { -1. } else { 0. };
            if let Some(deck) = overlap {
                size = deck.size;
                tint = Vec3::from_slice(&deck.arms);
                trim = deck.arms[3];
            } else if degrees[k] >= 3 {
                if let Some(arc) = roads::fork(&city.roads, &ends[k], p, axis, w) {
                    tint = arc.extend(0.);
                    trim = 1.;
                } else {
                    size = Vec2::splat(w - 3.1);
                }
            } else if degrees[k] == 2 {
                // The widest arm owns the cap. At a straight lane drop
                // there is no uncovered wedge, even for unequal widths.
                let other = usize::from(masks[k] == crate::overlay::ROADS + ends[k][0].1 as u32);
                let (to, id) = ends[k][other];
                let second = (city.roads.nodes[to] - p).normalize();
                let dot = axis.dot(second);
                if dot < -0.999999 {
                    continue;
                }
                if !ramp_bend && city.roads.edges[id].kind.width() == w {
                    tint = vec3(dot, axis.perp_dot(second), 0.);
                    trim = 1.;
                }
            }
            let level = if degrees[k] == 1 && kind == 7.2 {
                // A semicircular end only laps the approach by millimetres.
                // Match its actual grade at both verges, even on a hillside.
                deck_level(land, p, axis.perp() * w * 0.5) + 0.005
            } else if degrees[k] == 2 {
                h - 0.04
            } else {
                h + 0.05
            };
            let mut base = Instance::new(
                world(p, level - 0.97),
                vec3(size.x, 0.97, size.y),
                headings[k],
                kind,
                tint,
                trim,
            );
            base.tag = masks[k];
            self.push(
                active,
                if overlap.is_some() {
                    Shape::Box
                } else {
                    Shape::Tube
                },
                base,
                FAR,
            );
        }
        for site in city.sites.iter().filter(|s| s.kind.transit()) {
            reserve(site.parcel.pos, site.parcel.size.length() * 0.5 + 0.55);
        }
        self.refresh_kerbs(active, dirty);
        for (k, objects) in reserved.into_iter().enumerate() {
            if active.contains(k) && self.chunks[k].clearances != objects {
                self.chunks[k].clearances = objects;
                dirty[k] = true;
            }
        }
        for p in city
            .lots
            .iter()
            .map(|l| l.parcel)
            .chain(city.sites.iter().map(|s| s.parcel))
        {
            if active.intersects(p.pos, p.pos, p.size.length() * 0.5 + 24.) {
                self.clear_parcel(p);
            }
        }
    }

    /// Growth never moves a frontage or changes a parcel ID. Rebuild only
    /// the affected plans, copying everything else in contiguous runs. Edits
    /// and loads use update_lots to rebuild the index whenever IDs can change.
    pub fn redevelop(&mut self, city: &City, land: &Land, changed: &[bool]) {
        self.publish_growth(city);
        self.growth.resize_with(self.chunks.len(), Default::default);
        let reaches = &self.reaches;
        let rebuild = |(next, c): (&mut crate::scene::NewBuildings, &crate::scene::Chunk)| {
            if !c.lot_runs.iter().any(|run| changed[run.id]) {
                return;
            }
            next.pieces.clear();
            next.pieces.reserve(c.buildings.len());
            next.runs.clone_from(&c.lot_runs);
            next.paving = false;
            let mut source = 0;
            let mut first = 0;
            for run in &mut next.runs {
                let id = run.id;
                let end = first + run.length;
                if changed[id] {
                    next.pieces.extend_from_slice(&c.buildings[source..first]);
                    let ground = Ground::of(&city.lots[id]);
                    if run.ground != ground {
                        next.paving = true;
                        run.ground = ground;
                        run.stamp = ground.stamp(city.lots[id].parcel, reaches[id]);
                    }
                    run.length = append_plot(
                        city,
                        land,
                        id,
                        reaches[id],
                        (&c.clearances, &c.kerbs),
                        &mut next.pieces,
                        None,
                    );
                    source = end;
                }
                first = end;
            }
            next.pieces.extend_from_slice(&c.buildings[source..]);
            next.prepare_fronts();
            next.ready = true;
        };
        self.growing = true;
        // Hold a citywide wave for one frame. This separates economic work
        // and mesh generation from paving and the next GPU upload. The
        // visible lots, pick targets, shadows and paving switch together.
        if changed.iter().filter(|&&v| v).take(80).count() == 80 {
            use rayon::prelude::*;
            crate::jobs::pool().install(|| {
                // Most of the map can be empty. Split long runs so that a
                // worker with a dense district can share its remaining chunks.
                self.growth
                    .par_iter_mut()
                    .zip(&self.chunks)
                    .with_max_len(12)
                    .for_each(rebuild);
            });
        } else {
            self.growth.iter_mut().zip(&self.chunks).for_each(rebuild);
            self.publish_growth(city);
        }
    }

    pub fn publish_growth(&mut self, city: &City) {
        if !std::mem::take(&mut self.growing) {
            return;
        }
        let mut dirty = [false; COUNT * COUNT];
        let mut affected = [false; COUNT * COUNT];
        for ((next, c), status) in self.growth.iter_mut().zip(&mut self.chunks).zip(&mut dirty) {
            if std::mem::take(&mut next.ready) {
                *status = next.paving;
                next.commit_fronts(c, &mut affected);
                std::mem::swap(&mut next.pieces, &mut c.buildings);
                std::mem::swap(&mut next.runs, &mut c.lot_runs);
            }
        }
        self.reflect(&affected);
        if dirty.contains(&true) {
            self.pave(city, &dirty);
        }
        self.revision += 1;
    }

    /// Residents and lot IDs do not change with a planning style. Keep a set
    /// of chunk IDs, never stale geometry, so a second choice or an undo can
    /// supersede a pending one safely. Apply nearest neighbourhoods first.
    pub fn plan_styles(&mut self, city: &City, previous: &crate::district::Districts, focus: Vec2) {
        let current = &city.districts;
        if !current.style_change(previous) {
            return;
        }
        let mut pending = [false; COUNT * COUNT];
        for lot in &city.lots {
            let p = lot.parcel.pos;
            let index = chunk_index(p);
            if !pending[index] && lot.stage != 0 && previous.style_at(p) != current.style_at(p) {
                pending[index] = true;
            }
        }
        for i in self.style_queue.drain(..) {
            pending[i] = true;
        }
        self.style_queue
            .extend((0..pending.len()).filter(|&i| pending[i]));
        let target = chunk_index(focus);
        self.style_queue.sort_unstable_by_key(|&i| {
            let x = (i % COUNT).abs_diff(target % COUNT);
            let z = (i / COUNT).abs_diff(target / COUNT);
            std::cmp::Reverse(x * x + z * z)
        });
    }

    /// Refit a few city blocks per frame. A still capture drains all remaining
    /// work so the file always reflects the chosen style.
    pub fn refresh_styles(&mut self, city: &City, land: &Land, capture: bool) {
        if capture || !self.style_queue.is_empty() {
            self.publish_growth(city);
        }
        if self.style_queue.is_empty() {
            return;
        }
        let mut dirty = [false; COUNT * COUNT];
        let mut lots = 0;
        while let Some(index) = self.style_queue.pop() {
            dirty[index] = true;
            lots += self.chunks[index].lot_runs.len();
            if !capture && lots >= 32 {
                break;
            }
        }
        self.update_lots(city, land, &dirty);
    }

    fn update_lots(&mut self, city: &City, land: &Land, dirty: &[bool]) {
        self.style_queue.retain(|&j| !dirty[j]);
        for (c, &changed) in self.chunks.iter_mut().zip(dirty) {
            if changed {
                c.buildings.clear();
                c.lot_runs.clear();
            }
        }
        // Establish parcel order before fanning out. Each worker writes a
        // whole chunk, so a join that renumbers several blocks produces
        // exactly the same ranges, tags and instance order as a fresh load.
        let mut count = 0;
        for (id, lot) in city.lots.iter().enumerate() {
            let k = chunk_index(lot.parcel.pos);
            if dirty[k] {
                count += 1;
                self.chunks[k].lot_runs.push(LotRun {
                    id,
                    length: 0,
                    ground: Ground::of(lot),
                    stamp: None,
                });
            }
        }
        let reaches = &self.reaches;
        let build = |(c, &changed): (&mut crate::scene::Chunk, &bool)| {
            if changed {
                for run in &mut c.lot_runs {
                    let id = run.id;
                    run.length = append_plot(
                        city,
                        land,
                        id,
                        reaches[id],
                        (&c.clearances, &c.kerbs),
                        &mut c.buildings,
                        None,
                    );
                    run.stamp = run.ground.stamp(city.lots[id].parcel, reaches[id]);
                }
            }
        };
        if count >= 80 {
            use rayon::prelude::*;
            crate::jobs::pool().install(|| {
                self.chunks
                    .par_iter_mut()
                    .zip(dirty)
                    .with_min_len(4)
                    .for_each(build);
            });
        } else {
            self.chunks.iter_mut().zip(dirty).for_each(build);
        }
        for (id, site) in city.sites.iter().enumerate() {
            let k = chunk_index(site.parcel.pos);
            if dirty[k] {
                let chunk = &mut self.chunks[k];
                let pieces = &mut chunk.buildings;
                let first = pieces.len();
                crate::architecture::facility(land, site, pieces);
                let yard = self.reaches[city.lots.len() + id].yard;
                crate::architecture::civic_yard(land, site, yard, pieces);
                crate::architecture::settle(land, site.parcel, pieces, first);
                kerb::fit(land, &chunk.kerbs, pieces, first);
                for piece in &mut pieces[first..] {
                    piece.data.tag = crate::overlay::SITES + id as u32;
                }
            }
        }
        self.update_fronts(dirty);
        self.revision += 1;
    }
}

pub fn outline(out: &mut Batches, land: &Land, points: &[Vec2], width: f32, color: Vec3) {
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        sections(land, a, b, width, |mut data, _, _| {
            data.origin[1] += data.scale[1] + 0.65;
            data.scale[1] = 0.36;
            data.scale[3] = 13.;
            data.color[..3].copy_from_slice(&color.to_array());
            out.add(Shape::Box, data);
        });
    }
}

impl Scene {
    /// Extent of the disturbed water. The renderer indexes all nearby piers
    /// and shades their overlapping wakes on the same continuous surface.
    fn wake(&mut self, active: &Affected, land: &Land, p: Vec2, pier: Vec2, yaw: f32) {
        if land.height(p) > -0.4 {
            return;
        }
        let flow = land.flow(p);
        let speed = flow.length();
        if speed < 0.12 {
            return;
        }
        let run = flow / speed;
        let turn = run.rotate(Vec2::from_angle(-yaw)).abs();
        // Size of the pier along the current and across it.
        let depth = pier.dot(turn);
        let slim = pier.min_element();
        let breadth = slim + 0.22 * (pier.dot(vec2(turn.y, turn.x)) - slim);
        let length = depth + 8. + 15. * speed;
        let width = breadth + length * 0.46 + 2.;
        let mid = p + run * (length * 0.5 - depth * 0.5 - 2.5);
        self.push(
            active,
            Shape::Water,
            Instance::new(
                world(mid, 0.),
                vec3(length, 1., width),
                run.to_angle(),
                2.,
                vec3(depth, breadth, speed),
                1.,
            ),
            1300.,
        );
    }

    /// A long arterial crossing receives two reinforced towers with fan stays.
    /// Short local roads keep the simpler concrete beam deck and parapets.
    fn river_span(&mut self, active: &Affected, land: &Land, run: &[Instance]) {
        let Some(first) = run.first() else { return };
        let [step, _, width, _] = first.scale;
        let pitch = step - 0.035;
        let length = run.len() as f32 * pitch;
        if width < 15. || length < 148. {
            return;
        }
        let yaw = first.origin[3];
        let axis = Vec2::from_angle(yaw);
        let face = axis.perp();
        let origin = vec2(first.origin[0], first.origin[2]) - axis * pitch * 0.5;
        let coat = vec3(0.84, 0.83, 0.77);
        let steel = vec3(0.395, 0.464, 0.52);
        let height = (length * 0.148).clamp(25., 69.);
        for at in [length * 0.25, length * 0.75] {
            let base = origin + axis * at;
            let top = 3.6 + height;
            let mast = |side: f32| base + face * (width * 0.5 + 0.48) * side;
            for side in [-1., 1.] {
                let p = mast(side);
                self.wake(active, land, p, Vec2::splat(5.34), yaw);
                self.push(
                    active,
                    Shape::Tube,
                    Instance::new(world(p, -12.), vec3(5.34, 13.1, 5.34), yaw, 0., steel, 0.),
                    FAR,
                );
                self.push(
                    active,
                    Shape::Box,
                    Instance::new(
                        world(p, 0.79),
                        vec3(3.57, top - 0.75, 2.38),
                        yaw,
                        0.,
                        coat,
                        0.,
                    ),
                    FAR,
                );
                self.push(
                    active,
                    Shape::Box,
                    Instance::new(
                        world(p, top - 0.38),
                        vec3(3.98, 0.58, 2.59),
                        yaw,
                        4.,
                        steel,
                        0.,
                    ),
                    3900.,
                );
                self.push(
                    active,
                    Shape::Box,
                    Instance::new(
                        world(p, top + 0.2),
                        vec3(0.36, 0.34, 0.36),
                        yaw,
                        12.,
                        vec3(1., 0.21, 0.12),
                        0.25,
                    ),
                    1900.,
                );
                for sign in [-1., 1.] {
                    for wire in 1..=8 {
                        let f = wire as f32 / 8.;
                        let offset = sign * length * 0.239 * f;
                        let high = top - (1. - f) * height * 0.36 - 1.7;
                        // Keep the cable plane inside the mast and attach
                        // it to the actual sloped parapet, even near shore.
                        let along = at + offset;
                        let section = (along / pitch) as usize;
                        let deck = run[section];
                        let local = along - (section as f32 + 0.5) * pitch;
                        let low = deck.origin[1] + deck.scale[1] + deck.color[3] * local + 0.65;
                        let slope = (low - high) / offset;
                        let shoe = origin + axis * along + face * (width * 0.5 - 0.15) * side;
                        let mid = shoe - axis * offset * 0.5;
                        let size = vec3(
                            offset.abs() + 0.02,
                            (1. + slope * slope).sqrt() * 0.17,
                            0.18,
                        );
                        self.push(
                            active,
                            Shape::Box,
                            Instance::new(
                                world(mid, (low + high) * 0.5),
                                size,
                                yaw,
                                7.1,
                                coat,
                                slope,
                            ),
                            3200.,
                        );
                        self.push(
                            active,
                            Shape::Box,
                            Instance::new(
                                world(shoe, low - 0.22),
                                vec3(0.91, 0.61, 0.51),
                                yaw,
                                7.1,
                                steel,
                                deck.color[3],
                            ),
                            460.,
                        );
                    }
                }
            }
            for y in [1.4, top - 4.7] {
                self.push(
                    active,
                    Shape::Box,
                    Instance::new(
                        world(base, y),
                        vec3(2.65, 1.61, width + 1.57),
                        yaw,
                        0.,
                        coat,
                        0.,
                    ),
                    FAR,
                );
            }
        }
    }
}

pub fn paint(out: &mut Batches, land: &Land, p: Parcel, color: Vec3) {
    let extent = (p.size - 0.50).max(Vec2::splat(0.65));
    let mut sheet = Instance::new(
        world(p.pos, land.height(p.pos) + 0.42),
        vec3(extent.x, 0.1, extent.y),
        p.yaw,
        13.1,
        color,
        0.,
    );
    sheet.lod_end = -FAR;
    out.add(Shape::Ground, sheet);
}
pub fn reach(out: &mut Batches, land: &Land, center: Vec2, r: f32, w: f32, color: Vec3) {
    let circle: [Vec2; 80] = std::array::from_fn(|i| {
        center + Vec2::from_angle(std::f32::consts::TAU * i as f32 / 80.) * r
    });
    outline(out, land, &circle, w, color);
}
