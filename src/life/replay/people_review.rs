//! Studio checks are insufficient. Put each resident in a real game
//! home and orbit with the player's follow lens, with no UI or filters.
//! Changing an age, outfit or expression uses the normal model cache.
use super::*;
use people::{Bottom, Dice, Emotion, FacialHair, Glasses, Hair, Hat, Profile, SKIN, Shirt, Shoe};
use serde_json::json;

const AGES: [u8; 24] = [
    2, 4, 6, 11, 13, 17, 19, 23, 27, 31, 38, 47, 52, 63, 69, 82, 45, 62, 34, 25, 28, 8, 20, 51,
];

/// The first sixteen are everyday rolls. Exercise unusual combinations
/// explicitly too, particularly intersections between hair, ears and frames.
fn fitting(i: usize, p: &mut Profile) {
    let look = &mut p.look;
    let outfit = &mut look.closet[look.wearing as usize];
    match i {
        16 => {
            look.hair = Hair::Crop;
            look.beard = FacialHair::Mustache;
            outfit.top = Shirt::Sweater;
            look.build = 91;
        }
        17 => {
            look.hair = Hair::Bald;
            look.beard = FacialHair::Goatee;
            look.glasses = Glasses::Round;
            look.breadth = 83;
        }
        18 => {
            look.hair = Hair::Bun;
            look.beard = FacialHair::None;
            outfit.top = Shirt::Dress;
            outfit.earrings = true;
            look.hips = 84;
        }
        19 => {
            look.hair = Hair::Wave;
            look.beard = FacialHair::None;
            outfit.bottom = Bottom::Skirt;
            look.breadth = 13;
        }
        20 => {
            look.hair = Hair::Locks;
            outfit.hat = Hat::Band;
            outfit.shoes = Shoe::Trainer;
            outfit.bottom = Bottom::Jog;
        }
        21 => {
            look.hair = Hair::Wave;
            outfit.hat = Hat::Beanie;
            outfit.shoes = Shoe::Socks;
        }
        22 => {
            look.hair = Hair::Crop;
            outfit.hat = Hat::Cap;
            look.glasses = Glasses::Sun;
            look.height = 90;
        }
        23 => {
            look.hair = Hair::Long;
            outfit.hat = Hat::Sun;
            look.glasses = Glasses::Square;
            look.height = 9;
        }
        _ => {}
    }
}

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
    assert!(s.g.life.view.walls == draw::Walls::Auto);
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
        fitting(i, &mut profile);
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
    let mut comparisons = Vec::new();
    let mut studio = model::ImageStore::default();
    let mut pairs = Vec::new();
    for (index, (name, bio, seed, mood)) in cases.into_iter().enumerate() {
        let sample = name.starts_with('r');
        let w = s.g.life.world.as_mut().unwrap();
        // Habit and animation phase follow the resident ID. Keep one constant
        // for the expression study while varying idle stances across the cast.
        let key = if sample && index != 8 {
            101 + index as u64
        } else {
            2
        };
        w.clock.fraction = draw::portrait_delay(now, key);
        let household = w.live_mut().unwrap();
        household.selected = key;
        let m = &mut household.members[0];
        m.id = key;
        m.bio = bio;
        m.memories.clear();
        m.remember(now, "Reaction study", 12);
        m.memories.front_mut().unwrap().reaction = Some(mood);
        assert_eq!(m.emotion(now), mood);
        let description = json!({"id":name,"resident":key,"seed":seed,"age":m.bio.age,"stage":m.bio.stage().name(),"look":m.bio.look,"expression":mood});
        s.g.life.touch();
        for (angle, yaw, pitch, distance) in [
            ("front", 0., 0.085, 4.),
            ("three-quarter", 0.71, 0.11, 4.),
            ("profile", -1.54, 0.096, 4.),
            ("body", 0.34, 0.27, 5.14),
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
            if sample {
                for _ in 0..11 {
                    s.frame();
                }
                s.draw(vec![], Some(&dir.join(&file)));
            } else {
                let early = dir.join(format!("{name}-transition.png"));
                s.draw(vec![], Some(&early));
                for _ in 0..22 {
                    s.frame();
                }
                s.draw(vec![], Some(&dir.join(&file)));
                let face = read_face(&dir.join(&file));
                let short = read_face(&early);
                comparisons.push((name.clone(), face, short));
            }
            let mouth = (angle == "front").then(|| s.mouth_coverage());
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
            if sample && angle == "front" {
                let proof = format!("{name}-studio.png");
                let (batch, proj) = studio.proof(&mut s.gpu, &s.ctx, key, &m.bio, m.outfit());
                let fitting = s.gpu.save_fitting(&dir.join(&proof));
                let actual = crate::verify::read_rgba(&dir.join(&file), [720, 720]);
                assert_eq!(batch.figures.len(), 1);
                let id = batch.figures[0].0.sculpture.id;
                let live =
                    s.g.dynamic
                        .figures
                        .iter()
                        .find(|f| f.0.sculpture.id == id)
                        .unwrap_or_else(|| panic!("Wrong model or outfit in {file}"));
                pairs.push(json!({"id":name, "file":proof, "live":landmarks(live, view.vp, &actual), "mirror":landmarks(&batch.figures[0],proj,&fitting)}));
                studio.start_mirror(&mut s.gpu, false);
            }
            report.push(json!({"case":description,"angle":angle,"mouth":mouth,"file":file,"range":view.range(),"eye":view.eye.to_array(),"target":view.target.to_array()}));
        }
        println!("Recorded {name}  (seed {seed})");
    }
    fs::write(
        dir.join("pairs.json"),
        serde_json::to_vec_pretty(&pairs).unwrap(),
    )
    .unwrap();
    inspect_expressions(&dir, &comparisons);
    fs::write(
        dir.join("inspection.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    println!(
        "Rendered {} inspection frames and 12 transitions with the in-game camera.",
        report.len()
    );
}

/// Project landmarks with the same rig and camera as the rendered face. A
/// short child, an inclined head and a fitted mirror all need different
/// regions. Sample relative to eye separation, never to an absolute tone.
fn landmarks(
    (person, rot, at, _): &(figure::Figure, glam::Quat, Vec3, Option<Vec3>),
    projection: glam::Mat4,
    pixels: &[u8],
) -> serde_json::Value {
    let size = (pixels.len() as f32 / 4.).sqrt() as usize;
    assert_eq!(size * size * 4, pixels.len());
    let t = &person.tone;
    let project = |x, y, z| {
        let p = Vec3::from_slice(&t.head) + Vec3::new(x, y, z) / t.head[3];
        let world = *at + *rot * (person.joints[figure::rig::HEAD].at(p) * person.scale);
        let clip = projection.project_point3(world);
        vec2(1. + clip.x, 1. - clip.y) * (size as f32 / 2.)
    };
    let [x, y, z, r] = t.eye;
    let left = project(-x, y, z + r);
    let right = project(x, y, z + r);
    let span = left.distance(right);
    let measure = |c: glam::Vec2, width: f32, height: f32| {
        let mut values = vec![];
        let half = vec2(width, height) * span;
        let lo = (c - half).floor().as_uvec2();
        let hi = (c + half).ceil().as_uvec2();
        assert!(c.x > half.x && c.y > half.y && hi.max_element() <= size as u32);
        for j in lo.y..hi.y {
            for i in lo.x..hi.x {
                let start = 4 * (j as usize * size + i as usize);
                let p = &pixels[start..start + 4];
                if p[3] > 230 {
                    values.push(
                        (54 * u32::from(p[0]) + 183 * u32::from(p[1]) + 19 * u32::from(p[2])) / 256,
                    );
                }
            }
        }
        values.sort_unstable();
        let n = values.len();
        assert!(n > 5, "Face is missing at {c}");
        [
            values[n / 10],
            values[n / 2],
            values[9 * n / 10],
            values[99 * n / 100],
        ]
    };
    let sample = |side| {
        let eye = project(side * x, y, z + r);
        let cheek = project(side * x * 1.07, y - 0.024, z + 0.006);
        json!({"eye":eye.to_array(), "light":measure(eye,0.20,0.09),
            "cheek":measure(cheek,0.12,0.085)})
    };
    json!({"span":span,"left":sample(-1.),"right":sample(1.),"size":size,
        "lips":project(0.,t.mouth[0],0.09).to_array()})
}

// Regions enclose the eyes and mouth on the fixed 720px adult portrait.
// Read back the actual PNGs so a missing draw, a frozen facial expression or
// a long temporal trail cannot pass just because the animation state changed.
fn read_face(path: &Path) -> Vec<[u8; 3]> {
    let image = crate::verify::read_rgba(path, [720, 720]);
    image
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(k, _)| (190..465).contains(&(k % 720)) && (208..386).contains(&(k / 720)))
        .map(|(_, p)| [p[0], p[1], p[2]])
        .collect()
}
type Study = (String, Vec<[u8; 3]>, Vec<[u8; 3]>);
fn inspect_expressions(dir: &Path, frames: &[Study]) {
    fn changes(a: &[[u8; 3]], b: &[[u8; 3]]) -> (usize, usize, f32) {
        let mut large = 0;
        let mut distinct = 0;
        let mut total = 0;
        for (a, b) in a.iter().zip(b) {
            let d = (0..3).map(|c| i32::from(a[c].abs_diff(b[c]))).sum::<i32>();
            total += d;
            distinct += usize::from(d >= 3 * 12);
            large += usize::from(d >= 3 * 28);
        }
        (distinct, large, total as f32 / (3 * a.len()) as f32)
    }
    let mut scores = vec![];
    for (name, image, short) in frames {
        let nearest = frames
            .iter()
            .filter(|(n, ..)| n != name)
            .map(|(other, other_image, _)| (changes(image, other_image).0, other))
            .min()
            .unwrap();
        let (changed, strong, mae) = changes(image, short);
        scores.push(json!({"id":name,"nearest":nearest.1,"distinct_pixels":nearest.0,"compared_pixels":image.len(),"transition_changed":changed,"transition_strong":strong,"mean_error":mae}));
    }
    fs::write(
        dir.join("expressions.json"),
        serde_json::to_vec_pretty(&scores).unwrap(),
    )
    .unwrap();
}

impl Session {
    /// Inspect the actual material IDs. If the cooker, wall or planted
    /// garden at the back shows through a grin, it will not have the ID
    /// reserved for people. Use the posed head, not fixed screen pixels.
    pub(super) fn mouth_coverage(&mut self) -> serde_json::Value {
        let head = self.g.life.view.subject.unwrap().head;
        let (model, turn, at, _) = self
            .g
            .dynamic
            .figures
            .iter()
            .find(|(m, t, p, _)| {
                let q = m.joints[figure::rig::HEAD].at(Vec3::from_slice(&m.tone.head)) * m.scale;
                (*p + *t * q).distance(head) < 0.003
            })
            .expect("Selected resident is visible");
        let t = &model.tone;
        let locate = |x: f32, y: f32| {
            let p = Vec3::from_slice(&t.head) + Vec3::new(x, y + t.mouth[0], 0.09) / t.head[3];
            let pt =
                self.project(*at + *turn * (model.joints[figure::rig::HEAD].at(p) * model.scale));
            vec2(pt.x, pt.y) * self.g.tools.pixels
        };
        let center = locate(0., 0.);
        let half = vec2(
            center.distance(locate(t.mouth[1] * 1.49, 0.)),
            center.distance(locate(0., 0.018)),
        );
        let [x, y] = (center - half).floor().as_uvec2().to_array();
        let [r, b] = (center + half).ceil().as_uvec2().to_array();
        let [width, height] = self.gpu.size;
        assert!(x > 0 && y > 0 && r < width && b < height);
        let pixels = self.gpu.world_rgba();

        // The chin tapers away in the bottom corners. Flood the background
        // inward from the border. A slit between teeth and cheek is enclosed.
        let w = (r - x) as usize;
        let mask: Vec<_> = (y..b)
            .flat_map(|j| (x..r).map(move |i| ((j * width + i) * 4 + 3) as usize))
            .map(|index| !person_pixel(pixels[index]))
            .collect();
        let checked = mask.iter().filter(|v| !**v).count();
        let holes = holes_in_mask(w, mask);
        let stats = json!({"bounds":[x,y,r,b],"pixels":checked,"holes":holes});
        println!("Mouth coverage {stats}");
        assert!(
            checked > 300 && holes == 0,
            "Visible background through the lips {stats}"
        );
        stats
    }
}
fn holes_in_mask(w: usize, mut background: Vec<bool>) -> usize {
    let len = background.len();
    let mut fringe: Vec<_> = (0..len)
        .filter(|&i| background[i] && (i < w || i >= len - w || i % w == 0 || i % w == w - 1))
        .collect();
    while let Some(i) = fringe.pop() {
        if !std::mem::take(&mut background[i]) {
            continue;
        }
        if i >= w {
            fringe.push(i - w)
        }
        if i < len - w {
            fringe.push(i + w)
        }
        if i % w > 0 {
            fringe.push(i - 1)
        }
        if i % w < w - 1 {
            fringe.push(i + 1)
        }
    }
    background.into_iter().filter(|&v| v).count()
}
#[cfg(test)]
#[test]
fn background_beside_the_jaw_is_fine_but_never_inside_it() {
    let mask = [".......+", "..++....", "...+....", "+......+", "++....++"];
    assert_eq!(
        holes_in_mask(8, mask.join("").bytes().map(|v| v == b'+').collect()),
        3
    );
}
