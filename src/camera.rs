use crate::land::{HALF, Land, inside, world};
use glam::{Mat4, Vec2, Vec3, Vec3Swizzles, Vec4, vec2, vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Camera {
    pub focus: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            focus: vec2(110., -140.),
            yaw: -0.48,
            pitch: 0.65,
            distance: 1160.,
        }
    }
}

impl Camera {
    pub fn street() -> Self {
        Self {
            focus: vec2(-720., -288.),
            distance: 24.,
            pitch: 0.075,
            yaw: -std::f32::consts::FRAC_PI_2,
        }
    }
    pub fn map() -> Self {
        Self {
            focus: Vec2::ZERO,
            yaw: 0.,
            pitch: 1.565,
            distance: 13000.,
        }
    }

    pub fn clamp(&mut self) {
        self.focus = self.focus.clamp(Vec2::splat(-HALF), Vec2::splat(HALF));
        self.distance = self.distance.clamp(4., 16000.);
        self.pitch = self.pitch.clamp(0.075, 1.565);
    }

    pub fn ease(&mut self, goal: &Self, dt: f32) {
        let t = 1. - (-dt * 15.).exp();
        self.focus = self.focus.lerp(goal.focus, t);
        self.distance += (goal.distance - self.distance) * t;
        self.pitch += (goal.pitch - self.pitch) * t;
        let da = goal.yaw - self.yaw;
        self.yaw += da.sin().atan2(da.cos()) * t;
        if self.focus.distance_squared(goal.focus) < 0.0001 {
            self.focus = goal.focus;
        }
        if (self.distance - goal.distance).abs() < 0.01_f32.max(goal.distance * 0.00001) {
            self.distance = goal.distance;
        }
        if (self.pitch - goal.pitch).abs() < 0.00001 {
            self.pitch = goal.pitch;
        }
        if da.abs() < 0.00001 {
            self.yaw = goal.yaw;
        }
    }

    pub fn pan(&mut self, right_forward: Vec2) {
        let right = vec2(self.yaw.cos(), -self.yaw.sin());
        self.focus += right * right_forward.x - right.perp() * right_forward.y;
        self.clamp();
    }

    pub fn view(&self, land: &Land, size: [u32; 2]) -> View {
        let (s, c) = self.yaw.sin_cos();
        let (p, q) = self.pitch.sin_cos();
        let target =
            land.ground(self.focus) + Vec3::Y * (1.65 * (1. - self.distance / 350.).max(0.));
        let mut eye = target + vec3(s * q, p, c * q) * self.distance;
        let ground = if inside(eye.xz()) {
            land.height(eye.xz())
        } else {
            // Orbiting a site on the boundary can put the camera in
            // the scenery. Raise it above ridges outside the editable area.
            let over = eye.xz().abs().max_element() - HALF;
            crate::land::Watershed::new(land.seed, land.terrain).sample(eye.xz())[0]
                + (0.15 * over).min(75.)
        };
        eye.y = eye.y.max(ground.max(0.) + 1.85);
        let m = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
        let aspect = size[0] as f32 / size[1] as f32;
        let near = (self.distance * 0.003).clamp(0.12, 15.);
        let projection =
            glam::camera::rh::proj::directx::perspective(49_f32.to_radians(), aspect, near, 36000.);
        let vp = projection * m;
        let w = vp.row(3);
        let planes = [
            w + vp.row(0),
            w - vp.row(0),
            w + vp.row(1),
            w - vp.row(1),
            vp.row(2),
            w - vp.row(2),
        ]
        .map(|p| p / p.truncate().length());
        View {
            eye,
            target,
            vp,
            inv: vp.inverse(),
            planes,
            near,
        }
    }
}

pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    pub vp: Mat4,
    pub inv: Mat4,
    planes: [Vec4; 6],
    pub near: f32,
}

impl View {
    pub fn visible(&self, center: Vec3, radius: f32) -> bool {
        self.planes
            .iter()
            .all(|p| p.dot(center.extend(1.)) >= -radius)
    }

    pub fn ray(&self, uv: Vec2) -> Vec3 {
        let ndc = uv * vec2(2., -2.) + vec2(-1., 1.);
        (self.inv.project_point3(ndc.extend(0.5)) - self.eye).normalize()
    }

    /// A downward-facing frustum wholly above the survey area cannot see
    /// beyond it. Include a small margin for subpixel projection jitter.
    pub fn sees_surround(&self) -> bool {
        !inside(self.eye.xz())
            || [-0.01, 1.01].into_iter().any(|x| {
                [-0.01, 1.01].into_iter().any(|y| {
                    let ray = self.ray(vec2(x, y));
                    ray.y >= 0. || !inside(self.eye.xz() - ray.xz() * (self.eye.y / ray.y))
                })
            })
    }

    /// Ray-march to the first terrain crossing, then refine the cursor hit.
    pub fn pick(&self, uv: Vec2, land: &Land) -> Option<Vec2> {
        let ray = self.ray(uv);
        let exterior =
            (!inside(self.eye.xz())).then(|| crate::land::Watershed::new(land.seed, land.terrain));
        let mut t = 0.;
        let mut step = 1.;
        for _ in 0..640 {
            let pt = self.eye + ray * t;
            let floor = if inside(pt.xz()) {
                land.height(pt.xz())
            } else {
                // A ray starting inside cannot re-enter the square. From
                // outside it may reach the city after crossing lower hills.
                exterior.as_ref()?.sample(pt.xz())[0]
            };
            let dy = pt.y - floor.max(0.);
            if dy <= 0. {
                let mut lo = t - step;
                let mut hi = t;
                for _ in 0..15 {
                    let mid = (lo + hi) * 0.5;
                    let r = self.eye + ray * mid;
                    if r.y > land.height(r.xz()).max(0.) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let hit = (self.eye + ray * hi).xz();
                return inside(hit).then_some(hit);
            }
            step = (dy * 0.55).clamp(0.25, (pt.y - 620.).max(36.));
            t += step;
            if t > 36000. {
                break;
            }
        }
        None
    }

    pub fn chunk_visible(&self, center: Vec2, bounds: [f32; 2]) -> bool {
        self.visible(
            world(center, (bounds[0] + bounds[1]) * 0.5 + 25.),
            214. + 0.5 * (bounds[1] - bounds[0]),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outside_scenery_is_culled_and_cannot_be_picked() {
        let land = Land::generate(1764);
        let size = [1920, 1080];
        let map = Camera::map().view(&land, size);
        assert!(map.sees_surround());
        assert!(map.pick(vec2(0.046, 0.35), &land).is_none());
        let mut close = Camera {
            distance: 490.,
            pitch: 1.14,
            yaw: 0.,
            ..Camera::default()
        };
        assert!(!close.view(&land, size).sees_surround());
        close.focus = vec2(-420., HALF - 105.);
        let v = close.view(&land, size);
        assert!(v.sees_surround());
        assert!(!inside(v.eye.xz()));
        assert!(
            v.pick(Vec2::splat(0.5), &land)
                .unwrap()
                .distance(close.focus)
                < 0.25
        );
    }

    #[test]
    fn picks_focus_at_all_scales() {
        let land = Land::generate(123);
        for cam in [
            Camera::default(),
            Camera::map(),
            Camera {
                distance: 36.,
                ..Camera::default()
            },
        ] {
            let view = cam.view(&land, [1920, 1080]);
            assert!(view.visible(view.target, 0.1));
            let p = view.pick(Vec2::splat(0.5), &land).unwrap();
            assert!(p.distance(cam.focus) < 4., "{p:?}");
        }
    }
}
