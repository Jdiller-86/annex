//! A tapered branching skeleton with small, independently oriented leaf clusters.
//! The normal channel carries a length-four vector on wood, UVs on leaves.
use super::*;

impl Geometry {
    fn branch(&mut self, a: Vec3, b: Vec3, radius: f32, tip: f32, count: u32) {
        let axis = (b - a).normalize();
        let r = axis.any_orthonormal_vector();
        let s = r.cross(axis);
        let normal = |i: u32| {
            let angle = i as f32 * TAU / count as f32;
            r * angle.cos() + s * angle.sin()
        };
        for i in 0..count {
            let u = normal(i);
            let v = normal(i + 1);
            let (p, q, r, s) = (a + u * radius, a + v * radius, b + u * tip, b + v * tip);
            let (m, n) = (4. * u, 4. * v);
            self.tri([p, q, r], [m, n, m]);
            self.tri([r, q, s], [m, n, n]);
        }
    }

    fn tuft(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32) {
        let start = self.vertices.len() as u32;
        for (s, t) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let p = o + u * (s - 0.5) + v * (t - 0.5);
            self.vertices.push(Vertex {
                position: p.to_array(),
                normal: [s, t, shade],
            });
        }
        for i in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
            self.indices.push(start + i);
        }
    }

    pub(super) fn tree(&mut self, pine: bool) {
        let up = Vec3::Y;
        let lean = if pine { 0.008 } else { 0.035 };
        let trunk = |t: f32| up * t + Vec3::X * lean * t;
        self.branch(trunk(-0.05), trunk(0.38), 0.026, 0.016, 8);
        self.branch(trunk(0.38), trunk(0.95), 0.016, 0.0024, 6);
        let count = if pine { 50 } else { 21 };
        for k in 0..count {
            let rnd = |i: u32| random(1063 + 124 * k + i);
            let t = (k as f32 + 0.5) / count as f32;
            let a = k as f32 * 2.39996 + 0.47 * rnd(0);
            let u = vec3(a.cos(), 0., a.sin());
            let v = vec3(-a.sin(), 0., a.cos());
            if pine {
                let from = trunk(0.21 + 0.77 * t);
                let length = (0.42 - 0.39 * t) * (0.79 + 0.31 * rnd(1));
                let to = from + u * length - up * (0.09 * (1. - t));
                self.branch(from, to, 0.005, 0.0008, 3);
                for j in 0..4 {
                    let f = (j as f32 + 0.49) / 4.;
                    let w = (0.33 + 0.16 * rnd(j + 3)) * (1. - t * 0.76) * (1. - f * 0.4);
                    let mid = from.lerp(to, f);
                    self.tuft(
                        mid,
                        v * w * 1.18,
                        (u - up * 0.39) * w,
                        0.78 + 0.26 * rnd(j + 12),
                    );
                    self.tuft(
                        mid + up * 0.012,
                        (u - up * 0.34) * w * 1.41,
                        (up * 0.47 + v * (rnd(j + 23) - 0.5)) * w,
                        0.94 + 0.16 * rnd(j + 35),
                    );
                }
            } else {
                let from = trunk(0.21 + 0.52 * t);
                let to = from
                    + u * (0.278 - 0.19 * t * t) * (0.77 + 0.31 * rnd(1))
                    + up * (0.239 + 0.066 * rnd(2) - 0.065 * t);
                let elbow = from.lerp(to, 0.58) - up * 0.039;
                let r = 0.011 * (1. - t * 0.62);
                self.branch(from, elbow, r, 0.71 * r, 5);
                for j in 0..5 {
                    let rand = |s: u32| rnd(3 + j * 13 + s);
                    let twig = to
                        + v * (rand(0) - 0.5) * 0.204
                        + u * (rand(1) - 0.5) * 0.126
                        + up * (rand(2) - 0.5) * 0.122;
                    self.branch(elbow, twig, r * 0.45, r * 0.09, 3);
                    let diameter = 0.203 + 0.133 * rand(3);
                    let shade = 0.81 + 0.25 * rand(4);
                    for m in 0..3 {
                        let theta = TAU * (rand(5) + m as f32 / 3.);
                        let x = (u * theta.cos() + v * theta.sin()) * diameter;
                        let side = u * theta.sin() - v * theta.cos();
                        let b = rand(6 + m) * 1.9 - 0.55;
                        let y = (up * b.cos() + side * b.sin()) * diameter * 0.84;
                        self.tuft(twig + side * diameter * 0.119, x, y, shade);
                    }
                }
            }
        }
    }
}

impl Geometry {
    pub(super) fn outcrop(&mut self) {
        let p = |k: u32, t: u32| {
            let a = (k % 8) as f32 * TAU / 8. + t as f32 * 0.21;
            let r = (0.9 + 0.27 * random((k % 8) * 87 + 341 * t)) * [0.39, 0.52, 0.33][t as usize];
            vec3(
                r * a.cos(),
                [0., 0.42, 0.85][t as usize] + 0.19 * random((k % 8) * 79 + t * 611),
                r * a.sin(),
            )
        };
        for k in 0..8 {
            let mid = Vec3::Y * 0.45;
            for t in [0, 1] {
                let a = p(k, t);
                let b = p(k + 1, t);
                let c = p(k, t + 1);
                let d = p(k + 1, t + 1);
                self.face(&[a, b, c], a - mid);
                self.face(&[b, d, c], d - mid);
            }
            self.face(&[p(k, 2), p(k + 1, 2), vec3(-0.09, 1., 0.)], Vec3::Y);
            self.face(&[p(k, 0), p(k + 1, 0), vec3(0., -0.26, 0.)], -Vec3::Y);
        }
    }
    pub(super) fn scrub(&mut self) {
        for i in 0..10 {
            let angle = 2.39996 * i as f32;
            let a = vec3(angle.sin(), 0., angle.cos());
            let b = a.cross(Vec3::Y);
            let r = 0.16 + 0.14 * random(29 * i);
            let o = a * r + Vec3::Y * (0.34 + random(17 * i) * 0.39);
            self.tuft(
                o,
                b * 0.65,
                (Vec3::Y * 0.73 + a * 0.24) * 0.88,
                0.79 + random(122 + i) * 0.24,
            );
            self.tuft(
                o - Vec3::Y * 0.14,
                b * 0.71,
                a * 0.67,
                0.74 + random(781 + i) * 0.33,
            );
        }
    }
    pub(super) fn crop_row(&mut self) {
        // A metre and a half of planted width, repeated along each bed.
        for i in 0..216u32 {
            let rand = |k| random(i * 2221 + k);
            let theta = rand(120) * TAU;
            let along = vec3(theta.cos(), 0., theta.sin());
            let across = along.cross(Vec3::Y);
            let scale = vec3(0.631, 1., 0.024);
            let p = vec3(rand(2) - 0.5, -0.06, (i as f32 + rand(95)) / 216. - 0.5);
            let w = across * scale * (0.023 + 0.023 * rand(3));
            let h = 0.67 + 0.37 * rand(8);
            let joint = p + along * scale * 0.043 + Vec3::Y * (h * 0.63);
            let tip = joint + along * scale * 0.066 + Vec3::Y * (h * 0.37);
            let bud = p.lerp(joint, 0.48);
            let leaf = bud - along * scale * (0.18 + 0.093 * rand(43)) + Vec3::Y * (h * 0.29);
            let mid = bud.lerp(leaf, 0.53) + Vec3::Y * 0.095;
            for sign in [-1., 1.] {
                let normal = ((along * sign + Vec3::Y * 0.64) / scale).normalize();
                self.tri([p - w * 0.53, p + w * 0.53, joint - w], [normal; 3]);
                self.tri([joint - w, p + w * 0.53, joint + w], [normal; 3]);
                self.tri([joint + w, joint - w, tip], [normal; 3]);
                self.tri([bud - w * 0.57, bud + w * 0.57, mid - w], [normal; 3]);
                self.tri([mid - w, bud + w * 0.57, mid + w], [normal; 3]);
                self.tri([mid + w, mid - w, leaf], [normal; 3]);
            }
        }
    }

    pub(super) fn grass(&mut self) {
        for i in 0u32..28 {
            let rand = |k| random(i * 1597 + k);
            let dir = |a: f32| vec3(a.cos(), 0., a.sin());
            let along = dir(rand(131) * TAU);
            let across = along.cross(Vec3::Y);
            let p = dir(rand(67) * TAU) * (0.51 * rand(38).sqrt()) - Vec3::Y * 0.04;
            let w = across * (0.0068 + rand(134) * 0.014);
            let tip = p + along * (0.06 + rand(45) * 0.22) + Vec3::Y * (0.47 + rand(14) * 0.65);
            let joint = p.lerp(tip, 0.59) - along * 0.038;
            for sign in [1., -1.] {
                let normal = (along * sign + Vec3::Y * 0.24).normalize();
                self.tri([p - w, p + w, joint - w * 0.63], [normal; 3]);
                self.tri([joint - w * 0.63, p + w, joint + w * 0.63], [normal; 3]);
                self.tri([joint + w * 0.63, joint - w * 0.63, tip], [normal; 3]);
            }
        }
    }
}
