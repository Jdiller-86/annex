//! Floor finishes share a single UV origin. Each corner receives the
//! same contact term on all adjacent tiles, including across transitions
//! between flooring materials. There is no mesh under the garden.
use super::*;
const CAP: Paint = Paint(0x57493e, 1);
/// The plain top of a wall which has been cut or stops below the ceiling.
const CUT: Paint = Paint(0xd9d3c4, 36);
const SKIRT: Paint = Paint(0xede3d2, 0);
const OUTLINE: Paint = Paint(0x443c38, 0);
const SILL: Paint = Paint(0xece8da, 1);

impl Walls {
    pub(super) fn high(
        self,
        h: &House,
        level: u8,
        edge: Edge,
        eye: Vec2,
        focus: Option<[Vec2; 2]>,
    ) -> bool {
        match self {
            Self::Open => false,
            Self::Up => true,
            Self::Auto => {
                let side = |v: Vec2| {
                    if edge.vertical {
                        v.x - edge.x as f32
                    } else {
                        v.y - edge.z as f32
                    }
                };
                let dir = side(eye);
                // In a close shot, keep the room's backdrop and its pictures.
                // Cut an entire wall run if either face is on its far side.
                if let Some(points) = focus {
                    return dir.abs() > 0.09
                        && points.iter().all(|&p| side(p) * dir.signum() > 0.10);
                }
                let [a, b] = edge.tiles().map(|t| h.tile(level, t) > 0);
                if a == b {
                    return false;
                }
                (dir > 0.0) == b
            }
        }
    }
}
fn shade(h: &House, l: u8) -> Vec<u8> {
    let width = h.width as usize + 1;
    let mut dark = vec![0.; width * (h.depth as usize + 1)];
    for wall in &h.levels[l as usize].walls {
        let e = wall.edge;
        let factor = if wall.face.walk() { 0.116 } else { 0.223 };
        let corner = e.z as usize * width + e.x as usize;
        dark[corner] += factor;
        dark[corner + if e.vertical { width } else { 1 }] += factor;
    }
    for item in &h.items {
        let Some(s) = item.at else {
            continue;
        };
        if s.level != l || item.form().place() != Place::Floor {
            continue;
        }
        let [a, b] = item.size();
        let lo = item.center() - vec2(a as f32, b as f32) * 0.25;
        let hi = item.center() + vec2(a as f32, b as f32) * 0.25;
        for z in lo.y.floor() as i16..=hi.y.ceil() as i16 {
            for x in lo.x.floor() as i16..=hi.x.ceil() as i16 {
                let at = vec2(x as f32, z as f32);
                let d = at.distance(at.clamp(lo, hi));
                dark[z as usize * width + x as usize] += 0.24 * (1. - d / 0.72).max(0.);
            }
        }
    }
    dark.into_iter()
        .map(|v| (63. * (1. - v.min(0.441))).round() as u8)
        .collect()
}
fn corner(data: &[u8], width: usize, idx: usize) -> f32 {
    let mut result = 0;
    for delta in [width + 1, width, 1, 0] {
        result = (result << 6) + u32::from(data[idx + delta]);
    }
    result as f32
}

/// The home as the sun sees it, with every wall and a ceiling.
pub(super) fn whole(h: &House, l: u8, view: &View, doors: &doors::Doors) -> Model {
    let mut m = shell(h, l, view, Walls::Up, None, doors);
    let s = h.frame.scale;
    for z in 0..h.depth {
        for x in 0..h.width {
            if h.tile(l, [x, z]) > 0 {
                let at = vec2(x as f32 + 0.5, z as f32 + 0.5) * s;
                let y = h.frame.rise * (l + 1) as f32 - 0.05;
                m.block([at.x, y, at.y], [s.x + 0.2, 0.1, s.y + 0.2], CUT);
            }
        }
    }
    m
}
pub(super) fn shell(
    h: &House,
    l: u8,
    view: &View,
    walls: Walls,
    subjects: Option<[Vec3; 2]>,
    doors: &doors::Doors,
) -> Model {
    let frame = h.frame;
    let eye = frame.local(view.eye.xz());
    let focus = subjects.map(|points| points.map(|p| frame.local(p.xz())));
    let local = |p| yaw(frame.yaw).conjugate() * (p - frame.position(Vec2::ZERO, 0));
    let mut shell = Model::default();
    let sx = frame.scale.x;
    let sz = frame.scale.y;
    let storey = frame.rise;
    let corners = shade(h, l);
    let grid = h.width as usize + 1;
    if frame.flat {
        // A horizontal slice at the level of the front door leaves
        // the elevation and windows of the apartments below intact.
        shell.block(
            [h.width as f32 * sx * 0.5, -0.121, h.depth as f32 * sz * 0.5],
            [
                h.width as f32 * sx + 0.183,
                0.211,
                h.depth as f32 * sz + 0.183,
            ],
            OUTLINE,
        );
    }
    for i in 0..=l {
        let level = &h.levels[i as usize];
        let y = storey * i as f32;
        for z in 0..h.depth {
            for x in 0..h.width {
                let t = [x, z];
                let k = h.tile(i, t);
                if k == 0 || h.stairwell(i, t) {
                    continue;
                }
                let p = [(x as f32 + 0.5) * sx, y - 0.067, (z as f32 + 0.5) * sz];
                let c = if i == l {
                    corner(&corners, grid, z as usize * grid + x as usize)
                } else {
                    0xd34d34 as f32
                };
                if i != l && h.tile(i + 1, t) != 0 && !h.stair_at(i, t) {
                    continue;
                }
                let paint = Paint(SURFACES[k as usize].1, 20 + k);
                shell.block(p, [sx, 0.133, sz], paint).extra = c;
            }
        }
        for w in &level.walls {
            let e = w.edge;
            let outer = h.outer(i, e);
            if i < l && !outer {
                continue;
            }
            let (span, rotation) = if e.vertical { (sz, QUARTER) } else { (sx, 0.) };
            let middle = e.middle() * frame.scale;
            let translate = vec3(middle.x, y, middle.y);
            let turned = yaw(rotation);
            let start = shell.parts.len();
            let high = i < l || walls.high(h, i, e, eye, focus);
            let paper = w.color_at(eye);
            let height = if i < l {
                storey
            } else if w.face == Face::Low {
                0.926
            } else if high {
                (storey - 0.16).clamp(2.365, 3.12)
            } else if outer {
                0.175
            } else {
                0.329
            };
            let depth = if outer { 0.162 } else { 0.119 };
            let siding = finish(h.siding).kind(17);
            let color = if i < l {
                siding
            } else {
                finish(paper).kind(15)
            };
            // Paper belongs to the rooms. The street side keeps the siding.
            let street = (outer && i == l).then(|| {
                let inside = h.tile(i, e.tiles()[1]) > 0;
                (if inside == e.vertical { 1. } else { -1. }, siding)
            });
            if outer && i == 0 && !frame.flat {
                shell.block(
                    [0., -0.488, 0.],
                    [span, 0.941, depth + 0.021],
                    Paint(0x938470, 15),
                );
            }
            if outer && i > 0 {
                shell.block([0., -0.095, 0.], [span, 0.162, depth + 0.037], SKIRT);
            }
            match w.face {
                Face::Wall | Face::Low => {
                    panel(&mut shell, span, height, depth, color, paper, street)
                }
                Face::Window if height < 1. => {
                    panel(&mut shell, span, height, depth, color, paper, street)
                }
                Face::Window => {
                    panel(&mut shell, span, 0.877, depth, color, paper, street);
                    header(&mut shell, span, 2.176..height, depth, color, paper, street);
                    shell.block([0., 1.525, 0.], [span - 0.123, 1.248, 0.032], GLASS);
                    shell.block([0., 1.525, 0.], [0.046, 1.276, 0.076], SILL);
                    shell.block([0., 1.542, 0.], [span - 0.114, 0.047, 0.076], SILL);
                    shell.round([0., 0.878, 0.], [span + 0.04, 0.071, depth + 0.173], SILL);
                    shell.block([0., 2.176, 0.], [span + 0.029, 0.082, depth + 0.078], SILL);
                    for s in [-1., 1.] {
                        shell.block(
                            [(span * 0.5 - 0.047) * s, 1.528, 0.],
                            [0.095, 1.299, depth + 0.041],
                            SILL,
                        );
                    }
                }
                _ => {
                    shell.block([0., 0.011, 0.], [span, 0.022, depth + 0.059], CAP);
                    for s in [-1., 1.] {
                        let x = (span * 0.5 - 0.039) * s;
                        shell.block([x, height * 0.5, 0.], [0.078, height, depth + 0.028], SILL);
                    }
                    if high {
                        header(&mut shell, span, 2.139..height, depth, color, paper, street);
                        shell.block([0., 2.147, 0.], [span, 0.098, depth + 0.044], SILL);
                        if w.face != Face::Arch {
                            let door = shell.parts.len();
                            let glass = w.face == Face::GlassDoor;
                            let surface = if glass { GLASS } else { OAK };
                            let leaf = span - 0.171;
                            shell.block([0., 1.064, 0.], [leaf, 2.065, 0.063], surface);
                            for side in [-1., 1.] {
                                shell.block(
                                    [side * (leaf * 0.5 - 0.039), 1.066, 0.],
                                    [0.079, 2.081, 0.085],
                                    CAP,
                                );
                            }
                            for cut in [0.131, 0.973, 2.023] {
                                shell.block([0., cut, 0.], [leaf, 0.094, 0.085], CAP);
                            }
                            shell.rod(
                                [leaf * 0.347, 1.04, -0.094],
                                [leaf * 0.347, 1.04, 0.094],
                                0.032,
                                BRASS,
                            );
                            for side in [-1., 1.] {
                                shell.orb(
                                    [leaf * 0.347, 1.04, 0.079 * side],
                                    [0.061, 0.061, 0.061],
                                    BRASS,
                                );
                            }
                            if i == l && doors.angle(e) > 0. {
                                shell.transform(
                                    door,
                                    vec3(-leaf * 0.5, 0., 0.),
                                    yaw(doors.angle(e)),
                                    Vec3::ZERO,
                                );
                            }
                        }
                    }
                }
            }
            if !w.face.walk() || high {
                shell.block(
                    [0., height + 0.011, 0.],
                    [span + 0.001, 0.029, depth + 0.017],
                    CUT,
                );
            }
            shell.transform(start, Vec3::ZERO, turned, translate);
        }
        if i > 0 {
            landing_guards(h, i, &mut shell);
        }
        for stair in &level.stairs {
            let rotation = yaw(stair.turn as f32 * QUARTER);
            let (width, run) = if stair.turn % 2 == 0 {
                (sx, sz)
            } else {
                (sz, sx)
            };
            let from = shell.parts.len();
            let p = vec3((stair.x as f32 + 0.5) * sx, y, (stair.z as f32 + 0.5) * sz);
            let n = crate::life::house::RISERS;
            let rise = storey / n as f32;
            let tread = run * 3. / n as f32;
            for j in 0..n {
                let at = (j as f32 + 0.5) * tread - run * 0.5;
                let top = (j + 1) as f32 * rise;
                shell.block(
                    [0., top - 0.019, at],
                    [width - 0.076, 0.042, tread + 0.007],
                    OAK,
                );
                shell.block(
                    [0., top - rise * 0.5, at - tread * 0.433],
                    [width - 0.097, rise, 0.027],
                    SKIRT,
                );
                if j % 3 == 0 {
                    shell.block([width * 0.424, top + 0.387, at], [0.043, 0.773, 0.043], CAP);
                }
            }
            let end = n as f32 - 0.5;
            shell.beam(
                [width * 0.424, rise + 0.778, -run * 0.5 + tread * 0.5],
                [width * 0.424, end * rise + 0.792, end * tread - run * 0.5],
                0.052,
                CAP,
            );
            shell.transform(from, Vec3::ZERO, rotation, p);
            // A flight is one unit just like a wall run. Cut it only if an
            // actual tread, riser or rail blocks a close shot. This leaves
            // the steps under the player while they climb. The full shadow
            // pass always requests the complete building.
            if let Some(points) = subjects
                && points.into_iter().any(|q| {
                    let start = local(view.eye);
                    let ray = local(q) - start;
                    let length = ray.length();
                    length > 0.21
                        && shell.parts[from..].iter().any(|part| {
                            through_box(
                                part.rot.conjugate() * (start - part.at),
                                part.rot.conjugate() * ray,
                                part.size * 0.5 + Vec3::splat(0.13),
                            )
                            .is_some_and(|t| t * length < length - 0.18)
                        })
                })
            {
                shell.parts.truncate(from);
            }
        }
    }
    // Walls run on from one panel to the next, so only their paint tells
    // them apart and no edge is rounded.
    for p in &mut shell.parts {
        if p.extra == 0. && p.paint.1 != 15 && p.paint.1 < 20 {
            p.extra = -1.;
        }
    }
    shell
}
type Street = Option<(f32, Paint)>;

/// `paper` selects the pattern which goes with this finish.
fn panel(m: &mut Model, span: f32, height: f32, d: f32, c: Paint, paper: u8, street: Street) {
    m.block([0., height * 0.5, 0.], [span, height, d], c).extra = f32::from(paper);
    m.block([0., 0.066, 0.], [span, 0.133, d + 0.036], SKIRT);
    if height > 1.36 {
        m.block([0., height - 0.05, 0.], [span, 0.087, d + 0.043], SKIRT);
    }
    clad(m, span, 0., height, d, street);
}
fn header(
    m: &mut Model,
    span: f32,
    y: std::ops::Range<f32>,
    d: f32,
    c: Paint,
    paper: u8,
    street: Street,
) {
    let (from, to) = (y.start, y.end);
    let h = (to - from).max(0.02);
    m.block([0., from + h * 0.5, 0.], [span, h, d], c).extra = f32::from(paper);
    m.block([0., to - 0.05, 0.], [span, 0.087, d + 0.043], SKIRT);
    clad(m, span, from, from + h, d, street);
}
fn clad(m: &mut Model, span: f32, from: f32, to: f32, d: f32, street: Street) {
    if let Some((side, paint)) = street {
        m.block(
            [0., (from + to) * 0.5, side * (d * 0.5 + 0.02)],
            [span + 0.001, to - from, 0.034],
            paint,
        );
    }
}

/// Rail the exposed sides of a stairwell. Leave the top step, another
/// flight and every wall free of posts, including in the cutaway view.
fn landing_guards(h: &House, i: u8, shell: &mut Model) {
    let floor = &h.levels[i as usize];
    let scale = h.frame.scale;
    let y = h.frame.rise * i as f32;
    let mut posts = std::collections::HashSet::new();
    for &flight in &h.levels[i as usize - 1].stairs {
        for k in 0..3 {
            let [x, z] = flight.tile(k);
            for (other, edge) in [
                ([x - 1, z], Edge::down(x, z)),
                ([x + 1, z], Edge::down(x + 1, z)),
                ([x, z - 1], Edge::across(x, z)),
                ([x, z + 1], Edge::across(x, z + 1)),
            ] {
                if other == flight.tile(3)
                    || h.stairwell(i, other)
                    || h.stair_at(i, other)
                    || h.tile(i, other) == 0
                    || floor.face(edge).is_some()
                    || floor
                        .stairs
                        .iter()
                        .any(|s| s.tile(-1) == other && s.tile(0) == [x, z])
                {
                    continue;
                }
                let a = [edge.x, edge.z];
                let b = [
                    edge.x + i16::from(!edge.vertical),
                    edge.z + i16::from(edge.vertical),
                ];
                let point = |[u, v]: [i16; 2]| vec2(u as f32, v as f32) * scale;
                for p in [a, b] {
                    if posts.insert(p) {
                        let q = point(p);
                        shell.block([q.x, y + 0.443, q.y], [0.077, 0.913, 0.077], CAP);
                        shell.block([q.x, y + 0.932, q.y], [0.099, 0.075, 0.099], OAK);
                    }
                }
                let (from, to) = (point(a), point(b));
                for (lift, thick, color) in [(0.883, 0.071, CAP), (0.07, 0.042, OAK)] {
                    shell.beam(
                        [from.x, y + lift, from.y],
                        [to.x, y + lift, to.y],
                        thick,
                        color,
                    );
                }
                for j in 1..7 {
                    let p = from.lerp(to, j as f32 / 7.);
                    shell.block([p.x, y + 0.479, p.y], [0.033, 0.812, 0.033], SKIRT);
                }
            }
        }
    }
}
