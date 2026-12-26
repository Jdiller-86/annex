mod architecture;
mod camera;
mod city;
mod construction;
mod desktop;
mod foliage;
mod game;
mod hud;
#[cfg(test)]
mod interaction_tests;
mod land;
mod mesh;
mod render;
mod road;
mod scenarios;
mod scene;
mod tools;

use game::{Game, Options};
use render::Renderer;

fn main() {
    let options = Options::parse();
    let mut game = Game::new(&options);
    if let Some(path) = &options.capture {
        let mut renderer = pollster::block_on(Renderer::new(None, options.size, &game.land, false));
        let ctx = egui::Context::default();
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
