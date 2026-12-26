//! Replay the choice between more frequent trains and new highway ramps.
//! Hold occupancy fixed so both changes are attributable to the player.
use super::*;
use crate::{play::crossroads, road::interchange::Design, transit::Level};

impl Session {
    pub(super) fn crossroads(&mut self) -> Value {
        self.key(KeyCode::Escape);
        self.click(52., 109.);
        self.click(1173., 441.);
        self.click(924., 241.);
        self.click(872., 438.);
        assert_eq!(
            self.game.slots.draft.as_ref().unwrap().start,
            play::Start::Crossroads
        );
        self.record("27-crossroads-picker");
        self.click(918., 568.);
        assert!(!self.game.slots.modal());
        assert_eq!(self.game.speed, 0);
        assert_eq!(self.game.camera, crossroads::view());
        let stats = &self.game.simulation.stats;
        assert!(stats.population() >= 100_000 && stats.developed >= 3_000);
        assert_eq!(stats.unmet, [0; 3]);
        assert_eq!(self.game.city.transit_lines.len(), 4);
        assert_eq!(self.game.city.transit_lines[1].name, "Market Line");
        let original = self.game.city.clone();
        let overloaded = |s: &Session| {
            s.game
                .simulation
                .network
                .load
                .iter()
                .filter(|&&n| n > 1.)
                .count()
        };
        let busy = overloaded(self);
        let queued = self.game.simulation.network.lines.runs[1].left;
        assert!(queued > 100.);
        self.record("28-crossroads");
        // The queue card must open the specific overcrowded line on the map.
        self.click(96., 230.);
        assert_eq!(self.game.tools.pane, Pane::Transit);
        self.frame_view(self.game.goal);
        self.record("29-market-line");
        self.click(1110., 479.); // Edit line.
        self.click(1298., 292.); // Five-minute departures.
        self.record("30-retime");
        assert!(original == self.game.city);
        self.click(1234., 479.);
        assert_eq!(self.game.city.transit_lines[1].level, Level::Frequent);
        let extra = original.cash - self.game.city.cash;
        let relieved = overloaded(self);
        let remaining = self.game.simulation.network.lines.runs[1].left;
        assert!(extra > 0 && remaining < 1. && relieved < busy);
        self.record("31-relief");
        self.key(KeyCode::KeyT);
        self.toolbar(7);
        assert!(original == self.game.city);
        assert_eq!(overloaded(self), busy);

        self.frame_view(crossroads::market());
        self.toolbar(1);
        self.click(587., 649.);
        self.click(610., 599.);
        assert_eq!(self.game.tools.current, Tool::Junction(Design::Diamond));
        let center = vec2(-1792., 96.);
        self.cursor(self.project(center));
        self.record("32-diamond-quote");
        let quote = self.game.tools.feedback.clone().unwrap().unwrap();
        self.drag(center, center, None);
        let construction = original.cash - self.game.city.cash;
        assert!(construction > 0 && quote.contains(&crate::hud::money(construction)));
        self.game.city.roads.validate_junctions().unwrap();
        let ramps = overloaded(self);
        self.key(KeyCode::Escape);
        self.record("33-new-ramps");

        self.click(50., 110.);
        self.click(1110., 400.);
        self.key(KeyCode::Escape);
        let slot = self.checkpoint(3, |s| s.key(KeyCode::F5));
        let saved = self.game.city.clone();
        let network = self.game.simulation.network.load.clone();
        let bill = self.game.simulation.stats.ledger;
        self.toolbar(7);
        assert!(self.game.city == original);
        self.key(KeyCode::F9);
        assert!(self.game.slots.replacement.is_some());
        self.click(805., 440.);
        assert!(saved == self.game.city && network == self.game.simulation.network.load);
        assert_eq!(bill, self.game.simulation.stats.ledger);
        self.record("34-crossroads-restored");
        json!({"overloaded_initial":busy, "line":{"waiting_before":queued,
            "waiting_after":remaining,"overloaded":relieved,"upfront":extra},
            "retrofit":{"overloaded":ramps,"upfront":construction},"slot":slot})
    }
}
