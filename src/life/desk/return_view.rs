//! A camera belongs to a household. A menu, placement ghost and
//! unfinished edit never follow the player between modes.
use super::*;
use crate::camera::Camera;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(in crate::life) struct Bookmark {
    camera: Camera,
    floor: u8,
    resident: Id,
    view: HomeView,
}
impl Bookmark {
    pub(in crate::life) fn valid(self, f: &Household) -> bool {
        self.camera.valid() && usize::from(self.floor) < f.house.levels.len() && self.view.valid()
    }
}
impl Life {
    pub(in crate::life) fn restore_view(&mut self, v: HomeView, camera: Camera) {
        self.desk.apply_view(v, camera, &mut self.view);
    }
}
impl Desk {
    pub(in crate::life) fn view_options(&self, l: &Life) -> HomeView {
        let follow = self.follow && !l.view.roof;
        HomeView {
            follow,
            automatic: follow && self.shot.is_some(),
            walls: l.view.walls,
            inside: if l.view.roof { self.inside } else { None },
        }
    }
    fn apply_view(&mut self, v: HomeView, camera: Camera, view: &mut draw::Sight) {
        view.walls = v.walls;
        self.follow = v.follow;
        self.shot = (v.automatic && camera.distance <= 4.5).then(|| close::Shot::resume(camera));
        view.roof = v.inside.is_some();
        self.inside = v.inside;
    }
    pub(super) fn capture(&self, g: &Game) -> Option<(Address, Bookmark)> {
        let f = g.life.family()?;
        let view = self.view_options(&g.life);
        let mark = Bookmark {
            camera: g.goal,
            floor: g.life.floor(),
            resident: f.selected,
            view,
        };
        mark.valid(f).then_some((f.address, mark))
    }
    pub(super) fn go_back(&mut self, g: &mut Game) {
        let Some(w) = &mut g.life.world else { return };
        if let Some((addr, mark)) = self.suspended.take()
            && let Some(i) = w.at(addr)
        {
            let former = &mut w.families[i];
            if mark.valid(former) {
                former.bookmark = Some(mark);
            }
        }
        if let Some(mark) = w.live_mut().and_then(|f| f.bookmark.take()) {
            self.recall(g, mark, true);
        }
    }
    pub(super) fn resume_camera(&mut self, g: &mut Game) {
        if let Some((addr, mark)) = self.suspended.take()
            && g.life.family().is_some_and(|f| f.address == addr)
            && (mark.view.follow || mark.view.inside.is_some() || mark.camera.distance < 7.)
        {
            self.recall(g, mark, false)
        }
    }
    pub(super) fn frame_person(&mut self, g: &mut Game) -> Why {
        let f = g.life.family().ok_or("Choose a household")?;
        if f.active().task.as_ref().is_some_and(|t| t.away()) {
            return Err("This resident is away from home");
        }
        let shot = close::Shot::start(f, g.life.view.subject);
        self.roof(g, false);
        self.follow = true;
        g.goal.distance = 4.;
        self.focus(g, false);
        shot.apply(&mut g.goal);
        self.shot = Some(shot);
        Ok(())
    }
    /// Keep the player's composition when both people fit. Bring a new
    /// selection into view once if another floor or a panel hides them.
    pub(super) fn reveal(&mut self, g: &mut Game, id: Id, center: bool) {
        let hidden = g.life.view.roof || !self.on_screen(g, id);
        self.roof(g, false);
        if g.life
            .family()
            .unwrap()
            .active()
            .task
            .as_ref()
            .is_some_and(|t| t.away())
        {
            self.shot = None;
            self.follow = false;
            return;
        }
        if self.follow && self.shot.is_some() && g.goal.distance < 4.2 {
            let _ = self.frame_person(g);
        } else if center || self.follow {
            let start = !self.follow;
            self.follow = true;
            self.focus(g, start);
        } else if hidden {
            self.focus(g, false);
        }
    }
    fn on_screen(&self, g: &Game, id: Id) -> bool {
        let Some(&(_, head)) = g.life.view.handles.iter().find(|a| a.0 == id) else {
            return false;
        };
        if g.window.contains(&0) {
            return false;
        }
        let clip = g.view(g.window).vp * head.extend(1.);
        if clip.w <= 0. {
            return false;
        }
        let dim = vec2(g.window[0] as f32, g.window[1] as f32) / g.tools.pixels;
        let p = pt(
            (1. + clip.x / clip.w) * dim.x * 0.5,
            (1. - clip.y / clip.w) * dim.y * 0.5,
        );
        let layout = controls::Layout::new(rect(0., 0., dim.x, dim.y));
        let left = if self.pane == Pane::None {
            0.
        } else {
            layout.tray.right()
        };
        p.x > left + 24.
            && p.x < layout.camera.left() - 24.
            && p.y > controls::HEADER + 12.
            && p.y < dim.y - controls::HEIGHT - 54.
    }
    fn recall(&mut self, g: &mut Game, mark: Bookmark, arriving: bool) {
        let Some(w) = g.life.world.as_mut() else {
            return;
        };
        let Some(f) = w.live() else { return };
        // Choosing a different resident from Homes has priority. A
        // followed resident may also have gone out since the last visit.
        if !mark.valid(f)
            || mark.resident != f.selected
            || (mark.view.follow && !f.at_home(f.selected, w.clock.now))
        {
            return;
        }
        let mut camera = mark.camera;
        let mut floor = mark.floor;
        if mark.view.follow {
            let spot = f.active().at;
            floor = spot.level;
            camera.focus = f.house.frame.locate(spot.point());
        }
        w.active.as_mut().unwrap().floor = floor;
        self.apply_view(mark.view, camera, &mut g.life.view);
        if arriving {
            g.jump_to_view(camera)
        } else {
            g.goal = camera
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::tests::town;
    use winit::keyboard::KeyCode::*;
    #[test]
    fn city_and_household_keep_separate_cameras_across_saves() {
        let mut g = town();
        let city = g
            .life
            .world
            .as_ref()
            .unwrap()
            .active
            .as_ref()
            .unwrap()
            .city_view;
        g.key(KeyV);
        let walls = g.life.view.walls;
        g.key(KeyZ);
        let lens = g.goal;
        assert!(g.life.desk.shot.is_some() && g.life.desk.follow);
        // Save before the camera finishes moving into the close-up.
        g.save();
        g.key(KeyZ);
        g.restore(false).unwrap();
        assert_eq!(g.goal, lens);
        assert!(g.life.desk.shot.is_some() && g.life.desk.follow);
        std::fs::remove_file(g.slots.path()).unwrap();
        g.key(F1);
        assert!(!g.life.playing());
        assert_eq!(city, g.camera);
        let mut changed = city;
        changed.yaw += 0.61;
        g.jump_to_view(changed);
        g.save();
        let path = g.slots.path();
        let bytes = std::fs::read(&path).unwrap();
        g.restore(false).unwrap();
        g.key(F1);
        assert!(g.life.desk.follow && g.life.desk.shot.is_some());
        assert_eq!(g.life.view.walls, walls);
        assert_eq!(g.camera.distance, lens.distance);
        assert!((g.camera.yaw - lens.yaw).abs() < 0.0001);
        assert!(g.life.desk.pane == Pane::None && g.life.desk.pop.is_none());
        g.key(F1);
        assert_eq!(g.camera, changed);
        let mut old: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let member = old["households"]["families"][0].as_object_mut().unwrap();
        assert!(member.remove("bookmark").is_some());
        std::fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        g.restore(false).unwrap();
        g.key(F1);
        assert!(g.life.playing() && !g.life.desk.follow);
        assert!(g.camera.distance > 6.);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn leave_the_house_and_return_to_the_same_floor_and_walls() {
        let mut g = town();
        g.key(KeyV);
        g.key(PageUp);
        let floor = g.life.floor();
        let walls = g.life.view.walls;
        g.goal.pitch = 0.53;
        g.goal.distance = 9.25;
        let inside = g.goal;
        g.key(KeyX);
        let outside = g.goal;
        assert!(g.life.view.roof);
        g.key(F1);
        let saved = g.life.world.as_ref().unwrap().clone();
        saved.validate(&g.city, g.hour).unwrap();
        for invalid in 0..3 {
            let mut bad = saved.clone();
            let view = bad.families[0].bookmark.as_mut().unwrap();
            match invalid {
                0 => view.floor = 99,
                1 => view.camera.distance = -3.,
                _ => view.view.inside.as_mut().unwrap().yaw = f32::NAN,
            }
            assert!(bad.validate(&g.city, g.hour).is_err());
        }
        g.key(F1);
        assert_eq!(g.goal, outside);
        assert!(g.life.view.roof && g.life.view.walls == walls);
        g.key(KeyX);
        assert_eq!(g.goal, inside);
        assert_eq!(g.life.floor(), floor);
    }

    #[test]
    fn an_edit_from_close_up_allows_floor_work_and_preserves_follow() {
        let mut g = town();
        g.key(KeyZ);
        let goal = g.goal;
        g.key(KeyF);
        assert!(g.life.build.is_some() && g.goal.distance > 6.);
        g.key(Escape);
        assert!(g.life.build.is_none());
        assert!(g.life.desk.follow);
        assert_eq!(g.goal, goal);
        g.switch_mode(true);
        g.key(F1);
        assert!(g.life.playing() && g.life.desk.follow);
    }
}
