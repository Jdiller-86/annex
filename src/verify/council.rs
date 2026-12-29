//! Career and council through the same pointer, key and save paths as play.
//! Start with a real town whose operating expenses exceed its receipts.
mod employment;
use super::*;
use crate::{
    council::{Act, OFFERS},
    hud::meeting::Page,
    road::{RoadKind, Stroke},
    tools::Pane,
};
use serde_json::{Value, json};

impl Session {
    fn awards(&mut self) {
        assert_eq!(self.game.slots.award, Some(1));
        let start = self.game.city.clone();
        self.record("01-hamlet");
        self.game.tick(9.);
        self.click(683., 654.);
        assert_eq!(self.game.slots.award, Some(2));
        self.record("02-village");
        self.key(KeyCode::Enter);
        assert!(!self.game.slots.modal());
        assert!(
            self.game.city == start,
            "An award advanced time or paid twice"
        );
        self.key(KeyCode::Space);
        assert_eq!(self.game.speed, 0);
    }

    fn council_page(&mut self, page: Page) {
        let tab = match page {
            Page::Advisor => 0,
            Page::Demand => 1,
            Page::Taxes => 2,
            Page::Funding => 3,
            Page::Policy => 4,
            Page::Loans => 5,
        };
        self.click(280. + tab as f32 * 161., 127.);
        assert_eq!(self.game.slots.meeting.as_ref().unwrap().page, page);
    }

    fn budget_choices(&mut self) -> Value {
        self.key(KeyCode::KeyF);
        assert_eq!(self.game.tools.pane, Pane::Budget);
        self.record("03-monthly-budget");
        self.pane(1271., 619.);
        assert_eq!(
            self.game.slots.meeting.as_ref().unwrap().page,
            Page::Advisor
        );
        let ledger = self.game.simulation.stats.ledger;
        let tick = self.game.city.tick;
        let before = self.game.city.cash;
        assert!(ledger.net() < 0);
        self.record("04-advisor");
        let unchanged = self.game.city.clone();
        self.click(908., 177.);
        self.click(677., 238.);
        self.record("04a-balance-plans");
        self.click(1080., 180.);
        assert!(
            self.game.city == unchanged,
            "reviewing alternatives changed the city"
        );
        let quoted = self.game.simulation.savings(&self.game.city)[0].monthly;
        self.click(1064., 267.);
        assert_eq!(
            self.game.simulation.stats.ledger.net(),
            ledger.net() + quoted
        );
        assert_eq!(self.game.simulation.stats.unmet, [0; 3]);
        self.record("05-applied");
        self.council_page(Page::Demand);
        self.record("06-demand");
        self.click(1087., 177.);
        assert_eq!(self.game.slots.meeting.as_ref().unwrap().page, Page::Taxes);
        let rates = self.game.city.council.shades;
        self.click(617., 275.);
        let mut target = rates;
        target[0][0] += 1;
        assert_eq!(self.game.city.council.shades, target);
        self.record("07-tax-by-wealth");
        self.council_page(Page::Funding);
        self.click(522., 553.);
        assert_eq!(self.game.city.council.funding[6], 105);
        self.record("08-departments");
        self.council_page(Page::Policy);
        let waste = self.game.simulation.stats.supply.demand[2];
        self.click(607., 403.);
        assert!(self.game.city.council.runs(Act::Recycling));
        assert!(self.game.simulation.stats.supply.demand[2] < waste * 0.81);
        self.click(1091., 403.);
        assert!(
            !self.game.city.council.runs(Act::EnergySaving),
            "Locked policy"
        );
        self.record("09-policies");
        self.council_page(Page::Loans);
        self.click(1008., 411.);
        assert!(self.game.city.council.loans.is_empty(), "Locked loan");
        self.click(1008., 285.);
        self.record("10-review-loan");
        assert_eq!(self.game.city.cash, before);
        self.click(1008., 311.);
        assert_eq!(self.game.city.cash, before);
        self.click(1008., 285.);
        self.click(1008., 269.);
        assert_eq!(self.game.city.cash, before + OFFERS[0].amount);
        assert_eq!(self.game.simulation.stats.ledger.debt, OFFERS[0].payment);
        assert_eq!(self.game.city.tick, tick);
        self.key(KeyCode::KeyU);
        self.key(KeyCode::KeyC);
        self.council_page(Page::Funding);
        self.click(1100., 553.);
        assert!(self.game.slots.meeting.is_none());
        assert_eq!(self.game.tools.pane, Pane::Data);
        assert_eq!(self.game.overlay, Layer::School);
        self.record("11-education");
        let at = self
            .game
            .city
            .sites
            .iter()
            .find(|s| s.kind == Service::School)
            .unwrap()
            .parcel
            .pos;
        let view = self.game.view(SIZE);
        let ndc = view.vp.project_point3(self.game.land.ground(at));
        let pin = (ndc.xy() * vec2(0.5, -0.5) + 0.5) * RES;
        assert!(self.game.tools.blocks_world(pin));
        self.click(pin.x, pin.y);
        assert_eq!(self.game.tools.selected, Some(at));
        self.record("11a-school-workload");
        self.key(KeyCode::Escape);
        json!({"deficit":-ledger.net(),"saving":quoted,"loan":OFFERS[0].amount,"repayment":OFFERS[0].payment,"class_rate":self.game.city.rate(0,0)})
    }

    fn frontages(&mut self) -> Value {
        use crate::city::plots::{Frontage, GAP};
        self.frame_view(Camera {
            focus: vec2(-380., -631.),
            distance: 424.,
            pitch: 1.47,
            yaw: 0.,
        });
        let original = self.game.city.clone();
        let mut counts = [0; 3];
        let mut lengths = [0_f32; 3];
        for (i, (mode, label)) in [
            (Frontage::Mixed, "19-mixed"),
            (Frontage::Narrow, "20-narrow"),
            (Frontage::Wide, "21-wide"),
        ]
        .into_iter()
        .enumerate()
        {
            self.toolbar(2);
            self.on(self.game.tools.tray.card(Zone::Housing.index()));
            self.on(self.game.tools.tray.level(0));
            self.on(self.game.tools.tray.frontage(i));
            assert_eq!(self.game.tools.frontage, mode);
            let (a, b) = (vec2(-378., -806.), vec2(-341., -600.));
            self.cursor(self.project(a));
            self.button(true);
            self.cursor(self.project(b));
            self.record(label);
            let feedback = self.game.tools.feedback.clone().unwrap().unwrap();
            self.button(false);
            let added = &self.game.city.lots[original.lots.len()..];
            counts[i] = added.len();
            lengths[i] = added.iter().map(|l| l.parcel.size.x + GAP).sum();
            assert!(
                feedback.starts_with(&format!("{} plots", counts[i]))
                    && feedback.contains("m wide"),
                "{feedback}"
            );
            if mode != Frontage::Wide {
                self.press("Undo");
                assert!(self.game.city == original);
            }
        }
        assert!(counts[1] > counts[0] && counts[0] > counts[2], "{counts:?}");
        assert!(lengths.iter().all(|&l| (l - lengths[0]).abs() < 0.05));
        // Keep the wide side. On the opposite pavement use the narrow
        // brush around the school. Run the paid city to see both grow.
        self.on(self.game.tools.tray.frontage(1));
        self.action(
            Action::Zone(vec2(-389., -806.), vec2(-436., -600.), Zone::Housing, 1),
            None,
        );
        self.key(KeyCode::Escape);
        let target = self.game.city.tick + 18 * MONTH;
        self.key(KeyCode::Digit3);
        for _ in 0..9 * MONTH {
            self.game.tick(0.025 / crate::game::CLOCK);
            self.frame();
            if self.game.slots.award.is_some() {
                self.record("22-town");
                self.key(KeyCode::Enter);
            }
        }
        self.key(KeyCode::Space);
        assert_eq!(self.game.city.tick, target);
        let added = &self.game.city.lots[original.lots.len()..];
        assert!(
            added
                .iter()
                .all(|l| l.zone == Zone::Housing && l.density == 1 && l.parcel.pos.y < -575.)
        );
        let (wide, narrow) = added.split_at(counts[2]);
        let summary = |lots: &[crate::city::Lot]| {
            let occupied = lots.iter().filter(|l| l.occupied > 0).count();
            let built = lots.iter().filter(|l| l.stage > 0).count();
            assert!(
                built > 0 && occupied > 0,
                "No households on {} plots",
                lots.len()
            );
            let width = lots
                .iter()
                .filter(|l| l.stage > 0)
                .map(|l| l.plan().width)
                .sum::<f32>()
                / built as f32;
            (
                width,
                json!({"lots":lots.len(),"built":built,"occupied":occupied,"mean_width":width}),
            )
        };
        let (large, w) = summary(wide);
        let (small, n) = summary(narrow);
        assert!(large > small + 1.);
        self.key(KeyCode::F2);
        if !(8.0..16.).contains(&self.game.hour) {
            if (6.0..18.).contains(&self.game.hour) {
                self.key(KeyCode::KeyN);
            }
            self.key(KeyCode::KeyN);
        }
        for (yaw, distance, name) in [
            (1.08, 248., "23-both-sides"),
            (1.94, 120., "24-narrow-homes"),
            (-1.18, 117., "25-wide-homes"),
        ] {
            self.frame_view(Camera {
                focus: vec2(-384., -645.),
                yaw,
                pitch: 0.60,
                distance,
            });
            self.record(name);
        }
        for (focus, yaw, pitch, distance, name) in [
            (vec2(-436., -705.), -1.15, 0.80, 56., "26-schoolyard"),
            (vec2(-365., -646.), -1.77, 0.24, 38., "27-front-porches"),
            (vec2(-363., -638.), 1.13, 0.36, 45., "28-patios"),
            (vec2(-384., -651.), 0.06, 0.22, 84., "29-avenue"),
        ] {
            self.frame_view(Camera {
                focus,
                yaw,
                pitch,
                distance,
            });
            self.record(name);
        }
        self.key(KeyCode::F2);
        json!({"mixed":counts[0], "narrow":counts[1], "wide":counts[2], "street_metres":lengths[0],"new_wide":w,"new_narrow":n})
    }

    fn move_school(&mut self) -> Value {
        let city = &self.game.city;
        let i = city
            .sites
            .iter()
            .position(|s| s.kind == Service::School)
            .unwrap();
        let old = city.sites[i].parcel.pos;
        let address = vec2(-409., -705.);
        self.frame_view(Camera {
            focus: vec2(-390., -521.),
            pitch: 1.47,
            yaw: 0.,
            distance: 966.,
        });
        self.action(
            Action::Road(
                vec2(-384., -576.),
                vec2(-384., -832.),
                RoadKind::Street,
                Stroke::Line,
            ),
            Some("12-road-angle"),
        );
        self.key(KeyCode::Escape);
        // Leave both the existing school and the new address clear of
        // the service tray, including while the move is still a preview.
        self.frame_view(Camera {
            focus: vec2(-390., -304.),
            distance: 1175.,
            ..self.game.camera
        });
        let before = self.game.city.clone();
        for cancel in [true, false] {
            self.drag(old, old, None);
            self.frame();
            if cancel {
                self.record("13-inspect-school");
            }
            self.click(140., 642.);
            assert_eq!(self.game.tools.moving, Some(i));
            let field = vec2(-220., -695.);
            self.drag(
                field,
                field,
                if cancel {
                    Some("13a-invalid-address")
                } else {
                    None
                },
            );
            assert!(self.game.city == before);
            assert_eq!(self.game.tools.moving, Some(i));
            if cancel {
                self.game.right_button(true);
                self.game.right_button(false);
                assert!(self.game.tools.moving.is_none());
                assert!(self.game.city == before);
                self.frame();
            }
        }
        let old_reach = self.game.simulation.stats.low_reach[3];
        self.cursor(self.project(address));
        let quote = self.game.tools.feedback.clone().unwrap().unwrap();
        self.drag(address, address, Some("14-move-school"));
        let city = &self.game.city;
        assert!(
            self.game.tools.moving.is_none(),
            "{}",
            self.game.tools.message
        );
        let moved = city.sites[i].parcel.pos;
        assert!(moved.distance(address) < 10.);
        assert_eq!(city.sites.len(), before.sites.len());
        assert_eq!(city.cash, before.cash - Service::School.removal());
        let lost = self.game.simulation.stats.low_reach[3] - old_reach;
        assert!(
            lost > 0
                && quote.contains(&format!(
                    "Lose cover   {} residents",
                    crate::hud::number(lost)
                )),
            "{quote:?}, lost {lost}"
        );
        self.key(KeyCode::Escape);
        self.cursor(vec2(469., 267.));
        self.record("15-neighbourhood-alerts");
        let (markers, homes) = self
            .game
            .problems
            .shown(crate::hud::problems::Trouble::School);
        assert_eq!(
            markers, 1,
            "A neighbourhood should have a single school warning, covering {homes} homes"
        );
        assert!(homes > 24);
        println!("{homes} homes grouped into one school marker");
        json!({"index":i, "from":old,"to":moved,"cost":Service::School.removal(),"grouped_homes":homes,"residents_losing_cover":lost,"school_markers":markers})
    }

    fn balance(&mut self) -> Value {
        let city = &self.game.city;
        let before = self.game.simulation.stats.ledger.net();
        let (cash, tick) = (city.cash, city.tick);
        let options = self.game.simulation.compare_plans(city);
        let suggested = crate::simulation::Plan::preferred(&options).unwrap();
        let target = options[suggested].as_ref().unwrap().balance;
        let original = city.clone();
        self.key(KeyCode::KeyU);
        self.click(908., 177.);
        self.record("17-review-plan");
        self.click(915., 179.);
        let start = std::time::Instant::now();
        let rows = loop {
            let job = self.game.slots.meeting.as_ref().unwrap().outlook().unwrap();
            if let Some(rows) = job.rows() {
                break *rows;
            }
            assert!(!job.failed() && start.elapsed().as_secs() < 20);
            self.frame();
        };
        let forecast = rows[suggested + 1].unwrap();
        self.record("17a-forecast");
        self.click(285., 294.);
        self.record("17b-unchanged");
        self.click(285., 294. + 47. * (suggested + 1) as f32);
        self.click(1060., 624.);
        assert!(
            original == self.game.city,
            "looking ahead changed the current city"
        );
        self.click(1060., 621.);
        assert_eq!(self.game.simulation.stats.ledger.net(), target);
        assert!(target > before);
        assert_eq!(self.game.city.cash, cash);
        assert_eq!(self.game.city.tick, tick);
        assert_eq!(self.game.simulation.stats.unmet, [0; 3]);
        self.record("18-plan-applied");
        self.key(KeyCode::Escape);
        let plan = ["hold tax rates", "combine changes", "hold funding"][suggested];
        let applied = self.game.city.clone();
        let mut shortages = [0; 3];
        let mut statements = [0; 3];
        self.key(KeyCode::Digit3);
        for statement in &mut statements {
            for _ in 0..MONTH / 2 {
                self.game.tick(0.025 / crate::game::CLOCK);
                self.frame();
                if self.game.slots.award.is_some() {
                    self.key(KeyCode::Enter);
                }
            }
            *statement = self.game.simulation.settled.unwrap().net();
            for (peak, now) in shortages.iter_mut().zip(self.game.simulation.stats.unmet) {
                *peak = (*peak).max(now);
            }
        }
        self.key(KeyCode::Space);
        assert_eq!(statements, forecast.net);
        assert_eq!(self.game.city.cash, forecast.closing_cash);
        assert_eq!(
            forecast.closing_cash,
            cash + forecast.total() + forecast.grants
        );
        assert_eq!(self.game.simulation.stats.population(), forecast.residents);
        assert_eq!(self.game.simulation.stats.jobs(), forecast.jobs);
        assert_eq!(shortages, forecast.shortages);
        self.record("18a-three-months");
        let stats = &self.game.simulation.stats;
        let affected = stats.unmet[0];
        let previous = stats.ledger.net();
        let fix = self
            .game
            .simulation
            .restore_supply(&self.game.city, 0)
            .unwrap();
        assert_eq!(Some(fix.percent), forecast.need_funding[0]);
        self.key(KeyCode::KeyU);
        self.record("18b-power-advice");
        self.click(1064., 285.);
        assert_eq!(self.game.overlay, Layer::Power);
        assert!(self.game.slots.meeting.is_none());
        assert_eq!(self.game.simulation.stats.unmet[0], affected);
        self.record("18b-power-network");
        self.key(KeyCode::Escape);
        self.key(KeyCode::KeyU);
        self.click(1064., 249.);
        assert_eq!(self.game.city.council.funding[0], fix.percent);
        assert_eq!(self.game.simulation.stats.ledger.net(), previous - fix.cost);
        assert_eq!(self.game.simulation.stats.unmet, [0; 3]);
        assert_eq!(self.game.city.cash, forecast.closing_cash);
        self.key(KeyCode::Escape);
        self.record("18c-power-restored");
        // Continue the original scenario from the same statement, not a
        // specially built city. Load the pre-decision save and apply again.
        self.key(KeyCode::F9);
        assert!(self.game.slots.replacement.is_some());
        self.click(806., 440.);
        assert!(original == self.game.city);
        self.key(KeyCode::KeyU);
        self.click(908., 177.);
        self.click(1060., 621.);
        self.key(KeyCode::Escape);
        assert!(applied == self.game.city);
        json!({"before":before,"projected":target,"actual":self.game.simulation.stats.ledger.net(), "recommended":plan,"outlook":rows,"settled":statements,"power_restored":{"plots":affected,"percent":fix.percent,"cost":fix.cost}})
    }

    fn settle_and_save(&mut self) -> (Value, Value) {
        let month = self.game.city.tick / MONTH;
        self.run_months(1);
        assert_eq!(self.game.city.tick / MONTH, month + 1);
        assert_eq!(
            self.game.city.council.loan(0).unwrap().left,
            OFFERS[0].months - 1
        );
        if self.game.slots.award.is_some() {
            self.key(KeyCode::Enter);
        }
        let slot = self.checkpoint(1, |s| s.key(KeyCode::F5));
        let saved = self.game.city.clone();
        let ledger = self.game.simulation.stats.ledger;
        self.key(KeyCode::KeyC);
        self.click(617., 275.);
        self.key(KeyCode::Escape);
        assert!(self.game.city != saved);
        self.key(KeyCode::F9);
        assert!(self.game.slots.replacement.is_some());
        self.click(806., 440.);
        assert!(self.game.city == saved);
        assert_eq!(self.game.simulation.stats.ledger, ledger);
        self.key(KeyCode::KeyC);
        self.council_page(Page::Loans);
        self.record("16-restored-loan");
        self.key(KeyCode::Escape);
        let plan = self.balance();
        self.key(KeyCode::KeyC);
        self.council_page(Page::Loans);
        let payoff = self.game.city.council.loan(0).unwrap().settlement();
        self.click(1008., 285.);
        self.click(1008., 269.);
        assert_eq!(self.game.city.cash, saved.cash - payoff);
        assert_eq!(self.game.simulation.stats.ledger.debt, 0);
        self.key(KeyCode::Escape);
        assert!(self.game.simulation.stats.ledger.net() > 0);
        assert!(
            self.game
                .simulation
                .compare_plans(&self.game.city)
                .iter()
                .all(Option::is_none)
        );
        (slot, plan)
    }
}

pub fn run(mut options: Options) {
    let folder = std::env::args_os()
        .skip_while(|a| a != "--evidence")
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts/council"));
    let labour = employment::run(folder.join("work"));
    options.career = true;
    let mut s = Session::start(options, folder, play::Start::Town);
    s.awards();
    let choices = s.budget_choices();
    let school = s.move_school();
    let (slot, plan) = s.settle_and_save();
    let frontages = s.frontages();
    s.gpu.wait();
    let frames = s.frames + labour["frames"].as_u64().unwrap();
    let report = json!({"frames":frames,"gpu":s.gpu.adapter_name,"choices":choices,"labour":labour,"plan":plan,"frontages":frontages,"school":school,"save":slot,"checkpoints":s.log});
    fs::write(
        s.folder.join("council.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .expect("council report");
    println!(
        "Verified {frames} frames, job links, milestones, advice, rates, funding, policies, debt, relocation, monthly settlement, restore and detached home widths"
    );
}
