//! Wall-clock frame pacing. Offscreen tests wait for GPU completion every frame.
//! Native intervals include the event loop and presentation. End-of-run GPU
//! completion is timed separately, outside the live frame distribution.
use crate::{
    camera::Camera,
    game::{Game, Options},
    render::{Counts, Renderer},
};
use glam::{Vec2, Vec3Swizzles, vec2};
use serde::Serialize;
mod planning;
mod refresh;
pub use refresh::Present;
use refresh::Refresh;
use std::{fs, path::PathBuf, time::Instant};

const CAMERAS: [&str; 3] = ["street", "overview", "orbit"];
const TARGET_MS: f64 = 1000. / 165.;

#[derive(Serialize)]
struct Report {
    revision: Option<&'static str>,
    cpu: Option<String>,
    arch: &'static str,
    package: &'static str,
    present_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frame_cap: Option<u32>,
    monitor_millihertz: Option<u32>,
    initial_overlay: crate::overlay::Layer,
    initial_speed: u8,
    adapter: String,
    os: &'static str,
    resolution: [u32; 2],
    mode: &'static str,
    fullscreen: bool,
    hud: bool,
    hour: f64,
    initial_tick: u64,
    preset: crate::play::Start,
    initial_features: planning::Features,
    climate: crate::climate::Settings,
    seed: u32,
    residents: u32,
    developed_lots: usize,
    footprint_m: [u32; 2],
    road_segments: usize,
    trees: usize,
    warmup_frames: usize,
    samples: Vec<Summary>,
    /// From a real shelf change to the first GPU-complete frame in
    /// which every visible thumbnail has been painted.
    #[cfg(feature = "households")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    shopping: Vec<Shelf>,
    #[cfg(feature = "households")]
    #[serde(skip_serializing_if = "Option::is_none")]
    crossings: Option<crate::life::replay::crossings::Crossings>,
}
#[cfg(feature = "households")]
const PAGE_FRAMES: usize = 120;
#[cfg(feature = "households")]
#[derive(Serialize, Default)]
struct Shelf {
    section: &'static str,
    images: usize,
    missing_at_start: usize,
    ready_ms: Option<f64>,
    #[serde(skip)]
    elapsed: f64,
}

#[derive(Serialize, Debug)]
struct Summary {
    view: &'static str,
    frames: usize,
    ticks: u64,
    end_residents: u32,
    end_buildings: usize,
    mean_fps: f64,
    final_gpu_wait_ms: f64,
    fps_including_final_wait: f64,
    low_1pct_fps: f64,
    mean_ms: f64,
    p95_ms: f64,
    p99_ms: f64,
    worst_ms: f64,
    frames_over_165_budget: usize,
    intervals_above_1_5_refresh: usize,
    edit_frames: usize,
    slowest_edit_ms: f64,
    mean_draws: f64,
    mean_scene_draws: f64,
    mean_hud_draws: f64,
    max_draws: usize,
    mean_chunks: f64,
    mean_instances: f64,
    mean_triangles: f64,
    max_tick_ms: f64,
    gpu: Option<GpuSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dxgi: Option<Refresh>,
}

#[derive(Serialize, Debug)]
struct GpuSummary {
    mean_ms: f64,
    p99_ms: f64,
    worst_ms: f64,
    frames_over_165_budget: usize,
}
impl GpuSummary {
    fn measure(samples: &[Sample]) -> Option<Self> {
        let mut times = samples
            .iter()
            .map(|s| s.gpu_ms)
            .collect::<Option<Vec<_>>>()?;
        times.sort_unstable_by(f64::total_cmp);
        let n = times.len();
        Some(Self {
            mean_ms: round(times.iter().sum::<f64>() / n as f64),
            p99_ms: round(times[(99 * n).div_ceil(100) - 1]),
            worst_ms: round(times[n - 1]),
            frames_over_165_budget: times.iter().filter(|&&ms| ms > TARGET_MS).count(),
        })
    }
}

#[derive(Default, Clone, Copy)]
struct Sample {
    gpu_ms: Option<f64>,
    elapsed_ms: f64,
    tick_ms: f64,
    event_ms: f64,
    counts: Counts,
    edit: bool,
    display: Option<Present>,
    shown: Option<Present>,
}

fn round(n: f64) -> f64 {
    (n * 1000.).round() / 1000.
}
fn summarize(
    view: &'static str,
    samples: &[Sample],
    ticks: u64,
    end_residents: u32,
    end_buildings: usize,
    final_wait_ms: f64,
) -> Summary {
    let mut times: Vec<_> = samples.iter().map(|s| s.elapsed_ms).collect();
    times.sort_unstable_by(f64::total_cmp);
    let frames = times.len();
    let slowest = frames.div_ceil(100);
    let ms = times.iter().sum::<f64>() / frames as f64;
    let low_ms = times[frames - slowest..].iter().sum::<f64>() / slowest as f64;
    let p = |pct: usize| round(times[(pct * frames).div_ceil(100) - 1]);
    let avg = |f: fn(Counts) -> usize| {
        round(samples.iter().map(|s| f(s.counts)).sum::<usize>() as f64 / frames as f64)
    };
    Summary {
        view,
        frames,
        ticks,
        end_residents,
        end_buildings,
        mean_fps: round(1000. / ms),
        final_gpu_wait_ms: round(final_wait_ms),
        fps_including_final_wait: round(1000. / (ms + final_wait_ms / frames as f64)),
        low_1pct_fps: round(1000. / low_ms),
        mean_ms: round(ms),
        p95_ms: p(95usize),
        p99_ms: p(99),
        worst_ms: round(times[frames - 1]),
        frames_over_165_budget: times.iter().filter(|&&v| v > TARGET_MS).count(),
        intervals_above_1_5_refresh: times.iter().filter(|&&v| v > 1.5 * TARGET_MS).count(),
        edit_frames: samples.iter().filter(|s| s.edit).count(),
        slowest_edit_ms: round(
            samples
                .iter()
                .filter(|s| s.edit)
                .map(|s| s.elapsed_ms)
                .fold(0., f64::max),
        ),
        mean_draws: avg(|c| c.draws),
        mean_scene_draws: avg(|c| c.draws - c.hud_draws),
        mean_hud_draws: avg(|c| c.hud_draws),
        max_draws: samples.iter().map(|s| s.counts.draws).max().unwrap_or(0),
        mean_chunks: avg(|c| c.chunks),
        mean_instances: avg(|c| c.instances),
        mean_triangles: avg(|c| c.triangles),
        gpu: GpuSummary::measure(samples),
        dxgi: Refresh::measure(samples),
        max_tick_ms: round(samples.iter().map(|s| s.tick_ms).fold(0., f64::max)),
    }
}

pub struct Runner {
    report: Report,
    views: &'static [&'static str],
    construction_corner: Vec2,
    path: PathBuf,
    trace: bool,
    frames: usize,
    count: usize,
    last: Instant,
    start_tick: u64,
    history_len: usize,
    samples: Vec<Sample>,
}

fn benchmark_mode(mode: Option<wgpu::PresentMode>) -> &'static str {
    // A window may support only FIFO even when uncapped was requested.
    match mode {
        None => "offscreen-gpu-wait",
        Some(wgpu::PresentMode::Immediate | wgpu::PresentMode::Mailbox) => "native-uncapped",
        Some(_) => "native-vsync",
    }
}

impl Runner {
    pub fn new(
        game: &mut Game,
        opts: &Options,
        r: &mut Renderer,
        monitor_millihertz: Option<u32>,
    ) -> Self {
        let minimum = if opts.camera == "planning" {
            planning::STAGES as u64
        } else {
            10
        };
        #[cfg(feature = "households")]
        let minimum = if opts.camera == "handoff" {
            crate::life::replay::crossings::MIN_FRAMES
        } else {
            minimum
        };
        let frames = opts.frames.unwrap_or(2400).clamp(minimum, 2_000_000) as usize;
        let present_mode = r.present_mode();
        let frame_cap = r.pacing().limit();
        let mode = if frame_cap.is_some() {
            "native-limited"
        } else {
            benchmark_mode(present_mode)
        };
        #[cfg(feature = "households")]
        if opts.camera == "studio" {
            game.clean = false;
            game.studio_turn(0., false);
        }
        #[cfg(feature = "households")]
        if opts.camera == "shop" {
            // Shop thumbnails must use the actual interactive scheduling
            // policy, unlike offline captures that need deterministic art.
            crate::life::figure::never_wait();
            game.clean = false;
            game.shop_page(None);
        }
        #[cfg(feature = "households")]
        let crossings = (opts.camera == "handoff")
            .then(|| crate::life::replay::crossings::Crossings::new(game, opts));
        let report = Report {
            revision: option_env!("ANNEX_REVISION"),
            cpu: std::env::var("ANNEX_BENCH_CPU").ok(),
            arch: std::env::consts::ARCH,
            package: env!("CARGO_PKG_VERSION"),
            present_mode: present_mode.map(|m| format!("{m:?}")),
            frame_cap,
            monitor_millihertz,
            initial_overlay: game.overlay,
            initial_speed: game.speed,
            adapter: r.adapter_name.clone(),
            os: std::env::consts::OS,
            resolution: r.size,
            mode,
            fullscreen: opts.fullscreen == Some(true) && opts.present,
            hud: !game.clean,
            hour: game.hour,
            initial_tick: game.city.tick,
            preset: opts.preset,
            initial_features: planning::Features::inspect(game),
            climate: game.climate.settings,
            seed: game.city.seed,
            residents: game.simulation.stats.population(),
            developed_lots: game.simulation.stats.developed,
            footprint_m: crate::play::valley::footprint(&game.city),
            road_segments: game.city.roads.edges.len(),
            trees: game
                .scene
                .chunks
                .iter()
                .map(|c| c.trees.iter().filter(|t| !t.cleared).count())
                .sum(),
            warmup_frames: opts.warmup,
            samples: Vec::new(),
            #[cfg(feature = "households")]
            shopping: Vec::new(),
            #[cfg(feature = "households")]
            crossings,
        };
        println!(
            "Benchmark {mode} at {:?}, {} warm-up and {frames} measured frames per camera",
            r.size, opts.warmup
        );
        let views: &'static [&'static str] = match opts.camera.as_str() {
            "street" => &["street"],
            "home" => &["home"],
            #[cfg(feature = "households")]
            "studio" => &["studio"],
            #[cfg(feature = "households")]
            "handoff" => &["handoff"],
            #[cfg(feature = "households")]
            "shop" => &["shop"],
            "overview" | "map" => &["overview"],
            "orbit" => &["orbit"],
            "growth" => &["growth"],
            "play" => &["play"],
            "planning" => &["planning"],
            "construction" => &["construction"],
            "zoom" => &["zoom"],
            "neighbourhood" => &["neighbourhood"],
            "woodland" => &["woodland"],
            "meadow" => &["meadow"],
            "river" => &["river"],
            "all" => &[
                "street",
                "overview",
                "orbit",
                "construction",
                "zoom",
                "river",
            ],
            _ => &CAMERAS,
        };
        let mut runner = Self {
            report,
            views,
            construction_corner: match opts.preset {
                crate::play::Start::Metropolis => vec2(-1792., 1728.),
                crate::play::Start::Crossroads => vec2(-2464., -1408.),
                _ => vec2(-2432., -768.),
            },
            path: opts.report.clone(),
            trace: opts.trace,
            frames,
            count: 0,
            last: Instant::now(),
            start_tick: 0,
            history_len: game.tools.history.len(),
            samples: Vec::with_capacity(frames),
        };
        runner.next_view(game, r);
        runner
    }
    fn next_view(&mut self, game: &mut Game, r: &mut Renderer) {
        // Warm the very same queries as the measured frames. The interval
        // across the boundary remains continuous, including VSync waits.
        r.start_timing(self.frames + self.report.warmup_frames, self.trace);
        self.samples.clear();
        self.count = 0;
        let view = self.views[self.report.samples.len()];
        game.camera = match view {
            "street" | "handoff" => self.report.preset.street(),
            // Wherever the household opened.
            "home" | "studio" | "shop" => game.camera,
            "overview" => Camera::map(),
            "construction" => Camera {
                focus: self.construction_corner + vec2(256., 192.),
                distance: 1160.,
                yaw: 0.,
                pitch: 1.35,
            },
            "river" => Camera {
                focus: vec2(742., 0.),
                distance: 271.,
                pitch: 0.123,
                yaw: 0.52,
            },
            "neighbourhood" | "woodland" | "meadow" => Camera {
                focus: match view {
                    "woodland" => vec2(-3500., 2300.),
                    "meadow" => vec2(862., -485.),
                    _ => vec2(-347., -253.),
                },
                distance: 70.,
                pitch: 29_f32.to_radians(),
                yaw: std::f32::consts::FRAC_PI_8,
            },
            "zoom" => Camera {
                focus: match self.report.preset {
                    crate::play::Start::Crossroads | crate::play::Start::Alder => {
                        self.report.preset.street().focus
                    }
                    _ => vec2(-640., -288.),
                },
                distance: 48.,
                pitch: 0.79,
                yaw: -1.25,
            },
            _ => Camera {
                focus: vec2(-895., -200.),
                distance: 1230.,
                pitch: 0.65,
                yaw: 0.2,
            },
        };
        game.goal = game.camera;
        game.tools.choose(crate::tools::Tool::Inspect);
        game.cursor = Vec2::NEG_ONE;
        self.last = Instant::now();
    }
    pub fn before_frame(&mut self, game: &mut Game, dt: f64) {
        let view = self.views[self.report.samples.len()];
        #[cfg(feature = "households")]
        if let Some(journey) = &mut self.report.crossings
            && let Some(frame) = self.count.checked_sub(self.report.warmup_frames)
        {
            journey.control(game, frame, self.frames);
        }
        #[cfg(feature = "households")]
        if view == "shop" {
            let i = self.count.checked_sub(self.report.warmup_frames);
            let section = game.shop_page(i.map(|f| f / PAGE_FRAMES));
            if i.is_some_and(|f| f.is_multiple_of(PAGE_FRAMES)) {
                self.report.shopping.push(Shelf {
                    section,
                    ..Default::default()
                });
            }
        }
        #[cfg(feature = "households")]
        if view == "studio" {
            // One full body and one facial turn. The mirror is renewed for
            // every measured frame. Include all editor controls and town.
            let warm = self.report.warmup_frames;
            let part = if self.count < warm {
                self.count as f32 / warm as f32
            } else {
                (self.count - warm) as f32 / self.frames as f32
            };
            game.studio_turn((part * 2. - 0.06) * std::f32::consts::TAU, part >= 0.5);
        }
        if view == "growth" {
            // Hold the initial wave of redevelopment until the first
            // measured frame, then run the normal clock at top speed.
            game.speed = if self.count < self.report.warmup_frames {
                0
            } else {
                8
            };
        }
        if view != "construction" {
            // Sweep an active pointer across the city, including facade picking.
            let size = self.report.resolution;
            let phase = self.count as f32 * 0.009;
            let uv = vec2(0.5 + 0.24 * phase.sin(), 0.50 + 0.21 * (phase * 0.71).cos());
            game.motion(uv * Vec2::from_array(size.map(|n| n as f32)), size);
        }
        if view == "play"
            && let Some(frame) = self.count.checked_sub(self.report.warmup_frames)
            && (frame == 0 || frame * 24 / self.frames != (frame - 1) * 24 / self.frames)
        {
            use winit::keyboard::KeyCode::*;
            // Exercise the first relief upload, advisor maps, budget, dusk
            // lighting and normal traversal while the districts keep growing.
            match frame * 24 / self.frames {
                1 => game.survey.expanded = true,
                4 => game.survey.expanded = false,
                6..=10 => {
                    game.tools.pane = crate::tools::Pane::Data;
                    game.overlay = [
                        crate::overlay::Layer::Traffic,
                        crate::overlay::Layer::Power,
                        crate::overlay::Layer::Pollution,
                        crate::overlay::Layer::Zoning,
                        crate::overlay::Layer::Transit,
                    ][frame * 24 / self.frames - 6];
                }
                11 => game.key(Escape),
                13 => game.tools.pane = crate::tools::Pane::Budget,
                16 => game.key(Escape),
                17 if (6.0..18.0).contains(&game.hour) => game.key(KeyN),
                22 if !(6.0..18.0).contains(&game.hour) => game.key(KeyN),
                _ => {}
            }
        }
        if view == "planning" {
            if let Some(stage) = self
                .count
                .checked_sub(self.report.warmup_frames)
                .and_then(|f| planning::action(f, self.frames))
            {
                planning::perform(game, stage, self.report.preset);
            }
        } else if view == "construction" {
            // A test cycle spans a block grid, a service, a sweep of zoning
            // and their reversals. Use mouse projection and the real edit path.
            self.edit_frame(game);
        } else if matches!(view, "neighbourhood" | "woodland" | "meadow") {
            // Cross the transition from the low street lens to the high
            // planning view, in both directions. Include a still interval
            // at 70 m so the cache and a moving view can both be inspected.
            let progress =
                self.count.saturating_sub(self.report.warmup_frames) as f32 / self.frames as f32;
            let turn = (progress - 0.1).max(0.) * (std::f32::consts::TAU / 0.9);
            game.goal.distance = 70. * 2.2_f32.powf(turn.sin());
            game.goal.pitch = (29. + 14. * (2. * turn).sin()).to_radians();
            game.goal.yaw = std::f32::consts::FRAC_PI_8 + turn;
        } else if view == "zoom" {
            let t =
                self.count.saturating_sub(self.report.warmup_frames) as f32 / self.frames as f32;
            let zoom = 0.5 - 0.5 * (std::f32::consts::TAU * t).cos();
            game.goal.distance = 48. * (13000_f32 / 48.).powf(zoom);
            game.goal.pitch = 0.79 + 0.76 * zoom;
            game.goal.yaw = -1.25 + 1.7 * zoom;
        } else if matches!(view, "orbit" | "growth" | "play") {
            game.goal.yaw += dt as f32 * 0.48;
            let theta = game.goal.yaw;
            game.goal.distance = 1080. + 280. * (theta * 1.8).sin();
            game.goal.focus = vec2(-895. + theta.cos() * 185., -200. + theta.sin() * 184.);
        }
    }
    fn edit_frame(&self, g: &mut Game) {
        use crate::{
            city::{Service, Zone},
            road::{RoadKind, Stroke},
            tools::Tool,
        };
        let Some(frame) = self.count.checked_sub(self.report.warmup_frames) else {
            return;
        };
        let t = frame % 180;
        let size = self.report.resolution;
        let a = self.construction_corner;
        let b = a + vec2(512., 384.);
        let locate = |g: &mut Game, p: Vec2| {
            let view = g.view(size);
            let point = view.vp.project_point3(g.land.ground(p)).xy();
            g.motion(
                (point * vec2(0.5, -0.5) + 0.5) * Vec2::from_array(size.map(|x| x as f32)),
                size,
            );
        };
        match t {
            0..=28 => {
                if t == 0 {
                    g.tools.choose(Tool::Road(RoadKind::Street));
                    g.tools.stroke = Stroke::Blocks;
                }
                locate(g, a.lerp(b, t as f32 / 28.));
                if t == 0 {
                    g.mouse(true, size);
                }
                if t == 28 {
                    g.mouse(false, size);
                    assert_eq!(g.tools.history.len(), 1, "{}", g.tools.message);
                }
            }
            40..=49 => {
                if t == 40 {
                    g.tools.choose(Tool::Place(Service::Park));
                }
                locate(g, a + vec2(53., 20.));
                if t == 49 {
                    g.mouse(true, size);
                    g.mouse(false, size);
                    assert_eq!(g.tools.history.len(), 2, "{}", g.tools.message);
                }
            }
            56..=87 => {
                if t == 56 {
                    g.tools.choose(Tool::Zone(Zone::Housing));
                    g.tools.density = 3;
                }
                locate(g, a.lerp(b, (t - 56) as f32 / 31.));
                if t == 56 {
                    g.mouse(true, size);
                }
                if t == 87 {
                    g.mouse(false, size);
                    assert_eq!(g.tools.history.len(), 3, "{}", g.tools.message);
                }
            }
            112 | 128 | 147 => {
                g.tools.choose(Tool::Inspect);
                g.undo();
            }
            _ => {}
        }
    }
    pub fn after_frame(
        &mut self,
        game: &mut Game,
        r: &mut Renderer,
        start: Instant,
        tick_ms: f64,
    ) -> bool {
        assert!(game.rendered, "surface failed to deliver a benchmark frame");
        let warm = self.report.warmup_frames;
        #[cfg(feature = "households")]
        if self.views[self.report.samples.len()] == "studio" && self.count >= warm {
            assert!(
                game.counts.fitted,
                "Missing GPU mirror redraw for frame {}",
                self.count - warm
            );
        }
        self.count += 1;
        if self.report.mode == "offscreen-gpu-wait" {
            r.wait();
        }
        // Query during warm-up too. The first DXGI request can return
        // DXGI_ERROR_FRAME_STATISTICS_DISJOINT or a zero placeholder.
        let display = if self.report.mode == "native-vsync" {
            r.display_counters()
        } else {
            None
        };
        let now = Instant::now();
        let elapsed_ms = now.duration_since(self.last).as_secs_f64() * 1000.;
        let event_ms = start.duration_since(self.last).as_secs_f64() * 1000.;
        self.last = now;
        // Count only actual transactions and reversals, even if the city
        // has no named lines or the run stops halfway through a drag.
        let edit = self.history_len != game.tools.history.len();
        self.history_len = game.tools.history.len();
        if self.count <= warm {
            self.start_tick = game.city.tick;
            return false;
        }
        #[cfg(feature = "households")]
        if let Some(journey) = &mut self.report.crossings {
            journey.measure(game, elapsed_ms);
        }
        #[cfg(feature = "households")]
        if let Some(page) = self.report.shopping.last_mut() {
            let (pictures, missing) = game.page_counts();
            assert!(pictures > 1, "Shop benchmark did not visit a shelf");
            if page.images == 0 {
                page.images = pictures;
                page.missing_at_start = missing;
            }
            page.elapsed += elapsed_ms;
            if missing == 0 && page.ready_ms.is_none() {
                page.ready_ms = Some(round(page.elapsed));
            }
        }
        self.samples.push(Sample {
            gpu_ms: None,
            display,
            shown: None,
            elapsed_ms,
            event_ms,
            tick_ms,
            counts: game.counts,
            edit,
        });
        if self.count < warm + self.frames {
            return false;
        }
        let view = self.views[self.report.samples.len()];
        let final_wait_ms = if self.report.mode == "offscreen-gpu-wait" {
            0.
        } else {
            let drain = Instant::now();
            r.wait();
            drain.elapsed().as_secs_f64() * 1000.
        };
        Refresh::align(&mut self.samples, r);
        if let Some(timings) = r.finish_timing() {
            assert_eq!(timings.len(), self.samples.len() + warm);
            for (sample, time) in self.samples.iter_mut().zip(timings.into_iter().skip(warm)) {
                sample.gpu_ms = Some(time);
            }
        }
        let summary = summarize(
            view,
            &self.samples,
            game.city.tick - self.start_tick,
            game.simulation.stats.population(),
            game.simulation.stats.developed,
            final_wait_ms,
        );
        println!("{summary:?}");
        self.report.samples.push(summary);
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).expect("benchmark report directory");
        }
        if self.trace {
            use std::fmt::Write;
            let mut csv = String::from(
                "frame,elapsed_ms,tick_ms,draws,chunks,instances,triangles,edit,gpu_ms,dxgi_present,dxgi_refresh,hud_draws,dxgi_submitted,shown_refresh,sync_refresh,sync_qpc,event_ms,acquire_ms,scene_ms,upload_ms,encode_ms,submit_ms,present_ms,pacing_ms\n",
            );
            for (i, s) in self.samples.iter().enumerate() {
                let c = s.counts;
                writeln!(
                    csv,
                    "{i},{:.6},{:.6},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
                    s.elapsed_ms,
                    s.tick_ms,
                    c.draws,
                    c.chunks,
                    c.instances,
                    c.triangles,
                    u8::from(s.edit),
                    s.gpu_ms.map(|t| format!("{t:.6}")).unwrap_or_default(),
                    s.display.map(|d| d.shown.to_string()).unwrap_or_default(),
                    s.display.map(|d| d.refresh.to_string()).unwrap_or_default(),
                    c.hud_draws,
                    s.display
                        .map(|d| d.submitted.to_string())
                        .unwrap_or_default(),
                    s.shown.map(|d| d.refresh.to_string()).unwrap_or_default(),
                    s.shown.map(|d| d.sync.to_string()).unwrap_or_default(),
                    s.shown.map(|d| d.qpc.to_string()).unwrap_or_default(),
                    s.event_ms,
                    c.cpu.acquire,
                    c.cpu.scene,
                    c.cpu.upload,
                    c.cpu.encode,
                    c.cpu.submit,
                    c.cpu.present,
                    c.cpu.pacing
                )
                .unwrap();
            }
            fs::write(self.path.with_extension(format!("{view}.csv")), csv)
                .expect("benchmark trace");
        }
        if self.report.samples.len() == self.views.len() {
            fs::write(&self.path, serde_json::to_vec_pretty(&self.report).unwrap())
                .expect("benchmark report");
            println!("Saved {}", self.path.display());
            return true;
        }
        if view == "construction" {
            // The requested frame count need not end at a cycle boundary.
            // Keep a partially completed drag or purchase out of later views.
            game.tools.cancel();
            while !game.tools.history.is_empty() {
                game.undo();
            }
        }
        self.next_view(game, r);
        false
    }
}

pub fn offscreen(mut game: Game, opts: &Options) {
    let mut r = pollster::block_on(Renderer::new(None, opts.size, &game.land, false));
    let ctx = egui::Context::default();
    let mut runner = Runner::new(&mut game, opts, &mut r, None);
    let mut previous = Instant::now();
    loop {
        let start = Instant::now();
        let dt = start
            .duration_since(previous)
            .as_secs_f64()
            .clamp(0.00001, 0.1);
        previous = start;
        runner.before_frame(&mut game, dt);
        game.tick(dt);
        let tick_ms = start.elapsed().as_secs_f64() * 1000.;
        game.draw(&mut r, &ctx, egui::RawInput::default(), None);
        if runner.after_frame(&mut game, &mut r, start, tick_ms) {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_or_partial_timestamps_cannot_count_as_a_gpu_pass() {
        let mut frames = [Sample::default(); 100];
        assert!(GpuSummary::measure(&frames).is_none());
        for s in frames.iter_mut().skip(1) {
            s.gpu_ms = Some(2.);
        }
        assert!(GpuSummary::measure(&frames).is_none());
        frames[0].gpu_ms = Some(7.);
        let g = GpuSummary::measure(&frames).unwrap();
        assert_eq!(g.mean_ms, 2.05);
        assert_eq!(g.p99_ms, 2.);
        assert_eq!(g.worst_ms, 7.);
        assert_eq!(g.frames_over_165_budget, 1);
    }

    #[test]
    fn label_and_display_tracking_follow_the_configured_surface() {
        use wgpu::PresentMode::{Fifo, Immediate, Mailbox};
        assert_eq!(benchmark_mode(None), "offscreen-gpu-wait");
        assert_eq!(benchmark_mode(Some(Fifo)), "native-vsync");
        assert_eq!(benchmark_mode(Some(Mailbox)), "native-uncapped");
        assert_eq!(benchmark_mode(Some(Immediate)), "native-uncapped");
    }

    #[test]
    fn one_percent_low_is_reciprocal_of_slowest_mean_duration() {
        let mut frames = [Sample {
            elapsed_ms: 4.,
            ..Default::default()
        }; 200];
        frames[28].elapsed_ms = 12.;
        frames[0].elapsed_ms = 8.;
        let s = summarize("test", &frames, 10, 110_000, 3100, 3.);
        assert!(s.fps_including_final_wait < s.mean_fps);
        assert_eq!(s.low_1pct_fps, 100.);
        assert_eq!(s.mean_ms, 4.06);
        assert_eq!(s.p99_ms, 4.);
        assert_eq!(s.frames_over_165_budget, 2);
    }
}
