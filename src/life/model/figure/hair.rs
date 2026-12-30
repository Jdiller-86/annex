//! Hair grown lock by lock. Every lock starts on the scalp, follows the way
//! the style is combed, falls under its own weight and rests on the head,
//! the neck and the shoulders it meets.
use super::{
    HAIR, Mesh, Point,
    field::*,
    rig::{Follows, grip},
    shape::Shape,
};
use crate::life::people::{Hair, Hat};
use glam::{Quat, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

fn forehead(x: f32) -> f32 {
    0.058 + 0.005 * smooth(0., 0.023, x.abs()) - 0.013 * smooth(0.032, 0.067, x.abs())
        + 0.00068 * (x * 128.).sin()
}
/// How far inside the hairline a point of the head lies. People.wgsl paints
/// the same line on the skin.
pub fn scalp(q: Vec3) -> f32 {
    let x = q.x.abs();
    // The forehead, higher at the temples.
    let front = q.y - forehead(q.x);
    // In front of the ear, and around it.
    // Sweep the hairline around the rim. Any remaining paint on
    // the forward ridges of the ear looks like a row of black hoops.
    let temple = 0.038 - 0.028 * smooth(0.053, 0.008, q.y) - q.z;
    let around = vec2((q.z + 0.016) / 0.024, (q.y + 0.005) / 0.036).length() - 1.;
    let ear = if x < 0.03 { 1. } else { around * 0.026 };
    let burn = (q.y + 0.008).min(q.z - 0.006);
    // Taper back behind the ear. Without the diagonal cut the skull
    // carries a thin island of hair below each lobe.
    let nape = (q.y + 0.070 - 0.35 * (q.z + 0.06).max(0.))
        .min(q.y + 0.018 + (-q.z - 0.026).max(0.) * 1.45);
    front
        .max(temple.min(0.078 - q.y))
        .min(ear.max(burn))
        .min(nape)
}

type Flow<'f> = &'f dyn Fn(Vec3, f32) -> Vec3;
/// One lock: where it grows, how it is combed and what shape it takes.
struct Lock<'f> {
    root: Vec3,
    start: Vec3,
    flow: Flow<'f>,
    length: f32,
    /// Cut level at this height.
    until: f32,
    /// Height above the head at the root and at the tip.
    lift: [f32; 2],
    /// How closely it is pressed to the head.
    hug: f32,
    width: f32,
    flat: f32,
    /// Radius and number of turns of a curl.
    curl: f32,
    turns: f32,
    phase: f32,
    /// Share of the width at the root and left at the tip.
    bud: f32,
    tip: f32,
    /// How far the rings of the ribbon gather at the root.
    near: f32,
    steps: usize,
    sides: usize,
    shade: f32,
}
struct Barber<'a> {
    s: &'a Shape,
    m: &'a mut Mesh,
    seed: u32,
    fine: bool,
    hat: bool,
}

pub fn style(s: &Shape, m: &mut Mesh, fine: bool) {
    let hat = !matches!(s.look.hat, Hat::None | Hat::Band);
    Barber {
        s,
        m,
        seed: 77 + s.hair as u32 * 131,
        fine,
        hat,
    }
    .cut();
}

impl Barber<'_> {
    fn chance(&mut self) -> f32 {
        self.seed = crate::land::hash(self.seed.wrapping_add(0x9e3779b9));
        self.seed as f32 / u32::MAX as f32
    }
    /// From -1 to 1.
    fn stray(&mut self) -> f32 {
        self.chance() * 2. - 1.
    }
    /// What hair rests on.
    fn solid(&self, q: Vec3) -> f32 {
        let mut d = self.s.h.skull(q);
        if q.y < -0.05 {
            let p = self.s.r.head + q * self.s.r.head_scale;
            d = d.min((self.s.limbs(p) - 0.003).min(self.s.top(p)) / self.s.r.head_scale);
        }
        d
    }
    fn out(&self, q: Vec3) -> Vec3 {
        const E: f32 = 0.0015;
        let f = |v| self.solid(v);
        vec3(
            f(q + Vec3::X * E) - f(q - Vec3::X * E),
            f(q + Vec3::Y * E) - f(q - Vec3::Y * E),
            f(q + Vec3::Z * E) - f(q - Vec3::Z * E),
        )
        .normalize_or(Vec3::Y)
    }
    /// Even places on the scalp which `keep` accepts.
    fn roots(&mut self, count: usize, keep: impl Fn(Vec3) -> bool) -> Vec<Vec3> {
        // About three fifths of the head carries hair.
        let all = if self.fine { count } else { count * 2 / 5 } * 8 / 5;
        let turn = PI * (3. - 5f32.sqrt());
        (0..all)
            .filter_map(|i| {
                let y = 1. - 1.62 * (i as f32 + 0.5) / all as f32;
                let r = (1. - y * y).max(0.).sqrt();
                let a = i as f32 * turn;
                let jitter =
                    vec3(self.stray(), self.stray(), self.stray()) * 0.35 / (all as f32).sqrt();
                let dir = (vec3(r * a.sin(), y, r * a.cos()) + jitter).normalize();
                let q = self.surface(dir);
                let under = self.hat && q.y > 0.058;
                (scalp(q) > 0.001 && !under && keep(q)).then_some(q)
            })
            .collect()
    }
    fn surface(&self, dir: Vec3) -> Vec3 {
        let mid = vec3(0., 0.005, -0.012);
        let mut r = 0.13;
        for _ in 0..12 {
            r -= self.s.h.skull(mid + dir * r);
        }
        mid + dir * r
    }
    fn grow(&mut self, l: Lock<'_>) {
        let l = if self.fine {
            l
        } else {
            Lock {
                width: l.width * 1.5,
                steps: (l.steps / 2).max(3),
                sides: 4,
                curl: if l.turns > 2. { 0. } else { l.curl },
                ..l
            }
        };
        // Long hair is walked in steps of about a centimetre.
        let walk = ((l.length / 0.011) as usize).clamp(l.steps.min(5), 34);
        let ds = l.length / walk as f32;
        let mut path = Vec::with_capacity(walk + 1);
        let mut q = l.root;
        let mut n = self.out(q);
        let mut d = l.start.normalize_or(n);
        let mut shoulder = None;
        path.push(q - n * 0.001);
        for i in 1..=walk {
            let t = i as f32 / walk as f32;
            let f = (l.flow)(q, t);
            let f = (f - n * f.dot(n) * l.hug).normalize_or(d);
            d = (d * 0.5 + f * 0.5).normalize_or(f);
            q += d * ds;
            let want = (l.lift[0] + (l.lift[1] - l.lift[0]) * t) * smooth(-0.10, 0.16, t);
            let want = if self.hat && q.y > 0.035 {
                want.min(0.004)
            } else {
                want
            };
            for _ in 0..2 {
                let gap = self.solid(q) - want;
                n = self.out(q);
                if gap < 0. {
                    q -= n * gap;
                } else if q.y > -0.02 {
                    q -= n * gap * l.hug * 0.6;
                }
            }
            if self.s.hair == Hair::Long && l.until < -0.12 && (q.y < -0.043 || shoulder.is_some())
            {
                // A hair touching the top of a shoulder must slide in
                // front or behind, never wander back through the neckline.
                let leave = *shoulder.get_or_insert(q);
                q = self.over_shoulder(leave, path[i - 1], ds, l.phase, want);
                n = self.out(q);
            }
            if matches!(
                self.s.hair,
                Hair::Part | Hair::Wave | Hair::Pixie | Hair::Crop
            ) && q.x.abs() > 0.047
                && q.y < 0.034
            {
                let around = vec2((q.z + 0.016) / 0.023, (q.y + 0.005) / 0.034);
                if around.length_squared() < 1. || (q.z > 0. && q.y < -0.006) {
                    break;
                }
            }
            // Intersect the actual cut, instead of stepping as much as
            // a centimetre past it and leaving a sawtooth silhouette.
            if q.y < l.until && path[i - 1].y > l.until {
                let prev = path[i - 1];
                path.push(prev.lerp(q, (prev.y - l.until) / (prev.y - q.y)));
                break;
            }
            path.push(q);
            if q.y < l.until {
                break;
            }
        }
        if path.len() < 3 {
            return;
        }
        // A bob ends at its hem, so a strand starting at the nape can
        // be much shorter than one from the crown. Spend vertices on
        // length and curl, preserving the dense samples at the roots.
        let mut l = l;
        if self.fine && l.turns <= 1.2 && l.steps >= 12 {
            let metres: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
            let chord = if shoulder.is_some_and(|q| q.z > -0.011) {
                // Preserve the bends over the collar with shorter chords.
                0.017
            } else {
                0.027
            };
            l.steps = l.steps.min((metres / chord).ceil() as usize + 3).max(7);
        }
        self.ribbon(&l, &path);
    }
    fn over_shoulder(&self, start: Vec3, prev: Vec3, step: f32, phase: f32, lift: f32) -> Vec3 {
        let r = &self.s.r;
        let y = prev.y - step;
        let height = r.head.y + y * r.head_scale;
        let side = start.x.signum();
        let front = start.z > -0.011;
        let sign = if front { 1. } else { -1. };
        // Adjacent roots travel together. Part the mass around each
        // shoulder, then let each section bend back towards the chest.
        let wave = (phase * 3.1 - 29. * y + side * 0.91).sin();
        let lock = ((start.z + 0.017) * 53. + phase * 1.65).sin();
        let bend = (y * 38. + 1.15 * lock + 1.2 * side).cos();
        let x = if front {
            side * (0.102 * self.s.b.breadth
                + 0.016 * lock
                + 0.006 * wave
                + 0.009 * bend
                + 0.008 * side * smooth(-0.040, -0.17, y))
            .max(0.065)
        } else {
            start.x * r.head_scale * 1.27 + 0.009 * wave + 0.005 * bend
        };
        let fall = smooth(-0.047, -0.187, y);
        let x = start.x * r.head_scale * (1. - fall) + x * fall;
        let mut z = sign * (0.065 + 0.009 * wave + 0.026 * fall + 0.005 * lock);
        // March in from outside. Probe above the cloth to give the
        // bundle room to curve over hoods and lapels before contact.
        if height < 1.51 {
            let mut p = vec3(x, height - 0.022, sign * 0.228);
            for _ in 0..7 {
                let gap = self.s.uncut(p) - 0.013 - lift * 0.69;
                p.z -= sign * gap;
                if gap.abs() < 0.001 || p.z * sign <= z * sign {
                    break;
                }
            }
            z = sign * (z.abs().max(p.z * sign));
        }
        let target = (z - r.head.z) / r.head_scale;
        let z = start.z + (target - start.z) * smooth(-0.053, -0.155, y);
        vec3(x / r.head_scale, y, z)
    }
    fn ribbon(&mut self, l: &Lock<'_>, path: &[Vec3]) {
        let hs = self.s.r.head_scale;
        let path_at = |t: f32| {
            let u = t.clamp(0., 1.) * (path.len() - 1) as f32;
            let i = (u as usize).min(path.len() - 2);
            let v = |k: usize| path[k.min(path.len() - 1)];
            let (b, c) = (v(i), v(i + 1));
            let (a, d) = (if i == 0 { b * 2. - c } else { v(i - 1) }, v(i + 2));
            let t = u - i as f32;
            b + (c - a + (a * 2. - b * 5. + c * 4. - d + ((b - c) * 3. + d - a) * t) * t) * 0.5 * t
        };
        // Build tight curls along a continuous frame before giving them
        // thickness. A section cut across the uncurled guide collapses to
        // a blade at the outside of every turn.
        let spiral = matches!(self.s.hair, Hair::Curl | Hair::Coils) && l.curl > 0.;
        let mut coil = Vec::new();
        if spiral {
            let mut side = Vec3::ZERO;
            for k in 0..=l.steps {
                let t = k as f32 / l.steps as f32;
                let q = path_at(t);
                let axis = (path_at(t + 0.025) - path_at(t - 0.025)).normalize_or(Vec3::Y);
                let b = axis.any_orthonormal_vector();
                side = if k == 0 {
                    axis.cross(self.out(q)).normalize_or(b)
                } else {
                    (side - axis * side.dot(axis)).normalize_or(b)
                };
                let angle = l.phase + l.turns * TAU * (t + 0.018 * (t * TAU + l.phase).sin());
                let curl = side * angle.cos() + side.cross(axis) * angle.sin();
                let radius = l.curl * smooth(0., 0.24, t) * (1. - 0.36 * smooth(0.62, 1., t));
                coil.push(q + curl * radius);
            }
        }
        let base = self.m.points.len() as u32;
        let tint = (self.chance() * 255.) as u8;
        let mut side = Vec3::ZERO;
        let sides = l.sides;
        for i in 0..=l.steps {
            // Closest together near the root, where hair bends most.
            let t = i as f32 / l.steps as f32;
            let t = if spiral { t } else { t + (t * t - t) * l.near };
            let (mut q, tangent) = if spiral {
                (
                    coil[i],
                    coil[(i + 1).min(l.steps)] - coil[i.saturating_sub(1)],
                )
            } else {
                (path_at(t), path_at(t + 0.03) - path_at(t - 0.03))
            };
            let along = tangent.normalize_or(-Vec3::Y);
            let out = self.out(q);
            let b = along.cross(out).normalize_or(Vec3::X);
            side = if i == 0 {
                b
            } else {
                // Preserve the ribbon's orientation over the collar. The
                // nearest face can switch from jaw to neck to shirt.
                let axis = (side - along * side.dot(along)).normalize_or(b);
                let following = if b.dot(axis) < 0. { -b } else { b };
                axis.lerp(following, 0.41).normalize_or(axis)
            };
            let up = side.cross(along).normalize_or(out);
            if !spiral && l.curl > 0. {
                let a = l.phase + t * l.turns * TAU;
                let grow = l.curl * smooth(0., 0.3, t);
                q += (side * a.cos() + up * (a.sin() + 0.6)) * grow;
            }
            // A lock has a dense centre and a few fine hairs that escape the
            // cut. Stagger the ends within each lock as well as between locks.
            let individuality = tint as f32 / 255.;
            let curl_end = smooth(0.52, 1., t);
            let loose = l.steps > 3 && l.tip < 0.25;
            if loose {
                q += side * (individuality - 0.5) * l.width * 0.86 * curl_end * curl_end;
            }
            let w = l.width
                * (l.bud + (1. - l.bud) * smooth(0., 0.22, t))
                * (1. - (1. - l.tip) * smooth(0.43 + 0.24 * individuality, 1.01, t));
            // Hair on the shoulders still hangs, whatever it lies on.
            let fall = vec3(q.x, 0.02, q.z + 0.02).normalize_or(Vec3::Z);
            let face = out.lerp(fall, smooth(-0.02, -0.08, q.y)).normalize_or(fall);
            // The lightest hair especially shows a bright patch if every
            // lock brightens toward its tip. Keep the occlusion close to
            // its actual root so that short and long locks read together.
            let root = smooth(0., 0.012, q.distance(path[0]));
            let light = (0.62 * l.shade + 0.38 * 0.94) * (0.90 + 0.10 * root);
            for k in 0..sides {
                let a = k as f32 / sides as f32 * TAU;
                let (sin, cos) = a.sin_cos();
                let taper = if loose {
                    along * cos * curl_end * l.width * (individuality - 0.5) * 0.85
                } else {
                    Vec3::ZERO
                };
                let p = q + side * cos * w + up * sin * w * l.flat + taper;
                let own = (side * cos * l.flat + up * sin).normalize_or(up);
                // Locks catch light together as one head of hair.
                let weight = if l.turns > 1.5 {
                    0.41
                } else if l.width < 0.002 {
                    0.14
                } else {
                    0.24
                };
                let n = face.lerp(own, weight).normalize_or(face);
                let [x, y, z] = (n * 32767.).round().to_array().map(|v| v as i16);
                let world = self.s.r.head + p * hs;
                let g = grip(&self.s.r, world, Follows::Hair, 1.);
                self.m.points.push(Point {
                    at: world.to_array(),
                    normal: [x, y, z, (light.clamp(0.05, 1.) * 32767.) as i16],
                    paint: [(t * 255.) as u8, (127.5 + 127.5 * cos) as u8, tint, HAIR],
                    uv: [(t * 16000.) as i16, (cos * 16000.) as i16],
                    bones: g.bones,
                    weights: g.weights,
                });
            }
        }
        for i in 0..l.steps as u32 {
            for k in 0..sides as u32 {
                let j = (k + 1) % sides as u32;
                let n = sides as u32;
                let [a, b, c, d] =
                    [i * n + k, i * n + j, (i + 1) * n + k, (i + 1) * n + j].map(|v| base + v);
                self.m.indices.extend([a, c, b, b, c, d]);
            }
        }
    }

    /// Whiskers, combed down from the lip, the cheeks and the chin.
    fn beard(&mut self) {
        use crate::life::people::FacialHair::*;
        let beard = self.s.beard;
        if !matches!(beard, Mustache | Goatee | Beard) {
            return;
        }
        let m = self.s.h.mouth;
        // Follow the same signed distances on the face and the whiskers.
        // A thin carpet of short hairs beneath the locks should move with
        // the cheeks and upper lip, including when the jaw opens.
        let patch = |q: Vec3| {
            let x = q.x.abs();
            let a = x.atan2(q.z + 0.012);
            let line = m.line(q.x);
            let u = x / m.half;
            let lip = (m.half * 1.11 - x)
                .min(q.y - line - m.upper * (1. - u * u).max(0.) - 0.002)
                .min(self.s.h.tip.y - 0.0088 - 0.11 * x - q.y);
            let below = line - m.lower * (1. - u * u).max(0.).sqrt() - 0.0036 - q.y;
            let chin = (0.029 - vec2(x, q.y - m.y + 0.035).length()).min(below);
            let soul = (0.0060 - x).min(line - m.lower - 0.0020 - q.y);
            let link = (x - m.half * 1.01)
                .min(m.half * 1.26 - x)
                .min(0.016 - (q.y - m.y + 0.003).abs());
            let edge = m.y - 0.002 + 0.032 * smooth(0.5, 1.57, a) + 0.0014 * (a * 20.).sin() - q.y;
            let cheek = edge.min(below).min(q.z + 0.004);
            let signed = match beard {
                Mustache => lip,
                Goatee => lip.max(chin).max(link).max(soul),
                _ => lip.max(link).max(soul).max(cheek),
            }
            .min(q.z + 0.005);
            (lip, signed)
        };
        // The hand only needs non-negative coordinates. Negative U on
        // face skin gives density for the undercoat in both render paths.
        for p in &mut self.m.points {
            if p.paint[3] != super::SKIN {
                continue;
            }
            let q = self.s.r.face(Vec3::from(p.at));
            if q.y < m.y - 0.055
                || q.y > m.y + 0.046
                || q.x.abs() > 0.082
                || q.z < -0.004
                || q.z > 0.12
            {
                continue;
            }
            let (_, edge) = patch(q);
            let density = smooth(-0.0026, 0.004, edge) * smooth(m.y - 0.056, m.y - 0.040, q.y);
            p.uv[0] = -(density * 16000.).round() as i16;
        }
        let (cols, rows) = if self.fine { (91, 39) } else { (41, 24) };
        for j in 0..rows {
            for i in 0..cols {
                let u = (i as f32 + 0.5 + 0.4 * self.stray()) / cols as f32 * 2. - 1.;
                let v = (j as f32 + 0.5 + 0.4 * self.stray()) / rows as f32;
                // Around the jaw from ear to ear, and down from the nose.
                let a = u * 1.62;
                // Follow a low arc at the cheeks rising into the sideburns.
                let top = 0.0175 + 0.023 * smooth(0.76, 1.59, a.abs());
                let y = m.y + top - v * (0.067 + top - 0.0175);
                let dir = vec3(a.sin(), 0., a.cos());
                let mut r = 0.10;
                for _ in 0..24 {
                    r -= self.s.h.at(vec3(0., y, -0.012) + dir * r) * 0.85;
                }
                if !(0.03..0.15).contains(&r) {
                    // Past the end of the jaw.
                    continue;
                }
                let q = vec3(0., y, -0.012) + dir * r;
                let x = q.x.abs();
                let (upper, edge) = patch(q);
                if edge < 0. {
                    continue;
                }
                let lip = upper >= 0.;
                let side = q.x.signum();
                let down = if lip {
                    vec3(side * (0.17 + 26. * x), -0.83, 0.14)
                } else {
                    vec3(-q.x * 3.2, -1., 0.16 - 0.45 * smooth(0.04, 0.0, q.z))
                };
                let full = if beard == Beard { 1. } else { 0.82 };
                let border = if lip {
                    0.72 + 0.28 * smooth(0., 0.003, edge)
                } else {
                    smooth(0., 0.007, edge) * smooth(-0.004, 0.016, q.z)
                };
                let stray = vec3(self.stray(), 0.4 * self.stray(), self.stray()) * 0.095;
                let long = if lip {
                    0.0095 + 0.0015 * self.stray()
                } else {
                    0.0080 + 0.0068 * smooth(m.y - 0.02, m.y - 0.045, q.y)
                } * full
                    * (0.31 + 0.69 * border)
                    * (0.96 + 0.16 * self.stray());
                let out = {
                    const E: f32 = 0.0015;
                    let f = |v| self.s.h.at(v);
                    vec3(
                        f(q + Vec3::X * E) - f(q - Vec3::X * E),
                        f(q + Vec3::Y * E) - f(q - Vec3::Y * E),
                        f(q + Vec3::Z * E) - f(q - Vec3::Z * E),
                    )
                    .normalize_or(Vec3::Z)
                };
                let d = (down + stray).normalize();
                let d = (d - out * d.dot(out) * 0.54).normalize_or(d);
                let path: Vec<Vec3> = (0..4)
                    .map(|k| {
                        let t = k as f32 / 3.;
                        q + d * long * t + out * (0.0002 + 0.0021 * full * (t * 2.05).sin())
                    })
                    .collect();
                let from = self.m.points.len();
                let mut l = plain(&path);
                l.width = if self.fine { 0.00134 } else { 0.0029 } * (0.42 + 0.58 * border);
                l.bud = 0.21 + 0.36 * border;
                l.flat = 0.29;
                l.tip = 0.055;
                // A whisker has one bend and comes to a point.
                l.steps = 2;
                l.sides = 3;
                l.shade = 0.69 + 0.20 * self.chance() + 0.11 * border;
                self.ribbon(&l, &path);
                for p in &mut self.m.points[from..] {
                    p.paint[3] = super::BEARD;
                    let g = grip(&self.s.r, Vec3::from(p.at), Follows::Face, 1.);
                    p.bones = g.bones;
                    p.weights = g.weights;
                }
            }
        }
    }
    fn cut(&mut self) {
        use Hair::*;
        self.beard();
        if !matches!(self.s.hair, Bald | Coils | Curl | Locks) {
            self.undercoat();
        }
        match self.s.hair {
            Bald => {}
            Fade => self.short(true),
            Crop => self.short(false),
            Pixie => self.swept(0.030, 0.062, 0.048, 0.010, 0.0016, 1.2, true),
            Part => self.swept(0.030, 0.085, 0.030, 0.014, 0., 0., false),
            Wave => self.swept(0.016, 0.082, 0.055, 0.017, 0.0036, 1.6, false),
            Coils => self.coils(0.021, 0.0042, 366),
            Curl => self.ringlets(0.075, 0.0072, 2.28, 315, -0.075),
            Bob => self.curtain(-0.082, 0.010, 0.0, 0., false),
            Fringe => self.curtain(-0.095, 0.010, 0.0, 0., true),
            Long => self.curtain(-0.255, 0.010, 0.0012, 1.2, false),
            Bun | Pony | Braid | Twin => self.tied(),
            Locks => self.locks(),
        }
        if self.fine && !self.hat && !matches!(self.s.hair, Bald | Coils | Curl | Locks) {
            self.hairline();
        }
    }
    /// Place fine, short hairs along the forehead. Stagger the roots
    /// against the painted scalp, then lift the tips into the combed hair.
    fn hairline(&mut self) {
        use Hair::*;
        let (part, number) = match self.s.hair {
            Crop | Fade => (0., 212),
            Part | Pixie => (0.030, 240),
            Twin => (0., 62),
            Long => (0.023, 200),
            Bob => (0.013, 200),
            Braid | Pony | Bun | Fringe => (0., 170),
            _ => (0.016, 200),
        };
        for i in 0..number {
            let u = (i as f32 + self.chance()) / number as f32;
            let x = (2. * u - 1.) * 0.065;
            let root = forehead(x);
            let y = root + 0.0025 + self.stray() * 0.0017;
            let q = self.s.h.onto(x, y);
            if q.z < 0.012 || scalp(q) < -0.006 {
                continue;
            }
            let border = (x - part).signum();
            let over = match self.s.hair {
                Crop => -0.72,
                Fade => 0.6,
                Pony | Bun => x * 4.,
                Braid | Twin => border * 0.46,
                _ => border * 1.12,
            };
            let sweep = over + 0.22 * self.stray();
            let n = self.out(q);
            let flow = move |_: Vec3, t: f32| vec3(sweep, 0.87 - 0.37 * t, -0.35 - 0.58 * t);
            let k = self.chance();
            self.grow(Lock {
                root: q,
                bud: 0.085,
                near: 0.46,
                start: flow(q, 0.) + n * 0.28,
                flow: &flow,
                length: 0.006 + 0.017 * k,
                until: 0.015,
                lift: [0.0003, 0.0031 * k + 0.001],
                hug: 0.62,
                width: 0.00012 + 0.00037 * k,
                flat: 0.40,
                curl: 0.,
                turns: 0.,
                phase: 0.,
                tip: 0.04,
                steps: 5,
                sides: 3,
                shade: 0.72 + 0.19 * k,
            });
        }
    }
    /// Cut a dense nap to the skull, tapering into the painted roots. The
    /// grain follows a comb over the crown. Only the longer hairs on top
    /// need separate strands, leaving a smooth silhouette on the sides.
    fn undercoat(&mut self) {
        let fade = self.s.hair == Hair::Fade;
        let base = !matches!(self.s.hair, Hair::Crop | Hair::Fade);
        let (cols, rows) = match (base, self.fine) {
            (false, true) => (128, 44),
            (false, false) => (56, 20),
            (true, true) => (72, 26),
            (true, false) => (36, 15),
        };
        let first = self.m.points.len() as u32;
        let dir = if fade { -0.54 } else { 0.64 };
        let mut visible = Vec::with_capacity(cols * rows + 1);
        for j in 0..=rows {
            let (r, h) = (2.47 * j as f32 / rows as f32).sin_cos();
            for i in 0..if j == 0 { 1 } else { cols } {
                let (s, c) = (TAU * i as f32 / cols as f32).sin_cos();
                let p = self.surface(vec3(r * s, h, r * c));
                let n = self.out(p);
                // Lay the grain out on a disk centred over the crown. A
                // planar projection folds back on itself at the temples,
                // leaving concentric rings in a closely clipped haircut.
                let radius = 0.082 * 2.47 * j as f32 / rows as f32;
                let along = radius * (c + s * dir);
                let across = radius * (s - c * dir);
                let high = smooth(0.014, 0.086, p.y - 0.14 * p.z);
                let blade = p.y - 0.24 * p.z;
                let line = scalp(p).min(if fade { blade - 0.011 } else { 1. });
                let under = self.hat && p.y > 0.042;
                let mut depth = if fade {
                    0.0007 + 0.0074 * high
                } else {
                    0.0020 + 0.0078 * high
                };
                depth += high
                    * 0.00036
                    * ((across * 486. + (along * 72.).sin()).sin()
                        + 0.55 * (across * 325. + along * 42.).cos());
                if base {
                    depth = 0.0016 + 0.0018 * high;
                }
                let loft = if under {
                    -0.002
                } else {
                    (depth + 0.002) * smooth(-0.001, 0.012, line) - 0.002
                };
                visible.push(loft > 0.);
                let at = self.s.r.head + (p + n * loft) * self.s.r.head_scale;
                let [x, y, z] = (n * 32767.).round().to_array().map(|v| v as i16);
                let g = grip(&self.s.r, at, Follows::Head, 1.);
                self.m.points.push(Point {
                    at: at.to_array(),
                    normal: [x, y, z, 29_500],
                    paint: [
                        ((along + 0.25) * 510.) as u8,
                        (smooth(0.0001, 0.003, loft) * 255.) as u8,
                        128,
                        super::CROP,
                    ],
                    uv: super::sew::pack(vec2(along, across)),
                    bones: g.bones,
                    weights: g.weights,
                });
            }
        }
        for j in 0..rows {
            for i in 0..cols {
                let c = j * cols + i + 1;
                let d = j * cols + (i + 1) % cols + 1;
                if j == 0 {
                    if visible[0] {
                        self.m.indices.extend([0, c, d].map(|k| first + k as u32));
                    }
                    continue;
                }
                let [a, b] = [c - cols, d - cols];
                if [a, b, c, d].iter().any(|&k| visible[k]) {
                    self.m
                        .indices
                        .extend([a, c, b, b, c, d].map(|k| first + k as u32));
                }
            }
        }
    }
    /// Short, overlapping locks follow a comb from the crown towards
    /// the temple. A fade blends into the clipped hair at the sides.
    fn short(&mut self, fade: bool) {
        let roots = self.roots(920, |q| !fade || q.y - 0.24 * q.z > 0.030);
        for q in roots {
            let high = smooth(0.020, 0.082, q.y - 0.18 * q.z);
            let taper = if fade { high } else { 1. };
            let flick = vec3(self.stray(), self.stray(), self.stray()) * 0.092;
            let flow = move |p: Vec3, _: f32| {
                let front = smooth(-0.09, -0.010, p.z);
                let part = smooth(0.025, 0.092, p.y) * front;
                let under = vec3(0.2 * p.x, -0.92, -0.29);
                let over = if fade {
                    vec3(-0.53, -0.22, 0.83)
                } else {
                    vec3(0.68, -0.34, 0.77)
                };
                under.lerp(over, part) + flick
            };
            let k = 0.74 + 0.44 * self.chance();
            let border = smooth(0., 0.025, scalp(q));
            let long = if fade {
                0.005 + 0.026 * high
            } else {
                0.020 + 0.032 * high
            } * (0.49 + border * 0.51);
            let lift = (if fade {
                0.00025 + 0.0092 * high
            } else {
                0.0022 + 0.01055 * high
            }) * (0.53 + 0.47 * k);
            let shade = 0.86 + 0.14 * self.chance();
            self.grow(Lock {
                bud: 0.23,
                near: 0.24,
                root: q,
                start: flow(q, 0.) + self.out(q) * 0.32,
                flow: &flow,
                length: long * k,
                until: -1.,
                lift: [lift * 0.99, lift * (0.46 + 0.22 * border)],
                hug: 0.91,
                width: 0.00102 * (0.22 + 0.78 * taper) * (0.9 + 0.21 * k),
                flat: 0.39,
                curl: 0.,
                turns: 0.,
                phase: 0.,
                tip: 0.04,
                steps: 5,
                sides: 4,
                shade,
            });
        }
    }
    /// A scattered set of roots cannot create the clean narrow part where
    /// hair changes direction. Place the first row on each side of the
    /// part, rising in a short arc out of the scalp under the longer locks.
    fn parting(&mut self, part: f32, direction: f32, loft: f32) {
        if self.hat {
            return;
        }
        for side in [-1., 1.] {
            for k in 0..25 {
                let a = -1.1 + 0.084 * (k as f32 + 0.16 * self.stray());
                let (sin, cos) = a.sin_cos();
                let wanted = part + side * (0.0006 + 0.0005 * self.stray());
                let mut x = wanted;
                let mut q = Vec3::ZERO;
                for _ in 0..3 {
                    q = self.surface(vec3(x, 0.11 * cos, 0.11 * sin).normalize());
                    x += wanted - q.x;
                }
                if scalp(q) < 0.002 {
                    continue;
                }
                let back = direction + self.stray() * 0.06;
                let flow = move |p: Vec3, _: f32| vec3(side, -0.15 - 1.2 * p.x.abs(), back);
                let lift = loft * (0.74 + 0.18 * self.chance());
                let shade = 0.80 + 0.18 * self.chance();
                self.grow(Lock {
                    root: q,
                    bud: 0.68,
                    near: 0.52,
                    start: flow(q, 0.) + self.out(q) * 1.2,
                    flow: &flow,
                    length: 0.055 + 0.023 * (k as f32 * 2.07).sin(),
                    until: 0.009,
                    lift: [lift * 0.73, lift * 0.52],
                    hug: 0.76,
                    width: 0.0065,
                    flat: 0.4,
                    curl: 0.,
                    turns: 0.,
                    phase: 0.,
                    tip: 0.036,
                    steps: 8,
                    sides: 5,
                    shade,
                });
            }
        }
    }
    /// Longer on top and combed over from a parting.
    #[allow(clippy::too_many_arguments)]
    fn swept(
        &mut self,
        part: f32,
        top: f32,
        sides: f32,
        lift: f32,
        curl: f32,
        turns: f32,
        feather: bool,
    ) {
        self.parting(part, if feather { 0.4 } else { -0.18 }, lift);
        let sculpted = !feather && !self.hat;
        let roots = self.roots(555, |p| {
            !sculpted || p.z < 0.048 || p.y > 0.077 || p.x.abs() > 0.050
        });
        for q in roots {
            let high = smooth(0.040, 0.085, q.y);
            let over = if q.x > part { 1. } else { -1. };
            let away = vec3(
                over * 1.0,
                -0.10,
                if feather {
                    0.42
                } else {
                    -0.30 + 0.35 * smooth(0.02, 0.07, q.z)
                },
            );
            let down = vec3(
                over * 0.1,
                -1.,
                if q.z > -0.02 { -0.35 } else { 0. } + if feather { 0.5 } else { 0. },
            );
            let stray = vec3(self.stray(), self.stray(), self.stray()) * 0.14;
            let flow = move |p: Vec3, _: f32| {
                let k = smooth(0.060, 0.095, p.y).max(if sculpted {
                    0.76 * smooth(0.028, 0.064, p.z)
                } else {
                    0.
                });
                down.lerp(away, k) + stray
            };
            let k = 0.86 + 0.28 * self.chance();
            let near = (q.x - part).abs();
            let border = smooth(0., 0.029, scalp(q));
            let long = (sides + (top - sides) * high) * k * (0.62 + 0.38 * border);
            let shade = 0.78 + 0.22 * self.chance();
            let phase = self.chance() * 1.4 + q.z * 30.;
            // Rises from the parting, then lies down towards the ear.
            let up = lift * (0.45 + 0.55 * high) * (0.8 + 0.5 * self.chance());
            self.grow(Lock {
                bud: 0.68,
                near: 0.45,
                root: q,
                start: down.lerp(away, high)
                    + (q - vec3(0., 0.01, -0.01)).normalize()
                        * (0.5 + 0.5 * smooth(0.03, 0., near)),
                flow: &flow,
                length: long,
                until: if q.z > 0.052 && q.x.abs() < 0.047 {
                    0.024 + 0.015 * high + 0.004 * phase.sin()
                } else {
                    -0.070
                },
                lift: [up * 0.75, up * (0.55 + 0.35 * high)],
                hug: 0.6,
                width: (0.0054 + 0.0026 * high + 0.0023 * smooth(0.017, 0., near))
                    * (0.58 + 0.42 * border),
                flat: 0.33,
                curl,
                turns,
                phase,
                tip: 0.035,
                steps: if curl > 0. { 11 } else { 9 },
                sides: 4,
                shade,
            });
        }
        if sculpted {
            self.forelock(part, lift, curl);
        }
    }
    /// Comb the front away from the part. Guides start side by side, sweep
    /// together across the forehead and split into smaller tufts towards
    /// the ends. This avoids isolated, straight spikes hanging over an eye.
    fn forelock(&mut self, part: f32, lift: f32, wave: f32) {
        let count = if self.fine { 74 } else { 32 };
        for side in [-1., 1.] {
            for i in 0..count {
                let u = (i as f32 + 0.5 + 0.35 * self.stray()) / count as f32;
                let tuft = (u * 19. + side * 2.).sin();
                let fly = self.fine && i % 3 == 0;
                let fine = if fly { 1. } else { 0. };
                let root = (0.70 + 0.32 * u + 0.024 * tuft).sin();
                let start = (part / (root * 0.088)).asin() + side * (0.012 + 0.029 * self.chance());
                let full = if side > 0. { 1.31 } else { 1.09 };
                let end = side * (full - 0.36 * u + 0.063 * tuft + 0.041 * self.stray());
                let hem = 1.56 - 0.37 * u + 0.045 * tuft + 0.042 * self.stray() + fine * 0.038;
                let crest = lift * (0.86 + 0.25 * u + 0.10 * tuft + 0.065 * self.stray());
                let phase = side * 1.4 + 2.2 * u;
                let path: Vec<_> = (0..=10)
                    .map(|j| {
                        let t = j as f32 * 0.1;
                        let comb = t * (1.48 - 0.48 * t);
                        let bend = (t * PI).sin();
                        let phi =
                            root.asin() + (hem - root.asin()) * t * t + (0.25 * u + 0.045) * bend;
                        let angle = start + (end - start) * comb;
                        let (s, c) = angle.sin_cos();
                        let (r, h) = phi.sin_cos();
                        let p = self.surface(vec3(s * r, h, c * r));
                        let rise = crest
                            * (0.14 + 0.92 * smooth(0., 0.27, t) - 0.60 * smooth(0.51, 1., t));
                        p + self.out(p)
                            * (rise + wave * bend * (t * TAU + phase).cos() + 0.0007 * fine * bend)
                    })
                    .collect();
                let mut l = plain(&path);
                l.bud = 0.41;
                l.width = if fly {
                    0.00079
                } else if self.fine {
                    0.0033
                } else {
                    0.0058
                };
                l.flat = 0.34;
                l.tip = if fly { 0.03 } else { 0.15 };
                l.steps = if self.fine { 12 } else { 7 };
                l.sides = if fly { 3 } else { 4 };
                l.shade = 0.79 + 0.19 * self.chance();
                self.ribbon(&l, &path);
            }
        }
    }
    /// Tight coils close to the head.
    fn coils(&mut self, height: f32, r: f32, count: usize) {
        let roots = self.roots(count, |_| true);
        for q in roots {
            let n = self.out(q);
            let stray = vec3(self.stray(), self.stray(), self.stray()) * 0.55;
            let dir = n + stray;
            let flow = move |_: Vec3, _: f32| dir;
            let k = 0.8 + 0.4 * self.chance();
            let phase = self.chance() * TAU;
            let shade = 0.75 + 0.25 * self.chance();
            let edge = smooth(0., 0.02, scalp(q));
            self.grow(Lock {
                bud: 0.12,
                near: 0.45,
                root: q,
                start: dir,
                flow: &flow,
                length: height * k * (0.45 + 0.55 * edge) * 1.25,
                until: -1.,
                lift: [0., 0.],
                hug: 0.,
                width: 0.0039,
                flat: 0.86,
                curl: r * k,
                turns: 1.48 * k,
                phase,
                tip: 0.14,
                steps: 16,
                sides: 5,
                shade,
            });
        }
    }
    fn ringlets(&mut self, length: f32, r: f32, turns: f32, count: usize, until: f32) {
        let roots = self.roots(count, |_| true);
        for q in roots {
            let n = self.out(q);
            let stray = vec3(self.stray(), 0.5 * self.stray(), self.stray()) * 0.35;
            let side = if q.x > 0. { 1. } else { -1. };
            let front = smooth(0.03, 0.08, q.z) * smooth(0.04, 0.08, q.y);
            let flow = move |p: Vec3, t: f32| {
                let away = vec3(p.x, 0., p.z + 0.012).normalize_or(Vec3::X);
                let fall = vec3(0., -1.1 * smooth(0.1, 0.6, t), 0.);
                away * (0.75 - 0.4 * t) + fall + vec3(side * 0.7, 0., 0.) * front + stray
            };
            let k = 0.75 + 0.5 * self.chance();
            let phase = self.chance() * TAU;
            let shade = 0.75 + 0.25 * self.chance();
            let lift = 0.012 + 0.014 * self.chance();
            let edge = 0.45 + 0.55 * smooth(0., 0.03, scalp(q));
            self.grow(Lock {
                bud: 0.12,
                near: 0.1,
                root: q,
                start: n + stray,
                flow: &flow,
                length: length * k,
                until,
                lift: [0.003, lift * edge + 0.004],
                hug: 0.1,
                width: 0.0049,
                flat: 0.71,
                curl: r * edge,
                turns: turns * k,
                phase,
                tip: 0.17,
                steps: 28,
                sides: 4,
                shade,
            });
        }
    }
    /// Hair which hangs from a parting to a level cut.
    fn curtain(&mut self, hem: f32, lift: f32, curl: f32, turns: f32, fringe: bool) {
        if fringe {
            self.fringe();
        }
        let long = hem < -0.12;
        let part = if fringe {
            0.
        } else if long {
            0.023
        } else {
            0.013
        };
        self.parting(part, -0.28, lift);
        let roots = self.roots(420, |_| true);
        for q in roots {
            // Leave the hair above the forehead to the rows cut below.
            if fringe && q.z > 0.037 && q.x.abs() < 0.048 && q.y > 0.03 {
                continue;
            }
            let over = if q.x > part { 1. } else { -1. };
            let stray = vec3(self.stray(), self.stray(), self.stray()) * 0.058;
            let fan = (q.z * 58. + q.x * 27.).sin();
            let flow = move |p: Vec3, _: f32| {
                // Sweep away from the eyes. A bob turns inward below
                // the ear instead of ending in a row of vertical spikes.
                let k = smooth(0.045, 0.095, p.y);
                let face = smooth(0.015, 0.06, p.z);
                // Swept aside until it is clear of the eyes.
                let clear = smooth(0.066, 0.040, p.x * over) * face;
                let tuck = if long {
                    0.
                } else {
                    smooth(-0.021, -0.075, p.y)
                };
                let down = vec3(
                    over * (0.29 * face + 2.6 * clear - 0.32 * tuck
                        + 0.15 * fan * smooth(0.085, 0., p.y)),
                    -1.,
                    -0.76 * face + 0.27 * tuck,
                );
                down.lerp(vec3(over * 1.0, -0.12, -0.10 - 0.30 * face), k) + stray
            };
            let k = self.chance();
            let shade = 0.76 + 0.24 * self.chance();
            let phase = q.z * 30. + self.chance() * 0.64;
            let wisp = self.fine && k < 0.16;
            let up = lift * (0.72 + 0.76 * self.chance()) + if wisp { 0.003 } else { 0. };
            let end = if long {
                hem + 0.036 * smooth(-0.03, 0.072, q.z) + 0.048 * k * k + 0.014 * fan + 0.018 * over
                    - 0.012
            } else {
                hem - 0.011 * k + 0.004 * fan - 0.018 * smooth(-0.045, 0.06, q.z)
                    + 0.009 * smooth(0.072, -0.062, q.y)
            };
            self.grow(Lock {
                bud: 0.40,
                near: if long { 0.34 } else { 0.48 },
                root: q,
                start: flow(q, 0.) + (q - vec3(0., 0.01, -0.01)).normalize() * 0.68,
                flow: &flow,
                length: 0.18 - hem,
                until: end,
                lift: [up * 0.7, up + if hem > -0.12 { 0.002 } else { 0. }],
                hug: 0.45,
                width: if wisp {
                    0.00115 + 0.012 * k
                } else {
                    0.0055 + 0.0021 * k
                },
                flat: 0.38,
                curl: curl.max(if wisp { 0.0041 } else { 0.0021 }),
                turns: if turns > 0. { turns } else { 0.62 },
                phase,
                tip: if wisp { 0.013 } else { 0.023 + 0.11 * k * k },
                steps: if long { 23 } else { 14 },
                sides: 4,
                shade,
            });
        }
    }
    /// The fringe is combed forward from the crown in overlapping rows.
    /// Use a common cut line so individual wisps land among neighbours.
    fn fringe(&mut self) {
        if self.hat {
            return;
        }
        let count = if self.fine { 186 } else { 76 };
        for i in 0..count {
            let u = (i as f32 + 0.5 + 0.27 * self.stray()) / count as f32;
            let a = (u - 0.5) * 2.37;
            let side = smooth(0.40, 1.23, a.abs());
            let high = 0.38 + 0.31 * self.chance();
            let fine = self.fine && i % 3 == 0;
            let base = i % 3 == 1;
            let start = a * 0.52 - 0.18 + 0.036 * self.stray();
            let bunch = (a * 13.).sin();
            let reach = 1.260
                + 0.19 * side
                + 0.033 * bunch
                + 0.017 * self.stray()
                + if base {
                    -0.025
                } else if fine {
                    0.041
                } else {
                    0.
                };
            let wave = 0.032 * self.stray();
            let depth = 0.009
                + 0.0023 * bunch
                + 0.0015 * self.stray()
                + if base {
                    -0.0035
                } else if fine {
                    0.002
                } else {
                    0.
                };
            let path: Vec<_> = (0..=10)
                .map(|n| {
                    let t = n as f32 * 0.10;
                    let (r, y) = (high + (reach - high) * t).sin_cos();
                    let (x, z) = (start
                        + (a - start) * (t * (2. - t))
                        + (t * PI).sin() * (0.098 + wave)
                        + (t * t) * (0.013 * bunch - 0.078))
                        .sin_cos();
                    let p = self.surface(vec3(x * r, y, z * r));
                    let loft = depth * (0.19 + 0.81 * smooth(0., 0.42, t)) + 0.004 * (t * PI).sin();
                    p + self.out(p) * loft
                })
                .collect();
            let mut l = plain(&path);
            l.width = if base {
                if self.fine { 0.0051 } else { 0.0086 }
            } else if fine {
                0.00067
            } else if self.fine {
                0.0027
            } else {
                0.0045
            };
            l.bud = 0.41;
            l.flat = 0.36;
            l.tip = if base {
                0.61
            } else if fine {
                0.035
            } else {
                0.18
            };
            l.steps = if self.fine { 10 } else { 6 };
            l.sides = if fine { 3 } else { 4 };
            l.shade = 0.74 + 0.22 * self.chance();
            self.ribbon(&l, &path);
        }
    }
    /// Comb each side from the part all the way around the temple. The
    /// part is a root line rather than a row of crosswise locks. Narrow
    /// strands fan out from it and meet the same elastic behind each ear.
    fn comb_part(&mut self, side: f32, at: Vec3) {
        let high = self.s.hair == Hair::Twin;
        let fine = self.fine;
        let main = if fine { 65 } else { 31 };
        let border = if fine { 51 } else { 17 };
        let mid = vec3(0., 0.005, -0.012);
        let first = self.s.h.onto(0., forehead(0.) + 0.0018) - mid;
        let start = first.z.atan2(first.y);
        let steps = if fine { 17 } else { 10 };
        for k in 0..main + border {
            let fly = k >= main;
            let u = if fly {
                (k - main) as f32 / border as f32
            } else {
                (k as f32 + 0.41 * self.stray()) / main as f32
            };
            let a = start - (start + 0.93) * u.max(0.).powf(1.13);
            let (sn, cs) = a.sin_cos();
            let gap = 0.00032 + 0.00019 * (11. * a).sin() + 0.00016 * self.stray();
            let root = if fly {
                let x = side * (0.001 + 0.066 * u);
                self.s
                    .h
                    .onto(x, forehead(x) + 0.0015 + 0.00135 * self.stray())
            } else {
                self.surface(vec3(gap * side * 9., cs, sn))
            };
            // Each guide runs along the skull, never through its chord.
            let sweep = if fly { 0.017 * self.stray() + 0.007 } else { u };
            let f = root - mid;
            let b = f + vec3(
                side * if fly { 0.013 + 0.012 * u } else { 0.043 },
                if fly {
                    0.017 + 0.003 * (u * 15.).sin()
                } else {
                    0.019 + side * 0.002
                },
                -0.009 + 0.012 * sweep,
            );
            let c = if high {
                vec3(side * 0.092, 0.081 + 0.006 * sweep, 0.014 - 0.08 * sweep)
            } else {
                vec3(side * 0.126, 0.030 + 0.094 * sweep, 0.042 - 0.17 * sweep)
            };
            let pull = if high {
                at - mid
            } else {
                vec3(
                    side * (0.096 - 0.051 * sweep),
                    0.046 - 0.083 * sweep,
                    -0.041 - 0.091 * sweep,
                )
            };
            let phase = self.chance() * TAU;
            let lift = if fly {
                0.0049 + 0.0039 * self.chance()
            } else {
                0.0093 + 0.00057 * self.stray() + 0.00093 * (u * 21. + side).sin()
            };
            let mut path = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let t = t * (0.36 + 0.64 * t);
                let v = if high { t } else { t * (1.27 - 0.27 * t) };
                let a0 = f.lerp(b, v);
                let a1 = b.lerp(c, v);
                let a2 = c.lerp(pull, v);
                let dir = a0
                    .lerp(a1, v)
                    .lerp(a1.lerp(a2, v), v)
                    .lerp(at - mid, if high { 0. } else { smooth(0.51, 1., t) });
                let p = self.surface(dir.normalize_or(Vec3::Y));
                // A root rises steeply at the part. Elsewhere the same
                // volume rolls back from the fine baby hairs at the temples.
                let w = smooth(0., if fly { 0.115 } else { 0.058 }, t);
                let loft = (smooth(0., 0.08, u) * 0.58 + 0.42) * (1. - 0.52 * smooth(0.83, 1., u));
                let arch = if fly {
                    1. - 0.36 * smooth(0.18, 0.56, t)
                } else {
                    loft + (1. - loft) * smooth(0., 0.30, t)
                };
                let height =
                    (lift + 0.0004 * (phase + t * 10.).sin()) * w * arch - 0.00055 * (1. - w);
                let q = p + self.out(p) * height;
                path.push(q.lerp(at, smooth(0.88, 1., t)));
            }
            let mut l = plain(&path);
            l.width = if fly {
                0.00068 + 0.00091 * self.chance()
            } else {
                0.00235 + 0.00110 * self.chance()
            } * if fine { 1. } else { 1.82 };
            l.shade = 0.82 + 0.18 * self.chance();
            l.steps = if fly { steps * 2 / 3 } else { steps };
            l.sides = if fly { 3 } else { 4 };
            l.bud = 0.62;
            l.tip = 0.32;
            l.flat = if fly { 0.33 } else { 0.38 };
            self.ribbon(&l, &path);
        }
    }
    /// Drawn back over the head to one tie or two.
    fn tied(&mut self) {
        let hair = self.s.hair;
        let pair = matches!(hair, Hair::Braid | Hair::Twin);
        let comb = pair && !self.hat;
        let tie = |side: f32| match hair {
            Hair::Bun => vec3(0., 0.098, -0.082),
            Hair::Pony => vec3(0., 0.062, -0.108),
            Hair::Twin => vec3(side * 0.060, 0.092, -0.046),
            _ => vec3(side * 0.060, -0.040, -0.058),
        };
        let roots = self.roots(if comb { 340 } else { 420 }, |p| {
            !comb || p.z < -0.024 || p.y < 0.043 && (p.y > 0.029 || hair == Hair::Twin)
        });
        for q in roots {
            let side = if q.x > 0. { 1. } else { -1. };
            let end = tie(side);
            let flow = move |p: Vec3, _: f32| end - p;
            let reach = q.distance(end);
            let shade = 0.80 + 0.20 * self.chance();
            // Hair from the front lies over the hair it passes.
            let lift = (0.0070 + 0.0030 * self.chance()) * if comb { 0.68 } else { 1. };
            self.grow(Lock {
                bud: 0.14,
                near: 0.61,
                root: q,
                start: end - q,
                flow: &flow,
                length: reach * 1.08,
                until: -1.,
                lift: [0.0010, lift],
                hug: 1.,
                width: 0.0042 + 0.0042 * smooth(0., 0.015, scalp(q)),
                flat: 0.26,
                curl: 0.,
                turns: 0.,
                phase: 0.,
                tip: 0.35,
                steps: 9,
                sides: 5,
                shade,
            });
        }
        for side in if pair { vec![-1., 1.] } else { vec![1.] } {
            let at = tie(side);
            if comb {
                self.comb_part(side, at);
            }
            match hair {
                Hair::Bun => self.knot(at + vec3(0., 0.020, -0.012), 0.033),
                Hair::Pony => {
                    self.tail(at + vec3(0., 0.004, -0.006), vec3(0., 0.35, -1.), 0.24, 34)
                }
                Hair::Twin => self.puff(at + vec3(side * 0.016, 0.022, -0.006), 0.036),
                _ => self.plait(side, at),
            }
        }
    }
    /// Locks wound around each other into a ball.
    fn knot(&mut self, at: Vec3, r: f32) {
        for i in 0..20 {
            let a = i as f32 * 2.4;
            let axis = vec3(a.sin() * 0.75, 0.9, a.cos() * 0.75).normalize();
            let across = axis.any_orthonormal_vector();
            let span = 1.5 + 0.7 * self.chance();
            let path: Vec<Vec3> = (0..12)
                .map(|k| {
                    let t = k as f32 / 11.;
                    let turn = Quat::from_axis_angle(axis, a + t * span * PI);
                    at + turn * across * r * (0.90 + 0.10 * (t * PI).sin()) * vec3(1., 0.86, 1.)
                })
                .collect();
            let shade = 0.72 + 0.28 * self.chance();
            let mut l = plain(&path);
            l.width = 0.0125;
            l.flat = 0.45;
            l.tip = 0.4;
            l.shade = shade;
            l.steps = if self.fine { 12 } else { 6 };
            self.ribbon(&l, &path);
        }
    }
    fn tail(&mut self, at: Vec3, start: Vec3, length: f32, count: usize) {
        for i in 0..if self.fine { count } else { count / 2 } {
            let a = i as f32 * 2.4;
            let r = (i as f32 / count as f32).sqrt();
            let off = vec3(a.sin(), a.cos(), 0.) * r;
            let flow = move |_: Vec3, t: f32| {
                vec3(
                    off.x * 0.22,
                    -2.4 * smooth(0.05, 0.4, t),
                    off.y * 0.10 - 0.55 * smooth(0.35, 0., t),
                )
            };
            let k = 0.80 + 0.35 * self.chance();
            let shade = 0.74 + 0.26 * self.chance();
            let phase = self.chance();
            self.grow(Lock {
                bud: 0.12,
                near: 0.45,
                root: at + off * 0.010,
                start: start + off * 0.7,
                flow: &flow,
                length: length * k,
                until: -1.,
                lift: [0.004, 0.010],
                hug: 0.,
                width: 0.0115,
                flat: 0.42,
                curl: 0.003,
                turns: 0.8,
                phase,
                tip: 0.08,
                steps: 15,
                sides: 6,
                shade,
            });
        }
        self.tie(at, start.normalize(), 0.0135);
    }
    /// A small band where the hair is held.
    fn tie(&mut self, at: Vec3, along: Vec3, r: f32) {
        let across = along.any_orthonormal_vector();
        let path: Vec<Vec3> = (0..13)
            .map(|k| at + Quat::from_axis_angle(along, k as f32 / 12. * TAU) * across * r)
            .collect();
        let from = self.m.points.len();
        let mut l = plain(&path);
        l.width = 0.0040;
        l.flat = 0.8;
        l.tip = 1.;
        l.steps = 12;
        self.ribbon(&l, &path);
        for p in &mut self.m.points[from..] {
            p.paint = [255, 255, 255, super::TRIM];
        }
    }
    fn puff(&mut self, at: Vec3, r: f32) {
        let count = if self.fine { 118 } else { 53 };
        for i in 0..count {
            let y = 1. - 2. * (i as f32 + 0.5) / count as f32;
            let a = i as f32 * PI * (3. - 5f32.sqrt());
            let w = (1. - y * y).sqrt();
            let n = vec3(w * a.sin(), y, w * a.cos());
            let stray = vec3(self.stray(), self.stray(), self.stray()) * 0.4;
            let path: Vec<Vec3> = (0..6)
                .map(|k| {
                    let t = k as f32 / 5.;
                    at + n * r * (0.55 + 0.5 * t) + stray * r * 0.35 * t * t
                })
                .collect();
            let mut l = plain(&path);
            l.width = 0.0062;
            l.flat = 0.9;
            l.curl = 0.0042;
            l.turns = 1.3;
            l.phase = a;
            l.tip = 0.5;
            l.steps = if self.fine { 8 } else { 4 };
            l.shade = 0.75 + 0.25 * self.chance();
            self.ribbon(&l, &path);
        }
    }
    /// Three strands crossing over one another.
    fn plait(&mut self, side: f32, at: Vec3) {
        let middle: Vec<Vec3> = {
            let mut out = vec![at];
            let mut q = at;
            for i in 1..=22 {
                let t = i as f32 / 22.;
                q += vec3(
                    side * (0.35 - 0.25 * t),
                    -1.,
                    0.10 + 0.75 * smooth(0.1, 0.5, t),
                )
                .normalize()
                    * 0.0098;
                let gap = self.solid(q) - 0.0125;
                if gap < 0. {
                    q -= self.out(q) * gap;
                }
                out.push(q);
            }
            out
        };
        let last = middle.len() - 1;
        for k in 0..3 {
            let path: Vec<Vec3> = (0..=66)
                .map(|i| {
                    let u = i as f32 / 66. * last as f32;
                    let j = (u as usize).min(last - 1);
                    let c = middle[j].lerp(middle[j + 1], u - j as f32);
                    let out = self.out(c);
                    let along = (middle[j + 1] - middle[j]).normalize();
                    let across = along.cross(out).normalize_or(Vec3::X);
                    let a = i as f32 / 66. * 6.5 * TAU + k as f32 * TAU / 3.;
                    let thin = 1. - 0.35 * i as f32 / 66.;
                    c + (across * a.sin() * 0.0088 + out * (2. * a).sin() * 0.0042) * thin
                })
                .collect();
            let mut l = plain(&path);
            l.width = 0.0084;
            l.flat = 0.72;
            l.tip = 0.6;
            l.shade = 0.92;
            l.steps = if self.fine { 62 } else { 20 };
            self.ribbon(&l, &path);
        }
        let end = middle[last];
        let along = (end - middle[last - 1]).normalize();
        self.tie(end, along, 0.0072);
        for i in 0..7 {
            let a = i as f32 * 2.4;
            let off = vec3(a.sin(), 0., a.cos()) * 0.004;
            let path: Vec<Vec3> = (0..5)
                .map(|k| end + off * (1. + 0.4 * k as f32) + along * 0.0085 * k as f32)
                .collect();
            let mut l = plain(&path);
            l.width = 0.0058;
            l.steps = 5;
            self.ribbon(&l, &path);
        }
    }
    fn locks(&mut self) {
        let roots = self.roots(150, |_| true);
        for q in roots {
            let part = 0.012;
            let over = if q.x > part { 1. } else { -1. };
            let stray = vec3(self.stray(), 0., self.stray()) * 0.12;
            let flow = move |p: Vec3, _: f32| {
                let k = smooth(0.05, 0.095, p.y);
                let face = smooth(0.0, 0.06, p.z);
                vec3(over * 0.35 * face, -1., -0.7 * face)
                    .lerp(vec3(over, -0.15, -0.35 - 0.2 * face), k)
                    + stray
            };
            let k = self.chance();
            let shade = 0.78 + 0.22 * self.chance();
            let phase = self.chance() * TAU;
            self.grow(Lock {
                bud: 0.60,
                near: 0.45,
                root: q,
                start: flow(q, 0.) + (q - vec3(0., 0.01, -0.01)).normalize() * 0.8,
                flow: &flow,
                length: 0.30,
                until: -0.150 - 0.05 * k,
                lift: [0.007, 0.010 + 0.004 * k],
                hug: 0.3,
                width: 0.0062,
                flat: 0.95,
                curl: 0.0011,
                turns: 9.,
                phase,
                tip: 0.62,
                steps: 26,
                sides: 6,
                shade,
            });
        }
    }
}
fn still(_: Vec3, _: f32) -> Vec3 {
    Vec3::ZERO
}
/// A lock along a path which is already known.
fn plain(path: &[Vec3]) -> Lock<'static> {
    Lock {
        root: path[0],
        start: Vec3::Y,
        flow: &still,
        length: 0.,
        until: -1.,
        lift: [0.; 2],
        hug: 0.,
        width: 0.01,
        flat: 0.5,
        curl: 0.,
        turns: 0.,
        phase: 0.,
        bud: 0.55,
        tip: 0.12,
        near: 0.,
        steps: 12,
        sides: 6,
        shade: 0.9,
    }
}
