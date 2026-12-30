//! Watch a real family use starting furniture and new purchases. No objects or
//! other people are hidden. Orders, routes and poses use the simulation clock.
use super::*;
use action::{Act, Order};
use catalogue::Form;
use people::Policy;
use serde_json::json;
use std::f32::consts::FRAC_PI_2;

/// Buy a real product on open floor, preserving the home's existing
/// routes and paying for it out of the household budget.
pub(in crate::life) fn buy(g: &mut Game, product: catalogue::Product, finish: u8) -> u32 {
    use house::{Change, Item, Spot, Transaction};
    let f = g.life.family().unwrap();
    let h = &f.house;
    let mut places: Vec<_> = (0..2 * h.depth)
        .flat_map(|z| (0..2 * h.width).map(move |x| Spot::new(x, z, 0)))
        .filter(|s| h.tile(0, s.tile()) != 0 && f.nav.reached(*s))
        .collect();
    places.sort_by_cached_key(|at| {
        let mut score = 0;
        for x in -3..=3 {
            for z in -3..=3 {
                let q = at.plus(x, z);
                if f.nav.reached(q) && h.tile(0, q.tile()) != 0 {
                    score += 1;
                }
            }
        }
        -score
    });
    for at in places {
        for turn in 0..4 {
            let obj = Item::new(0, product, at, turn, finish);
            if h.can_place(obj).is_err() {
                continue;
            }
            let mut tx = Transaction::start(h);
            if tx.apply(Change::Buy(obj), f.cash).is_err() || tx.ready().is_err() {
                continue;
            }
            let id = tx.plan.items.last().unwrap().id;
            let expected = f.cash - tx.cost;
            g.renovate(&tx).unwrap();
            let household = g.life.family().unwrap();
            assert_eq!(household.cash, expected);
            assert_eq!(household.house.item(id).unwrap().product, product);
            println!("Installed {product:?} #{id} at {at:?} for {}", tx.cost);
            return id;
        }
    }
    panic!("No space found for {product:?}");
}

pub(super) fn run(mut opts: Options, folder: PathBuf) {
    let dir = folder.join("actions");
    opts.size = [896, 720];
    let mut s = Session::new(opts, dir.clone());
    let lot = s
        .g
        .city
        .lots
        .iter()
        .enumerate()
        .filter(|(_, l)| l.stage == 1 && Address::units(l) > 0)
        .max_by_key(|(_, l)| l.occupied.min(6) * 1000 + (l.plan().width * l.plan().depth) as u32)
        .unwrap()
        .0;
    s.g.enter_home(lot, 0).unwrap();
    s.g.set_speed(0);
    let guitar = buy(&mut s.g, catalogue::Product::Strings, 5);
    let violin = buy(&mut s.g, catalogue::Product::Violin, 12);
    let easel = buy(&mut s.g, catalogue::Product::Paint, 4);
    let desk = buy(&mut s.g, catalogue::Product::Crayon, 8);
    let bench = buy(&mut s.g, catalogue::Product::Makers, 4);
    let machine = buy(&mut s.g, catalogue::Product::Stitch, 12);
    let w = s.g.life.world.as_mut().unwrap();
    let f = w.live_mut().unwrap();
    assert!(f.members.len() >= 2);
    f.selected = f.members[0].id;
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
        p.needs = [70.; 7];
        p.task = None;
        p.queue.clear();
    }
    // Close adult housemates in an established relationship. Live social
    // permissions, positions and contact are still resolved by the game.
    let proposer = f.members[0].id;
    let other = f.members[1].id;
    for (n, id) in [(0, other), (1, proposer)] {
        let person = &mut f.members[n];
        let bond = person.bond_mut(id);
        assert!(!bond.relation.family());
        bond.relation = people::Kin::Friend;
        bond.romance = 65;
        bond.trust = 64;
        bond.warmth = 70;
    }
    f.pantry.fresh = 10;
    f.pantry.meals = 6;
    let item = |test: fn(Form) -> bool| {
        f.house
            .items
            .iter()
            .find(|i| i.at.is_some() && test(i.form()))
            .unwrap_or_else(|| {
                panic!(
                    "Missing furniture: {:?}",
                    f.house.items.iter().map(|i| i.form()).collect::<Vec<_>>()
                )
            })
            .id
    };
    let orders = [
        (
            "read",
            Order::item(
                Act::Read,
                item(|i| matches!(i, Form::Sofa | Form::Armchair)),
            ),
        ),
        ("cook", Order::item(Act::Meal, item(|i| i == Form::Cooker))),
        (
            "eat",
            Order::item(
                Act::Eat,
                item(|i| matches!(i, Form::Table | Form::RoundTable)),
            ),
        ),
        ("talk", Order::person(Act::Chat, f.members[1].id)),
        ("call", Order::person(Act::Call, f.contacts[0].person.id)),
        (
            "drink",
            Order::item(Act::Drink, item(|i| i == Form::Kettle)),
        ),
        (
            "snack",
            Order::item(Act::Snack, item(|i| i == Form::Fridge)),
        ),
        ("sleep", Order::item(Act::Sleep, item(Form::bed))),
        ("guitar", Order::item(Act::Practice, guitar)),
        ("violin", Order::item(Act::Practice, violin)),
        ("draw", Order::item(Act::Paint, desk)),
        ("carpentry", Order::item(Act::Craft, bench)),
        ("sew", Order::item(Act::Craft, machine)),
        (
            "repair",
            Order::item(Act::Upgrade, item(|i| i == Form::Fridge)),
        ),
        ("gift", Order::person(Act::Gift, other)),
        ("hug", Order::person(Act::Hug, other)),
        ("propose", Order::person(Act::Propose, other)),
        ("paint", Order::item(Act::Paint, easel).for_home()),
    ];
    println!(
        "{} items, {} storeys, {} residents",
        f.house.items.len(),
        f.house.levels.len(),
        f.members.len()
    );
    // Exercise the same cutaway and furnishings used in normal play.
    assert!(s.g.life.view.walls == draw::Walls::Auto);
    s.g.life.touch();
    s.key(KeyCode::KeyZ);
    s.g.clean = true;
    let record = std::env::args().any(|s| s == "--record-motion");
    let takes = dir.join("motion");
    if record {
        fs::create_dir_all(&takes).unwrap();
    }
    if !record && takes.join("index.json").is_file() {
        fs::remove_file(takes.join("index.json")).unwrap();
    }
    let mut clips = vec![];
    let mut report = vec![];
    let mut climbed = false;
    let mut sequence = Vec::new();
    let mut parts = crate::mesh::Batches::default();
    for (name, o) in orders {
        let w = s.g.life.world.as_mut().unwrap();
        let now = w.clock.now;
        let f = w.live_mut().unwrap();
        f.cancel(0, now);
        f.queue(0, o, now).unwrap();
        let mut frames = 0;
        let mut start = None;
        for step in 0..120 {
            let f = s.g.life.family().unwrap();
            let p = f.active();
            let t = p.task.as_ref().expect("order cancelled before arrival");
            assert_eq!(t.order, o);
            let repeated = matches!(o.act, Act::Drink | Act::Snack);
            if t.started
                && t.elapsed
                    >= if repeated {
                        5
                    } else if matches!(o.act, Act::Practice | Act::Propose | Act::Gift) {
                        4
                    } else if o.act == Act::Hug {
                        3
                    } else {
                        2
                    }
            {
                break;
            }
            let performing = t.started;
            let partner_angle = o.together().map(|id| {
                let delta = f.house.frame.locate(f.person(id).unwrap().at.point())
                    - f.house.frame.locate(p.at.point());
                delta.x.atan2(delta.y)
            });
            if step == 1 && t.walking() && name == "read" {
                sample(&mut s, &mut report, "walk", 1.17, 0.22, 5.32);
            } else if t.stair_step == 2 && !climbed {
                climbed = true;
                sample(&mut s, &mut report, "stairs", 1.1, 0.57, 6.6);
            }
            // Exercise the same camera, navigation, joint solver, support
            // changes and draw list at 32 Hz, including between stills.
            for sub in 0..32 {
                let old = s.g.life.view.subject;
                s.g.advance_life(1. / 32.);
                s.g.bound_home(false);
                let view = s.g.view(s.gpu.size);
                parts.clear();
                s.g.life
                    .draw(&s.g.land, &view, &mut parts, s.g.seconds, 1, true);
                if record && sub % 2 == 0 && performing {
                    // Frames from one continuous transition, starting when
                    // the route ends. Only move the camera at the start.
                    if frames == 0 {
                        s.g.clean = true;
                        s.g.goal.distance = 5.81;
                        s.g.goal.pitch = if name == "sleep" { 0.83 } else { 0.31 };
                        if let Some(front) = partner_angle {
                            s.g.goal.yaw = front + 1.40;
                            s.g.goal.distance = 4.61;
                            s.g.goal.pitch = 0.18;
                        }
                        start = Some(sequence.len());
                    }
                    s.g.bound_home(false);
                    s.g.camera = s.g.goal;
                    let file = takes.join(format!("{name}-{frames:03}.png"));
                    s.draw(vec![], Some(&file));
                    frames += 1;
                }
                let Some(q) = s.g.life.view.subject else {
                    panic!("lost resident in {name} step {step}")
                };
                if let Some(last) = old {
                    assert_eq!(last.id, q.id);
                    let turn = (q.front - last.front)
                        .sin()
                        .atan2((q.front - last.front).cos())
                        .abs();
                    let head = last.head.distance(q.head);
                    let root = last.root.distance(q.root);
                    if head > 0.127 || root > 0.074 || turn > 0.243 {
                        eprintln!(
                            "Discontinuity during {name} step {step} #{}   head {head:.3}  root {root:.3}  angle {turn:.3}",
                            sequence.len()
                        );
                    }
                    let reach = if repeated && q.reach.is_some() && q.engaged >= 1. {
                        let (_, focus, span) = s.g.life.close_up(4.).expect("lost close-up");
                        Some(json!({"focus":focus,"span":span,"held":q.work.unwrap().y}))
                    } else {
                        None
                    };
                    sequence.push(
                        json!({"activity":name,"head":head,"root":root,"angle":turn,"reach":reach}),
                    );
                }
            }
        }
        let f = s.g.life.family().unwrap();
        assert!(f.active().task.as_ref().unwrap().started);
        if record {
            clips.push(json!({"id":name,"count":frames,"fps":16,"start":start}));
        }
        let yaw = match name {
            "sleep" => 1.35,
            "cook" => 1.96,
            "talk" | "gift" | "hug" | "propose" => 1.38,
            "eat" => 0.92,
            "call" | "drink" => 0.81,
            "snack" => 1.32,
            "guitar" | "violin" => 0.35,
            "paint" | "draw" | "carpentry" | "sew" => -2.17,
            "repair" => 1.38,
            _ => -0.68,
        };
        sample(
            &mut s,
            &mut report,
            name,
            yaw,
            if name == "sleep" { 0.81 } else { 0.34 },
            5.43,
        );
        s.g.advance_life(0.414);
        sample(
            &mut s,
            &mut report,
            &format!("{name}-side"),
            -1.39,
            0.19,
            5.19,
        );
        s.g.advance_life(0.586);
        sample(&mut s, &mut report, &format!("{name}-follow"), 0., 0., 4.);
    }
    if record {
        fs::write(
            takes.join("index.json"),
            serde_json::to_vec_pretty(&clips).unwrap(),
        )
        .unwrap();
    }
    println!("{} continuous samples", sequence.len());
    fs::write(
        dir.join("motion.json"),
        serde_json::to_vec(&sequence).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("activity.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    for row in &sequence {
        let valid =
            |k: &str, upper: f64| row[k].as_f64().is_some_and(|x| (0.0..=upper).contains(&x));
        assert!(
            valid("root", 0.074) && valid("head", 0.127) && valid("angle", 0.243),
            "Excessive movement between 32 Hz samples: {row}"
        );
    }
    for frame in &report {
        assert!(
            frame["visible"].as_f64().unwrap() >= 0.85,
            "Obstructed resident: {frame}"
        );
    }
    finish_painting(&mut s, &dir);
    follow_to_work(&mut s, machine);
    println!(
        "Recorded {} activity frames in a furnished home.",
        report.len()
    );
}

fn sample(
    s: &mut Session,
    report: &mut Vec<serde_json::Value>,
    id: &str,
    yaw: f32,
    pitch: f32,
    distance: f32,
) {
    let f = s.g.life.family().unwrap();
    let p = f.active();
    let key = p.id;
    let front =
        s.g.life
            .view
            .subject
            .filter(|q| q.id == key)
            .map_or(-f.house.frame.yaw - p.facing as f32 * FRAC_PI_2, |q| {
                q.front
            });
    if id.ends_with("-follow") {
        s.g.clean = false;
        s.key(KeyCode::KeyZ);
        assert_eq!(s.g.goal.distance, 4.);
    } else {
        s.g.goal.yaw = front + yaw;
        s.g.goal.pitch = pitch;
        s.g.goal.distance = distance;
    }
    s.g.clean = !id.ends_with("-follow");
    for _ in 0..12 {
        s.g.bound_home(false);
        s.g.camera = s.g.goal;
        s.frame();
    }
    let file = format!("{id}.png");
    s.draw(vec![], Some(&s.folder.join(&file)));
    let f = s.g.life.family().unwrap();
    let p = f.active();
    let t = p.task.as_ref().unwrap();
    let pos =
        s.g.life
            .view
            .handles
            .iter()
            .find(|(who, _)| *who == key)
            .unwrap_or_else(|| panic!("resident missing in {id}"))
            .1;
    let local = f.house.frame.local(glam::vec2(pos.x, pos.z));
    let subject = s.g.life.view.subject.unwrap();
    let focus = if id.ends_with("-follow") {
        subject.close_center()
    } else {
        subject.root
    };
    let offset = s.g.camera.focus.distance(glam::vec2(focus.x, focus.z));
    let view = s.g.view(s.gpu.size);
    let ndc = view.vp * subject.head.extend(1.);
    let uv = ndc.truncate() / ndc.w;
    let image = s.gpu.world_rgba();
    let depth = s.gpu.depth_pixels();
    let blocks: Vec<Rect> =
        s.g.tools
            .blocks
            .iter()
            .filter(|_| !s.g.clean)
            .map(|r| Rect::from_min_max(r.min * s.g.tools.pixels, r.max * s.g.tools.pixels))
            .collect();
    // A phone's exposed earpiece is about 3 cm across. A 66 mm
    // diameter sample would include the holding hand and cheek.
    let size = if t.order.act == Act::Call {
        0.011
    } else {
        0.033
    };
    let visible = |p: Vec3, face| {
        visibility(
            &s.gpu,
            &view,
            p,
            (face, if face { 0.055 } else { size }),
            &image,
            &depth,
            &blocks,
        )
    };
    let focus_on = if let Some(head) = subject.partner_head {
        Some((head, true))
    } else {
        subject.work.map(|w| (w, false))
    };
    let context = focus_on.map(|(at, face)| {
        let v = view.vp * at.extend(1.);
        json!({"ndc":(v.truncate()/v.w).to_array(),"visible":visible(at,face),"face":face,"radius":if face{0.055}else{size}})
    });
    let offered = if subject.partner_head.is_some() {
        subject.work.map(|at| {
            let v = view.vp * at.extend(1.);
            let radius = if t.order.act == Act::Propose {
                0.019
            } else {
                0.033
            };
            let fraction = visibility(&s.gpu, &view, at, (false, radius), &image, &depth, &blocks);
            json!({"ndc":(v.truncate()/v.w).to_array(), "visible":fraction, "radius":radius})
        })
    } else {
        None
    };
    let visible = visible(subject.head, true);
    let mut supports = vec![];
    if t.started {
        if let Some(object) = t.order.on().and_then(|id| f.house.item(id)) {
            supports.push(object.id);
            if let Some(surface) = f.house.top(object) {
                supports.push(surface.id);
            }
        }
        if let Some(seat) = t.seat {
            supports.push(seat.id);
        }
    }
    let drawn: Vec<_> = supports
        .iter()
        .copied()
        .filter(|&id| s.g.life.view.shows_item(id))
        .collect();
    assert_eq!(
        supports, drawn,
        "{id}: the cutaway removed furniture in use"
    );
    println!("{id} head visibility {visible:.3} seat {:?}", t.seat);
    assert!(
        ndc.w > 0. && uv.x.abs() < 0.96 && uv.y.abs() < 0.96 && offset < 0.32,
        "{id}: cannot follow resident"
    );
    let height = pos.y - f.house.frame.height(s.g.life.shown()) - 0.185;
    println!("{id} {local:0.2} h {height:0.2} focus offset {offset:0.2}m");
    report.push(json!({"id":id,"file":file,"activity":t.order.name(), "minute":s.g.life.world.as_ref().unwrap().clock.now,"resident":key,
        "height":height,"offset":offset,"visible":visible,"context":context,"offered":offered,"seat":t.seat,"head":uv.to_array(),"at":p.at,"local":local.to_array(),"focus":s.g.camera.focus.to_array(),"level":s.g.life.shown(),"target":t.order.target,"supports":supports,"drawn":drawn}));
}

/// Test the projection against what was actually drawn. A foreground
/// person can share the character's material band but not their depth.
fn visibility(
    gpu: &Renderer,
    view: &crate::camera::View,
    center: Vec3,
    (face, aperture): (bool, f32),
    image: &[u8],
    depth: &[f32],
    blocks: &[Rect],
) -> f32 {
    let clip = view.vp * center.extend(1.);
    if clip.w <= 0. {
        return 0.;
    }
    let [w, h] = gpu.size.map(|v| v as i32);
    let x = (1. + clip.x / clip.w) * 0.5 * w as f32;
    let y = (1. - clip.y / clip.w) * 0.5 * h as f32;
    let radius = (view.focal() * h as f32 * aperture / clip.w).max(3.);
    let (mut seen, mut samples) = (0, 0);
    for j in (y - radius).floor() as i32..(y + radius).ceil() as i32 {
        for i in (x - radius).floor() as i32..(x + radius).ceil() as i32 {
            if (i as f32 + 0.5 - x).powi(2) + (j as f32 + 0.5 - y).powi(2) > radius * radius {
                continue;
            }
            samples += 1;
            if i < 0 || i >= w || j < 0 || j >= h {
                continue;
            }
            if blocks
                .iter()
                .any(|r| r.contains(Pos2::new(i as f32 + 0.5, j as f32 + 0.5)))
            {
                continue;
            }
            let at = (j * w + i) as usize;
            let metres = view.near * view.far / (view.near + depth[at] * (view.far - view.near));
            if person_pixel(image[at * 4 + 3]) == face
                && (metres - clip.w).abs() <= if face { 0.23 } else { 0.16 }
            {
                seen += 1;
            }
        }
    }
    seen as f32 / samples.max(1) as f32
}

/// Finish the actual order after a save in the middle of a stroke. Use
/// storage, a legal wall and a normal sale. A kept work earns nothing
/// until it is sold.
fn finish_painting(s: &mut Session, directory: &Path) {
    use house::{Change, Spot, Transaction};
    let dir = directory.join("artwork");
    fs::create_dir_all(&dir).unwrap();
    s.g.advance_life(32.);
    let f = s.g.life.family().unwrap();
    let t = f.active().task.as_ref().unwrap();
    assert!(t.order.keep && t.order.act == Act::Paint && t.started);
    let id = f.active().id;
    let cash = f.cash;
    let expected = t.painting(id);
    let elapsed = t.elapsed;
    let left = t.remaining();
    let items = f.house.items.len();
    let frame = |s: &mut Session, path: &str| {
        for _ in 0..6 {
            s.g.bound_home(false);
            s.g.camera = s.g.goal;
            s.frame();
        }
        s.draw(vec![], Some(&dir.join(path)));
    };
    frame(s, "halfway.png");
    s.g.save();
    s.g.advance_life(1.);
    s.g.restore(false).unwrap();
    s.g.set_speed(0);
    let f = s.g.life.family().unwrap();
    let t = f.active().task.as_ref().unwrap();
    assert!(t.order.keep && t.elapsed == elapsed && t.painting(id) == expected);
    assert!(s.g.life.desk.follow && s.g.goal.distance == 4.);
    assert_eq!(s.g.life.view.walls.label(), "Cutaway");
    frame(s, "resumed.png");
    s.g.advance_life(f64::from(left) - 1.);
    let f = s.g.life.family().unwrap();
    assert_eq!(f.house.items.len(), items);
    assert_eq!(f.active().task.as_ref().unwrap().remaining(), 1);
    frame(s, "finishing.png");
    s.g.advance_life(1.);
    let f = s.g.life.family().unwrap();
    assert_eq!(f.cash, cash, "A retained painting paid out before its sale");
    assert_eq!(f.house.items.len(), items + 1);
    let piece = *f.house.items.last().unwrap();
    let signature = piece.original.unwrap();
    assert_eq!(piece.product, expected);
    assert!(piece.at.is_none() && signature.maker == id && piece.sale() > 0);
    let house = &f.house;
    let mut tx = Transaction::start(house);
    let mut hung = false;
    'search: for level in 0..house.levels.len() as u8 {
        for z in 0..house.depth * 2 {
            for x in 0..house.width * 2 {
                for turn in 0..4 {
                    let at = Spot::new(x, z, level);
                    if house
                        .can_place(house::Item {
                            at: Some(at),
                            turn,
                            ..piece
                        })
                        .is_ok()
                        && tx.apply(Change::Move(piece.id, at, turn), cash).is_ok()
                    {
                        hung = true;
                        break 'search;
                    }
                }
            }
        }
    }
    assert!(hung && tx.cost == 0, "Couldn't hang original");
    s.g.renovate(&tx).unwrap();
    let on_wall = *s.g.life.family().unwrap().house.item(piece.id).unwrap();
    assert!(on_wall.at.is_some());
    let address = s.g.life.family().unwrap().address;
    s.g.leave_home();
    s.g.save();
    s.g.restore(false).unwrap();
    assert!(!s.g.life.playing());
    s.g.enter_home(address.find(&s.g.city).unwrap(), 0).unwrap();
    let f = s.g.life.family().unwrap();
    assert_eq!(f.house.item(piece.id), Some(&on_wall));
    let mut tx = Transaction::start(&f.house);
    tx.apply(Change::Sell(piece.id), f.cash).unwrap();
    assert_eq!(tx.cost, -piece.sale());
    s.g.renovate(&tx).unwrap();
    let f = s.g.life.family().unwrap();
    assert_eq!(f.cash, cash + piece.sale());
    assert!(f.house.item(piece.id).is_none());
    let roundtrip = json!({"picture":expected,"maker":id,"elapsed":elapsed,"wall":on_wall,
        "appraisal":piece.sale(),"kept_balance":cash,"sold_balance":f.cash});
    fs::write(
        dir.join("result.json"),
        serde_json::to_vec_pretty(&roundtrip).unwrap(),
    )
    .unwrap();
    println!(
        "Retained, hung, reloaded and sold {} for {}",
        expected.spec().name,
        piece.sale()
    );
}

/// Begin Close-up *before* arrival. The next shot should show the work,
/// even when the player never presses the button a second time.
fn follow_to_work(s: &mut Session, machine: u32) {
    let w = s.g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    let index = f.selected_index();
    f.cancel(index, now);
    f.queue(index, Order::item(Act::Craft, machine), now)
        .unwrap();
    assert!(f.active().task.as_ref().unwrap().walking());
    s.g.goal.distance = 8.;
    s.key(KeyCode::KeyZ);
    assert_eq!(s.g.goal.distance, 4.);
    let mut parts = crate::mesh::Batches::default();
    let mut aimed = false;
    for _ in 0..60 * 16 {
        let before = s.g.goal.yaw;
        s.g.advance_life(1. / 16.);
        s.g.steer(1. / 16.);
        let view = s.g.view(s.gpu.size);
        parts.clear();
        s.g.life
            .draw(&s.g.land, &view, &mut parts, s.g.seconds, 1, true);
        let angular = s.g.goal.yaw - before;
        assert!(angular.sin().atan2(angular.cos()).abs() <= 0.14);
        let p = s.g.life.family().unwrap().active();
        let t = p.task.as_ref().unwrap();
        if t.started && t.elapsed >= 4 {
            let want = s.g.life.view.subject.unwrap().front + 2.39;
            let gap = s.g.camera.yaw - want;
            assert!(
                gap.sin().atan2(gap.cos()).abs() < 0.01 && (s.g.camera.pitch - 0.83).abs() < 0.01,
                "Close-up missed the sewing station"
            );
            aimed = true;
            break;
        }
    }
    assert!(aimed, "Did not reach the sewing station");
}
