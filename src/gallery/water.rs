//! A still picture cannot tell a ripple from a flicker. Compare a frozen
//! river against its next frame, its next second and a passing storm.
use super::*;
use crate::{
    climate::{Climate, Season, Settings, Weather},
    mesh::Shape,
};
use glam::{Vec2, vec2};
use std::io::Write;

const SIZE: [u32; 2] = [1280, 720];
const FPS: u32 = 60;

/// Samples on the near half of the water plane, away from passing traffic
/// and the far bank. The active camera, lens and terrain decide the mask.
fn samples(g: &Game, cam: Camera) -> Vec<usize> {
    let v = cam.scene_view(g, SIZE);
    let [w, h] = SIZE;
    let mut offsets = Vec::new();
    for y in (h * 3 / 5..h - 4).step_by(2) {
        for x in (4..w - 4).step_by(2) {
            let ray = v.ray((vec2(x as f32, y as f32) + 0.5) / vec2(w as f32, h as f32));
            if ray.y > -0.02 {
                continue;
            }
            let at = (v.eye - ray * (v.eye.y / ray.y)).xz();
            if g.land.height(at) < -0.35 {
                offsets.push(4 * (y * w + x) as usize);
            }
        }
    }
    assert!(offsets.len() > 3_000, "no open water in this shot");
    offsets
}

/// Mean absolute change and percentage of pixels making a visible jump.
fn delta(indices: &[usize], a: &[u8], b: &[u8]) -> [f64; 2] {
    let mut total = 0usize;
    let mut jumps = 0;
    for &i in indices {
        let d = (0..3).map(|c| a[i + c].abs_diff(b[i + c])).max().unwrap();
        total += d as usize;
        jumps += usize::from(d > 24);
    }
    let n = indices.len() as f64;
    [total as f64 / n, 100. * jumps as f64 / n]
}

impl Gallery {
    fn water_shot(&mut self, name: &str, cam: Camera, film: &mut Option<&mut dyn Write>) -> Value {
        self.game.climate = Climate::new(Settings {
            season: Some(Season::Summer),
            weather: Some(Weather::Clear),
        });
        self.game.seconds = 0.;
        // Render the exact same view without wakes as a control.
        let quiet = (name == "pier").then(|| {
            for c in &mut self.game.scene.chunks {
                for p in c.parts.iter_mut().filter(|p| p.shape == Shape::Water) {
                    p.data.color[3] = 0.;
                }
            }
            self.game.scene.revision += 1;
            self.gpu.reset_view();
            let calm = self.draw(cam, 60);
            for c in &mut self.game.scene.chunks {
                for p in c.parts.iter_mut().filter(|p| p.shape == Shape::Water) {
                    p.data.color[3] = 1.;
                }
            }
            self.game.scene.revision += 1;
            calm
        });
        self.gpu.reset_view();
        let first = self.draw(cam, 44);
        let indices = samples(&self.game, cam);
        let mut prev = first;
        let mut rest = [0f64; 2];
        for _ in 0..16 {
            let still = self.draw(cam, 1);
            for (worst, d) in rest.iter_mut().zip(delta(&indices, &prev, &still)) {
                *worst = worst.max(d);
            }
            prev = still;
        }
        let clear = prev.clone();
        let wake = quiet.map(|q| delta(&indices, &q, &clear));
        self.gpu
            .save_png(&self.dir.join(format!("{name}.png")), &clear);
        let mut jump = [0f64; 2];
        let mut moving = [0.; 2];
        let mut storm = None;
        let frames = if film.is_some() { 4 * FPS } else { FPS };
        let rain = name == "pier";
        let tick = self.game.city.tick;
        for i in 1..=frames + if rain { 3 * FPS } else { 0 } {
            if rain && i == frames + 1 {
                let settings = Settings {
                    weather: Some(Weather::Storm),
                    ..self.game.climate.settings
                };
                self.game
                    .climate
                    .select(settings, self.game.land.seed, self.game.calendar());
            }
            self.game.tick(1. / FPS as f64);
            let now = self.draw(cam, 1);
            if let Some(out) = film {
                out.write_all(&now).expect("write film frame");
            }
            if i <= FPS {
                for (worst, d) in jump.iter_mut().zip(delta(&indices, &prev, &now)) {
                    *worst = worst.max(d);
                }
            }
            if i == FPS {
                moving = delta(&indices, &clear, &now);
                self.gpu
                    .save_png(&self.dir.join(format!("{name}-later.png")), &now);
            }
            prev = now;
        }
        assert_eq!(self.game.city.tick, tick, "paused finances advanced");
        if rain {
            storm = Some(delta(&indices, &clear, &prev));
            self.gpu.save_png(&self.dir.join("storm.png"), &prev);
        }
        let row = json!({"place": name, "samples": indices.len(), "still": rest, "next_frame": jump, "one_second": moving, "storm": storm,"wake":wake});
        println!("{row}");
        row
    }
}

fn shots(g: &mut Gallery, mut film: Option<&mut dyn Write>) -> Vec<Value> {
    // Frame a real tower on the south bank of the crossing. The wake
    // extends downstream and is anchored just upstream of the column.
    let wakes: Vec<_> = g
        .game
        .scene
        .chunks
        .iter()
        .flat_map(|c| &c.parts)
        .filter(|p| p.shape == Shape::Water)
        .map(|p| p.data)
        .collect();
    let wake = wakes
        .iter()
        .filter(|p| p.origin[2].abs() < 55. && p.color[0] >= 5.)
        .max_by(|a, b| a.origin[2].total_cmp(&b.origin[2]))
        .expect("river crossing");
    let current = Vec2::from_angle(wake.origin[3]);
    let pier = vec2(wake.origin[0], wake.origin[2])
        - current * (wake.scale[0] * 0.5 - wake.color[0] * 0.5 - 2.5);
    assert!(g.game.land.flow(pier).dot(current) > 0.12);
    let land = &g.game.land;
    let beach = (3000..4700)
        .map(|z| vec2(-550., z as f32))
        .find(|&p| land.height(p) < -0.4)
        .expect("coast");
    let low = g.game.camera;
    let close = Camera {
        focus: pier + current * 6.,
        distance: 48.,
        pitch: 0.32,
        yaw: 0.54,
    };
    let surf = Camera {
        focus: beach + vec2(0., 18.),
        distance: 156.,
        pitch: 0.55,
        yaw: -0.65,
    };
    println!("{} wakes, pier at {pier}, coast at {beach}", wakes.len());
    [("river", low), ("pier", close), ("coast", surf)]
        .into_iter()
        .map(|(name, cam)| g.water_shot(name, cam, &mut film))
        .collect()
}

pub fn run(mut opts: Options) {
    let dir = std::env::args_os()
        .skip_while(|a| a != "--evidence")
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or("artifacts/water".into());
    fs::create_dir_all(&dir).expect("water evidence folder");
    opts.size = SIZE;
    opts.clean = true;
    opts.preset = Start::City;
    opts.camera = "shore".into();
    opts.distance = None;
    opts.hour = 15.;
    opts.seed = DEFAULT_SEED;
    opts.terrain = Terrain::Basin;
    opts.layer = Layer::None;
    opts.save_path = Some(dir.join("water.annex"));
    let mut game = Game::new(&opts);
    game.set_speed(0);
    let gpu = pollster::block_on(Renderer::new(None, SIZE, &game.land, false));
    let mut g = Gallery {
        game,
        gpu,
        ctx: Default::default(),
        dir: dir.clone(),
    };
    let rows = if std::env::args().any(|a| a == "--clip") {
        #[cfg(feature = "tour")]
        {
            let path = dir.join("water.mp4");
            assert!(
                !path.exists(),
                "choose a new evidence directory for the clip"
            );
            let mut encoder = crate::tour::encoder(&path, SIZE, FPS).expect("start ffmpeg");
            let mut out = encoder.stdin.take().unwrap();
            let rows = shots(&mut g, Some(&mut out));
            drop(out);
            assert!(encoder.wait().unwrap().success(), "write water clip");
            rows
        }
        #[cfg(not(feature = "tour"))]
        panic!("use --features tour to record a clip")
    } else {
        shots(&mut g, None)
    };
    fs::write(
        dir.join("water.json"),
        serde_json::to_vec_pretty(&rows).unwrap(),
    )
    .unwrap();
    for row in &rows {
        let mean = |k: &str| row[k][0].as_f64().unwrap();
        assert!(
            row["still"][1].as_f64().unwrap() < 0.10,
            "unstable reflection: {row}"
        );
        assert!(
            mean("one_second") > 1. && mean("one_second") > mean("still") * 2.,
            "waves must move more than idle jitter: {row}"
        );
        assert!(
            mean("next_frame") < mean("one_second"),
            "water should flow smoothly: {row}"
        );
        if !row["storm"].is_null() {
            assert!(
                row["wake"][1].as_f64().unwrap() > 0.25,
                "pier makes no visible wake: {row}"
            );
            assert!(
                mean("storm") > mean("one_second"),
                "no weather response: {row}"
            );
        }
    }
}
