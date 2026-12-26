//! Tapered wood and double-sided leaf sprays. The normal channel carries
//! a long vector on wood and texture coordinates plus shade on foliage.
use super::*;
use crate::foliage::TreeBuilder;

impl TreeBuilder for Geometry {
    fn branch(&mut self, a: Vec3, b: Vec3, radius: f32, tip: f32, sides: u32) {
        // Use horizontal rings through trunk bends so adjacent segments
        // meet exactly. A little overlap keeps the twig joints closed.
        let (axis, a, b) = if sides == Self::TRUNK_SIDES {
            (Vec3::Y, a, b)
        } else {
            let axis = (b - a).normalize();
            (axis, a - axis * radius * 0.46, b + axis * tip * 0.65)
        };
        let r = axis.any_orthonormal_vector();
        let s = axis.cross(r);
        let start = self.vertices.len() as u32;
        for i in 0..sides {
            let angle = i as f32 * TAU / sides as f32;
            let n = r * angle.cos() + s * angle.sin();
            let spread = if sides == Self::TRUNK_SIDES {
                0.88 + 0.29 * random(531 + i)
            } else {
                1.
            };
            for p in [a + n * radius * spread, b + n * tip * spread] {
                // Even halfway across a three-sided twig the interpolated
                // normal must stay above the shader's squared cutoff of 5.
                self.vertices.push(Vertex {
                    position: p.to_array(),
                    normal: (5. * n).to_array(),
                });
            }
            let p = start + 2 * i;
            let q = start + 2 * ((i + 1) % sides);
            self.indices.extend([p, q, p + 1, p + 1, q, q + 1]);
        }
    }

    fn spray(&mut self, o: Vec3, u: Vec3, v: Vec3, shade: f32, tapered: bool) {
        let start = self.vertices.len() as u32;
        for (s, t) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let p = o + u * (s - 0.5) + v * (t - 0.5);
            // The shader addresses the overhead tile. Step one tile back
            // for a fir spray to reuse the taper of the front projection.
            let y = if tapered { -0.86 + t * 0.86 } else { t };
            self.vertices.push(Vertex {
                position: p.to_array(),
                normal: [s, y, shade * (0.9 + 0.2 * t)],
            });
        }
        for i in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
            self.indices.push(start + i);
        }
    }
}

impl Geometry {
    pub(super) fn tree(&mut self, pine: bool) {
        self.grow(pine);
    }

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
        // Smaller leaning shoots at the perimeter keep the undergrowth
        // grounded, with a broken outline instead of stacked horizontal cards.
        for i in 0u32..10 {
            let r = |k| random(1763 + i * 41 + k);
            let angle = i as f32 * 2.39996 + 0.68 * r(0);
            let dir = vec3(angle.sin(), 0., angle.cos());
            let side = dir.cross(Vec3::Y);
            let spread = 0.12 + 0.24 * r(1);
            let height = 1.04 - spread * 1.49 + 0.21 * r(2);
            let o = dir * (spread * 0.79) + Vec3::Y * (height * 0.49);
            let stem = Vec3::Y * height + dir * (spread * 1.17);
            let width = 0.46 + 0.23 * r(3);
            self.spray(o, side * width, stem, 0.79 + 0.26 * r(4), false);
            self.spray(
                o + Vec3::Y * (height * 0.13),
                (dir - Vec3::Y * 0.35) * width,
                (stem + side * (r(5) - 0.5)) * 0.71,
                0.89 + 0.23 * r(6),
                false,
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
        // Offset tufts with a tall centre and shorter, spreading blades.
        // Reuse the joint vertices on each face of a blade.
        let up = Vec3::Y;
        for i in 0u32..8 {
            let r = |k| random(754 + i * 1597 + k);
            let phase = i as f32 * 2.39996 + r(1) * 0.73;
            let radius = 0.49 * ((i as f32 + r(2)) / 8.).sqrt();
            let base = vec3(phase.cos() * radius, -0.04, phase.sin() * radius);
            let height = 0.76 + 0.35 * r(3);
            for j in 0u32..3 {
                let rand = |k| r(6 + 29 * j + k);
                let angle = phase + TAU * r(4) + j as f32 * 2.16 + 0.65 * rand(0);
                let along = vec3(angle.cos(), 0., angle.sin());
                let p = base + along * (0.025 + rand(1) * 0.054);
                let w = along.cross(up) * (0.0081 + rand(2) * 0.015);
                let spread = 0.063 + j as f32 * 0.089 + rand(3) * 0.113;
                let h = height * (1.11 - 0.137 * j as f32 - rand(4) * 0.17);
                let tip = p + along * spread + up * h;
                let joint = p.lerp(tip, 0.62) - along * (0.24 * spread);
                for sign in [1., -1.] {
                    let start = self.vertices.len() as u32;
                    let normal = (up * 0.24 - along * sign).normalize().to_array();
                    let w = w * sign;
                    for q in [p - w, p + w, joint - w * 0.63, joint + w * 0.63, tip] {
                        self.vertices.push(Vertex {
                            position: q.to_array(),
                            normal,
                        });
                    }
                    self.indices
                        .extend([0, 1, 2, 2, 1, 3, 2, 3, 4].map(|k| start + k));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3Swizzles;

    #[test]
    fn trees_fit_the_planting_radius_and_keep_wood_solid() {
        for (pine, budget) in [(false, 2128), (true, 1928)] {
            let mut g = Geometry::default();
            g.tree(pine);
            assert!(g.indices.len() <= 3 * budget && g.vertices.len() <= budget);
            let mut top = 0_f32;
            for v in &g.vertices {
                let p = Vec3::from(v.position);
                assert!(p.xz().length_squared() <= 0.25 && (-0.06..=1.).contains(&p.y));
                top = top.max(p.y);
            }
            assert!(top > 0.95);
            for tri in g.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|i| Vec3::from(g.vertices[i as usize].position));
                let face = (b - a).cross(c - a);
                assert!(face.length_squared() > 0.);
                let [u, v, w] = tri.map(|i| Vec3::from(g.vertices[i as usize].normal));
                if u.length_squared() > 5. {
                    assert!(face.dot(u + v + w) > 0.);
                    // The shader tests the interpolated vector, even on narrow twigs.
                    for mid in [u + v, v + w, w + u] {
                        assert!((mid * 0.5).length_squared() > 5.);
                    }
                } else {
                    assert!(v.length_squared() < 5. && w.length_squared() < 5.);
                }
            }
        }
    }

    #[test]
    fn indexed_grass_faces_its_lighting_normal_on_both_sides() {
        let mut g = Geometry::default();
        g.grass();
        for tri in g.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from(g.vertices[i as usize].position));
            let n = Vec3::from(g.vertices[tri[0] as usize].normal);
            assert!((b - a).cross(c - a).dot(n) > 0.);
        }
    }
}
