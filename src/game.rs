use crate::{
    camera::Camera,
    city::{Brush, City, Zone},
    land::{DEFAULT_SEED, Land},
    mesh::Batches,
    render::{Counts, Frame, Renderer},
    road::{RoadKind, Stroke, paths},
    scene::Scene,
    tools::{Tool, Tools},
};
use glam::{Vec2, vec2};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use winit::keyboard::KeyCode;

pub struct Options {
    pub seed: u32,
    pub size: [u32; 2],
    pub capture: Option<PathBuf>,
    pub camera: String,
    pub hour: f32,
    pub vsync: bool,
    pub clean: bool,
    pub frames: Option<u64>,
}

impl Options {
    pub fn parse() -> Self {
        let args: Vec<_> = std::env::args().collect();
        let arg = |flag: &str| {
            args.windows(2)
                .find(|pair| pair[0] == flag)
                .map(|pair| pair[1].as_str())
        };
        let flag = |name: &str| args.iter().any(|s| s == name);
        let size = arg("--size")
            .and_then(|v| v.split_once('x'))
            .and_then(|(x, y)| Some([x.parse().ok()?, y.parse().ok()?]))
            .filter(|s| s[0] >= 800 && s[1] >= 540)
            .unwrap_or([1600, 900]);
        Self {
            seed: arg("--seed")
                .and_then(|s| s.parse().ok())
                .unwrap_or(DEFAULT_SEED),
            size,
            capture: arg("--capture").map(PathBuf::from),
            camera: arg("--camera").unwrap_or("start").into(),
            hour: arg("--hour")
                .and_then(|s| s.parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(14.5)
                .rem_euclid(24.),
            vsync: !flag("--uncapped"),
            clean: flag("--clean"),
            frames: arg("--frames").and_then(|s| s.parse().ok()),
        }
    }
}

pub struct Game {
    pub tools: Tools,
    pub city: City,
    pub land: Land,
    pub scene: Scene,
    pub camera: Camera,
    pub goal: Camera,
    pub keys: HashSet<KeyCode>,
    pub cursor: Vec2,
    pub pan: bool,
    pub orbit: bool,
    pub hud: bool,
    pub counts: Counts,
    pub fps: f32,
    pub seconds: f32,
    pub hour: f32,
    pub speed: u8,
    pub clean: bool,
    pub dynamic: Batches,
}

impl Game {
    pub fn new(opts: &Options) -> Self {
        let land = Land::generate(opts.seed);
        let mut scene = Scene::grow(&land);
        let mut city = City::empty(opts.seed);
        if opts.camera == "layout" {
            let a = vec2(-576., -384.);
            let b = vec2(192., 192.);
            city.road(&land, &paths(a, b, Stroke::Blocks, None), RoadKind::Street)
                .unwrap();
            city.road(
                &land,
                &[[vec2(-576., 0.), vec2(1568., 0.)]],
                RoadKind::Avenue,
            )
            .unwrap();
            city.road(
                &land,
                &paths(b, vec2(-448., 528.), Stroke::Curve, Some(vec2(405., 550.))),
                RoadKind::Street,
            )
            .unwrap();
            for (i, z) in [Zone::Housing, Zone::Commerce, Zone::Industry]
                .into_iter()
                .enumerate()
            {
                let p = a + vec2(256. * i as f32, 0.);
                let _ = city.zone(
                    &land,
                    Brush {
                        a: p,
                        b: p + vec2(256., 576.),
                    },
                    z,
                    i as u8 + 1,
                );
            }
            scene.rebuild(&city, &land);
        }
        let camera = match opts.camera.as_str() {
            "map" => Camera::map(),
            "layout" => Camera {
                focus: vec2(-100., -42.),
                yaw: 0.26,
                pitch: 0.88,
                distance: 955.,
            },
            "bank" => Camera {
                focus: vec2(800., -500.),
                yaw: -0.3,
                pitch: 0.21,
                distance: 165.,
            },
            _ => Camera::default(),
        };
        let mut gallery = false;
        let camera = if let Some(view) = crate::scenarios::gallery_camera(&opts.camera) {
            crate::scenarios::gallery(&mut city);
            scene.rebuild(&city, &land);
            gallery = true;
            view
        } else {
            camera
        };
        println!(
            "Region {}: {} trees",
            opts.seed,
            scene.chunks.iter().map(|c| c.trees.len()).sum::<usize>()
        );
        Self {
            land,
            scene,
            camera,
            goal: camera,
            city,
            tools: Tools::default(),
            keys: HashSet::new(),
            cursor: Vec2::ZERO,
            pan: false,
            orbit: false,
            hud: false,
            counts: Counts::default(),
            fps: 0.,
            seconds: 0.,
            hour: opts.hour,
            speed: if gallery { 0 } else { 1 },
            clean: opts.clean,
            dynamic: Batches::default(),
        }
    }

    pub fn tick(&mut self, dt: f32) {
        use KeyCode::*;
        let key = |a, b| {
            if self.keys.contains(&a) || self.keys.contains(&b) {
                1.
            } else {
                0.
            }
        };
        let movement = vec2(
            key(KeyD, ArrowRight) - key(KeyA, ArrowLeft),
            key(KeyW, ArrowUp) - key(KeyS, ArrowDown),
        );
        let boost = 1. + key(ShiftLeft, ShiftRight) * 1.65;
        self.goal
            .pan(movement * dt * (self.goal.distance * 0.69 + 4.) * boost);
        self.goal.yaw += (key(KeyE, KeyE) - key(KeyQ, KeyQ)) * dt * 1.3;
        self.goal.pitch += (key(PageUp, PageUp) - key(PageDown, PageDown)) * dt;
        self.goal.clamp();
        self.camera.ease(&self.goal, dt);
        self.seconds += dt;
        self.hour = (self.hour + dt * self.speed as f32 / 30.).rem_euclid(24.);
        let f = 1. / dt.max(0.00001);
        if self.fps == 0. {
            self.fps = f;
        } else {
            self.fps += (f - self.fps) * (1. - (-3. * dt).exp());
        }
    }

    pub fn key(&mut self, k: KeyCode) {
        use KeyCode::*;
        match k {
            KeyG => self.tools.grid = !self.tools.grid,
            KeyR => self.tools.choose(Tool::Road(RoadKind::Street)),
            KeyZ if self.keys.contains(&ControlLeft) || self.keys.contains(&SuperLeft) => {
                self.undo()
            }
            KeyZ => self.tools.choose(Tool::Zone(Zone::Housing)),
            KeyB => self.tools.choose(Tool::Remove),
            Escape => self.tools.choose(Tool::Inspect),
            Home => self.goal = Camera::default(),
            KeyM => self.goal = Camera::map(),
            KeyN => {
                self.hour = if (6.0..18.0).contains(&self.hour) {
                    22.
                } else {
                    14.
                }
            }
            F3 => self.hud = !self.hud,
            F2 => self.clean = !self.clean,
            Space => self.speed = if self.speed == 0 { 1 } else { 0 },
            Digit1 => self.speed = 1,
            Digit2 => self.speed = 3,
            Digit3 => self.speed = 8,
            _ => {}
        }
    }

    pub fn motion(&mut self, pos: Vec2, size: [u32; 2]) {
        let delta = pos - self.cursor;
        self.cursor = pos;
        if self.pan {
            self.goal.pan(
                vec2(-delta.x, -delta.y / self.goal.pitch.sin().max(0.25))
                    * self.goal.distance
                    * 0.91
                    / size[1] as f32,
            );
        }
        if self.orbit {
            self.goal.yaw -= delta.x * 0.005;
            self.goal.pitch += delta.y * 0.004;
            self.goal.clamp();
        }
    }

    pub fn cursor_world(&self, size: [u32; 2]) -> Option<Vec2> {
        self.camera.view(&self.land, size).pick(
            self.cursor / vec2(size[0] as f32, size[1] as f32),
            &self.land,
        )
    }

    pub fn zoom(&mut self, amount: f32, size: [u32; 2]) {
        let before = self.goal.distance;
        self.goal.distance *= (-amount * 0.16).exp();
        self.goal.clamp();
        if amount > 0.
            && let Some(p) = self.cursor_world(size)
        {
            self.goal.focus = self.goal.focus.lerp(p, 1. - self.goal.distance / before);
        }
    }

    pub fn draw(
        &mut self,
        renderer: &mut Renderer,
        ctx: &egui::Context,
        mut raw: egui::RawInput,
        capture: Option<&Path>,
    ) -> egui::PlatformOutput {
        let size = renderer.size;
        raw.screen_rect.get_or_insert_with(|| {
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0] as f32, size[1] as f32))
        });
        let mut out = ctx.run_ui(raw, |ui| {
            if !self.clean {
                self.interface(ui);
            }
        });
        let platform = std::mem::take(&mut out.platform_output);
        let view = self.camera.view(&self.land, size);
        self.dynamic.clear();
        self.preview(size);
        let stats = renderer.frame(Frame {
            view: &view,
            land: &self.land,
            scene: &self.scene,
            dynamic: &self.dynamic,
            seconds: self.seconds,
            hour: self.hour,
            overlay: false,
            grid: !self.clean && self.tools.grid && matches!(self.tools.current, Tool::Road(_)),
            gui: Some((ctx, out)),
            capture,
        });
        if let Some(s) = stats {
            self.counts = s;
        }
        platform
    }
}
