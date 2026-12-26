//! Visual regression pass. Use the normal shader, lighting, temporal resolve
//! and procedural lots. Freeze time and reset visibility between comparison
//! frames so a cached batch cannot hide an abrupt LOD transition.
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
        self.game.camera = cam;
        self.game.goal = cam;
        for _ in 0..16 {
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

    /// Centre the test on a patch with known terrain or architecture.
    /// The CPU switches groups by the distance from the eye to this
    /// patch's bounding centre. Solve for the correct camera radius.
    fn threshold(&mut self, k: usize, d: f32, name: &str) -> Value {
        let focus = chunk_center(k);
        let [lo, hi] = self.game.land.bounds[k];
        let c = world(focus, (lo + hi) * 0.5);
        let mut cam = Camera {
            focus,
            yaw: 0.34,
            pitch: 1.04,
            distance: d,
        };
        let mut pair = Vec::with_capacity(2);
        let mut tris = Vec::new();
        for offset in [-0.025, 0.025] {
            let mut lower = d * 0.5;
            let mut upper = d * 1.5;
            for _ in 0..24 {
                cam.distance = (lower + upper) * 0.5;
                let eye = cam.view(&self.game.land, self.gpu.size).eye;
                if eye.distance(c) < d + offset {
                    lower = cam.distance;
                } else {
                    upper = cam.distance;
                }
            }
            let actual = cam.view(&self.game.land, self.gpu.size).eye.distance(c);
            assert!(
                (actual - d - offset).abs() < 0.003,
                "{name}: comparison missed {d} m boundary"
            );
            pair.push(self.render(cam));
            tris.push(self.game.counts.triangles);
        }
        assert_ne!(tris[0], tris[1], "{name}: no geometry change at {d} m");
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
    for (zone, view) in ZONES.into_iter().zip(["houses", "shops", "works", "farms"]) {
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
        for d in DETAIL_RANGES {
            boundaries.push(g.threshold(k, d + PART_MARGIN, z.name()));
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
    let report = json!({"seed":opts.seed,"adapter":g.gpu.adapter_name,"size":opts.size,"zones":metrics,"transitions":boundaries});
    fs::write(
        g.dir.join("gallery.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    println!(
        "Verified 80 lots and {} LOD boundaries in {}",
        boundaries.len(),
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
