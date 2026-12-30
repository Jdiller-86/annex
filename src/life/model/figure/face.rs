//! The parts of a face which open and close: lids with their lashes, lips,
//! teeth and tongue. Their rows follow the edges of the eye and the mouth, so
//! the edges stay clean however far they move.
use super::{
    EYES, LASH, MOUTH, Mesh, Point, SKIN,
    field::{Field, smooth},
    head::Head,
    rig,
};
use glam::{Vec3, vec3};

pub struct Sitter<'a> {
    pub head: &'a Head,
    /// Middle of the face and its scale in the resting body.
    pub at: Vec3,
    pub scale: f32,
    pub open: &'a Field<'a>,
    pub skin: Vec3,
    pub fine: bool,
}
/// The traced face leaves room for the lids and lips.
pub fn hole(h: &Head, q: Vec3) -> bool {
    if q.z < 0.03 {
        return false;
    }
    let x = q.x.abs();
    let (a, b) = eye_rim(h);
    let e =
        ((x - h.eye.x) / (a - 0.0028)).powi(2) + ((q.y - h.eye.y - 0.0015) / (b - 0.0028)).powi(2);
    let m = h.mouth;
    let (wide, tall) = mouth_rim(h);
    e < 1. || (x < wide - 0.0026 && (q.y - m.line(q.x)).abs() < tall - 0.0026)
}
fn eye_rim(h: &Head) -> (f32, f32) {
    (h.lids.half + 0.0072, h.lids.up + 0.0098)
}
fn mouth_rim(h: &Head) -> (f32, f32) {
    let m = h.mouth;
    (m.half * 1.24, m.upper.max(m.lower) + 0.0060)
}

struct Sheet {
    /// Position, direction, light and colour of each corner.
    points: Vec<(Vec3, Vec3, f32, Vec3)>,
    cols: usize,
    kind: u8,
    /// Points of the mouth below this height ride on the jaw.
    jaw: f32,
}
impl Sheet {
    fn new(cols: usize, kind: u8) -> Self {
        Self {
            points: vec![],
            cols,
            kind,
            jaw: f32::NEG_INFINITY,
        }
    }
    fn add(&mut self, m: &mut Mesh, s: &Sitter<'_>, looped: bool) {
        let base = m.points.len() as u32;
        for &(q, n, light, color) in &self.points {
            let [x, y, z] = (n * 32767.).round().to_array().map(|v| v as i16);
            let [r, g, b] = (color * 255.).round().to_array().map(|v| v as u8);
            m.points.push(Point {
                at: (s.at + q * s.scale).to_array(),
                normal: [x, y, z, (light.clamp(0.02, 1.) * 32767.) as i16],
                paint: [r, g, b, self.kind],
                uv: [if q.y < self.jaw { i16::MAX } else { 0 }, 0],
                bones: [rig::HEAD as u8, 0, 0, 0],
                weights: [255, 0, 0, 0],
            });
        }
        let rows = self.points.len() / self.cols;
        for j in 0..rows - 1 {
            for i in 0..if looped { self.cols } else { self.cols - 1 } {
                let k = (i + 1) % self.cols;
                let (a, b) = (j * self.cols + i, j * self.cols + k);
                let (c, d) = (a + self.cols, b + self.cols);
                for t in [[a, b, d], [a, d, c]] {
                    let [p, q, r] = t.map(|i| self.points[i].0);
                    let side = (q - p).cross(r - p);
                    if side.length_squared() < 1e-16 {
                        continue;
                    }
                    let n = t.iter().map(|&i| self.points[i].1).sum::<Vec3>();
                    let [x, y, z] = t.map(|i| base + i as u32);
                    m.indices.extend(if side.dot(n) > 0. {
                        [x, y, z]
                    } else {
                        [x, z, y]
                    });
                }
            }
        }
    }
}
impl Sitter<'_> {
    fn light(&self, q: Vec3, n: Vec3) -> f32 {
        let p = self.at + q * self.scale;
        let mut light = 1.;
        for (d, k) in [(0.012, 0.32), (0.035, 0.3), (0.085, 0.26)] {
            light -= k * (1. - ((self.open)(p + n * d) / d).clamp(0., 1.));
        }
        light.max(0.).powf(0.42)
    }
    fn slope(&self, q: Vec3) -> Vec3 {
        const E: f32 = 0.0007;
        let f = |v: Vec3| self.head.at(v);
        vec3(
            f(q + Vec3::X * E) - f(q - Vec3::X * E),
            f(q + Vec3::Y * E) - f(q - Vec3::Y * E),
            f(q + Vec3::Z * E) - f(q - Vec3::Z * E),
        )
        .normalize_or(Vec3::Z)
    }
    pub fn model(&self, m: &mut Mesh) {
        for side in [-1., 1.] {
            self.ball(m, side);
            self.lids(m, side);
        }
        self.lips(m);
        self.teeth(m);
    }
    fn ball(&self, m: &mut Mesh, side: f32) {
        let h = self.head;
        let rows = if self.fine { 10 } else { 5 };
        let cols = rows * 2;
        let mut sheet = Sheet::new(cols, EYES);
        for j in 0..=rows {
            for i in 0..cols {
                // The pole looks forwards, where the iris is.
                let a = j as f32 / rows as f32 * 1.45;
                let b = i as f32 / cols as f32 * std::f32::consts::TAU;
                let n = vec3(a.sin() * b.cos(), a.sin() * b.sin(), a.cos());
                let at = vec3(h.eye.x * side, h.eye.y, h.eye.z);
                sheet.points.push((at + n * h.ball, n, 0.93, Vec3::ONE));
            }
        }
        sheet.add(m, self, true);
    }
    fn lids(&self, m: &mut Mesh, side: f32) {
        let h = self.head;
        let l = h.lids;
        let cols = if self.fine { 44 } else { 20 };
        let steps: &[f32] = if self.fine {
            &[0.05, 0.12, 0.2, 0.28, 0.36, 0.45, 0.56, 0.7, 0.85, 1.]
        } else {
            &[0.16, 0.34, 0.6, 1.]
        };
        let (wide, tall) = eye_rim(h);
        let onto = |x: f32, y: f32, r: f32| {
            let z = (r * r - x * x - y * y).max(0.).sqrt();
            vec3(h.eye.x + x, h.eye.y + y, h.eye.z + z)
        };
        // Around the opening from the nose, over the top.
        let rim = |i: usize| {
            let a = i as f32 / cols as f32 * std::f32::consts::TAU;
            let x = -a.cos() * l.half;
            let (up, low) = l.edges(x);
            (a, x, if a < std::f32::consts::PI { up } else { low })
        };
        let mut sheet = Sheet::new(cols, SKIN);
        let r = h.ball;
        // Behind the edge, the edge itself and its outer corner.
        for (out, lift) in [(-0.0012, 0.0001), (0.0, 0.0004), (0.0007, 0.0016)] {
            for i in 0..cols {
                let (a, x, y) = rim(i);
                let away = vec3(-a.cos(), a.sin(), 0.) * out;
                let q = onto(x + away.x, y + away.y, r + lift);
                let ball = (q - h.eye).normalize();
                let n = if out > 0. {
                    (ball + vec3(a.cos(), -a.sin(), 0.) * 0.35).normalize()
                } else {
                    (vec3(a.cos(), -a.sin(), 0.) * 1. + ball * 0.5).normalize()
                };
                // The lower rim catches a sliver of reflected light from the
                // cheek. Both lids are translucent against the eye.
                let lower = smooth(0.1, -0.45, a.sin());
                sheet.points.push((q, n, 0.80 + 0.11 * lower, self.skin));
            }
        }
        for &t in steps {
            for i in 0..cols {
                let (a, x, y) = rim(i);
                let from = vec3(x - a.cos() * 0.0007, y + a.sin() * 0.0007, 0.);
                let to = vec3(-a.cos() * wide, 0.0015 + a.sin() * tall, 0.);
                let p = from.lerp(to, t);
                let q = h.onto(h.eye.x + p.x, h.eye.y + p.y);
                let n = self.slope(q);
                let scatter = (0.27 + 0.12 * h.face.young) * (1. - smooth(0.28, 1., t));
                sheet
                    .points
                    .push((q, n, scatter + (1. - scatter) * self.light(q, n), self.skin));
            }
        }
        for p in &mut sheet.points {
            p.0.x *= side;
            p.1.x *= side;
        }
        sheet.add(m, self, true);
        if !self.fine {
            return;
        }
        // Lashes: a dark fringe from the upper edge, longest at the outside.
        let long = 0.0039 - 0.00094 * h.face.frame - 0.0013 * h.face.young;
        let count = 46;
        for i in 0..count {
            // A few lashes spring together at the roots. Vary the spacing and
            // fan within each group so they don't read as a picket fence.
            let group = (i % 3) as f32 - 1.;
            let t = -0.84 + 1.8 * (i as f32 + 0.5 - 0.25 * group) / count as f32;
            let x = t * l.half;
            let stagger = ((i * 11 % 17) as f32 - 8.) / 8.;
            let len = long * (0.44 + 0.56 * smooth(-0.9, 0.7, t) + 0.17 * stagger);
            let lean = 0.45 * t + 0.14 + 0.10 * stagger + 0.052 * group;
            let dir = vec3(lean, 0.27 + 0.09 * stagger, 1.0).normalize();
            let root = onto(x, l.edges(x).0 + 0.0004, r + 0.0012);
            let mid = root + dir * len * 0.55;
            let tip = root + (dir + vec3(0., 0.55, -0.25)).normalize() * len;
            let mut hair = Sheet::new(2, LASH);
            let w = (0.000155 + 0.000043 * stagger) * (1. - 0.23 * h.face.young);
            let n = vec3(0., 0.4, 1.).normalize();
            for (p, w) in [(root, w), (mid, w * 0.75), (tip, w * 0.1)] {
                for s in [-1., 1.] {
                    let mut q = p + Vec3::X * (s * w);
                    q.x *= side;
                    hair.points.push((q, n, 0.71, vec3(0.135, 0.098, 0.07)));
                }
            }
            hair.add(m, self, false);
            // Seen from behind as well.
            for p in &mut hair.points {
                p.1 = -p.1;
            }
            hair.add(m, self, false);
        }
    }
    fn lips(&self, m: &mut Mesh) {
        let h = self.head;
        let mouth = h.mouth;
        let cols = if self.fine { 41 } else { 15 };
        let (wide, tall) = mouth_rim(h);
        let rows: &[f32] = if self.fine {
            &[
                1., 0.82, 0.66, 0.54, 0.44, 0.35, 0.27, 0.19, 0.12, 0.06, 0.02,
            ]
        } else {
            &[1., 0.62, 0.36, 0.16, 0.03]
        };
        let mut back_edges = [0u32; 2];
        for (lip, s) in [1., -1.].into_iter().enumerate() {
            let mut sheet = Sheet::new(cols, SKIN);
            let column = |i: usize| {
                let t = i as f32 / (cols - 1) as f32 * 2. - 1.;
                // Closer together at the corners of the mouth.
                let t = t + 0.07 * (t * std::f32::consts::TAU).sin() * 1.0;
                t * wide
            };
            for &v in rows {
                for i in 0..cols {
                    let x = column(i);
                    let y = mouth.line(x) + s * tall * v;
                    let q = h.onto(x, y);
                    let n = self.slope(q);
                    sheet.points.push((q, n, self.light(q, n), self.skin));
                }
            }
            // Over the edge and behind the teeth line.
            for (back, up) in [
                (0.0009, 0.00001),
                (0.0033, 0.00006),
                (0.0062, 0.0040),
                (0.0130, 0.0075),
                (0.0260, 0.0040),
            ] {
                for i in 0..cols {
                    let x = column(i);
                    let u = (x / mouth.half).abs().min(1.);
                    let part = (1. - u * u).sqrt();
                    let edge = h.onto(x, mouth.line(x) + s * 0.0002);
                    // Keep the folds behind the cheek at the corners too.
                    // A smile stretches them past the last tooth. Pulling
                    // them back to the outside edge there leaves a slit.
                    let inner = x * (1. - 0.11 * back / 0.026);
                    let turn = 0.5 + 0.5 * part;
                    // Classify the inner surface against the seam at its
                    // own x coordinate when the jaw opens.
                    let q = vec3(
                        inner,
                        mouth.line(inner) + s * (0.00004 + up * turn),
                        edge.z - back * turn - 0.0002,
                    );
                    let outer = self.slope(edge);
                    let n = outer.lerp(vec3(0., -s, 0.35), part.min(0.98)).normalize();
                    let light = self.light(edge, outer);
                    let light =
                        light + (0.62 - 34. * back - light) * part.max(smooth(0., 0.010, back));
                    let deep = smooth(0.005, 0.010, back);
                    let color = self.skin.lerp(vec3(0.42, 0.16, 0.16), deep);
                    sheet.points.push((q, n, light, color));
                }
            }
            let start = m.indices.len();
            sheet.add(m, self, false);
            // The lining rolls onto the palate. In a broad smile parts
            // of that fold can face the camera from either side.
            for k in (start..m.indices.len()).step_by(3) {
                m.indices
                    .extend([m.indices[k], m.indices[k + 2], m.indices[k + 1]]);
            }
            back_edges[lip] = m.points.len() as u32 - cols as u32;
        }
        // Close the mouth with the very same animated vertices as both
        // inner lips. The tongue and teeth can move independently. Folded
        // corners stay closed even when a raised lip reverses a triangle.
        for col in 0..cols as u32 - 1 {
            let [a, b] = back_edges.map(|edge| edge + col);
            m.indices
                .extend([a, b, b + 1, a, b + 1, a + 1, a, b + 1, b, a, a + 1, b + 1]);
        }
    }
    fn teeth(&self, m: &mut Mesh) {
        let h = self.head;
        let mouth = h.mouth;
        let front = h.onto(0., mouth.line(0.) + 0.0002).z - 0.0080;
        let arc = |a: f32, r: f32| {
            vec3(
                0.0212 * r * a.sin(),
                0.,
                front - 0.021 * (1. - a.cos()) - 0.0212 * (1. - r),
            )
        };
        let cols = if self.fine { 65 } else { 17 };
        for s in [1., -1.] {
            let mut sheet = Sheet::new(cols, MOUTH);
            if s < 0. {
                sheet.jaw = f32::INFINITY;
            }
            // The upper teeth hang below the edge of the lip, so they show as
            // soon as it parts, and the lower ones stand just behind them.
            let hang = if s > 0. { 0.0027 } else { -0.0012 };
            let rows: &[(f32, f32)] = &[
                (0.0006 - hang, 0.97),
                (0.0010 - hang, 1.),
                (0.0066, 0.985),
                (0.0080, 1.0),
                (0.0120, 0.96),
            ];
            for (j, &(y, r)) in rows.iter().enumerate() {
                for i in 0..cols {
                    // Start at the seam between the two central incisors.
                    // Each crown rounds into its neighbour, with shorter,
                    // narrower lateral incisors and a hint of a canine.
                    let t = (i as f32 / (cols - 1) as f32 * 2. - 1.) * 4.;
                    let phase = t.rem_euclid(1.);
                    let valley = (2. * phase - 1.).abs();
                    let gap = smooth(0.60, 1., valley);
                    let a = 0.32 * t + 0.077 * t.clamp(-1., 1.);
                    let crown = smooth(0.85, 1.28, t.abs()) - 0.46 * smooth(1.88, 2.42, t.abs());
                    let short = 0.00083 * crown + 0.00040 * gap + 0.00025 * valley * valley;
                    let relief = if j < 3 {
                        0.020 * gap + 0.019 * valley * valley
                    } else {
                        0.
                    };
                    let mut q = arc(a, (r - relief) * if s < 0. { 0.93 } else { 1. });
                    q.y = mouth.line(0.)
                        + s * (y
                            + if j < 2 { short } else { 0. }
                            + if s < 0. { 0.0006 } else { 0. });
                    let normal = a + (phase - 0.5) * 0.48 * (1. - gap);
                    let n = vec3(
                        normal.sin(),
                        if j == 0 { -0.46 * s } else { 0. },
                        normal.cos(),
                    )
                    .normalize();
                    let gum = vec3(0.72, 0.36, 0.35);
                    let color = if j >= 3 {
                        gum
                    } else {
                        vec3(0.91, 0.875, 0.813) * (1. - 0.20 * gap - 0.07 * valley * valley)
                    };
                    sheet.points.push((q, n, 1. - 0.35 * a.abs(), color));
                }
            }
            sheet.add(m, self, false);
        }
        // Tongue, and the dark behind everything.
        let mut egg = |at: Vec3, size: Vec3, color: Vec3, inside: bool| {
            let (rows, cols) = if self.fine { (8, 14) } else { (4, 8) };
            let mut sheet = Sheet::new(cols, MOUTH);
            sheet.jaw = if inside { at.y } else { f32::INFINITY };
            for j in 0..=rows {
                for i in 0..cols {
                    let (a, b) = (
                        j as f32 / rows as f32 * if inside { 1.75 } else { std::f32::consts::PI },
                        i as f32 / cols as f32 * std::f32::consts::TAU,
                    );
                    let mut n = vec3(a.sin() * b.cos(), a.sin() * b.sin(), a.cos());
                    if inside {
                        n.z = -n.z;
                    }
                    let q = at + n * size;
                    let n = (n / size).normalize() * if inside { -1. } else { 1. };
                    sheet
                        .points
                        .push((q, n, if inside { 0.42 } else { 0.62 }, color));
                }
            }
            sheet.add(m, self, true);
        };
        let y = mouth.line(0.);
        egg(
            vec3(0., y - 0.0062, front - 0.0125),
            vec3(0.0150, 0.0052, 0.0135),
            vec3(0.74, 0.38, 0.37),
            false,
        );
        egg(
            vec3(0., y - 0.0005, front - 0.0110),
            vec3(0.0262, 0.0200, 0.026),
            vec3(0.36, 0.13, 0.13),
            true,
        );
    }
}
