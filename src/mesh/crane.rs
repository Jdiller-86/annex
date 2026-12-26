//! Fixed tower crane, including the mast, trussed jib, tie bars and hook
//! cable. Its proportions are authored in metres then mapped into a unit box.
use super::*;

impl Geometry {
    pub(super) fn crane(&mut self) {
        let start = self.vertices.len();
        let mut bar = |a: Vec3, b: Vec3, r: f32| {
            let along = (b - a).normalize();
            let right = along.any_orthonormal_vector() * r;
            let up = along.cross(right);
            let corners = [up + right, up - right, -up - right, right - up];
            for i in 0..4 {
                let p = corners[i];
                let q = corners[(i + 1) % 4];
                self.face(&[a + p, a + q, b + q, b + p], p + q);
            }
        };
        let mast = vec3(-3., 0., 0.);
        let mut offset = vec3(0.68, 0., 0.68);
        for _ in 0..4 {
            let next = vec3(offset.z, 0., -offset.x);
            bar(mast + offset, mast + offset + Vec3::Y * 12.4, 0.089);
            for j in 0..8 {
                let p = mast + Vec3::Y * (j as f32 * 1.5);
                let (a, b) = if j % 2 == 0 {
                    (next, offset)
                } else {
                    (offset, next)
                };
                bar(p + a, p + b + Vec3::Y * 1.5, 0.053);
                if j % 2 == 0 {
                    bar(p + a, p + b, 0.054);
                }
            }
            bar(mast + offset + Vec3::Y * 12.2, mast + Vec3::Y * 16.8, 0.061);
            offset = next;
        }
        for z in [-0.54, 0.54] {
            let p = vec3(-10., 12., z);
            bar(p, p + 20. * Vec3::X, 0.09);
            for j in 0..12 {
                let a = p + Vec3::X * j as f32 * (20. / 12.);
                let top = a + vec3(10. / 12., 1.1, -z);
                bar(a, top, 0.045);
                bar(a + Vec3::X * (20. / 12.), top, 0.045);
            }
        }
        bar(vec3(-9.2, 13.1, 0.), vec3(9.2, 13.1, 0.), 0.064);
        for x in [-9., 2., 8.] {
            bar(vec3(x, 13.1, 0.), vec3(-3., 16.8, 0.), 0.043);
        }
        bar(vec3(6.4, 12., 0.), vec3(6.4, 6., 0.), 0.042);
        // Unit-space normals must be the inverse transpose of this scaling.
        let size = vec3(20., 17., 1.6);
        for v in &mut self.vertices[start..] {
            v.position = (Vec3::from(v.position) / size).to_array();
            v.normal = (Vec3::from(v.normal) * size).normalize().to_array();
        }
    }
}
