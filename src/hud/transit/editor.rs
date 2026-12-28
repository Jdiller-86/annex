use super::*;
use crate::transit::{MAX_STOPS, NAME_LIMIT};

impl LineEditor {
    pub(super) fn start(&mut self, game: &mut Game, mode: Mode) {
        if game.city.transit_lines.len() >= MAX_LINES {
            game.tell("32 lines planned. Remove one to add more.");
            return;
        }
        let lines = &game.city.transit_lines;
        let name = (1..)
            .map(|i| format!("{} {i}", mode.name()))
            .find(|name| !lines.iter().any(|l| l.name == *name))
            .unwrap();
        let first = if mode == Mode::Bus { 0 } else { 2 };
        let color = (0..COLORS.len())
            .map(|i| (i + first) % COLORS.len())
            .find(|&i| !lines.iter().any(|l| l.color as usize == i))
            .unwrap_or(lines.len() % COLORS.len()) as u8;
        self.selected = None;
        self.stop = 0;
        self.confirm = false;
        self.draft = Some(Draft {
            line: Line {
                name,
                mode,
                color,
                level: Level::Regular,
                stops: Vec::new(),
            },
            path: Err("Choose 2 to 32 stops"),
        });
    }

    pub(super) fn add_stop(&mut self, game: &mut Game, i: usize) {
        let Some(d) = &mut self.draft else { return };
        // A red stop already on a cut route must remain selectable for Drop.
        if let Some(index) = d.line.stops.iter().position(|&stop| stop == i) {
            self.stop = index;
            return;
        }
        let net = &game.simulation.network;
        if net.sites[i].is_none() {
            game.tell("Restore road access at this stop first");
            return;
        }
        if d.line.stops.len() >= MAX_STOPS {
            game.tell("This line already has 32 stops");
            return;
        }
        if d.line.mode.service() != game.city.sites[i].kind {
            game.tell("Choose a stop of the same kind");
            return;
        }
        d.line.stops.push(i);
        let path = net.line_path(&game.city, &d.line);
        if let Err(reason) = path
            && d.line.stops.len() > 1
        {
            d.line.stops.pop();
            game.tell(reason);
            return;
        }
        d.path = path;
        self.stop = d.line.stops.len() - 1;
    }

    pub(super) fn detail(&mut self, game: &mut Game, ui: &mut Ui, x: f32, y: f32, id: usize) {
        let p = ui.painter().clone();
        let line = &game.city.transit_lines[id];
        let run = &game.simulation.network.lines.runs[id];
        let tint = color(line);
        badge(&p, pos2(x + 13., y + 111.), line.mode, tint);
        name(&p, rect(x + 36., y + 87., 204., 25.), &line.name, 18.);
        ui.interact(
            rect(x + 36., y + 87., 204., 25.),
            ui.scope_id().with("line-name"),
            Sense::hover(),
        )
        .on_hover_text(&line.name);
        let dist = run
            .path
            .as_ref()
            .map_or_else(|_| "No path".into(), |path| length(path.length()));
        label(
            &p,
            x + 36.,
            y + 123.,
            format!(
                "{}   ·   {} stops   ·   {dist}",
                line.level.label(),
                line.stops.len()
            ),
            13.,
            SOFT,
        );
        let fit = button(
            ui,
            rect(x + 245., y + 94., 67., 32.),
            "Fit line",
            false,
            GOLD,
        );
        let peak = run.loads.iter().flatten().copied().fold(0., f32::max);
        let capacity = line.capacity().max(1.);
        let load = (peak / capacity).min(1.);
        let crowd = if run.left >= 0.5 { AMBER } else { GOOD };
        metrics(
            &p,
            x,
            y + 143.,
            [
                ("PEAK RIDERS", number(run.riders.round() as u32), GOOD),
                ("MAX LOAD", percent(load), crowd),
                ("COST / MO", money(run.cost), PAPER),
            ],
        );
        ui.interact(rect(x, y + 143., 312., 54.), ui.scope_id().with("line-usage"), Sense::hover())
            .on_hover_text(format!("Boardings in the peak hour\nBusiest direction    {} of {} places\nOperating costs exclude stop upkeep.", number(peak.round() as u32), number(line.capacity() as u32)));
        let coverage = if run.cost == 0 {
            format!(
                "Reserved stops   ·   {} upkeep each / mo",
                money(line.mode.service().upkeep())
            )
        } else {
            format!(
                "{} residents   ·   {} jobs within {} m",
                number(run.residents),
                number(run.jobs),
                line.mode.service().radius()
            )
        };
        well(&p, rect(x - 8., y + 201., 328., 71.));
        well(&p, rect(x - 8., y + 311., 328., 50.));
        name(&p, rect(x, y + 204., 312., 22.), &coverage, 14.);
        let (advice, fg) = match &run.path {
            Err(reason) => (reason.to_string(), RED),
            _ if run.cost == 0 => ("Paused   ·   Edit to restart service".into(), AMBER),
            _ if run.left >= 0.5 => (
                format!(
                    "{} unable to board   ·   {}",
                    number(run.left.round() as u32),
                    if line.level == Level::Frequent {
                        "Add another line"
                    } else {
                        "Run more often"
                    }
                ),
                AMBER,
            ),
            _ if run.riders < 0.5 => ("Connect homes and jobs at different stops".into(), AMBER),
            _ => ("Service running in both directions".into(), GOOD),
        };
        label(&p, x, y + 237., advice, 14., fg);
        // Section loads show where demand peaks. Lengths here are schematic;
        // the numbered stops on the map show the actual geography.
        let step = 292. / run.loads.len() as f32;
        let section = |ui: &mut Ui, i: usize| {
            let i = i.min(run.loads.len() - 1);
            let [outbound, inbound] = run.loads[i];
            let (a, b) = (i + 1, i + 2);
            let values = format!(
                "Stop {a} to {b}    {} / hr\nStop {b} to {a}    {} / hr\n{} places / hr each way",
                number(outbound.round() as u32),
                number(inbound.round() as u32),
                number(capacity as u32)
            );
            ui.label(egui::RichText::new(values).size(14.).color(PAPER));
        };
        for (i, loads) in run.loads.iter().enumerate() {
            let a = x + 10. + step * i as f32;
            let usage = loads[0].max(loads[1]) / capacity;
            let color = if usage >= 0.97 { AMBER } else { tint };
            gauge(&p, rect(a, y + 257., step, 5.), usage, color);
            if step > 24. && run.cost > 0 {
                ui.interact(
                    rect(a + 10., y + 251., step - 20., 17.),
                    ui.scope_id().with(("section", i)),
                    Sense::hover(),
                )
                .on_hover_ui(|ui| section(ui, i));
            }
        }
        for (i, call) in run.calls.iter().enumerate() {
            let at = pos2(x + 10. + step * i as f32, y + 259.5);
            let hit = ui.interact(
                Rect::from_center_size(at, vec2(step.min(23.), 22.)),
                ui.scope_id().with(("call", i)),
                Sense::click(),
            );
            if hit.clicked() {
                self.stop = i;
            }
            let selected = self.stop == i;
            p.circle(
                at,
                if selected { 6. } else { 3.5 },
                if selected { tint } else { PAPER },
                Stroke::new(1.5, INK),
            );
            show_focus(&p, hit.rect, &hit);
            hit.on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_ui(|ui| {
                    ui.label(format!(
                        "Stop {}   ·   {} board   ·   {} exit",
                        i + 1,
                        number(call.board.round() as u32),
                        number(call.alight.round() as u32)
                    ));
                    if step <= 24. && run.cost > 0 {
                        section(ui, i);
                    }
                });
        }
        let count = line.stops.len();
        if arrow(ui, rect(x, y + 277., 33., 29.), false, "Previous stop") {
            self.stop = (self.stop + count - 1) % count;
        }
        if arrow(ui, rect(x + 143., y + 277., 33., 29.), true, "Next stop") {
            self.stop = (self.stop + 1) % count;
        }
        // The gaps between dots disappear on long routes. The selected stop
        // always offers a full-size hover target, including at the terminus.
        if run.cost > 0 {
            ui.interact(
                rect(x + 35., y + 277., 106., 29.),
                ui.scope_id().with("selected-section"),
                Sense::hover(),
            )
            .on_hover_ui(|ui| section(ui, self.stop));
        }
        text(
            &p,
            pos2(x + 88., y + 291.),
            Align2::CENTER_CENTER,
            format!("Stop {} / {count}", self.stop + 1),
            14.,
            PAPER,
        );
        let locate = button(
            ui,
            rect(x + 184., y + 277., 128., 29.),
            "Show stop",
            false,
            GOLD,
        );
        let call = &run.calls[self.stop];
        let stop = line.stops[self.stop];
        let pos = game.city.sites[stop].parcel.pos;
        let linked = game.simulation.network.sites[stop].is_some();
        label(
            &p,
            x,
            y + 323.,
            format!(
                "{} board   ·   {} exit",
                number(call.board.round() as u32),
                number(call.alight.round() as u32)
            ),
            14.,
            PAPER,
        );
        text(
            &p,
            pos2(x + 312., y + 323.),
            Align2::RIGHT_CENTER,
            if linked {
                "Peak hour"
            } else {
                "No road access"
            },
            13.,
            if linked { SOFT } else { RED },
        );
        if self.confirm {
            label(
                &p,
                x,
                y + 352.,
                "Remove this line and keep its stops?",
                14.,
                RED,
            );
            if button(ui, rect(x, y + 372., 152., 36.), "Keep line", false, GOLD) {
                self.confirm = false;
            }
            if button(
                ui,
                rect(x + 160., y + 372., 152., 36.),
                "Remove line",
                true,
                RED,
            ) {
                match game.remove_line(id) {
                    Ok(()) => {
                        *self = Self::default();
                        game.tell("Line removed   ·   Unassigned pairs run automatically");
                    }
                    Err(e) => game.tell(e),
                }
                return;
            }
        } else {
            label(
                &p,
                x,
                y + 348.,
                format!(
                    "E {:.0}   N {:.0}   ·   {}",
                    pos.x,
                    -pos.y,
                    if line.mode == Mode::Bus {
                        "Bus stop"
                    } else {
                        "Metro entrance"
                    }
                ),
                13.,
                SOFT,
            );
            if button(ui, rect(x, y + 372., 188., 36.), "Edit line", true, GOLD) {
                self.draft = Some(Draft {
                    line: line.clone(),
                    path: run.path.clone(),
                });
            }
            if button(
                ui,
                rect(x + 196., y + 372., 116., 36.),
                "Remove",
                false,
                RED,
            ) {
                self.confirm = true;
            }
        }
        if fit {
            self.fit_line(game, ui);
        } else if locate {
            Self::locate(game, ui, stop);
        }
    }

    pub(super) fn edit(&mut self, game: &mut Game, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        let mut draft = self.draft.take().unwrap();
        let line = &mut draft.line;
        for (top, height) in [(84., 76.), (164., 57.), (225., 93.), (322., 42.)] {
            well(&p, rect(x - 8., y + top, 328., height));
        }
        label(&p, x, y + 106., "Name", 14., SOFT);
        let field = egui::TextEdit::singleline(&mut line.name)
            .char_limit(NAME_LIMIT)
            .id(ui.scope_id().with("transit-name"))
            .font(FontId::proportional(16.))
            .text_color(PAPER)
            .hint_text("Line name")
            .align(Align2::LEFT_CENTER);
        let reply = ui.put(rect(x + 55., y + 90., 257., 32.), field);
        self.typing = reply.has_focus();
        if reply.gained_focus() {
            game.keys.clear();
        }
        label(&p, x, y + 145., "Colour", 14., SOFT);
        for (i, [r, g, b]) in COLORS.into_iter().enumerate() {
            let at = pos2(x + 69. + i as f32 * 32.5, y + 145.);
            let hit = ui.interact(
                Rect::from_center_size(at, vec2(29., 27.)),
                ui.scope_id().with(("paint", i)),
                Sense::click(),
            );
            if hit.clicked() {
                line.color = i as u8;
            }
            let selected = line.color as usize == i;
            let key = Rect::from_center_size(at, vec2(22., 22.));
            if selected || hit.hovered() {
                p.rect_filled(key.expand(2.), 0, if selected { PAPER } else { SOFT });
            }
            tile(&p, key, Color::from_rgb(r, g, b));
            if selected {
                p.rect_filled(Rect::from_center_size(at, vec2(6., 6.)), 0, INK);
            }
            show_focus(&p, hit.rect, &hit);
            hit.on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(
                    [
                        "Sky", "Coral", "Violet", "Gold", "Mint", "Rose", "Lime", "Blue",
                    ][i],
                );
        }
        label(&p, x, y + 174., "DEPARTURES", 12., SOFT);
        text(
            &p,
            pos2(x + 312., y + 174.),
            Align2::RIGHT_CENTER,
            format!("{} places / hr each way", number(line.capacity() as u32)),
            13.,
            PAPER,
        );
        for (i, level) in [
            Level::Paused,
            Level::Limited,
            Level::Regular,
            Level::Frequent,
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                ui,
                rect(x + 79.5 * i as f32, y + 187., 73.5, 29.),
                level.label(),
                line.level == level,
                GOLD,
            ) {
                line.level = level;
            }
        }
        let count = line.stops.len();
        label(
            &p,
            x,
            y + 235.,
            format!("STOPS   {count} / {MAX_STOPS}"),
            12.,
            SOFT,
        );
        if let Ok(path) = &draft.path {
            text(
                &p,
                pos2(x + 312., y + 235.),
                Align2::RIGHT_CENTER,
                format!("{} one way", length(path.length())),
                13.,
                PAPER,
            );
        }
        if count == 0 {
            well(&p, rect(x, y + 249., 312., 66.));
            label(
                &p,
                x + 14.,
                y + 271.,
                match line.mode {
                    Mode::Bus => "Click a bus stop (B) on the map.",
                    Mode::Metro => "Click a metro entrance (M) on the map.",
                },
                15.,
                PAPER,
            );
            label(
                &p,
                x + 14.,
                y + 293.,
                "Add stops in the order vehicles will visit.",
                13.,
                SOFT,
            );
        } else {
            let first = self.stop.saturating_sub(3).min(count.saturating_sub(7));
            if count == 1 {
                label(
                    &p,
                    x + 76.,
                    y + 262.,
                    "Pick a second stop on the map",
                    14.,
                    PAPER,
                );
            } else if arrow(ui, rect(x, y + 248., 27., 28.), false, "Previous stop") {
                self.stop = (self.stop + count - 1) % count;
            }
            for i in first..(first + 7).min(count) {
                let r = rect(x + 32. + (i - first) as f32 * 36., y + 248., 32., 28.);
                if button(ui, r, &(i + 1).to_string(), i == self.stop, color(line)) {
                    self.stop = i;
                }
            }
            if count > 1 && arrow(ui, rect(x + 285., y + 248., 27., 28.), true, "Next stop") {
                self.stop = (self.stop + 1) % count;
            }
            for (i, title) in ["Earlier", "Later", "Locate", "Drop"]
                .into_iter()
                .enumerate()
            {
                let r = rect(x + i as f32 * 79.5, y + 284., 73.5, 29.);
                if (i == 0 && self.stop == 0) || (i == 1 && self.stop + 1 == count) {
                    text(
                        &p,
                        r.center(),
                        Align2::CENTER_CENTER,
                        title,
                        14.,
                        SOFT.gamma_multiply(0.75),
                    );
                    continue;
                }
                if !button(ui, r, title, false, if i == 3 { RED } else { GOLD }) {
                    continue;
                }
                match i {
                    0 | 1 => {
                        let dest = if i == 0 { self.stop - 1 } else { self.stop + 1 };
                        line.stops.swap(self.stop, dest);
                        self.stop = dest;
                    }
                    2 => {
                        Self::locate(game, ui, line.stops[self.stop]);
                        break;
                    }
                    _ => {
                        line.stops.remove(self.stop);
                        self.stop = self.stop.min(line.stops.len().saturating_sub(1));
                    }
                }
                draft.path = game.simulation.network.line_path(&game.city, line);
                break;
            }
        }
        let quote = game.line_quote(self.selected, line, &draft.path);
        let ready = match quote {
            Ok(q) => {
                let affordable = game.city.cash.max(0) >= q.launch;
                label(
                    &p,
                    x,
                    y + 332.,
                    format!("Launch  {}", money(q.launch)),
                    14.,
                    if affordable { PAPER } else { RED },
                );
                text(
                    &p,
                    pos2(x + 312., y + 332.),
                    Align2::RIGHT_CENTER,
                    format!("{} / month", money(q.monthly)),
                    14.,
                    PAPER,
                );
                let (tip, tint) = if !affordable {
                    ("Insufficient funds to launch this service", RED)
                } else if let Err(reason) = draft.path {
                    (reason, RED)
                } else if line.level == Level::Paused {
                    ("Stops stay assigned while service is paused", AMBER)
                } else {
                    ("Launch fee equals one month of added service", SOFT)
                };
                label(&p, x, y + 352., tip, 13., tint);
                affordable
            }
            Err(e) => {
                label(
                    &p,
                    x,
                    y + 343.,
                    e,
                    14.,
                    if line.stops.len() < 2 { SOFT } else { RED },
                );
                false
            }
        };
        if button(ui, rect(x, y + 372., 108., 36.), "Cancel", false, GOLD) {
            self.stop = 0;
            self.typing = false;
            return;
        }
        let apply = rect(x + 116., y + 372., 196., 36.);
        let action = if self.selected.is_some() {
            "Apply changes"
        } else {
            "Create line"
        };
        if !ready {
            blank(&p, apply);
            text(
                &p,
                apply.center(),
                Align2::CENTER_CENTER,
                action,
                14.,
                SOFT.gamma_multiply(0.8),
            );
        } else if button(ui, apply, action, true, GOLD) {
            let overloaded = |load: &[f32]| load.iter().filter(|&&n| n > 1.).count();
            let before = overloaded(&game.simulation.network.load);
            let peak = game.simulation.stats.peak_traffic;
            match game.save_line(self.selected, line.clone()) {
                Ok(id) => {
                    self.select(id);
                    self.typing = false;
                    let net = &game.simulation.network;
                    let run = &net.lines.runs[id];
                    let after = overloaded(&net.load);
                    let stats = &game.simulation.stats;
                    let result = if before != after {
                        format!("Streets over capacity {before} to {after}")
                    } else if (peak - stats.peak_traffic).abs() >= 0.01 {
                        format!(
                            "Peak road load {} to {}",
                            percent(peak),
                            percent(stats.peak_traffic)
                        )
                    } else if run.path.is_err() {
                        "Reconnect the stops to resume service".into()
                    } else if run.cost == 0 {
                        "Service paused".into()
                    } else {
                        format!(
                            "{} peak riders   ·   {}/mo",
                            number(run.riders.round() as u32),
                            money(run.cost)
                        )
                    };
                    game.tell(format!("Line saved   ·   {result}"));
                    return;
                }
                Err(reason) => game.tell(reason),
            }
        }
        self.draft = Some(draft);
    }
}
