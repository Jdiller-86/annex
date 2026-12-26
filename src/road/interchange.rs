//! Rigid highway junctions. The centre is never fed through the planar
//! stroke splitter. Traffic, overlays and coverage still see ordinary links
//! with common node IDs only where drivers can actually turn.
mod install;
#[cfg(test)]
mod tests;

use super::{Edge, RoadKind, Roads, distance};
use glam::Vec2;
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
    // Mainline streams continue across the twin ramp junctions without
    // either a traffic light or a pedestrian crossing on the motorway.
    pub fn free_merge(&self, arms: &[(usize, usize)]) -> bool {
        arms.len() == 4
            && arms
                .iter()
                .any(|&(_, id)| self.edges[id].part() == Some(Part::Main(Design::Diamond)))
    }
}

pub struct Layout {
    pub design: Design,
    pub graph: Roads,
    center: Vec2,
    axis: Vec2,
    cross: RoadKind,
}

const ALIGN: f32 = 0.015;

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
        let position = |x, z| center + axis * x + axis.perp() * z;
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
        let main = |sign: f32| position(sign * x, 0.);
        let side = |sign: f32| position(0., sign * z);
        add(main(-1.), main(1.), RoadKind::Highway, Part::Main(design));
        if design.elevated() {
            add(side(-1.), side(1.), cross, Part::Lower);
        }
        for sign in [-1., 1.] {
            add(
                main(sign),
                position(sign * (x + reach), 0.),
                RoadKind::Highway,
                Part::Arm,
            );
        }
        for s in [-1., 1.] {
            if design == Design::Ramps && s < 0. {
                continue;
            }
            add(side(s), position(0., s * (z + reach)), cross, Part::Arm);
            if design == Design::Overpass {
                continue;
            }
            for sign in [-1., 1.] {
                // Straight throat at each end. The cubic is tangent to the
                // diverging arm and arrives square to the local crossing.
                let p = |along, across| position(sign * along, s * across);
                let a = p(x - 52., 24.);
                let b = p(36., z);
                let c = a + (a - main(sign)) * 0.56;
                let d = p(36. + (x - 88.) * 0.33, z);
                add(main(sign), a, RoadKind::Street, Part::Ramp);
                let mut last = a;
                for j in 1..=8 {
                    let t = j as f32 / 8.;
                    let q = c.lerp(d, t);
                    let next = if j == 8 {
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
        Self {
            design,
            graph,
            center,
            axis,
            cross,
        }
    }

    pub fn ports(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.graph
            .edges
            .iter()
            .filter(|e| e.part() == Some(Part::Arm))
            .map(|e| self.graph.nodes[e.b])
    }
}
