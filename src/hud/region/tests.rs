use super::*;
use crate::{
    game::Options,
    hud::tests::{click, click_at_size, frame},
    play::Start,
    region::{Agreement, Side},
};
use winit::keyboard::KeyCode;

// Start with the normal fourth month of River town. No edited balances,
// prefabricated border links or custom utility consumption.
fn open_three_markets(game: &mut Game) {
    game.set_speed(1);
    game.tick(30. / crate::game::CLOCK);
    game.set_speed(0);
    assert!(game.simulation.stats.unmet[Service::Power.index()] > 0);
    for (side, deal) in [
        (Side::East, Agreement::Import),
        (Side::North, Agreement::Export),
        (Side::West, Agreement::Export),
    ] {
        game.tools.region.side = side;
        game.survey_link(RoadKind::Street);
        assert!(
            game.tools.region.proposal.is_some(),
            "{side:?} {}",
            game.tools.message
        );
        game.build_link();
        let i = side as usize;
        assert!(
            game.simulation.region.borders[i].report.plots > 0,
            "{side:?} {}",
            game.tools.message
        );
        game.set_agreement(deal);
        assert!(game.simulation.region.borders[i].report.trips > 0);
    }
    assert_eq!(game.simulation.stats.unmet[Service::Power.index()], 0);
    let gate = game.simulation.region.main_gate(Side::West).unwrap();
    assert!(game.simulation.region.load[gate.edge] > 1.);
}

#[test]
fn a_year_of_trade_across_three_towns_reconciles_to_the_treasury() {
    let mut options = Options::parse();
    options.preset = Start::Town;
    let mut game = Game::new(&options);
    open_three_markets(&mut game);
    game.set_speed(1);
    for _ in 0..12 {
        let cash = game.city.cash;
        game.tick(10. / crate::game::CLOCK);
        let ledger = game.simulation.settled.unwrap();
        assert_eq!(game.city.cash, cash + ledger.net());
        let b = &game.simulation.region.borders;
        assert_eq!(
            ledger.trade.sales,
            b.iter().map(|b| b.report.bill.sales).sum::<i64>()
        );
        assert_eq!(
            ledger.trade.costs,
            b.iter().map(|b| b.report.bill.costs).sum::<i64>()
        );
        assert!(ledger.trade.sales > 0);
        assert!(
            game.simulation
                .network
                .load
                .iter()
                .all(|x| x.is_finite() && *x >= 0.)
        );
    }
    let rebuilt = crate::simulation::Simulation::new(&game.city, &game.land);
    assert_eq!(rebuilt.stats.ledger, game.simulation.stats.ledger);
    assert_eq!(rebuilt.network.load, game.simulation.network.load);
}

#[test]
#[ignore = "requires a graphics adapter; writes offscreen regional views under artifacts/region"]
fn capture_regional_trade() {
    use crate::render::Renderer;
    let mut options = Options::parse();
    options.preset = Start::Town;
    options.minimap = true;
    let mut game = Game::new(&options);
    let size = [1600, 900];
    let mut gpu = pollster::block_on(Renderer::new(None, size, &game.land, false));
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
    {
        let at = game.tools.pane_point(1290., 463.);
        click_at_size(&mut game, &input, at, size);
    }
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
    open_three_markets(&mut game);
    record(&mut game, "10-three-markets");
}

#[test]
fn trade_controls_reach_the_border_and_explain_the_same_road_and_budget() {
    let mut options = Options::parse();
    options.preset = Start::Town;
    let mut game = Game::new(&options);
    let ctx = egui::Context::default();
    let size = [1366, 768];
    game.survey.expanded = true;
    game.key(KeyCode::KeyH);
    frame(&mut game, &ctx, size, vec![]);
    game.key(KeyCode::KeyJ);
    assert_eq!(game.tools.pane, Pane::Region);
    game.key(KeyCode::KeyJ);
    assert_eq!(game.tools.pane, Pane::None);
    game.key(KeyCode::KeyJ);
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|t| t == "Trade"));
    game.camera = crate::camera::Camera::map();
    let labels = frame(&mut game, &ctx, [800, 540], vec![]);
    for border in &game.simulation.region.borders {
        assert_eq!(
            labels.iter().filter(|t| *t == border.market.name).count(),
            2,
            "missing {} on the standard map, blocks {:?}",
            border.market.name,
            game.tools.blocks
        );
    }
    {
        frame(&mut game, &ctx, size, vec![]);
        let at = game.tools.pane_point(1152., 281.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.tools.region.side, Side::West);
    let before = game.city.clone();
    {
        let at = game.tools.pane_point(1134., 431.);
        click(&mut game, &ctx, at);
    }
    game.camera = game.goal;
    let cost = game.tools.region.proposal.as_ref().unwrap().cost;
    let load = game.tools.region.proposal.as_ref().unwrap().export_load();
    assert_eq!(game.city, before);
    for screen in [size, [800, 540], [900, 600], [2560, 1440]] {
        let labels = frame(&mut game, &ctx, screen, vec![]);
        assert!(labels.contains(&format!("Build   {}", money(cost))));
        assert!(labels.contains(&format!("{} load", percent(load))));
        assert!(labels.iter().any(|t| t.starts_with("Est. export ")));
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
    {
        frame(&mut game, &ctx, size, vec![]);
        let at = game.tools.pane_point(1280., 401.);
        click(&mut game, &ctx, at);
    }
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|t| t.starts_with("Short by ")));
    {
        let at = game.tools.pane_point(1142., 463.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.city, before);
    {
        let at = game.tools.pane_point(1201., 401.);
        click(&mut game, &ctx, at);
    }
    let avenue = game.tools.region.proposal.as_ref().unwrap();
    assert_eq!(avenue.kind, RoadKind::Avenue);
    assert!(avenue.export_load() < load);
    assert!(avenue.cost > cost);
    {
        let at = game.tools.pane_point(1101., 401.);
        click(&mut game, &ctx, at);
    }
    {
        let at = game.tools.pane_point(1142., 463.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.city.cash, before.cash - cost);
    let i = Side::West as usize;
    for (x, mode) in [
        (1174., Agreement::Export),
        (1234., Agreement::Import),
        (1306., Agreement::Both),
    ] {
        let at = game.tools.pane_point(x, 402.);
        click(&mut game, &ctx, at);
        assert_eq!(game.city.trade[i], mode);
        assert_eq!(game.city.cash, before.cash - cost);
        if mode == Agreement::Import {
            let labels = frame(&mut game, &ctx, size, vec![]);
            assert!(labels.iter().any(|t| t == "Fee still applies"));
        }
        assert_eq!(
            game.simulation.stats.ledger.trade,
            game.simulation.region.borders[i].report.bill
        );
    }
    game.hud = true;
    frame(&mut game, &ctx, [800, 540], vec![]);
    game.hud = false;
    frame(&mut game, &ctx, size, vec![]);
    {
        let at = game.tools.pane_point(1290., 463.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.overlay, Layer::Traffic);
    assert!(game.tools.selected.is_some());
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|t| t == "From trade"));
    {
        let at = game.tools.pane_point(1102., 463.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.overlay, Layer::None);
    assert!(game.tools.selected.is_none());
    game.key(KeyCode::KeyF);
    let labels = frame(&mut game, &ctx, size, vec![]);
    assert!(labels.iter().any(|t| t == "Regional trade"));
    assert!(labels.contains(&money(game.simulation.stats.ledger.trade.net())));
    game.key(KeyCode::KeyJ);
    frame(&mut game, &ctx, size, vec![]);
    {
        let at = game.tools.pane_point(1102., 400.);
        click(&mut game, &ctx, at);
    }
    assert_eq!(game.city.trade[i], Agreement::Closed);
    assert!(game.simulation.region.load.is_empty());
    game.key(KeyCode::KeyJ);
    game.region_map();
    game.camera = game.goal;
    frame(&mut game, &ctx, size, vec![]);
    let sign = game
        .tools
        .blocks
        .iter()
        .find(|r| r.size() == vec2(150., 46.))
        .unwrap()
        .center();
    click(&mut game, &ctx, sign);
    assert_eq!(game.tools.pane, Pane::Region);
    assert_eq!(game.tools.region.side, Side::West);
    game.undo();
    assert_eq!(game.city, before);
}
