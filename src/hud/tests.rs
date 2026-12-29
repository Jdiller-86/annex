use super::*;
use crate::{game::Options, simulation::ADEQUATE, tools::Problem};

// Use the same fonts and screen scaling as the real frame, without a window.
pub(crate) fn frame(
    game: &mut Game,
    ctx: &egui::Context,
    size: [u32; 2],
    events: Vec<egui::Event>,
) -> Vec<String> {
    let scale = fit(ctx, size, 1.);
    let screen = rect(0., 0., size[0] as f32 / scale, size[1] as f32 / scale);
    let input = egui::RawInput {
        screen_rect: Some(screen),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| game.interface(ui));
    // No GPU consumes the font atlas in this input-only test.
    output.textures_delta.clear();
    for (i, card) in game.tools.blocks.iter().enumerate() {
        assert!(screen.expand(0.1).contains_rect(*card), "{card:?}");
        for other in &game.tools.blocks[..i] {
            // Neighbours in one frame may share an edge.
            assert!(
                !card.shrink(0.5).intersects(*other),
                "{card:?} intersects {other:?}"
            );
        }
    }
    let mut labels = vec![];
    for clipped in output.shapes {
        if let egui::Shape::Text(text) = clipped.shape {
            let bounds = text.visual_bounding_rect();
            let title = text.galley.text();
            // Leave space for each alert's arrow, including at fractional DPI.
            if (38.0..40.).contains(&text.pos.x) && (32.0..195.).contains(&text.pos.y) {
                assert!(
                    bounds.right() <= 268.,
                    "{title} reaches the arrow at {bounds:?}"
                );
            }
            labels.push(title.to_owned());
        }
    }
    labels
}

pub(super) fn click(game: &mut Game, ctx: &egui::Context, pos: Pos2) {
    click_at_size(game, ctx, pos, [1366, 768]);
}

pub(super) fn click_at_size(game: &mut Game, ctx: &egui::Context, pos: Pos2, size: [u32; 2]) {
    frame(game, ctx, size, vec![egui::Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            game,
            ctx,
            size,
            vec![egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            }],
        );
    }
}

#[test]
fn climate_keyboard_and_clicks_set_each_axis_while_paused_and_leave_the_city_alone() {
    use crate::climate::{Season, Weather};
    use winit::keyboard::KeyCode;
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    let size = [1366, 768];
    let press = |game: &mut Game, key| {
        for pressed in [true, false] {
            frame(
                game,
                &ctx,
                size,
                vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
    };
    game.set_speed(0);
    let original = game.city.clone();
    frame(&mut game, &ctx, size, vec![]);
    game.key(KeyCode::KeyK);
    press(&mut game, egui::Key::K);
    assert_eq!(game.tools.pane, Pane::Climate);
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|s| s == "1 July  ·  Year 1"));
    assert!(labels.iter().any(|s| s == "Summer  ·  Clear"));
    assert!(labels.iter().any(|s| s == "Automatic"));
    press(&mut game, egui::Key::Tab);
    press(&mut game, egui::Key::Enter);
    assert_eq!(game.climate.settings.season, Some(Season::Spring));
    {
        let at = game.tools.pane_point(1304., 273.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.climate.settings.season, Some(Season::Winter));
    let snow = game.tools.pane_point(1293., 379.);
    game.cursor = glam::vec2(snow.x, snow.y);
    assert!(!game.world_pointer(size));
    click(&mut game, &ctx, snow);
    assert_eq!(game.climate.settings.weather, Some(Weather::Snow));
    game.overlay = Layer::Traffic;
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|s| s == "Hide info view"));
    {
        let at = game.tools.pane_point(1236., 114.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.overlay, Layer::None);
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|s| s == "Both pinned"));
    game.tick(4.);
    assert_eq!(
        game.climate
            .conditions(game.land.seed, game.calendar())
            .pack,
        1.
    );
    assert_eq!(game.city, original);
    {
        let at = game.tools.pane_point(1265., 239.);
        click(&mut game, &ctx, at);
    }
    assert!(game.climate.settings.season.is_none());
    assert_eq!(game.climate.settings.weather, Some(Weather::Snow));
    {
        let at = game.tools.pane_point(1265., 311.);
        click(&mut game, &ctx, at);
    }
    assert!(game.climate.settings.automatic());
    game.hud = true;
    game.survey.expanded = true;
    game.file_error("A long message ".repeat(100));
    frame(&mut game, &ctx, [900, 600], vec![]);
    game.key(KeyCode::KeyK);
    assert_eq!(game.tools.pane, Pane::None);
}

#[test]
fn inspect_compares_the_same_lot_and_the_alert_opens_its_weakest_civic_map() {
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    game.rebuild();
    // Schools are already present. Only health coverage is missing.
    for cell in &mut game.simulation.fields.cells {
        cell.coverage = [0.21, 0.22, 0., 0.40, 0.61, 0., 0., 0.];
    }
    // The inspector and alerts now use address-level, capacity-adjusted service.
    for c in &mut game.simulation.conditions {
        c.coverage = [0.21, 0.22, 0., 0.40, 0.61, 0., 0., 0.];
        c.civic = 0.2075;
    }
    game.simulation.stats.underserved = game
        .city
        .lots
        .iter()
        .filter(|l| l.zone == Zone::Housing && l.stage > 0)
        .count();
    assert!(game.simulation.stats.underserved > 24);
    let ctx = egui::Context::default();
    let size = [1366, 768];
    frame(&mut game, &ctx, size, vec![]);
    // The monthly deficit remains first.
    click(&mut game, &ctx, dock::advice(1).center());
    assert_eq!(game.overlay, Layer::Health);
    assert_eq!(game.tools.current, Tool::Place(Service::Health));
    let Some(Problem::Parcel(Layer::Health, i)) = game.tools.problem else {
        panic!("expected the clinic pin");
    };
    game.camera = game.goal;
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|s| s.contains("a clinic within 650 m")));
    let pos = game.city.lots[i].parcel.pos;
    game.tools.choose(Tool::Inspect);
    game.tools.selected = Some(pos);
    frame(&mut game, &ctx, size, vec![]);
    {
        let at = game.tools.pane_point(1270., 312.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.overlay, Layer::School);
    assert_eq!(game.tools.selected, Some(pos));
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|s| s.contains("Education coverage 40%")));
    {
        let at = game.tools.pane_point(1138., 250.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.overlay, Layer::Value);
    let labels = frame(&mut game, &ctx, [900, 600], vec![]);
    assert!(labels.iter().any(|s| s.contains("Park coverage 61%")));
}

#[test]
fn district_cards_do_not_cover_map_controls_or_each_other_at_full_capacity() {
    use crate::district::{Bounds, LIMIT};
    use crate::simulation::fields;
    let mut g = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    g.open_districts();
    for i in 0..LIMIT {
        let a = fields::center(5 + i);
        g.city.districts.create(Bounds::drag(a, a)).unwrap();
    }
    g.city.districts.areas[0].as_mut().unwrap().name = "W".repeat(crate::district::NAME_LEN);
    g.open_districts();
    g.survey.expanded = true;
    for size in [[800, 540], [1366, 768], [2560, 1440], [3840, 2160]] {
        for counters in [false, true] {
            g.hud = counters;
            for page in 0..3 {
                g.tools.planner.page = page;
                g.tools.planner.confirm = page % 2 == 1;
                let labels = frame(&mut g, &ctx, size, vec![]);
                assert!(labels.iter().any(|l| l == "Districts"));
                assert!(labels.iter().any(|l| l == "Water reuse"));
            }
        }
    }
}

#[test]
fn alerts_read_correctly_at_both_sizes_and_leave_the_arrow_clear() {
    let mut game = Game::new(&Options::parse());
    game.city = crate::play::starter(&game.land).unwrap();
    game.rebuild();
    let ctx = egui::Context::default();
    for size in [[900, 600], [1366, 768]] {
        game.simulation.stats.unmet = [1, 0, 0];
        game.simulation.stats.polluted_homes = 1;
        let labels = frame(&mut game, &ctx, size, vec![]);
        assert!(labels.iter().any(|s| s.ends_with(" 1 plot")));
        assert!(labels.iter().any(|s| s == "1 home near pollution"));
        game.simulation.stats.unmet = [131_071; 3];
        frame(&mut game, &ctx, size, vec![]);
        game.simulation.stats.disconnected = 131_071;
        frame(&mut game, &ctx, size, vec![]);
        game.simulation.stats.disconnected = 0;
    }
    assert_eq!(diagnostics::supply_percent(ADEQUATE.next_down()), "<97%");
    assert_eq!(diagnostics::supply_percent(ADEQUATE), "97%");
}

#[test]
fn the_last_build_and_next_site_are_distinct_and_file_errors_take_priority() {
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    game.hud = true;
    game.survey.expanded = true;
    game.tools.pane = Pane::City;
    game.tools.choose(Tool::Place(Service::Waste));
    game.tell("Recycling built   −$5200");
    game.tools.feedback = Some(Err("Site occupied. Choose clear frontage."));
    // The result stays on the bar and the next site is judged at the cursor.
    game.cursor = glam::vec2(420., 60.);
    let labels = frame(&mut game, &ctx, [900, 600], vec![]);
    for text in ["Recycling built", "Site occupied"] {
        assert!(labels.iter().any(|s| s.starts_with(text)), "{labels:?}");
    }
    game.cursor = glam::Vec2::NEG_ONE;
    game.file_error(format!("Save failed   ·   {}", "Long path ".repeat(50)));
    let labels = frame(&mut game, &ctx, [900, 600], vec![]);
    assert!(labels.iter().any(|s| s.starts_with("Save failed")));
    assert!(!labels.iter().any(|s| s.contains("Site occupied")));
}

#[test]
fn interchange_controls_fit_above_legacy_road_buttons_and_quote_takes_priority() {
    use crate::road::interchange::Design;
    let mut game = Game::new(&Options::parse());
    let ctx = egui::Context::default();
    game.tools.choose(Tool::Junction(Design::Diamond));
    game.hud = true;
    game.survey.expanded = true;
    game.tools.pane = Pane::City;
    game.tell("Avenue built");
    game.tools.feedback = Some(Ok(
        "Diamond   ·   $20,839   ·   $15,616 reused   ·   Click to build".into(),
    ));
    for size in [[900, 600], [1366, 768], [2560, 1440]] {
        game.cursor = glam::vec2(size[0] as f32 * 0.4, 60.);
        let labels = frame(&mut game, &ctx, size, vec![]);
        for title in [
            "Highway",
            "Straight",
            "Curve",
            "Blocks",
            "Interchange",
            "Ramps",
            "Overpass",
        ] {
            assert!(labels.iter().any(|s| s == title));
        }
        assert!(labels.iter().any(|s| s.contains("$20,839")));
    }
}

#[test]
fn interchange_inspector_reports_a_whole_ramp_from_any_chord() {
    use crate::road::interchange::{Design, Layout, Part};
    let mut game = Game::new(&Options::parse());
    let center = glam::Vec2::ZERO;
    Layout::at(&game.city.roads, Design::Diamond, center, center, true)
        .build(&mut game.city, &game.land)
        .unwrap();
    game.rebuild();
    game.tools.choose(Tool::Inspect);
    let ctx = egui::Context::default();
    let first = game
        .city
        .roads
        .edges
        .iter()
        .position(|e| e.part() == Some(Part::Ramp))
        .unwrap();
    let range = game.city.roads.section(first);
    game.simulation.network.load[range.end - 1] = 0.71;
    for id in [first, first + 6, range.end - 1] {
        let [a, b] = game.city.roads.ends(game.city.roads.edges[id]);
        game.tools.selected = Some((a + b) * 0.5);
        let labels = frame(&mut game, &ctx, [1366, 768], vec![]);
        for text in ["Highway ramp", "221 m", "71%"] {
            assert!(
                labels.iter().any(|s| s == text),
                "Missing {text} in {labels:?}"
            );
        }
    }
}
