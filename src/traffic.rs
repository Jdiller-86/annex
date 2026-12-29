//! Visual traffic is sampled from continuous streams on connected roads.
//! No simulated residents, vehicle entities, or per-frame route searches.
#[cfg(test)]
mod edits;
#[cfg(test)]
mod motion;
mod outside;
mod sidewalk;
use crate::{
    camera::View,
    city::{City, Service},
    construction::{link_sections, rgb},
    land::{Land, hash, pair, random, smooth, world},
    mesh::{Batches, Instance, Shape},
    road::{Edge, RoadKind, Roads, interchange::Part},
    simulation::Simulation,
};
use glam::{Vec2, vec3};
use sidewalk::Sidewalk;
use std::f32::consts::FRAC_PI_2;

#[derive(Default)]
pub struct Traffic {
    lines: Vec<Line>,
    exits: std::collections::BTreeMap<usize, outside::Road>,
    activity: Vec<f32>,
    pub clock: f32,
}
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Line {
    kind: RoadKind,
    key: u32,
    bus: bool,
    livery: Option<[u8; 3]>,
    lanes: Vec<Lane>,
    segments: Vec<Segment>,
    length: f32,
    flow: f32,
    advance: f32,
    loop_slots: i32,
    ends: [f32; 2],
}

// The lenses in world.wgsl use two ten-second phases. At a skew junction
// both through routes can face the same green. Give them alternate greens.
#[derive(Clone, Copy, Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Gate {
    clearance: f32,
    vertical: bool,
    split: bool,
    cycle_mask: i32,
    turn: i32,
}
impl Gate {
    // The light at the start of a run faces the previous arm. Its axis
    // can differ from this arm's light when the road bends across 45°.
    fn departure(self) -> bool {
        self.vertical ^ self.split
    }

    fn open(self, phase: i32) -> bool {
        phase.div_euclid(2) & self.cycle_mask == self.turn
    }
}

const MAX_SPACING: f32 = 9.52;
const SLOTS: usize = 6;
const FREE_SPACING: f32 = 12.;
const FREE_SLOTS: u32 = 16384;

// A split or demolition can renumber every subsequent edge. Nodes survive
// both, so seed each stream from its directed approach instead.
fn approach_seed(origin: Vec2, to: usize) -> u32 {
    hash(pair(origin.x.round() as i32, origin.y.round() as i32) ^ to as u32)
}

// Cache the lane's six release times and queue distances when roads change.
// No vehicle positions or identities persist between frames.
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Lane {
    seed: u32,
    offset: f32,
    bus: bool,
    slots: [[f32; 2]; SLOTS],
    capacity: i32,
}
impl Lane {
    // Each driver holds a slightly different line through a bend.
    // The key, and thus this offset, survives the next junction.
    fn track(&self, key: u32) -> f32 {
        self.offset + ((key >> 24) as f32 - 127.5) * (0.22 / 255.)
    }

    fn new(seed: u32, offset: f32, bus: bool, clearance: f32) -> Self {
        let mut delay = (2.46 + random(seed) * 1.2).max((clearance + 12.6) / 12.6);
        let mut setback = 8.31 + 1.14 * random(seed ^ 0x37d);
        // Accumulate individual gaps, so adjacent queues don't form the
        // same evenly spaced rows. Preserve room for a bus at the front.
        let slots = std::array::from_fn(|i| {
            let key = seed ^ pair(i as i32, 17);
            let slot = [delay, setback];
            delay += 0.88 + 0.25 * random(key);
            setback += MAX_SPACING - 1.24 * random(key ^ 0x315);
            slot
        });
        // Leave the amber part of the cycle clear, even at a long skew.
        let capacity = slots.iter().take_while(|s| s[0] < 8.5).count() as i32;
        Self {
            seed,
            offset,
            bus,
            slots,
            capacity,
        }
    }
}

// A wave of vehicles crosses successive junction centres at known times.
// Long links can contain multiple waves, and the same vehicle key follows
// each slot through the next block in either direction.
#[derive(Clone, Copy, Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Block {
    start: f32,
    len: f32,
    gates: [Gate; 2],
    runs: [Run; 2],
}
#[derive(Clone, Copy, Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Run {
    phase: i32,
    ticks: i32,
    speed: f32,
    room: i32,
}
impl Run {
    fn new(len: f32, gates: [Gate; 2], phase: i32) -> Self {
        let change = i32::from(gates[0].departure() != gates[1].vertical);
        let cycles = ((len / 21. - 10. * change as f32) / 20.).ceil() as i32;
        let mut ticks = cycles * 2 + change;
        // Two nearby skew crossings may reserve the same alternate green.
        // In that case the platoon needs one extra cycle between them.
        let shared = gates[0].cycle_mask.min(gates[1].cycle_mask);
        let shift = (i32::from(gates[0].departure()) + ticks) / 2;
        ticks += 2 * ((gates[1].turn - gates[0].turn - shift) & shared);
        let duration = ticks as f32 * 10.;
        let speed = (len / (duration - 6.)).clamp(12.6, 21.);
        // Reserve the upstream crossing, the nose of a coach at the stop
        // bar and any following wave already travelling along a long link.
        let period = (1 + gates[0].cycle_mask.max(gates[1].cycle_mask)) as f32 * 20.;
        let space = len
            - gates[0].clearance
            - gates[1].clearance
            - 17.5
            - (duration - period).max(0.) * speed;
        let room = ((space / MAX_SPACING).floor() as i32 + 1).clamp(0, SLOTS as i32);
        Self {
            phase,
            ticks,
            speed,
            room,
        }
    }
}

impl Block {
    fn new(start: f32, len: f32, gates: [Gate; 2], phases: &mut [i32; 2]) -> Self {
        let forward = Run::new(len, gates, phases[1]);
        let mut reverse = Run::new(len, [gates[1], gates[0]], phases[0]);
        reverse.phase -= reverse.ticks;
        *phases = [reverse.phase, forward.phase + forward.ticks];
        Self {
            start,
            len,
            gates,
            runs: [reverse, forward],
        }
    }

    fn travel(&self, lane: &Lane, slot: i32, wave: i32, clock: f32) -> Option<(f32, u32, bool)> {
        let end = usize::from(lane.offset > 0.);
        let Run {
            phase,
            ticks,
            speed,
            ..
        } = self.runs[end];
        let [start, spacing] = lane.slots[slot as usize];
        let t = clock - phase as f32 * 10. - start;
        let cycle = (t * 0.05).floor() as i32 - wave;
        let local = t - cycle as f32 * 20.;
        let duration = ticks as f32 * 10.;
        let entry = 2 * cycle + phase;
        if local >= duration
            || !self.gates[1 - end].open(entry)
            || !self.gates[end].open(entry + ticks)
        {
            return None;
        }
        let key = |i| hash(lane.seed ^ pair(i, cycle.rem_euclid(64)));
        let coach = lane.bus && key(0).is_multiple_of(3);
        let setback = self.gates[end].clearance + spacing + if coach { 2.46 } else { 0. };
        let stop = self.len - setback;
        // Round the two corners of the distance/time graph with parabolas.
        // This gives constant braking, a stationary queue and a rolling start.
        let ramp = (0.5 * (speed * duration - self.len))
            .min(14.)
            .min(stop)
            .min(setback);
        let ease = |x: f32, r: f32| {
            if x >= r {
                x
            } else if x <= -r {
                0.
            } else {
                (x + r).powi(2) / (4. * r)
            }
        };
        let launch = ramp.min((start * speed - setback - 1.).max(0.));
        let at = stop - ease(stop - local * speed, ramp)
            + ease(setback - (duration - local) * speed, launch);
        Some((
            self.start + if end == 1 { at } else { self.len - at },
            key(slot),
            coach && slot == 0,
        ))
    }
}
// At a join, intersect the two offset lane lines, then round their common
// corner. Simply offsetting each chord made cars jump sideways on bends.
#[derive(Clone, Copy, Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Bend {
    miter: f32,
    tangent: Vec2,
    reach: f32,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
struct Segment {
    // An outer segment is a visual continuation. Its edge and end node
    // refer to the last buildable approach and never extend the model.
    outside: bool,
    node: usize,
    band: Block,
    edge: usize,
    base: f32,
    a: Vec2,
    u: Vec2,
    length: f32,
    bends: [Bend; 2],
    deck: Vec<[f32; 2]>,
    bridge: bool,
    walk: Option<Sidewalk>,
}
impl Segment {
    fn sample_deck(land: &Land, a: Vec2, b: Vec2, edge: Edge) -> (Vec<[f32; 2]>, bool) {
        let mut deck = Vec::new();
        let mut bridge = edge.raised() || edge.part() == Some(Part::Ramp);
        link_sections(land, a, b, edge, |p, elevated, _| {
            bridge |= elevated;
            deck.push([p.origin[1] + p.scale[1], p.color[3]]);
        });
        (deck, bridge)
    }

    fn lane(&self, local: f32, offset: f32) -> (Vec2, Vec2) {
        let [a, b] = self.bends;
        let mut p = self.a + self.u * local + self.u.perp() * offset;
        if a.reach == 0. && b.reach == 0. {
            return (p, self.u);
        }
        // An outside lane can extend several metres past the centreline
        // join. Ease that displacement in near the bend, so the queue
        // stays behind its painted stop bar. On very short chords keep
        // the linear interpolation between the two offset intersections.
        const TAPER: f32 = 24.;
        let shift = if self.length < TAPER {
            a.miter + (b.miter - a.miter) * (local / self.length)
        } else {
            a.miter * smooth(TAPER, 0., local) + b.miter * smooth(TAPER, 0., self.length - local)
        } * offset;
        p += self.u * shift;
        for (bend, distance, sign) in [(a, local, -1.), (b, self.length - local, 1.)] {
            let distance = distance + sign * (bend.miter * offset - shift);
            if bend.reach > 0. && distance < bend.reach {
                let t = 1. - distance / bend.reach;
                p += bend.tangent * (sign * 0.5 * bend.reach * t * t);
                return (p, (self.u + bend.tangent * t).normalize());
            }
        }
        (p, self.u)
    }
    fn elevation(&self, local: f32) -> (f32, f32) {
        let step = self.length / self.deck.len() as f32;
        let section = ((local / step) as usize).min(self.deck.len() - 1);
        let [y, slope] = self.deck[section];
        (y + slope * (local - (section as f32 + 0.5) * step), slope)
    }

    // The road deck is piecewise linear. Sample both axles over a crest
    // instead of snapping the whole vehicle to the slope under its pivot.
    fn ride(&self, local: f32, axle: f32) -> (f32, f32) {
        let (height, slope) = if self.deck.len() == 1 {
            self.elevation(local)
        } else {
            let a = self.elevation(local - axle).0;
            let b = self.elevation(local + axle).0;
            ((a + b) * 0.5, (b - a) * 0.5 / axle)
        };
        // Junction caps are 5 cm higher than ordinary asphalt.
        let d = self.base + local - self.band.start;
        let lift = if self.band.len > 0. {
            (self.band.gates[0].clearance - d)
                .max(self.band.gates[1].clearance + d - self.band.len)
                .mul_add(0.25, 0.75)
                .clamp(0., 1.)
        } else {
            0.
        };
        (height + 0.012 + lift * 0.041, slope)
    }
}

impl Traffic {
    pub fn new(city: &City, land: &Land, sim: &Simulation) -> Self {
        let mut traffic = Self {
            clock: 6. + (city.tick % 12800) as f32 * 0.1,
            ..Self::default()
        };
        traffic.edit_roads(&city.roads, &Roads::default(), land);
        traffic.refresh_edit(city, sim);
        traffic
    }

    // Terrain is immutable during construction. Keep only the samples for
    // identical directed spans. Junctions, signals and trims can change even
    // on a surviving edge, so always derive those from the new graph.
    pub fn edit_roads(&mut self, roads: &Roads, old: &Roads, land: &Land) {
        if roads == old {
            return;
        }
        let adjacency = roads.adjacency();
        let mut previous = Vec::new();
        previous.resize_with(roads.edges.len(), || None);
        for line in &mut self.lines {
            let mut advance = Some(line.advance);
            for s in line.segments.iter_mut().filter(|s| !s.outside) {
                // Progress is anchored to the first real span. Its base can be
                // nonzero when the first few kilometres are outside the map.
                let origin = advance.take();
                if roads.nodes.get(s.node) == Some(&old.nodes[s.node])
                    && let Some(&(_, id)) = adjacency[s.node].iter().find(|&&(from, id)| {
                        roads.nodes[from] == s.a
                            && roads.edges[id].kind == line.kind
                            && roads.edges[id].junction == old.edges[s.edge].junction
                    })
                {
                    previous[id] = Some((s, origin));
                }
            }
        }
        let clearances = roads.clearances(&adjacency);
        // Pair the straightest compatible approaches through each junction,
        // including bent streets made of short chords. Unmatched arms are ends.
        let mut links = vec![[None; 2]; roads.edges.len()];
        let end = |edge: usize, node: usize| usize::from(roads.edges[edge].b == node);
        let mut pairs = Vec::new();
        for (node, adj) in adjacency.iter().enumerate() {
            for (i, &(a, e)) in adj.iter().enumerate() {
                let u = (roads.nodes[node] - roads.nodes[a]).normalize();
                for &(b, f) in &adj[i + 1..] {
                    if roads.edges[e].kind != roads.edges[f].kind {
                        continue;
                    }
                    let dot = u.dot((roads.nodes[b] - roads.nodes[node]).normalize());
                    if dot > 0.7 {
                        pairs.push((dot, e, f));
                    }
                }
            }
            pairs.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
            for (_, a, b) in pairs.drain(..) {
                let (x, y) = (end(a, node), end(b, node));
                if links[a][x].is_none() && links[b][y].is_none() {
                    links[a][x] = Some(b);
                    links[b][y] = Some(a);
                }
            }
        }
        let mut gates: Vec<_> = clearances
            .iter()
            .map(|cuts| {
                cuts.map(|clearance| Gate {
                    clearance,
                    ..Gate::default()
                })
            })
            .collect();
        let mut routes = Vec::new();
        for (node, arms) in adjacency.iter().enumerate() {
            routes.clear();
            for &(to, id) in arms {
                let u = (roads.nodes[to] - roads.nodes[node]).normalize();
                let vertical = u.y.abs() > u.x.abs();
                gates[id][end(id, node)].vertical = vertical;
                if arms.len() > 2
                    && let Some(next) = links[id][end(id, node)]
                    && id < next
                {
                    routes.push((id, next, u, vertical));
                }
            }
            for (i, &(id, next, u, vertical)) in routes.iter().enumerate() {
                let split = gates[next][end(next, node)].vertical != vertical;
                let skew = routes.len() > 2
                    || routes.iter().any(|&(other, opposite, v, axis)| {
                        id != other
                            && (split
                                || vertical == axis
                                || vertical == gates[opposite][end(opposite, node)].vertical
                                || u.dot(v).abs() > 0.4)
                    });
                for edge in [id, next] {
                    let gate = &mut gates[edge][end(edge, node)];
                    gate.split = split;
                    if skew {
                        gate.cycle_mask = routes.len().next_power_of_two() as i32 - 1;
                        gate.turn = i as i32;
                    }
                }
            }
        }
        let gate = |edge: usize, node: usize| gates[edge][end(edge, node)];
        let controlled =
            |node: usize| adjacency[node].len() >= 3 && !roads.free_merge(&adjacency[node]);
        let trim = |edge: usize, node: usize| {
            if adjacency[node].len() > 1 && links[edge][end(edge, node)].is_none() {
                gate(edge, node).clearance
            } else {
                0.
            }
        };
        let mut seen = vec![false; roads.edges.len()];
        let mut lines = Vec::new();
        let mut exits = std::mem::take(&mut self.exits);
        for cyclic in [false, true] {
            for (start, edge) in roads.edges.iter().enumerate() {
                if seen[start] || (!cyclic && links[start].iter().all(Option::is_some)) {
                    continue;
                }
                let mut from = if links[start][0].is_none() {
                    edge.a
                } else {
                    edge.b
                };
                let mut id = start;
                let next = if edge.a == from { edge.b } else { edge.a };
                let key = approach_seed(roads.nodes[from], next);
                let mut line = Line {
                    kind: edge.kind,
                    key,
                    bus: false,
                    livery: None,
                    lanes: Vec::new(),
                    segments: Vec::new(),
                    length: 0.,
                    flow: 0.,
                    advance: random(key) * 100.,
                    loop_slots: 0,
                    ends: [trim(start, from), 0.],
                };
                let mut start_of_block = 0;
                let mut phases = [0; 2];
                let mut clearance = 0.0_f32;
                let mut first = from;
                while !seen[id] {
                    seen[id] = true;
                    let e = roads.edges[id];
                    let to = if e.a == from { e.b } else { e.a };
                    let (a, b) = (roads.nodes[from], roads.nodes[to]);
                    let length = a.distance(b);
                    let u = (b - a) / length;
                    let (deck, bridge) = if let Some((s, advance)) = previous[id].take()
                        && s.node == to
                    {
                        // Uncontrolled lanes measure progress from the line origin.
                        if id == start
                            && let Some(advance) = advance
                        {
                            line.advance = advance;
                        }
                        (std::mem::take(&mut s.deck), s.bridge)
                    } else {
                        Segment::sample_deck(land, a, b, e)
                    };
                    if !deck.is_empty() {
                        line.segments.push(Segment {
                            outside: false,
                            node: to,
                            band: Block::default(),
                            edge: id,
                            base: line.length,
                            a,
                            u,
                            length,
                            bends: [Bend::default(); 2],
                            deck,
                            bridge,
                            walk: if bridge {
                                None
                            } else {
                                Sidewalk::new(
                                    e.kind,
                                    [gate(id, from).clearance, gate(id, to).clearance],
                                    length,
                                    approach_seed(a, to),
                                )
                            },
                        });
                        line.length += length;
                    }
                    if let Some(next) = links[id][end(id, to)] {
                        id = next;
                        from = to;
                    } else {
                        line.ends[1] = trim(id, to);
                        break;
                    }
                }
                if !cyclic && !line.segments.is_empty() {
                    let last = line.segments.last().unwrap().node;
                    for (entry, node) in [(true, first), (false, last)] {
                        if let [(other, edge)] = adjacency[node].as_slice()
                            && let Some(side) = crate::region::Side::at(roads.nodes[node])
                            && side.accepts(roads.nodes[*other])
                        {
                            let road = exits
                                .remove(&node)
                                .filter(|old| old.matches(roads, node, *edge))
                                .unwrap_or_else(|| outside::Road::new(land, roads, node, *edge));
                            road.join(&mut line, node, *edge, entry);
                            self.exits.insert(node, road);
                        }
                    }
                }
                for j in 0..line.segments.len() {
                    let k = (j + 1) % line.segments.len();
                    if k == 0 && !cyclic {
                        break;
                    }
                    let (a, b) = (&line.segments[j], &line.segments[k]);
                    let tangent = (b.u - a.u) * 0.5;
                    if tangent.length_squared() < 1e-8 {
                        continue;
                    }
                    let miter = a.u.perp_dot(b.u) / (1. + a.u.dot(b.u));
                    let reach = (0.32 * a.length.min(b.length))
                        .min(10.)
                        .min(1.7 / tangent.length());
                    line.segments[j].bends[1] = Bend {
                        miter: -miter,
                        tangent,
                        reach,
                    };
                    line.segments[k].bends[0] = Bend {
                        miter,
                        tangent: -tangent,
                        reach,
                    };
                }
                for j in 0..line.segments.len() {
                    let last = &line.segments[j];
                    let to = last.node;
                    if !controlled(to) && j + 1 < line.segments.len() {
                        continue;
                    }
                    let start = line.segments[start_of_block].base;
                    let len = last.base + last.length - start;
                    if controlled(to) || controlled(first) {
                        let mut a = gate(line.segments[start_of_block].edge, first);
                        let mut b = gate(last.edge, to);
                        clearance = clearance.max(a.clearance).max(b.clearance);
                        if !controlled(first) {
                            a.vertical = b.departure();
                            a.split = b.split;
                        } else if !controlled(to) {
                            b.vertical = a.departure();
                            b.split = a.split;
                        }
                        if start_of_block == 0 {
                            phases = [-i32::from(a.vertical), i32::from(a.departure())];
                        }
                        let band = Block::new(start, len, [a, b], &mut phases);
                        for s in &mut line.segments[start_of_block..=j] {
                            s.band = band;
                        }
                    }
                    first = to;
                    start_of_block = j + 1;
                }
                if line.length > 21. {
                    // An open stream clipped to a loop can put its first
                    // and last vehicles on top of one another. Fit an exact
                    // number of slots and carry their keys around the join.
                    if cyclic && line.segments[0].band.len == 0. {
                        line.loop_slots = (line.length / FREE_SPACING).floor() as i32;
                        line.advance = line.advance.rem_euclid(line.length);
                    }
                    let (count, verge) = match line.kind {
                        RoadKind::Street => (1, 1.55),
                        RoadKind::Avenue => (2, 1.55),
                        RoadKind::Highway => (3, 1.25),
                    };
                    let width = (line.kind.width() * 0.5 - verge) / count as f32;
                    line.lanes = (0..count * 2)
                        .map(|i| {
                            let sign = if i % 2 == 0 { 1. } else { -1. };
                            Lane::new(
                                hash(key ^ ((i + 1) * 3137)),
                                sign * (0.5 + (i / 2) as f32) * width,
                                false,
                                clearance,
                            )
                        })
                        .collect();
                    lines.push(line);
                }
            }
        }
        outside::clear_verges(&mut self.exits);
        self.lines = lines;
        self.activity.resize(roads.edges.len(), 0.);
    }

    pub fn refresh_edit(&mut self, city: &City, sim: &Simulation) {
        // A second stop activates both approaches in its component.
        let mut stops = vec![None; sim.network.components];
        let mut bus = vec![false; city.roads.edges.len()];
        for (i, (site, access)) in city.sites.iter().zip(&sim.network.sites).enumerate() {
            if site.kind == Service::Bus
                && !sim.network.lines.claimed(i)
                && let Some(link) = access
                && let Some(other) = stops[link.component].replace(link.edge)
            {
                bus[other] = true;
                bus[link.edge] = true;
            }
        }
        // Keep one livery along each continuous traffic stream, including
        // curves and signal queues. The Lines map shows exact turns and stops.
        let mut colors = Vec::new();
        for (service, run) in city.transit_lines.iter().zip(&sim.network.lines.runs) {
            if service.mode == crate::transit::Mode::Bus
                && run.cost > 0
                && let Ok(path) = &run.path
            {
                colors.resize(bus.len(), None);
                for &edge in &path.edges {
                    colors[edge].get_or_insert(service.color_rgb());
                }
            }
        }
        for line in &mut self.lines {
            line.livery = if colors.is_empty() {
                None
            } else {
                line.segments.iter().find_map(|s| colors[s.edge])
            };
            line.bus = line.livery.is_some() || line.segments.iter().any(|s| bus[s.edge]);
            // Lanes come in pairs from the median out to the kerb.
            for lane in line.lanes.iter_mut().rev().take(2) {
                lane.bus = line.bus;
            }
        }
        self.refresh(city, sim);
    }

    pub fn refresh(&mut self, city: &City, sim: &Simulation) {
        self.activity.fill(0.);
        for (lot, link) in city.lots.iter().zip(&sim.network.lots) {
            if let Some(access) = link {
                let intensity = match lot.zone {
                    crate::city::Zone::Commerce => 1.0,
                    crate::city::Zone::Housing => 0.22,
                    _ => 0.1,
                };
                self.activity[access.edge] += lot.occupied as f32 * intensity;
            }
        }
        for l in &mut self.lines {
            let (volume, length) =
                l.segments
                    .iter()
                    .filter(|s| !s.outside)
                    .fold((0., 0.), |(sum, len), s| {
                        (
                            sum + sim.network.load[s.edge].min(2.) * s.length,
                            len + s.length,
                        )
                    });
            let load = volume / length;
            l.flow = if load > 0.001 {
                (load.sqrt() * 0.92 + 0.08).min(1.32)
            } else {
                0.
            };
        }
    }
    pub fn animate(&mut self, dt: f32) {
        self.clock = (self.clock + dt).rem_euclid(1280.);
        for l in &mut self.lines {
            let cruise = match l.kind {
                RoadKind::Street => 10.4,
                RoadKind::Avenue => 15.1,
                RoadKind::Highway => 26.,
            };
            let speed = cruise / (1. + 2.5 * l.flow.powi(4));
            let period = if l.loop_slots > 0 {
                l.length
            } else {
                FREE_SPACING * FREE_SLOTS as f32
            };
            l.advance = (l.advance + speed * dt).rem_euclid(period);
        }
    }
    pub fn draw(&self, v: &View, out: &mut Batches) {
        // A coach or lorry on an arterial still spans several pixels after
        // a car on a side street is lost. Stagger cars by their persistent
        // key, never by frame, so streams thin smoothly as the view recedes.
        let arterial = v.lens.detail_end(3080.);
        if v.altitude() > arterial + 300. {
            return;
        }
        for road in self.exits.values() {
            road.draw(v, out);
        }
        for l in &self.lines {
            let cutoff = match l.kind {
                RoadKind::Street => v.lens.detail_end(2310.),
                RoadKind::Avenue => v.lens.detail_end(2810.),
                RoadKind::Highway => arterial,
            };
            let demand = (1. + l.flow * 4.9).round() as i32;
            let spacing = if l.loop_slots > 0 {
                l.length / l.loop_slots as f32
            } else {
                FREE_SPACING
            };
            for s in &l.segments {
                let mid = world(s.a + s.u * (s.length * 0.5), s.deck[s.deck.len() / 2][0]);
                let radius = 18. + s.length * 0.52;
                let distance = v.lens.distance_squared(mid);
                // Outside the playable edge the modelled road itself ends
                // at 1700 m. No traffic may travel beyond the visible deck.
                let range = if s.outside { 1550. } else { cutoff };
                if distance > (range + 20. + radius).powi(2) || !v.visible(mid, radius) {
                    continue;
                }
                if let Some(walk) = &s.walk
                    && distance < (225. + radius).powi(2)
                {
                    walk.draw(s, self.clock, self.activity[s.edge], v, out);
                }
                if l.flow == 0. {
                    continue;
                }
                let controlled = s.band.len > 0.;
                for lane in &l.lanes {
                    let sign = lane.offset.signum();
                    let run = s.band.runs[usize::from(sign > 0.)];
                    let slots = demand.min(run.room).min(lane.capacity);
                    let (start, finish, shift) = if controlled {
                        (0, slots * ((run.ticks + 1) / 2), 0.)
                    } else {
                        let shift = l.advance * sign + random(lane.seed) * 67.;
                        (
                            ((s.base - shift) / spacing).ceil() as i32,
                            ((s.base + s.length - shift) / spacing).ceil() as i32,
                            shift,
                        )
                    };
                    for index in start..finish {
                        let (at, key, coach) = if controlled {
                            let (slot, wave) = if index < slots {
                                (index, 0)
                            } else {
                                (index % slots, index / slots)
                            };
                            let Some(sample) = s.band.travel(lane, slot, wave, self.clock) else {
                                continue;
                            };
                            sample
                        } else {
                            let slot = if l.loop_slots > 0 {
                                index.rem_euclid(l.loop_slots) as u32
                            } else {
                                index as u32 & (FREE_SLOTS - 1)
                            };
                            (
                                index as f32 * spacing + shift,
                                hash(lane.seed ^ slot),
                                lane.bus && slot.is_multiple_of(28),
                            )
                        };
                        if at < s.base || at >= s.base + s.length {
                            continue;
                        }
                        if !controlled && !coach && random(key) > l.flow * 0.73 {
                            continue;
                        }
                        let (shape, extent) = if coach {
                            (Shape::Coach, Shape::coach_extent(l.kind))
                        } else {
                            Shape::car(random(key ^ 0x99ef), random(key ^ 11))
                        };
                        // An unmatched arm has no path through the junction.
                        // Keep its entire footprint outside the crossing.
                        let half = extent.z * 0.51;
                        if (l.ends[0] > 0. && at < l.ends[0] + half)
                            || (l.ends[1] > 0. && l.length - at < l.ends[1] + half)
                        {
                            continue;
                        }
                        let end = if coach || s.outside {
                            range
                        } else {
                            range * (0.76 + 0.24 * random(key ^ 0x31c2))
                        };
                        if distance > (end + radius).powi(2) {
                            continue;
                        }
                        let local = at - s.base;
                        let (height, slope) = s.ride(local, extent.z * shape.axle());
                        let (point, tangent) = s.lane(local, lane.track(key));
                        let pos = world(point, height);
                        if v.lens.distance_squared(pos) > end * end
                            || !v.visible(pos, if coach { 7. } else { 4.6 })
                        {
                            continue;
                        }
                        let yaw = tangent.to_angle() + FRAC_PI_2 * sign;
                        let mut vehicle = if coach {
                            const LIVERY: [[u8; 3]; 3] =
                                [[48, 163, 146], [49, 118, 154], [196, 87, 49]];
                            Instance::new(
                                pos,
                                extent,
                                yaw,
                                14.1,
                                rgb(l.livery.unwrap_or(LIVERY[l.key as usize % LIVERY.len()])),
                                -sign * slope,
                            )
                        } else {
                            const PAINT: [[u8; 3]; 20] = [
                                [231, 234, 235],
                                [181, 187, 196],
                                [44, 60, 79],
                                [180, 46, 30],
                                [59, 71, 85],
                                [238, 235, 224],
                                [148, 158, 173],
                                [44, 48, 47],
                                [32, 92, 112],
                                [215, 153, 66],
                                [137, 36, 40],
                                [69, 91, 84],
                                [206, 202, 195],
                                [59, 81, 123],
                                [168, 179, 181],
                                [94, 96, 100],
                                [227, 224, 215],
                                [78, 68, 62],
                                [141, 158, 142],
                                [88, 99, 114],
                            ];
                            let paint = if shape == Shape::Delivery && key.is_multiple_of(2) {
                                [222, 225, 219]
                            } else {
                                PAINT[key as usize % PAINT.len()]
                            };
                            Instance::new(
                                pos,
                                extent,
                                yaw,
                                14.05,
                                rgb(paint) * (0.89 + 0.17 * random(key ^ 0xdc36)),
                                -sign * slope,
                            )
                        };
                        vehicle.lod_end = end;
                        out.add(shape.at_distance(v.lens.distance_squared(pos)), vehicle);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Camera;
    #[test]
    fn streams_follow_roads_and_pause_with_the_clock() {
        let land = Land::generate(1764);
        let city = crate::play::starter(&land).unwrap();
        let sim = Simulation::new(&city, &land);
        let mut traffic = Traffic::new(&city, &land, &sim);
        let view = Camera::default().view(&land, [1600, 900]);
        let mut b = Batches::default();
        assert!(traffic.lines.iter().any(|l| l.bus && l.length > 500.));
        let positions = |t: &Traffic, b: &mut Batches| {
            b.clear();
            t.draw(&view, b);
            Shape::VEHICLES
                .iter()
                .flat_map(|&s| &b.groups[s as usize])
                .map(|c| c.origin)
                .collect::<Vec<_>>()
        };
        let first = positions(&traffic, &mut b);
        assert!(first.len() > 10);
        traffic.animate(0.);
        assert_eq!(positions(&traffic, &mut b), first);
        traffic.animate(0.2);
        assert_ne!(positions(&traffic, &mut b), first);
        for p in first {
            let q = glam::vec2(p[0], p[2]);
            assert!(city.roads.closest(q, 12.).is_some());
            assert!((p[1] - crate::road::grade(&land, q)).abs() < 0.6);
        }
    }
}

#[cfg(test)]
mod signal_tests {
    use super::*;
    use crate::camera::Camera;
    use glam::vec2;

    // Test actual oriented footprints, including the rear of a departing
    // bus. Comparing the distance between pivots misses crossing collisions.
    pub(super) fn disjoint(a: &Instance, b: &Instance) -> bool {
        let dir = |v: &Instance| Vec2::from_angle(v.origin[3]);
        let center = |v: &Instance| vec2(v.origin[0], v.origin[2]);
        let delta = center(a) - center(b);
        if delta.length_squared() > 144. {
            return true;
        }
        let (u, v) = (dir(a), dir(b));
        [u, u.perp(), v, v.perp()].into_iter().any(|axis| {
            let radius = |c: &Instance, normal: Vec2| {
                (c.scale[0] * axis.dot(normal).abs() + c.scale[2] * axis.perp_dot(normal).abs())
                    * 0.5
            };
            delta.dot(axis).abs() > radius(a, u) + radius(b, v)
        })
    }

    #[test]
    fn curved_lane_joins_preserve_position_and_heading() {
        let land = Land::generate(1764);
        let mut city = City::empty(land.seed);
        let center = vec2(-640., -288.);
        let points = [
            center - Vec2::X * 53.,
            center,
            center + vec2(31., 17.),
            center + vec2(67., 19.),
        ];
        for span in points.windows(2) {
            city.roads.build(&[[span[0], span[1]]], RoadKind::Avenue);
        }
        let traffic = Traffic::new(&city, &land, &Simulation::new(&city, &land));
        assert_eq!(traffic.lines.len(), 1);
        for pair in traffic.lines[0].segments.windows(2) {
            for offset in [-5.5875, -1.8625, 1.8625, 5.5875] {
                let (a, u) = pair[0].lane(pair[0].length, offset);
                let (b, v) = pair[1].lane(0., offset);
                assert!(a.distance(b) < 0.001 && u.dot(v) > 0.99999);
            }
        }
    }

    #[test]
    fn busy_sidewalks_clear_each_other_the_kerb_and_lamps() {
        let land = Land::generate(1764);
        let focus = vec2(-640., -288.);
        let view = Camera {
            focus,
            distance: 100.,
            pitch: 1.56,
            yaw: 0.,
        }
        .view(&land, [1600, 900]);
        let mut city = City::empty(land.seed);
        city.roads.build(
            &[[focus - Vec2::X * 64., focus + Vec2::X * 64.]],
            RoadKind::Avenue,
        );
        let mut traffic = Traffic::new(&city, &land, &Simulation::new(&city, &land));
        traffic.activity.fill(1_000.);
        let mut batch = Batches::default();
        for step in 0..500 {
            traffic.clock = step as f32 * 0.37;
            batch.clear();
            traffic.draw(&view, &mut batch);
            let walkers = &batch.groups[Shape::Pedestrian as usize];
            assert!(walkers.len() > 20);
            for (i, p) in walkers.iter().enumerate() {
                let at = |v: &Instance| vec2(v.origin[0], v.origin[2]);
                let radius = |v: &Instance| v.scale[0] * 0.28;
                let inset = 9. - (p.origin[2] - focus.y).abs();
                assert!(inset > radius(p) && inset + radius(p) + 0.065 < 1.436);
                for other in &walkers[i + 1..] {
                    assert!(at(p).distance(at(other)) > radius(p) + radius(other));
                }
            }
        }
    }

    #[test]
    fn visible_traffic_keeps_clear_on_short_long_and_skew_approaches() {
        let land = Land::generate(1764);
        let focus = vec2(-640., -288.);
        let view = Camera {
            focus,
            distance: 230.,
            pitch: 1.56,
            yaw: 0.,
        }
        .view(&land, [1600, 900]);
        let mut batch = Batches::default();
        for (half, angles) in [
            (39., &[0., FRAC_PI_2][..]),
            (128., &[0., FRAC_PI_2]),
            (330., &[0., FRAC_PI_2]),
            (145., &[0., 0.67]),
            (575., &[0., FRAC_PI_2]),
            (160., &[0., 0.96, 2.14]),
        ] {
            let mut city = City::empty(land.seed);
            for &angle in angles {
                let arm = Vec2::from_angle(angle) * half;
                city.roads
                    .build(&[[focus - arm, focus + arm]], RoadKind::Avenue);
            }
            let mut traffic = Traffic::new(&city, &land, &Simulation::new(&city, &land));
            for line in &mut traffic.lines {
                line.flow = 1.32;
                for lane in &mut line.lanes {
                    lane.bus = lane.offset.abs() > 3.;
                }
            }
            let mut seen = vec![false; angles.len()];
            for tick in 0..400 * angles.len().next_power_of_two() {
                traffic.clock = tick as f32 * 0.05;
                batch.clear();
                traffic.draw(&view, &mut batch);
                let cars: Vec<_> = Shape::VEHICLES
                    .iter()
                    .flat_map(|&s| &batch.groups[s as usize])
                    .collect();
                for (i, a) in cars.iter().enumerate() {
                    let p = vec2(a.origin[0], a.origin[2]) - focus;
                    if p.length_squared() < 7. * 7. {
                        for (k, &angle) in angles.iter().enumerate() {
                            seen[k] |= (a.origin[3] - angle).cos().abs() < 0.01;
                        }
                    }
                    for b in &cars[i + 1..] {
                        assert!(
                            disjoint(a, b),
                            "half {half}, angles {angles:?}, t {}, {a:?} {b:?}",
                            traffic.clock
                        );
                    }
                }
            }
            assert!(
                seen.into_iter().all(|v| v),
                "missing through traffic at {half}, {angles:?}"
            );
        }
    }
    #[test]
    fn vehicle_and_coach_keys_survive_junctions_and_clock_wrap() {
        let gate = Gate {
            clearance: 42.,
            ..Gate::default()
        };
        let mut phases = [0; 2];
        let a = Block::new(0., 160., [gate; 2], &mut phases);
        let b = Block::new(160., 575., [gate; 2], &mut phases);
        for (incoming, outgoing, sign) in [(a, b, 1.), (b, a, -1.)] {
            let end = usize::from(sign > 0.);
            let run = incoming.runs[end];
            let wave = (run.ticks - 1) / 2;
            for seed in 0..24 {
                let lane = Lane::new(seed, sign, true, 42.);
                for slot in 0..lane.capacity.min(run.room) {
                    let start = lane.slots[slot as usize][0];
                    let sample = |clock| incoming.travel(&lane, slot, wave, clock).unwrap();
                    // A very long skew stop line still holds on red.
                    assert!((sample(-0.1).0 - sample(0.).0).abs() < 0.001);
                    let (p, key, bus) = sample(start - 0.001);
                    let (q, next, coach) = outgoing.travel(&lane, slot, 0, start + 0.001).unwrap();
                    assert_eq!((key, bus), (next, coach));
                    assert!((p - 160.).abs() < 0.03 && (q - 160.).abs() < 0.03);
                    assert_eq!(sample(0.).1, sample(1280.).1);
                }
            }
        }
    }

    #[test]
    fn crossing_streams_have_clearance_for_an_entire_signal_cycle() {
        let h = Gate {
            clearance: 9.,
            ..Gate::default()
        };
        let u = Block::new(0., 128., [h; 2], &mut [0, 0]);
        let v = Block::new(
            0.,
            96.,
            [Gate {
                vertical: true,
                ..h
            }; 2],
            &mut [-1, 1],
        );
        for step in 0..2000 {
            let clock = step as f32 * 0.01;
            let mut moving = [false; 2];
            for (axis, band) in [u, v].iter().enumerate() {
                for sign in [-1., 1.] {
                    for lane in 0..4 {
                        let stream = Lane::new(lane, sign, true, 9.);
                        let mut locations = Vec::new();
                        for i in 0..6 {
                            let (pos, _, _) = band.travel(&stream, i, 0, clock).unwrap();
                            assert!((0.0..=band.len).contains(&pos));
                            if pos.min(band.len - pos) < 14.4 {
                                moving[axis] = true;
                            }
                            locations.push(pos);
                        }
                        locations.sort_by(f32::total_cmp);
                        assert!(locations.windows(2).all(|w| w[1] - w[0] > 8.1));
                    }
                }
            }
            assert!(!moving[0] || !moving[1], "conflict at {clock}");
        }
    }
}
