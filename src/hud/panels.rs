use super::{
    problems::{self, Trouble},
    *,
};
use crate::{
    overlay::LAYERS,
    simulation::{ADEQUATE, MONTH},
};
use glam::Vec2;

fn utility_label(k: usize, shortage: bool) -> &'static str {
    if shortage {
        ["Power · Low", "Water · Low", "Waste · Low"][k]
    } else {
        ["Power", "Water", "Waste"][k]
    }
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

fn alert_kinds(layer: Layer, disconnected: bool) -> &'static [Trouble] {
    match layer {
        Layer::Traffic if disconnected => &[Trouble::Access],
        Layer::Power => &[Trouble::Power],
        Layer::Water => &[Trouble::Water],
        Layer::Waste => &[Trouble::Waste],
        Layer::Pollution => &[Trouble::Pollution],
        Layer::School => &problems::CIVIC,
        _ => &[Trouble::Traffic],
    }
}

impl Game {
    pub fn toggle_pane(&mut self, pane: Pane) {
        self.tools.cancel();
        self.slots.draft = None;
        if self.tools.pane == Pane::Transit || pane == Pane::Transit {
            self.tools.lines = Default::default();
            if self.tools.pane != Pane::Transit {
                self.tools.choose(Tool::Inspect);
                if !matches!(self.overlay, Layer::Traffic | Layer::Transit) {
                    self.overlay = Layer::None;
                }
            }
        }
        self.tools.planner.rename = None;
        self.tools.planner.confirm = false;
        if pane == Pane::Districts && self.tools.pane != pane {
            return self.open_districts();
        }
        self.tools.pane = if self.tools.pane == pane {
            Pane::None
        } else {
            pane
        };
        if self.tools.pane == Pane::Region {
            self.tools.choose(Tool::Inspect);
        }
    }

    pub(super) fn panels(&mut self, ui: &mut Ui, w: f32, h: f32) -> Option<String> {
        self.lesson_card(ui);
        // Every panel stands on the bar, over the button which opened it.
        let x = w - SIDE;
        let base = h - dock::DOCK;
        let p = ui.painter().clone();
        if self.tools.pane == Pane::Transit {
            return Some(self.transit_panel(ui, w, base - 426.));
        }
        if self.tools.pane != Pane::None {
            let (title, height) = match self.tools.pane {
                Pane::Data => ("Info views", 570.),
                Pane::Budget => ("Monthly budget", 565.),
                Pane::Trends => (
                    "City trends",
                    if self.city.months.is_empty() {
                        230.
                    } else {
                        446.
                    },
                ),
                Pane::Climate => ("Weather", 383.),
                Pane::Region => ("Trade", 402.),
                Pane::Help => ("Help", 440.),
                Pane::City => ("City", 479.),
                Pane::Districts => ("Districts", 447.),
                Pane::Career => ("Milestones", 447.),
                Pane::None | Pane::Transit => unreachable!(),
            };
            let y = base - height;
            self.tools.desk = pos2(x, y);
            self.card(ui, rect(x, y, 290., height));
            title_bar(&p, rect(x, y, 290., height), y + 43.);
            for (top, bottom) in self.sections(height) {
                well(&p, rect(x + 8., y + top, 274., bottom - top));
            }
            // Sections of the City panel lead back to it.
            let part = matches!(
                self.tools.pane,
                Pane::Districts | Pane::Region | Pane::Climate | Pane::Career
            );
            let left = if part { 52. } else { 18. };
            label(&p, x + left, y + 25., title, 18., PAPER);
            if part && button(ui, rect(x + 12., y + 10., 30., 29.), "‹", false, GOLD) {
                self.toggle_pane(Pane::City);
                return None;
            }
            if button(ui, rect(x + 245., y + 10., 32., 29.), "×", false, GOLD) {
                self.toggle_pane(self.tools.pane);
            }
            match self.tools.pane {
                Pane::Data => self.maps(ui, x, y),
                Pane::Budget => self.finance(ui, x, y),
                Pane::Trends => self.trends(ui, x, y),
                Pane::Region => self.regional_trade(ui, x, y),
                Pane::Climate => self.climate_panel(ui, x, y),
                Pane::Help => self.guide(ui, x, y),
                Pane::Career => self.milestones(ui, x, y),
                Pane::City => self.overview(ui, x, y),
                Pane::Districts => {
                    self.district_panel(ui, x, y);
                    return Some(self.district_hint());
                }
                Pane::None | Pane::Transit => {}
            }
        } else if self.overlay != Layer::None {
            let y = base - 194.;
            self.card(ui, rect(x, y, 290., 194.));
            title_bar(&p, rect(x, y, 290., 194.), y + 43.);
            well(&p, rect(x + 8., y + 47., 274., 139.));
            label(&p, x + 18., y + 25., self.overlay.name(), 17., PAPER);
            if button(ui, rect(x + 223., y + 10., 52., 29.), "Off", false, GOLD) {
                self.overlay = Layer::None;
                self.tools.problem = None;
            }
            self.legend(&p, x + 18., y + 52.);
        }
        if let Some(pt) = self.tools.selected {
            if let Some((hint, top)) = self.inspect(ui, pt) {
                self.tools.list = pos2(0., top);
                if button(ui, rect(247., top + 12., 30., 28.), "×", false, GOLD) {
                    self.tools.selected = None;
                }
                return Some(hint);
            }
            self.tools.selected = None;
        }
        self.alerts(ui);
        None
    }

    /// Where panels on the left stand: on the map, or else on the bar.
    pub(super) fn left_base(&self, ui: &Ui) -> f32 {
        let map = if self.survey.expanded {
            dock::MAP.y
        } else {
            0.
        };
        ui.max_rect().height() - dock::DOCK - map
    }

    /// Wells behind the groups of the open panel, as spans below its top.
    fn sections(&self, height: f32) -> Vec<(f32, f32)> {
        let end = height - 8.;
        match self.tools.pane {
            Pane::Data => vec![(46., 422.), (426., end)],
            Pane::Budget => vec![(46., 219.), (224., 401.), (437., 496.), (501., end)],
            Pane::Trends if self.city.months.is_empty() => vec![(47., end)],
            Pane::Trends => vec![(46., 113.), (117., 270.), (309., end)],
            Pane::Climate => vec![(46., 101.), (103., 131.), (134., 312.), (316., end)],
            Pane::Region => vec![(46., 215.), (219., 285.), (289., end)],
            Pane::Help => vec![(46., 306.), (310., end)],
            Pane::City => vec![(47., 143.), (147., 229.), (233., 379.), (383., end)],
            Pane::Districts if self.tools.planner.selected.is_none() => {
                vec![(46., 80.), (84., end)]
            }
            Pane::Districts => vec![(46., 80.), (84., 142.), (146., 230.), (232., end)],
            Pane::Career => vec![(47., end)],
            Pane::None | Pane::Transit => Vec::new(),
        }
    }

    fn inspect(&mut self, ui: &mut Ui, pt: Vec2) -> Option<(String, f32)> {
        let p = ui.painter().clone();
        let base = self.left_base(ui);
        let oy;
        if let Some(i) = self
            .city
            .lots
            .iter()
            .position(|l| l.parcel.contains(pt, 0.65))
        {
            let district = self.city.districts.at(self.city.lots[i].parcel.pos);
            let height = if district.is_some() { 351. } else { 314. };
            oy = base - height;
            self.card(ui, rect(0., oy, 288., height));
            title_bar(&p, rect(0., oy, 288., height), oy + 41.);
            well(&p, rect(8., oy + 67., 272., 206.));
            well(&p, rect(8., oy + 277., 272., 31.));
            let l = &self.city.lots[i];
            let detail = self.simulation.conditions[i];
            label(&p, 18., oy + 27., l.zone.name(), 18., zone_color(l.zone));
            text(
                &p,
                pos2(235., oy + 27.),
                Align2::RIGHT_CENTER,
                format!("Wealth  {}", "$".repeat(l.wealth as usize)),
                14.,
                GOOD,
            );
            ui.interact(rect(147., oy + 10., 91., 32.),ui.scope_id().with("wealth"),Sense::hover())
                .on_hover_text("High land value attracts wealthier occupants. Improve services and keep pollution and traffic low.");
            let (potential, why) = self.simulation.development(&self.city, i);
            let [r, g, b, _] = crate::overlay::growth_color(potential);
            label(&p, 18., oy + 293., why, 14., Color::from_rgb(r, g, b));
            let state = ["Vacant", "Low", "Medium", "High"][l.stage as usize];
            let cap = ["", "low", "medium", "high"][l.density as usize];
            label(
                &p,
                18.,
                oy + 53.,
                format!(
                    "{state}   ·   {cap} limit   ·   {:.0} × {:.0} m plot",
                    l.parcel.size.x, l.parcel.size.y
                ),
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
                18.,
                oy + 81.,
                occupied,
                format!("{} / {}", l.occupied, l.capacity()),
                PAPER,
            );
            row(
                &p,
                18.,
                oy + 103.,
                "Land value",
                percent(detail.value),
                PAPER,
            );
            label(
                &p,
                18.,
                oy + 123.,
                diagnostics::value_advice(detail),
                13.,
                SOFT,
            );
            row(
                &p,
                18.,
                oy + 149.,
                if detail.pollution > 0.32 {
                    "Pollution · High"
                } else {
                    "Pollution"
                },
                percent(detail.pollution),
                if detail.pollution > 0.32 { RED } else { PAPER },
            );
            row(
                &p,
                18.,
                oy + 171.,
                if detail.traffic > 1. {
                    "Road load · Over capacity"
                } else {
                    "Road load"
                },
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
            let gap = diagnostics::weakest_civic(detail);
            row(
                &p,
                18.,
                oy + 193.,
                "Civic avg.",
                format!(
                    "{}   ·   {} {}",
                    percent(detail.civic),
                    gap.name(),
                    percent(diagnostics::coverage(detail, gap))
                ),
                PAPER,
            );
            ui.interact(rect(14., oy + 182., 263., 22.), ui.scope_id().with("civic"), Sense::hover())
                .on_hover_text(format!("Civic coverage averages these four services.\nFire {}    Police {}    Health {}    Education {}\nParks {}  ·  Transit share {}",
                percent(detail.coverage[0]), percent(detail.coverage[1]), percent(detail.coverage[2]), percent(detail.coverage[3]), percent(detail.coverage[4]), percent(detail.transit)));
            for (k, value) in detail.supply.into_iter().enumerate() {
                let short = value < ADEQUATE;
                row(
                    &p,
                    18.,
                    oy + 215. + 22. * k as f32,
                    utility_label(k, short && detail.access),
                    match self.simulation.network_usage(i, k) {
                        Some((need, capacity)) => format!(
                            "{} / {}  ·  {}",
                            number(need),
                            number(capacity),
                            diagnostics::supply_percent(value)
                        ),
                        None => "No connection".into(),
                    },
                    if short { RED } else { GOOD },
                );
            }
            ui.interact(rect(14., oy + 204., 263., 66.), ui.scope_id().with("local-utility"), Sense::hover())
                .on_hover_text("Demand / capacity and the share supplied on this road network. Below 97% means a shortage. Link roads to share capacity between towns.");
            if let Some(id) = district {
                self.district_shortcut(ui, id, oy + 311.);
            }
            return Some((self.lot_hint(i), oy));
        } else if let Some(i) = self
            .city
            .sites
            .iter()
            .position(|s| s.parcel.contains(pt, 1.5))
        {
            let k = self.city.sites[i].kind;
            let height = if k.transit() { 231. } else { 190. };
            oy = base - height;
            let frame = rect(0., oy, 288., height);
            self.card(ui, frame);
            title_bar(&p, frame, oy + 41.);
            well(&p, rect(8., oy + 44., 272., 76.));
            label(&p, 18., oy + 27., k.name(), 18., PAPER);
            row(
                &p,
                18.,
                oy + 53.,
                "Upkeep",
                format!("{}/mo", money(self.city.council.upkeep(k))),
                GOOD,
            );
            row(
                &p,
                18.,
                oy + 78.,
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
                18.,
                oy + 103.,
                if k.capacity().is_some() {
                    "Capacity"
                } else {
                    "Reach"
                },
                k.utility()
                    .map(|u| format!("{} units", number(self.city.council.yield_for(k)[u])))
                    .unwrap_or_else(|| format!("{} m", k.radius())),
                PAPER,
            );
            if k.transit() {
                self.inspect_stop(ui, i, oy);
            } else {
                let load = self.simulation.civic.loads[i];
                if load.capacity > 0 {
                    row(
                        &p,
                        18.,
                        oy + 134.,
                        "Residents",
                        format!(
                            "{} / {}",
                            number(load.people.round() as u32),
                            number(load.capacity)
                        ),
                        if load.people > load.capacity as f32 {
                            RED
                        } else {
                            GOOD
                        },
                    );
                } else if k.visitors() > 0 {
                    row(
                        &p,
                        18.,
                        oy + 134.,
                        "Visitors / month",
                        number(if self.simulation.network.site_active(i) {
                            self.city.council.visitors(k)
                        } else {
                            0
                        }),
                        PAPER,
                    );
                } else if k == Service::Incinerator {
                    row(
                        &p,
                        18.,
                        oy + 134.,
                        "Extra electricity",
                        number(self.city.council.yield_for(k)[0]),
                        PAPER,
                    );
                } else {
                    row(
                        &p,
                        18.,
                        oy + 134.,
                        "Department budget",
                        format!("{}%", self.city.council.funding_for(k)),
                        PAPER,
                    );
                }
            }
            if button(
                ui,
                rect(12., base - 38., 264., 31.),
                &format!("Move building   ·   {}", money(k.removal())),
                false,
                GOLD,
            ) {
                self.start_move(i);
            }
            if self.overlay.provider(k) {
                let load = self.simulation.civic.loads[i];
                let note = if self.simulation.network.sites[i].is_none() {
                    "Restore road access to resume service".to_string()
                } else if load.capacity > 0 {
                    if load.people > load.capacity as f32 {
                        "Over capacity   ·   Increase funding or build nearby".to_string()
                    } else {
                        format!(
                            "Capacity for {} more residents on connected roads",
                            number(load.capacity - load.people.ceil() as u32)
                        )
                    }
                } else {
                    k.purpose().to_string()
                };
                return Some((note, oy));
            }
        } else if let Some((k, _)) = self.city.roads.closest(pt, 14.) {
            return Some(self.inspect_road(ui, pt, k));
        } else {
            return None;
        }
        let place = format!(
            "Elevation {:.1} m     •     E {:.0}   N {:.0}",
            self.land.height(pt),
            pt.x,
            -pt.y
        );
        Some((place, oy))
    }

    fn inspect_road(&mut self, ui: &mut Ui, pt: Vec2, k: usize) -> (String, f32) {
        let p = ui.painter().clone();
        let base = self.left_base(ui);
        use crate::road::interchange::Part;
        let section = self.city.roads.section(k);
        let peak = self.busiest_segment(k);
        let load = self.simulation.network.load[peak];
        let tracing = self.tools.trace.is_some();
        let trade = self.simulation.region.load.get(peak).copied().unwrap_or(0.);
        let height = if tracing {
            280.
        } else if trade > 0. {
            175.
        } else {
            150.
        };
        let oy = base - height;
        let frame = rect(0., oy, 288., height);
        self.card(ui, frame);
        title_bar(&p, frame, oy + 41.);
        well(&p, rect(8., oy + 45., 272., height - 91.));
        let roads = &self.city.roads;
        let edge = roads.edges[k];
        let title = match edge.part() {
            Some(Part::Main(design)) => format!("{}  ·  Highway", design.name()),
            Some(Part::Lower) => format!("Underpass  ·  {}", edge.kind.name()),
            Some(Part::Arm) => format!("{} approach", edge.kind.name()),
            Some(Part::Ramp) => "Highway ramp".into(),
            None => edge.kind.name().into(),
        };
        let length: f32 = roads.edges[section]
            .iter()
            .map(|&e| {
                let [a, b] = roads.ends(e);
                a.distance(b)
            })
            .sum();
        label(&p, 18., oy + 27., &title, 18., PAPER);
        row(&p, 18., oy + 58., "Length", format!("{length:.0} m"), PAPER);

        row(
            &p,
            18.,
            oy + 85.,
            "Peak traffic",
            percent(load),
            if load > 1. { RED } else { GOOD },
        );
        const BLUE: Color = Color::from_rgb(117, 189, 250);
        let button_y = base - 38.;
        if let Some(q) = &self.tools.trace {
            let trips = &q.trips;
            let volume = load * trips.capacity;
            let count = |n: f32| number(n.round() as u32);
            row(
                &p,
                18.,
                oy + 110.,
                "Peak vehicles / h",
                format!("{} / {}", count(volume), count(trips.capacity)),
                PAPER,
            );
            let mut start = 18.;
            for (n, color) in [
                (trips.commute, GOOD),
                (trips.local, GOLD),
                (trips.trade, BLUE),
            ] {
                let len = 252. * n / volume.max(0.01);
                if len > 0. {
                    tile(&p, rect(start, oy + 129., len, 6.), color);
                }
                start += len;
            }
            row(&p, 18., oy + 153., "Commuters", count(trips.commute), GOOD);
            row(
                &p,
                18.,
                oy + 177.,
                "Local traffic and buses",
                count(trips.local),
                GOLD,
            );
            row(
                &p,
                18.,
                oy + 201.,
                "Regional trade",
                count(trips.trade),
                BLUE,
            );
            let suggestion = if volume < 0.5 {
                "No trips use this road yet"
            } else if trips.trade > trips.commute.max(trips.local) {
                "Trade dominates   ·   Add a link to another regional gate"
            } else if trips.local > trips.commute {
                "Local traffic dominates   ·   Give busy frontages another street"
            } else if load > 0.8 {
                "Commutes dominate   ·   Add a parallel route or connect green to blue by transit"
            } else {
                "Trips connect green homes to blue employment areas"
            };
            let frame = trips.commute >= 0.5;
            if frame
                && button(
                    ui,
                    rect(12., button_y, 124., 31.),
                    "Frame trips",
                    false,
                    GOLD,
                )
            {
                self.frame_trips();
            }
            if button(
                ui,
                rect(
                    if frame { 142. } else { 12. },
                    button_y,
                    if frame { 134. } else { 264. },
                    31.,
                ),
                "Back to traffic",
                true,
                GOLD,
            ) {
                self.tools.trace = None;
                self.uploaded = None;
            }
            return (suggestion.into(), oy);
        }
        if trade > 0. {
            row(
                &p,
                18.,
                oy + 110.,
                "From trade",
                format!("{} of capacity", percent(trade)),
                AMBER,
            );
        }
        if button(
            ui,
            rect(12., button_y, 264., 31.),
            "Trace commutes",
            false,
            GOLD,
        ) {
            self.tools.pane = Pane::None;
            self.trace_trips(pt, peak);
        }
        (
            "Trace commutes to see which trips fill this road".into(),
            oy,
        )
    }

    fn maps(&mut self, ui: &mut Ui, x: f32, y: f32) {
        for (i, layer) in LAYERS.into_iter().enumerate() {
            let r = rect(
                x + 14. + (i % 2) as f32 * 133.,
                y + 49. + (i / 2) as f32 * 31.,
                128.,
                28.,
            );
            if button(ui, r, layer.name(), self.overlay == layer, GOLD) {
                self.overlay = layer;
                self.tools.guide = None;
                // Compare the same lot across layers while disarming construction.
                let selected = self.tools.selected;
                self.tools.choose(Tool::Inspect);
                self.tools.selected = selected;
            }
        }
        self.legend(ui.painter(), x + 18., y + 431.);
    }

    fn finance(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        if button_response(ui, rect(x + 163., y + 10., 74., 30.), "Trends", false, GOLD)
            .on_hover_text("View the last 24 closed months   ·   Y")
            .clicked()
        {
            self.toggle_pane(Pane::Trends);
            return;
        }
        for (i, z) in [Zone::Housing, Zone::Commerce, Zone::Industry, Zone::Office]
            .into_iter()
            .enumerate()
        {
            let at = y + 62. + i as f32 * 39.;
            label(&p, x + 18., at, z.name(), 14., zone_color(z));
            ui.interact(rect(x+14.,at-15.,125.,30.),ui.scope_id().with(("rate",i)),Sense::hover())
                .on_hover_text("Base rate for all three wealth groups. Open Council to adjust them separately. Industry includes farms.");
            let old = self.city.base_rate(i);
            let rate = self.city.base_rate_mut(i);
            if button(ui, rect(x + 145., at - 15., 32., 30.), "−", false, GOLD) {
                *rate = old.saturating_sub(1);
            }
            if button(ui, rect(x + 242., at - 15., 32., 30.), "+", false, GOLD) {
                *rate = (old + 1).min(crate::council::TOP_RATE);
            }
            text(
                &p,
                pos2(x + 210., at),
                Align2::CENTER_CENTER,
                format!("{rate}%"),
                15.,
                if *rate > 9 { AMBER } else { PAPER },
            );
            if *rate != old {
                self.simulation.refresh(&self.city);
                self.uploaded = None;
            }
        }
        label(
            &p,
            x + 18.,
            y + 203.,
            "Rates over 9% can reduce occupancy.",
            13.,
            SOFT,
        );
        let bill = self.simulation.stats.ledger;
        let net = bill.net();
        for (i, (key, value, help)) in [
            (
                "Tax revenue",
                bill.taxes(),
                "All sectors and wealth groups. Open Council for each rate.".to_owned(),
            ),
            (
                "Visitor revenue",
                bill.tourism,
                "Shops serve at most two visitors per job.".to_owned(),
            ),
            (
                "Regional trade",
                bill.trade.net(),
                format!(
                    "Exports {}    ·    Imports and fees {}",
                    money(bill.trade.sales),
                    money(-bill.trade.costs)
                ),
            ),
            (
                "Road maintenance",
                -bill.roads,
                "Shorter routes cost less to maintain.".to_owned(),
            ),
            (
                "Facilities & transit",
                -bill.facilities,
                format!(
                    "Buildings and stops {}    ·    Line operations {}",
                    money(bill.facilities - self.simulation.network.lines.cost()),
                    money(self.simulation.network.lines.cost())
                ),
            ),
            (
                "City operations",
                -bill.operations,
                "Staff, utilities and road congestion contribute to these costs.".to_owned(),
            ),
            (
                "Programs & policies",
                -bill.programs - bill.policies,
                format!(
                    "Districts {}    ·    Council {}",
                    money(bill.programs),
                    money(bill.policies)
                ),
            ),
            (
                "Loan payments",
                -bill.debt,
                "See Loans in the council book to check terms or pay early.".to_owned(),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let at = y + 237. + i as f32 * 21.5;
            row(
                &p,
                x + 18.,
                at,
                key,
                money(value),
                if value > 0 {
                    GOOD
                } else if value == 0 {
                    SOFT
                } else {
                    PAPER
                },
            );
            ui.interact(
                rect(x + 13., at - 10., 263., 20.),
                ui.scope_id().with(("bill", i)),
                Sense::hover(),
            )
            .on_hover_text(help);
        }
        let status = match net.cmp(&0) {
            std::cmp::Ordering::Less => "Projected deficit",
            std::cmp::Ordering::Greater => "Projected surplus",
            std::cmp::Ordering::Equal => "Balanced budget",
        };
        tile(&p, rect(x + 8., y + 404., 274., 30.), LINE);
        label(&p, x + 18., y + 419., status, 15., PAPER);
        text(
            &p,
            pos2(x + 270., y + 419.),
            Align2::RIGHT_CENTER,
            money(net),
            16.,
            if net < 0 { RED } else { GOOD },
        );
        row(
            &p,
            x + 18.,
            y + 451.,
            "Last month’s balance",
            self.city
                .months
                .last()
                .map_or_else(|| "—".into(), |month| money(month.net())),
            PAPER,
        );
        let months = self.city.cash.max(0) / (-net).max(1);
        let forecast = if net >= 0 {
            "Estimate at current occupancy".into()
        } else if months == 0 {
            "Less than one month of cash left".into()
        } else if months == 1 {
            "One month of cash at this rate".into()
        } else {
            format!("{months} months of cash at this rate")
        };
        label(
            &p,
            x + 18.,
            y + 473.,
            forecast,
            13.,
            if net < 0 && months < 6 { RED } else { SOFT },
        );
        let progress = (self.city.tick % MONTH) as f32 / MONTH as f32;
        gauge(&p, rect(x + 18., y + 485., 254., 4.), progress, GOLD);
        ui.interact(
            rect(x + 14., y + 478., 260., 17.),
            ui.scope_id().with("month"),
            Sense::hover(),
        )
        .on_hover_text(format!(
            "Month {}   ·   {} complete\nThe treasury settles at the end of the month.",
            1 + self.city.tick / MONTH,
            percent(progress)
        ));
        if button(
            ui,
            rect(x + 14., y + 510., 128., 37.),
            "Council   C",
            false,
            GOLD,
        ) {
            self.open_meeting(meeting::Page::Taxes);
        }
        if button(
            ui,
            rect(x + 147., y + 510., 128., 37.),
            "Advisor   U",
            net < 0,
            GOLD,
        ) {
            self.open_meeting(meeting::Page::Advisor);
        }
    }

    fn guide(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        label(&p, x + 18., y + 60., "CONTROLS", 11.5, GOLD);
        for (i, (what, keys)) in [
            ("Move", "W A S D, arrows"),
            ("Drag the map", "Middle mouse"),
            ("Turn and tilt", "Right mouse, Q E"),
            ("Zoom", "Wheel, + and −"),
            ("Frame the city", "Home"),
            ("City angle, turn", "X, Shift + X"),
            ("Cancel, put tool away", "Right click, Esc"),
            ("Pause, speed", "Space, 1 2 3"),
            ("Roads, zones, bulldoze", "R, Z, B"),
            ("Undo", "Ctrl + Z"),
            ("Snap to the grid", "G, hold Shift"),
            ("Info views, budget", "V, F"),
            ("Council, advisor", "C, U"),
        ]
        .into_iter()
        .enumerate()
        {
            row(&p, x + 18., y + 80. + i as f32 * 17.7, what, keys, PAPER);
        }
        label(&p, x + 18., y + 324., "GETTING STARTED", 11.5, GOLD);
        let on = self.tutorial.active();
        let name = if on {
            "Leave the tutorial"
        } else {
            "Start the tutorial"
        };
        if button(ui, rect(x + 16., y + 338., 258., 40.), name, !on, GOLD) {
            if on {
                self.end_tutorial();
            } else {
                self.begin_tutorial();
            }
        }
        if button(
            ui,
            rect(x + 16., y + 384., 258., 40.),
            "Visit a sample city",
            false,
            GOLD,
        ) {
            self.new_map();
            if let Some(draft) = &mut self.slots.draft {
                draft.start = crate::play::Start::Crossroads;
            }
        }
    }

    fn overview(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        let s = &self.simulation.stats;
        for (i, (name, value)) in [
            ("Residents", number(s.population())),
            ("Jobs", number(s.jobs())),
            (
                "Built plots",
                format!(
                    "{} of {}",
                    number(s.developed as u32),
                    number(self.city.lots.len() as u32)
                ),
            ),
            ("Average traffic", percent(s.average_traffic)),
        ]
        .into_iter()
        .enumerate()
        {
            row(&p, x + 18., y + 60. + i as f32 * 23., name, value, PAPER);
        }
        label(&p, x + 18., y + 157., "UTILITIES", 11.5, GOLD);
        text(
            &p,
            pos2(x + 270., y + 157.),
            Align2::RIGHT_CENTER,
            "USED  /  AVAILABLE",
            11.5,
            SOFT,
        );
        for i in 0..3 {
            row(
                &p,
                x + 18.,
                y + 177. + i as f32 * 20.,
                utility_label(i, s.unmet[i] > 0),
                format!(
                    "{} / {}",
                    number(s.supply.demand_units(i)),
                    number(s.supply.capacity[i] as u32)
                ),
                if s.unmet[i] > 0 { AMBER } else { GOOD },
            );
        }
        ui.interact(rect(x + 14., y + 148., 262., 80.), ui.scope_id().with("regional-utility"), Sense::hover())
            .on_hover_text("Low means some plots are short. Separate road networks cannot share capacity. Select a plot to check its network.");
        label(&p, x + 18., y + 246., "RUN THE CITY", 11.5, GOLD);
        if button(
            ui,
            rect(x + 130., y + 10., 106., 29.),
            "Advisor   U",
            false,
            GOLD,
        ) {
            self.open_meeting(meeting::Page::Advisor);
            return;
        }
        for (i, (pane, hint)) in [
            (
                Pane::Districts,
                "Name neighbourhoods and give them their own rules.   ·   P",
            ),
            (
                Pane::Region,
                "Buy and sell power, water and goods across the border.   ·   J",
            ),
            (
                Pane::Transit,
                "Plan bus and metro lines between your stops.   ·   T",
            ),
            (
                Pane::Climate,
                "Seasons, the forecast, and how they change the view.   ·   K",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let name = dock::OFFICES[i];
            let r = dock::office(pos2(x, y), i);
            let clicked = tab(ui, r, name, icons::OFFICES[i], false);
            ui.interact(r, ui.scope_id().with((name, "tip")), Sense::hover())
                .on_hover_text(hint);
            if clicked {
                self.toggle_pane(pane);
                return;
            }
        }
        label(&p, x + 18., y + 408., "Views", 13., SOFT);
        for (i, label) in ["F6", "F7", "F8"].iter().enumerate() {
            let pinned = self.views[i].is_some();
            let command = if pinned { "Go" } else { "Save" };
            let help = if pinned {
                "Return to this view. Shift to replace it, Ctrl or Cmd to clear it."
            } else {
                "Remember where the camera is now. The city save keeps it."
            };
            let active = self.views[i] == Some(self.camera)
                && self.deck_pins[i] == self.deck_contact.and_then(crate::camera::Contact::saved);
            if button_response(
                ui,
                rect(x + 62. + 71. * i as f32, y + 393., 68., 30.),
                &format!("{command}  {label}"),
                active,
                GOLD,
            )
            .on_hover_text(help)
            .clicked()
            {
                let modifiers = ui.input(|input| input.modifiers);
                self.pin_view(i, modifiers.shift, modifiers.command || modifiers.ctrl);
            }
        }
        if button_response(
            ui,
            rect(x + 16., y + 429., 127., 33.),
            "City angle   X",
            false,
            GOLD,
        )
        .on_hover_text("Line up the city, then turn 90° with each click. Hold Shift to turn back.")
        .clicked()
        {
            let reverse = ui.input(|input| input.modifiers.shift);
            self.jump_to_view(self.camera.city_view(reverse));
        }
        if button_response(
            ui,
            rect(x + 147., y + 429., 127., 33.),
            "4K photo",
            false,
            GOLD,
        )
        .on_hover_text(
            "Save a 3840 × 2160 PNG without menus or info views.   ·   Ctrl or Cmd + F10",
        )
        .clicked()
        {
            self.request_photo(crate::render::Shot::City4K);
        }
    }

    /// Visit the worst affected area first, then the next one on each click.
    pub(super) fn locate_problem(&mut self, layer: Layer, disconnected: bool) {
        let Some(issue) = self.next_stop(alert_kinds(layer, disconnected)) else {
            self.tools.choose(Tool::Inspect);
            return;
        };
        self.goal.focus = issue.at;
        self.goal.pitch = 1.13;
        self.goal.distance = if layer == Layer::Traffic { 440. } else { 760. };
        self.show_problem(issue.kind, issue.place);
    }

    fn alerts(&mut self, ui: &mut Ui) {
        if self.tutorial.active() {
            return;
        }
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
                "Click here, then drag out 5 × 8 blocks.",
                Tool::Road(RoadKind::Street),
            ))
        } else if empty && s.supply.capacity[0] == 0. {
            Some((
                "Connect power",
                "Place a plant on an outer street.",
                Tool::Place(Service::Power),
            ))
        } else if empty && s.supply.capacity[1] == 0. {
            Some((
                "Bring in water",
                "Use the same connected streets.",
                Tool::Place(Service::Water),
            ))
        } else if empty && s.supply.capacity[2] == 0. {
            Some((
                "Collect waste",
                "Place recycling away from homes.",
                Tool::Place(Service::Waste),
            ))
        } else if s.population() == 0 && !self.city.lots.iter().any(|l| l.zone == Zone::Housing) {
            Some((
                "Zone your first homes",
                "Click blocks to fill them with homes.",
                Tool::Zone(Zone::Housing),
            ))
        } else if s.population() < 1500
            && s.jobs() == 0
            && !self.city.lots.iter().any(|l| l.zone != Zone::Housing)
            && s.unmet == [0; 3]
        {
            Some((
                "Create local jobs",
                "Zone shops along a street.",
                Tool::Zone(Zone::Commerce),
            ))
        } else {
            None
        };
        if let Some((title, hint, _)) = next {
            // A career opens with these steps, so say how many are left.
            let step = match title {
                "Found a settlement" => 1,
                "Connect power" => 2,
                "Bring in water" => 3,
                "Collect waste" => 4,
                "Zone your first homes" => 5,
                "Create local jobs" => 6,
                _ => 0,
            };
            let title = if step > 0 && self.city.progress.is_some() {
                format!("{title}  ·  {step} of 6")
            } else {
                title.to_owned()
            };
            list.push((title, hint, Layer::None, GOLD));
        }
        for (i, layer) in [Layer::Power, Layer::Water, Layer::Waste]
            .into_iter()
            .enumerate()
        {
            let count = s.unmet[i].saturating_sub(s.disconnected);
            if count > 0 {
                list.push((
                    format!("{} shortage  ·  {}", layer.name(), counted(count, "plot")),
                    [
                        "Find where to connect a plant.",
                        "Find where to add a water tower.",
                        "Find where to add recycling.",
                    ][i],
                    layer,
                    RED,
                ));
            }
        }
        let missing_link = (s.disconnected > 0).then_some(list.len());
        if s.disconnected > 0 {
            list.push((
                format!("{} without road access", counted(s.disconnected, "plot")),
                "Restore the missing connection.",
                Layer::Traffic,
                RED,
            ));
        }
        if s.peak_traffic > 1. {
            list.push((
                format!("Congestion  ·  {} peak", percent(s.peak_traffic)),
                "Find the busiest road.",
                Layer::Traffic,
                AMBER,
            ));
        }
        let transit = self.line_alert().map(|(id, title, hint, tint)| {
            list.push((title, hint, Layer::Transit, tint));
            id
        });
        if s.polluted_homes > 0 {
            list.push((
                format!("{} near pollution", counted(s.polluted_homes, "home")),
                "Check industry, power and waste.",
                Layer::Pollution,
                AMBER,
            ));
        }
        if s.ledger.net() < 0 && !empty {
            list.push((
                format!("Monthly deficit  ·  {}", money(-s.ledger.net())),
                if s.ledger.revenue() == 0 && s.jobs() == 0 && s.population() == 0 {
                    "Taxes start as homes and jobs fill."
                } else if self.city.cash < -s.ledger.net() {
                    "Cash low. See options to save."
                } else {
                    "Compare savings with the advisor."
                },
                Layer::None,
                RED,
            ));
        }
        if s.underserved > problems::UNDERSERVED {
            list.push((
                format!("{} need services", counted(s.underserved, "home")),
                "Find the weakest civic service.",
                Layer::School,
                AMBER,
            ));
        }
        if !empty && list.is_empty() && s.population() == 0 {
            list.push((
                "Waiting for residents".into(),
                "Zone homes and run the clock.",
                Layer::Zoning,
                GOLD,
            ));
        }
        if list.is_empty() {
            return;
        }
        let p = ui.painter().clone();
        let explore = empty
            && self.city.roads.edges.is_empty()
            && self.tools.pane == Pane::None
            && self.overlay == Layer::None
            && !self.survey.expanded
            && self.tools.drag.is_none()
            && self.tools.stroke == Mode::Line
            && list.len() == 1
            && matches!(
                self.tools.current,
                Tool::Road(RoadKind::Street) | Tool::Inspect
            );
        let pages = list.len().div_ceil(3);
        self.tools.alerts_page = self.tools.alerts_page.min(pages.saturating_sub(1));
        let first = self.tools.alerts_page * 3;
        let shown = (list.len() - first).min(3);
        // One advisor in the corner holds every alert as a row.
        let foot = dock::advice(shown + usize::from(explore) - 1).bottom();
        let frame = rect(0., 0., dock::ADVISOR, foot + 5.);
        self.card(ui, frame);
        title_bar(&p, frame, 31.);
        let heading = if next.is_some() {
            "Next step"
        } else {
            "City alerts"
        };
        label(&p, 18., 18., heading, 14.5, PAPER);
        if button(ui, rect(113., 5., 94., 24.), "Advisor   U", false, GOLD) {
            self.open_meeting(meeting::Page::Advisor);
            return;
        }
        if pages > 1 {
            let title = format!("{} / {pages}   ›", self.tools.alerts_page + 1);
            if button(
                ui,
                rect(frame.right() - 74., 6., 68., 23.),
                &title,
                false,
                GOLD,
            ) {
                self.tools.alerts_page = (self.tools.alerts_page + 1) % pages;
            }
        }
        if explore {
            let r = dock::advice(1);
            if button(ui, r, "Explore six sample cities    ›", false, GOLD) {
                self.new_map();
                if let Some(draft) = &mut self.slots.draft {
                    draft.start = crate::play::Start::Crossroads;
                }
                return;
            }
        }
        for (i, (title, help, layer, color)) in list.into_iter().skip(first).take(3).enumerate() {
            let r = dock::advice(i);
            let y = r.top() - 3.;
            let res = ui.interact(r, ui.scope_id().with(("alert", i)), Sense::click());
            plate(&p, r, if res.hovered() { HOVER } else { FACE }, false);
            // The tile carries the colour. Urgent problems also get a mark.
            let key = rect(r.left() + 5., r.top() + 5., 22., r.height() - 10.);
            tile(&p, key, color);
            let mark = if color == GOLD { "›" } else { "!" };
            text(&p, key.center(), Align2::CENTER_CENTER, mark, 19., INK);
            label(&p, 39., y + 18., title, 15., color);
            let status = (self.tools.problem.is_some()
                && !matches!(layer, Layer::None | Layer::Zoning | Layer::Transit))
            .then(|| self.tour_status(alert_kinds(layer, missing_link == Some(first + i))))
            .flatten();
            label(
                &p,
                39.,
                y + 38.,
                status.as_deref().unwrap_or(help),
                13.5,
                PAPER,
            );
            let tip = pos2(r.right() - 11., r.center().y);
            for dy in [-4., 4.] {
                p.line_segment(
                    [tip - vec2(4., dy), tip],
                    Stroke::new(1.6, if res.hovered() { PAPER } else { SOFT }),
                );
            }
            show_focus(&p, r, &res);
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
                        self.tools.density = if self.city.density_lock(2).is_some() {
                            1
                        } else {
                            2
                        };
                    }
                    self.overlay = Layer::None;
                    self.tools.pane = Pane::None;
                    self.tools.choose(tool);
                } else if layer == Layer::Transit
                    && let Some(id) = transit
                {
                    self.focus_line_alert(ui, id);
                } else if layer == Layer::None {
                    self.open_meeting(meeting::Page::Advisor);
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
        let home = self.in_home();
        let noun = if home { "game" } else { "city" };
        let (title, note, action) = match change {
            Replacement::Overwrite { leave, .. } => (
                format!("Replace the {noun} in slot {}?", self.slots.current),
                "Its current save will become the backup. Cancel to choose another slot.",
                if *leave {
                    "Replace and quit"
                } else {
                    "Replace save"
                },
            ),
            #[cfg(feature = "households")]
            Replacement::Import(_) => (
                "Play a copy of this city?".to_owned(),
                "Save your game first to keep it. The original city file will stay untouched.",
                "Discard and load",
            ),
            Replacement::NewMap => (
                "Start a new city?".to_owned(),
                "Cancel and save first to keep your current city.",
                "Discard and start",
            ),
            Replacement::Load { autosave: true, .. } => (
                "Load the autosave?".to_owned(),
                "Cancel and save first to keep your current progress.",
                "Discard and load",
            ),
            Replacement::Load { previous, .. } => (
                format!(
                    "Load {} from slot {}?",
                    if *previous { "backup" } else { noun },
                    self.slots.current
                ),
                "Cancel and save in another slot to keep your current progress.",
                "Discard and load",
            ),
        };
        self.tools.blocks.push(screen);
        let p = ui.painter().clone();
        veil(&p, screen);
        let card = Rect::from_center_size(screen.center(), vec2(520., 196.));
        panel(&p, card);
        title_bar(&p, card, card.top() + 47.);
        well(&p, rect(card.left() + 14., card.top() + 53., 492., 70.));
        let (x, y) = (card.left() + 24., card.top() + 27.);
        label(&p, x, y, title, 22., PAPER);
        label(
            &p,
            x,
            y + 37.,
            if home {
                format!(
                    "Current household    ·    {}    ·    {:02}:{:02}",
                    self.date(),
                    self.hour as u32,
                    (self.hour * 60.) as u32 % 60
                )
            } else {
                format!(
                    "Current city    ·    {} residents    ·    Month {}",
                    number(self.simulation.stats.population()),
                    1 + self.city.tick / MONTH
                )
            },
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
        if button(ui, rect(x, y + 108., 190., 40.), "Cancel", true, GOLD) {
            self.cancel_replacement();
        } else if button(ui, rect(x + 251., y + 108., 221., 40.), action, false, RED) {
            self.confirm_replacement();
        }
    }
    pub(super) fn close_dialog(&mut self, ui: &mut Ui, screen: Rect) {
        use crate::save::ExitState;
        #[cfg(feature = "households")]
        if self.editing_household() {
            self.close_household_draft(ui, screen);
            return;
        }
        self.tools.blocks.push(screen);
        let p = ui.painter().clone();
        veil(&p, screen);
        let card = Rect::from_center_size(screen.center(), vec2(514., 210.));
        panel(&p, card);
        title_bar(&p, card, card.top() + 48.);
        well(&p, rect(card.left() + 14., card.top() + 54., 486., 84.));
        let (x, y) = (card.left() + 22., card.top() + 24.);
        label(&p, x, y + 3., "Save changes before leaving?", 22., PAPER);
        label(
            &p,
            x,
            y + 43.,
            format!(
                "{} residents   ·   {} developed plots   ·   Seed {}",
                number(self.simulation.stats.population()),
                number(self.simulation.stats.developed as u32),
                self.land.seed
            ),
            14.,
            SOFT,
        );
        line(&p, pos2(x, y + 58.), pos2(x + 470., y + 58.), LINE);
        let slot = format!("Slot {}  ›", self.slots.current);
        if button(ui, rect(x, y + 74., 82., 30.), &slot, false, GOLD) {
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
            GOLD,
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
            GOLD,
        ) {
            self.save_and_leave();
        }
    }
}
