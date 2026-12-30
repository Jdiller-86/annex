//! The sewn parts of clothes: bands, collars, cuffs, lapels, pockets and
//! buttons. Each is a thin solid laid along an exact line on the cloth, so
//! its edges are straight wherever the camera stands.
use super::{
    BOTTOM, HAT, LEATHER, Mesh, PLAIN, Point, TOP, TRIM,
    drape::AXIS,
    field::smooth,
    rig::{Follows, side},
    shape::Shape,
};
use crate::life::people::{Bottom, Hat, Shirt, Shoe};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

/// What a part is made of and what carries it.
#[derive(Clone, Copy)]
struct Stuff {
    kind: u8,
    shade: f32,
    follows: Follows,
}
pub fn pack(uv: Vec2) -> [i16; 2] {
    (uv * 16000.)
        .round()
        .to_array()
        .map(|v| v.clamp(-32767., 32767.) as i16)
}

pub struct Tailor<'a> {
    pub s: &'a Shape,
    pub m: &'a mut Mesh,
    pub fine: bool,
}
impl Tailor<'_> {
    fn count(&self, n: usize) -> usize {
        if self.fine { n } else { (n / 2).max(3) }
    }
    /// Skin over closed sections of `cols` corners each.
    fn loft(
        &mut self,
        points: &[Vec3],
        uv: impl Fn(usize, usize) -> Vec2,
        cols: usize,
        looped: bool,
        stuff: Stuff,
    ) {
        let rows = points.len() / cols;
        if rows < 2 || points.iter().any(|p| !p.is_finite()) {
            return;
        }
        let mut faces: Vec<[usize; 3]> = vec![];
        for j in 0..if looped { rows } else { rows - 1 } {
            let next = (j + 1) % rows;
            for i in 0..cols {
                let k = (i + 1) % cols;
                let [a, b, c, d] = [j * cols + i, j * cols + k, next * cols + i, next * cols + k];
                faces.push([a, b, d]);
                faces.push([a, d, c]);
            }
        }
        if !looped {
            for j in [0, rows - 1] {
                for i in 1..cols / 2 {
                    let at = |i: usize| j * cols + i % cols;
                    let quad = [at(i - 1), at(i), at(cols - 1 - i), at(cols - i)];
                    let mut t = [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]];
                    if j == 0 {
                        t.iter_mut().for_each(|t| t.swap(1, 2));
                    }
                    faces.extend(t);
                }
            }
        }
        // Sections may be wound either way. The solid faces away from itself.
        let middles: Vec<Vec3> = points
            .chunks(cols)
            .map(|r| r.iter().sum::<Vec3>() / cols as f32)
            .collect();
        let turn =
            |t: &[usize; 3]| (points[t[1]] - points[t[0]]).cross(points[t[2]] - points[t[0]]);
        let facing: f32 = faces[..rows.saturating_sub(1).max(1) * cols * 2]
            .iter()
            .map(|t| turn(t).dot(points[t[0]] - middles[t[0] / cols]))
            .sum();
        let mut normals = vec![Vec3::ZERO; points.len()];
        for t in &mut faces {
            if facing < 0. {
                t.swap(1, 2);
            }
            let n = turn(t);
            for &i in t.iter() {
                normals[i] += n;
            }
        }
        let base = self.m.points.len() as u32;
        let shade = (stuff.shade * 255.) as u8;
        for (i, (&p, n)) in points.iter().zip(normals).enumerate() {
            let n = n.normalize_or(Vec3::Y);
            let open = |d: f32| (self.s.outside(p + n * d) / d).clamp(0., 1.);
            let light = 1.
                - 0.32 * (1. - open(0.012))
                - 0.26 * (1. - open(0.035))
                - 0.2 * (1. - open(0.085));
            let [x, y, z] = (n * 32767.).round().to_array().map(|v| v as i16);
            let g = self.s.grip(p, stuff.follows);
            self.m.points.push(Point {
                at: p.to_array(),
                normal: [x, y, z, (light.clamp(0.2, 1.) * 32767.) as i16],
                paint: [shade, shade, shade, stuff.kind],
                uv: pack(uv(i / cols, i % cols)),
                bones: g.bones,
                weights: g.weights,
            });
        }
        self.m
            .indices
            .extend(faces.into_iter().flatten().map(|i| base + i as u32));
    }
    /// A flat band along a path. `out` points away from the cloth.
    fn band(&mut self, path: &[(Vec3, Vec3)], wide: f32, thick: f32, looped: bool, stuff: Stuff) {
        let n = path.len();
        // Rounded edges, flat on top.
        let section = [
            (-0.5, -0.4),
            (-0.5, 0.35),
            (-0.42, 0.85),
            (-0.2, 1.),
            (0.2, 1.),
            (0.42, 0.85),
            (0.5, 0.35),
            (0.5, -0.4),
        ];
        let mut points = Vec::with_capacity(n * section.len());
        let mut run = vec![0f32; n];
        for i in 0..n {
            let (p, out) = path[i];
            let (before, after) = if looped {
                (path[(i + n - 1) % n].0, path[(i + 1) % n].0)
            } else {
                (path[i.saturating_sub(1)].0, path[(i + 1).min(n - 1)].0)
            };
            if i > 0 {
                run[i] = run[i - 1] + p.distance(path[i - 1].0);
            }
            let along = (after - before).normalize_or(Vec3::X);
            let across = along.cross(out).normalize_or(Vec3::Y);
            let up = across.cross(along);
            points.extend(section.map(|(x, y)| p + across * x * wide + up * y * thick));
        }
        if looped && n > 1 {
            // Cut matching halves so the closing triangles do not sample
            // a whole cuff's worth of stripes in a few millimetres.
            let length = run[n - 1] + path[n - 1].0.distance(path[0].0);
            for u in &mut run {
                *u = u.min(length - *u);
            }
        }
        self.loft(
            &points,
            |i, k| vec2(run[i], section[k].0 * wide),
            section.len(),
            looped,
            stuff,
        );
    }
    fn slope(f: &dyn Fn(Vec3) -> f32, p: Vec3) -> Vec3 {
        const E: f32 = 0.004;
        vec3(
            f(p + Vec3::X * E) - f(p - Vec3::X * E),
            f(p + Vec3::Y * E) - f(p - Vec3::Y * E),
            f(p + Vec3::Z * E) - f(p - Vec3::Z * E),
        )
        .normalize_or(Vec3::Z)
    }
    /// The cloth in front of (or behind) a place seen from the front.
    fn front(&self, f: &dyn Fn(Vec3) -> f32, x: f32, y: f32, ahead: f32) -> (Vec3, Vec3) {
        let mut p = vec3(x, y, 0.26 * ahead);
        for _ in 0..22 {
            p.z -= f(p) * 0.85 * ahead;
        }
        (p, Self::slope(f, p))
    }
    /// Where the cloth crosses a plane around an axis.
    fn ring(
        &self,
        f: &dyn Fn(Vec3) -> f32,
        at: Vec3,
        axis: Vec3,
        r: f32,
        count: usize,
    ) -> Vec<(Vec3, Vec3)> {
        let x = axis.cross(Vec3::Z).normalize_or(Vec3::X);
        let z = x.cross(axis);
        (0..count)
            .map(|i| {
                let (sin, cos) = (i as f32 / count as f32 * TAU).sin_cos();
                let dir = x * sin + z * cos;
                let mut d = r;
                for _ in 0..16 {
                    d -= f(at + dir * d) * 0.85;
                }
                let p = at + dir * d.max(0.01);
                let n = Self::slope(f, p);
                (p, (n - axis * n.dot(axis)).normalize_or(dir))
            })
            .collect()
    }
    /// The line where the neck opening cuts the cloth, from the front around
    /// the left shoulder and back.
    fn neck(&self, count: usize) -> Vec<(Vec3, Vec3)> {
        let cloth = |p: Vec3| self.s.uncut(p);
        let (at, size) = self.s.neckline();
        (0..count)
            .map(|i| {
                let (sin, cos) = (i as f32 / count as f32 * TAU).sin_cos();
                let on = |t: f32| at + vec3(sin * t.cos(), t.sin(), cos * t.cos()) * size;
                let (mut lo, mut hi) = (-1.45f32, 0.9f32);
                for _ in 0..18 {
                    let mid = (lo + hi) * 0.5;
                    if cloth(on(mid)) < 0. {
                        lo = mid
                    } else {
                        hi = mid
                    }
                }
                let p = on(lo);
                (p, Self::slope(&cloth, p))
            })
            .collect()
    }
    /// Points a little closer together where a curve is tight.
    fn round_disc(&mut self, at: Vec3, out: Vec3, r: f32, thick: f32, stuff: Stuff) {
        let x = out.cross(Vec3::Y).normalize_or(Vec3::X);
        let y = x.cross(out);
        let cols = 10;
        let mut points = vec![];
        for (k, h) in [
            (0.98, -0.3),
            (1., 0.6),
            (0.86, 1.),
            (0.55, 0.78),
            (0.02, 0.74),
        ] {
            for i in 0..cols {
                let (sin, cos) = (i as f32 / cols as f32 * TAU).sin_cos();
                points.push(at + (x * sin + y * cos) * r * k + out * thick * h);
            }
        }
        // Closed by its own middle, so the end caps are never seen.
        self.loft(&points, |_, _| Vec2::ZERO, cols, false, stuff);
    }
    /// A thin sheet given by its corners, `cols` across and any number long.
    fn sheet(&mut self, grid: &[(Vec3, Vec3)], cols: usize, thick: f32, stuff: Stuff) {
        let rows = grid.len() / cols;
        let mut points = Vec::with_capacity(rows * cols * 2);
        for row in grid.chunks(cols) {
            points.extend(row.iter().enumerate().map(|(i, (p, n))| {
                let edge = if i == 0 || i + 1 == cols { 0.55 } else { 1. };
                *p + *n * thick * edge
            }));
            points.extend(row.iter().rev().map(|(p, n)| *p - *n * thick * 0.5));
        }
        let size = |r: usize| grid[r * cols].0.distance(grid[(r + 1) * cols - 1].0);
        let sizes = size(0).max(size(rows - 1));
        let long = grid[0].0.distance(grid[(rows - 1) * cols].0);
        self.loft(
            &points,
            |j, i| {
                let i = if i < cols { i } else { 2 * cols - 1 - i };
                vec2(
                    i as f32 / (cols - 1) as f32 * sizes,
                    j as f32 / (rows - 1) as f32 * long,
                )
            },
            cols * 2,
            false,
            stuff,
        );
    }

    /// Brims of hats, modelled flat and bent to the head.
    fn brim(&mut self) {
        let r = self.s.r;
        let stuff = Stuff {
            kind: HAT,
            shade: 1.,
            follows: Follows::Head,
        };
        let place = |q: Vec3| r.head + q * r.head_scale;
        const COLS: usize = 9;
        let mut grid = vec![];
        match self.s.look.hat {
            Hat::Sun => {
                // A closed ring, as one long section turned around the head.
                let rows = self.count(72);
                let mut points = vec![];
                for j in 0..rows {
                    let a = j as f32 / rows as f32 * TAU;
                    let (sin, cos) = a.sin_cos();
                    let at = |k: usize, up: f32| {
                        let t = k as f32 / (COLS - 1) as f32;
                        let d = 0.074 + 0.100 * t;
                        let sag = 0.057 - 0.016 * t * t + 0.0045 * t * (a * 3. + 0.6).sin();
                        let up = if k + 1 == COLS { up * 0.4 } else { up };
                        place(vec3(sin * d, sag + up, cos * (d + 0.016) - 0.010))
                    };
                    points.extend((0..COLS).map(|k| at(k, 0.0016)));
                    points.extend((0..COLS).rev().map(|k| at(k, -0.0016)));
                }
                self.loft(&points, |_, _| Vec2::ZERO, COLS * 2, true, stuff);
                let hat = |p: Vec3| self.s.hat(p);
                let path = self.ring(
                    &hat,
                    place(vec3(0., 0.068, -0.012)),
                    Vec3::Y,
                    0.19,
                    self.count(48),
                );
                self.band(
                    &path,
                    0.020,
                    0.0030,
                    true,
                    Stuff {
                        kind: TOP,
                        shade: 0.8,
                        ..stuff
                    },
                );
            }
            Hat::Cap => {
                let rows = 9;
                for j in 0..=rows {
                    let v = j as f32 / rows as f32;
                    for k in 0..COLS * 2 {
                        let u = k as f32 / (COLS * 2 - 1) as f32 * 2. - 1.;
                        // From the edge of the crown to a rounded front.
                        let a = u * 1.02;
                        let inner = vec2(a.sin() * 0.081, a.cos() * 0.090 - 0.008);
                        let outer = vec2(
                            u * 0.074,
                            0.078 + 0.078 * (1. - (u.abs() * 0.94).powi(3)).max(0.).powf(0.6),
                        );
                        let p = inner.lerp(outer, v);
                        // Seat the *whole* rear edge in the cap. The bend
                        // deepens towards the lip, clear of the forehead.
                        let y = 0.064 - 0.006 * u * u - (0.014 * u * u + 0.009) * v;
                        grid.push((place(vec3(p.x, y, p.y)), Vec3::Y));
                    }
                }
                self.sheet(&grid, COLS * 2, 0.0022, stuff);
                let mut top = place(vec3(0., 0.18, -0.012));
                for _ in 0..6 {
                    top.y -= self.s.hat(top);
                }
                let top = top - 0.0008 * Vec3::Y;
                self.round_disc(top, Vec3::Y, 0.0085, 0.004, stuff);
            }
            _ => {}
        }
    }
    /// Bend the eyewire around each eye and rest it against this nose.
    /// The two lenses always share a plane at the bridge. Both temples
    /// extend from the actual contour and hook behind the ear.
    pub(super) fn glasses(&mut self) {
        use crate::life::people::Glasses;
        let frame = self.s.glasses;
        if frame == Glasses::None {
            return;
        }
        let round = frame == Glasses::Round;
        let stuff = Stuff {
            kind: super::FRAME,
            shade: f32::from(round),
            follows: Follows::Head,
        };
        let h = &self.s.h;
        let r = self.s.r;
        let hs = r.head_scale;
        let place = |p: Vec3| r.head + p * hs;
        let gap = h.eye.x + 0.0006;
        let ear = h.face.ear().0.x - 0.0705;
        let width = if round { 0.0216 } else { 0.0233 };
        let height = if round { 0.0209 } else { 0.0163 };
        let arm = if round { 0.0026 } else { 0.0040 };
        let nose = h.onto(0., 0.002).z;
        let front = (h.eye.z + h.ball + 0.010).max(nose + 0.001);
        let count = self.count(48);
        for s in [-1., 1.] {
            // A round frame or a softly squared superellipse.
            let section = |a: f32, size: f32, depth: f32| {
                let (y, x) = a.sin_cos();
                let d = if round {
                    1.
                } else {
                    (x.powi(4) + y.powi(4)).powf(-0.25)
                };
                let u = x * d * size;
                let v = y * d * size;
                place(vec3(
                    s * (gap + width * u),
                    -0.001 + height * v + 0.0012 * u,
                    front - 0.0031 * u - 0.0015 * size * size + depth,
                ))
            };
            let angle = |j: usize| j as f32 * TAU / count as f32;
            let path: Vec<_> = (0..count)
                .map(|j| (section(angle(j), 1., 0.), Vec3::Z))
                .collect();
            self.band(&path, arm * hs, arm * 0.66 * hs, true, stuff);
            if frame == Glasses::Sun {
                let mut lens = Vec::with_capacity(count * 6);
                for j in 0..count {
                    for (size, d) in [
                        (0., 0.0007),
                        (0.58, 0.0007),
                        (1., 0.0007),
                        (1., -0.0007),
                        (0.58, -0.0007),
                        (0., -0.0007),
                    ] {
                        lens.push(section(angle(j), size, d));
                    }
                }
                self.loft(
                    &lens,
                    |_, _| Vec2::ZERO,
                    6,
                    true,
                    Stuff {
                        kind: super::LENS,
                        shade: 1.,
                        ..stuff
                    },
                );
            }
            let temple = [
                section(0.24, 1., 0.),
                place(vec3(s * 0.064, 0.005, front - 0.006)),
                place(vec3(s * 0.073, 0.007, 0.058)),
                place(vec3(s * (0.076 + ear), 0.009, 0.036)),
                place(vec3(s * (0.078 + ear), 0.011, 0.010)),
                place(vec3(s * (0.079 + ear), 0.011, -0.012)),
                place(vec3(s * (0.078 + ear), 0.006, -0.023)),
                place(vec3(s * (0.077 + ear), -0.008, -0.034)),
            ];
            self.band(
                &temple.map(|p| (p, Vec3::X * s)),
                arm * 1.18 * hs,
                arm * 0.59 * hs,
                false,
                stuff,
            );
            // A wide pupil separation needs a longer pad arm, not a
            // support resting against the soft tissue under the eye.
            let seat = (0.0083 * h.nose_width()).clamp(0.0055, 0.0105);
            let pad = h.onto(s * seat, -0.004);
            self.band(
                &[
                    (section(PI + 0.14, 1., 0.), Vec3::X * s),
                    (place(pad + Vec3::Z * 0.0007), Vec3::X * s),
                ],
                0.004 * hs,
                0.0019 * hs,
                false,
                stuff,
            );
        }
        let arch: Vec<_> = (0..=8)
            .map(|k| {
                let t = k as f32 * 0.25 - 1.;
                (
                    place(vec3(
                        (gap - width + 0.001) * t,
                        0.006 - 0.0046 * t * t,
                        front + 0.0018,
                    )),
                    Vec3::Z,
                )
            })
            .collect();
        self.band(&arch, arm * hs, arm * 0.66 * hs, false, stuff);
    }

    pub fn finish(&mut self) {
        use Shirt::*;
        self.brim();
        self.glasses();
        if self.fine {
            self.fasteners();
        }
        let top = self.s.look.top;
        let own = Stuff {
            kind: TOP,
            shade: 0.94,
            follows: Follows::Body,
        };
        let other = Stuff { kind: TRIM, ..own };
        let around = self.count(56);
        match top {
            Tee | Stripe | Overalls | Hoodie => {
                let path = self.neck(around);
                let kind = if top == Stripe { other } else { own };
                self.band(&path, 0.0175, 0.0030, true, kind);
            }
            Dress => {
                let path = self.neck(around);
                self.band(&path, 0.0090, 0.0026, true, own);
            }
            Knit => self.roll(own),
            Button | Polo => {
                self.collar(own, 0.030, 0.040, 0.028, 0.);
                self.placket(top == Polo, own);
            }
            Blazer | Coat | Sweater => {
                self.shirt_front();
                self.opening(own);
            }
        }
        self.armholes(own);
        self.sleeves(own, other);
        self.hems(own);
        if top == Button {
            self.pocket(vec2(0.066, 1.272), vec2(0.043, 0.050), own);
        }
        if top == Hoodie {
            self.pouch(own);
        }
        if top == Overalls {
            self.bib();
        }
    }
    /// The seam which joins a sleeve to the shirt.
    fn armholes(&mut self, own: Stuff) {
        for i in 0..2 {
            let (at, axis) = self.s.scye(i);
            // Keep the underside inside the armpit. Searching the entire
            // shirt can pick up the hem instead, dragging the seam down
            // to the waist and stretching the weave when an arm moves.
            let f = |p: Vec3| self.s.uncut(p).max(at.y - 0.072 - p.y);
            let mut path = self.ring(&f, at, axis, 0.13, self.count(44));
            // Bury the ends of the seam at the underside of the sleeve.
            for (p, n) in &mut path {
                let under = super::field::smooth(at.y - 0.022, at.y - 0.058, p.y);
                *p -= *n * (0.012 * under);
            }
            self.band(&path, 0.0042, 0.0011, true, Stuff { shade: 0.86, ..own });
        }
    }
    fn sleeves(&mut self, own: Stuff, other: Stuff) {
        use Shirt::*;
        let top = self.s.look.top;
        let r = self.s.r;
        let short = self.s.sleeves() < 0.5;
        let count = self.count(34);
        for i in 0..2 {
            let f = |p: Vec3| self.s.sleeve(p, i);
            let (at, axis) = if short {
                let dir = (r.elbow[i] - r.shoulder[i]).normalize();
                (r.shoulder[i] + dir * (self.s.sleeves() - 0.0085), dir)
            } else {
                let dir = (r.wrist[i] - r.elbow[i]).normalize();
                (r.elbow[i] + dir * self.s.cuff(), dir)
            };
            let (wide, thick, kind) = match top {
                Tee | Overalls => (0.0205, 0.0022, own),
                Stripe => (0.0205, 0.0022, other),
                Dress => (0.0130, 0.0022, own),
                Polo => (0.0260, 0.0030, own),
                Button => (0.0560, 0.0030, own),
                Knit | Hoodie | Sweater => (0.0500, 0.0024, own),
                Blazer | Coat => (0.0130, 0.0018, own),
            };
            let path = self.ring(&f, at - axis * (wide * 0.5 - 0.0085), axis, 0.09, count);
            self.band(&path, wide, thick, true, kind);
            if matches!(top, Button | Blazer) {
                let k = count * 3 / 4;
                let (p, n) = path[if i == 0 { k } else { count - k }];
                self.round_disc(
                    p + n * thick,
                    n,
                    0.0052,
                    0.0022,
                    Stuff {
                        kind: PLAIN,
                        shade: if top == Button { 0.9 } else { 0.22 },
                        ..own
                    },
                );
            }
        }
    }
    fn hems(&mut self, own: Stuff) {
        use Shirt::*;
        let s = self.s;
        let top = s.look.top;
        let count = self.count(72);
        let trunk = |p: Vec3| s.trunk(p);
        let at = |y: f32| vec3(0., y, AXIS);
        if !matches!(top, Dress | Coat | Overalls) {
            let y = s.hem();
            let ribbed = matches!(top, Knit | Hoodie | Sweater);
            let wide = if ribbed { 0.052 } else { 0.021 };
            let path = self.ring(&trunk, at(y + wide * 0.5 - 0.004), Vec3::Y, 0.24, count);
            if matches!(top, Blazer | Sweater) {
                // Open in front.
                let gap = 1;
                self.band(&path[gap..=count - gap], wide, 0.0026, false, own);
            } else {
                self.band(&path, wide, 0.0024, true, own);
            }
        }
        if s.skirted() {
            let (waist, hem) = s.skirt_span();
            let skirt = |p: Vec3| s.skirt(p);
            let kind = if s.dress() { TOP } else { BOTTOM };
            let path = self.ring(&skirt, at(hem + 0.008), Vec3::Y, 0.34, self.count(96));
            self.band(
                &path,
                0.020,
                0.0020,
                true,
                Stuff {
                    kind,
                    shade: 0.94,
                    follows: s.follows_skirt(),
                },
            );
            let belt = |p: Vec3| s.trunk(p).min(skirt(p));
            if s.dress() {
                let path = self.ring(&belt, at(1.075), Vec3::Y, 0.24, count);
                self.band(
                    &path,
                    0.026,
                    0.0034,
                    true,
                    Stuff {
                        kind: TRIM,
                        shade: 0.9,
                        follows: Follows::Body,
                    },
                );
            } else {
                let path = self.ring(&skirt, at(waist - 0.016), Vec3::Y, 0.24, count);
                self.band(
                    &path,
                    0.034,
                    0.0030,
                    true,
                    Stuff {
                        kind,
                        shade: 0.9,
                        follows: Follows::Body,
                    },
                );
            }
        } else {
            let r = s.r;
            let legs = |p: Vec3| s.trousers(p);
            let ring = self.count(36);
            let cut = s.cut();
            for i in 0..2 {
                let t = ((cut - r.ankle[i].y) / (r.knee[i].y - r.ankle[i].y)).clamp(-0.2, 1.6);
                let (from, to) = if t > 1. {
                    (r.knee[i], r.leg[i])
                } else {
                    (r.ankle[i], r.knee[i])
                };
                let t = (cut - from.y) / (to.y - from.y);
                let on = from + (to - from) * t;
                let (wide, thick) = match s.look.bottom {
                    Bottom::Cuff => (0.042, 0.0048),
                    Bottom::Jog => (0.046, 0.0030),
                    _ => (0.019, 0.0016),
                };
                let path = self.ring(
                    &legs,
                    vec3(on.x, cut + wide * 0.5 - 0.004, on.z),
                    Vec3::Y,
                    0.11,
                    ring,
                );
                self.band(
                    &path,
                    wide,
                    thick,
                    true,
                    Stuff {
                        kind: BOTTOM,
                        shade: 0.93,
                        follows: Follows::Body,
                    },
                );
            }
        }
        if matches!(s.look.shoes, Shoe::Boot | Shoe::Trainer | Shoe::Socks) {
            let boot = |p: Vec3| s.shoe(p);
            let (y, wide) = if s.look.shoes == Shoe::Boot {
                (0.232, 0.016)
            } else {
                (0.134, 0.012)
            };
            // Trousers that reach past the top of the shoe hide its collar.
            let bare = s.skirted() || s.cut() > y;
            for (i, f) in s.r.ankle.into_iter().enumerate().filter(|_| bare) {
                let path = self.ring(
                    &boot,
                    vec3(f.x, y, f.z - 0.004),
                    Vec3::Y,
                    0.09,
                    self.count(30),
                );
                self.band(
                    &path,
                    wide,
                    0.0026,
                    true,
                    Stuff {
                        kind: if s.look.shoes == Shoe::Socks {
                            TRIM
                        } else {
                            LEATHER
                        },
                        shade: 0.88,
                        follows: Follows::Foot(i),
                    },
                );
            }
        }
    }
    /// Trace the actual vamp so laces and the penny strap stay on the
    /// surface as it curves over the foot.
    fn fasteners(&mut self) {
        let s = self.s;
        if s.look.shoes == Shoe::Socks {
            return;
        }
        for (i, f) in s.r.ankle.into_iter().enumerate() {
            let toe = side(i) * 0.11;
            let across = vec3(toe.cos(), 0., -toe.sin());
            let ahead = vec3(toe.sin(), 0., toe.cos());
            let sole = vec3(f.x, 0., f.z);
            let shoe = |p: Vec3| s.shoe(p);
            let point = |x: f32, z: f32| {
                let base = sole + across * x + ahead * z + Vec3::Y * 0.018;
                let up = (Vec3::Y + ahead * 0.42).normalize();
                let (mut lo, mut hi) = (0., 0.137);
                for _ in 0..14 {
                    let mid = (lo + hi) * 0.5;
                    if shoe(base + up * mid) > 0. {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                let p = base + lo * up;
                (p, Self::slope(&shoe, p))
            };
            let leather = Stuff {
                kind: LEATHER,
                shade: 0.68,
                follows: Follows::Foot(i),
            };
            let cord = Stuff {
                kind: PLAIN,
                shade: match s.look.shoes {
                    Shoe::Oxford => 0.080,
                    Shoe::Boot => 0.24,
                    _ => 0.94,
                },
                ..leather
            };
            if s.look.shoes == Shoe::Slip {
                let band: Vec<_> = (-9..=9).map(|k| point(0.0032 * k as f32, 0.051)).collect();
                self.band(&band, 0.021, 0.0045, false, leather);
            } else {
                for k in 0..4 {
                    let z = 0.019 + 0.0135 * k as f32;
                    for side in [-1., 1.] {
                        let path: Vec<_> = (0..=9)
                            .map(|j| {
                                let t = j as f32 / 9.;
                                let (p, n) = point(0.019 * side * (2. * t - 1.), z + 0.0135 * t);
                                (p + n * (0.0017 + 0.00095 * side), n)
                            })
                            .collect();
                        self.band(&path, 0.0041, 0.00185, false, cord);
                    }
                }
                let seam: Vec<_> = (-9..=9).map(|k| point(0.0036 * k as f32, 0.103)).collect();
                self.band(&seam, 0.0035, 0.0018, false, leather);
            }
        }
    }
    /// A soft turtleneck, folded over itself.
    fn roll(&mut self, stuff: Stuff) {
        let count = self.count(48);
        let w = self.s.throat();
        let mut points = vec![];
        let section = [
            (0.010, 0.000),
            (0.0035, 0.012),
            (0.0025, 0.026),
            (0.005, 0.036),
            (0.0095, 0.040),
            (0.0140, 0.036),
            (0.0165, 0.024),
            (0.0185, 0.008),
            (0.0205, -0.004),
            (0.0170, -0.011),
        ];
        for i in 0..count {
            let a = i as f32 / count as f32 * TAU;
            let dir = vec3(a.sin(), 0., a.cos());
            let lean = 0.010 * a.cos();
            for (out, y) in section {
                let out = out + 0.0010 * (a * 34.).sin() * smooth(0.0, 0.03, y + 0.01);
                points.push(vec3(0., 1.452 - lean + y, -0.020) + dir * (w + out));
            }
        }
        self.loft(
            &points,
            |i, k| vec2(i as f32 / count as f32 * TAU * w, k as f32 * 0.008),
            section.len(),
            true,
            stuff,
        );
    }
    /// A stand around the neck which folds over and falls to two points.
    fn collar(&mut self, stuff: Stuff, stand: f32, back: f32, point: f32, spread: f32) {
        let s = self.s;
        let count = self.count(52);
        let w = s.throat();
        let cloth = |p: Vec3| s.uncut(p);
        const LINE: usize = 9;
        let mut points = vec![];
        let gap = 0.10 + spread;
        for i in 0..=count {
            let u = i as f32 / count as f32 * 2. - 1.;
            // From one side of the opening around the back to the other.
            let a = PI - u * (PI - gap);
            let (dir, front) = (vec3(a.sin(), 0., a.cos()), a.cos().max(0.));
            // The neck leans forward, so the collar stands lower in front.
            let foot = 1.4500 - 0.017 * a.cos() - 0.006 * front * front;
            let r = w + 0.0045 + spread * 0.04;
            let tip = smooth(0.72, 1., u.abs());
            let fall = back + point * tip.powf(1.4);
            let flare = 0.30 + 0.35 * tip;
            let line: [Vec3; LINE] = std::array::from_fn(|k| {
                let t = k as f32 / (LINE - 1) as f32;
                // Up the stand, over the fold and down.
                let (out, y) = if k < 3 {
                    (0.0012 * k as f32, stand * k as f32 / 2.6)
                } else {
                    let v = (k - 3) as f32 / (LINE - 4) as f32;
                    let over = smooth(0., 0.22, v);
                    (
                        0.0048 + 0.0035 * over + flare * fall * v * v * 0.8,
                        stand * (1. + 0.05 * (1. - over)) - fall * v,
                    )
                };
                // The points swing away from the opening.
                let turn = a + if k > 3 {
                    0.16 * tip * (t - 0.4).max(0.) * a.sin().signum()
                } else {
                    0.
                };
                let mut p =
                    vec3(0., foot + y, -0.018) + vec3(turn.sin(), 0., turn.cos()) * (r + out);
                if k > 3 {
                    // It rests on the shirt.
                    for _ in 0..3 {
                        let near = cloth(p) - 0.0032;
                        if near < 0. {
                            p -= Self::slope(&cloth, p) * near;
                        }
                    }
                }
                p
            });
            // Thickness on both sides of the line.
            let half = 0.0011;
            let normal = |k: usize| {
                let along = line[(k + 1).min(LINE - 1)] - line[k.saturating_sub(1)];
                let side = vec3(dir.z, 0., -dir.x);
                side.cross(along).normalize_or(dir)
            };
            points.extend((0..LINE).map(|k| line[k] + normal(k) * half));
            points.extend((0..LINE).rev().map(|k| line[k] - normal(k) * half));
        }
        self.loft(
            &points,
            |i, k| {
                let k = if k < LINE { k } else { 2 * LINE - 1 - k };
                vec2(i as f32 / count as f32 * TAU * w, k as f32 * 0.009)
            },
            LINE * 2,
            false,
            stuff,
        );
    }
    /// The strip which carries the buttons.
    fn placket(&mut self, short: bool, stuff: Stuff) {
        let cloth = |p: Vec3| self.s.uncut(p);
        let (at, size) = self.s.neckline();
        let high = at.y - size.y * 0.80;
        let low = if short { 1.300 } else { self.s.hem() + 0.004 };
        let n = self.count(if short { 9 } else { 40 });
        let path: Vec<_> = (0..=n)
            .map(|i| self.front(&cloth, 0., low + (high - low) * i as f32 / n as f32, 1.))
            .collect();
        self.band(&path, 0.030, 0.0020, false, stuff);
        let count = if short { 2 } else { 7 };
        for i in 0..count {
            let y = high - 0.022 - i as f32 * if short { 0.046 } else { 0.072 };
            if y < low + 0.03 && !short {
                continue;
            }
            let (p, n) = self.front(&cloth, 0., y, 1.);
            self.round_disc(
                p + n * 0.0020,
                n,
                0.0054,
                0.0021,
                Stuff {
                    kind: PLAIN,
                    shade: 0.92,
                    ..stuff
                },
            );
        }
    }
    /// The shirt worn beneath an open jacket has a collar of its own.
    fn shirt_front(&mut self) {
        let white = Stuff {
            kind: PLAIN,
            shade: 0.93,
            follows: Follows::Body,
        };
        if self.s.look.top == Shirt::Sweater {
            return;
        }
        self.collar(white, 0.032, 0.040, 0.030, 0.);
    }
    /// The edge of a jacket from one hem around the neck to the other.
    fn opening(&mut self, stuff: Stuff) {
        let s = self.s;
        let top = s.look.top;
        let cloth = |p: Vec3| s.uncut(p);
        let neck = self.neck(96);
        let button = s.button();
        let edge = |y: f32| ((y - button) * 0.235).max(0.0016);
        let low = if top == Shirt::Coat {
            0.52
        } else {
            s.hem() + 0.004
        };
        // Up the front until the edge meets the neck opening.
        let up: Vec<(Vec3, Vec3)> = (0..=self.count(44))
            .map(|i| low + (1.47 - low) * i as f32 / self.count(44) as f32)
            .map_while(|y| {
                let (at, size) = s.neckline();
                let hit = if top == Shirt::Coat && y < 1.0 {
                    self.front(&|p| s.top(p + vec3(0.02, 0., 0.)), edge(y), y, 1.)
                } else {
                    self.front(&cloth, edge(y), y, 1.)
                };
                (((hit.0 - at) / size).length() > 1.).then_some(hit)
            })
            .collect();
        let Some(&(last, _)) = up.last() else { return };
        let around: Vec<_> = neck
            .iter()
            .copied()
            .filter(|(p, _)| p.x.abs() > last.x + 0.002 || p.z < 0.)
            .collect();
        let mirror = |(p, n): &(Vec3, Vec3)| (vec3(-p.x, p.y, p.z), vec3(-n.x, n.y, n.z));
        let mut path = up.clone();
        path.extend(around);
        path.extend(up.iter().rev().map(mirror));
        match top {
            Shirt::Sweater => {
                self.band(&path, 0.026, 0.0034, false, stuff);
                for i in 0..5 {
                    let y = button - 0.012 - i as f32 * 0.062;
                    let (p, n) = self.front(&cloth, 0.004, y, 1.);
                    self.round_disc(
                        p + n * 0.0036,
                        n,
                        0.0072,
                        0.0026,
                        Stuff {
                            kind: PLAIN,
                            shade: 0.42,
                            ..stuff
                        },
                    );
                }
            }
            _ => {
                self.band(&path, 0.0085, 0.0026, false, stuff);
                for i in 0..2 {
                    self.lapel(i, &edge, button, stuff);
                }
                self.collar(stuff, 0.022, 0.050, 0.020, 0.62);
                let (count, gap) = if top == Shirt::Coat {
                    (3, 0.105)
                } else {
                    (2, 0.095)
                };
                for i in 0..count {
                    let y = button - 0.012 - i as f32 * gap;
                    let (p, n) = self.front(&cloth, 0.013, y, 1.);
                    self.round_disc(
                        p + n * 0.0014,
                        n,
                        0.0095,
                        0.0030,
                        Stuff {
                            kind: PLAIN,
                            shade: 0.2,
                            ..stuff
                        },
                    );
                }
                // Flap pockets.
                let y = if top == Shirt::Coat { 0.965 } else { 0.935 };
                self.flap(vec2(0.098, y), vec2(0.066, 0.021), stuff);
            }
        }
    }
    /// The front turned back from the button to the collar.
    fn lapel(&mut self, i: usize, edge: &dyn Fn(f32) -> f32, button: f32, stuff: Stuff) {
        let s = self.s;
        let cloth = |p: Vec3| s.uncut(p);
        let rows = self.count(18);
        const COLS: usize = 7;
        let high = 1.425;
        let mut grid = vec![];
        for j in 0..=rows {
            let t = j as f32 / rows as f32;
            let y = button + (high - button) * t;
            // Widest just under the notch.
            let wide = 0.058 * smooth(-0.05, 0.75, t) * (1. - 0.15 * smooth(0.8, 1., t));
            for k in 0..COLS {
                let u = k as f32 / (COLS - 1) as f32;
                let x = edge(y) - 0.003 + wide * u;
                let y = y + 0.030 * u * t - 0.010 * smooth(0.9, 1., t) * u;
                let (p, n) = self.front(&cloth, x, y, 1.);
                let roll = 0.0060 * (1. - u) * smooth(0., 0.25, t) + 0.0032;
                grid.push((
                    vec3(p.x * side(i), p.y, p.z) + vec3(n.x * side(i), n.y, n.z) * roll,
                    vec3(n.x * side(i), n.y, n.z),
                ));
            }
        }
        self.sheet(&grid, COLS, 0.0016, stuff);
    }
    fn patch(&mut self, at: Vec2, half: Vec2, both: bool, low: f32, thick: f32, stuff: Stuff) {
        let cloth = |p: Vec3| self.s.uncut(p);
        const COLS: usize = 7;
        let rows = 7;
        for i in 0..if both { 2 } else { 1 } {
            let mut grid = vec![];
            for j in 0..=rows {
                let v = j as f32 / rows as f32;
                for k in 0..COLS {
                    let u = k as f32 / (COLS - 1) as f32 * 2. - 1.;
                    // The lower corners are rounded off, or meet in a point.
                    let y = at.y + half.y * (1. - 2. * v) - low * v * (1. - u.abs());
                    let (p, n) = self.front(&cloth, at.x + half.x * u, y, 1.);
                    let m = vec3(side(1 - i), 1., 1.);
                    grid.push((p * m, n * m));
                }
            }
            self.sheet(&grid, COLS, thick, stuff);
        }
    }
    fn pocket(&mut self, at: Vec2, half: Vec2, stuff: Stuff) {
        self.patch(at, half, false, 0.010, 0.0017, stuff);
        self.patch(
            at + Vec2::Y * (half.y - 0.007),
            vec2(half.x + 0.0005, 0.008),
            false,
            0.,
            0.0028,
            stuff,
        );
    }
    fn flap(&mut self, at: Vec2, half: Vec2, stuff: Stuff) {
        self.patch(at, half, true, 0., 0.0030, stuff);
    }
    fn pouch(&mut self, stuff: Stuff) {
        let cloth = |p: Vec3| self.s.uncut(p);
        const COLS: usize = 15;
        let rows = 8;
        let mut grid = vec![];
        for j in 0..=rows {
            let v = j as f32 / rows as f32;
            // Slanted openings for the hands.
            let half = 0.080 + 0.050 * smooth(0.15, 0.85, v);
            for k in 0..COLS {
                let u = k as f32 / (COLS - 1) as f32 * 2. - 1.;
                let (p, n) = self.front(&cloth, half * u, 1.075 - 0.140 * v, 1.);
                grid.push((p + n * 0.0040 * (1. - u * u), n));
            }
        }
        self.sheet(&grid, COLS, 0.0030, stuff);
        // Two cords from the hood.
        for i in 0..2 {
            let path: Vec<_> = (0..=8)
                .map(|k| {
                    let t = k as f32 / 8.;
                    let (p, n) = self.front(
                        &cloth,
                        side(i) * (0.027 + 0.005 * (t * 3.4).sin()),
                        1.405 - (0.078 + 0.012 * i as f32) * t,
                        1.,
                    );
                    (p + n * 0.0014, n)
                })
                .collect();
            self.band(
                &path,
                0.0042,
                0.0034,
                false,
                Stuff {
                    kind: PLAIN,
                    shade: 0.9,
                    ..stuff
                },
            );
        }
    }
    /// The bib and straps of a pair of overalls.
    fn bib(&mut self) {
        let s = self.s;
        let cloth = |p: Vec3| s.uncut(p);
        let denim = Stuff {
            kind: BOTTOM,
            shade: 0.97,
            follows: Follows::Body,
        };
        const COLS: usize = 13;
        let rows = self.count(18);
        for ahead in [1f32, -1.] {
            let mut grid = vec![];
            for j in 0..=rows {
                let v = j as f32 / rows as f32;
                let y = if ahead > 0. { 1.265 } else { 1.13 }
                    - v * if ahead > 0. { 0.265 } else { 0.13 };
                let half = 0.078 + 0.062 * smooth(1.15, 1.01, y);
                for k in 0..COLS {
                    let u = k as f32 / (COLS - 1) as f32 * 2. - 1.;
                    let (p, n) = self.front(&cloth, half * u, y, ahead);
                    grid.push((p + n * 0.0035, n));
                }
            }
            self.sheet(&grid, COLS, 0.0022, denim);
        }
        let trunk = |p: Vec3| s.trunk(p);
        let path = self.ring(&trunk, vec3(0., 1.002, AXIS), Vec3::Y, 0.24, self.count(64));
        self.band(&path, 0.046, 0.0062, true, denim);
        self.patch(
            vec2(0., 1.195),
            vec2(0.044, 0.040),
            false,
            0.008,
            0.0072,
            denim,
        );
        for i in 0..2 {
            // Over the shoulder and crossing behind.
            let n = self.count(34);
            let path: Vec<_> = (0..=n)
                .map(|k| {
                    let a = k as f32 / n as f32 * PI;
                    let x = (0.066 + 0.012 * a.sin())
                        * side(i)
                        * if a > PI * 0.5 {
                            1. - 0.6 * smooth(PI * 0.5, PI, a)
                        } else {
                            1.
                        };
                    // Walk towards the cloth from a wide arch above it.
                    let mut p = vec3(x, 1.25 + 0.30 * a.sin(), AXIS + 0.22 * a.cos());
                    let to = vec3(x, 1.24 - 0.13 * smooth(PI * 0.6, PI, a), AXIS);
                    let dir = (to - p).normalize();
                    for _ in 0..24 {
                        p += dir * cloth(p) * 0.8;
                    }
                    let n = Self::slope(&cloth, p);
                    (p + n * 0.004, n)
                })
                .collect();
            self.band(&path, 0.032, 0.0022, false, denim);
            let (p, n) = self.front(&cloth, side(i) * 0.066, 1.248, 1.);
            self.round_disc(
                p + n * 0.0062,
                n,
                0.0085,
                0.0030,
                Stuff {
                    kind: PLAIN,
                    shade: 0.72,
                    ..denim
                },
            );
        }
    }
}
