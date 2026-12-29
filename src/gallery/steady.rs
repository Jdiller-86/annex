//! Measures shimmer. A still camera should give a still picture, and a slow
//! move should change the picture only by the move itself. Whatever cannot be
//! found near its place in the frame before has blinked.
use super::*;
use glam::vec2;

const SIZE: [u32; 2] = [1280, 720];
const STILL: usize = 16;
const STEPS: usize = 20;
const LEAD: usize = 24;
/// A pixel at rest may wander by a few of 255 levels, and hardly any may
/// change visibly. In motion, little may appear that was not there before.
const RESTLESS: f32 = 3.5;
const BLINKS: f32 = 0.5;
const POPS: f32 = 0.9;
/// Fine contrast that has to survive a move.
const CRISP: f32 = 0.5;

struct Place {
    name: &'static str,
    preset: Start,
    view: [f32; 5],
    hour: f64,
}

const PLACES: [Place; 14] = [
    Place {
        name: "town",
        preset: Start::Town,
        view: [-335., -333., 260., 38., 142.],
        hour: 14.,
    },
    Place {
        name: "plan",
        preset: Start::Town,
        view: [-330., -330., 900., 60., 24.],
        hour: 11.,
    },
    Place {
        name: "towers",
        preset: Start::City,
        view: [-260., -180., 360., 38., 35.],
        hour: 14.,
    },
    Place {
        name: "skyline",
        preset: Start::City,
        view: [-260., -180., 1700., 34., 35.],
        hour: 14.,
    },
    Place {
        name: "street",
        preset: Start::City,
        view: [-330., -300., 45., 9., 66.],
        hour: 14.,
    },
    Place {
        name: "river",
        preset: Start::City,
        view: [900., -1500., 420., 30., 35.],
        hour: 14.,
    },
    // A lawn against a pavement, fine stems against taller grass and
    // trees on both sides of the change from branches to distant crowns.
    Place {
        name: "turf",
        preset: Start::Town,
        view: [-306., -356., 6., 22., 96.],
        hour: 15.5,
    },
    Place {
        name: "meadow",
        preset: Start::Town,
        view: [816., -468., 37., 14., 145.],
        hour: 14.4,
    },
    Place {
        name: "woodland",
        preset: Start::Town,
        view: [862., -485., 244., 24., 165.],
        hour: 14.5,
    },
    // Check the whole picture across the long fades too. At these
    // scales the roof furniture, lit suites and trees occupy few pixels.
    Place {
        name: "rooftops",
        preset: Start::City,
        view: [-260., -180., 795., 48., 35.],
        hour: 14.,
    },
    Place {
        name: "lanterns",
        preset: Start::Metropolis,
        view: [-836., -334., 615., 32., 79.],
        hour: 19.5,
    },
    Place {
        name: "closing",
        preset: Start::City,
        view: [-215., -189., 244., 45., 22.5],
        hour: 21.7,
    },
    Place {
        name: "riverfront",
        preset: Start::Alder,
        view: [412., -67., 1850., 58., 32.],
        hour: 14.7,
    },
    Place {
        name: "valley",
        preset: Start::Valley,
        view: [-633., 1226., 4575., 49., 86.],
        hour: 14.5,
    },
];

type Image = Vec<[f32; 3]>;

fn floats(p: &[u8]) -> Image {
    p.as_chunks::<4>()
        .0
        .iter()
        .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
        .collect()
}

fn far(a: [f32; 3]) -> f32 {
    a[0].abs().max(a[1].abs()).max(a[2].abs())
}

/// Mean, share above 8 and share above 24, all of 255.
fn describe(v: &[f32]) -> [f32; 3] {
    let n = v.len() as f32;
    [
        v.iter().sum::<f32>() / n,
        v.iter().filter(|&&x| x > 8.).count() as f32 * 100. / n,
        v.iter().filter(|&&x| x > 24.).count() as f32 * 100. / n,
    ]
}

impl Gallery {
    fn heat(&self, name: &str, v: &[f32]) {
        let pixels: Vec<u8> = v
            .iter()
            .flat_map(|x| {
                let x = (x * 6.).min(255.) as u8;
                [x, x, x, 255]
            })
            .collect();
        self.gpu
            .save_png(&self.dir.join(format!("{name}.png")), &pixels);
    }

    /// Same roofs, streets, sky and camera. Only the clock, the tenancies
    /// or the building circuits change. This consumes the frozen test city.
    fn closing_time(&mut self, cam: Camera, faults: &mut Vec<String>) -> Value {
        let exposure = |g: &mut Self, name: &str| {
            let image = g.render(cam);
            g.gpu
                .save_png(&g.dir.join(format!("closing-{name}.png")), &image);
            image
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|&&[r, green, b, _]| {
                    3 * u32::from(r) + 6 * u32::from(green) + u32::from(b) > 960
                })
                .count()
        };
        let hour = self.game.hour;
        let evening = exposure(self, "evening");
        self.game.hour = 2.6;
        let late = exposure(self, "late");
        self.game.hour = hour;
        for lot in &mut self.game.city.lots {
            lot.occupied = lot.occupied.div_ceil(4);
        }
        self.game.simulation.revision += 1;
        let rented = exposure(self, "quarter");
        for condition in &mut self.game.simulation.conditions {
            condition.supply[0] = 0.;
        }
        self.game.simulation.revision += 1;
        let outage = exposure(self, "outage");
        for condition in &mut self.game.simulation.conditions {
            condition.supply[0] = 1.;
        }
        for lot in &mut self.game.city.lots {
            lot.occupied = 0;
        }
        self.game.simulation.revision += 1;
        let vacant = exposure(self, "vacant");
        println!(
            "Illuminated pixels at dusk {evening}, late {late}, quarter occupancy {rented}, power cut {outage}, empty {vacant}"
        );
        // Street lamps stay on. Dark buildings with power and an empty
        // building circuit should agree within a few anti-aliased pixels.
        if evening < 1000
            || late * 5 > evening * 4
            || rented * 5 > evening * 4
            || outage * 10 > rented * 9
            || outage.abs_diff(vacant) > 64
        {
            faults.push("window lighting does not follow time, occupancy and power".into());
        }
        json!({"evening":evening,"late":late,"quarter":rented,"outage":outage,"vacant":vacant})
    }

    /// The range of every pixel while nothing moves.
    fn still(&mut self, cam: Camera) -> Vec<f32> {
        self.gpu.reset_view();
        self.draw(cam, 48);
        let mut lo = vec![[255f32; 3]; (SIZE[0] * SIZE[1]) as usize];
        let mut hi = vec![[0f32; 3]; lo.len()];
        for _ in 0..STILL {
            for (i, p) in floats(&self.draw(cam, 1)).into_iter().enumerate() {
                for c in 0..3 {
                    lo[i][c] = lo[i][c].min(p[c]);
                    hi[i][c] = hi[i][c].max(p[c]);
                }
            }
        }
        lo.iter()
            .zip(&hi)
            .map(|(a, b)| far([b[0] - a[0], b[1] - a[1], b[2] - a[2]]))
            .collect()
    }

    /// The largest change from one frame to the next at every pixel while
    /// the clock runs at normal speed. Shadows should creep, never jump.
    fn clock(&mut self, cam: Camera) -> Vec<f32> {
        let hour = self.game.hour;
        self.gpu.reset_view();
        self.draw(cam, 48);
        let mut old = floats(&self.gpu.rgba());
        let mut jump = vec![0f32; old.len()];
        for _ in 0..40 {
            self.game.hour += 1. / 3600.;
            let now = floats(&self.draw(cam, 1));
            for (j, (a, b)) in jump.iter_mut().zip(now.iter().zip(&old)) {
                *j = j.max(far([a[0] - b[0], a[1] - b[1], a[2] - b[2]]));
            }
            old = now;
        }
        self.game.hour = hour;
        jump
    }

    /// Follow the ground from one frame to the next, and look for the same
    /// colour within a pixel of where it should be. What is left has blinked.
    /// Also returns how much fine contrast survives the move.
    fn moving(&mut self, path: impl Fn(f32) -> Camera) -> (Vec<f32>, f32) {
        self.gpu.reset_view();
        self.draw(path(-(LEAD as f32)), 24);
        for i in 1..LEAD {
            self.draw(path(i as f32 - LEAD as f32), 1);
        }
        let live: Vec<Image> = (0..STEPS)
            .map(|i| floats(&self.draw(path(i as f32), 1)))
            .collect();
        let mut flicker = vec![0f32; live[0].len()];
        let [w, h] = SIZE.map(|n| n as usize);
        let screen = vec2(w as f32, h as f32);
        for t in 1..STEPS {
            let now = path(t as f32).scene_view(&self.game, SIZE);
            let old = path(t as f32 - 1.).scene_view(&self.game, SIZE);
            let level = now.target.y;
            for y in 0..h {
                for x in 0..w {
                    let uv = vec2(x as f32 + 0.5, y as f32 + 0.5) / screen;
                    let ray = now.ray(uv);
                    let point = now.eye + ray * ((level - now.eye.y) / ray.y.min(-0.001));
                    let clip = old.vp * point.extend(1.);
                    let at = (vec2(clip.x, -clip.y) / clip.w * 0.5 + 0.5) * screen;
                    let (cx, cy) = (at.x as isize, at.y as isize);
                    if cx < 1 || cy < 1 || cx >= w as isize - 1 || cy >= h as isize - 1 {
                        continue;
                    }
                    let i = y * w + x;
                    let c = live[t][i];
                    // Any colour between those around the old place may
                    // appear at a new fraction of a pixel.
                    let (mut lo, mut hi) = ([255f32; 3], [0f32; 3]);
                    for q in (cy - 1)..=(cy + 1) {
                        for r in (cx - 1)..=(cx + 1) {
                            let p = live[t - 1][q as usize * w + r as usize];
                            for k in 0..3 {
                                lo[k] = lo[k].min(p[k]);
                                hi[k] = hi[k].max(p[k]);
                            }
                        }
                    }
                    let out = [0, 1, 2].map(|k| (c[k] - hi[k]).max(lo[k] - c[k]).max(0.));
                    flicker[i] += far(out) / (STEPS - 1) as f32;
                }
            }
        }
        let detail = |image: &Image| {
            let mut sum = 0.;
            for y in 0..h {
                for x in 1..w {
                    sum += (image[y * w + x][1] - image[y * w + x - 1][1]).abs();
                }
            }
            sum
        };
        let last = path(STEPS as f32 - 1.);
        self.gpu.reset_view();
        let settled = floats(&self.draw(last, 48));
        (flicker, detail(&live[STEPS - 1]) / detail(&settled))
    }
}

pub fn run(mut opts: Options) {
    let arg = |flag: &str| std::env::args().skip_while(|a| a != flag).nth(1);
    let dir = PathBuf::from(arg("--evidence").unwrap_or("artifacts/steady".into()));
    fs::create_dir_all(&dir).expect("create evidence folder");
    let only = arg("--place");
    opts.size = SIZE;
    opts.clean = true;
    opts.layer = Layer::None;
    let mut rows = Vec::new();
    let mut faults = Vec::new();
    for place in PLACES {
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|o| o == place.name))
        {
            continue;
        }
        opts.preset = place.preset;
        let mut game = Game::new(&opts);
        game.set_speed(0);
        game.hour = place.hour;
        let gpu = pollster::block_on(Renderer::new(None, SIZE, &game.land, false));
        let mut g = Gallery {
            game,
            gpu,
            ctx: Default::default(),
            dir: dir.clone(),
        };
        let [x, z, distance, pitch, yaw] = place.view;
        let cam = Camera {
            focus: vec2(x, z),
            distance,
            pitch: pitch.to_radians(),
            yaw: yaw.to_radians(),
        };
        let still = g.still(cam);
        g.heat(&format!("{}-still", place.name), &still);
        let image = g.gpu.rgba();
        g.gpu
            .save_png(&dir.join(format!("{}.png", place.name)), &image);
        let clock = g.clock(cam);
        g.heat(&format!("{}-clock", place.name), &clock);
        let mut row = json!({
            "place": place.name,
            "still": describe(&still),
            "clock": describe(&clock),
        });
        // About a pixel and a half a frame, as in an unhurried move.
        let pace = distance / 720.;
        for motion in ["pan", "orbit", "zoom"] {
            let path = |t: f32| {
                let mut c = cam;
                match motion {
                    "pan" => c.focus += vec2(0.83, 0.56) * pace * t,
                    "orbit" => c.yaw += 0.0011 * t,
                    _ => c.distance *= 1. - 0.0022 * t,
                }
                c
            };
            let (flicker, detail) = g.moving(path);
            g.heat(&format!("{}-{motion}", place.name), &flicker);
            row[motion] = json!(describe(&flicker));
            row[format!("{motion}_detail")] = json!(detail);
        }
        let line = |v: &serde_json::Value| {
            let v = v.as_array().unwrap();
            let n = |i: usize| v[i].as_f64().unwrap();
            format!("[{:.2}, {:.2}, {:.2}]", n(0), n(1), n(2))
        };
        println!(
            "{:8} still {}  clock {}  pan {}  orbit {}  zoom {}  detail {:.2} {:.2} {:.2}",
            place.name,
            line(&row["still"]),
            line(&row["clock"]),
            line(&row["pan"]),
            line(&row["orbit"]),
            line(&row["zoom"]),
            row["pan_detail"].as_f64().unwrap(),
            row["orbit_detail"].as_f64().unwrap(),
            row["zoom_detail"].as_f64().unwrap(),
        );
        let value = |k: &str, i: usize| row[k][i].as_f64().unwrap() as f32;
        for rest in ["still", "clock"] {
            if value(rest, 0) > RESTLESS || value(rest, 2) > BLINKS {
                faults.push(format!("{} shimmers ({rest})", place.name));
            }
        }
        for motion in ["pan", "orbit", "zoom"] {
            if value(motion, 0) > POPS {
                faults.push(format!("{} flickers in a {motion}", place.name));
            }
            if (row[format!("{motion}_detail")].as_f64().unwrap() as f32) < CRISP {
                faults.push(format!("{} blurs in a {motion}", place.name));
            }
        }
        if place.name == "closing" {
            row["lit_pixels"] = g.closing_time(cam, &mut faults);
        }
        rows.push(row);
    }
    fs::write(
        dir.join("steady.json"),
        serde_json::to_vec_pretty(&json!({"size": SIZE, "places": rows})).unwrap(),
    )
    .unwrap();
    assert!(faults.is_empty(), "{faults:#?}");
}
