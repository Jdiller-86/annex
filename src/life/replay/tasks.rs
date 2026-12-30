//! Check outcomes and interaction budgets using the actual hit boxes, labels
//! and tooltip strings. Simulated frame times are not player completion times.
use super::*;
use serde_json::json;

impl Session {
    pub(super) fn task(&mut self, id: &str, limit: usize, perform: impl FnOnce(&mut Self)) {
        let before = self.actions;
        perform(self);
        let inputs = self.actions - before;
        assert!(
            (1..=limit).contains(&inputs),
            "{id} took {inputs} interactions"
        );
        self.tasks
            .push(json!({"id":id,"interactions":inputs,"limit":limit}));
    }

    fn target(&mut self, hint: &str) -> Rect {
        geometry::begin();
        self.frame();
        let scene = geometry::end();
        for item in scene["controls"].as_array().unwrap() {
            let Some(h) = item["hint"].as_str() else {
                continue;
            };
            if h.lines().next().is_some_and(|s| s.starts_with(hint)) || h.contains(hint) {
                let [x, y, w, h]: [f32; 4] = serde_json::from_value(item["rect"].clone()).unwrap();
                return Rect::from_min_size(Pos2::new(x, y), egui::vec2(w, h));
            }
        }
        self.record("unexpected");
        panic!("Missing control {hint:?}");
    }
    fn icon(&mut self, hint: &str) {
        let rect = self.target(hint);
        self.click(rect.center());
    }
    pub(super) fn try_creator(&mut self) {
        let population = self.g.simulation.stats.population();
        assert!(self.g.life.world.is_none());
        self.task("start_creator", 1, |s| {
            s.press("Create a household");
            s.visible(&["Add person", "Move in"], &["Roads", "Outings"]);
        });
        self.record("03a-create");
        self.press("Add person");
        self.press("Child");
        self.press("Set family ties");
        self.record("03b-ties");
        self.press("Remove person");
        self.press("Confirm removal");
        self.press("Cancel");
        self.press("Go back");
        self.visible(&["Move in"], &["Play this home"]);
        self.key(KeyCode::Escape);
        self.press("Discard");
        self.visible(&["Play this home"], &["Move in"]);
        assert!(self.g.life.world.is_none());
        assert_eq!(self.g.simulation.stats.population(), population);
    }
    fn settle(&mut self) {
        for _ in 0..70 {
            self.g.tick(1. / 60.);
        }
        self.frame();
    }
    pub(super) fn shortcuts(&mut self) {
        use action::Act;
        let f = self.g.life.family().unwrap();
        let a = f.members[0].bio.first.clone();
        let b = f.members[1].bio.first.clone();
        let start_id = f.selected;
        let cash = f.cash;
        self.task("play", 1, |s| {
            s.icon("Play   ·   1");
            assert_eq!(s.g.speed, 1)
        });
        self.task("pause", 1, |s| {
            s.icon("Pause   ·   Space");
            assert_eq!(s.g.speed, 0)
        });
        self.task("select_resident", 1, |s| {
            s.press(&b);
            assert_ne!(s.g.life.family().unwrap().selected, start_id);
        });
        self.press(&a);
        assert_eq!(self.g.life.family().unwrap().selected, start_id);
        self.task("eat", 1, |s| {
            s.press("Hunger");
            let t = s.g.life.family().unwrap().active().task.as_ref().unwrap();
            assert_eq!(t.order.act, Act::Eat);
            assert!(t.order.on().is_some());
        });
        self.task("talk", 1, |s| {
            s.press("Social");
            let f = s.g.life.family().unwrap();
            let o = f.active().queue.front().unwrap();
            assert!(matches!(o.act, Act::Chat | Act::Call));
            let person = o.with().and_then(|id| f.person(id)).unwrap();
            assert_ne!(person.id, f.selected);
        });
        self.record("04a-queue");
        self.task("cancel_next", 1, |s| {
            s.icon("Click to remove from queue");
            let m = s.g.life.family().unwrap().active();
            assert!(m.queue.is_empty() && m.task.is_some());
        });
        self.task("cancel_current", 1, |s| {
            s.icon("Click to cancel");
            let f = s.g.life.family().unwrap();
            assert!(f.active().task.is_none());
            assert_eq!(cash, f.cash);
        });
        self.task("follow", 1, |s| {
            s.icon("Follow the selected resident");
            assert!(s.g.goal.distance <= 6.1);
        });
        self.key(KeyCode::KeyL);
        self.task("close_up", 1, |s| {
            s.icon("Close-up   ·   Z");
            s.settle();
            assert!(s.g.view(s.gpu.size).range() < 1.6);
        });
        self.record("04b-close");
        self.key(KeyCode::KeyZ);
        self.settle();
        assert!(self.g.view(self.gpu.size).range() > 6.);
        self.live();
    }
    pub(super) fn pick_parts(&mut self) {
        for (id, y, label) in [
            ("portrait_hair", 0.075, "Waves"),
            ("portrait_face", 0.14, "Features"),
            ("portrait_clothes", 0.42, "Everyday"),
        ] {
            self.task(id, 1, |s| {
                let r = s.target("Drag to turn");
                s.click(Pos2::new(r.center().x, r.top() + r.height() * y));
                s.label(label);
            });
            self.press("Identity");
        }
    }
    pub(super) fn browse(&mut self) {
        self.task("find_beds", 2, |s| {
            s.press("Uses");
            s.press("Beds");
            s.label("Seating");
            assert!(s.target("Sleep").is_positive());
        });
        self.icon("Show another row");
        self.record("12a-beds");
        self.icon("Show two rows");
        self.press("Rooms");
        self.press("Lounge");
        self.task("pin_product", 1, |s| {
            s.icon("Pin this item");
            s.label("Pinned 1");
        });
        self.press("Pinned 1");
        self.record("12b-pins");
        self.visible(&["$280"], &["$510"]);
        self.press("All");
    }
    pub(super) fn create_family(&mut self) {
        self.press("Homes");
        self.press("Nearby");
        let address = self
            .g
            .city
            .lots
            .iter()
            .filter(|l| {
                l.stage == 1
                    && Address::units(l) > 0
                    && l.residents == 0
                    && l.capacity() > 1
                    && Address::of(l, 0).residents(l) > 0
            })
            .min_by_key(|l| l.parcel.pos.distance_squared(self.g.camera.focus) as u32)
            .unwrap();
        let title = Address::of(address, 0).title();
        self.press(&title);
        self.press("Create a household");
        self.press("Suggest a name");
        let name = self.g.life.studio_profile().unwrap().name();
        self.press("Add person");
        self.press("Child");
        self.record("39-parent");
        self.task("commit_family", 1, |s| {
            s.press("Move in");
            s.live();
        });
        let f = self.g.life.family().unwrap();
        assert_eq!(f.members.len(), 2);
        assert_eq!(f.members[0].bio.name(), name);
        assert_eq!(f.members[1].work.trade, people::Trade::Student);
        let state = serde_json::to_value(&self.g.life.world).unwrap();
        self.key(KeyCode::F5);
        self.key(KeyCode::F9);
        self.live();
        assert!(state == serde_json::to_value(&self.g.life.world).unwrap());
        self.record("40-created");
    }
}

impl Session {
    pub(super) fn sculpt(&mut self) {
        self.press("Eyes & brows");
        self.task("adjust_brows", 1, |s| {
            let r = s.target("Brow arch");
            s.click(r.right_center() - egui::vec2(3., 0.));
            assert_eq!(s.g.life.studio_profile().unwrap().look.features().arch, 100);
        });
        self.record("07a-eyes");
        self.press("Nose & lips");
        self.record("07b-lips");
        self.press("Makeup");
        self.record("07c-makeup");
    }
}
