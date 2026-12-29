//! Individual dormers near the street, a matching band on the folded roof
//! in the distance. Generate the fittings from a settled roof so they share
//! its orientation, address and height on sloping sites.
use super::*;

impl Batches {
    pub(super) fn mansard_windows(&mut self, roof: Instance, lens: Lens, d2: f32) {
        let [w, h, d, _] = roof.scale;
        let end = roof.lod_end.min(lens.detail_end(760.));
        if d2 > (end + w + d + h + 56.).powi(2) || w.min(d) < 4.2 || !(1.86..=7.68).contains(&h) {
            return;
        }
        let center = Vec3::from_slice(&roof.origin);
        let seed = roof.color[3].fract();
        let yaw = roof.origin[3];
        let (s, c) = yaw.sin_cos();
        let x = vec3(c, 0., s);
        let z = vec3(-s, 0., c);
        // On the first slope, half depth falls from .5 to .389 in
        // .68 of the rise. Set the sill into that slope and extend the
        // two returns just behind the ridge. Keep the hips clear even
        // where the roof is at its narrowest above a window.
        for (face, (along, inward, span, run)) in
            [(x, z, w, d), (z, -x, d, w), (-x, -z, w, d), (-z, x, d, w)]
                .into_iter()
                .enumerate()
        {
            let angle = yaw + face as f32 * std::f32::consts::FRAC_PI_2;
            // Keep equal to attic_band in surfaces.wgsl.
            let occupied = 0.724 * span;
            let count = (occupied / (2.35 + 0.57 * seed)).round().clamp(1., 14.) as usize;
            let step = occupied / count as f32;
            let size = vec3((0.657 * step).min(1.74), h * 0.497, run * 0.097);
            let start = center + Vec3::Y * (h * 0.133) - inward * (run * 0.4275);
            for bay in 0..count {
                let at = start + along * ((bay as f32 + 0.5) * step - 0.5 * occupied);
                let mut window = Instance::new(
                    at,
                    size,
                    angle,
                    6.9,
                    Vec3::from_slice(&roof.color),
                    (face * 16 + bay) as f32 + seed,
                );
                window.lod_end = end;
                window.tag = roof.tag;
                self.add(Shape::RoofBay, window);
            }
        }
    }
}

impl Geometry {
    pub(super) fn roof_bay(&mut self) {
        // A vertical sash in a deep reveal under a peaked lead hood.
        let rect = |half: f32, y0, y1, z| {
            [
                vec3(-half, y0, z),
                vec3(half, y0, z),
                vec3(half, y1, z),
                vec3(-half, y1, z),
            ]
        };
        let rim = rect(0.5, 0., 0.768, -0.5);
        let back = rect(0.5, 0., 0.768, 0.5);
        let opening = rect(0.329, 0.166, 0.68, -0.5);
        let glass = rect(0.329, 0.166, 0.68, -0.465);
        let peak = vec3(0., 1., -0.5);
        let ridge = vec3(0., 1., 0.5);
        self.face(&glass, -Vec3::Z);
        self.face(&back, Vec3::Z);
        self.face(&[rim[2], rim[3], peak], -Vec3::Z);
        self.face(&[back[2], back[3], ridge], Vec3::Z);
        for (j, n) in [-Vec3::Y, Vec3::X, Vec3::Y, -Vec3::X]
            .into_iter()
            .enumerate()
        {
            let k = (j + 1) % 4;
            self.face(&[rim[j], rim[k], opening[k], opening[j]], -Vec3::Z);
            self.face(&[opening[j], opening[k], glass[k], glass[j]], -n);
            if j != 2 {
                self.face(&[rim[j], rim[k], back[k], back[j]], n);
            }
        }
        for edge in [2, 3] {
            self.face(&[rim[edge], back[edge], ridge, peak], Vec3::Y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mansard_bays_cut_into_the_slope_and_clear_both_hips() {
        let mut batches = Batches::default();
        let eye = Lens::from(Vec3::ZERO);
        for size in [
            vec3(4.2, 1.86, 7.4),
            vec3(13.44, 4.48, 22.36),
            vec3(33., 6.18, 29.),
        ] {
            for angle in [-2.1, 0., 1.439] {
                batches.clear();
                let p = vec3(-237., 107., 38.);
                let mut roof = Instance::new(p, size, angle, 6.1, Vec3::ONE, 5.47);
                roof.tag = 289;
                roof.lod_end = 588.;
                batches.mansard_windows(roof, eye, p.length_squared());
                let windows = &batches.groups[Shape::RoofBay as usize];
                let mut faces = [0; 4];
                for w in windows {
                    assert_eq!(w.tag, roof.tag);
                    assert_eq!(w.lod_end, 588.);
                    let face = w.color[3] as usize / 16;
                    faces[face] += 1;
                    let (s, c) = w.origin[3].sin_cos();
                    let along = vec3(c, 0., s);
                    let outside = vec3(s, 0., -c);
                    let offset = Vec3::from_slice(&w.origin) - p;
                    let (span, run) = if face.is_multiple_of(2) {
                        (size.x, size.z)
                    } else {
                        (size.z, size.x)
                    };
                    let radius = |level: f32| {
                        0.5 - 0.111 * (offset.y + w.scale[1] * level) / (0.68 * size.y)
                    };
                    let front = offset.dot(outside) + w.scale[2] * 0.5;
                    // The foot penetrates the slate. Both the opening and
                    // its recessed glass are outside. The ridge reaches in.
                    assert!(front < run * radius(0.));
                    assert!(front - w.scale[2] * 0.035 > run * radius(0.166));
                    assert!(front - w.scale[2] < run * radius(1.));
                    assert!(offset.dot(along).abs() + 0.5 * w.scale[0] < span * radius(1.));
                }
                assert!(faces[0] > 0 && faces[1] > 0);
                assert_eq!(&faces[..2], &faces[2..]);
                batches.clear();
                batches.mansard_windows(roof, eye, 1400_f32.powi(2));
                assert!(batches.groups[Shape::RoofBay as usize].is_empty());
            }
        }
    }

    #[test]
    fn roof_window_is_a_closed_solid_with_an_inset_sash() {
        let mut g = Geometry::default();
        g.roof_bay();
        let mut normal = Vec3::ZERO;
        let mut volume = 0.;
        let mut pane = 0.;
        for tri in g.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from(g.vertices[i as usize].position));
            let cross = (b - a).cross(c - a);
            assert!(cross.length_squared() > 1e-7);
            normal += cross;
            volume += cross.dot(a) / 6.;
            if a.z == -0.465 && b.z == a.z && c.z == a.z {
                pane -= 0.5 * cross.z;
            }
        }
        assert!(normal.length() < 1e-5);
        assert!((0.86..0.89).contains(&volume));
        assert!((0.327..0.352).contains(&pane));
    }
}
