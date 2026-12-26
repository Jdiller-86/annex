use super::*;
use crate::{
    game::Options,
    hud::tests::{click, frame},
};

#[test]
#[ignore = "requires a graphics adapter; writes offscreen regional views under artifacts/region"]
fn capture_regional_trade() {
    use crate::{
        play::Start,
        region::{Agreement, Side},
        render::Renderer,
    };
    use winit::keyboard::KeyCode;
    let mut options = Options::parse();
    options.preset = Start::Town;
    options.minimap = true;
    let mut game = Game::new(&options);
    let mut gpu = pollster::block_on(Renderer::new(None, [1600, 900], &game.land, false));
    let ctx = egui::Context::default();
    let folder = std::path::Path::new("artifacts/region");
    std::fs::create_dir_all(folder).unwrap();
    let mut record = |game: &mut Game, name: &str| {
        game.camera = game.goal;
        game.tools.message_until = 0.;
        for _ in 0..10 {
            game.draw(&mut gpu, &ctx, Default::default(), None);
        }
        let path = folder.join(format!("{name}.png"));
        game.draw(&mut gpu, &ctx, Default::default(), Some(&path));
        assert!(game.rendered && path.metadata().unwrap().len() > 1000);
        println!("{}   {:?}", path.display(), game.simulation.stats.ledger);
    };
    game.set_speed(0);
    game.key(KeyCode::KeyJ);
    game.region_map();
    record(&mut game, "01-markets");
    game.tools.region.side = Side::West;
    game.survey_link(RoadKind::Street);
    record(&mut game, "02-survey");
    game.build_link();
    game.set_agreement(Agreement::Export);
    record(&mut game, "03-export");
    game.visit_border();
    record(&mut game, "04-gate");
    game.key(KeyCode::KeyN);
    game.key(KeyCode::F2);
    record(&mut game, "05-night");
    game.key(KeyCode::F2);
    game.key(KeyCode::KeyN);
    let input = egui::Context::default();
    click(&mut game, &input, pos2(1290., 463.));
    assert_eq!(game.overlay, Layer::Traffic);
    record(&mut game, "06-traffic");
    game.key(KeyCode::Home);
    game.overlay = Layer::None;
    game.tools.choose(Tool::Remove);
    let site = game
        .city
        .sites
        .iter()
        .find(|s| s.kind == Service::Waste)
        .unwrap()
        .parcel
        .pos;
    game.apply_tool(site, site);
    game.tools.choose(Tool::Inspect);
    game.set_agreement(Agreement::Both);
    assert!(
        game.simulation.region.borders[Side::West as usize]
            .report
            .units
            > 0
    );
    record(&mut game, "07-import");
    game.key(KeyCode::KeyF);
    record(&mut game, "08-budget");
    game.undo();
    game.undo();
    game.key(KeyCode::KeyJ);
    game.region_map();
    record(&mut game, "09-suspended");
}

#[test]
fn trade_controls_reach_the_border_and_explain_the_same_road_and_budget() {
    use crate::region::{Agreement, Side};
    use winit::keyboard::KeyCode;
    let mut options = Options::parse();
    options.preset = crate::play::Start::Town;
    let mut game = Game::new(&options);
    let ctx = egui::Context::default();
    let size = [1366, 768];
    game.survey.expanded = true;
    game.key(KeyCode::KeyH);
    frame(&mut game, &ctx, size, vec![]);
    click(&mut game, &ctx, pos2(1190., 431.));
    assert_eq!(game.tools.pane, Pane::Region);
    game.key(KeyCode::KeyJ);
    assert_eq!(game.tools.pane, Pane::None);
    game.key(KeyCode::KeyJ);
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|t| t == "Regional trade"));
    click(&mut game, &ctx, pos2(1152., 281.));
    assert_eq!(game.tools.region.side, Side::West);
    let before = game.city.clone();
    click(&mut game, &ctx, pos2(1134., 431.));
    game.camera = game.goal;
    let cost = game.tools.region.proposal.as_ref().unwrap().cost;
    assert_eq!(game.city, before);
    for screen in [size, [800, 540], [900, 600], [2560, 1440]] {
        let labels = frame(&mut game, &ctx, screen, vec![]);
        assert!(labels.contains(&format!("Build   {}", money(cost))));
        for market in &game.simulation.region.borders {
            assert_eq!(
                labels.iter().filter(|t| *t == market.market.name).count(),
                2,
                "missing map sign for {} at {screen:?}, route ends at {:?}, blocks {:?}",
                market.market.name,
                game.tools.region.proposal.as_ref().unwrap().lines.last(),
                game.tools.blocks
            );
        }
    }
    click(&mut game, &ctx, pos2(1142., 463.));
    assert_eq!(game.city.cash, before.cash - cost);
    let i = Side::West as usize;
    for (x, mode) in [
        (1174., Agreement::Export),
        (1234., Agreement::Import),
        (1306., Agreement::Both),
    ] {
        click(&mut game, &ctx, pos2(x, 402.));
        assert_eq!(game.city.trade[i], mode);
        assert_eq!(game.city.cash, before.cash - cost);
        assert_eq!(
            game.simulation.stats.ledger.trade,
            game.simulation.region.borders[i].report.bill
        );
    }
    game.hud = true;
    frame(&mut game, &ctx, [800, 540], vec![]);
    game.hud = false;
    click(&mut game, &ctx, pos2(1290., 463.));
    assert_eq!(game.overlay, Layer::Traffic);
    assert!(game.tools.selected.is_some());
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|t| t == "From trade"));
    game.key(KeyCode::KeyF);
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|t| t == "Regional trade"));
    assert!(labels.contains(&money(game.simulation.stats.ledger.trade.net())));
    game.key(KeyCode::KeyJ);
    click(&mut game, &ctx, pos2(1102., 400.));
    assert_eq!(game.city.trade[i], Agreement::Closed);
    assert!(game.simulation.region.load.is_empty());
    game.undo();
    assert_eq!(game.city, before);
}
