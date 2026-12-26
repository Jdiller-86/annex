#![cfg_attr(all(windows, feature = "windowed"), windows_subsystem = "windows")]
mod architecture;
mod benchmark;
mod brand;
mod camera;
mod city;
mod construction;
mod desktop;
mod foliage;
mod gallery;
mod game;
mod hud;
#[cfg(test)]
mod interaction_tests;
mod land;
mod material;
mod mesh;
mod overlay;
mod play;
mod render;
mod road;
mod save;
mod scenarios;
mod scene;
mod simulation;
mod spatial;
mod tools;
mod traffic;
mod verify;

use game::{Game, Options};
use render::Renderer;

fn main() {
    if let Some(folder) = std::env::args_os()
        .skip_while(|a| a != "--export-icons")
        .nth(1)
    {
        brand::export(std::path::Path::new(&folder)).expect("generate desktop icons");
        return;
    }
    let options = Options::parse();
    if std::env::args().any(|s| s == "--verify-gallery") {
        gallery::run(options);
        return;
    }
    if std::env::args().any(|s| s == "--verify-play") {
        verify::run(options);
        return;
    }
    if std::env::args().any(|s| s == "--playtest") {
        let land = land::Land::generate(options.seed);
        if let Err(err) = play::metropolis(&land, true) {
            eprintln!("{err}");
            std::process::exit(1);
        }
        return;
    }
    let mut game = Game::new(&options);
    if options.load
        && let Err(e) = game.restore(false)
    {
        eprintln!("{e}");
        std::process::exit(1);
    }
    if options.benchmark && !options.present {
        benchmark::offscreen(game, &options);
    } else if let Some(path) = &options.capture {
        let mut renderer = pollster::block_on(Renderer::new(None, options.size, &game.land, false));
        let ctx = egui::Context::default();
        for _ in 0..15 {
            game.draw(&mut renderer, &ctx, egui::RawInput::default(), None);
        }
        game.draw(&mut renderer, &ctx, egui::RawInput::default(), Some(path));
        println!(
            "Saved {} at {:?}: {:?}",
            path.display(),
            renderer.size,
            game.counts
        );
    } else {
        desktop::run(game, options);
    }
}
