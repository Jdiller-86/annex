//! Keep the last complete look on screen while a new cut is being made.
//! The pose and colour always belong to the same person as the mesh.
use super::*;
use crate::{
    life::people::{Outfit, Stage},
    render::Renderer,
};
use glam::Mat4;
use std::sync::Arc;

struct Fit {
    who: u64,
    profile: Profile,
    attire: Attire,
    sculpture: Arc<figure::Sculpture>,
    view: StudioView,
}
pub(super) struct Mirror {
    texture: TextureId,
    last: Option<Fit>,
    batch: Batches,
    projection: Option<Mat4>,
    last_projection: Mat4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    Eyes,
    Mouth,
    Shape,
}

impl ImageStore {
    /// The skinned head can tilt and turn inside the mirror. Project from
    /// its real pose to the display so the pointer follows the sitter.
    pub fn facial_feature(&self, uv: Vec2) -> Option<Feature> {
        let m = self.mirror.as_ref()?;
        let (person, rot, at, _) = m.batch.figures.first()?;
        let joint = person.joints[figure::rig::HEAD];
        let t = &person.tone;
        let project = |q: Vec3| {
            let p = Vec3::from_slice(&t.head) + q / t.head[3];
            let world = *at + *rot * (joint.at(p) * person.scale);
            let clip = m.last_projection.project_point3(world);
            vec2(1. + clip.x, 1. - clip.y) * 0.5
        };
        let axis = *rot * (joint.turn * Vec3::Z);
        if axis.z < 0.22 {
            return None;
        }
        let unit = project(Vec3::Y * 0.01).distance(project(Vec3::ZERO)) / 0.01;
        let near = |q: Vec3, size: Vec2| ((project(q) - uv) / (unit * size)).length_squared() <= 1.;
        let [x, y, z, r] = t.eye;
        for side in [-1., 1.] {
            // Skip the other eye when looking across the bridge in profile.
            if side * axis.x < 0.75 && near(vec3(x * side, y + 0.010, z + r), vec2(0.025, 0.027)) {
                return Some(Feature::Eyes);
            }
        }
        if near(
            vec3(0., t.express[3][3] + 0.005, t.nose[2] + 0.0132),
            vec2(0.023, 0.035),
        ) || near(vec3(0., t.mouth[0], 0.083), vec2(t.mouth[1] + 0.007, 0.019))
        {
            return Some(Feature::Mouth);
        }
        near(vec3(0., -0.016, 0.036), vec2(0.080, 0.098)).then_some(Feature::Shape)
    }
    pub fn start_mirror(&mut self, renderer: &mut Renderer, active: bool) {
        let Some(id) = renderer.fitting_room(active) else {
            self.mirror = None;
            return;
        };
        if self.mirror.as_ref().is_none_or(|m| m.texture != id) {
            self.mirror = Some(Box::new(Mirror {
                texture: id,
                last: None,
                batch: Batches::default(),
                projection: None,
                last_projection: Mat4::IDENTITY,
            }));
        }
    }
    pub fn send_mirror(&mut self, renderer: &mut Renderer) {
        if let Some(m) = self.mirror.as_mut()
            && let Some(camera) = m.projection.take()
        {
            renderer.dress(&m.batch, camera);
        }
    }
    pub(in crate::life) fn proof(
        &mut self,
        renderer: &mut Renderer,
        ctx: &Context,
        who: u64,
        bio: &Profile,
        attire: Attire,
    ) -> (&Batches, Mat4) {
        self.start_mirror(renderer, true);
        let (id, pending) = self.dress(
            ctx,
            who,
            bio,
            attire,
            StudioView {
                angle: 0.,
                close: true,
            },
        );
        assert!(id.is_some() && !pending, "missing fitting mirror for {who}");
        let mirror = self.mirror.as_mut().unwrap();
        let camera = mirror.projection.take().expect("new fitting");
        renderer.dress(&mirror.batch, camera);
        (&mirror.batch, camera)
    }
    pub fn dress(
        &mut self,
        ctx: &Context,
        who: u64,
        bio: &Profile,
        attire: Attire,
        view: StudioView,
    ) -> (Option<TextureId>, bool) {
        let Some(m) = self.mirror.as_mut() else {
            ctx.request_repaint();
            return (None, true);
        };
        let same = m
            .last
            .as_ref()
            .is_some_and(|f| f.who == who && f.profile == *bio && f.attire == attire);
        let mut pending = false;
        if !same {
            let o = &bio.look.closet[attire as usize];
            if let Some(sculpture) = figure::ready(bio, o) {
                m.last = Some(Fit {
                    who,
                    profile: bio.clone(),
                    attire,
                    sculpture,
                    view,
                });
            } else {
                ctx.request_repaint();
                pending = true;
            }
        }
        let Some(fit) = m.last.as_mut().filter(|f| f.who == who) else {
            return (None, true);
        };
        if (!same && !pending) || fit.view != view {
            fit.view = view;
            m.last_projection = fit.stage(&mut m.batch);
            m.projection = Some(m.last_projection);
        }
        (Some(m.texture), pending)
    }
}
impl Fit {
    fn stage(&self, scene: &mut Batches) -> Mat4 {
        let profile = &self.profile;
        let outfit: &Outfit = &profile.look.closet[self.attire as usize];
        let pose = Pose::fitting();
        let model = dressed(profile, outfit, pose, self.sculpture.clone(), None);
        let k = stature(profile);
        let extra = match profile.stage() {
            Stage::Toddler => 1.43,
            Stage::Child => 1.18,
            _ => 1.,
        };
        let near = self.view.close;
        let tilt = if near { 0.026 } else { 0.043 };
        let turn = Quat::from_rotation_x(tilt) * yaw(self.view.angle);
        let (centre, height, aspect) = if near {
            (k * (1.615 - 0.027 * extra), 0.511 * k * extra, 1.)
        } else {
            let length = k * (1.95 + 0.38 * (extra - 1.));
            (0.458 * length, length, 480. / 912.)
        };
        scene.clear();
        model.emit(scene, turn, Vec3::ZERO, Vec3::ONE, None);
        // Reversed Z, orthographic, always looking towards -Z. The UI
        // crops only the empty margin and maintains this physical aspect.
        Mat4::from_translation(vec3(0., 0., 0.5))
            * Mat4::from_scale(vec3(2. / (height * aspect), 2. / height, 0.42))
            * Mat4::from_translation(vec3(0., -centre, 0.))
    }
}
