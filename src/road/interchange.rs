//! Rigid highway junctions. The centre is never fed through the planar
//! stroke splitter. Traffic, overlays and coverage still see ordinary links
//! with common node IDs only where drivers can actually turn.
mod install;
#[cfg(test)]
mod tests;

use super::{Edge, RoadKind, Roads, distance};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Design {
    Diamond,
    Overpass,
    Ramps,
}

impl Design {
    pub fn name(self) -> &'static str {
        match self {
            Self::Diamond => "Diamond",
            Self::Overpass => "Overpass",
            Self::Ramps => "Ramp pair",
        }
    }

    pub fn elevated(self) -> bool {
        self != Self::Ramps
    }

    // Mainline half-length, cross-road half-length, ground approach.
    // Keep terminals on grid points for the next drag.
    fn dimensions(self) -> (f32, f32, f32) {
        match self {
            Self::Diamond => (192., 96., 64.),
            Self::Overpass => (160., 48., 64.),
            Self::Ramps => (144., 80., 64.),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    Main(Design),
    Lower,
    Ramp,
    // The last node of each arm is a connection point.
    Arm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    // Node IDs survive splits, deletion and overlay renumbering.
    pub anchor: usize,
    pub part: Part,
}

impl Edge {
    pub fn raised(self) -> bool {
        matches!(self.part(), Some(Part::Main(design)) if design.elevated())
    }
}

impl Roads {
    // A grade-separated crossing deliberately has no central node.
    // Give a retrofit the same magnetic centre as an ordinary junction.
    pub fn overpass_near(&self, p: Vec2, range: f32) -> Option<(usize, Vec2)> {
        self.edges.iter().find_map(|&e| {
            if e.part() != Some(Part::Main(Design::Overpass)) {
                return None;
            }
            let [a, b] = self.ends(e);
            let center = (a + b) * 0.5;
            (p.distance_squared(center) < range * range).then_some((e.a, center))
        })
    }

    /// Each slip road is a contiguous chain, ordered from the trunk to
    /// the local crossing. Present its curves as one road for inspection.
    pub fn section(&self, id: usize) -> std::ops::Range<usize> {
        let mut range = id..id + 1;
        if self.edges[id].part() == Some(Part::Ramp) {
            let continues = |i: usize| {
                let (a, b) = (self.edges[i], self.edges[i + 1]);
                a.b == b.a && a.junction == b.junction
            };
            while range.start != 0 && continues(range.start - 1) {
                range.start -= 1;
            }
            while range.end < self.edges.len() && continues(range.end - 1) {
                range.end += 1;
            }
        }
        range
    }

    // Mainline streams continue across the twin ramp junctions without
    // either a traffic light or a pedestrian crossing on the motorway.
    pub fn free_merge(&self, arms: &[(usize, usize)]) -> bool {
        arms.len() >= 3
            && arms.iter().any(|&(_, id)| {
                matches!(
                    self.edges[id].part(),
                    Some(Part::Main(Design::Diamond | Design::Ramps))
                )
            })
    }
}

pub struct Layout {
    pub design: Design,
    pub graph: Roads,
    center: Vec2,
    axis: Vec2,
    cross: RoadKind,
    price: i64,
}

const ALIGN: f32 = 0.015;
const DECK_COST: i64 = 12_000;

/// Both the placement grade check and the vehicle/deck sampler use this
/// rise above the base road. Keep 32 m level over the lower carriageway
/// and ease into the 8.26% climb with two short vertical curves.
pub(crate) fn lift(offset: f32) -> f32 {
    let t = (144. - offset).clamp(0., 128.);
    let transition = |x: f32| x * x / 32.;
    (match t {
        d if d < 16. => transition(d),
        d if d > 112. => 112. - transition(128. - d),
        d => d - 8.,
    }) * (9.25 / 112.)
}

impl Layout {
    /// The pointer has already been snapped by the same grid and deck
    /// picker used for strokes. Prefer a highway at a four-way crossing.
    pub fn at(roads: &Roads, design: Design, center: Vec2, cursor: Vec2, grid: bool) -> Self {
        let delta = cursor - center;
        let mut axis = Vec2::X;
        let mut attached = false;
        let mut street = None;
        let mut cross = RoadKind::Avenue;
        for &edge in &roads.edges {
            let [a, b] = roads.ends(edge);
            if distance(center, a, b) > ALIGN {
                continue;
            }
            let dir = (b - a).normalize();
            if edge.kind == RoadKind::Highway {
                if !attached {
                    axis = dir;
                } else if dir.dot(axis).abs() < 0.01 {
                    cross = RoadKind::Highway;
                }
                attached = true;
            } else {
                cross = edge.kind;
                street = Some(if center.distance(a) < center.distance(b) {
                    b
                } else {
                    a
                });
                if !attached {
                    axis = -dir.perp();
                }
            }
        }
        // Grid mode quantises headings in the open. A host fixes the
        // heading. Drag to the other side of the trunk to mirror an exit.
        if !attached && street.is_none() {
            if delta.length_squared() > 12. * 12. {
                axis = delta.normalize();
                if grid {
                    let step = std::f32::consts::FRAC_PI_4;
                    axis = Vec2::from_angle((axis.to_angle() / step).round() * step);
                }
            }
        } else if cross == RoadKind::Highway && design == Design::Overpass {
            // At a highway crossing either road can go over. Pull along
            // the desired upper road to select it.
            if delta.dot(axis.perp()).abs() > delta.dot(axis).abs().max(12.) {
                axis = axis.perp();
            }
        } else if design == Design::Ramps {
            let side = delta.dot(axis.perp());
            if side < -8.
                || (side.abs() <= 8. && street.is_some_and(|p| (p - center).dot(axis.perp()) < 0.))
            {
                axis = -axis;
            }
        }
        Self::new(design, center, axis, cross)
    }

    fn new(design: Design, center: Vec2, axis: Vec2, cross: RoadKind) -> Self {
        let mut graph = Roads::default();
        let mut add = |a, b, kind, part| {
            let mut node = |p| {
                if let Some(id) = graph.nodes.iter().position(|&n| n == p) {
                    id
                } else {
                    graph.nodes.push(p);
                    graph.nodes.len() - 1
                }
            };
            graph.edges.push(Edge {
                a: node(a),
                b: node(b),
                kind,
                junction: Some(Member { anchor: 0, part }),
            });
        };
        let (x, z, reach) = design.dimensions();
        let main = |sign: f32| vec2(sign * x, 0.);
        let side = |sign: f32| vec2(0., sign * z);
        add(main(-1.), main(1.), RoadKind::Highway, Part::Main(design));
        if design.elevated() {
            add(side(-1.), side(1.), cross, Part::Lower);
        }
        for sign in [-1., 1.] {
            add(
                main(sign),
                vec2(sign * (x + reach), 0.),
                RoadKind::Highway,
                Part::Arm,
            );
        }
        for s in [-1., 1.] {
            if design == Design::Ramps && s < 0. {
                continue;
            }
            add(side(s), vec2(0., s * (z + reach)), cross, Part::Arm);
            if design == Design::Overpass {
                continue;
            }
            for sign in [-1., 1.] {
                // Straight throat at each end. The cubic is tangent to the
                // diverging arm and arrives square to the local crossing.
                let p = |along, across| vec2(sign * along, s * across);
                let a = p(x - 52., 24.);
                let b = p(28., z);
                let c = a + (a - main(sign)) * 0.55;
                let d = p(28. + (x - 80.) * 0.41, z);
                add(main(sign), a, RoadKind::Street, Part::Ramp);
                let mut last = a;
                const BENDS: usize = 12;
                for j in 1..=BENDS {
                    let t = j as f32 / BENDS as f32;
                    let q = c.lerp(d, t);
                    let next = if j == BENDS {
                        b
                    } else {
                        a.lerp(c, t).lerp(q, t).lerp(q.lerp(d.lerp(b, t), t), t)
                    };
                    add(last, next, RoadKind::Street, Part::Ramp);
                    last = next;
                }
                add(b, side(s), RoadKind::Street, Part::Ramp);
            }
        }
        // Price the rigid footprint once in local metres. Rounding each
        // short chord in world coordinates would make the bill depend on
        // heading and distance from the origin.
        let pavement: f32 = graph
            .edges
            .iter()
            .map(|&e| {
                let [a, b] = graph.ends(e);
                let rate = if e.part() == Some(Part::Ramp) {
                    10.
                } else {
                    e.kind.cost()
                };
                a.distance(b) * rate
            })
            .sum();
        let price = pavement.round() as i64 + if design.elevated() { DECK_COST } else { 0 };
        for p in &mut graph.nodes {
            *p = center + axis * p.x + axis.perp() * p.y;
        }
        Self {
            design,
            graph,
            center,
            axis,
            cross,
            price,
        }
    }

    pub fn ports(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.graph
            .edges
            .iter()
            .filter(|e| e.part() == Some(Part::Arm))
            .map(|e| self.graph.nodes[e.b])
    }

    pub fn two_highways(&self) -> bool {
        self.cross == RoadKind::Highway
    }
}
