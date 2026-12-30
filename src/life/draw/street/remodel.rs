//! Rebuild the street elevation from real wall openings. A continuous
//! run of weatherboards also spans the jambs of a paired window. There
//! is no implicit window grid to show through a door or a blank wall.
use super::*;

pub(super) const SIDING: f32 = 10.35;
const WINDOW: f32 = 10.36;
const DOOR: f32 = 10.37;
const FRENCH: f32 = 10.38;
const SHUTTER: f32 = 10.39;

#[derive(Clone, Copy)]
struct Axis {
    at: Vec3,
    yaw: f32,
}

impl Axis {
    fn point(self, offset: Vec3) -> Vec3 {
        let p = Vec2::from_angle(self.yaw).rotate(offset.xz());
        self.at + vec3(p.x, offset.y, p.y)
    }

    fn place(self, offset: Vec3, size: Vec3, kind: f32, color: Vec3, seed: f32) -> Instance {
        Instance::new(self.point(offset), size, self.yaw, kind, color, seed)
    }
}

// View obstruction uses the occupied footprint. Neither the lot nor the
// editor's expansion allowance is part of the opaque building.
pub(super) fn bounds(h: &House) -> Piece {
    let (start, end) = h.extent(0);
    let span = (end - start) * h.frame.scale;
    let at = h.frame.position((start + end) * 0.5, 0);
    let height = h.frame.rise * h.levels.len() as f32;
    Piece::new(
        Shape::Shell,
        Instance::new(
            at,
            vec3(span.x, height, span.y),
            h.frame.yaw,
            SIDING,
            finish(h.siding).color(),
            0.,
        ),
        FAR,
    )
}

pub(super) fn exterior(h: &House, parts: &mut Vec<Piece>) {
    for (level, floor) in h.levels.iter().enumerate() {
        let l = level as u8;
        let mut faces = BTreeMap::<_, Vec<_>>::new();
        for wall in &floor.walls {
            let e = wall.edge;
            if !h.outer(l, e) {
                continue;
            }
            let fixed = if e.vertical { e.x } else { e.z };
            // A vertical run has its local -Z towards increasing world X.
            let flip = (h.tile(l, e.tiles()[0]) != 0) ^ e.vertical;
            let along = if e.vertical { e.z } else { e.x };
            faces
                .entry((e.vertical, fixed, flip))
                .or_default()
                .push((along, wall.face));
        }
        for ((vertical, fixed, flip), mut edges) in faces {
            edges.sort_unstable_by_key(|e| e.0);
            for line in edges.chunk_by(|a, b| a.0 + 1 == b.0) {
                let edge = if vertical {
                    Edge::down(fixed, line[0].0)
                } else {
                    Edge::across(line[0].0, fixed)
                };
                let along = if vertical { Vec2::Y } else { Vec2::X };
                let center = edge.middle() + along * ((line.len() - 1) as f32 * 0.5);
                let axis = Axis {
                    at: h.frame.position(center, l),
                    yaw: h.frame.yaw
                        + if vertical { QUARTER } else { 0. }
                        + if flip { PI } else { 0. },
                };
                elevation(h, parts, l, line, axis, flip, along.dot(h.frame.scale));
            }
        }
        roof(h, l, parts);
    }
}

fn elevation(
    h: &House,
    parts: &mut Vec<Piece>,
    l: u8,
    line: &[(i16, Face)],
    axis: Axis,
    flip: bool,
    step: f32,
) {
    let length = line.len() as f32 * step;
    let rise = h.frame.rise;
    let siding = finish(h.siding).color();
    let edge = WHITE.color() * 0.93;
    let seed = 0.19 + (h.frame.origin.dot(vec2(0.613, 0.317))).rem_euclid(1.) * 0.58;
    let dark = vec3(0.088, 0.129, 0.185).lerp(siding, 0.16);
    let mut block = |offset: Vec3, size: Vec3, kind: f32, tint: Vec3, r: f32| {
        let mut instance = axis.place(offset, size, kind, tint, seed);
        if kind == WINDOW {
            // A fixed room number avoids deriving a suite from interpolated
            // fragment positions at a half-metre boundary.
            let [x, y, z, _] = instance.origin;
            instance.color[3] += ((x * 71.1 + y * 31.7 + z * 91.3).floor()).rem_euclid(511.);
        }
        parts.push(Piece::new(Shape::Box, instance, r));
    };
    block(
        Vec3::ZERO,
        vec3(length + 0.004, rise, 0.158),
        SIDING,
        siding,
        FAR,
    );
    if l == 0 {
        block(
            vec3(0., -0.94, 0.),
            vec3(length + 0.029, 0.96, 0.192),
            0.,
            vec3(0.46, 0.427, 0.382),
            FAR,
        );
        block(
            vec3(0., 0.007, 0.),
            vec3(length + 0.067, 0.207, 0.206),
            0.,
            siding * 0.58,
            1740.,
        );
        block(
            vec3(0., 0.198, 0.),
            vec3(length + 0.085, 0.079, 0.235),
            0.,
            edge,
            1740.,
        );
    }
    for s in [-1., 1.] {
        block(
            vec3(s * (length * 0.5 - 0.059), 0.003, -0.046),
            vec3(0.194, rise - 0.003, 0.147),
            0.,
            edge,
            1560.,
        );
    }
    let clear = |i: usize| line.get(i).is_some_and(|e| e.1 == Face::Wall);
    for (i, &(_, face)) in line.iter().enumerate() {
        let door = face.walk();
        if !door && face != Face::Window {
            continue;
        }
        let cx = ((i as f32 + 0.5) * step - length * 0.5) * if flip { -1. } else { 1. };
        let space = clear(i.wrapping_sub(1)) && clear(i + 1);
        let width = if door {
            (step * 1.22).min(1.31)
        } else {
            (step * 1.64).min(1.75)
        };
        let width = if space {
            width
        } else {
            width.min(step - 0.031)
        };
        let (bottom, top, kind) = match face {
            Face::Door => (0.019, 2.396, DOOR),
            Face::GlassDoor | Face::Arch => (0.019, 2.396, FRENCH),
            _ => (0.762, 2.377, WINDOW),
        };
        // A single recessed leaf shares the sash/door material used in
        // the street kit. Separate stone and timber trims cast real shadows.
        block(
            vec3(cx, bottom, -0.108),
            vec3(width, top - bottom, 0.107),
            kind,
            edge,
            2640.,
        );
        block(
            vec3(cx, top - 0.026, -0.119),
            vec3(width + if space { 0.17 } else { 0.009 }, 0.103, 0.169),
            0.,
            edge,
            1260.,
        );
        block(
            vec3(cx, bottom - 0.044, -0.12),
            vec3(width + if space { 0.125 } else { 0.018 }, 0.087, 0.192),
            0.,
            edge,
            1260.,
        );
        if !door && space {
            // Leave enough room on both sides for another window's shutter.
            let spacing = if i > 1 && !clear(i - 2) || i + 2 < line.len() && !clear(i + 2) {
                2.
            } else {
                3.
            };
            let shutter = ((step * spacing - width) * 0.5 - 0.089).min(0.419);
            if shutter > 0.197 {
                for s in [-1., 1.] {
                    block(
                        vec3(
                            cx + s * (width * 0.5 + shutter * 0.5 + 0.024),
                            bottom,
                            -0.086,
                        ),
                        vec3(shutter, top - bottom, 0.077),
                        SHUTTER,
                        dark,
                        1160.,
                    );
                }
            }
        }
    }
}

// Take the broadest contiguous roof first. Scanning from a projecting
// bay and growing only rightwards can slice the main roof into slivers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    x: usize,
    z: usize,
    w: usize,
    d: usize,
}
impl Span {
    fn area(self) -> (usize, usize) {
        (self.w * self.d, self.w.min(self.d))
    }
    fn center(self) -> Vec2 {
        vec2(
            self.x as f32 + self.w as f32 * 0.5,
            self.z as f32 + self.d as f32 * 0.5,
        )
    }
    fn size(self) -> Vec2 {
        vec2(self.w as f32, self.d as f32)
    }

    // The monotone stack holds the widths at which each possible
    // rectangle began. Each column enters and leaves once per row.
    fn largest(mask: &[bool], width: usize) -> Option<Self> {
        let mut best = Self {
            x: 0,
            z: 0,
            w: 0,
            d: 0,
        };
        let mut runs = vec![0; width + 1];
        let mut stack = Vec::<(usize, usize)>::with_capacity(width);
        for (z, row) in mask.chunks_exact(width).enumerate() {
            for (r, &on) in runs.iter_mut().zip(row) {
                *r = if on { *r + 1 } else { 0 };
            }
            for (end, &h) in runs.iter().enumerate() {
                let mut start = end;
                while stack.last().is_some_and(|s| s.1 > h) {
                    let (x, d) = stack.pop().unwrap();
                    let rect = Self {
                        x,
                        z: z + 1 - d,
                        w: end - x,
                        d,
                    };
                    if rect.area() > best.area() {
                        best = rect;
                    }
                    start = x;
                }
                if h > 0 && stack.last().is_none_or(|s| s.1 < h) {
                    stack.push((start, h));
                }
            }
        }
        (best.w > 0).then_some(best)
    }
    fn clear(self, mask: &mut [bool], width: usize) {
        for z in self.z..self.z + self.d {
            let i = z * width + self.x;
            mask[i..i + self.w].fill(false);
        }
    }

    // A return ridge may run into the primary roof, but only over
    // existing rooms. Never close a courtyard or a stairwell this way.
    fn join(self, main: Self) -> Vec2 {
        let cross = self.x >= main.x && self.x + self.w <= main.x + main.w;
        let along = self.z >= main.z && self.z + self.d <= main.z + main.d;
        if cross && self.z + self.d == main.z {
            Vec2::Y
        } else if cross && self.z == main.z + main.d {
            -Vec2::Y
        } else if along && self.x + self.w == main.x {
            Vec2::X
        } else if along && self.x == main.x + main.w {
            -Vec2::X
        } else {
            Vec2::ZERO
        }
    }
}

fn roof(h: &House, l: u8, parts: &mut Vec<Piece>) {
    let mut mask: Vec<_> = h.levels[l as usize]
        .floor
        .iter()
        .enumerate()
        .map(|(i, t)| {
            *t != 0
                && h.levels
                    .get(l as usize + 1)
                    .is_none_or(|up| up.floor[i] == 0)
        })
        .collect();
    let width = h.width as usize;
    let Some(main) = Span::largest(&mask, width) else {
        return;
    };
    let mut piece = Some(main);
    let tint = finish(h.roof_finish).color();
    let trim = WHITE.color() * 0.93;
    let f = h.frame;
    let mut band = 0;
    while let Some(rect) = piece {
        rect.clear(&mut mask, width);
        let mut span = rect.size() * f.scale;
        let mut mid = f.position(rect.center(), l + 1);
        let join = rect.join(main);
        let primary = main == rect;
        let roof = match h.roof {
            Roof::Flat | Roof::Shed if !primary => Roof::Flat,
            _ if !primary && join.y != 0. && span.x > 1.6 => Roof::Front,
            _ if !primary && join.x != 0. && span.y > 1.6 => Roof::Gable,
            _ if !primary => Roof::Flat,
            design => design,
        };
        let cross = roof == Roof::Front;
        let angle = f.yaw + if cross { QUARTER } else { 0. };
        let (shape, profile) = match roof {
            Roof::Gable | Roof::Front => (Shape::Gable, 2.),
            Roof::Hip => (Shape::Hip, 1.),
            Roof::Flat => (Shape::Box, 0.),
            Roof::Gambrel => (Shape::Gambrel, 3.),
            Roof::Shed => (Shape::ShedRoof, 4.),
        };
        let pitch = if cross { span.x } else { span.y };
        let rise = match roof {
            Roof::Flat => 0.174,
            Roof::Shed => (pitch * 0.22).clamp(0.44, 3.16),
            _ if !primary => (pitch * 0.334).min((main.size() * f.scale).min_element() * 0.224),
            _ if roof == Roof::Hip => (span.min_element() * 0.409).clamp(0.451, 4.91),
            _ => (pitch * 0.391).clamp(0.45, 5.16),
        };
        if !primary && roof != Roof::Flat {
            let run = join * (rise * 1.57).min((main.size() * f.scale).dot(join.abs()) * 0.443);
            let shift = Vec2::from_angle(f.yaw).rotate(run) * 0.5;
            mid += vec3(shift.x, 0., shift.y);
            span += run.abs();
        }
        let s = if cross { span.yx() } else { span };
        let verge = if primary { 0.631 } else { 0.424 };
        // Small differences in fascia depth prevent coplanar faces at
        // inside corners of adjacent flat sections.
        let delta = (band % 7) as f32 * 0.006;
        let axis = Axis {
            at: mid + Vec3::Y * (0.191 - delta),
            yaw: angle,
        };
        let seed = 0.57 + (f.origin.x * 0.316 + f.origin.y * 0.419).rem_euclid(1.) * 0.38;
        let size = vec3(s.x + verge, rise, s.y + verge);
        for (offset, depth, thick, color) in [
            (-0.231, 0.062, 0.209, trim * 0.82),
            (-0.051, 0.024, 0.065, vec3(0.292, 0.259, 0.212)),
        ] {
            let fas = axis.place(
                Vec3::Y * offset,
                vec3(size.x - depth, thick, size.z - depth),
                0.,
                color,
                seed,
            );
            parts.push(Piece::new(Shape::Box, fas, FAR));
        }
        let k = match roof {
            Roof::Flat => 4.6,
            Roof::Shed => 6.1,
            _ => 6.,
        };
        parts.push(Piece::new(
            shape,
            axis.place(Vec3::ZERO, size, k, tint, profile + seed),
            FAR,
        ));

        if primary && h.levels.len() == l as usize + 1 && s.min_element() > 4.4 {
            // Keep the stack behind the ridge and clear of the dormers.
            let chimney = vec3(s.x * 0.192, -0.033, s.y * 0.078);
            let height = if roof == Roof::Flat {
                0.854
            } else {
                rise + 0.383
            };
            let stem = axis.place(
                chimney,
                vec3(0.664, height, 0.685),
                6.2,
                vec3(0.507, 0.282, 0.211),
                seed,
            );
            parts.push(Piece::new(Shape::Box, stem, 1950.));
            let top = chimney + Vec3::Y * (height - 0.015);
            let cap = axis.place(
                top,
                vec3(0.807, 0.415, 0.816),
                6.3,
                vec3(0.468, 0.381, 0.302),
                seed,
            );
            parts.push(Piece::new(Shape::ChimneyCap, cap, 1200.));
            if matches!(roof, Roof::Gable | Roof::Hip | Roof::Gambrel | Roof::Front) && rise > 2.29
            {
                dormers(h, parts, axis, size, roof, seed);
            }
        }
        piece = Span::largest(&mask, width);
        band += 1;
    }
}

fn dormers(h: &House, parts: &mut Vec<Piece>, axis: Axis, size: Vec3, roof: Roof, seed: f32) {
    let shed = roof == Roof::Gambrel;
    let width = if shed {
        size.x * 0.454
    } else {
        (size.x * 0.221).clamp(1.511, 2.182)
    };
    let mut count = if shed || size.x < 7.1 {
        1
    } else if size.x > 12.41 {
        3
    } else {
        2
    };
    let mut spacing = size.x * if count == 3 { 0.292 } else { 0.433 };
    let inset = if shed { 0.063 } else { 0.106 };
    let sill = size.y * inset * if shed { 0.68 / 0.16 } else { 2. };
    let cap_rise = if shed { 0.24 } else { 0.38 * width };
    let height = (sill + 1.64).min(0.944 * size.y - cap_rise);
    if height - sill < 0.972 {
        return;
    }
    // The hip recedes 31% of the roof width on each side between
    // eave and ridge. Keep both the cheek and its peak on that plane.
    if roof == Roof::Hip && count > 1 {
        let limit = |y: f32| size.x * (0.5 - 0.31 * y / size.y);
        let reach = (limit(height) - 0.5 * width - 0.142).min(limit(height + cap_rise)) - 0.045;
        while count > 1 && 2. * reach / ((count - 1) as f32) < width + 0.411 {
            count -= 1;
        }
        spacing = if count > 1 {
            spacing.min(2. * reach / (count - 1) as f32)
        } else {
            0.
        };
    }
    let depth = size.z * (0.47 - inset);
    let siding = finish(h.siding).color().lerp(WHITE.color(), 0.479);
    let tint = finish(h.roof_finish).color();
    for j in 0..count {
        let x = (j as f32 - (count - 1) as f32 * 0.5) * spacing;
        // A projecting room already has its own cross ridge here.
        let outside = |dx| {
            h.frame
                .local(axis.point(vec3(x + dx, 0., -size.z * 0.5 - 0.05)).xz())
                .floor()
        };
        if [-width * 0.5, 0., width * 0.5].into_iter().any(|dx| {
            let tile = outside(dx);
            h.tile(h.levels.len() as u8 - 1, [tile.x as i16, tile.y as i16]) != 0
        }) {
            continue;
        }
        let at = vec3(x, 0., size.z * (inset - 0.5) + depth * 0.5);
        let cheek = axis.place(at, vec3(width, height, depth), 6.6, siding, sill);
        parts.push(Piece::new(Shape::Box, cheek, 1830.));
        let top = at + vec3(0., height - 0.017, -0.135);
        let mut cap = axis.place(
            top,
            vec3(width + 0.284, cap_rise, depth + 0.27),
            6.1,
            tint,
            seed,
        );
        let shape = if shed {
            Shape::Box
        } else {
            cap.scale.swap(0, 2);
            cap.origin[3] += QUARTER;
            cap.color[3] += 2.;
            Shape::Gable
        };
        parts.push(Piece::new(shape, cap, 1830.));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_do_not_split_the_primary_ridge_or_close_a_court() {
        let mut mask: Vec<_> = [
            "..###...", "..###...", "########", "########", "########", "########", "########",
            "########",
        ]
        .iter()
        .flat_map(|s| s.bytes().map(|b| b == b'#'))
        .collect();
        let main = Span::largest(&mask, 8).unwrap();
        assert_eq!(
            main,
            Span {
                x: 0,
                z: 2,
                w: 8,
                d: 6
            }
        );
        main.clear(&mut mask, 8);
        let wing = Span::largest(&mask, 8).unwrap();
        assert_eq!(wing.join(main), Vec2::Y);
        wing.clear(&mut mask, 8);
        assert_eq!(Span::largest(&mask, 8), None);
        for width in 3..15 {
            let mut mask = vec![true; width * width];
            for y in 1..width - 1 {
                mask[y * width + 1..(y + 1) * width - 1].fill(false);
            }
            let mut count = 0;
            while let Some(span) = Span::largest(&mask, width) {
                assert!(span.w == 1 || span.d == 1);
                span.clear(&mut mask, width);
                count += span.area().0;
            }
            assert_eq!(count, 4 * width - 4);
        }
    }

    #[test]
    fn exterior_fits_the_edited_openings_in_every_orientation() {
        let g = crate::life::tests::town();
        let mut houses = 0;
        let mut openings = 0;
        let mut awnings = 0;
        for (i, lot) in g.city.lots.iter().enumerate().filter(|(_, l)| l.stage == 1) {
            for unit in 0..Address::units(lot) {
                let address = Address::of(lot, unit);
                let before = address.pieces(&g.scene, i);
                let count = address.residents(lot);
                if count == 0 {
                    continue;
                }
                let mut h = House::generate(lot, address, &g.land, before, count).unwrap();
                houses += 1;
                awnings += usize::from(before.iter().any(|p| p.porch_fitting()));
                let mut parts = Vec::new();
                for design in Roof::ALL {
                    parts.clear();
                    h.roof = design;
                    exterior(&h, &mut parts);
                    for p in &parts {
                        assert!(p.data.scale[..3].iter().all(|&s| s.is_finite() && s > 0.));
                        assert!(p.data.origin.iter().all(|c| c.is_finite()));
                    }
                }
                let volume = bounds(&h);
                let cut = super::super::cutaway(&parts, &[volume], |_| Some(h.frame.rise + 0.1));
                assert!(!cut.iter().any(|p| p.shape == Shape::Shell));
                assert!(cut.iter().any(|p| p.data.scale[3] == DOOR));
                assert!(
                    cut.iter()
                        .all(|p| p.data.origin[1] < h.frame.base + h.frame.rise + 0.03)
                );
                let mut panes: Vec<_> = parts
                    .iter()
                    .filter(|p| matches!(p.data.scale[3], WINDOW | DOOR | FRENCH))
                    .collect();
                for (idx, level) in h.levels.iter().enumerate() {
                    let l = idx as u8;
                    for w in &level.walls {
                        let edge = w.edge;
                        if !h.outer(l, edge) {
                            continue;
                        }
                        let kind = match w.face {
                            Face::Door => DOOR,
                            Face::GlassDoor => FRENCH,
                            Face::Window => WINDOW,
                            _ => continue,
                        };
                        let mid = h.frame.position(edge.middle(), l);
                        let found = panes
                            .iter()
                            .position(|p| {
                                let [x, y, z, yaw] = p.data.origin;
                                let point =
                                    vec2(x, z) + Vec2::from_angle(yaw).rotate(vec2(0., 0.108));
                                point.distance(mid.xz()) < 0.003
                                    && (y - mid.y).abs() < 1.
                                    && p.data.scale[3] == kind
                            })
                            .expect("opening follows its plan");
                        let [x, _, z, _] = panes.swap_remove(found).data.origin;
                        let outside = h.frame.local(vec2(x, z)).floor();
                        assert_eq!(h.tile(l, [outside.x as i16, outside.y as i16]), 0);
                        openings += 1;
                    }
                }
                assert!(panes.is_empty(), "lot {i} unit {unit} has phantom openings");
            }
        }
        println!(
            "{houses} homes across six roof styles, {openings} openings, {awnings} lots with porch fittings"
        );
        assert!(houses >= 100 && openings > 1000 && awnings > 50);
    }
}
