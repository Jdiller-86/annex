//! Opt-in check of the actual scene, temporal filter and shader bindings.
use super::*;
use crate::{
    camera::Camera,
    game::{Game, Options},
    overlay::Layer,
    play::Start,
    render::Renderer,
    simulation::Simulation,
    tools::Pane,
};
use std::path::Path;

fn changed(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .filter(|(p, q)| (0..3).any(|i| p[i].abs_diff(q[i]) > 4))
        .count()
}

#[test]
#[ignore = "requires an offscreen graphics adapter"]
fn climate_night_transitions_overlays_and_a_year_of_play() {
    let mut opts = Options::parse();
    opts.preset = Start::City;
    opts.clean = true;
    opts.camera = "river".into();
    opts.hour = 22.;
    let mut game = Game::new(&opts);
    let river = game.camera;
    game.camera = Camera::street();
    game.goal = game.camera;
    game.set_speed(0);
    let original = game.city.clone();
    let size = [1280, 720];
    let pixels = (size[0] * size[1]) as usize;
    let mut gpu = pollster::block_on(Renderer::new(None, size, &game.land, false));
    let ctx = egui::Context::default();
    let mut render = |game: &mut Game, name: &str| {
        gpu.reset_view();
        for _ in 0..16 {
            game.draw(&mut gpu, &ctx, Default::default(), None);
            assert!(game.rendered);
        }
        let rgba = gpu.rgba();
        let path = Path::new("artifacts/climate/regression").join(format!("{name}.png"));
        gpu.save_png(&path, &rgba);
        rgba
    };
    let pinned = |season, weather| Settings {
        season: Some(season),
        weather: Some(weather),
    };
    let clear = pinned(Season::Summer, Weather::Clear);
    let snow = pinned(Season::Winter, Weather::Snow);
    let rain = pinned(Season::Winter, Weather::Rain);
    game.climate = Climate::new(clear);
    let dry = render(&mut game, "clear");
    let normal = game.counts;
    game.climate.select(snow, game.land.seed, game.calendar());
    assert_eq!(changed(&dry, &render(&mut game, "start")), 0);
    game.tick(3.);
    let settled = render(&mut game, "snow");
    let flakes = game.counts;
    assert_eq!(flakes.draws, normal.draws + 1);
    game.tick(0.125);
    let moving = render(&mut game, "moving");
    assert!(changed(&settled, &moving) > pixels / 1000);
    game.climate.select(rain, game.land.seed, game.calendar());
    game.tick(0.9);
    let mixed = render(&mut game, "sleet");
    let sleet = game.counts;
    assert_eq!(sleet.draws, normal.draws + 1);
    game.tick(2.1);
    let wet = render(&mut game, "rain");
    assert_eq!(game.counts.draws, normal.draws + 1);
    assert_eq!(
        sleet.instances - flakes.instances,
        game.counts.instances - normal.instances
    );
    for shot in [&settled, &mixed, &wet] {
        // Keep most of the street legible and preserve bright traffic lights.
        let greens = shot.as_chunks::<4>().0.iter().map(|p| p[1]);
        assert!(greens.clone().filter(|&v| v > 20).count() > pixels / 2);
        assert!(greens.filter(|&v| v > 160).count() > pixels / 2000);
        assert!(changed(&dry, shot) > pixels / 8);
    }
    assert!(changed(&wet, &settled) > pixels / 8);

    game.overlay = Layer::Traffic;
    let overlay = render(&mut game, "traffic");
    game.climate = Climate::new(clear);
    assert_eq!(changed(&overlay, &render(&mut game, "traffic-clear")), 0);
    game.overlay = Layer::None;
    game.camera = Camera::map();
    let map = render(&mut game, "map");
    let draws = game.counts.draws;
    game.climate = Climate::new(snow);
    let winter = render(&mut game, "map-snow");
    assert_eq!(game.counts.draws, draws);
    assert!(changed(&map, &winter) > pixels / 8);
    assert_eq!(game.city, original);

    // Follow twelve successive fronts with the live calendar in view. A
    // second simulation without a renderer must reach exactly the same city.
    let mut control = original;
    let mut model = Simulation::new(&control, &game.land);
    let first = game.calendar().index + 1;
    game.camera = river;
    game.goal = river;
    game.clean = false;
    game.tools.pane = Pane::Climate;
    game.climate = Climate::new(Settings::default());
    game.set_speed(1);
    game.hour = 11.;
    for i in 0..12 {
        let month_index = first + i;
        let ticks = month_index * MONTH + MONTH / 2 - control.tick;
        for _ in 0..ticks {
            model.step(&mut control);
        }
        game.tick(ticks as f64 * STEP / crate::game::CLOCK);
        let date = game.calendar();
        assert_eq!((date.index, date.phase), (month_index, 0.5));
        let (season, weather) = game.climate.settings.forecast(game.land.seed, date.index);
        let sky = game.climate.conditions(game.land.seed, date);
        assert_eq!(sky.season, season.weights());
        assert_eq!(sky.cloud, weather.conditions().cloud);
        let name = MONTHS[month(date.index)];
        render(&mut game, &format!("year/{i:02}-{name}-{weather:?}"));
        assert_eq!(game.city, control);
    }
}
