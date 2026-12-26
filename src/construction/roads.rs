//! The stop line clears the whole junction, but the two footways end at
//! their own corners. On a skew crossing these can be many metres apart.
use super::*;
use crate::road::Roads;

pub(super) struct Approach {
    pub(super) paint: f32,
    pub(super) crossing: bool,
    pub(super) corners: [f32; 2],
    inner: [f32; 2],
    merge: Option<RoadKind>,
}

pub(super) fn approaches(
    roads: &Roads,
    ends: &[Vec<(usize, usize)>],
    id: usize,
    clearance: [f32; 2],
) -> [Approach; 2] {
    let e = roads.edges[id];
    let [a, b] = roads.ends(e);
    let axis = (b - a).normalize();
    let side = axis.perp();
    let half = e.kind.width() * 0.5;
    [0, 1].map(|i| {
        let node = [e.a, e.b][i];
        let arms = &ends[node];
        let u = if i == 0 { axis } else { -axis };
        let mut corners = [0f32; 2];
        let mut inner = [0f32; 2];
        let mut sharp = false;
        let mut merge = None;
        for &(to, other) in arms {
            if other == id {
                continue;
            }
            let v = (roads.nodes[to] - roads.nodes[node]).normalize();
            let across = side.dot(v);
            let cos = u.dot(v);
            let w = roads.edges[other].kind.width() * 0.5;
            if across.abs() < 0.018 && cos < 0. {
                // Keep a lane drop inside the wider reservation. A short
                // link needs the space for the junction at its other end.
                if arms.len() == 2 && w < half && a.distance(b) > 2. * half + 19. {
                    merge = Some(roads.edges[other].kind);
                }
                continue;
            }
            // Intersect the two outside edges, ignoring a continuation
            // behind the node. Keep the side index in the deck's frame
            // even when looking back down the road from its second end.
            let sine = across.abs().max(0.12);
            let side = usize::from(across > 0.);
            let reach = (w + half * cos) / sine;
            // A narrow branch at a shallow angle can start entirely
            // inside an avenue. Its inner edge meets the avenue later,
            // leaving a strip of sidewalk between the node and the fork.
            let first = ((half * cos - w) / sine).max(0.);
            if reach > 0. && (corners[side] == 0. || first < inner[side]) {
                inner[side] = first;
            }
            corners[side] = corners[side].max(reach.min(42.));
            sharp |= cos > -0.8;
        }
        let crossing = arms.len() >= 3;
        let paint = if crossing {
            clearance[i] + 0.1
        } else if arms.len() == 1 {
            if e.kind == RoadKind::Street {
                TURN_RADIUS
            } else {
                half
            }
        } else if merge.is_some() {
            half
        } else if sharp {
            corners[0].max(corners[1])
        } else {
            -2000.
        };
        Approach {
            paint,
            crossing,
            corners,
            inner,
            merge,
        }
    })
}

// Store the two footway cuts in the existing lamp phase channel. Each
// side has one byte: seven bits in quarter metres and the trimming end.
// A section is at most 19.035 m. A link with both junctions in a single
// section uses the two paint setbacks as a conservative fallback (127).
// The high bits identify signal A, signal B, and the receiving lane count
// on the section(s) at a change in road class.
pub(super) fn markings(ends: &[Approach; 2], j: usize, start: f32, end: f32, length: f32) -> f32 {
    let mut bits = j % 6;
    for i in 0..2 {
        let mut a = (ends[0].corners[i] - start).max(0.);
        let mut b = (ends[1].corners[i] - end).max(0.);
        let inner_a = ends[0].inner[i] - start;
        let inner_b = ends[1].inner[i] - end;
        if inner_a > 0.1 && inner_a > length - a {
            a = 0.;
            b = b.max(length - inner_a);
        } else if inner_b > 0.1 && inner_b > length - b {
            a = a.max(length - inner_b);
            b = 0.;
        }
        let cut = if a > 0.1 && b > 0.1 {
            127
        } else if b > a {
            128 | ((b * 4.).round() as usize).min(126)
        } else {
            ((a * 4.).round() as usize).min(126)
        };
        bits |= cut << (3 + i * 8);
        bits |= usize::from(ends[i].crossing) << (19 + i);
        if let Some(kind) = ends[i].merge
            && [start, end][i] < ends[i].paint
        {
            bits |= if kind == RoadKind::Street { 1 } else { 2 } << 21;
        }
    }
    bits as f32
}

/// The intersection owns the overlap, including the four corner returns.
/// Keep the half-width of each arm in local +X, -X, +Z, -Z order. A missing
/// arm has a continuous sidewalk across the back of the T.
pub(super) struct Crossing {
    pub(super) size: Vec2,
    pub(super) arms: [f32; 4],
    axis: Vec2,
}

pub(super) fn crossing(
    roads: &Roads,
    arms: &[(usize, usize)],
    center: Vec2,
    axis: Vec2,
) -> Option<Crossing> {
    let mut size = Vec2::splat(f32::INFINITY);
    let mut radii = [0.; 4];
    for &(to, id) in arms {
        let dir = (roads.nodes[to] - center).normalize();
        let width = roads.edges[id].kind.width();
        if axis.dot(dir).abs() < 0.018 {
            size.x = size.x.min(width);
            radii[2 + usize::from(axis.perp_dot(dir) < 0.)] = width * 0.5;
        } else if axis.perp_dot(dir).abs() < 0.018 {
            size.y = size.y.min(width);
            radii[usize::from(axis.dot(dir) < 0.)] = width * 0.5;
        } else {
            return None;
        }
    }
    size.is_finite().then_some(Crossing {
        size,
        arms: radii,
        axis,
    })
}

impl Crossing {
    // A wider arm at a road-class transition still needs its full width
    // up to the node. Only trim a strip covered by the entire deck.
    pub(super) fn reach(&self, dir: Vec2, width: f32) -> Option<f32> {
        let aligned = self.axis.dot(dir).abs() > 0.5;
        if self.axis.perp_dot(dir).abs().min(self.axis.dot(dir).abs()) > 0.001 {
            return None;
        }
        let (along, across) = if aligned {
            (self.size.x, self.size.y)
        } else {
            (self.size.y, self.size.x)
        };
        (across == width).then_some(along * 0.5)
    }
}

/// Meet the level intersection at its perimeter, not at the centre of
/// a second, overlapping slope. The shared terrain/vehicle samples stay
/// unchanged. Keep the uncut strip for steep slopes and tiny links.
pub(super) fn fit_deck(
    mut data: Instance,
    dir: Vec2,
    joins: [Option<(f32, f32)>; 2],
    distances: [f32; 2],
) -> Instance {
    let [length, height, _, _] = data.scale;
    let mid = data.origin[1] + height;
    let rise = data.color[3] * length * 0.5;
    let original = [mid - rise, mid + rise];
    let mut y = original;
    let mut cuts = [0.; 2];
    for (i, join) in joins.into_iter().enumerate() {
        if let Some((reach, target)) = join
            && distances[i] < 0.
        {
            let cut = reach - distances[i] - 0.035;
            let at_edge = original[i] + (original[1 - i] - original[i]) * cut / length;
            if (target - at_edge).abs() < 0.16 {
                cuts[i] = cut;
                y[i] = target;
            }
        }
    }
    let extent = length - cuts[0] - cuts[1];
    if extent < 2. || cuts == [0., 0.] {
        return data;
    }
    let shift = dir * ((cuts[0] - cuts[1]) * 0.5);
    data.origin[0] += shift.x;
    data.origin[1] = (y[0] + y[1]) * 0.5 - height;
    data.origin[2] += shift.y;
    data.scale[0] = extent;
    data.color[0] -= cuts[0];
    data.color[1] -= cuts[1];
    data.color[3] = (y[1] - y[0]) / extent;
    data
}

/// Outside arc of a fork. In the frame of the widest arm the exposed
/// sector must be on its back half. Intersect each incident road strip
/// with the circle and retain the gap facing away from the approaches.
pub(super) fn fork(
    roads: &Roads,
    arms: &[(usize, usize)],
    center: Vec2,
    axis: Vec2,
    width: f32,
) -> Option<Vec2> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let mut arc = vec2(-FRAC_PI_2, FRAC_PI_2);
    for &(to, id) in arms {
        let dir = (roads.nodes[to] - center).normalize();
        let theta = axis.perp_dot(dir).atan2(axis.dot(dir));
        let opening = (roads.edges[id].kind.width() / width).asin();
        if theta >= 0. {
            arc.y = arc.y.min(PI - theta - opening);
        } else {
            arc.x = arc.x.max(-PI - theta + opening);
        }
    }
    (arc.y - arc.x > 0.02).then_some(vec2(arc.x.sin(), arc.y.sin()))
}
