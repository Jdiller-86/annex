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
    pub(super) fn try_exterior(&mut self) {
        let start = self.g.life.build.as_ref().unwrap().cost;
        let original = self.g.life.plan().unwrap().clone();
        self.task("view_exterior", 1, |s| {
            s.press("Exterior");
            assert!(s.g.life.view.roof);
        });
        for _ in 0..18 {
            self.g.tick(0.08);
        }
        self.record("17-exterior");
        self.task("try_roof", 1, |s| {
            s.press("Hip");
            assert!(matches!(
                s.g.life.finish_sample(),
                Some(house::Change::Roof(house::Roof::Hip, _))
            ));
        });
        assert_eq!(self.g.life.plan().unwrap(), &original);
        assert_eq!(self.g.life.build.as_ref().unwrap().cost, start);
        self.record("17a-roof");
        self.icon("Ink");
        self.record("17d-tiles");
        self.press("Reset preview");
        assert!(self.g.life.finish_sample().is_none());
        self.press("Hip");
        self.icon("Ink");
        self.press("Use roof   $360");
        assert_eq!(self.g.life.plan().unwrap().roof, house::Roof::Hip);
        assert_eq!(self.g.life.build.as_ref().unwrap().cost, start + 360);
        self.icon("Undo  ·");
        assert_eq!(self.g.life.plan().unwrap(), &original);
        self.icon("Redo  ·");
        assert_eq!(self.g.life.plan().unwrap().roof, house::Roof::Hip);
        self.press("Siding");
        self.icon("Lake");
        self.record("17b-siding");
        self.press("Use siding   $215");
        assert_eq!(self.g.life.build.as_ref().unwrap().cost, start + 575);
        self.task("inspect_interior", 1, |s| {
            s.press("Look inside");
            assert!(!s.g.life.view.roof);
        });
        self.press("Buy");
        assert!(!self.g.life.view.roof);
        self.press("Build");
        assert!(self.g.life.view.roof);
        for _ in 0..18 {
            self.g.tick(0.08);
        }
        self.record("17c-committed");
        // Exercise the street mesh after a structural change. The
        // siding preview alone keeps the original city house.
        let before = self.g.life.plan().unwrap().clone();
        self.press("Rooms");
        self.press("Window");
        for _ in 0..20 {
            self.g.tick(0.08);
        }
        self.frame();
        use house::{Change, Transaction};
        let bottom = self.label("Room").y - 72.;
        let windows = &before.levels[0].walls;
        let mut choices: Vec<_> = windows
            .iter()
            .filter(|w| before.outer(0, w.edge) && w.face == house::Face::Wall)
            .filter_map(|w| {
                let edge = w.edge;
                let mut trial = Transaction::start(&before);
                let cmd = Change::Wall {
                    level: 0,
                    start: edge,
                    end: edge,
                    face: Some(house::Face::Window),
                    color: 0,
                };
                trial.apply(cmd, 500).ok()?;
                trial.ready().ok()?;
                let at = self.project(before.frame.position(edge.middle(), 0));
                let inside = at.y > 64. && at.y < bottom;
                inside.then_some((edge, at))
            })
            .collect();
        choices.sort_by_key(|(e, _)| (e.vertical, e.z, e.x));
        let (edge, point) = choices.first().copied().expect("clear exterior window");
        self.task("place_window", 1, |s| {
            s.click(point);
            let changed = s.g.life.plan().unwrap();
            assert_eq!(
                changed.levels[0].face(edge),
                Some(house::Face::Window),
                "window at {edge:?}, {:?}",
                s.g.tools.message
            );
            assert!(changed.altered && changed.finishes.is_none());
        });
        self.press("Exterior");
        for _ in 0..18 {
            self.g.tick(0.08);
        }
        self.record("17e-window");
        self.press("Gable");
        self.record("17f-gable");
        self.press("Reset preview");
        self.icon("Undo  ·");
        assert_eq!(self.g.life.plan().unwrap(), &before);
    }
    pub(super) fn try_creator(&mut self) {
        let population = self.g.simulation.stats.population();
        assert!(self.g.life.world.is_none());
        self.task("start_creator", 1, |s| {
            s.press("Create a household");
            s.visible(&["Add person", "Move in"], &["Roads", "Outings"]);
        });
        self.record("03a-create");
        self.press("Adult");
        self.press("Add person");
        self.press("Child");
        self.press("Set family ties");
        self.record("03b-ties");
        self.task("choose_parent", 2, |s| {
            s.press("Housemate");
            s.record("03c-roles");
            s.press("Parent");
            s.label("Parent");
        });
        self.press("Undo");
        self.label("Housemate");
        self.press("Redo");
        self.label("Parent");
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
        // Nine visible orders must still fit between the notebook and
        // diagnostics. Also check the layout after the toast clears.
        for need in [
            "Hunger", "Fun", "Bladder", "Energy", "Hygiene", "Health", "Social",
        ] {
            self.press(need);
        }
        let count = |s: &Self| s.g.life.family().unwrap().active().queue.len();
        assert_eq!(count(self), 8);
        self.press("Activities");
        self.key(KeyCode::F3);
        assert!(self.g.hud);
        self.g.tick(6.);
        self.record("04c-full");
        self.visible(&["Offscreen render", "Do next"], &["0 FPS"]);
        self.task("do_next", 1, |s| {
            let m = s.g.life.family().unwrap().active();
            let current = m.task.as_ref().unwrap().order;
            let mut expected = m.queue.clone();
            expected.swap(0, 1);
            s.icon("Do next   ·");
            let active = s.g.life.family().unwrap().active();
            assert_eq!(current, active.task.as_ref().unwrap().order);
            assert_eq!(active.queue, expected);
        });
        for n in (1..8).rev() {
            self.icon("Click to remove from queue");
            assert_eq!(count(self), n);
        }
        self.key(KeyCode::F3);
        self.key(KeyCode::Escape);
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
            s.press("Follow");
            assert!(s.g.goal.distance <= 6.1);
        });
        self.key(KeyCode::KeyL);
        self.task("close_up", 1, |s| {
            s.press("Close-up");
            s.settle();
            assert!(s.g.view(s.gpu.size).range() < 1.6);
        });
        self.record("04b-close");
        let mouth = self.mouth_coverage();
        self.report.last_mut().unwrap()["mouth"] = mouth;
        self.task("fit_home", 1, |s| s.press("Fit home"));
        self.settle();
        assert!(self.g.view(self.gpu.size).range() > 6.);
        self.live();
    }
    pub(super) fn pick_parts(&mut self) {
        for (id, y, label) in [
            ("portrait_hair", 0.075, "Waves"),
            ("portrait_face", 0.14, "Angular"),
            ("portrait_clothes", 0.42, "Everyday"),
            ("portrait_trousers", 0.68, "Chinos"),
            ("portrait_shoes", 0.925, "Lace-ups"),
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
    pub(super) fn tailor_sofa(&mut self) {
        self.task("open_customization", 1, |s| {
            s.press("Customize");
            s.label("Use design");
        });
        self.record("12c-customize");
        self.task("pattern_sofa", 2, |s| {
            s.press("Patterns");
            s.press("Tartan");
        });
        self.icon("Colour   ·   Indigo");
        self.record("12d-pattern");
        self.icon("Customize Frame");
        self.press("Surfaces");
        self.press("Brushed metal");
        self.icon("Colour   ·   Sand");
        self.record("12e-metal");
        self.task("turn_product", 1, |s| s.press("Turn preview"));
        self.record("12f-turned");
        self.task("use_design", 1, |s| {
            s.press("Use design");
            s.label("Customize");
        });
        self.record("12g-customized");
        self.label("Indigo");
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
        self.press("Adult");
        self.task("add_child", 1, |s| {
            s.press("Add child");
            assert_eq!(
                s.g.life.studio_profile().unwrap().stage(),
                people::Stage::Child
            );
        });
        self.press("Set family ties");
        self.label("Parent");
        self.record("39-parent");
        self.task("commit_family", 1, |s| {
            s.press("Move in");
            s.live();
        });
        let f = self.g.life.family().unwrap();
        assert_eq!(f.members.len(), 2);
        assert_eq!(f.members[0].bio.name(), name);
        assert_eq!(f.members[1].work.trade, people::Trade::Student);
        assert_eq!(
            f.members[1].bond(f.members[0].id).unwrap().relation,
            people::Kin::Parent
        );
        assert_eq!(
            f.members[0].bond(f.members[1].id).unwrap().relation,
            people::Kin::Child
        );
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
        let prior = self.g.life.studio_profile().unwrap().look.clone();
        for (name, dx, dy, label) in [
            ("portrait_eyes", -0.065, -0.04, "Eye tilt"),
            ("portrait_lips", 0., 0.090, "Mouth width"),
            ("portrait_jaw", 0., 0.16, "Face width"),
        ] {
            self.task(name, 1, |s| {
                let r = s.target("Drag to turn");
                s.click(r.center() + egui::vec2(dx, dy) * r.height());
                s.label(label);
            });
        }
        self.press("Faces");
        self.task("face_study", 1, |s| {
            s.press("Diamond");
            let mut expected = prior.clone();
            let mut f = expected.features();
            let study = people::PORTRAITS
                .iter()
                .find(|p| p.0 == "Diamond")
                .unwrap()
                .1;
            study.apply(&mut expected, &mut f);
            expected.face = Some(f);
            assert!(s.g.life.studio_profile().unwrap().look == expected);
        });
        self.record("07e-diamond");
        self.press("Undo");
        assert!(self.g.life.studio_profile().unwrap().look == prior);
        self.press("Shape");
        self.record("07f-shape");
        self.press("Eyes & brows");
        self.task("adjust_brows", 1, |s| {
            let r = s.target("Brow arch");
            s.click(r.right_center() - egui::vec2(3., 0.));
            assert_eq!(s.g.life.studio_profile().unwrap().look.features().arch, 100);
        });
        self.record("07a-eyes");
        self.task("turn_resident", 1, |s| {
            let old = s.g.life.studio_profile().unwrap().clone();
            let r = s.target("Drag to turn");
            assert!(!s.g.counts.fitted, "Redundant redraw of a still face");
            let start = r.center();
            s.cursor(start);
            s.button(true);
            for step in 1..=12 {
                let x = step as f32 * std::f32::consts::FRAC_PI_2 / (12. * 0.014);
                s.cursor(start + egui::vec2(x, 0.));
                if step > 2 {
                    assert!(s.g.counts.fitted, "Stalled rotation on step {step}");
                }
            }
            s.button(false);
            s.frame();
            s.label("Brow arch");
            assert_eq!(s.g.life.studio_profile().unwrap(), &old);
        });
        self.record("07d-profile");
        self.task("forward", 1, |s| {
            s.icon("Face forward");
            s.label("Brow arch");
        });
        self.press("Nose & lips");
        self.record("07b-lips");
        self.press("Makeup");
        self.record("07c-makeup");
    }
}

impl Session {
    pub(super) fn style_hair(&mut self) {
        use people::*;
        self.task("choose_hair", 1, |s| {
            s.press("Long layers");
            assert_eq!(s.g.life.studio_profile().unwrap().look.hair, Hair::Long);
        });
        self.task("choose_frames", 2, |s| {
            s.press("Glasses");
            s.press("Round");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.glasses,
                Glasses::Round
            );
        });
        self.record("08a-frames");
        self.press("Facial hair");
        self.record("08b-beard");
    }
    pub(super) fn dress(&mut self) {
        use people::*;
        let index = Attire::Party as usize;
        self.task("choose_top", 2, |s| {
            s.press("Occasion");
            s.press("Striped top");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.closet[index].top,
                Shirt::Stripe
            );
        });
        self.task("print_top", 2, |s| {
            s.press("Patterns");
            s.record("09e-prints");
            s.press("Plaid");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.closet[index].top_print,
                Some(Print::Check)
            );
        });
        let before = self.g.life.studio_profile().unwrap().look.closet[index];
        let top = self.label("Top");
        self.click(top + egui::vec2(108., 0.));
        self.frame();
        self.click(top + egui::vec2(177., 0.));
        self.frame();
        let after = self.g.life.studio_profile().unwrap().look.closet[index];
        assert_ne!(before.main, after.main);
        assert_eq!(after.prints().0, Print::Check);
        self.record("09f-dyed");
        self.press("Back to tops");
        self.task("choose_trousers", 2, |s| {
            s.press("Bottoms");
            s.press("Chinos");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.closet[index].bottom,
                Bottom::Cuff
            );
        });
        self.record("09a-bottoms");
        self.task("print_bottom", 2, |s| {
            s.press("Patterns");
            s.press("Herringbone");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.closet[index].bottom_print,
                Some(Print::Weave)
            );
        });
        self.record("09g-weave");
        self.icon("Turn right");
        self.record("09h-turned");
        self.icon("Face forward");
        self.key(KeyCode::Escape);
        self.label("Chinos");
        self.task("choose_shoes", 2, |s| {
            s.press("Shoes");
            s.press("Lace-ups");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.closet[index].shoes,
                Shoe::Oxford
            );
        });
        self.record("09b-shoes");
        self.task("choose_hat", 2, |s| {
            s.press("Hats");
            s.press("Baseball cap");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.closet[index].hat,
                Hat::Cap
            );
        });
        self.record("09c-hats");
        self.press("None");
        self.task("choose_accessory", 2, |s| {
            let old = s.g.life.studio_profile().unwrap().look.closet[index].watch;
            s.press("Jewelry");
            s.press("Watch");
            assert_ne!(
                s.g.life.studio_profile().unwrap().look.closet[index].watch,
                old
            );
        });
        self.task("wear_outfit", 1, |s| {
            s.press("Wear now");
            assert_eq!(
                s.g.life.studio_profile().unwrap().look.wearing,
                Attire::Party
            );
        });
        self.record("09d-accessories");
        let outfits = self.g.life.studio_profile().unwrap().look.closet;
        self.press("Copy to all outfits");
        assert_eq!(
            self.g.life.studio_profile().unwrap().look.closet,
            [outfits[index]; 5]
        );
        self.press("Undo");
        assert_eq!(self.g.life.studio_profile().unwrap().look.closet, outfits);
    }
}

impl Session {
    fn query(&mut self, hint: &str, what: &str) {
        self.icon(hint);
        // Directly feed the application's own text widget. This uses no
        // system keyboard, clipboard, focus changes or window.
        self.draw(vec![Event::Text(what.to_string())], None);
        self.actions += 1;
        self.frame();
        self.frame();
    }
    pub(super) fn find_address(&mut self, i: usize) {
        assert!(self.g.life.world.is_none());
        let lot = &self.g.city.lots[i];
        assert!(Address::units(lot) > 1);
        let address = Address::of(lot, 0);
        let first = address.label(lot);
        let next = Address::of(lot, 1).label(lot);
        let unit = Address::of(lot, 1).door(lot);
        self.task("address_search", 2, |s| {
            s.query("Search addresses", &address.title().to_lowercase());
            s.label(&first);
            s.visible(&["Play this home"], &["Roads"]);
        });
        self.record("03-search");
        self.task("pick_door", 2, |s| {
            s.icon("Choose a front door");
            s.record("03-doors");
            s.press(&unit);
            s.label(&next);
        });
        self.icon("Choose a front door");
        self.key(KeyCode::Escape);
        self.visible(&[&next, "Play this home"], &["View floor plan"]);
        self.icon("Clear search");
        self.label(&first);
        self.query("Search addresses", "no town called xyz %!!");
        self.visible(&[], &["Play this home"]);
        self.record("03-no-homes");
        self.icon("Clear search");
        self.label(&first);
        assert!(self.g.life.world.is_none());
    }
    pub(super) fn find_person(&mut self, name: &str) {
        let family = self.g.life.family().unwrap().id;
        self.task("find_person", 2, |s| {
            s.query("Search addresses", &name.to_uppercase());
            s.label("Continue household");
        });
        self.record("32a-find");
        self.icon("Clear search");
        assert_eq!(self.g.life.family().unwrap().id, family);
    }
}

impl Session {
    pub(super) fn talk_in_person(&mut self) {
        let f = self.g.life.family().unwrap();
        let lead = f.active().bio.first.clone();
        let id = f.members[1].id;
        let other = f.members[1].bio.first.clone();
        let place = self
            .g
            .life
            .view
            .handles
            .iter()
            .find(|p| p.0 == id)
            .unwrap()
            .1;
        let p = self.project(place - Vec3::Y * 0.63);
        self.task("talk_in_person", 2, |s| {
            s.click(p);
            s.record("04d-social");
            s.visible(
                &["Catch up", "Take control", "Together", "Chat"],
                &["Roads"],
            );
            s.press("Catch up");
            let current = s.g.life.family().unwrap().active().task.as_ref().unwrap();
            assert_eq!(current.order.with(), Some(id));
            assert_eq!(current.order.act, action::Act::Chat);
        });
        self.icon("Click to cancel");
        self.g.tick(0.52);
        self.click(p);
        self.press("Romance");
        let blocked = self.label("Celebrate wedding");
        self.cursor(blocked);
        self.record("04h-not-ready");
        self.label("Become close partners first");
        self.press("Together");
        self.record("04e-together");
        self.visible(&["Share a meal"], &["Catch up"]);
        self.task("choose_conversation", 2, |s| {
            s.press("Personal");
            s.record("04f-personal");
            s.press("Say thank you");
            let next = s.g.life.family().unwrap().active().task.as_ref().unwrap();
            assert_eq!(next.order.with(), Some(id));
            assert_eq!(next.order.topic, Some(family::Topic::Thank));
        });
        self.icon("Click to cancel");
        self.g.tick(0.52);
        self.task("control_in_room", 2, |s| {
            s.click(p);
            s.press("Take control");
            assert_eq!(s.g.life.family().unwrap().selected, id);
        });
        self.press(&lead);
        self.g.tick(0.52);
        self.press("People");
        self.press(&self.g.life.family().unwrap().members[1].bio.name());
        self.record("04g-contact");
        self.press("Together");
        self.visible(&["Share a meal"], &["Catch up"]);
        self.press("Chat");
        self.visible(&["Find common ground"], &[]);
        self.key(KeyCode::Escape);
        self.key(KeyCode::Escape);
        self.live();
        assert_ne!(self.g.life.family().unwrap().active().bio.first, other);
    }
}

impl Session {
    pub(super) fn try_stairs(&mut self) {
        let original = self.g.life.plan().unwrap().clone();
        let cost = self.g.life.build.as_ref().unwrap().cost;
        let level = self.g.life.shown();
        let next = original.levels.len() as u8;
        self.task("add_floor", 1, |s| {
            s.press("Add floor");
            assert_eq!(s.g.life.shown(), next - 1);
            assert_eq!(s.g.life.plan().unwrap().levels.len(), next as usize + 1);
            assert!(s.g.life.build.as_ref().unwrap().ready().is_err());
        });
        let addition = self.g.life.build.as_ref().unwrap().cost;
        for _ in 0..18 {
            self.g.tick(0.08);
        }
        self.record("15a-stair-preview");
        self.task("connect_floor", 1, |s| {
            s.press("Use stairs   $580");
            let tx = s.g.life.build.as_ref().unwrap();
            assert_eq!(tx.cost, addition + 580);
            assert_eq!(s.g.life.shown(), next);
            assert_eq!(tx.plan.items, original.items);
            let stairs = tx.plan.levels[(next - 1) as usize].stairs[0];
            let route = tx.ready().unwrap();
            assert!(route.reached(stairs.landing(next - 1, true)));
        });
        for _ in 0..18 {
            self.g.tick(0.08);
        }
        self.record("15b-connected");
        self.icon("Undo  ·");
        self.icon("Undo  ·");
        assert_eq!(self.g.life.plan().unwrap(), &original);
        assert_eq!(self.g.life.build.as_ref().unwrap().cost, cost);
        while self.g.life.shown() > level {
            let was = self.g.life.shown();
            self.icon("Down a floor");
            assert_eq!(self.g.life.shown(), was - 1);
        }
        for _ in 0..18 {
            self.g.tick(0.08);
        }
    }
}

impl Session {
    fn type_here(&mut self, words: &str) {
        assert!(
            self.g.household_typing(),
            "Search did not take the keyboard"
        );
        self.draw(vec![Event::Text(words.into())], None);
        self.actions += 1;
        self.frame();
        self.frame();
    }
    fn field_key(&mut self, key: egui::Key) {
        let event = |pressed| Event::Key {
            key,
            pressed,
            physical_key: Some(key),
            repeat: false,
            modifiers: Default::default(),
        };
        self.draw(vec![event(true)], None);
        self.draw(vec![event(false)], None);
        self.actions += 1;
        self.frame();
    }

    pub(super) fn find_action(&mut self) {
        let family = self.g.life.family().unwrap();
        let id = family.selected;
        let cash = family.cash;
        self.task("open_find", 1, |s| {
            s.press("Find");
            assert!(s.g.household_typing());
        });
        self.record("04i-find");
        self.task("ask_shower", 1, |s| {
            s.type_here("take a shower");
            s.label("Take a shower");
        });
        self.record("04j-shower");
        self.task("find_shower", 1, |s| {
            s.field_key(egui::Key::Enter);
            assert!(!s.g.household_typing());
            let t = s.g.life.family().unwrap().active().task.as_ref().unwrap();
            assert_eq!(t.order.act, action::Act::Shower);
            assert!(t.order.on().is_some());
        });
        self.icon("Cancel this action");
        self.press("Find");
        self.task("find_job", 2, |s| {
            s.type_here("get a job");
            s.press("Find a job");
            s.label("Find work");
            assert!(!s.g.household_typing());
        });
        self.record("04k-jobs");
        self.key(KeyCode::Escape);
        self.task("keyboard_find", 1, |s| {
            use crate::desktop::accept_key;
            use winit::event::ElementState;
            assert!(accept_key(
                &mut s.g,
                KeyCode::ControlLeft,
                ElementState::Pressed,
                false,
                false
            ));
            s.key(KeyCode::KeyF);
            accept_key(
                &mut s.g,
                KeyCode::ControlLeft,
                ElementState::Released,
                false,
                false,
            );
            assert!(s.g.household_typing());
        });
        let friend = &self.g.life.family().unwrap().members[1].bio;
        let (name, first) = (friend.name(), friend.first.clone());
        self.task("find_contact", 2, |s| {
            s.type_here(&format!("talk to {first}"));
            s.press(&name);
            s.label("Catch up");
        });
        self.record("04m-search-friend");
        self.key(KeyCode::Escape);
        self.key(KeyCode::Escape);
        self.press("Find");
        self.type_here("goals");
        self.field_key(egui::Key::ArrowDown);
        self.field_key(egui::Key::Enter);
        self.label("Wishes");
        self.label("Ambition");
        assert!(!self.g.household_typing());
        self.key(KeyCode::Escape);
        self.press("Find");
        self.type_here("zzzz");
        self.record("04l-unmatched");
        self.field_key(egui::Key::Escape);
        assert!(!self.g.household_typing());
        self.live();
        let f = self.g.life.family().unwrap();
        assert!(f.active().task.is_none() && f.active().queue.is_empty());
        assert_eq!((f.selected, f.cash), (id, cash));
    }
    pub(super) fn find_sofa(&mut self) {
        self.press("Find");
        self.task("find_couch", 2, |s| {
            s.type_here("buy a couch");
            s.press("Browse in Buy");
            s.label("Milo apartment sofa");
            assert!(s.g.life.build.is_some());
        });
        self.record("18a-couch");
        self.press("Cancel");
        self.live();
    }
}

impl Session {
    pub(super) fn help(&mut self) {
        let world = serde_json::to_value(&self.g.life.world).unwrap();
        self.task("help_menu", 2, |s| {
            s.press("Menu");
            s.press("How to play");
            s.label("Open activities");
        });
        self.record("04n-help");
        for (name, n) in [
            ("Camera and floors", "04o-camera"),
            ("Meals and needs", "04p-meals"),
            ("Change a plan", "04q-plan"),
            ("Talk to someone", "04r-talk"),
            ("Jobs and spending", "04s-jobs"),
            ("Change a look", "04t-style"),
            ("Furnish a room", "04u-furniture"),
            ("Build a doorway", "04v-building"),
            ("Return to the city", "04w-mode"),
        ] {
            self.press(name);
            self.record(n);
        }
        self.key(KeyCode::Escape);
        self.label("How to play");
        self.key(KeyCode::Escape);
        self.live();
        self.task("help_key", 1, |s| {
            s.key(KeyCode::Slash);
            s.label("Open activities");
        });
        self.task("help_camera", 2, |s| {
            s.press("Camera and floors");
            s.press("Show camera keys");
            s.label("Follow selected");
        });
        self.key(KeyCode::Escape);
        self.key(KeyCode::Slash);
        self.task("help_food", 2, |s| {
            s.press("Meals and needs");
            s.press("Find food");
            s.label("Cook a meal");
            assert!(s.g.household_typing());
        });
        self.record("04x-food");
        self.field_key(egui::Key::Escape);
        self.live();
        assert!(!self.g.household_typing());
        assert_eq!(
            serde_json::to_value(&self.g.life.world).unwrap(),
            world,
            "The guide should leave the simulation alone"
        );
    }
}
