//! Wall-clock frame pacing. Offscreen tests wait for GPU completion every frame.
//! The native path measures the event loop and presentation with a drain at each boundary.
use crate::{
    camera::Camera,
    game::{Game, Options},
    render::{Counts, Renderer},
};
use glam::vec2;
use serde::Serialize;
use std::{fs, path::PathBuf, time::Instant};

const CAMERAS: [&str; 3] = ["street", "overview", "orbit"];
const TARGET_MS: f64 = 1000. / 165.;

#[derive(Serialize)]
struct Report {
    adapter: String,
    os: &'static str,
    resolution: [u32; 2],
    mode: &'static str,
    hud: bool,
    seed: u32,
    residents: u32,
    developed_lots: usize,
    road_segments: usize,
    trees: usize,
    warmup_frames: usize,
    samples: Vec<Summary>,
}
#[derive(Serialize, Debug)]
struct Summary {
    view: &'static str,
    frames: usize,
    ticks: u64,
    end_residents: u32,
    end_buildings: usize,
    mean_fps: f64,
    low_1pct_fps: f64,
    mean_ms: f64,
    p95_ms: f64,
    p99_ms: f64,
    worst_ms: f64,
    frames_over_165_budget: usize,
    mean_draws: f64,
    max_draws: usize,
    mean_chunks: f64,
    mean_instances: f64,
    mean_triangles: f64,
    max_tick_ms: f64,
}

#[derive(Default, Clone, Copy)]
struct Sample {
    elapsed_ms: f64,
    tick_ms: f64,
    counts: Counts,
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
        low_1pct_fps: round(1000. / low_ms),
        mean_ms: round(ms),
        p95_ms: p(95usize),
        p99_ms: p(99),
        worst_ms: round(times[frames - 1]),
        frames_over_165_budget: times.iter().filter(|&&v| v > TARGET_MS).count(),
        mean_draws: avg(|c| c.draws),
        max_draws: samples.iter().map(|s| s.counts.draws).max().unwrap_or(0),
        mean_chunks: avg(|c| c.chunks),
        mean_instances: avg(|c| c.instances),
        mean_triangles: avg(|c| c.triangles),
        max_tick_ms: round(samples.iter().map(|s| s.tick_ms).fold(0., f64::max)),
    }
}

pub struct Runner {
    report: Report,
    path: PathBuf,
    trace: bool,
    frames: usize,
    count: usize,
    last: Instant,
    start_tick: u64,
    samples: Vec<Sample>,
}

impl Runner {
    pub fn new(game: &mut Game, opts: &Options, r: &Renderer) -> Self {
        let frames = opts.frames.unwrap_or(2400).clamp(10, 2_000_000) as usize;
        let mode = if opts.present {
            "native-uncapped"
        } else {
            "offscreen-gpu-wait"
        };
        let report = Report {
            adapter: r.adapter_name.clone(),
            os: std::env::consts::OS,
            resolution: r.size,
            mode,
            hud: !game.clean,
            seed: game.city.seed,
            residents: game.simulation.stats.population(),
            developed_lots: game.simulation.stats.developed,
            road_segments: game.city.roads.edges.len(),
            trees: game
                .scene
                .chunks
                .iter()
                .map(|c| c.trees.iter().filter(|t| !t.cleared).count())
                .sum(),
            warmup_frames: opts.warmup,
            samples: Vec::new(),
        };
        println!(
            "Benchmark {mode} at {:?}, {} warm-up and {frames} measured frames per camera",
            r.size, opts.warmup
        );
        let mut runner = Self {
            report,
            path: opts.report.clone(),
            trace: opts.trace,
            frames,
            count: 0,
            last: Instant::now(),
            start_tick: 0,
            samples: Vec::with_capacity(frames),
        };
        runner.next_view(game);
        runner
    }
    fn next_view(&mut self, game: &mut Game) {
        self.samples.clear();
        self.count = 0;
        let view = CAMERAS[self.report.samples.len()];
        game.camera = match view {
            "street" => Camera::street(),
            "overview" => Camera::map(),
            _ => Camera {
                focus: vec2(-895., -200.),
                distance: 1230.,
                pitch: 0.65,
                yaw: 0.2,
            },
        };
        game.goal = game.camera;
        self.last = Instant::now();
    }
    pub fn before_frame(&self, game: &mut Game, dt: f64) {
        if CAMERAS[self.report.samples.len()] == "orbit" {
            game.goal.yaw += dt as f32 * 0.48;
            let theta = game.goal.yaw;
            game.goal.distance = 1080. + 280. * (theta * 1.8).sin();
            game.goal.focus = vec2(-895. + theta.cos() * 185., -200. + theta.sin() * 184.);
        }
    }
    pub fn after_frame(&mut self, game: &mut Game, r: &Renderer, tick_ms: f64) -> bool {
        assert!(game.rendered, "surface failed to deliver a benchmark frame");
        let warm = self.report.warmup_frames;
        self.count += 1;
        if self.report.mode == "offscreen-gpu-wait"
            || self.count == warm
            || self.count == warm + self.frames
        {
            r.wait();
        }
        let now = Instant::now();
        let elapsed_ms = now.duration_since(self.last).as_secs_f64() * 1000.;
        self.last = now;
        if self.count <= warm {
            self.start_tick = game.city.tick;
            return false;
        }
        self.samples.push(Sample {
            elapsed_ms,
            tick_ms,
            counts: game.counts,
        });
        if self.count < warm + self.frames {
            return false;
        }
        let view = CAMERAS[self.report.samples.len()];
        let summary = summarize(
            view,
            &self.samples,
            game.city.tick - self.start_tick,
            game.simulation.stats.population(),
            game.simulation.stats.developed,
        );
        println!("{summary:?}");
        self.report.samples.push(summary);
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).expect("benchmark report directory");
        }
        if self.trace {
            use std::fmt::Write;
            let mut csv =
                String::from("frame,elapsed_ms,tick_ms,draws,chunks,instances,triangles\n");
            for (i, s) in self.samples.iter().enumerate() {
                let c = s.counts;
                writeln!(
                    csv,
                    "{i},{:.6},{:.6},{},{},{},{}",
                    s.elapsed_ms, s.tick_ms, c.draws, c.chunks, c.instances, c.triangles
                )
                .unwrap();
            }
            fs::write(self.path.with_extension(format!("{view}.csv")), csv)
                .expect("benchmark trace");
        }
        if self.report.samples.len() == CAMERAS.len() {
            fs::write(&self.path, serde_json::to_vec_pretty(&self.report).unwrap())
                .expect("benchmark report");
            println!("Saved {}", self.path.display());
            return true;
        }
        self.next_view(game);
        false
    }
}

pub fn offscreen(mut game: Game, opts: &Options) {
    let mut r = pollster::block_on(Renderer::new(None, opts.size, &game.land, false));
    let ctx = egui::Context::default();
    let mut runner = Runner::new(&mut game, opts, &r);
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
        if runner.after_frame(&mut game, &r, tick_ms) {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_percent_low_is_reciprocal_of_slowest_mean_duration() {
        let mut frames = [Sample {
            elapsed_ms: 4.,
            ..Default::default()
        }; 200];
        frames[28].elapsed_ms = 12.;
        frames[0].elapsed_ms = 8.;
        let s = summarize("test", &frames, 10, 110_000, 3100);
        assert_eq!(s.low_1pct_fps, 100.);
        assert_eq!(s.mean_ms, 4.06);
        assert_eq!(s.p99_ms, 4.);
        assert_eq!(s.frames_over_165_budget, 2);
    }
}
