//! Studio checks are insufficient. Put each resident in a real game
//! apartment and orbit with the player's follow lens, with no UI or filters.
//! Changing an age, outfit or expression uses the normal model cache.
use super::*;
use people::{Dice, Emotion, Glasses, Profile, SKIN};
use serde_json::json;

const AGES: [u8; 16] = [2, 4, 6, 11, 13, 17, 19, 23, 27, 31, 38, 47, 52, 63, 69, 82];

pub(super) fn run(mut opts: Options, folder: PathBuf) {
    let dir = folder.join("people");
    opts.size = [720, 720];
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
    let w = s.g.life.world.as_mut().unwrap();
    let now = w.clock.now;
    w.active.as_mut().unwrap().floor = 0;
    let f = w.live_mut().unwrap();
    f.members.truncate(1);
    f.selected = f.members[0].id;
    // Remove obstructions from a small area, leaving real windows, floors,
    // sun, exterior shadow and lamps. The play-through covers a busy home.
    let h = &mut f.house;
    let at = house::Spot::new(h.width, h.depth + 3, 0);
    assert_ne!(h.tile(0, at.tile()), 0);
    h.items.retain(|it| {
        it.at
            .is_none_or(|t| t.level != 0 || it.center().distance(at.point()) > 2.4)
    });
    f.members[0].at = at;
    f.members[0].facing = 0;
    f.members[0].task = None;
    f.members[0].sick = false;
    f.members[0].needs = [67.; 7];
    s.g.life.view.walls = draw::Walls::Open;
    s.g.life.touch();
    s.key(KeyCode::KeyZ);
    s.g.clean = true;
    let home = s.g.life.plan().unwrap().frame;
    let mut report = vec![];
    let mut cases = vec![];
    for (i, age) in AGES.into_iter().enumerate() {
        let seed = 4237 + 7919 * i as u32;
        let mut profile = Profile::new(&mut Dice(seed), age);
        // Cover every palette entry and force a few common intersections.
        profile.look.skin = SKIN[(i * 7) % SKIN.len()];
        profile.look.glasses = match i {
            4 | 7 => Glasses::Round,
            11 | 15 => Glasses::Square,
            _ => Glasses::None,
        };
        profile.look.closet[profile.look.wearing as usize].earrings = matches!(i, 5 | 7 | 11 | 14);
        cases.push((format!("r{i:02}"), profile, seed, Emotion::Neutral));
    }
    use Emotion::*;
    for (i, reaction) in [
        Neutral,
        Happy,
        Sad,
        Angry,
        Afraid,
        Embarrassed,
        Flirty,
        Focused,
        Bored,
        Tired,
        Disgusted,
        Surprised,
    ]
    .into_iter()
    .enumerate()
    {
        let (_, p, seed, _) = &cases[8];
        cases.push((format!("expression{i:02}"), p.clone(), *seed, reaction));
    }
    for (name, bio, seed, mood) in cases {
        let sample = name.starts_with('r');
        let w = s.g.life.world.as_mut().unwrap();
        let m = &mut w.live_mut().unwrap().members[0];
        m.bio = bio;
        m.memories.clear();
        m.remember(now, "Reaction study", 12);
        m.memories.front_mut().unwrap().reaction = Some(mood);
        assert_eq!(m.emotion(now), mood);
        let description = json!({"id":name,"seed":seed,"age":m.bio.age,"stage":m.bio.stage().name(),"look":m.bio.look,"expression":mood});
        s.g.life.touch();
        for (angle, yaw, pitch, distance) in [
            ("front", 0., 0.085, 4.),
            ("three-quarter", 0.71, 0.11, 4.),
            ("profile", -1.54, 0.096, 4.),
            ("body", 0.34, 0.14, 5.17),
        ] {
            if !sample && angle != "front" {
                continue;
            }
            let camera = crate::camera::Camera {
                focus: home.locate(at.point()),
                yaw: yaw - home.yaw,
                pitch,
                distance,
            };
            s.g.camera = camera;
            s.g.goal = camera;
            for _ in 0..4 {
                s.frame()
            }
            let file = format!("{name}-{angle}.png");
            s.draw(vec![], Some(&dir.join(&file)));
            let view = s.g.view(s.gpu.size);
            let f = s.g.life.family().unwrap();
            let m = f.active();
            assert!(
                s.g.life.view.handles.iter().any(|(id, _)| *id == m.id),
                "Missing resident in {file}"
            );
            if angle != "body" {
                assert!(view.range() < 1.5, "close-up lens failed for {file}");
            }
            report.push(json!({"case":description,"angle":angle,"file":file,"range":view.range(),"eye":view.eye.to_array(),"target":view.target.to_array()}));
        }
        println!("Recorded {name}  (seed {seed})");
    }
    fs::write(
        dir.join("inspection.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    println!(
        "Rendered {} inspection frames with the in-game camera.",
        report.len()
    );
}
