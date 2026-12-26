use super::*;
use crate::{
    overlay::{LAYERS, scale},
    simulation::MONTH,
};
use glam::Vec2;

fn percent(x: f32) -> String {
    format!("{}%", (x * 100.).round() as i32)
}
fn row(p: &Painter, x: f32, y: f32, key: &str, value: impl ToString, color: Color) {
    label(p, x, y, key, 14., SOFT);
    text(
        p,
        pos2(x + 252., y),
        Align2::RIGHT_CENTER,
        value,
        14.,
        color,
    );
}

impl Game {
    pub fn toggle_pane(&mut self, pane: Pane) {
        self.tools.cancel();
        self.slots.draft = None;
        self.tools.pane = if self.tools.pane == pane {
            Pane::None
        } else {
            pane
        };
    }

    pub(super) fn panels(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let x = w - 306.;
        let y = if self.hud && h >= 720. { 178. } else { 90. };
        let p = ui.painter().clone();
        if self.tools.pane != Pane::None {
            let (title, height) = match self.tools.pane {
                Pane::Data => ("Data maps", 340.),
                Pane::Budget => ("Monthly budget", 375.),
                Pane::Help => ("Field guide", 328.),
                Pane::City => ("City overview", 383.),
                Pane::None => unreachable!(),
            };
            self.card(ui, rect(x, y, 290., height));
            label(&p, x + 18., y + 25., title, 18., PAPER);
            if button(ui, rect(x + 245., y + 10., 32., 29.), "×", false, MINT) {
                self.tools.pane = Pane::None;
            }
            match self.tools.pane {
                Pane::Data => self.maps(ui, x, y),
                Pane::Budget => self.finance(ui, x, y),
                Pane::Help => self.guide(ui, x, y),
                Pane::City => self.overview(ui, x, y),
                Pane::None => {}
            }
        } else if self.overlay != Layer::None {
            self.card(ui, rect(x, y, 290., 97.));
            label(&p, x + 18., y + 25., self.overlay.name(), 17., PAPER);
            if button(ui, rect(x + 223., y + 10., 52., 29.), "Off", false, MINT) {
                self.overlay = Layer::None;
                self.tools.problem = None;
            }
            self.legend(&p, x + 18., y + 52.);
        }
        if let Some(pt) = self.tools.selected {
            if self.inspect(ui, pt) {
                if button(ui, rect(263., 153., 30., 28.), "×", false, MINT) {
                    self.tools.selected = None;
                }
                return;
            }
            self.tools.selected = None;
        }
        self.alerts(ui);
    }

    fn inspect(&mut self, ui: &mut Ui, pt: Vec2) -> bool {
        let p = ui.painter().clone();
        if let Some(i) = self
            .city
            .lots
            .iter()
            .position(|l| l.parcel.contains(pt, 0.65))
        {
            self.card(ui, rect(16., 141., 288., 289.));
            let l = &self.city.lots[i];
            let detail = self.simulation.conditions[i];
            label(&p, 34., 168., l.zone.name(), 18., zone_color(l.zone));
            text(
                &p,
                pos2(251., 168.),
                Align2::RIGHT_CENTER,
                format!("Wealth  {}", "$".repeat(l.wealth as usize)),
                14.,
                MINT,
            );
            ui.interact(rect(163., 151., 91., 32.),ui.scope_id().with("wealth"),Sense::hover())
                .on_hover_text("High land value attracts wealthier occupants. Improve services and keep pollution and traffic low.");
            line(&p, pos2(34., 395.), pos2(286., 395.), LINE);
            label(
                &p,
                34.,
                412.,
                self.simulation.development_hint(&self.city, i),
                13.,
                MINT,
            );
            let state = ["Vacant", "Low", "Medium", "High"][l.stage as usize];
            let cap = ["", "low", "medium", "high"][l.density as usize];
            label(
                &p,
                34.,
                194.,
                format!("{state} development   ·   {cap} limit"),
                13.,
                PAPER,
            );
            let occupied = if l.zone == Zone::Housing {
                "Residents"
            } else {
                "Jobs"
            };
            row(
                &p,
                34.,
                222.,
                occupied,
                format!("{} / {}", l.occupied, l.capacity()),
                PAPER,
            );
            row(&p, 34., 244., "Land value", percent(detail.value), MINT);
            row(
                &p,
                34.,
                266.,
                "Pollution",
                percent(detail.pollution),
                if detail.pollution > 0.32 { RED } else { PAPER },
            );
            row(
                &p,
                34.,
                288.,
                "Road load",
                if detail.access {
                    percent(detail.traffic)
                } else {
                    "No connection".into()
                },
                if detail.traffic > 1. || !detail.access {
                    RED
                } else {
                    PAPER
                },
            );
            row(&p, 34., 310., "Services", percent(detail.civic), PAPER);
            for (k, value) in detail.supply.into_iter().enumerate() {
                row(
                    &p,
                    34.,
                    332. + 22. * k as f32,
                    ["Power", "Water", "Waste"][k],
                    match self.simulation.network_usage(i, k) {
                        Some((need, capacity)) => format!(
                            "{} / {}  ·  {}",
                            number(need),
                            number(capacity),
                            percent(value)
                        ),
                        None => "No connection".into(),
                    },
                    if value < crate::simulation::ADEQUATE {
                        RED
                    } else {
                        MINT
                    },
                );
            }
            ui.interact(rect(30., 321., 263., 66.), ui.scope_id().with("local-utility"), Sense::hover())
                .on_hover_text("Demand / capacity and the percentage supplied on this connected road network. Other towns can only share their capacity after you link the roads.");
        } else if let Some(i) = self
            .city
            .sites
            .iter()
            .position(|s| s.parcel.contains(pt, 1.5))
        {
            self.card(ui, rect(16., 141., 288., 128.));
            let k = self.city.sites[i].kind;
            label(&p, 34., 168., k.name(), 18., PAPER);
            row(
                &p,
                34.,
                194.,
                "Upkeep",
                format!("{}/mo", money(k.upkeep())),
                MINT,
            );
            row(
                &p,
                34.,
                219.,
                "Road access",
                if self.simulation.network.sites[i].is_some() {
                    "Connected"
                } else {
                    "Disconnected"
                },
                PAPER,
            );
            row(
                &p,
                34.,
                244.,
                if k.capacity().is_some() {
                    "Capacity"
                } else {
                    "Reach"
                },
                k.capacity()
                    .map(|qty| format!("{} units", number(qty)))
                    .unwrap_or_else(|| format!("{} m", k.radius())),
                PAPER,
            );
        } else if let Some((k, _)) = self.city.roads.closest(pt, 14.) {
            self.card(ui, rect(16., 141., 288., 114.));
            let edge = self.city.roads.edges[k];
            let [a, b] = self.city.roads.ends(edge);
            label(&p, 34., 168., edge.kind.name(), 18., PAPER);
            row(
                &p,
                34.,
                199.,
                "Length",
                format!("{:.0} m", a.distance(b)),
                PAPER,
            );
            let load = self.simulation.network.load[k];
            row(
                &p,
                34.,
                226.,
                "Peak traffic",
                percent(load),
                if load > 1. { RED } else { MINT },
            );
        } else {
            return false;
        }
        true
    }

    fn legend(&self, p: &Painter, x: f32, y: f32) {
        if self.overlay == Layer::None {
            label(
                p,
                x,
                y + 9.,
                "Choose a layer to inspect your city.",
                14.,
                SOFT,
            );
        } else if self.overlay == Layer::Zoning {
            for (i, z) in ZONES.into_iter().enumerate() {
                let x = x + i as f32 * 65.;
                p.rect_filled(rect(x, y, 56., 6.), 2, zone_color(z));
                label(
                    p,
                    x,
                    y + 21.,
                    ["Homes", "Shops", "Industry", "Farms"][i],
                    12.,
                    PAPER,
                );
            }
        } else {
            let (left, right) = self.overlay.legend();
            for i in 0..64 {
                let [r, g, b, _] = scale(i as f32 / 63.);
                p.rect_filled(
                    rect(x + i as f32 * 4., y, 4., 7.),
                    0,
                    Color::from_rgb(r, g, b),
                );
            }
            label(p, x, y + 21., left, 12., SOFT);
            text(
                p,
                pos2(x + 255., y + 21.),
                Align2::RIGHT_CENTER,
                right,
                12.,
                SOFT,
            );
        }
    }

    fn maps(&mut self, ui: &mut Ui, x: f32, y: f32) {
        for (i, layer) in LAYERS.into_iter().enumerate() {
            let r = rect(
                x + 14. + (i % 2) as f32 * 133.,
                y + 49. + (i / 2) as f32 * 34.,
                128.,
                30.,
            );
            if button(ui, r, layer.name(), self.overlay == layer, MINT) {
                self.overlay = layer;
                self.tools.choose(Tool::Inspect);
            }
        }
        self.legend(ui.painter(), x + 18., y + 296.);
    }

    fn finance(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        for (i, z) in ZONES[..3].iter().enumerate() {
            let at = y + 62. + i as f32 * 39.;
            label(&p, x + 18., at, z.name(), 14., zone_color(*z));
            ui.interact(rect(x + 14., at - 15., 125.,30.), ui.scope_id().with(("rate",i)), Sense::hover())
                .on_hover_text("Higher rates raise tax receipts per occupant. Rates above 9% reduce demand and occupancy. Industry includes farms.");
            let old = self.city.taxes[i];
            if button(ui, rect(x + 145., at - 15., 32., 30.), "−", false, MINT) {
                self.city.taxes[i] = old.saturating_sub(1);
            }
            text(
                &p,
                pos2(x + 210., at),
                Align2::CENTER_CENTER,
                format!("{old}%"),
                15.,
                PAPER,
            );
            if button(ui, rect(x + 242., at - 15., 32., 30.), "+", false, MINT) {
                self.city.taxes[i] = (old + 1).min(20);
            }
            if self.city.taxes[i] != old {
                self.simulation.refresh(&self.city);
            }
        }
        let bill = self.simulation.stats.ledger;
        let remaining = self.city.cash.max(0) / (-bill.net()).max(1);
        let forecast = if bill.net() >= 0 {
            "Estimates assume steady occupancy.".into()
        } else if remaining == 0 {
            "Under a month of cash at this rate".into()
        } else if remaining == 1 {
            "One month of cash at this rate".into()
        } else {
            format!("{remaining} months of cash at this rate")
        };
        label(
            &p,
            x + 18.,
            y + 337.,
            forecast,
            13.,
            if bill.net() < 0 && remaining < 6 {
                RED
            } else {
                SOFT
            },
        );
        line(&p, pos2(x + 18., y + 170.), pos2(x + 272., y + 170.), LINE);
        row(
            &p,
            x + 18.,
            y + 191.,
            "Tax revenue",
            money(bill.revenue()),
            MINT,
        );
        row(
            &p,
            x + 18.,
            y + 216.,
            "Road maintenance",
            money(-bill.roads),
            PAPER,
        );
        row(
            &p,
            x + 18.,
            y + 240.,
            "Facilities & transit",
            money(-bill.facilities),
            PAPER,
        );
        row(
            &p,
            x + 18.,
            y + 263.,
            "City operations",
            money(-bill.operations),
            PAPER,
        );
        row(
            &p,
            x + 18.,
            y + 288.,
            "At current occupancy",
            money(bill.net()),
            if bill.net() < 0 { RED } else { MINT },
        );
        row(
            &p,
            x + 18.,
            y + 311.,
            "Last month’s balance",
            self.simulation
                .settled
                .map_or_else(|| "—".into(), |ledger| money(ledger.net())),
            PAPER,
        );
        ui.interact(rect(x + 14., y + 275., 260., 48.), ui.scope_id().with("ledger"), Sense::hover())
            .on_hover_text("The estimate uses today’s tax rates and occupancy. The actual balance is booked at month end, after residents and employers move. A dash means no month has closed since opening this city.");
        let progress = (self.city.tick % MONTH) as f32 / MONTH as f32;
        p.rect_filled(rect(x + 18., y + 356., 254., 4.), 2, LINE);
        p.rect_filled(rect(x + 18., y + 356., 254. * progress, 4.), 2, MINT);
    }

    fn guide(&self, ui: &Ui, x: f32, y: f32) {
        let p = ui.painter();
        for (i, (a, b)) in [
            (
                "01   Lay out a district",
                "Use Roads › Blocks on flat terrain.",
            ),
            ("02   Connect the basics", "Add power, water and recycling."),
            (
                "03   Zone both sides",
                "Drag for homes, shops and industry.",
            ),
            (
                "04   Support growth",
                "Inspect a lot to see what holds it back.",
            ),
            (
                "05   Keep traffic moving",
                "Choose Avenue, then click a street.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = y + 58. + i as f32 * 46.;
            label(p, x + 18., y, a, 14., MINT);
            label(p, x + 18., y + 18., b, 13., PAPER);
        }
        label(
            p,
            x + 18.,
            y + 288.,
            "WASD pan    ·    Q/E orbit    ·    M map",
            13.,
            SOFT,
        );
        label(
            p,
            x + 18.,
            y + 307.,
            "Space pause   ·   F3 stats   ·   N night",
            13.,
            SOFT,
        );
    }

    fn overview(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        let s = &self.simulation.stats;
        row(
            &p,
            x + 18.,
            y + 60.,
            self.land.terrain.name(),
            format!("Seed {}", self.land.seed),
            PAPER,
        );
        row(
            &p,
            x + 18.,
            y + 84.,
            "Month",
            1 + self.city.tick / MONTH,
            PAPER,
        );
        row(
            &p,
            x + 18.,
            y + 108.,
            "Buildings",
            format!(
                "{} / {}",
                number(s.developed as u32),
                number(self.city.lots.len() as u32)
            ),
            PAPER,
        );
        row(&p, x + 18., y + 132., "Jobs", number(s.jobs()), PAPER);
        row(
            &p,
            x + 18.,
            y + 156.,
            "Mean road load",
            percent(s.average_traffic),
            PAPER,
        );
        for i in 0..3 {
            row(
                &p,
                x + 18.,
                y + 180. + i as f32 * 22.,
                ["Power", "Water", "Waste"][i],
                format!(
                    "{} / {}",
                    number(s.supply.demand[i].ceil() as u32),
                    number(s.supply.capacity[i] as u32)
                ),
                if s.unmet[i] > 0 { AMBER } else { MINT },
            );
        }
        if button(
            ui,
            rect(x + 17., y + 254., 124., 36.),
            "Full region",
            false,
            MINT,
        ) {
            self.goal = crate::camera::Camera::map();
        }
        if button(
            ui,
            rect(x + 148., y + 254., 124., 36.),
            "Home view",
            false,
            MINT,
        ) {
            self.goal = crate::camera::Camera::default();
        }
        if button(
            ui,
            rect(x + 17., y + 295., 78., 32.),
            &format!("Slot {} ›", self.slots.current),
            false,
            MINT,
        ) {
            self.slots.current = self.slots.current % 3 + 1;
            self.slots.draft = None;
        }
        if button(
            ui,
            rect(x + 100., y + 295., 84., 32.),
            "Save   F5",
            false,
            MINT,
        ) {
            self.save();
        }
        if button(
            ui,
            rect(x + 189., y + 295., 83., 32.),
            "Load   F9",
            false,
            MINT,
        ) {
            self.load(false);
        }
        if button(
            ui,
            rect(x + 17., y + 333., 177., 33.),
            "New city or sample",
            false,
            MINT,
        ) {
            self.new_map();
        }
        if button(ui, rect(x + 200., y + 333., 72., 33.), "Quit", false, RED) {
            self.request_close();
        }
    }

    fn locate_problem(&mut self, layer: Layer, disconnected: bool) {
        use crate::tools::Problem;
        self.goal.pitch = 1.13;
        if layer == Layer::Traffic
            && !disconnected
            && let Some(index) = self.simulation.network.busiest()
        {
            let edge = self.city.roads.edges[index];
            let [a, b] = self.city.roads.ends(edge);
            self.goal.focus = (a + b) * 0.5;
            self.goal.distance = 440.;
            self.tools.stroke = Mode::Line;
            let upgrade_cost = if edge.kind == RoadKind::Street {
                self.city
                    .road_plan(&self.land, &[[a, b]], RoadKind::Avenue)
                    .ok()
                    .map(|plan| plan.cost)
            } else {
                None
            };
            if upgrade_cost.is_some() {
                self.tools.choose(Tool::Road(RoadKind::Avenue));
                self.tell("Widen the marked street or add a parallel route.");
            } else {
                self.tools.choose(Tool::Place(Service::Metro));
                self.tell("Add metro stops by homes and jobs, or build a parallel route.");
            }
            self.tools.problem = Some(Problem::Link {
                index,
                upgrade_cost,
            });
            return;
        }

        let tool = if layer == Layer::Traffic {
            self.tools.stroke = Mode::Line;
            Tool::Road(RoadKind::Street)
        } else {
            layer.service().map_or(Tool::Inspect, Tool::Place)
        };
        self.tools.choose(tool);
        let worst = self
            .city
            .lots
            .iter()
            .zip(&self.simulation.conditions)
            .enumerate()
            .filter_map(|(i, (l, c))| {
                let weight = match layer {
                    Layer::Traffic if !c.access => 1.,
                    Layer::Power | Layer::Water | Layer::Waste if c.access => {
                        1. - c.supply[layer.service()?.index()]
                    }
                    Layer::Pollution if l.zone == Zone::Housing && l.stage > 0 => c.pollution,
                    Layer::School if l.zone == Zone::Housing && l.stage > 0 => 1. - c.civic,
                    _ => return None,
                };
                Some((weight, i))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, i)) = worst {
            self.goal.focus = self.city.lots[i].parcel.pos;
            self.goal.distance = if layer == Layer::Traffic { 440. } else { 760. };
            self.tools.problem = Some(Problem::Parcel(layer, i));
        }
    }

    fn alerts(&mut self, ui: &mut Ui) {
        let s = &self.simulation.stats;
        let mut list = Vec::new();
        let empty = self.city.lots.is_empty();
        let ready = self.speed == 0
            && s.population() == 0
            && s.unmet == [0; 3]
            && self.city.lots.iter().any(|l| l.zone == Zone::Housing)
            && self.city.lots.iter().any(|l| l.zone != Zone::Housing);
        let next = if ready {
            Some((
                "Ready to grow",
                "Click or press Space to resume.",
                Tool::Inspect,
            ))
        } else if empty && self.city.roads.edges.is_empty() {
            Some((
                "Found a settlement",
                "Click, then drag a 5 × 6 block grid.",
                Tool::Road(RoadKind::Street),
            ))
        } else if empty && s.supply.capacity[0] == 0. {
            Some((
                "Connect power",
                "Place a plant away from homes.",
                Tool::Place(Service::Power),
            ))
        } else if empty && s.supply.capacity[1] == 0. {
            Some((
                "Bring in water",
                "Place a tower on this network.",
                Tool::Place(Service::Water),
            ))
        } else if empty && s.supply.capacity[2] == 0. {
            Some((
                "Collect waste",
                "Place recycling near industry.",
                Tool::Place(Service::Waste),
            ))
        } else if s.population() == 0 && !self.city.lots.iter().any(|l| l.zone == Zone::Housing) {
            Some((
                "Zone your first homes",
                "Drag across blocks with Housing.",
                Tool::Zone(Zone::Housing),
            ))
        } else if s.population() < 1500
            && s.jobs() == 0
            && !self.city.lots.iter().any(|l| l.zone != Zone::Housing)
            && s.unmet == [0; 3]
        {
            Some((
                "Create local jobs",
                "Zone shops and industry.",
                Tool::Zone(Zone::Commerce),
            ))
        } else {
            None
        };
        if let Some((title, hint, _)) = next {
            list.push((title.to_owned(), hint, Layer::None, MINT));
        }
        for (i, layer) in [Layer::Power, Layer::Water, Layer::Waste]
            .into_iter()
            .enumerate()
        {
            let count = s.unmet[i].saturating_sub(s.disconnected);
            if count > 0 {
                list.push((
                    format!("{} shortage  ·  {} lots", layer.name(), count),
                    [
                        "Connect a power plant.",
                        "Add a water tower.",
                        "Build a recycling facility.",
                    ][i],
                    layer,
                    RED,
                ));
            }
        }
        let missing_link = (s.disconnected > 0).then_some(list.len());
        if s.disconnected > 0 {
            list.push((
                format!("{} lots without road access", s.disconnected),
                "Restore the missing connection.",
                Layer::Traffic,
                RED,
            ));
        }
        if s.peak_traffic > 1. {
            list.push((
                format!("Congestion  ·  {} peak", percent(s.peak_traffic)),
                "Click to find the busiest road.",
                Layer::Traffic,
                AMBER,
            ));
        }
        if s.polluted_homes > 0 {
            list.push((
                format!("{} homes near pollution", s.polluted_homes),
                "Check industry, power and waste.",
                Layer::Pollution,
                AMBER,
            ));
        }
        if s.ledger.net() < 0 && !empty {
            list.push((
                format!("Monthly deficit  ·  {}", money(-s.ledger.net())),
                "Adjust taxes or reduce upkeep.",
                Layer::None,
                RED,
            ));
        }
        if s.underserved > 24 {
            list.push((
                "Limited civic coverage".into(),
                "Site schools and clinics nearby.",
                Layer::School,
                AMBER,
            ));
        }
        if !empty && list.is_empty() && s.population() == 0 {
            list.push((
                "Waiting for residents".into(),
                "Zone homes and run the clock.",
                Layer::Zoning,
                MINT,
            ));
        }
        let p = ui.painter().clone();
        let pages = list.len().div_ceil(3);
        self.tools.alerts_page = self.tools.alerts_page.min(pages.saturating_sub(1));
        let first = self.tools.alerts_page * 3;
        if pages > 1 {
            let area = rect(16., 143. + 3. * 63., 254., 32.);
            self.tools.blocks.push(area);
            let title = format!(
                "More alerts     {}/{}    ›",
                self.tools.alerts_page + 1,
                pages
            );
            if button(ui, area, &title, false, MINT) {
                self.tools.alerts_page = (self.tools.alerts_page + 1) % pages;
            }
        }
        for (i, (title, help, layer, color)) in list.into_iter().skip(first).take(3).enumerate() {
            let y = 143. + i as f32 * 63.;
            let r = rect(16., y, 254., 56.);
            self.card(ui, r);
            p.rect_filled(rect(28., y + 13., 3., 30.), 2, color);
            label(&p, 42., y + 19., title, 14., color);
            label(&p, 42., y + 38., help, 13., SOFT);
            let res = ui.interact(r, ui.scope_id().with(("alert", i)), Sense::click());
            if res
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                if let Some((_, _, tool)) = next
                    && first + i == 0
                {
                    if ready {
                        self.key(winit::keyboard::KeyCode::Space);
                    }
                    if matches!(tool, Tool::Road(_)) {
                        self.tools.stroke = Mode::Blocks;
                    }
                    if matches!(tool, Tool::Zone(_)) {
                        self.tools.density = 2;
                    }
                    self.overlay = Layer::None;
                    self.tools.pane = Pane::None;
                    self.tools.choose(tool);
                } else if layer == Layer::None {
                    self.tools.pane = Pane::Budget;
                } else {
                    self.tools.pane = Pane::Data;
                    self.overlay = layer;
                    self.locate_problem(layer, missing_link == Some(first + i));
                }
            }
        }
    }
}

impl Game {
    pub(super) fn replace_dialog(&mut self, ui: &mut Ui, screen: Rect) {
        use crate::save::Replacement;
        let Some(change) = &self.slots.replacement else {
            return;
        };
        let (title, note, action) = match change {
            Replacement::Overwrite { leave, .. } => (
                format!("Replace the city in slot {}?", self.slots.current),
                "Its current save will become the backup. Cancel to choose another slot.",
                if *leave {
                    "Replace and quit"
                } else {
                    "Replace save"
                },
            ),
            Replacement::NewMap => (
                "Start a new city?".to_owned(),
                "Cancel and save first to keep your current city.",
                "Discard and start",
            ),
            Replacement::Load { previous, .. } => (
                format!(
                    "Load {} from slot {}?",
                    if *previous { "backup" } else { "city" },
                    self.slots.current
                ),
                "To keep this city, cancel and save it in another slot.",
                "Discard and load",
            ),
        };
        self.tools.blocks.push(screen);
        let p = ui.painter().clone();
        p.rect_filled(screen, 0, Color::from_rgba_unmultiplied(4, 15, 27, 163));
        let card = Rect::from_center_size(screen.center(), vec2(520., 196.));
        panel(&p, card);
        let (x, y) = (card.left() + 24., card.top() + 27.);
        label(&p, x, y, title, 22., PAPER);
        label(
            &p,
            x,
            y + 37.,
            format!(
                "Current city    ·    {} residents    ·    Month {}",
                number(self.simulation.stats.population()),
                1 + self.city.tick / MONTH
            ),
            14.,
            SOFT,
        );
        let warning = match change {
            Replacement::Overwrite { old, .. } => format!(
                "On disk   ·   {} residents   ·   Month {}   ·   Seed {}",
                number(old.residents),
                1 + old.tick / MONTH,
                old.seed
            ),
            _ => "Unsaved changes will be lost.".into(),
        };
        label(&p, x, y + 61., warning, 15., AMBER);
        label(&p, x, y + 81., note, 14., PAPER);
        if button(ui, rect(x, y + 108., 190., 40.), "Cancel", true, MINT) {
            self.cancel_replacement();
        } else if button(ui, rect(x + 251., y + 108., 221., 40.), action, false, RED) {
            self.confirm_replacement();
        }
    }
    pub(super) fn close_dialog(&mut self, ui: &mut Ui, screen: Rect) {
        use crate::save::ExitState;
        self.tools.blocks.push(screen);
        let p = ui.painter().clone();
        p.rect_filled(screen, 0, Color::from_rgba_unmultiplied(4, 15, 27, 163));
        let card = Rect::from_center_size(screen.center(), vec2(514., 210.));
        panel(&p, card);
        let (x, y) = (card.left() + 22., card.top() + 24.);
        label(&p, x, y + 5., "Save changes before leaving?", 22., PAPER);
        label(
            &p,
            x,
            y + 39.,
            format!(
                "{} residents   ·   {} developed lots   ·   Seed {}",
                number(self.simulation.stats.population()),
                number(self.simulation.stats.developed as u32),
                self.land.seed
            ),
            14.,
            SOFT,
        );
        line(&p, pos2(x, y + 58.), pos2(x + 470., y + 58.), LINE);
        let slot = format!("Slot {}  ›", self.slots.current);
        if button(ui, rect(x, y + 74., 82., 30.), &slot, false, MINT) {
            self.slots.current = self.slots.current % 3 + 1;
            self.slots.exit = ExitState::Confirm(None);
        }
        if let ExitState::Confirm(Some(error)) = &self.slots.exit {
            let text = egui::RichText::new(format!("Save failed. {error}"))
                .size(13.)
                .color(RED);
            ui.put(
                rect(x + 94., y + 61., 376., 56.),
                egui::Label::new(text).wrap(),
            );
        } else {
            label(
                &p,
                x + 97.,
                y + 89.,
                "Saving keeps the previous city as a backup.",
                14.,
                SOFT,
            );
        }
        if button(
            ui,
            rect(x, y + 123., 123., 40.),
            "Keep playing",
            false,
            MINT,
        ) {
            self.slots.exit = ExitState::Playing;
            self.keys.clear();
        }
        if button(
            ui,
            rect(x + 131., y + 123., 172., 40.),
            "Quit without saving",
            false,
            RED,
        ) {
            self.slots.exit = ExitState::Ready;
        }
        if button(
            ui,
            rect(x + 311., y + 123., 159., 40.),
            "Save and quit",
            true,
            MINT,
        ) {
            self.save_and_leave();
        }
    }
}
