//! Tapered wood and double-sided leaf sprays. The normal channel carries
//! a long vector on wood and texture coordinates plus shade on foliage.
use super::*;
use crate::foliage::TreeBuilder;

impl TreeBuilder for Geometry {
    fn limb(&mut self, nodes: &[(Vec3, f32)], sides: u32) {
        // Transport a shared ring through each bend. Bisecting the angle
        // keeps the outside of a joint closed and its bark normals smooth.
        let trunk = sides == Self::TRUNK_SIDES;
        let mut previous = if trunk {
            Vec3::Y
        } else {
            (nodes[1].0 - nodes[0].0).normalize()
        };
        let mut r = previous.any_orthonormal_vector();
        for (j, &(mut center, width)) in nodes.iter().enumerate() {
            let last = j + 1 == nodes.len();
            let next = if last || trunk {
                previous
            } else {
                (nodes[j + 1].0 - center).normalize()
            };
            let axis = (previous + next).normalize();
            previous = next;
            r = (r - axis * axis.dot(r)).normalize();
            let s = axis.cross(r);
            if !trunk {
                if j == 0 {
                    center -= axis * width * 0.46;
                }
                if last {
                    center += axis * width * 0.32;
                }
            }
            let start = self.vertices.len() as u32;
            for i in 0..sides {
                let angle = i as f32 * TAU / sides as f32;
                let radial = r * angle.cos() + s * angle.sin();
                let (spread, n) = if trunk {
                    // Alternate raised buttresses with narrow furrows. At the
                    // next ring each ridge dies away into the upright bole.
                    let flare = (1. - center.y / 0.135).clamp(0., 1.);
                    let rib = if i % 2 == 0 { 0.51 } else { -0.29 };
                    let spread = 0.9 + 0.2 * random(531 + i) + rib * flare;
                    let groove = (random(953 + i) - 0.5) * (0.31 + flare * 0.49);
                    let n = radial + axis.cross(radial) * groove + axis * (flare * spread * 0.37);
                    (spread, n.normalize())
                } else {
                    (1., radial)
                };
                // Even halfway across a three-sided twig the interpolated
                // normal must stay above the shader's squared cutoff of 5.
                self.vertices.push(Vertex {
                    position: (center + radial * width * spread).to_array(),
                    normal: (5. * n).to_array(),
                });
                if !last {
                    let p = start + i;
                    let q = start + ((i + 1) % sides);
                    self.indices
                        .extend([p, q, p + sides, p + sides, q, q + sides]);
                }
            }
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
    pub(super) fn tree(&mut self, species: Species) {
        self.grow(species);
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
        // Shoots share a buried stool. The taller canes rise on one side
        // while the younger outer growth splays close to the ground.
        for i in 0u32..9 {
            let r = |k| random(1763 + i * 41 + k);
            let angle = i as f32 * 2.39996 + 0.93 * r(0);
            let dir = vec3(angle.sin(), 0., angle.cos());
            let side = dir.cross(Vec3::Y);
            let spread = 0.143 + 0.258 * r(1);
            let height = 1.037 - spread * 1.18 + 0.21 * (r(2) - 0.5) + dir.x * 0.102;
            let root = dir * 0.045 - Vec3::Y * 0.165;
            let tip = Vec3::Y * height + dir * spread;
            let width = 0.414 + 0.177 * r(3);
            self.spray(
                (root + tip) * 0.5,
                side * width + Vec3::Y * (r(7) - 0.5) * 0.175,
                tip - root,
                0.93 + 0.20 * r(4),
                false,
            );
            self.spray(
                tip * 0.68,
                (dir - Vec3::Y * 0.43) * width * 0.74,
                Vec3::Y * (height * 0.72) + side * (r(5) - 0.5) * 0.47,
                1.02 + 0.21 * r(6),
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

    fn blade(&mut self, along: Vec3, sections: &[(Vec3, f32)], tip: Vec3) {
        for sign in [1., -1.] {
            let normal = (Vec3::Y * 0.18 - along * sign).normalize().to_array();
            let side = along.cross(Vec3::Y) * sign;
            for (i, &(p, width)) in sections.iter().enumerate() {
                let start = self.vertices.len() as u32;
                for q in [p - side * width, p + side * width] {
                    self.vertices.push(Vertex {
                        position: q.to_array(),
                        normal,
                    });
                }
                self.indices.extend([start, start + 1, start + 2]);
                if i + 1 < sections.len() {
                    self.indices.extend([start + 2, start + 1, start + 3]);
                }
            }
            self.vertices.push(Vertex {
                position: tip.to_array(),
                normal,
            });
        }
    }

    /// A patch of interleaved, shorter grass. The vertical texture coordinates
    /// run along a blade. Each ribbon samples a different family of shoots.
    pub(super) fn meadow(&mut self) {
        for j in 0..14u32 {
            let r = |n| random(563 + 179 * j + n);
            let start = self.vertices.len() as u32;
            let angle = j as f32 * 2.39996 + 0.57 * r(2);
            let radial = vec3(angle.cos(), 0., angle.sin());
            let center = radial * (0.36 * ((j as f32 + r(1)) / 14.).sqrt());
            let direction = angle + 1.8 * r(4);
            let axis = vec3(direction.cos(), 0., direction.sin());
            let width = 0.239 + 0.145 * r(5);
            let high = 0.69 + 0.36 * r(6);
            let lean = axis.cross(Vec3::Y) * (0.116 * (r(7) - 0.5));
            for (s, t) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                let point =
                    center + axis * (s - 0.5) * width + lean * t + Vec3::Y * (high * t - 0.091);
                self.vertices.push(Vertex {
                    position: point.to_array(),
                    normal: [s, t, j as f32],
                });
            }
            for k in [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2] {
                self.indices.push(start + k);
            }
        }
    }

    pub(super) fn grass(&mut self) {
        // A few rooted fans per clump, with longer flowering culms rising
        // above the arching leaves. Each face reuses its bend vertices.
        let up = Vec3::Y;
        for i in 0u32..5 {
            let r = |k| random(754 + i * 1597 + k);
            let phase = i as f32 * 2.39996 + r(1) * 0.73;
            let radius = 0.38 * ((i as f32 + r(2)) / 5.).sqrt();
            let base = vec3(phase.cos() * radius, -0.087, phase.sin() * radius);
            let height = 0.81 + 0.32 * r(3);
            for j in 0u32..4 {
                let rand = |k| r(6 + 29 * j + k);
                let angle = phase + TAU * r(4) + j as f32 * 1.64 + 0.78 * rand(0);
                let along = vec3(angle.cos(), 0., angle.sin());
                let p = base + along * (0.006 + rand(1) * 0.027);
                let w = 0.009 + rand(2) * 0.011;
                let spread = 0.057 + j as f32 * 0.081 + rand(3) * 0.115;
                let h = height * (1.05 - 0.13 * j as f32 - rand(4) * 0.14);
                let tip = p + along * spread + up * h;
                let joint = p + along * (spread * 0.32) + up * h * (0.61 + 0.043 * j as f32);
                self.blade(along, &[(p, w * 0.69), (joint, w)], tip);
            }
            if i == 0 || i == 3 {
                let dir = vec3(phase.cos(), 0., phase.sin());
                let stem = base + up * height * 1.12 + dir * 0.082;
                let head = stem + (up + dir * 0.44) * 0.18;
                let mid = stem.lerp(head, 0.44);
                self.blade(dir, &[(base, 0.005), (stem, 0.0035), (mid, 0.014)], head);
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
        for (species, budget) in Species::ALL.into_iter().zip([2056, 1838, 1838, 1838]) {
            let mut g = Geometry::default();
            g.tree(species);
            assert!(
                g.indices.len() <= 3 * budget && g.vertices.len() <= budget,
                "{species:?} {} {}",
                g.indices.len() / 3,
                g.vertices.len()
            );
            let mut top = 0_f32;
            for v in &g.vertices {
                let p = Vec3::from(v.position);
                assert!(
                    p.xz().length_squared() <= 0.25 && (-0.06..=1.).contains(&p.y),
                    "{species:?} {p:?}"
                );
                top = top.max(p.y);
            }
            assert!(top > 0.93, "{species:?} {top}");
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
    fn scrub_is_rooted_and_fits_the_planting_radius() {
        let mut g = Geometry::default();
        g.scrub();
        assert!(g.indices.len() <= 80 * 3 && g.vertices.len() <= 80);
        for v in &g.vertices {
            let p = Vec3::from(v.position);
            assert!(p.xz().length_squared() <= 0.25, "{p:?}");
        }
        // The first spray in each pair reaches below the bed even after
        // discounting the transparent lower edge of the foliage texture.
        let (shoots, extra) = g.vertices.as_chunks::<8>();
        assert!(extra.is_empty());
        for shoot in shoots {
            let y = |i: usize| shoot[i].position[1];
            let base = 0.5 * (y(0) + y(1));
            let tip = 0.5 * (y(2) + y(3));
            assert!(base + 0.14 * (tip - base) < 0. && tip > 0.3);
        }
    }

    #[test]
    fn indexed_grass_faces_its_lighting_normal_on_both_sides() {
        let mut g = Geometry::default();
        g.grass();
        assert!(g.indices.len() <= 144 * 3 && g.vertices.len() <= 240);
        for tri in g.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from(g.vertices[i as usize].position));
            let n = Vec3::from(g.vertices[tri[0] as usize].normal);
            assert!((b - a).cross(c - a).dot(n) > 0.);
        }
    }
}
