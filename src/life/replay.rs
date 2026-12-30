//! Windowless play-through. Only the spectator camera and elapsed time are
//! scripted outside the normal controls. Labels are read from egui's output
//! so this checks the controls a player actually sees at each UI scale.
use super::*;
use crate::{game::Options, render::Renderer};
use egui::{Context, Event, PointerButton, Pos2, RawInput, Rect};
use glam::{Vec3, vec2};
use std::{
    fs,
    path::{Path, PathBuf},
};
use winit::keyboard::KeyCode;

mod activities;
pub(crate) mod crossings;
#[cfg(test)]
pub(super) use activities::buy;
pub(super) mod geometry;
mod people_review;
mod tasks;

/// The raw world colour target is RGBA8. Only the gap between the highest
/// wave and the strongest road reflection can identify a resident.
fn person_pixel(material: u8) -> bool {
    (126..=141).contains(&material)
}

#[derive(Default)]
struct Labels(Vec<(String, Rect)>);

impl egui::Plugin for Labels {
    fn debug_name(&self) -> &'static str {
        "Household replay"
    }
    fn output_hook(&mut self, _: &Context, output: &mut egui::FullOutput) {
        geometry::output(&output.shapes);
        self.0.clear();
        for clipped in &output.shapes {
            if let egui::Shape::Text(t) = &clipped.shape {
                let r = t.visual_bounding_rect().intersect(clipped.clip_rect);
                if r.is_positive() {
                    self.0.push((t.galley.text().to_owned(), r));
                }
            }
        }
    }
}

struct Session {
    g: Game,
    gpu: Renderer,
    ctx: Context,
    folder: PathBuf,
    frames: u64,
    actions: usize,
    report: Vec<serde_json::Value>,
    tasks: Vec<serde_json::Value>,
}

impl Session {
    fn new(mut opts: Options, folder: PathBuf) -> Self {
        fs::create_dir_all(&folder).expect("create evidence directory");
        let saves = crate::verify::fresh_save_dir(&folder);
        practice::town(&mut opts, &saves);
        let mut g = Game::new(&opts);
        g.set_speed(0);
        let gpu = pollster::block_on(Renderer::new(None, opts.size, &g.land, false));
        let ctx = Context::default();
        ctx.add_plugin(Labels::default());
        Self {
            g,
            gpu,
            ctx,
            folder,
            frames: 0,
            actions: 0,
            report: vec![],
            tasks: vec![],
        }
    }
    fn draw(&mut self, events: Vec<Event>, image: Option<&Path>) {
        let raw = RawInput {
            events,
            time: Some(self.frames as f64 / 60.),
            ..Default::default()
        };
        self.g.draw(&mut self.gpu, &self.ctx, raw, image);
        assert!(self.g.rendered);
        self.frames += 1;
    }
    fn frame(&mut self) {
        self.draw(vec![], None);
    }
    fn record(&mut self, name: &str) {
        for _ in 0..10 {
            self.frame()
        }
        self.record_frame(name);
    }
    fn record_frame(&mut self, name: &str) {
        let file = self.folder.join(format!("{name}.png"));
        geometry::begin();
        self.draw(vec![], Some(&file));
        let ui = geometry::end();
        let f = self.g.life.family();
        let labels = self
            .ctx
            .plugin::<Labels>()
            .lock()
            .0
            .iter()
            .map(|x| x.0.clone())
            .collect::<Vec<_>>();
        self.report.push(serde_json::json!({
            "scene":name, "window":self.gpu.size, "points_per_pixel":1./self.g.tools.pixels,"ui":ui, "population": self.g.simulation.stats.population(),
            "mode": if f.is_some() {"household"} else {"city"},
            "tick": self.g.city.tick,
            "minute": self.g.life.world.as_ref().map(|w|w.clock.now),
            "members":f.map(|h|h.members.len()), "cash":f.map(|h|h.cash),
            "floor":self.g.life.shown(),
            "items":self.g.life.plan().map(|h|h.items.len()),
            "draws":self.g.counts.draws,
            "arriving":self.g.life.arriving,
            "portraits":f.map(|f| f.members.iter().filter(|p|self.g.life.desk.images.portrait_ready(p.id)).count()),
            "missing":self.g.life.view.missing,
            "labels":labels
        }));
        println!("Recorded {name}  ({} actions)", self.actions);
        fs::write(
            self.folder.join("replay.json"),
            serde_json::to_vec_pretty(&self.report).unwrap(),
        )
        .unwrap();
    }
    fn key(&mut self, k: KeyCode) {
        use crate::desktop::accept_key;
        use winit::event::ElementState;
        if accept_key(&mut self.g, k, ElementState::Pressed, false, false) {
            self.g.key(k);
        }
        accept_key(&mut self.g, k, ElementState::Released, false, false);
        self.actions += 1;
        self.frame();
        self.frame();
    }
    fn cursor(&mut self, pos: Pos2) {
        let xy = vec2(pos.x, pos.y) * self.g.tools.pixels;
        assert!(
            xy.min_element() >= 0.
                && xy.x < self.gpu.size[0] as f32
                && xy.y < self.gpu.size[1] as f32,
            "offscreen {xy:?}"
        );
        self.g.motion(xy, self.gpu.size);
        self.draw(vec![Event::PointerMoved(pos)], None);
    }
    fn button(&mut self, pressed: bool) {
        let p = self.g.cursor / self.g.tools.pixels;
        self.g.mouse(pressed, self.gpu.size);
        self.draw(
            vec![Event::PointerButton {
                pos: Pos2::new(p.x, p.y),
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }],
            None,
        );
        if !pressed {
            self.actions += 1;
        }
    }
    fn click(&mut self, pos: Pos2) {
        self.cursor(pos);
        self.button(true);
        self.button(false);
        self.frame();
        self.frame();
    }
    fn find(&self, label: &str) -> Option<Pos2> {
        self.ctx
            .plugin::<Labels>()
            .lock()
            .0
            .iter()
            .rev()
            .find(|(t, _)| t == label)
            .map(|(_, r)| r.center())
    }
    fn label(&mut self, label: &str) -> Pos2 {
        self.find(label).unwrap_or_else(|| {
            self.record("unexpected");
            let labels = self
                .ctx
                .plugin::<Labels>()
                .lock()
                .0
                .iter()
                .map(|x| x.0.clone())
                .collect::<Vec<_>>();
            panic!("Missing {label:?} among {labels:?}");
        })
    }
    fn press(&mut self, label: &str) {
        let pos = self.label(label);
        self.click(pos);
    }
    fn visible(&mut self, required: &[&str], absent: &[&str]) {
        for s in required {
            self.label(s);
        }
        for s in absent {
            assert!(self.find(s).is_none(), "unexpected control {s}")
        }
    }
    fn project(&self, p: Vec3) -> Pos2 {
        let v = self.g.view(self.gpu.size);
        let q = v.vp * p.extend(1.);
        assert!(q.w > 0.);
        let [w, h] = self.gpu.size.map(|s| s as f32 / self.g.tools.pixels);
        Pos2::new((1. + q.x / q.w) * w * 0.5, (1. - q.y / q.w) * h * 0.5)
    }
    fn live(&mut self) {
        self.visible(
            &["Build", "Buy", "Activities", "Edit people", "Homes"],
            &[
                "Roads",
                "Zones",
                "Map",
                "Problems",
                "City",
                "Info views",
                "Manage city",
            ],
        );
        assert!(self.g.life.playing() && self.g.life.build.is_none());
    }
    fn city(&mut self) {
        self.visible(
            &["Roads", "Zones", "Problems", "Map"],
            &[
                "Buy",
                "Activities",
                "Edit people",
                "Follow",
                "Outings",
                "Household",
            ],
        );
        assert!(!self.g.life.playing());
    }
    fn start(&mut self) {
        self.g.show_menu(crate::hud::Menu::Title);
        self.record("00-title");
        self.visible(
            &["New city", "New household", "Settings"],
            &["Continue", "Roads", "Buy"],
        );
        self.press("Settings");
        self.record("00-settings");
        self.press("Back");
        self.task("new_household", 1, |s| {
            s.press("New household");
            s.visible(
                &["Play this home", "Play as", "Create a household"],
                &["Roads", "Activities"],
            );
        });
        self.record("00-homes");
        self.key(KeyCode::Escape);
        self.city();
        assert!(self.g.life.world.is_none());
        let i = self
            .g
            .city
            .lots
            .iter()
            .enumerate()
            .filter(|(_, l)| l.stage == 1 && Address::units(l) > 0)
            .max_by_key(|(_, l)| {
                l.occupied.min(6) * 1000 + (l.plan().width * l.plan().depth) as u32
            })
            .unwrap()
            .0;
        let c = crate::camera::Camera {
            focus: self.g.city.lots[i].parcel.pos,
            distance: 113.,
            pitch: 0.83,
            yaw: 0.63,
        };
        self.g.jump_to_view(c);
        self.record("01-city");
        self.city();
        self.task("find_household", 2, |s| {
            s.press("Menu");
            s.record("02-paused");
            s.press("Play a household    ·    F1");
            s.label("Create a household");
        });
        self.record("03-directory");
        self.find_address(i);
        self.try_creator();
        let draft = self.g.new_roster(i, 0, false).unwrap().draft;
        let other = &draft.members[1];
        self.task("pick_resident", 1, |s| {
            s.press(&other.bio.name());
            s.label(&format!(
                "{}   ·   Goal   {}",
                other.bio.first,
                other.bio.dream.name()
            ));
            assert!(s.g.life.world.is_none());
        });
        self.record("03d-resident");
        self.task("play_home", 1, |s| {
            s.press("Play this home");
            s.live()
        });
        let f = self.g.life.family().unwrap();
        assert_eq!(f.active().bio, other.bio);
        assert_eq!(f.active().work.trade, other.work.trade);
        assert_eq!(f.cash, draft.cash);
        self.press(&draft.active().bio.first);
        self.record("04-live");
        self.check_glazing();
        self.live();
        self.help();
        assert_eq!(
            self.g.life.family().unwrap().address.find(&self.g.city),
            Some(i)
        );
        self.shortcuts();
        self.talk_in_person();
        self.find_action();
        self.key(KeyCode::PageUp);
        self.record("05-upstairs");
        self.key(KeyCode::PageDown);
        self.task("open_studio", 1, |s| {
            s.press("Edit people");
            s.label("Identity");
        });
        self.record("06-identity");
        self.pick_parts();
        let look = self.g.life.family().unwrap().active().bio.look.clone();
        self.press("New look");
        let changed = self.g.life.studio_profile().unwrap().look.clone();
        assert!(look != changed);
        self.task("undo_look", 1, |s| {
            s.press("Undo");
            assert!(s.g.life.studio_profile().unwrap().look == look);
        });
        self.task("redo_look", 1, |s| {
            s.press("Redo");
            assert!(s.g.life.studio_profile().unwrap().look == changed);
        });
        for (tab, file) in [
            ("Face", "07-face"),
            ("Hair", "08-hair"),
            ("Clothes", "09-clothes"),
            ("Traits", "10-traits"),
            ("Family", "11-family"),
        ] {
            self.press(tab);
            self.record(file);
            match tab {
                "Face" => self.sculpt(),
                "Hair" => self.style_hair(),
                "Clothes" => self.dress(),
                _ => {}
            }
        }
        self.press("Apply household");
        self.live();
        let applied = &self.g.life.family().unwrap().active().bio.look;
        assert!(*applied != look);
        assert_eq!(applied.features().arch, 100);
        assert_eq!(applied.wearing, people::Attire::Party);
        assert_eq!(
            applied.closet[applied.wearing as usize].prints(),
            (people::Print::Check, people::Print::Weave)
        );
        assert_eq!(
            applied.closet[applied.wearing as usize].top,
            people::Shirt::Stripe
        );
    }
}

impl Session {
    fn furnish(&mut self) {
        use house::{Change, Face, Item, Spot, Transaction};
        let f = self.g.life.family().unwrap();
        let (cash, items) = (f.cash, f.house.items.len());
        self.task("open_buy", 1, |s| {
            s.press("Buy");
            s.label("Search all");
        });
        self.record("12-buy");
        self.browse();
        self.press("Search all");
        self.draw(vec![Event::Text("Milo apartment".into())], None);
        self.frame();
        self.press("$280");
        self.tailor_sofa();
        let h = self.g.life.plan().unwrap();
        let sofa = (0..2 * h.depth)
            .flat_map(|z| (0..2 * h.width).map(move |x| Spot::new(x, z, 0)))
            .map(|s| Item::new(0, catalogue::Product::StudioSofa, s, 0, 10))
            .filter(|it| h.can_place(*it).is_ok())
            .find(|it| {
                let mut test = Transaction::start(h);
                test.apply(Change::Buy(*it), cash).is_ok() && test.ready().is_ok()
            })
            .expect("free floor space");
        let p = self.project(h.frame.position(sofa.center(), 0));
        self.cursor(p);
        self.record("13-place");
        self.click(p);
        assert_eq!(
            self.g.life.plan().unwrap().items.len(),
            items + 1,
            "{}",
            self.g.tools.message
        );
        let purchased = self.g.life.plan().unwrap().items.last().unwrap();
        assert_eq!(
            purchased.product, sofa.product,
            "the highlighted item is the item bought"
        );
        assert_eq!(purchased.at, sofa.at, "pointer and projection agree");
        assert_eq!(purchased.look.0[0].unwrap().stuff, style::Stuff::Tartan);
        assert_eq!(purchased.look.0[0].unwrap().rgb, [49, 65, 94]);
        assert_eq!(purchased.look.0[1].unwrap().stuff, style::Stuff::Metal);
        assert_eq!(purchased.look.0[1].unwrap().rgb, [207, 169, 118]);
        assert_eq!(
            self.g.life.build.as_ref().unwrap().cost,
            sofa.product.spec().price
        );
        self.g.keys.insert(KeyCode::ControlLeft);
        self.key(KeyCode::KeyZ);
        assert_eq!(self.g.life.plan().unwrap().items.len(), items);
        self.key(KeyCode::KeyY);
        self.g.keys.remove(&KeyCode::ControlLeft);
        assert_eq!(self.g.life.plan().unwrap().items.len(), items + 1);
        let saved = *self.g.life.plan().unwrap().items.last().unwrap();
        let center = self.project(
            self.g
                .life
                .plan()
                .unwrap()
                .frame
                .position(saved.center(), 0)
                + Vec3::Y * 0.432,
        );
        self.task("store_sofa", 2, |s| {
            s.press("Store");
            s.click(center);
            assert!(
                s.g.life
                    .plan()
                    .unwrap()
                    .item(saved.id)
                    .unwrap()
                    .at
                    .is_none()
            );
        });
        self.press("Stored 1");
        self.record("13a-storage");
        self.press("Owned");
        self.press("Customize");
        self.press("Reset all");
        self.press("Back to shop");
        assert_eq!(
            self.g.life.plan().unwrap().item(saved.id).unwrap().look,
            saved.look
        );
        self.press("Customize");
        self.press("Use design");
        self.click(p);
        assert_eq!(self.g.life.plan().unwrap().item(saved.id), Some(&saved));
        self.task("restyle_in_place", 1, |s| {
            s.press("Customize");
            s.label("No extra cost");
        });
        self.press("Patterns");
        self.press("Gingham");
        self.record("13b-in-place");
        self.key(KeyCode::Escape);
        assert_eq!(self.g.life.plan().unwrap().item(saved.id), Some(&saved));
        self.task("switch_build", 1, |s| {
            s.press("Build");
            s.label("Wall");
        });
        self.record("14-build");
        self.press("Wall");
        let h = self.g.life.plan().unwrap();
        let edge = h
            .bounds_edges()
            .find(|e| {
                if h.levels[0].face(*e).is_some() || e.tiles().iter().any(|&t| h.tile(0, t) == 0) {
                    return false;
                }
                let mut test = Transaction::start(h);
                [Face::Wall, Face::Door].into_iter().all(|face| {
                    test.apply(
                        Change::Wall {
                            level: 0,
                            start: *e,
                            end: *e,
                            face: Some(face),
                            color: 10,
                        },
                        cash,
                    )
                    .is_ok()
                        && test.ready().is_ok()
                })
            })
            .expect("clear wall space");
        let p = self.project(h.frame.position(edge.middle(), 0));
        self.click(p);
        assert_eq!(
            self.g.life.plan().unwrap().levels[0].face(edge),
            Some(Face::Wall),
            "{}",
            self.g.tools.message
        );
        self.press("Door");
        self.click(p);
        assert_eq!(
            self.g.life.plan().unwrap().levels[0].face(edge),
            Some(Face::Door)
        );
        self.press("Levels");
        self.record("15-levels");
        self.try_stairs();
        self.press("Surfaces");
        let plan = self.g.life.plan().unwrap();
        let room = plan
            .rooms(0)
            .into_iter()
            .find(|room| room.name() == "Bath")
            .unwrap();
        let [x, z] = room.tiles[0];
        let pos = self.project(plan.frame.position(vec2(x as f32 + 0.5, z as f32 + 0.5), 0));
        self.press("Slate");
        self.press("Floor room");
        self.cursor(pos);
        self.record("16-finishes");
        self.click(pos);
        self.press("Paper room");
        self.click(pos);
        let plan = self.g.life.plan().unwrap();
        assert!(room.tiles.iter().all(|&t| plan.tile(0, t) == 9));
        for (index, side) in room.boundary {
            let w = plan.levels[0].walls[index];
            let [x, z] = w.edge.tiles()[usize::from(side)];
            assert_eq!(w.color_at(vec2(x as f32 + 0.5, z as f32 + 0.5)), 10);
        }
        self.try_exterior();
        let cost = self.g.life.build.as_ref().unwrap().cost;
        assert!(cost > 280);
        self.press("Apply & play");
        for _ in 0..18 {
            self.g.tick(0.08);
        }
        assert!(!self.g.life.view.roof);
        self.live();
        let f = self.g.life.family().unwrap();
        assert_eq!(f.cash, cash - cost);
        assert_eq!(f.house.roof, house::Roof::Hip);
        assert!(f.house.altered);
        assert_eq!(f.house.items.len(), items + 1);
        assert_eq!(f.house.item(saved.id), Some(&saved));
        assert_eq!(f.house.levels[0].face(edge), Some(Face::Door));
        self.record("18-renovated");
        self.find_sofa();
    }
    fn play(&mut self) {
        for (tab, file) in [
            ("Activities", "19-activities"),
            ("Outings", "20-outings"),
            ("People", "21-people"),
            ("Goals", "22-goals"),
            ("Work", "23-work"),
            ("Budget", "24-budget"),
            ("Journal", "25-journal"),
            ("Home", "26-home"),
        ] {
            self.press(tab);
            self.record(file);
            if tab == "Outings" {
                self.press("Route");
                self.record("20a-route");
                self.visible(&["Add to plan"], &["Roads"]);
            }
            if tab == "Work" && self.find("Approach").is_some() {
                self.press("Approach");
                self.press("Get to know people");
                self.record("23a-approach");
                self.press("Steady pace");
                self.press("Projects");
                self.record("23b-projects");
                self.press("Take project");
                self.record("23c-commitment");
                self.visible(&["Plan next step"], &[]);
                self.press("Current");
            }
            if tab == "Goals" {
                self.press("Pin 3 days");
                self.visible(&["Pinned"], &[]);
                assert!(
                    self.g
                        .life
                        .family()
                        .unwrap()
                        .active()
                        .wishes
                        .list
                        .iter()
                        .any(|w| w.kept)
                );
                self.press("Ambition");
                self.record("22a-ambition");
                self.press("Skills");
                self.record("22b-skills");
                self.press("Cooking");
                self.record("22d-cooking-journal");
                self.press("Rewards");
                self.record("22c-rewards");
            }
        }
        self.press("Rooms");
        self.record("26a-rooms");
        let lighting = |g: &Game| {
            g.life
                .family()
                .unwrap()
                .house
                .items
                .iter()
                .filter(|it| it.on)
                .count()
        };
        let before = lighting(&self.g);
        self.press("Turn off");
        assert!(lighting(&self.g) < before);
        self.press("Turn on");
        assert_eq!(lighting(&self.g), before);
        self.key(KeyCode::Escape);
        let house = &self.g.life.family().unwrap().house;
        let cooking = house
            .items
            .iter()
            .find(|i| i.form() == catalogue::Form::Cooker && i.at.is_some_and(|s| s.level == 0))
            .unwrap();
        let pos = house.frame.position(cooking.center(), 0) + Vec3::Y * 0.92;
        let p = self.project(pos);
        self.click(p);
        self.record("27-orders");
        self.press("Cook a meal");
        self.key(KeyCode::Space);
        assert_eq!(self.g.speed, 1);
        let mut done = false;
        for _ in 0..75 {
            for _ in 0..5 {
                self.g.tick(0.2);
            }
            let active = self.g.life.family().unwrap().active();
            if active
                .task
                .as_ref()
                .is_some_and(|t| t.order.act == action::Act::Meal && t.started)
            {
                done = true;
                break;
            }
        }
        assert!(done, "cook reached the kitchen");
        self.key(KeyCode::Space);
        self.record("28-cooking");
        let state = serde_json::to_value(&self.g.life.world).unwrap();
        self.key(KeyCode::F5);
        assert!(self.g.slots.path().is_file(), "{}", self.g.tools.message);
        self.press("Menu");
        self.visible(
            &["Save game", "Resume"],
            &["New city", "Save city", "Roads", "Buy"],
        );
        self.record("29-pause");
        self.press("Settings");
        self.visible(
            &["Interface size", "Autosave", "Back"],
            &["Tutorial for new cities", "Problem markers"],
        );
        self.record("29a-settings");
        self.press("Back");
        self.press("Load game");
        self.record("29b-load");
        self.press("Back");
        self.press("Save game");
        self.record("29c-save");
        self.press("Back");
        self.press("Resume");
        self.key(KeyCode::KeyZ);
        for _ in 0..30 {
            self.g.tick(0.1);
            self.frame();
        }
        let close = self.g.goal;
        assert!(self.g.life.desk.follow);
        assert_eq!(close.distance, 4.);
        self.hover_in_close_up();
        self.press("Menu");
        self.press("Manage city");
        self.city();
        self.record("30-city");
        self.key(KeyCode::F1);
        self.live();
        for _ in 0..30 {
            self.g.tick(0.1);
            self.frame();
        }
        assert!(self.g.life.desk.follow);
        assert_eq!(self.g.goal.distance, close.distance);
        assert!((self.g.goal.yaw - close.yaw).abs() < 0.01);
        assert!(self.g.goal.focus.distance(close.focus) < 0.18);
        self.record("30b-resume-cook");
        let cook = self.g.life.family().unwrap().selected;
        self.key(KeyCode::BracketRight);
        assert_ne!(self.g.life.family().unwrap().selected, cook);
        assert_eq!(self.g.goal.distance, 4.);
        let playing = serde_json::to_value(&self.g.life.world).unwrap();
        self.press("Menu");
        self.press("Quit");
        self.record("30a-quit");
        self.press("Keep playing");
        self.live();
        self.key(KeyCode::F9);
        self.record("31-reload");
        self.press("Cancel");
        self.live();
        assert_eq!(playing, serde_json::to_value(&self.g.life.world).unwrap());
        self.key(KeyCode::F9);
        if self.g.slots.replacement.is_some() {
            self.press("Discard and load");
        }
        self.live();
        assert!(
            state == serde_json::to_value(&self.g.life.world).unwrap(),
            "same state after reload"
        );
        self.record("32-restored");
    }
    fn hover_in_close_up(&mut self) {
        // Compare the raw 3D surface at an identical instant. A cursor
        // over the resident should accent the rim, never tint the face.
        self.cursor(Pos2::new(29., 30.));
        for _ in 0..4 {
            self.frame();
        }
        let subject = self.g.life.view.subject.unwrap();
        let person = action::Target::Person(subject.id);
        assert_ne!(self.g.life.view.hover, Some(person));
        let before = self.gpu.world_rgba();
        self.cursor(self.project(subject.head.lerp(subject.root, 0.18)));
        self.record("29d-follow-cook");
        assert_eq!(self.g.life.view.hover, Some(person));
        let after = self.gpu.world_rgba();
        let mut pixels = 0;
        let mut changed = 0;
        let mut strong = 0;
        let mut sum = 0u64;
        assert_eq!(before.len(), after.len());
        for (a, b) in before
            .as_chunks::<4>()
            .0
            .iter()
            .zip(after.as_chunks::<4>().0)
        {
            if person_pixel(a[3]) && person_pixel(b[3]) {
                let delta = (0..3).map(|c| a[c].abs_diff(b[c]) as u64).sum::<u64>();
                pixels += 1;
                sum += delta;
                changed += u32::from(delta >= 6);
                strong += u32::from(delta >= 60);
            }
        }
        let mae = sum as f64 / (3. * pixels as f64);
        let stats =
            serde_json::json!({"pixels":pixels,"changed":changed,"strong":strong,"mean":mae});
        println!("Resident hover {stats}");
        assert!(
            pixels > 1000 && changed > 10 && strong * 10 < pixels && mae < 5.,
            "Lost the resident's natural colours on hover: {stats}"
        );
        self.report.last_mut().unwrap()["hover"] = stats;
        self.cursor(Pos2::new(23., 28.));
    }
    fn visit(&mut self) {
        let first = self.g.life.family().unwrap();
        let home = first.id;
        let address = first.address;
        let title = address.title();
        let member = first.active().bio.first.clone();
        self.press("Homes");
        self.find_person(&member);
        self.press("Nearby");
        let nearest = self
            .g
            .city
            .lots
            .iter()
            .filter(|l| Address::units(l) > 0 && !address.matches(l))
            .min_by_key(|l| l.parcel.pos.distance_squared(self.g.camera.focus) as u32)
            .unwrap();
        self.press(&Address::of(nearest, 0).title());
        self.press("Play this home");
        self.live();
        let f = self.g.life.family().unwrap();
        assert_ne!(f.id, home);
        let who = f.active().id;
        let first_name = f.active().bio.first.clone();
        self.press("People");
        self.press("Other homes");
        self.record("33-other-homes");
        // Take the first row, even when several members can host this visit.
        let pos = self
            .ctx
            .plugin::<Labels>()
            .lock()
            .0
            .iter()
            .find(|(s, _)| s == "Visit")
            .unwrap()
            .1
            .center();
        self.click(pos);
        self.record("34-visit");
        self.press("Outings");
        self.press("Route");
        self.record("34a-journey");
        self.press("People");
        self.press("Other homes");
        self.press(&format!("Go to {title}"));
        self.live();
        assert_eq!(self.g.life.family().unwrap().id, home);
        self.key(KeyCode::Digit3);
        for _ in 0..180 {
            self.g.tick(0.1);
            if self
                .g
                .life
                .family()
                .unwrap()
                .guests
                .iter()
                .any(|v| v.person.id == who)
            {
                break;
            }
        }
        self.key(KeyCode::Space);
        assert_eq!(self.g.speed, 0);
        self.press("People");
        self.press("Other homes");
        self.record("35-visitor");
        self.press(&format!("Spend time with {first_name}"));
        self.record("36-guest-actions");
        assert_eq!(self.g.life.family().unwrap().guests[0].person.id, who);
        self.visible(&["Catch up"], &["Roads", "Save city"]);
        self.press("Chat");
        self.record("36a-chat");
        self.visible(&["Find common ground"], &["Roads"]);
        self.press("Personal");
        self.visible(&["Share a secret"], &[]);
        self.press("Support");
        self.record("36b-support");
        self.visible(&["Listen to worries"], &[]);
        self.press("Actions");
        self.key(KeyCode::F5);
        let state = serde_json::to_value(&self.g.life.world).unwrap();
        self.key(KeyCode::F9);
        assert!(state == serde_json::to_value(&self.g.life.world).unwrap());
        assert_eq!(self.g.life.family().unwrap().guests[0].person.id, who);
        self.record("37-visit-restored");
        self.key(KeyCode::KeyM);
        self.record("38-mood");
        self.visible(&["Mood", "Recent experiences"], &["Zones", "Roads"]);
        self.key(KeyCode::Escape);
    }
}
pub fn run(opts: Options) {
    let folder = std::env::args_os()
        .skip_while(|s| s != "--evidence")
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/households".into());
    if std::env::args().any(|s| s == "--verify-actions") {
        return activities::run(opts, folder);
    }
    if std::env::args().any(|s| s == "--verify-people") {
        return people_review::run(opts, folder);
    }
    let mut s = Session::new(opts, folder);
    s.start();
    s.furnish();
    s.play();
    s.visit();
    s.create_family();
    let original = s.g.life.family().unwrap().active().bio.clone();
    s.g.show_menu(crate::hud::Menu::Title);
    s.record("41-continue");
    s.press("Load game");
    s.record("42-saves");
    s.press("Back");
    s.task("resume_home", 1, |s| {
        s.press("Continue");
        s.live();
        assert_eq!(s.g.life.family().unwrap().active().bio, original);
    });
    // Run last. This deliberately switches from still capture scheduling
    // to the nonblocking desktop policy for the rest of the process.
    s.check_arrival();
    fs::write(
        s.folder.join("tasks.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"interactions":s.actions,"frames":s.frames,"tasks":s.tasks}),
        )
        .unwrap(),
    )
    .unwrap();
    println!(
        "Household replay passed. {} frames, {} actions.",
        s.frames, s.actions
    );
}

#[cfg(test)]
pub(crate) fn test_button(name: &str, draw: impl FnOnce()) -> Pos2 {
    geometry::begin();
    draw();
    let report = geometry::end();
    let entry = report["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["hint"] == name)
        .unwrap_or_else(|| panic!("Missing control {name}"));
    let [x, y, w, h]: [f32; 4] = serde_json::from_value(entry["rect"].clone()).unwrap();
    Pos2::new(x + w / 2., y + h / 2.)
}
