//! Optional offline recording of the production GPU, HUD and city model.
//! Camera cuts switch between an empty-map playthrough and named samples.
//! This path never reads or writes the player's save slots.
mod seasons;
use crate::{
    camera::Camera,
    game::{Game, Options},
    hud::dock,
    land::{DEFAULT_SEED, Terrain},
    overlay::Layer,
    play::{self, Action, Start},
    render::Renderer,
    tools::{Pane, Tool},
};
use egui::{
    Color32, Event, FontId, Id, LayerId, Order, PointerButton, RawInput, Rect, Stroke, Ui, pos2,
};
use glam::{Vec2, Vec3Swizzles, vec2};
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::Arc,
};
use winit::keyboard::KeyCode;

const INK: Color32 = Color32::from_rgb(15, 28, 39);
const SEA: Color32 = Color32::from_rgb(106, 229, 189);

#[derive(Clone, Copy)]
struct Caption {
    heading: &'static str,
    note: &'static str,
    cursor: Vec2,
    dragging: bool,
    fade: f32,
    time_lapse: bool,
}

fn overlay(ui: &mut Ui) {
    let Some(c) = ui
        .ctx()
        .data(|data| data.get_temp::<Caption>(Id::unique("tour")))
    else {
        return;
    };
    let rect = ui.ctx().content_rect();
    let painter = ui
        .ctx()
        .layer_painter(LayerId::new(Order::Foreground, Id::unique("tour")));
    let unit = rect.width() / 1600.;
    if !c.heading.is_empty() {
        let title = c.heading == "ANNEX";
        let x = rect.left() + 54. * unit;
        let y = rect.bottom() - 75. * unit - if c.time_lapse { 150. } else { 0. };
        let fs = if title { 58. } else { 31. };
        let label = painter.layout_no_wrap(
            c.heading.to_owned(),
            FontId::proportional(fs * unit),
            Color32::WHITE,
        );
        let sub = painter.layout_no_wrap(c.note.to_owned(), FontId::proportional(18. * unit), SEA);
        let pad = if title { 70. * unit } else { 0. };
        let w = (label.size().x + pad).max(sub.size().x);
        let h = label.size().y;
        let bounds = Rect::from_min_max(
            pos2(x - 20. * unit, y - h - 17. * unit),
            pos2(x + w + 24. * unit, y + 40. * unit),
        );
        painter.rect_filled(bounds, 11, Color32::from_rgba_unmultiplied(10, 24, 33, 220));
        if title {
            for (a, b, x1, y1) in crate::brand::STROKES {
                let p = |u, v| pos2(x + u * unit * 2., y - h * 0.5 + (v - 12.) * unit * 2.);
                painter.line_segment([p(a, b), p(x1, y1)], Stroke::new(6. * unit, SEA));
            }
        }
        painter.galley(pos2(x + pad, y - h), label, Color32::WHITE);
        painter.galley(pos2(x, y), sub, SEA);
    }
    if c.cursor != Vec2::NEG_ONE {
        let at = pos2(c.cursor.x, c.cursor.y);
        let r = if c.dragging { 9. } else { 6. };
        painter.circle_stroke(at, r + 1., Stroke::new(3.7, INK));
        painter.circle_stroke(
            at,
            r,
            Stroke::new(2.3, if c.dragging { SEA } else { Color32::WHITE }),
        );
        painter.circle_filled(at, 1.8, Color32::WHITE);
    }
    if c.fade > 0. {
        painter.rect_filled(rect, 0, Color32::from_black_alpha((c.fade * 255.) as u8));
    }
}

struct Film<'a> {
    game: Game,
    gpu: Renderer,
    ctx: egui::Context,
    options: Options,
    caption: Caption,
    frames: u32,
    fps: u32,
    out: &'a mut dyn Write,
}

fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

impl Film<'_> {
    fn draw(&mut self, events: Vec<Event>, record: bool) -> io::Result<()> {
        let caption = self.caption;
        self.ctx
            .data_mut(|data| data.insert_temp(Id::unique("tour"), caption));
        let input = RawInput {
            events,
            time: Some(self.frames as f64 / self.fps as f64),
            ..Default::default()
        };
        self.game.draw(&mut self.gpu, &self.ctx, input, None);
        assert!(self.game.rendered);
        if record {
            self.out.write_all(&self.gpu.rgba())?;
            self.frames += 1;
        }
        Ok(())
    }
    fn warm(&mut self) -> io::Result<()> {
        self.gpu.reset_view();
        for _ in 0..13 {
            self.draw(vec![], false)?;
        }
        Ok(())
    }
    fn cut(
        &mut self,
        preset: Start,
        camera: &str,
        hour: f64,
        hud: bool,
        heading: &'static str,
        note: &'static str,
    ) -> io::Result<()> {
        println!(
            "{:.2}s  {camera}  {heading}",
            self.frames as f32 / self.fps as f32
        );
        self.options.camera = camera.into();
        self.options.preset = preset;
        self.options.hour = hour;
        self.options.clean = !hud;
        self.game = Game::new(&self.options);
        self.caption = Caption {
            heading,
            note,
            cursor: Vec2::NEG_ONE,
            dragging: false,
            fade: 0.,
            time_lapse: false,
        };
        self.warm()
    }
    fn shot(&mut self, seconds: f32, mut script: impl FnMut(&mut Self, f32)) -> io::Result<()> {
        let rate = if self.caption.time_lapse { 8. } else { 1. };
        let count = (seconds * self.fps as f32).round().max(2.) as u32;
        for i in 0..count {
            script(self, i as f32 / (count - 1) as f32);
            self.game.tick(rate / self.fps as f64);
            self.draw(vec![], true)?;
        }
        Ok(())
    }
    fn hold(&mut self, seconds: f32) -> io::Result<()> {
        self.shot(seconds, |_, _| {})
    }
    fn camera(&mut self, view: Camera) {
        self.game.camera = view;
        self.game.goal = view;
    }
    fn move_to(&mut self, seconds: f32, end: Camera) -> io::Result<()> {
        let start = self.game.camera;
        self.shot(seconds, |f, t| {
            let t = 0.55 * t + 0.45 * ease(t);
            f.camera(Camera {
                focus: start.focus.lerp(end.focus, t),
                pitch: start.pitch + (end.pitch - start.pitch) * t,
                distance: start.distance * (end.distance / start.distance).powf(t),
                yaw: start.yaw + (end.yaw - start.yaw) * t,
            });
        })
    }
    fn point(&mut self, pos: Vec2) {
        let size = self.gpu.size;
        let view = self.game.view(size);
        let ndc = view.vp.project_point3(self.game.land.ground(pos));
        let p = (ndc.xy() * vec2(0.5, -0.5) + 0.5) * Vec2::from_array(size.map(|v| v as f32));
        assert!(
            !self.game.tools.blocks_world(p),
            "HUD covers the build site at {p}"
        );
        self.game.motion(p, size);
        self.caption.cursor = p / self.game.tools.pixels;
    }
    fn gesture(&mut self, action: Action, duration: f32) -> io::Result<()> {
        let (tool, a, b) = match action {
            Action::Road(a, b, k, s) => {
                self.game.tools.stroke = s;
                (Tool::Road(k), a, b)
            }
            Action::Zone(a, b, z, d) => {
                self.game.tools.density = d;
                (Tool::Zone(z), a, b)
            }
            Action::Place(p, service) => (Tool::Place(service), p, p),
        };
        self.game.tools.choose(tool);
        self.point(a);
        self.hold(0.13 * duration)?;
        let before = (self.game.city.cash, self.game.city.lots.len());
        self.game.mouse(true, self.gpu.size);
        self.caption.dragging = true;
        self.shot(duration * 0.65, |f, t| f.point(a.lerp(b, ease(t))))?;
        self.game.mouse(false, self.gpu.size);
        self.caption.dragging = false;
        assert_ne!(
            before,
            (self.game.city.cash, self.game.city.lots.len()),
            "Failed {action:?}  {}",
            self.game.tools.message
        );
        self.game.cursor = Vec2::NEG_ONE;
        self.caption.cursor = Vec2::NEG_ONE;
        self.hold(0.22 * duration)
    }
    fn town(&mut self) -> io::Result<()> {
        self.cut(Start::Empty, "start", 10.6, true, "", "")?;
        self.game.key(KeyCode::Space);
        self.camera(Camera {
            // Leave room underneath the whole draft for the build tray.
            focus: vec2(-320., -140.),
            distance: 1300.,
            yaw: -0.04,
            pitch: 1.41,
        });
        self.warm()?;
        self.hold(1.)?;
        for (n, action) in play::draft(vec2(-640., -576.), 0).into_iter().enumerate() {
            let seconds = match n {
                0 => 2.1,
                1..=2 => 1.15,
                3..=5 => 0.92,
                6..=13 => 0.48,
                14..=15 => 1.25,
                _ => 0.88,
            };
            self.gesture(action, seconds)?;
        }
        self.game.key(KeyCode::Escape);
        self.game.key(KeyCode::Digit3);
        self.caption.time_lapse = true;
        self.caption.heading = "Time lapse";
        self.caption.note = "Five months of neighborhood growth";
        self.move_to(
            5.3,
            Camera {
                focus: vec2(-308., -258.),
                distance: 551.,
                pitch: 0.73,
                yaw: -0.66,
            },
        )?;
        self.caption.time_lapse = false;
        self.caption.heading = "";
        self.caption.note = "";
        self.game.key(KeyCode::KeyF);
        self.hold(2.3)?;
        self.click(self.game.tools.pane_point(1254., 114.))?;
        assert_eq!(self.game.tools.pane, Pane::Trends);
        self.hold(1.1)?;
        self.click(self.game.tools.pane_point(1132., 152.))?;
        self.hold(2.0)?;
        assert!(self.game.city.months.len() >= 5);
        self.game.key(KeyCode::Escape);
        let s = &self.game.simulation.stats;
        println!(
            "New district: {} people, {} jobs, {} buildings",
            s.population(),
            s.jobs(),
            s.developed
        );
        assert!(s.population() >= 500 && s.developed > 200);
        // Growth has overtaken the first power plant. Visit the network
        // from the advisor, then accept its priced funding change.
        let dark = s.unmet[0];
        assert!(dark > 0);
        let center = self.ctx.content_rect().center();
        self.game.set_speed(0);
        self.game.key(KeyCode::KeyU);
        self.hold(2.6)?;
        self.click(center + egui::vec2(382., -99.))?;
        assert_eq!(self.game.overlay, Layer::Power);
        self.hold(2.6)?;
        self.game.key(KeyCode::Escape);
        self.game.key(KeyCode::KeyU);
        self.hold(0.8)?;
        self.click(center + egui::vec2(382., -135.))?;
        assert_eq!(self.game.simulation.stats.unmet[0], 0);
        println!("Advisor restored power to {dark} plots");
        self.hold(1.85)?;
        self.game.key(KeyCode::KeyC);
        self.hold(2.45)?;
        self.game.key(KeyCode::Escape);
        Ok(())
    }
    fn click(&mut self, p: egui::Pos2) -> io::Result<()> {
        self.caption.cursor = vec2(p.x, p.y);
        self.game
            .motion(self.caption.cursor * self.game.tools.pixels, self.gpu.size);
        self.draw(vec![Event::PointerMoved(p)], true)?;
        self.hold(0.45)?;
        for pressed in [true, false] {
            self.caption.dragging = pressed;
            self.draw(
                vec![Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
                true,
            )?;
        }
        self.caption.cursor = Vec2::NEG_ONE;
        self.game.cursor = Vec2::NEG_ONE;
        self.draw(vec![Event::PointerGone], true)
    }

    fn traffic(&mut self) -> io::Result<()> {
        self.cut(Start::City, "skyline", 15.1, true, "", "")?;
        self.hold(1.5)?;
        self.click(dock::advice(1).center())?;
        assert_eq!(self.game.overlay, Layer::Traffic);
        self.hold(2.2)?;
        let before = self.game.simulation.stats.peak_traffic;
        let focus = self.game.goal.focus;
        let cash = self.game.city.cash;
        // The callout sits above the projected midpoint of the selected road.
        let center = self.ctx.content_rect().center();
        self.click(center - egui::vec2(0., 63.))?;
        let (edge, _) = self.game.city.roads.closest(focus, 0.5).unwrap();
        let after = self.game.simulation.network.load[edge];
        assert!(after < before && self.game.city.cash < cash);
        println!("Widened avenue: {before:.2} -> {after:.2} load");
        self.hold(2.25)
    }
}

impl Film<'_> {
    fn reel(&mut self) -> io::Result<()> {
        self.cut(
            Start::City,
            "river",
            17.25,
            false,
            "ANNEX",
            "River basin     /     10.24 × 10.24 km",
        )?;
        self.shot(4.7, |f, t| {
            f.camera(Camera {
                focus: vec2(744. - t * 50., -8.),
                distance: 316. - 88. * t,
                yaw: 0.31 + 0.41 * t,
                pitch: 0.157 - 0.037 * t,
            });
            f.caption.fade = (1. - t * 8.).max(0.);
        })?;
        self.town()?;
        self.cut(
            Start::Valley,
            "suburb",
            15.3,
            false,
            "Valley towns",
            "Ten outlying settlements on one network",
        )?;
        self.move_to(
            4.8,
            Camera {
                focus: vec2(-846., 3140.),
                distance: 728.,
                yaw: -0.16,
                pitch: 0.48,
            },
        )?;
        self.cut(
            Start::Empty,
            "farmyard",
            16.3,
            false,
            "Farms",
            "Orchards, fields and farm buildings",
        )?;
        self.move_to(
            3.8,
            Camera {
                yaw: 2.24,
                distance: 92.,
                pitch: 0.212,
                ..self.game.camera
            },
        )?;
        self.cut(
            Start::Empty,
            "works",
            14.4,
            false,
            "Industry",
            "Workshops, freight halls and process plants",
        )?;
        self.move_to(
            3.8,
            Camera {
                yaw: -0.12,
                distance: 162.,
                pitch: 0.46,
                ..self.game.camera
            },
        )?;
        self.cut(Start::City, "street", 13.65, false, "", "")?;
        self.move_to(
            5.,
            Camera {
                focus: vec2(-691., -288.),
                ..Camera::street()
            },
        )?;
        self.traffic()?;
        self.market_line()?;
        self.districts()?;
        self.snowfall()?;
        self.cut(Start::Empty, "retail", 19.65, false, "", "")?;
        self.move_to(
            3.4,
            Camera {
                yaw: 1.84,
                distance: 19.,
                pitch: 0.1,
                ..self.game.camera
            },
        )?;
        self.cut(
            Start::Metropolis,
            "skyline",
            16.65,
            false,
            "Metropolis",
            "More than 340,000 residents",
        )?;
        self.shot(8., |f, t| {
            f.game.hour = 16.65 + 4.65 * f64::from(ease(t));
            f.camera(Camera {
                focus: vec2(-723. - 285. * t, -240. + t * 110.),
                yaw: 1.23 - 0.66 * t,
                distance: 1050. + 520. * t,
                pitch: 0.325 + t * 0.21,
            });
            f.caption.fade = ((t - 0.891) * 9.2).max(0.);
        })
    }
}

pub(crate) fn encoder(
    path: &std::path::Path,
    [w, h]: [u32; 2],
    fps: u32,
) -> io::Result<std::process::Child> {
    Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-n",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgba",
            "-video_size",
            &format!("{w}x{h}"),
            "-framerate",
            &fps.to_string(),
            "-i",
            "pipe:0",
            "-an",
            "-c:v",
            "libx264",
            "-preset",
            if fps == 12 { "veryfast" } else { "fast" },
            "-crf",
            "17",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
}

pub fn record(mut options: Options, path: PathBuf) -> io::Result<()> {
    let path = std::path::absolute(path)?;
    let [w, h] = options.size;
    if w < 1280
        || h < 720
        || !w.is_multiple_of(2)
        || !h.is_multiple_of(2)
        || path.extension().is_none_or(|e| e != "mp4")
    {
        return Err(io::Error::other(
            "Use a .mp4 file and even dimensions of at least 1280x720",
        ));
    }
    if path.exists() {
        return Err(io::Error::other("Choose a new output filename"));
    }
    fs::create_dir_all(path.parent().unwrap())?;
    options.seed = DEFAULT_SEED;
    options.terrain = Terrain::Basin;
    options.benchmark = false;
    options.preset = Start::Empty;
    options.camera = "start".into();
    options.distance = None;
    options.setup = false;
    options.district_demo = false;
    options.pane = Pane::None;
    options.layer = Layer::None;
    options.minimap = false;
    options.save_path = Some(path.with_extension("tour.annex"));
    let fps = if std::env::args().any(|s| s == "--draft") {
        12
    } else {
        60
    };
    let game = Game::new(&options);
    let gpu = pollster::block_on(Renderer::new(None, options.size, &game.land, false));
    let ctx = egui::Context::default();
    ctx.on_end_pass("tour notes", Arc::new(overlay));
    let mut child = encoder(&path, [w, h], fps)?;
    let mut out = child.stdin.take().unwrap();
    let mut film = Film {
        game,
        gpu,
        ctx,
        options,
        frames: 0,
        fps,
        out: &mut out,
        caption: Caption {
            heading: "",
            note: "",
            cursor: Vec2::NEG_ONE,
            dragging: false,
            fade: 0.,
            time_lapse: false,
        },
    };
    let result = if std::env::args().any(|s| s == "--rooftops") {
        film.rooftops()
    } else if std::env::args().any(|s| s == "--postcard") {
        film.postcard()
    } else {
        film.reel()
    };
    let frames = film.frames;
    drop(film);
    drop(out);
    let status = child.wait()?;
    result?;
    if !status.success() {
        return Err(io::Error::other(format!("Encoder failed ({status})")));
    }
    println!("Saved {frames} frames at {fps} fps to {}", path.display());
    Ok(())
}
