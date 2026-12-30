mod decks;
mod motion;
use crate::{
    game::Game,
    land::{HALF, Land, inside, world},
    scene::Chunk,
};
pub(crate) use decks::{Contact, Deck, Level};
use glam::{Mat3, Mat4, Vec2, Vec3, Vec3Swizzles, Vec4, vec2, vec3};
pub(crate) use motion::Motion;
use serde::{Deserialize, Serialize};

/// Vertical field of view for a person on the street. Every distance in the
/// game, from level of detail to fog, is measured as if through this lens.
const FOV: f32 = 49_f32.to_radians();
/// Rooms are seen through a long lens. Walls and furniture keep nearly
/// parallel edges, as in a drawn three-quarter view.
#[cfg(feature = "households")]
const ROOM_LENS: f32 = 4.2;
/// The optional natural lens stands inside the scene, so near furniture is
/// larger than far furniture.
#[cfg(feature = "households")]
const ROOM_PERSPECTIVE: f32 = 1.15;
fn room_margin(inset: f32) -> f32 {
    1. + 0.46 * inset
}

impl Game {
    /// Keep a clean photo centred at every resolution. Use the real HUD
    /// scale in play so the pivot stays in the uncovered part of the room.
    fn room_lens(&self, _size: [u32; 2]) -> Option<(f32, f32, f32)> {
        #[cfg(feature = "households")]
        {
            let y = self.life.target_height()?;
            let inset = if self.clean || self.photos.include_hud() == Some(false) {
                0.
            } else {
                (self.life.dock_height() * self.tools.pixels / _size[1].max(1) as f32).min(0.4)
            };
            let lens = if self.settings.perspective {
                ROOM_PERSPECTIVE
            } else {
                ROOM_LENS
            };
            Some((y, inset, lens))
        }
        #[cfg(not(feature = "households"))]
        None
    }
}
/// At planning height the camera stands this much further back behind a longer
/// lens. Towers keep parallel sides while the ground keeps its scale.
const STRETCH: f32 = 12.5;
const REGION: f32 = 36000.;
const EYE_HEIGHT: f32 = 1.85;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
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

pub type Views = [Option<Camera>; 3];

impl Game {
    pub(crate) fn frame_argument(&mut self, value: &str) -> Result<(), &'static str> {
        let camera = Camera::framing(value, &self.views)?;
        self.jump_to_view(camera);
        if let Some(i) = pin_index(value) {
            self.deck_contact = self.deck_pins[i].map(Contact::restore);
        }
        Ok(())
    }

    /// Rendering, cursor rays and HUD projections share the same resolved orbit.
    pub(crate) fn view(&self, size: [u32; 2]) -> View {
        self.camera.scene_view(self, size)
    }

    pub(crate) fn tracked_view(&mut self, size: [u32; 2]) -> View {
        let view = self.view(size);
        self.deck_contact = view.contact;
        view
    }
}

fn pin_index(value: &str) -> Option<usize> {
    ["F6", "F7", "F8"]
        .iter()
        .position(|k| k.eq_ignore_ascii_case(value))
}

/// The eye together with the magnification of its lens. Distances are scaled
/// so that an object of a given size on screen always has the same distance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lens {
    pub eye: Vec3,
    pub scale: f32,
    /// Screen-space detail budget relative to a 1080-line viewport.
    pub detail: f32,
}

impl Lens {
    /// Magnification is already included in the distance to the eye.
    /// A taller viewport can still resolve more structure at that framing.
    /// Dampen the gain for very small windows and very high resolutions.
    pub fn detail_scale(height: u32) -> f32 {
        (height as f32 / 1080.).sqrt().clamp(0.86, 1.35)
    }
    pub fn detail_end(self, metres: f32) -> f32 {
        if metres >= 10_000. {
            metres
        } else {
            metres * self.detail
        }
    }
    pub fn distance(self, p: Vec3) -> f32 {
        self.eye.distance(p) * self.scale
    }
    pub fn distance_squared(self, p: Vec3) -> f32 {
        self.eye.distance_squared(p) * self.scale * self.scale
    }
}

impl From<Vec3> for Lens {
    fn from(eye: Vec3) -> Self {
        Self {
            eye,
            scale: 1.,
            detail: 1.,
        }
    }
}

impl Camera {
    /// Perspective belongs to the street and to low, scenic angles. It gives
    /// way to the long lens as the player rises to plan.
    fn stretch(&self) -> f32 {
        let ease = crate::land::smooth;
        let log = self.distance.ln();
        // Keep a broad perspective at eye level. From a rooftop, take in
        // a whole block with nearly parallel verticals. Ease back at region
        // scale to retain centimetre precision even at maximum zoom out.
        let scenic = ease(48f32.ln(), 250f32.ln(), log) * ease(0.19, 0.47, self.pitch);
        let planning = ease(30f32.ln(), 112f32.ln(), log) * ease(0.29, 0.57, self.pitch);
        let regional = ease(2300f32.ln(), 15000f32.ln(), log);
        1. + 1.55 * scenic + (STRETCH - 2.55) * planning * (1. - 0.89 * regional)
    }

    /// A repeatable three-quarter view. Keep the current footprint in
    /// frame, choosing a shallower angle as more of the skyline comes in.
    /// A second press turns to the next side of the very same block.
    pub(crate) fn city_view(self, reverse: bool) -> Self {
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_8, TAU};
        let scale = (self.distance / 200.).log2().clamp(0., 3.);
        let pitch = (45. - 5. * scale).to_radians();
        let turn = (self.yaw - FRAC_PI_8) / FRAC_PI_2;
        let mut nearest = turn.round();
        if (turn - nearest).abs() < 0.0001 && (self.pitch - pitch).abs() < 0.0001 {
            nearest += if reverse { -1. } else { 1. };
        }
        Self {
            yaw: FRAC_PI_8 + (nearest * FRAC_PI_2).rem_euclid(TAU),
            pitch,
            ..self
        }
    }

    pub fn valid(self) -> bool {
        self.focus.is_finite()
            && inside(self.focus)
            && self.yaw.is_finite()
            && (3.99..=16001.).contains(&self.distance)
            && (0.074..=1.566).contains(&self.pitch)
    }

    // Degrees in the CLI, radians in saves and during play.
    pub fn framing(value: &str, views: &Views) -> Result<Self, &'static str> {
        if let Some(i) = pin_index(value) {
            return views[i].ok_or("No camera pinned here. Load a city with this view.");
        }
        const FORMAT: &str =
            "Use --view F6, F7, F8 or x,z,distance,pitch,yaw in metres and degrees";
        let mut values = value
            .split(',')
            .map(|n| n.trim().parse::<f32>().map_err(|_| FORMAT));
        let mut read = || values.next().ok_or(FORMAT)?;
        let mut camera = Camera {
            focus: vec2(read()?, read()?),
            distance: read()?,
            pitch: read()?.to_radians(),
            yaw: read()?.to_radians(),
        };
        if values.next().is_some() {
            return Err(FORMAT);
        }
        if !camera.valid() {
            return Err(
                "Keep the target on the map, distance 4–16000 m and pitch 4.3–89.7 degrees",
            );
        }
        camera.clamp();
        Ok(camera)
    }

    pub fn street() -> Self {
        Self {
            focus: vec2(-720., -288.),
            distance: 24.,
            pitch: 0.075,
            yaw: -std::f32::consts::FRAC_PI_2,
        }
    }
    /// The whole region, centred in the space above the dock.
    pub fn map() -> Self {
        Self {
            focus: vec2(0., 825.),
            yaw: 0.,
            pitch: 1.565,
            distance: 15000.,
        }
    }

    pub fn clamp(&mut self) {
        self.focus = self.focus.clamp(Vec2::splat(-HALF), Vec2::splat(HALF));
        self.distance = self.distance.clamp(4., 16000.);
        self.pitch = self.pitch.clamp(0.075, 1.565);
    }

    pub fn ease(&mut self, goal: &Self, dt: f32) {
        let t = 1. - (-dt * 15.).exp();
        self.focus += (goal.focus - self.focus) * t;
        self.distance += (goal.distance - self.distance) * t;
        self.pitch += (goal.pitch - self.pitch) * t;
        let da = goal.yaw - self.yaw;
        let turn = da.sin().atan2(da.cos());
        let next = self.yaw + turn * t;
        // A compass reset after orbiting may be several whole turns away.
        // Settle to the requested representation, including at f32 precision.
        self.yaw = if turn.abs() < 0.00001 || (t > 0. && next == self.yaw) {
            goal.yaw
        } else {
            next
        };
        if self.focus.distance_squared(goal.focus) < 0.0001 {
            self.focus = goal.focus;
        }
        if (self.distance - goal.distance).abs() < 0.01_f32.max(goal.distance * 0.00001) {
            self.distance = goal.distance;
        }
        if (self.pitch - goal.pitch).abs() < 0.00001 {
            self.pitch = goal.pitch;
        }
    }

    pub fn pan(&mut self, right_forward: Vec2) {
        let right = vec2(self.yaw.cos(), -self.yaw.sin());
        self.focus += right * right_forward.x - right.perp() * right_forward.y;
        self.clamp();
    }

    /// Right/forward displacement on the horizontal plane through the orbit
    /// pivot, per metre of camera distance. Bound the gain near the horizon
    /// so a street-level drag cannot fling the camera across the region.
    pub(crate) fn pointer_offset(&self, pos: Vec2, size: [u32; 2]) -> Vec2 {
        self.offset(pos, size, self.stretch(), 0.)
    }
    pub(crate) fn grip(&self, game: &Game, pos: Vec2, size: [u32; 2]) -> Vec2 {
        if let Some((_, inset, lens)) = game.room_lens(size) {
            self.offset(pos, size, self.stretch().max(lens), inset)
        } else {
            self.pointer_offset(pos, size)
        }
    }
    fn offset(&self, pos: Vec2, size: [u32; 2], stretch: f32, inset: f32) -> Vec2 {
        let screen = vec2(size[0] as f32, size[1] as f32);
        let center = screen * vec2(0.5, 0.5 - inset * 0.5);
        let p = (pos - center) * (2. * (FOV * 0.5).tan() / screen.y / stretch);
        let (s, c) = self.pitch.sin_cos();
        let s = s.max(0.25);
        vec2(p.x * s, -p.y) * stretch * room_margin(inset) / (s + p.y * c).max(0.5 * s)
    }

    /// Correct a zoom target for the difference in height between the orbit
    /// pivot and the picked hillside. Only run on wheel events. At grazing
    /// angles, or if a ridge deflects the camera, keep the closest fit found.
    pub(crate) fn anchor_terrain(
        mut self,
        game: &Game,
        size: [u32; 2],
        cursor: Vec2,
        hit: Vec2,
    ) -> Self {
        let uv = cursor / vec2(size[0] as f32, size[1] as f32);
        let y = game.land.height(hit).max(0.);
        let mut trial = self;
        let mut best = f32::INFINITY;
        for _ in 0..8 {
            let view = trial.scene_view(game, size);
            let ray = view.ray(uv);
            if ray.y > -0.25 || y >= view.eye.y {
                break;
            }
            let offset = hit - (view.eye.xz() + ray.xz() * ((y - view.eye.y) / ray.y));
            let error = offset.length_squared();
            if error >= best {
                break;
            }
            best = error;
            self.focus = trial.focus;
            if error < 0.000004 {
                break;
            }
            trial.focus += offset.clamp_length_max(self.distance * 0.18);
            trial.clamp();
        }
        self
    }

    #[cfg(test)]
    pub fn view(&self, land: &Land, size: [u32; 2]) -> View {
        self.resolve(land, &[], None, size, None)
    }

    pub(crate) fn scene_view(&self, game: &Game, size: [u32; 2]) -> View {
        let orbit = (*self, game.room_lens(size));
        // The city camera keeps its save-compatible distance range. The last
        // two turns of the wheel while tracking someone move in to eye level.
        #[cfg(feature = "households")]
        let orbit = if let (camera, Some((y, inset, lens))) = orbit
            && let Some((blend, height, span)) = game.life.close_up(camera.distance)
        {
            let near = 0.765 * span;
            let distance = camera.distance + (near - camera.distance) * blend;
            let lens = lens + (2.55 - lens) * blend;
            let y = y + (height - y) * blend;
            (Self { distance, ..camera }, Some((y, inset, lens)))
        } else {
            orbit
        };
        orbit.0.resolve(
            &game.land,
            &game.scene.chunks,
            game.deck_contact,
            size,
            orbit.1,
        )
    }

    fn resolve(
        &self,
        land: &Land,
        chunks: &[Chunk],
        previous: Option<Contact>,
        size: [u32; 2],
        room: Option<(f32, f32, f32)>,
    ) -> View {
        let (s, c) = self.yaw.sin_cos();
        let (p, q) = self.pitch.sin_cos();
        let mut target =
            land.ground(self.focus) + Vec3::Y * (1.65 * (1. - self.distance / 350.).max(0.));
        let inset = room.map_or(0., |(_, offset, _)| offset);
        if let Some((floor, ..)) = room {
            target.y = floor;
        }
        let stretch = self.stretch().max(room.map_or(0., |(.., lens)| lens));
        let mut eye =
            target + vec3(s * q, p, c * q) * (self.distance * room_margin(inset) * stretch);
        let mut exterior = None;
        let mut ground_at = |at: Vec2| {
            if inside(at) {
                return land.height(at);
            }
            // Orbiting a site on the boundary can put the camera in
            // the scenery. Raise it above ridges outside the editable area.
            let over = at.abs().max_element() - HALF;
            let shape = exterior
                .get_or_insert_with(|| crate::land::Watershed::new(land.seed, land.terrain));
            shape.sample(at)[0] + (0.15 * over).min(75.)
        };
        let aspect = size[0] as f32 / size[1] as f32;
        let near = (self.distance * 0.003).clamp(0.12, 15.) * stretch;
        let far = REGION * stretch;
        // A long, low orbit can put the near corners many metres into a
        // hillside even though the eye itself is clear. Scale the clearance
        // with the near-plane footprint, retaining eye height on the street.
        let half_height = (FOV * 0.5).tan() / stretch;
        let radius = near * (1. + (1. + aspect * aspect) * half_height * half_height).sqrt();
        let ground = ground_at(eye.xz()).max(0.);
        // Inside a room the pivot can be a seated person or a child.
        // Keep the lens above the floor without looking down from adult height.
        let mut floor = ground + if room.is_some() { 0.19 } else { EYE_HEIGHT };
        eye.y = eye.y.max(floor);
        if eye.y < ground + 8. * radius {
            let front = eye.xz() - vec2(s, c) * (near * q);
            let side = vec2(c, -s) * (near * half_height * aspect);
            let ridge = ground_at(front)
                .max(ground_at(front + side))
                .max(ground_at(front - side));
            floor = floor.max(ground.max(ridge) + 2. * radius);
            eye.y = eye.y.max(floor);
        }
        let mut contact = None;
        if room.is_none() && eye.y < ground + 14. + 2. * radius && !chunks.is_empty() {
            // Translate the pivot too, or the original low pitch would
            // look straight back into the pavement on a short orbit.
            let (lift, next) = decks::clearance(chunks, eye, target, radius, floor, previous);
            contact = next;
            eye.y += lift;
            target.y += lift;
        }
        let m = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
        let mut projection = glam::camera::rh::proj::directx::perspective(
            2. * half_height.atan(),
            aspect,
            near,
            far,
        );
        // Reversed depth. A conventional perspective mapping runs out of
        // bits between a field and its grass underlay a kilometre away.
        // Form the small coefficients directly to avoid cancellation.
        // Shift the optical axis up by half the height of the household
        // controls. The camera still orbits the occupied floor, including
        // when a new storey or resident becomes the focus.
        projection.z_axis.y = -inset;
        projection.z_axis.z = near / (far - near);
        projection.w_axis.z = far * projection.z_axis.z;
        let vp = projection * m;
        // Inverting the combined matrix loses precision at street scale
        // several kilometres from the origin. Undo the rigid view separately.
        let to_world = Mat4::from_mat3_translation(Mat3::from_mat4(m).transpose(), eye);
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
            inset,
            eye,
            target,
            vp,
            inv: to_world * projection.inverse(),
            planes,
            near,
            far,
            lens: Lens {
                eye,
                scale: 1. / stretch,
                detail: Lens::detail_scale(size[1]),
            },
            contact,
        }
    }
}

pub struct View {
    inset: f32,
    pub eye: Vec3,
    pub target: Vec3,
    pub vp: Mat4,
    pub inv: Mat4,
    planes: [Vec4; 6],
    pub near: f32,
    pub far: f32,
    pub(crate) lens: Lens,
    contact: Option<Contact>,
}

impl View {
    /// Focal length in units of the viewport height.
    pub fn focal(&self) -> f32 {
        0.5 / ((FOV * 0.5).tan() * self.lens.scale)
    }
    /// Framing distance to the pivot, as the player sees it.
    pub fn range(&self) -> f32 {
        self.lens.distance(self.target)
    }
    /// Height above the river, in the same units.
    pub fn altitude(&self) -> f32 {
        self.eye.y * self.lens.scale
    }

    pub fn visible(&self, center: Vec3, radius: f32) -> bool {
        self.planes
            .iter()
            .all(|p| p.dot(center.extend(1.)) >= -radius)
    }

    pub fn ray(&self, uv: Vec2) -> Vec3 {
        let ndc = uv * vec2(2., -2.) + vec2(-1., 1.);
        // Use direction vectors only, avoiding subtraction of two large,
        // nearly equal world positions at the near plane.
        (self.vp.row(3).truncate()
            + self.inv.x_axis.truncate() * ndc.x
            + self.inv.y_axis.truncate() * (ndc.y - self.inset))
            .normalize()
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
        let mut entered = false;
        for _ in 0..640 {
            let pt = self.eye + ray * t;
            let in_bounds = inside(pt.xz());
            let floor = if in_bounds || entered {
                // The last step can straddle the boundary. Refine against
                // the clamped edge height before rejecting an outside hit.
                land.height(pt.xz())
            } else {
                // A ray starting inside cannot re-enter the square. From
                // outside it may reach the city after crossing lower hills.
                exterior.as_ref()?.sample(pt.xz())[0]
            };
            let dy = pt.y - floor.max(0.);
            if dy <= 0. {
                if !in_bounds && !entered {
                    return None;
                }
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
            if entered && !in_bounds {
                return None;
            }
            entered = in_bounds;
            step = (dy * 0.55).clamp(0.25, (pt.y - 620.).max(36.));
            t += step;
            if t > self.far {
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
    fn depth_distinguishes_ground_finishes_across_the_city() {
        let land = Land::generate(1764);
        for distance in [5., 180., 1095., 3700., 12000.] {
            let view = Camera {
                distance,
                ..Default::default()
            }
            .view(&land, [1920, 1080]);
            let forward = view.vp.row(3).truncate();
            let depth = |at| view.vp.project_point3(view.eye + forward * at).z;
            let range = view.target.distance(view.eye);
            let z = depth(range);
            assert!(depth(view.near * 1.01) > 0.98 && depth(view.far * 0.999) < 0.00001);
            assert!(z > 0. && z < 1.);
            // Two finishes 5 cm apart should have distinct depths even at
            // the longest zoom. Mirror depth_at() in the resolve shader.
            assert!(depth(range - 0.05) > z, "{distance}m");
            let restored = view.near / (z + (1. - z) * (view.near / view.far));
            assert!((restored - range).abs() < 0.01, "{restored} != {range}");
        }
    }

    #[test]
    fn city_angles_keep_picking_and_parallel_edges_from_block_to_region() {
        let land = Land::generate(1764);
        for d in [
            98., 150., 400., 800., 1600., 3100., 5100., 7800., 12000., 16000.,
        ] {
            for turn in 0..4 {
                let cam = Camera {
                    focus: vec2(-932., 82.),
                    yaw: turn as f32 * std::f32::consts::FRAC_PI_2,
                    pitch: 0.3,
                    distance: d,
                }
                .city_view(false);
                let v = cam.view(&land, [3840, 2160]);
                let hit = v.pick(Vec2::splat(0.5), &land).unwrap();
                assert!(hit.distance(cam.focus) < 2.8, "{cam:?}: {hit}");
                if (150.0..=1600.).contains(&d) {
                    // A line on a block in front of the pivot and one
                    // equally far behind it should read as the same length.
                    let fwd = v.vp.row(3).truncate() * d * 0.39;
                    let line = |c: Vec3| {
                        let a = v.vp.project_point3(c - Vec3::Y * 5.);
                        let b = v.vp.project_point3(c + Vec3::Y * 5.);
                        (b - a).truncate().length()
                    };
                    let ratio = line(v.target - fwd) / line(v.target + fwd);
                    assert!((0.91..1.095).contains(&ratio), "{ratio} at {d} m");
                }
            }
        }
        assert_eq!(Camera::street().stretch(), 1.);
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
