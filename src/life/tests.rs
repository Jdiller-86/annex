use super::*;
use crate::{
    game::Options,
    life::{
        action::{Act, Order},
        people::{Kin, Need, Policy, Trade},
    },
    play::Start,
};

pub(super) fn town() -> Game {
    let mut opts = Options::parse();
    opts.preset = Start::Town;
    opts.setup = false;
    opts.size = [1600, 900];
    opts.save_path = Some(std::env::temp_dir().join(format!(
            "Annex-life-{}-{}.annex",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )));
    let mut g = Game::new(&opts);
    let i = g
        .city
        .lots
        .iter()
        .enumerate()
        .filter(|(_, l)| l.stage == 1 && Address::units(l) > 0)
        .max_by_key(|(_, l)| l.occupied)
        .unwrap()
        .0;
    let population = g.simulation.stats.population();
    g.enter_home(i, 0).unwrap();
    assert_eq!(
        population,
        g.simulation.stats.population(),
        "entering never generates extra population"
    );
    g
}
fn start_cooking(g: &mut Game) {
    for _ in 0..90 {
        g.advance_life(1.);
        let t = g.life.family().unwrap().members[0].task.as_ref().unwrap();
        if t.started && t.elapsed == 5 {
            assert_eq!(t.order.act, Act::Meal);
            let item = g
                .life
                .family()
                .unwrap()
                .house
                .item(t.order.on().unwrap())
                .unwrap();
            assert!(item.form().powered());
            return;
        }
    }
    panic!("no working cooker within 90 minutes");
}
#[test]
fn an_action_survives_a_save_and_a_round_trip_to_city_hall() {
    let mut g = town();
    let w = g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    assert!(f.members.len() >= 2);
    let key = f.id;
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
    }
    // A garden grill can be a better meal than the cooker, and
    // works during a blackout. Explicitly exercise the indoor cooker.
    let kitchen = f
        .house
        .items
        .iter()
        .find(|i| i.form() == catalogue::Form::Cooker)
        .unwrap();
    let order = Order::item(Act::Meal, kitchen.id);
    f.members[0].needs[Need::Food as usize] = 10.;
    let stock = f.pantry.fresh;
    f.queue(0, order, now).unwrap();
    let original_id = f.members[0].id;
    start_cooking(&mut g);
    let p = &g.life.family().unwrap().members[0];
    let task = p.task.as_ref().unwrap();
    assert!(task.started, "cooking started by now");
    let progress = task.elapsed;
    let duration = f64::from(task.remaining()) + 1.;
    g.save();
    assert!(g.slots.path().exists());
    g.advance_life(duration);
    let end = serde_json::to_value(&g.life.family().unwrap().members[0]).unwrap();
    g.restore(false).unwrap();
    assert_eq!(
        g.life.family().unwrap().members[0]
            .task
            .as_ref()
            .unwrap()
            .elapsed,
        progress
    );
    g.leave_home();
    assert_eq!(g.speed, 0);
    g.advance_life(duration);
    g.visit_family(key).unwrap();
    let f = g.life.family().unwrap();
    assert_eq!(f.members[0].id, original_id);
    assert_eq!(serde_json::to_value(&f.members[0]).unwrap(), end);
    assert_eq!(f.pantry.fresh, stock - 1);
    assert!(f.members[0].need(Need::Food) > 50.);
    std::fs::remove_file(g.slots.path()).unwrap();
}

#[test]
fn dinner_with_friends_has_reciprocal_consequences() {
    let mut g = town();
    let w = g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
    }
    let (a, b) = (f.members[0].id, f.members[1].id);
    let trust =
        |f: &Household| f.members[0].bond(b).unwrap().trust + f.members[1].bond(a).unwrap().trust;
    let early = trust(f);
    f.queue(0, Order::person(Act::Argue, b), now).unwrap();
    f.queue(0, Order::person(Act::Sorry, b), now).unwrap();
    g.advance_life(44.);
    let f = g.life.family().unwrap();
    assert!(
        trust(f) < early,
        "an apology alone takes time to mend the relationship"
    );
    let w = g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    f.queue(0, Order::person(Act::Share, b), now).unwrap();
    g.advance_life(55.);
    let f = g.life.family().unwrap();
    assert!(trust(f) > early);
    assert_eq!(
        f.members[1].memories.front().unwrap().text,
        f.members[0].memories.front().unwrap().text
    );
    assert_ne!(f.members[0].bond(b).unwrap().relation, Kin::Stranger);
}

#[test]
fn a_week_of_autonomy_in_a_real_town_and_a_fast_month() {
    let mut g = town();
    let w = g.life.world.as_mut().unwrap();
    let start = w.clock.now;
    let f = w.live_mut().unwrap();
    f.alert = false;
    f.hire(start, Trade::Freelance).ok();
    let start_cash = f.cash;
    let key = f.id;
    let mut minimum = 100.;
    for _ in 0..7 * 24 {
        g.advance_life(60.);
        let w = g.life.world.as_ref().unwrap();
        w.validate(&g.city, g.hour).unwrap();
        minimum = f32::min(minimum, w.live().unwrap().active().need(Need::Health));
    }
    let f = g.life.family().unwrap();
    println!(
        "{} people. {:?}. Shifts {}, pantry {}, cash {start_cash} to {}, health low {minimum}",
        f.members.len(),
        f.active().needs,
        f.active().work.days,
        f.pantry.fresh,
        f.cash
    );
    assert!(f.active().work.days >= 4);
    assert!(minimum >= 60.);
    assert!(f.cash > start_cash - 500);
    g.leave_home();
    let w = g.life.world.as_mut().unwrap();
    w.clock.planning = true;
    let start_tick = g.city.tick;
    let at = std::time::Instant::now();
    g.advance_life(60.);
    println!("One mayor month: {:?}", at.elapsed());
    assert_eq!(g.city.tick, start_tick + 100);
    g.visit_family(key).unwrap();
    let w = g.life.world.as_ref().unwrap();
    w.validate(&g.city, g.hour).unwrap();
    assert!(w.clock.now > start + 34 * clock::DAY);
}

#[test]
fn an_outage_interrupts_cooking_and_spoils_stored_food() {
    let mut g = town();
    let w = g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
    }
    // A garden grill can be a better meal than the cooker, and
    // works during a blackout. Explicitly exercise the indoor cooker.
    let kitchen = f
        .house
        .items
        .iter()
        .find(|i| i.form() == catalogue::Form::Cooker)
        .unwrap();
    let order = Order::item(Act::Meal, kitchen.id);
    f.queue(0, order, now).unwrap();
    start_cooking(&mut g);
    let w = g.life.world.as_mut().unwrap();
    let f = w.live_mut().unwrap();
    f.district.live.supply[0] = 0.;
    let old = f.members[0].need(Need::Food);
    g.advance_life(302.);
    let f = g.life.family().unwrap();
    assert_eq!(f.pantry.meals, 0);
    assert!(f.members[0].need(Need::Food) < old);
    assert!(f.members[0].task.is_none());
    assert!(
        f.journal
            .iter()
            .any(|j| j.message.contains("power went out"))
    );
}

#[test]
fn a_remodel_and_move_carry_residents_and_every_possession() {
    let mut g = town();
    let population = g.simulation.stats.population();
    let w = g.life.world.as_ref().unwrap();
    let f = w.live().unwrap();
    let mut roster = play::Roster::open(w).unwrap();
    roster.draft.members[0].bio.first = "Petra".to_string();
    let address = f.address;
    let id = f.active().id;
    let before = f.cash;
    let old = f.house.items.clone();
    let mut tx = house::Transaction::start(&f.house);
    tx.apply(house::Change::Roof(house::Roof::Flat, 8), before)
        .unwrap();
    g.commit_people(roster).unwrap();
    g.renovate(&tx).unwrap();
    let f = g.life.family().unwrap();
    assert_eq!(f.cash, before - 360);
    assert_eq!(f.house.roof, house::Roof::Flat);
    let target = g
        .city
        .lots
        .iter()
        .find(|l| {
            !address.matches(l) && Address::units(l) > 0 && l.capacity() >= f.members.len() as u32
        })
        .unwrap();
    g.move_family(Address::of(target, 0)).unwrap();
    let f = g.life.family().unwrap();
    assert_eq!(f.active().id, id);
    assert_eq!(f.active().bio.first, "Petra");
    assert_eq!(g.city.lots[address.find(&g.city).unwrap()].residents, 0);
    assert_eq!(g.simulation.stats.population(), population);
    for item in old {
        let packed = f.house.item(item.id).unwrap();
        assert_eq!(packed.product, item.product);
        assert!(packed.at.is_none());
    }
    g.save();
    g.restore(false).unwrap();
    std::fs::remove_file(g.slots.path()).unwrap();
    let index = address.find(&g.city).unwrap();
    let archived = g
        .life
        .world
        .as_ref()
        .unwrap()
        .property(address, &g.city.lots[index])
        .unwrap();
    assert_eq!(archived.roof, house::Roof::Flat);
    assert!(
        archived
            .items
            .iter()
            .all(|x| x.at.is_some() && x.owner.is_none())
    );
    assert_eq!(archived.levels, tx.plan.levels);
    let mut changed = g.city.lots[index].clone();
    changed.stage = 2;
    assert!(
        g.life
            .world
            .as_ref()
            .unwrap()
            .property(address, &changed)
            .is_none()
    );
    // A new household arrives from the abstract population.
    g.city.lots[index].occupied = g.city.lots[index].occupied.max(1);
    g.enter_home(index, address.unit).unwrap();
    assert_ne!(g.life.family().unwrap().active().id, id);
    assert_eq!(g.life.family().unwrap().house.levels, tx.plan.levels);
    assert!(g.life.world.as_ref().unwrap().properties.is_empty());
    g.life
        .world
        .as_ref()
        .unwrap()
        .validate(&g.city, g.hour)
        .unwrap();
}
#[test]
fn raising_the_roof_in_a_real_family_keeps_every_route_open() {
    let mut g = town();
    let f = g.life.family().unwrap();
    let mut tx = house::Transaction::start(&f.house);
    tx.apply(house::Change::NewLevel, f.cash).unwrap();
    let top = tx.plan.levels.len() as u8 - 2;
    let mut found = false;
    'try_flight: for x in 0..tx.plan.width {
        for z in 0..tx.plan.depth {
            for turn in 0..4 {
                let flight = house::Flight { x, z, turn };
                if tx.apply(house::Change::Stairs(top, flight), f.cash).is_ok() {
                    if tx.ready().is_ok() {
                        found = true;
                        break 'try_flight;
                    }
                    tx.undo();
                }
            }
        }
    }
    assert!(found);
    g.renovate(&tx).unwrap();
    let f = g.life.family().unwrap();
    let up = f.house.levels[top as usize].stairs[0].landing(top, true);
    let w = g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    f.members[0].autonomy = Policy::Manual;
    f.queue(0, Order::walk(up), now).unwrap();
    g.advance_life(90.);
    assert_eq!(g.life.family().unwrap().active().at, up);
}

#[test]
fn open_house_restores_the_exact_street_and_keeps_its_neighbours() {
    let mut g = town();
    let a = g.life.family().unwrap().address;
    let lot = a.find(&g.city).unwrap();
    let original = a.pieces(&g.scene, lot);
    let count = original.len();
    let tag = original.iter().map(|p| p.data).collect::<Vec<_>>();
    assert!(count > 0);
    let rev = g.scene.revision;
    g.life.fit_street(&mut g.scene, &g.city, &g.land);
    let k = crate::land::chunk_index(a.at);
    let v = &g.scene.homes.by_chunk[&k][0];
    let h = &g.life.family().unwrap().house;
    assert_eq!(v.skip.len(), count);
    assert!(v.parts.len() < count);
    let n = g.scene.revision;
    assert!(n > rev);
    let f = h.frame;
    let frame = g.city.lots[lot]
        .homes()
        .nth(a.unit as usize)
        .unwrap()
        .parcel;
    assert!(v.parts.iter().all(|part| {
        let [x, y, z, _] = part.data.origin;
        !frame.contains(glam::vec2(x, z), 0.004)
            || (part.shape != crate::mesh::Shape::Shell
                && (part.mount != crate::mesh::Mount::Wall || y < f.base + 0.551))
    }));
    g.life.touch();
    assert!(!g.life.fit_street(&mut g.scene, &g.city, &g.land));
    assert_eq!(
        g.scene.revision, n,
        "save-only changes must not rebuild meshes"
    );
    g.scene.revision += 1;
    assert!(
        !g.life.fit_street(&mut g.scene, &g.city, &g.land),
        "background growth must preserve the picture"
    );
    g.life.view.roof = true;
    assert!(g.life.fit_street(&mut g.scene, &g.city, &g.land));
    assert!(
        g.scene.homes.by_chunk.is_empty(),
        "original street detail must survive a preview"
    );
    assert!(g.scene.homes.clearing(g.view(g.window).eye).is_none());
    g.life.view.roof = false;
    g.life.fit_street(&mut g.scene, &g.city, &g.land);
    assert!(!g.scene.homes.by_chunk.is_empty());
    g.leave_home();
    g.life.fit_street(&mut g.scene, &g.city, &g.land);
    assert!(g.scene.homes.by_chunk.is_empty());
    let restored = a.pieces(&g.scene, lot);
    assert_eq!(restored.len(), count);
    for (saved, p) in tag.iter().zip(restored) {
        assert_eq!(bytemuck::bytes_of(saved), bytemuck::bytes_of(&p.data));
    }
}

#[test]
fn only_trees_in_front_of_an_open_room_are_left_out() {
    use crate::mesh::{Clearing, Instance};
    use glam::{Vec3, vec3};
    let view = Clearing {
        eye: vec3(0., 30., 40.),
        floor: vec![Vec3::ZERO, vec3(4., 0., 0.)].into(),
    };
    let tree = |x: f32, z: f32, h: f32| {
        Instance::new(vec3(x, 0., z), vec3(3., h, 3.), 0., 1., Vec3::ONE, 0.)
    };
    assert!(view.hides(&tree(0., 6., 8.)), "in front of the room");
    assert!(
        !view.hides(&tree(0., 6., 2.)),
        "a shrub below the sight line"
    );
    assert!(!view.hides(&tree(0., -6., 8.)), "behind the room");
    assert!(!view.hides(&tree(-9., 6., 8.)), "beside the room");
    assert!(!view.hides(&tree(0., 48., 8.)), "behind the camera");
}

#[test]
fn the_home_view_uses_a_long_lens_and_shows_two_walls() {
    let mut g = town();
    let camera = g.camera;
    // Clean captures keep the requested magnification. With controls, the
    // same orbit fits the usable viewport and picking follows the inset.
    g.clean = true;
    let view = camera.scene_view(&g, [1600, 900]);
    assert!(view.eye.distance(view.target) > camera.distance * 4.);
    assert!((view.range() - camera.distance).abs() < 0.1);
    g.clean = false;
    for size in [[1600, 900], [1130, 755], [2560, 1440]] {
        let room = camera.scene_view(&g, size);
        let clip = room.vp.project_point3(room.target);
        let xy = (clip.truncate() * glam::vec2(0.5, -0.5) + 0.5)
            * glam::vec2(size[0] as f32, size[1] as f32);
        let center = glam::vec2(size[0] as f32, size[1] as f32 - g.life.dock_height()) * 0.5;
        assert!(xy.distance(center) < 0.2);
        assert!(room.range() > view.range());
        assert!(camera.grip(&g, center, size).length() < 1e-5);
        for uv in [
            glam::vec2(0.2, 0.28),
            glam::vec2(0.5, 0.36),
            glam::vec2(0.73, 0.58),
        ] {
            let ray = room.ray(uv);
            let hit = room.eye + ray * ((room.target.y - room.eye.y) / ray.y);
            let expected = uv * glam::vec2(size[0] as f32, size[1] as f32);
            let mut held = camera;
            held.pan(camera.grip(&g, expected, size) * camera.distance);
            assert!(held.focus.distance(glam::vec2(hit.x, hit.z)) < 0.01);
        }
    }
    let yaw = g.life.family().unwrap().house.frame.yaw;
    let corner = (camera.yaw + yaw).rem_euclid(std::f32::consts::FRAC_PI_2);
    assert!((corner - std::f32::consts::FRAC_PI_4).abs() < 0.01);
    g.life.fit_street(&mut g.scene, &g.city, &g.land);
    assert!(g.scene.homes.clearing(view.eye).is_some());
    g.leave_home();
    g.life.fit_street(&mut g.scene, &g.city, &g.land);
    assert!(g.scene.homes.clearing(view.eye).is_none());
}

#[test]
fn only_the_controlled_household_interrupts_play_and_the_council_waits() {
    let mut g = town();
    g.city.progress = Some(Default::default());
    g.advance_career();
    assert!(g.slots.award.is_none());
    assert!(g.life.world.as_ref().unwrap().city_award.is_some());
    let id = g.life.family().unwrap().id;
    g.leave_home();
    assert_eq!(g.slots.award, Some(1));
    while g.slots.award.is_some() {
        g.dismiss_award();
    }
    // City pace is a separate preference and follows the mayor across visits.
    g.life.toggle_pace();
    let start = g.city.tick;
    g.set_speed(1);
    g.advance_life(8.);
    assert!(g.city.tick > start + 10);
    assert_eq!(g.speed, 1);
    assert!(g.life.world.as_ref().unwrap().asking().is_none());
    g.visit_family(id).unwrap();
    let w = g.life.world.as_ref().unwrap();
    assert!(!w.clock.planning);
    g.leave_home();
    assert!(g.life.world.as_ref().unwrap().clock.planning);
    g.life
        .world
        .as_ref()
        .unwrap()
        .validate(&g.city, g.hour)
        .unwrap();
}

#[test]
fn original_city_is_opened_as_a_copy_and_expanded_saves_are_independent() {
    let mut g = town();
    let path = g.slots.path();
    let source = path.with_extension("original.annex");
    let original = g.city.clone();
    let v = serde_json::json!({"version":1,"city":original,"camera":crate::play::Start::Town.camera(),"hour":12.,"speed":1,"tick_fraction":0.,"overlay":"None","grid":true});
    let bytes = serde_json::to_vec(&v).unwrap();
    std::fs::write(&source, &bytes).unwrap();
    g.import_city(&source);
    assert!(g.slots.replacement.is_some(), "{}", g.tools.message);
    g.confirm_replacement();
    assert!(g.life.world.is_none());
    assert_eq!(g.speed, 0);
    let i = g
        .city
        .lots
        .iter()
        .position(|l| Address::units(l) > 0)
        .unwrap();
    g.enter_home(i, 0).unwrap();
    g.save();
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    assert_ne!(std::fs::read(&path).unwrap(), bytes);
    g.restore(false).unwrap();
    assert!(g.life.playing());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(source).unwrap();
}

#[test]
fn a_story_pauses_even_with_the_hud_hidden_and_does_not_trap_the_player() {
    use winit::keyboard::KeyCode::*;
    let mut g = town();
    let key = g.life.family().unwrap().id;
    g.life.world.as_mut().unwrap().live_mut().unwrap().alert = true;
    g.set_speed(1);
    g.clean = true;
    g.advance_life(5. * clock::DAY as f64);
    assert_eq!(g.life.world.as_ref().unwrap().asking(), Some(0));
    assert_eq!(g.speed, 0);
    assert!(!g.clean);
    g.key(F2);
    assert!(!g.clean);
    g.key(Escape);
    assert!(g.slots.menu.is_some());
    g.key(Escape);
    g.key(F1);
    assert!(!g.life.playing());
    assert!(g.life.world.as_ref().unwrap().asking().is_none());
    g.key(F1);
    assert_eq!(g.life.family().unwrap().id, key);
    assert_eq!(g.life.world.as_ref().unwrap().asking(), Some(0));
}

fn neighbours() -> Game {
    let mut g = town();
    let f = g.life.family().unwrap();
    let at = f.address;
    let first = f.id;
    let target = g
        .city
        .lots
        .iter()
        .enumerate()
        .filter(|(_, l)| Address::units(l) > 0 && !at.matches(l) && l.occupied >= 2)
        .min_by_key(|(_, l)| at.at.distance_squared(l.parcel.pos) as u32)
        .unwrap()
        .0;
    g.enter_home(target, 0).unwrap();
    let w = g.life.world.as_mut().unwrap();
    for f in &mut w.families {
        f.alert = false;
        for p in &mut f.members {
            p.autonomy = Policy::Manual;
            p.work.trade = Trade::None;
        }
    }
    g.visit_family(first).unwrap();
    g
}

#[test]
fn a_real_neighbour_can_eat_with_you_go_home_and_remember_it() {
    use visits::Connect::*;
    let mut g = neighbours();
    let population = g.simulation.stats.population();
    let w = g.life.world.as_ref().unwrap();
    let (first, second) = (&w.families[0], &w.families[1]);
    let host = first.id;
    let me = first.active().id;
    let home = second.id;
    let traveler = second.active().id;
    let road =
        neighborhood::Journey::plan(&g.city, &g.simulation, second.address, first.address.at)
            .unwrap();
    assert_eq!(road.via.first(), Some(&second.address.at));
    assert_eq!(road.via.last(), Some(&first.address.at));
    g.connect(home, traveler, Call).unwrap();
    g.advance_life(35.);
    let f = g.life.family().unwrap();
    let friendship = f.active().bond(traveler).unwrap().trust;
    g.connect(home, traveler, Invite).unwrap();
    assert!(g.connect(home, traveler, Invite).is_err());
    let w = g.life.world.as_ref().unwrap();
    assert!(!w.families[0].at_home(traveler, w.clock.now));
    for _ in 0..150 {
        g.advance_life(1.);
        if !g.life.family().unwrap().guests.is_empty() {
            break;
        }
    }
    let w = g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    assert!(w.families[0].at_home(traveler, now));
    assert!(!w.families[1].at_home(traveler, now));
    assert_eq!(w.families[0].guests.len(), 1);
    w.validate(&g.city, g.hour).unwrap();
    let f = w.live_mut().unwrap();
    let share = Order::person(Act::Share, traveler);
    f.queue(f.selected_index(), share, now).unwrap();
    g.advance_life(8.);
    g.save();
    g.restore(false).unwrap();
    assert_eq!(g.life.family().unwrap().guests.len(), 1);
    g.advance_life(60.);
    let f = g.life.family().unwrap();
    assert!(f.active().bond(traveler).unwrap().trust > friendship + 3);
    let moment = f.active().shared(traveler).unwrap();
    assert_eq!(moment.cause, people::Cause::Moment(Act::Share));
    let text = moment.text.clone();
    g.visit_family(home).unwrap();
    let q = g.life.family().unwrap().active();
    assert!(q.task.as_ref().unwrap().away());
    assert_eq!(q.shared(me).unwrap().text, text);
    g.advance_life(245.);
    let w = g.life.world.as_ref().unwrap();
    w.validate(&g.city, g.hour).unwrap();
    assert!(w.families[0].guests.is_empty());
    assert!(w.links.is_empty());
    assert!(w.families[1].at_home(traveler, w.clock.now));
    assert_eq!(population, g.simulation.stats.population());
    g.visit_family(host).unwrap();
    assert!(g.life.family().unwrap().active().shared(traveler).is_some());
    std::fs::remove_file(g.slots.path()).unwrap();
}

fn ready_to_share() -> (Game, Id, Id) {
    let mut g = neighbours();
    let w = g.life.world.as_mut().unwrap();
    for (n, f) in w.families.iter_mut().enumerate() {
        f.members.truncate(if n == 0 { 1 } else { 2 });
        for m in &mut f.members {
            m.bio.age = 32;
        }
        for item in &mut f.house.items {
            item.owner = None;
        }
    }
    let host = w.families[0].active().id;
    let home = w.families[1].id;
    let guest = w.families[1].active().id;
    g.household_change();
    assert!(g.offer(home, guest, false).is_err(), "no relationship");
    let w = g.life.world.as_mut().unwrap();
    for (k, other) in [(1, host), (0, guest)] {
        let b = w.families[k].members[0].bond_mut(other);
        b.trust = 68;
        b.warmth = 78;
        b.relation = Kin::Friend;
    }
    (g, home, guest)
}

#[test]
fn move_in_joins_real_households_without_duplicating_anyone_or_resetting_history() {
    let (mut g, home, guest) = ready_to_share();
    let now = g.life.world.as_ref().unwrap().clock.now;
    let host = g.life.family().unwrap().active().id;
    let w = g.life.world.as_mut().unwrap();
    let total = w.families.iter().map(|f| f.cash).sum::<i64>();
    let pop = g.simulation.stats.population();
    let other = &mut w.families[1];
    other.house.items[0].owner = Some(guest);
    other.members[0].remember(now, "Dinner by the river", 9);
    let busy = other.members[0].id;
    other.promises.push(family::Promise {
        lead: busy,
        borrower: other.contacts[0].person.id,
        payday: now + 120,
    });
    assert!(g.move_in(home, guest, false).is_err());
    assert_eq!(g.life.world.as_ref().unwrap().families[1].members.len(), 2);
    g.life.world.as_mut().unwrap().families[1].promises.clear();
    g.connect(home, guest, visits::Connect::Invite).unwrap();
    g.advance_life(60.);
    assert_eq!(g.life.family().unwrap().guests.len(), 1);
    let offer = g.offer(home, guest, false).unwrap();
    assert_eq!(offer.count, 1);
    assert!(!offer.all);
    let savings = g.life.family().unwrap().cash;
    g.move_in(home, guest, false).unwrap();
    assert_eq!(g.life.family().unwrap().cash, savings + offer.savings);
    assert!(
        g.move_in(home, guest, false).is_err(),
        "cannot transfer twice"
    );
    assert_eq!(g.simulation.stats.population(), pop);
    let w = g.life.world.as_ref().unwrap();
    assert!(w.links.is_empty());
    assert!(w.families[0].guests.is_empty());
    assert!(
        w.families[1]
            .house
            .items
            .iter()
            .all(|x| x.owner != Some(guest))
    );
    assert_ne!(w.families[1].selected, guest);
    assert_eq!(w.families.iter().map(|f| f.cash).sum::<i64>(), total);
    g.save();
    g.restore(false).unwrap();
    std::fs::remove_file(g.slots.path()).unwrap();
    let w = g.life.world.as_ref().unwrap();
    w.validate(&g.city, g.hour).unwrap();
    assert_eq!(
        w.families
            .iter()
            .flat_map(|f| &f.members)
            .filter(|m| m.id == guest)
            .count(),
        1
    );
    let person = w.live().unwrap().person(guest).unwrap();
    assert!(person.bond(host).unwrap().trust >= 68);
    assert!(
        person
            .memories
            .iter()
            .any(|m| m.text == "Dinner by the river")
    );
    assert_ne!(person.at, w.live().unwrap().active().at);
}

#[test]
fn the_last_guardian_brings_everyone_including_the_loan_and_storage() {
    let (mut g, home, guest) = ready_to_share();
    let w = g.life.world.as_mut().unwrap();
    let a = &mut w.families[1];
    a.members[1].bio.age = 8;
    a.members[1].work.trade = Trade::Student;
    let child = a.members[1].id;
    a.edit_relationship(guest, child, Kin::Child).unwrap();
    a.house.altered = true;
    a.house.items[0].owner = Some(guest);
    a.house.items[0].condition = 67;
    a.loan = 600;
    a.due = 15;
    let previous = a.address;
    let goods = a.house.items.len();
    let pop = g.simulation.stats.population();
    let o = g.offer(home, guest, false).unwrap();
    assert!(o.all);
    assert_eq!(o.count, 2);
    g.move_in(home, guest, false).unwrap();
    g.save();
    g.restore(false).unwrap();
    std::fs::remove_file(g.slots.path()).unwrap();
    let w = g.life.world.as_ref().unwrap();
    assert_eq!(w.families.len(), 1);
    assert_eq!(g.simulation.stats.population(), pop);
    let f = w.live().unwrap();
    assert_eq!(f.members.len(), 3);
    assert_eq!(
        f.person(child).unwrap().bond(guest).unwrap().relation,
        Kin::Parent
    );
    assert_eq!(f.due, 615);
    assert!(
        f.house
            .items
            .iter()
            .any(|i| i.at.is_none() && i.owner == Some(guest) && i.condition == 67)
    );
    assert_eq!(
        f.house.items.iter().filter(|i| i.at.is_none()).count(),
        goods
    );
    assert_eq!(w.properties[0].address, previous);
    w.validate(&g.city, g.hour).unwrap();
}

#[test]
fn creating_a_household_is_atomic_and_keeps_custom_ties_school_and_occupancy() {
    let mut g = town();
    let before = serde_json::to_value(&g.life.world).unwrap();
    let pop = g.simulation.stats.population();
    let i = g
        .city
        .lots
        .iter()
        .position(|l| {
            l.stage == 1
                && Address::units(l) > 0
                && l.residents == 0
                && l.capacity() >= 3
                && Address::of(l, 0).residents(l) > 0
        })
        .unwrap();
    let current = Address::of(&g.city.lots[i], 0).residents(&g.city.lots[i]) as u32;
    let mut r = g.new_roster(i, 0, true).unwrap();
    let stale = r.clone();
    assert_eq!(r.draft.members.len(), 1);
    let parent = r.draft.selected;
    r.draft.members[0].bio.first = "Margot".into();
    r.draft.members[0].bio.age = 39;
    let mut dice = people::Dice(500);
    r.add(people::Profile::new(&mut dice, 25)).unwrap();
    let removed = r.draft.selected;
    r.remove_draft_member().unwrap();
    assert!(r.draft.person(removed).is_none());
    assert!(
        r.draft
            .contacts
            .iter()
            .all(|c| c.person.bond(removed).is_none())
    );
    assert!(r.remove_draft_member().is_err());
    r.add(people::Profile::new(&mut dice, 26)).unwrap();
    let child = r.draft.selected;
    r.draft.members[1].bio.age = 8;
    r.draft
        .edit_relationship(child, parent, Kin::Parent)
        .unwrap();
    assert_eq!(before, serde_json::to_value(&g.life.world).unwrap());
    assert_eq!(g.simulation.stats.population(), pop);
    g.move_into_home(r).unwrap();
    let committed = serde_json::to_value(&g.life.world).unwrap();
    assert!(g.move_into_home(stale).is_err());
    assert_eq!(committed, serde_json::to_value(&g.life.world).unwrap());
    assert_eq!(g.simulation.stats.population(), pop - current + 2);
    g.save();
    g.restore(false).unwrap();
    std::fs::remove_file(g.slots.path()).unwrap();
    let w = g.life.world.as_ref().unwrap();
    w.validate(&g.city, g.hour).unwrap();
    let f = w.live().unwrap();
    assert_eq!(f.members.len(), 2);
    assert_eq!(f.person(parent).unwrap().bio.first, "Margot");
    let p = f.person(child).unwrap();
    assert_eq!(p.bond(parent).unwrap().relation, Kin::Parent);
    assert_eq!(p.work.trade, Trade::Student);
    assert_eq!(
        f.person(parent).unwrap().bond(child).unwrap().relation,
        Kin::Child
    );
    assert!(f.person(removed).is_none());
}

#[test]
fn a_meal_reserves_real_chairs_while_walking_and_across_a_save() {
    use catalogue::Form;
    let mut g = town();
    let lot = g
        .city
        .lots
        .iter()
        .enumerate()
        .filter(|(_, l)| l.stage == 1 && Address::units(l) > 0)
        .max_by_key(|(_, l)| l.occupied.min(6) * 1000 + (l.plan().width * l.plan().depth) as u32)
        .unwrap()
        .0;
    g.enter_home(lot, 0).unwrap();
    let w = g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
    }
    f.pantry.meals = 4;
    let table = f
        .house
        .items
        .iter()
        .find(|i| matches!(i.form(), Form::Table | Form::RoundTable))
        .unwrap()
        .id;
    for i in 0..2 {
        f.queue(i, Order::item(Act::Eat, table), now).unwrap();
    }
    let taken = |f: &Household, i: usize| f.members[i].task.as_ref().unwrap().seat.unwrap();
    let a = taken(f, 0);
    let b = taken(f, 1);
    assert_ne!(a, b);
    assert!(f.available(2, Order::item(Act::Rest, a.id), now).is_err());
    assert_eq!(f.in_use(a.id), Some(f.members[0].bio.first.as_str()));
    assert_eq!(f.pantry.meals, 4, "walking is not eating");
    g.save();
    g.restore(false).unwrap();
    let w = g.life.world.as_mut().unwrap();
    let f = w.live_mut().unwrap();
    assert_eq!(taken(f, 0), a);
    assert_eq!(taken(f, 1), b);
    f.cancel(0, now);
    assert!(f.available(2, Order::item(Act::Rest, a.id), now).is_ok());
    assert!(f.in_use(b.id).is_some());
    let mut invalid = f.clone();
    invalid.members[1]
        .task
        .as_mut()
        .unwrap()
        .seat
        .as_mut()
        .unwrap()
        .id = table;
    assert!(
        invalid
            .validate(now, w.next, &mut Default::default())
            .is_err()
    );
    std::fs::remove_file(g.slots.path()).unwrap();
}

#[test]
fn home_camera_and_older_household_sessions_load_without_editor_state() {
    let mut g = town();
    let old = serde_json::to_value(g.life.world.as_ref().unwrap()).unwrap();
    assert!(old["active"].get("view").is_none());
    let height = g.camera;
    for roof in [false, true] {
        g.life.view.walls = if roof {
            draw::Walls::Open
        } else {
            draw::Walls::Up
        };
        g.life.view.roof = roof;
        g.life.desk.inside = roof.then_some(height);
        g.life.desk.follow = !roof;
        let json = serde_json::to_vec(&g.life.snapshot().unwrap()).unwrap();
        let mut saved: World = serde_json::from_slice(&json).unwrap();
        saved.validate(&g.city, g.hour).unwrap();
        g.life.install(Some(saved.clone()), &mut g.city, height);
        assert!(g.life.build.is_none() && g.life.view.hover.is_none());
        assert_eq!(g.life.view.roof, roof);
        assert_eq!(g.life.desk.follow, !roof);
        assert_eq!(g.life.desk.inside.is_some(), roof);
        assert_eq!(
            g.life.view.walls.label(),
            if roof { "Walls down" } else { "Walls up" }
        );
        if roof {
            let bookmark = saved.active.as_mut().unwrap().view.as_mut().unwrap();
            bookmark.inside.as_mut().unwrap().distance = -1.;
            assert!(saved.validate(&g.city, g.hour).is_err());
        }
    }
    let legacy: World = serde_json::from_value(old).unwrap();
    g.life.install(Some(legacy), &mut g.city, height);
    assert!(!g.life.view.roof && !g.life.desk.follow && g.life.view.walls == draw::Walls::Auto);
    let legacy_commission = Order::item(Act::Paint, 1);
    let json = serde_json::to_value(legacy_commission).unwrap();
    assert!(json.get("keep").is_none());
    assert_eq!(
        serde_json::from_value::<Order>(json).unwrap(),
        legacy_commission
    );
    assert!(
        !Order {
            keep: true,
            ..Order::new(Act::Practice)
        }
        .coherent()
    );
}

#[test]
fn every_wet_picture_matches_its_dry_print_and_keeps_catalog_paint_intact() {
    use catalogue::{Form, Product, SHOP};
    let mut seen = 0;
    for &print in SHOP.iter().filter(|p| p.spec().form == Form::Art) {
        let framed = model::Model::furniture(print, 0, true, 100);
        let target = framed.parts.iter().find(|p| p.paint.1 == 13).unwrap();
        for tool in [
            Product::Paint,
            Product::Canvas,
            Product::Tabletop,
            Product::Studiogrand,
            Product::Crayon,
            Product::Crafts,
        ] {
            let base = model::Model::furniture(tool, 0, true, 100);
            let dry = base.parts.iter().find(|p| p.paint.1 == 13).unwrap().extra;
            for k in [0., 0.2, 0.51, 0.99, 1.] {
                let wet = base.on_easel(print, k);
                let active = wet.parts.iter().find(|p| p.paint.1 == 13).unwrap();
                assert_eq!(active.extra.floor(), target.extra + 200.);
                assert!((active.extra.fract() - 0.75 * k).abs() < 0.0001);
            }
            assert_eq!(
                base.parts.iter().find(|p| p.paint.1 == 13).unwrap().extra,
                dry
            );
        }
        seen += 1;
    }
    assert!(seen >= 12);
}
