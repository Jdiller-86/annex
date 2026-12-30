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
}

impl ImageStore {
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
            m.projection = Some(fit.stage(&mut m.batch));
        }
        (Some(m.texture), pending)
    }
}
impl Fit {
    fn stage(&self, scene: &mut Batches) -> Mat4 {
        let profile = &self.profile;
        let outfit: &Outfit = &profile.look.closet[self.attire as usize];
        let pose = Pose {
            beat: 1.83,
            ..Default::default()
        };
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
            (k * (1.59 - 0.027 * extra), 0.588 * k * extra, 1.)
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
