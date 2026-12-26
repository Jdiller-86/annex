//! GPU-only companion to the headless style and geometry checks. Draw the
//! same eighty gallery lots with the real materials, shadows and night pass.
use super::Style;
use crate::{
    camera::Camera,
    district::Bounds,
    game::{Game, Options},
    land::HALF,
    render::Renderer,
    scenarios::gallery_camera,
};
use glam::vec2;
use std::{fs, path::Path};

// Exercise the same district change and bounded chunk rebuild used in play.
// Tests compare identical parcels, trip volumes, utility coverage and clock.
fn restyle(game: &mut Game, style: Style) {
    let previous = game.simulation.stats.ledger;
    game.district_change(|map| {
        let id = map.first().unwrap_or_else(|| {
            map.create(Bounds::drag(vec2(-HALF, -HALF), vec2(HALF, HALF)))
                .unwrap()
        });
        map.areas[id].as_mut().unwrap().style = style;
    });
    game.scene.refresh_styles(&game.city, &game.land, true);
    assert!(game.scene.style_queue.is_empty());
    assert_eq!(game.simulation.stats.ledger, previous);
}

#[test]
#[ignore = "requires a GPU and writes full-resolution PNGs under artifacts/styles"]
fn compare_styles() {
    let dir = Path::new("artifacts/styles");
    fs::create_dir_all(dir).unwrap();
    let mut game = Game::new(&Options {
        clean: true,
        camera: "gallery".into(),
        ..Options::parse()
    });
    let size = [2560, 1440];
    let mut gpu = pollster::block_on(Renderer::new(None, size, &game.land, false));
    let ctx = egui::Context::default();
    let gallery = |name| gallery_camera(name).unwrap();
    let camera = |x, z, distance, pitch, yaw| Camera {
        focus: vec2(x, z),
        distance,
        pitch,
        yaw,
    };
    for (name, camera, hour) in [
        ("porch", gallery("porch"), 10.6),
        ("row", camera(-383., 31., 53., 0.45, 2.04), 14.5),
        ("apartments", gallery("houses"), 15.5),
        ("heights", camera(-380., -94., 197., 0.63, -0.37), 15.2),
        ("retail", gallery("retail"), 15.),
        ("coffee", camera(-29., 29., 21., 0.16, 2.68), 10.2),
        ("market", camera(0., 38., 100., 0.93, -2.89), 16.),
        ("avenue", gallery("avenue"), 19.8),
        ("offices", gallery("shops"), 14.5),
        ("skyline", camera(0., -123., 251., 0.41, -0.21), 16.35),
        ("works", gallery("works"), 14.5),
        ("yard", gallery("yard"), 15.7),
        ("farmyard", gallery("farmyard"), 16.2),
    ] {
        game.hour = hour;
        game.camera = camera;
        game.goal = camera;
        let mut frames: Vec<(Style, Vec<u8>)> = Vec::new();
        for style in [Style::Heritage, Style::Contemporary, Style::Garden] {
            restyle(&mut game, style);
            gpu.reset_view();
            for _ in 0..16 {
                game.draw(&mut gpu, &ctx, egui::RawInput::default(), None);
                assert!(game.rendered);
            }
            let image = gpu.rgba();
            gpu.save_png(&dir.join(format!("{name}-{style:?}.png")), &image);
            for (other, prior) in &frames {
                let pixels = image.as_chunks::<4>().0;
                let changed = pixels
                    .iter()
                    .zip(prior.as_chunks::<4>().0)
                    .filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 24))
                    .count();
                let percent = 100. * changed as f64 / pixels.len() as f64;
                println!("{name} {other:?} / {style:?} {percent:.2}% of pixels differ by >24");
                // Crops and yard equipment cover most of the farm view.
                let minimum = match name {
                    "farmyard" => 1.5,
                    "works" => 3.,
                    _ => 5.,
                };
                assert!(percent > minimum, "{name} barely changed");
            }
            frames.push((style, image));
        }
    }
}
