//! Visual regression pass. Use the normal shader, lighting, temporal resolve
//! and procedural lots. Freeze time throughout. The CPU boundary pairs force
//! fresh visibility, while the shader sweeps keep normal visibility and TAA.
pub mod steady;
mod sweep;
pub mod water;

use crate::{
    architecture::{self, DETAIL_RANGES},
    camera::Camera,
    city::ZONES,
    game::{Game, Options},
    land::{DEFAULT_SEED, Terrain, chunk_center, chunk_index, world},
    overlay::Layer,
    play::Start,
    render::Renderer,
    scenarios::{GALLERY_CENTERS, gallery_camera},
    scene::{LAND_RANGES, PART_MARGIN},
};
use glam::{Vec3, Vec3Swizzles};
use serde_json::{Value, json};
use std::{collections::HashSet, fs, path::PathBuf};

struct Gallery {
    game: Game,
    gpu: Renderer,
    ctx: egui::Context,
    dir: PathBuf,
}

impl Gallery {
    fn render(&mut self, cam: Camera) -> Vec<u8> {
        self.gpu.reset_view();
        self.draw(cam, 16)
    }

    fn draw(&mut self, cam: Camera, frames: usize) -> Vec<u8> {
        self.game.camera = cam;
        self.game.goal = cam;
        for _ in 0..frames {
            self.game
                .draw(&mut self.gpu, &self.ctx, egui::RawInput::default(), None);
            assert!(self.game.rendered);
        }
        self.gpu.rgba()
    }

    fn postcard(&mut self, name: &str, hour: f64) {
        self.game.hour = hour;
        let p = self.render(gallery_camera(name).unwrap());
        let path = self.dir.join(format!("{name}-{:02}.png", hour as u32));
        self.gpu.save_png(&path, &p);
    }

    /// Render the actual neighbourhood with and without the map sheets.
    /// Even a one-pixel shadow or a tint left over from zoning is a leak.
    /// Setting range to zero excludes the pieces without changing
    /// the recorded building runs or their addresses.
    fn continuous_ground(&mut self) -> Value {
        use crate::mesh::Mount;
        let mut views = Vec::new();
        let mut labels = 0;
        for (name, hour) in [("houses", 11.3), ("shops", 15.7), ("farms", 9.1)] {
            let cam = gallery_camera(name).unwrap();
            self.game.hour = hour;
            self.game.overlay = Layer::Zoning;
            self.draw(cam, 2);
            self.game.overlay = Layer::None;
            let normal = self.render(cam);
            let mut hidden = Vec::new();
            for (k, chunk) in self.game.scene.chunks.iter_mut().enumerate() {
                for (i, piece) in chunk.buildings.iter_mut().enumerate() {
                    if piece.mount == Mount::Plot {
                        hidden.push((k, i, piece.max_distance));
                        piece.max_distance = 0.;
                    }
                }
            }
            labels = hidden.len();
            assert!(labels >= self.game.city.lots.len());
            self.game.scene.revision += 1;
            let bare = self.render(cam);
            let changed = normal
                .as_chunks::<4>()
                .0
                .iter()
                .zip(bare.as_chunks::<4>().0)
                .filter(|(a, b)| a != b)
                .count();
            for (k, i, range) in hidden {
                self.game.scene.chunks[k].buildings[i].max_distance = range;
            }
            self.game.scene.revision += 1;
            if changed != 0 {
                self.gpu
                    .save_png(&self.dir.join(format!("{name}-normal.png")), &normal);
                self.gpu
                    .save_png(&self.dir.join(format!("{name}-bare.png")), &bare);
            }
            assert_eq!(changed, 0, "{name}: map sheets changed normal play");
            views.push(json!({"view":name,"hour":hour,"pixels_changed":changed}));
        }
        println!(
            "Normal play matches removal of all {labels} plot labels in {} views",
            views.len()
        );
        json!({"labels": labels, "views":views})
    }

    /// The camera orbits the ground, but both chunk centres and actual
    /// detail geometry can be well above it. Solve for eye-to-point distance.
    fn camera_at(&self, point: Vec3, d: f32) -> Camera {
        let mut cam = Camera {
            focus: point.xz(),
            yaw: 0.34,
            pitch: 1.04,
            distance: d,
        };
        let mut lower = d * 0.5;
        let mut upper = d * 2.;
        for _ in 0..24 {
            cam.distance = (lower + upper) * 0.5;
            let lens = cam.scene_view(&self.game, self.gpu.size).lens;
            if lens.distance(point) < d {
                lower = cam.distance;
            } else {
                upper = cam.distance;
            }
        }
        let actual = cam
            .scene_view(&self.game, self.gpu.size)
            .lens
            .distance(point);
        assert!((actual - d).abs() < 0.003, "missed {d} m at {point:?}");
        cam
    }

    /// Force the CPU to switch groups on either side of a chunk boundary.
    fn threshold(&mut self, k: usize, d: f32, name: &str) -> Value {
        let [lo, hi] = self.game.land.bounds[k];
        let c = world(chunk_center(k), (lo + hi) * 0.5);
        let mut pair = Vec::with_capacity(2);
        let mut tris = Vec::new();
        for offset in [-0.025, 0.025] {
            let cam = self.camera_at(c, d + offset);
            pair.push(self.render(cam));
            tris.push(self.game.counts.triangles);
        }
        // Building pieces also leave one by one within their own fade, so a
        // chunk may have nothing left to drop at its boundary. Land must swap.
        assert!(
            tris[0] != tris[1] || name != "Terrain",
            "{name}: no geometry change at {d} m"
        );
        let (mean, changed) = measure(&pair[0], &pair[1]);
        println!(
            "{name} {d:>5.0} m   {mean:.3}/255 mean channel difference   {changed:.4}% over 32"
        );
        if changed > 0.30 || mean > 1.2 {
            for (image, lens) in pair.iter().zip(["near", "far"]) {
                self.gpu.save_png(
                    &self.dir.join(format!("failure-{name}-{d}-{lens}.png")),
                    image,
                );
            }
            panic!("Large image discontinuity crossing {name} at {d} m");
        }
        json!({"scene":name,"threshold_m":d,"triangles":tris,"mean_abs_error":mean,"pixels_over_32_pct":changed})
    }
}

// Compare RGB only. The alpha channel is reserved for water reflections.
fn measure(a: &[u8], b: &[u8]) -> (f64, f64) {
    assert_eq!(a.len(), b.len());
    let mut sum = 0u64;
    let mut above = 0u64;
    for (p, q) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        let d = [0, 1, 2].map(|i| p[i].abs_diff(q[i]));
        sum += d.into_iter().map(u64::from).sum::<u64>();
        above += u64::from(d.into_iter().any(|v| v > 32));
    }
    let count = (a.len() / 4) as f64;
    (sum as f64 / (count * 3.), above as f64 * 100. / count)
}

pub fn run(mut opts: Options) {
    let dir = std::env::args_os()
        .skip_while(|a| a != "--evidence")
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts/gallery"));
    fs::create_dir_all(&dir).expect("create gallery folder");
    opts.preset = Start::Empty;
    opts.seed = DEFAULT_SEED;
    opts.terrain = Terrain::Basin;
    opts.clean = true;
    opts.camera = "gallery".into();
    opts.layer = Layer::None;
    let game = Game::new(&opts);
    let gpu = pollster::block_on(Renderer::new(None, opts.size, &game.land, false));
    let mut g = Gallery {
        game,
        gpu,
        ctx: Default::default(),
        dir,
    };
    let mut metrics = Vec::new();
    g.postcard("gallery", 14.5);
    for (zone, view) in ZONES
        .into_iter()
        .zip(["houses", "shops", "works", "farms", "offices"])
    {
        let mut finishes = HashSet::new();
        let mut forms = HashSet::new();
        let mut detail = HashSet::new();
        let mut lots = 0;
        for lot in g.game.city.lots.iter().filter(|l| l.zone == zone) {
            lots += 1;
            let p = lot.plan();
            let mut parts = Vec::new();
            architecture::develop(&g.game.land, lot, &mut parts);
            finishes.insert((p.wall * 255.).as_uvec3());
            forms.insert(((p.width * 10.) as u32, (p.depth * 10.) as u32, p.floors));
            detail.insert(parts.len());
        }
        let name = zone.name();
        println!(
            "{name}: {lots} lots, {} palettes, {} distinct dimensions, {} part counts",
            finishes.len(),
            forms.len(),
            detail.len()
        );
        assert_eq!(lots, 20);
        assert!(finishes.len() >= 12 && forms.len() >= 19 && detail.len() >= 3);
        metrics.push(json!({"zone":name,"lots":lots,"wall_colors":finishes.len(),"dimension_combinations":forms.len(),"distinct_part_counts":detail.len()}));
        g.postcard(view, 14.5);
    }
    for (view, hour) in [
        ("porch", 10.6),
        ("avenue", 13.5),
        ("retail", 20.25),
        ("yard", 15.7),
        ("farmyard", 16.2),
        ("harvest", 11.),
    ] {
        g.postcard(view, hour);
    }
    g.game.hour = 14.5;
    let mut boundaries = Vec::new();
    for (z, center) in ZONES.into_iter().zip(GALLERY_CENTERS) {
        let k = chunk_index(center);
        assert!(!g.game.scene.chunks[k].buildings.is_empty());
        let housing = (z == crate::city::Zone::Housing)
            .then_some([architecture::HOUSE_ROOF, architecture::JOINERY])
            .into_iter()
            .flatten();
        for d in DETAIL_RANGES.into_iter().chain(housing) {
            let end = d * crate::camera::Lens::detail_scale(g.gpu.size[1]);
            boundaries.push(g.threshold(k, end + PART_MARGIN, z.name()));
        }
    }
    let hill = chunk_index(glam::vec2(-3620., -3530.));
    assert!(
        g.game.scene.chunks[hill]
            .construction
            .iter()
            .all(|m| *m == 0)
    );
    for d in LAND_RANGES {
        boundaries.push(g.threshold(hill, d, "Terrain"));
    }
    let (sweeps, failures) = g.sweeps();
    let ground = g.continuous_ground();
    let report = json!({"ground":ground,"seed":opts.seed,"adapter":g.gpu.adapter_name,"size":opts.size,
        "zones":metrics,"transitions":boundaries,"sweep_metrics":sweep::metrics(),"sweeps":sweeps});
    fs::write(
        g.dir.join("gallery.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    assert_eq!(
        failures,
        0,
        "Unstable gallery sweeps in {}",
        g.dir.display()
    );
    println!(
        "Verified 100 lots, {} LOD boundaries and {} bidirectional fades in {}",
        boundaries.len(),
        sweeps.len(),
        g.dir.display()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discontinuity_metric_counts_pixels_and_excludes_alpha() {
        let a = [0, 0, 0, 255, 0, 0, 0, 255];
        let b = [0, 0, 0, 0, 36, 48, 36, 0];
        assert_eq!(measure(&a, &b), (20., 50.));
    }
}
