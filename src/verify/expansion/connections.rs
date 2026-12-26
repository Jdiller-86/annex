//! Play a connected, planned city through the same controls as a player.
//! This supplements the isolated service, weather and transport checks.
use super::*;
use crate::{
    city::Service,
    climate::{Season, Weather},
    region::{Agreement, Side},
    transit::{Level, Mode},
};

impl Session {
    pub(super) fn market(&mut self) -> Value {
        self.click(500., 110.);
        assert_eq!(self.game.tools.pane, Pane::Region);
        self.click(1152., 281.);
        assert_eq!(self.game.tools.region.side, Side::West);
        let before = self.game.city.clone();
        self.click(1134., 431.);
        let proposal = self
            .game
            .tools
            .region
            .proposal
            .as_ref()
            .expect("survey the western trade road");
        let street = proposal.cost;
        let load = proposal.export_load();
        self.frame_view(self.game.goal);
        self.click(1201., 401.);
        let proposal = self
            .game
            .tools
            .region
            .proposal
            .as_ref()
            .expect("survey an avenue instead");
        let avenue = proposal.cost;
        let estimate = proposal.export_load();
        assert!(avenue > street && load > estimate);
        self.record("13-western-route");
        self.click(1290., 463.);
        assert!(self.game.tools.region.proposal.is_none());
        assert!(self.game.city == before);
        self.click(1134., 431.);
        self.click(1201., 401.);
        self.click(1142., 463.);
        assert_eq!(self.game.city.cash, before.cash - avenue);
        assert!(self.game.simulation.region.main_gate(Side::West).is_some());
        self.click(1174., 402.);
        let index = Side::West as usize;
        assert_eq!(self.game.city.trade[index], Agreement::Export);
        let report = self.game.simulation.region.borders[index].report;
        assert!(report.trips > 0 && report.bill.net() > 0);
        self.record("14-exports");
        self.click(1190., 462.);
        self.frame_view(self.game.goal);
        self.record("15-market-road");
        self.click(1290., 463.);
        assert_eq!(self.game.overlay, Layer::Traffic);
        assert!(self.game.tools.selected.is_some());
        self.frame_view(self.game.goal);
        self.record("16-freight");
        self.key(KeyCode::Escape);
        self.toolbar(7);
        assert_eq!(
            self.game.city.trade[index],
            Agreement::Export,
            "undo should keep the agreement"
        );
        assert!(self.game.simulation.region.main_gate(Side::West).is_none());
        assert_eq!(
            self.game.simulation.region.borders[index].report.bill.costs,
            0
        );
        assert_eq!(self.game.city.cash, before.cash);
        self.key(KeyCode::KeyJ);
        self.click(1152., 281.);
        self.record("17-suspended");
        self.click(1134., 431.);
        self.click(1201., 401.);
        self.click(1142., 463.);
        assert_eq!(
            self.game.simulation.region.borders[index].report.bill,
            report.bill
        );
        self.key(KeyCode::Escape);
        json!({"street":street,"avenue":avenue,"street_load":load,"avenue_load":estimate,
               "orders":report.orders,"peak_trips":report.trips,"net":report.bill.net(),"suspended_and_resumed":true})
    }

    pub(super) fn cross_town(&mut self) -> Value {
        self.click(669., 110.);
        assert_eq!(self.game.tools.pane, Pane::Transit);
        let balance = self.game.city.cash;
        let start_cost = self.game.simulation.stats.ledger.facilities;
        let traffic = |s: &Session| {
            s.game
                .simulation
                .network
                .load
                .iter()
                .filter(|&&v| v > 1.)
                .count()
        };
        let before = traffic(self);
        let choices = self
            .game
            .city
            .sites
            .iter()
            .enumerate()
            .filter(|(_, s)| s.kind == Service::Metro && s.parcel.pos.y < -540.)
            .map(|(i, s)| (i, s.parcel.pos))
            .collect::<Vec<_>>();
        let mut route = choices;
        route.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
        assert!(route.len() >= 3);
        let stops: Vec<_> = route.iter().map(|&(i, _)| i).collect();
        let panel = |s: &mut Session, x: f32, y: f32| s.click(1022. + x, 90. + y);
        panel(self, 246., 371.);
        self.frame_view(self.game.goal);
        for &(_, p) in &route {
            let screen = self.project(p);
            assert!(
                !self.game.tools.blocks_world(screen),
                "stop obscured at {p:?}"
            );
            self.click(screen.x, screen.y);
            self.gestures += 1;
        }
        panel(self, 111., 105.);
        self.draw(
            vec![
                Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers {
                        command: true,
                        ctrl: true,
                        ..Default::default()
                    },
                },
                Event::Text("Quay Express".into()),
            ],
            None,
        );
        panel(self, 166., 145.);
        panel(self, 276., 202.);
        assert_eq!(self.game.city.cash, balance);
        self.record("18-metro-plan");
        panel(self, 212., 389.);
        let line = self
            .game
            .city
            .transit_lines
            .last()
            .expect("create a metro line");
        assert_eq!(line.name, "Quay Express");
        assert_eq!(line.level, Level::Frequent);
        assert_eq!(line.mode, Mode::Metro);
        assert_eq!(line.stops, stops);
        let run = self.game.simulation.network.lines.runs.last().unwrap();
        let (riders, monthly) = (run.riders, run.cost);
        assert!(riders > 0. && monthly > 0);
        assert!(
            traffic(self) < before,
            "the express line should relieve the cross-town corridor"
        );
        assert_eq!(self.game.city.cash, balance - monthly);
        assert_eq!(
            self.game.simulation.stats.ledger.facilities,
            start_cost + monthly
        );
        panel(self, 279., 109.);
        self.frame_view(self.game.goal);
        self.record("19-quay-express");
        panel(self, 152., 62.);
        assert_eq!(self.game.overlay, Layer::Transit);
        self.record("20-catchments");
        panel(self, 260., 62.);
        assert_eq!(self.game.overlay, Layer::Traffic);
        self.record("21-commute");
        self.key(KeyCode::KeyT);
        json!({"stops":stops.len(),"riders":riders,"monthly":monthly,
            "overloaded_before":before,"overloaded_after":traffic(self)})
    }

    pub(super) fn seasons(&mut self) -> Value {
        let city = self.game.city.clone();
        self.click(582., 110.);
        assert_eq!(self.game.tools.pane, Pane::Climate);
        self.click(1236., 114.);
        assert_eq!(self.game.overlay, Layer::None);
        self.frame_view(crate::play::alder::view());
        self.click(1171., 273.);
        self.click(1114., 345.);
        for _ in 0..38 {
            self.game.tick(0.1);
            self.frame();
        }
        let summer = self.clean_view("22-summer");
        self.click(1304., 273.);
        self.click(1293., 379.);
        assert_eq!(self.game.climate.settings.season, Some(Season::Winter));
        assert_eq!(self.game.climate.settings.weather, Some(Weather::Snow));
        for _ in 0..38 {
            self.game.tick(0.1);
            self.frame();
        }
        self.record("23-climate");
        self.key(KeyCode::KeyK);
        let snow = self.clean_view("24-snow");
        let changed = visual_delta(&summer, &snow);
        assert!(
            changed > 200_000,
            "expected snow on roofs and fields, got {changed} changed pixels"
        );
        assert!(city == self.game.city, "weather changed the settlement");
        self.key(KeyCode::KeyF);
        let cash = self.game.city.cash;
        self.run_months(1);
        let bill = self.game.simulation.settled.unwrap();
        assert!(bill.trade.sales > 0 && bill.programs > 0);
        assert!(self.game.simulation.network.lines.cost() > 0);
        assert_eq!(self.game.city.cash - cash, bill.net());
        self.record("25-balanced");
        self.click(50., 110.);
        self.click(1110., 400.);
        self.key(KeyCode::Escape);
        let slot = self.checkpoint(2, |s| s.key(KeyCode::F5));
        let saved = self.game.city.clone();
        let climate = self.game.climate.settings;
        let ledger = self.game.simulation.stats.ledger;
        let loads = self.game.simulation.network.load.clone();
        self.key(KeyCode::KeyK);
        self.click(1265., 239.);
        self.click(1265., 311.);
        assert!(self.game.climate.settings.automatic());
        self.key(KeyCode::KeyK);
        self.key(KeyCode::F9);
        assert!(self.game.slots.replacement.is_some());
        self.click(805., 440.);
        assert_eq!(self.game.climate.settings, climate);
        assert!(saved == self.game.city);
        assert_eq!(ledger, self.game.simulation.stats.ledger);
        assert!(loads == self.game.simulation.network.load);
        self.record("26-restored");
        json!({"season_pixels":changed,"sales":bill.trade.sales,"programs":bill.programs,
          "monthly_net":bill.net(),"after_cash":self.game.city.cash,"slot":slot})
    }
}
