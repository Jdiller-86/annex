//! Named planning areas. The list is paged so that every district can be
//! reached even on a compact display with the minimap and counters open.
use super::*;
use crate::district::{BrushMode, COLORS, LIMIT, NAME_LEN, STEP};

/// Width of the list on the left.
pub(super) const LIST: f32 = 258.;

fn swatch(id: usize) -> Color {
    let [r, g, b] = COLORS[id];
    Color::from_rgb(r, g, b)
}

fn name_label(p: &Painter, r: Rect, s: &str, size: f32, fg: Color) {
    let mut job =
        egui::text::LayoutJob::simple_singleline(s.into(), FontId::proportional(size), fg);
    job.wrap.max_width = r.width();
    job.wrap.max_rows = 1;
    let galley = p.layout_job(job);
    p.galley(
        pos2(r.left(), r.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
}

fn heading(p: &Painter, x: f32, y: f32, s: &str) {
    label(p, x, y, s, 11.5, SOFT);
}

impl Game {
    pub(super) fn district_shortcut(&mut self, ui: &mut Ui, id: usize, y: f32) {
        let r = rect(12., y, 264., 30.);
        let p = ui.painter();
        let name = &self.city.districts.areas[id].as_ref().unwrap().name;
        let response = ui.interact(
            r,
            ui.scope_id().with(("inspect-district", id)),
            Sense::click(),
        );
        plate(p, r, if response.hovered() { HOVER } else { FACE }, false);
        let key = Rect::from_center_size(pos2(r.left() + 13., r.center().y), vec2(11., 11.));
        tile(p, key, swatch(id));
        name_label(p, rect(r.left() + 24., y, 169., 30.), name, 14., PAPER);
        text(
            p,
            r.right_center() - vec2(10., 0.),
            Align2::RIGHT_CENTER,
            "Plan  ›",
            14.,
            swatch(id),
        );
        show_focus(p, r, &response);
        if response
            .on_hover_text(format!("Open the district plan for {name}"))
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            self.open_districts();
            self.tools.planner.select(Some(id));
        }
    }

    pub(super) fn district_hint(&self) -> String {
        let plan = &self.tools.planner;
        if plan.rename.is_some() {
            return "Name the district   ·   Enter to save   ·   Esc to cancel".into();
        }
        if plan.confirm {
            return "This removes the plan and its policies. All buildings and roads stay.".into();
        }
        match plan.mode {
            BrushMode::Pick => "Select a coloured area or choose a name in the list.",
            BrushMode::New => {
                "Drag a rectangle for a new district. Use Add to extend its boundary."
            }
            BrushMode::Extend => {
                "Drag to add land. The new boundary replaces any overlapping plan."
            }
            BrushMode::Erase => "Drag to erase the plan under the brush. Roads and buildings stay.",
        }
        .into()
    }
    fn district_focus(&mut self, id: usize) {
        let f = self.tools.planner.shapes[id];
        let [lo, _, hi, _] = f.bounds.corners();
        self.goal.focus = (lo + hi) * 0.5;
        self.goal.pitch = 1.21;
        self.goal.distance = (lo.distance(hi) * 1.38).clamp(300., 13000.);
        self.goal.clamp();
    }

    fn district_list(&mut self, ui: &mut Ui) {
        let p = ui.painter().clone();
        let mut keys = [0usize; LIMIT];
        let mut n = 0;
        for (id, area) in self.city.districts.areas.iter().enumerate() {
            if area.is_some() {
                keys[n] = id;
                n += 1;
            }
        }
        if n == 0 {
            return;
        }
        let keys = &keys[..n];
        use crate::district::PAGE;
        let pages = n.div_ceil(PAGE);
        let page = self.tools.planner.page.min(pages - 1);
        let group = &keys[page * PAGE..n.min((page + 1) * PAGE)];
        let height = 54. + group.len() as f32 * 35.;
        let (x, y) = (0., self.left_base(ui) - height);
        self.tools.list = pos2(x, y);
        self.card(ui, rect(x, y, LIST, height));
        heading(&p, x + 16., y + 23., &format!("DISTRICTS    {n} / {LIMIT}"));
        if pages == 1 {
            text(
                &p,
                pos2(x + 241., y + 23.),
                Align2::RIGHT_CENTER,
                "Residents",
                12.,
                SOFT,
            );
        } else {
            text(
                &p,
                pos2(x + 181., y + 23.),
                Align2::RIGHT_CENTER,
                format!("{} / {pages}", page + 1),
                12.,
                SOFT,
            );
            for (dx, name, next) in [
                (187., "‹", (page + pages - 1) % pages),
                (219., "›", (page + 1) % pages),
            ] {
                if button(ui, rect(x + dx, y + 10., 28., 26.), name, false, GOLD) {
                    self.tools.planner.page = next;
                }
            }
        }
        for (row, &id) in group.iter().enumerate() {
            let c = swatch(id);
            let r = rect(x + 8., y + 42. + 35. * row as f32, 242., 32.);
            let response = ui.interact(r, ui.scope_id().with(("district", id)), Sense::click());
            let selected = Some(id) == self.tools.planner.selected;
            let face = match (selected, response.hovered()) {
                (true, _) => c,
                (_, true) => HOVER,
                _ => FACE,
            };
            let fg = if selected { INK } else { PAPER };
            plate(&p, r, face, selected);
            let key = Rect::from_center_size(pos2(x + 22., r.center().y), vec2(11., 11.));
            tile(&p, key, if selected { INK } else { c });
            let name = &self.city.districts.areas[id].as_ref().unwrap().name;
            name_label(&p, rect(x + 33., r.top(), 133., 32.), name, 14., fg);
            let stats = self.simulation.stats.districts[id];
            text(
                &p,
                pos2(x + 239., r.center().y),
                Align2::RIGHT_CENTER,
                number(stats.residents),
                13.,
                fg,
            );
            show_focus(&p, r, &response);
            if response
                .on_hover_text(format!(
                    "{name}\n{} residents   ·   {} jobs\nSelect and centre the camera",
                    number(stats.residents),
                    number(stats.jobs)
                ))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.tools.planner.select(Some(id));
                self.district_focus(id);
            }
        }
    }

    pub(super) fn district_labels(&self, ui: &Ui) {
        if !self.district_map() || self.tools.drag.is_some() {
            return;
        }
        let screen = ui.max_rect();
        let p = ui.painter();
        let mut used = [Rect::NOTHING; LIMIT];
        let selected = self.tools.planner.selected;
        for id in selected
            .into_iter()
            .chain((0..LIMIT).filter(|&id| Some(id) != selected))
        {
            let Some(area) = self.city.districts.areas[id].as_ref() else {
                continue;
            };
            let f = self.tools.planner.shapes[id];
            if f.cells == 0 {
                continue;
            }
            let Some(mark) = self.map_point(screen, f.anchor) else {
                continue;
            };
            let mut job = egui::text::LayoutJob::simple_singleline(
                area.name.clone(),
                FontId::proportional(13.5),
                PAPER,
            );
            job.wrap.max_rows = 1;
            job.wrap.max_width = 180.;
            let name = p.layout_job(job);
            let r = Rect::from_center_size(mark, name.size() + vec2(30., 12.));
            if r.bottom() > screen.bottom() - dock::DOCK - 40.
                || r.top() < 10.
                || r.left() < 10.
                || r.right() > screen.right() - 10.
                || self
                    .tools
                    .blocks
                    .iter()
                    .chain(used.iter())
                    .any(|b| b.intersects(r.expand(4.)))
            {
                continue;
            }
            used[id] = r;
            slip(p, r);
            if Some(id) == selected {
                p.rect_stroke(r, 0, Stroke::new(2., swatch(id)), StrokeKind::Inside);
            }
            let key = Rect::from_center_size(pos2(r.left() + 11., r.center().y), vec2(8., 8.));
            p.rect_filled(key, 0, swatch(id));
            p.galley(r.min + vec2(19., 6.), name, PAPER);
        }
    }
    fn district_name(&mut self, ui: &mut Ui, x: f32, y: f32, id: usize) {
        let p = ui.painter().clone();
        let map = &self.city.districts;
        let area = map.areas[id].as_ref().unwrap();
        if let Some(draft) = &mut self.tools.planner.rename {
            let edit = egui::TextEdit::singleline(draft)
                .char_limit(NAME_LEN)
                .font(FontId::proportional(15.))
                .text_color(PAPER)
                .align(Align2::LEFT_CENTER);
            let response = ui.put(rect(x + 14., y + 87., 184., 31.), edit);
            let (enter, escape) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            let valid = map.valid_name(id, draft.trim());
            let done = button(
                ui,
                rect(x + 203., y + 87., 72., 31.),
                "Done",
                valid,
                swatch(id),
            );
            if escape {
                self.tools.planner.rename = None;
            } else if valid && (done || enter) {
                let name = draft.trim().to_owned();
                self.tools.planner.rename = None;
                self.district_change(|d| d.areas[id].as_mut().unwrap().name = name);
            } else {
                response.request_focus();
                label(
                    &p,
                    x + 17.,
                    y + 133.,
                    if valid {
                        "Enter to save    ·    Esc to cancel"
                    } else {
                        "Choose a unique district name"
                    },
                    13.,
                    if valid { SOFT } else { AMBER },
                );
            }
        } else {
            name_label(
                &p,
                rect(x + 16., y + 87., 179., 30.),
                &area.name,
                18.,
                swatch(id),
            );
            let f = self.tools.planner.shapes[id];
            let stats = self.simulation.stats.districts[id];
            label(
                &p,
                x + 17.,
                y + 129.,
                format!(
                    "{:.2} ha    ·    {} of {} plots built",
                    f.cells as f32 * STEP * STEP / 10000.,
                    number(stats.developed),
                    number(stats.lots)
                ),
                13.,
                SOFT,
            );
            if button(ui, rect(x + 203., y + 88., 72., 29.), "Rename", false, GOLD) {
                self.keys.clear();
                self.tools.planner.rename = Some(area.name.clone());
                self.tools.planner.confirm = false;
            }
        }
    }

    fn district_style(&mut self, ui: &mut Ui, x: f32, y: f32, id: usize) {
        use crate::district::Style;
        const OPTIONS: [(Style, &str); 4] = [
            (Style::Auto, "Automatic"),
            (Style::Heritage, "Heritage"),
            (Style::Contemporary, "Contemporary"),
            (Style::Garden, "Garden"),
        ];
        let current = self.city.districts.areas[id].as_ref().unwrap().style;
        let index = OPTIONS.iter().position(|&(s, _)| s == current).unwrap_or(0);
        heading(ui.painter(), x + 16., y + 213., "STYLE");
        let prev = button(ui, rect(x + 76., y + 199., 29., 28.), "‹", false, GOLD);
        let cycle = button(
            ui,
            rect(x + 108., y + 199., 136., 28.),
            OPTIONS[index].1,
            false,
            GOLD,
        );
        let next = button(ui, rect(x + 247., y + 199., 29., 28.), "›", false, GOLD);
        if prev || next || cycle {
            let step = if prev { OPTIONS.len() - 1 } else { 1 };
            let (style, name) = OPTIONS[(index + step) % OPTIONS.len()];
            self.district_change(|d| d.areas[id].as_mut().unwrap().style = style);
            self.tools.planner.natural = true;
            self.tools.planner.mode = BrushMode::Pick;
            self.tell(format!(
                "{name} architecture   ·   Use Colours to return to the map"
            ));
        }
        ui.interact(rect(x+14.,y+198.,60.,30.),ui.scope_id().with("about-styles"),Sense::hover())
            .on_hover_text("Restyle the district for free. Occupancy, zoning and jobs stay the same. Automatic varies the buildings by street.");
    }

    pub(super) fn district_panel(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        if button(
            ui,
            rect(x + 150., y + 10., 87., 29.),
            "Colours",
            !self.tools.planner.natural,
            GOLD,
        ) {
            self.tools.planner.natural = !self.tools.planner.natural;
        }
        self.district_list(ui);
        let has_plan = self.tools.planner.selected.is_some();
        for (i, (mode, title)) in [
            (BrushMode::Pick, "Select"),
            (BrushMode::New, "New"),
            (BrushMode::Extend, "Add"),
            (BrushMode::Erase, "Erase"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(x + 14. + 66.5 * i as f32, y + 48., 62., 30.);
            if !has_plan && mode != BrushMode::New
                || mode == BrushMode::New && self.city.districts.next_slot().is_none()
            {
                text(&p, r.center(), Align2::CENTER_CENTER, title, 14., LINE);
                continue;
            }
            if button(ui, r, title, self.tools.planner.mode == mode, GOLD) {
                self.tools.cancel();
                self.tools.planner.mode = mode;
                self.tools.planner.natural = false;
                self.tools.planner.confirm = false;
                self.tools.planner.rename = None;
            }
        }
        let Some(id) = self.tools.planner.selected else {
            label(&p, x + 18., y + 113., "Plan your first district", 18., GOLD);
            for (n, (title, a, b)) in [
                (
                    "1    Draw the boundary",
                    "Drag a rectangle on the map. Each",
                    "square is 32 m on a side.",
                ),
                (
                    "2    Shape the district",
                    "Use Add and Erase to adjust edges.",
                    "Buildings and roads stay in place.",
                ),
                (
                    "3    Set local rules",
                    "Reduce pollution or water use, fund",
                    "housing or protect low-rise streets.",
                ),
                (
                    "4    Watch the budget",
                    "Policy costs follow activity within",
                    "the district. Empty land costs nothing.",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let top = y + 153. + n as f32 * 73.;
                label(&p, x + 18., top, title, 14., PAPER);
                label(&p, x + 18., top + 21., a, 13., SOFT);
                label(&p, x + 18., top + 38., b, 13., SOFT);
            }
            return;
        };
        self.district_name(ui, x, y, id);
        let stats = self.simulation.stats.districts[id];
        let mut rules = self.city.districts.rules(Some(id));
        let local = |sum: f32| {
            if stats.lots > 0 {
                percent(sum / stats.lots as f32)
            } else {
                "—".to_owned()
            }
        };
        let data = [
            ("Residents", number(stats.residents)),
            ("Jobs", number(stats.jobs)),
            ("Value", local(stats.value)),
            ("Pollution", local(stats.pollution)),
            (
                "Load",
                if stats.lots == 0 {
                    "—".into()
                } else if stats.peak >= 10. {
                    "999%+".into()
                } else {
                    percent(stats.peak)
                },
            ),
        ];
        for (i, (label_, metric)) in data.into_iter().enumerate() {
            let u = x + [15., 78., 136., 180., 236.][i];
            heading(&p, u, y + 155., label_);
            let tint = if i == 4 && stats.peak > 1. {
                AMBER
            } else {
                PAPER
            };
            label(
                &p,
                u,
                y + 175.,
                &metric,
                if metric.len() > 5 && i >= 2 { 11. } else { 13. },
                tint,
            );
        }
        ui.interact(
            rect(x + 12., y + 144., 266., 42.),
            ui.scope_id().with("district-census"),
            Sense::hover(),
        )
        .on_hover_text(format!(
            "Averages across zoned plots. The busiest frontage carries {} of its road capacity.",
            percent(stats.peak)
        ));
        self.district_style(ui, x, y, id);
        let mut changed = false;
        let policies = [
            ("Clean air",&mut rules.clean_air,stats.clean_cost(),format!("Cut emissions from farms, factories, power and recycling sites by 45%.\n{} factories, {} farms, {} active plants.",stats.factories,stats.farms,stats.emitters)),
            ("Water reuse",&mut rules.reuse,stats.water_cost(),format!("Cut water used by residents and jobs by 30%. Connection loads stay fixed.\nPotential saving of {:.1} units.",stats.water_saved as f32/100.)),
            ("Housing grants",&mut rules.grants,stats.grant_cost(),"Raise local housing demand by 24 points. Offset the effect of 3 tax points on occupancy.\n$0.32 per resident each month.".into()),
            ("Protect heights",&mut rules.low_rise,0,"Limit new homes and shops to low-rise buildings. Existing buildings, industry and farms stay unchanged.".into()),
        ];
        for (i, (title, on, cost, tip)) in policies.into_iter().enumerate() {
            let r = rect(x + 14., y + 234. + i as f32 * 34., 262., 31.);
            let response = ui.interact(r, ui.scope_id().with(("policy", id, i)), Sense::click());
            plate(&p, r, if response.hovered() { HOVER } else { FACE }, false);
            let fg = if *on { GOOD } else { SOFT };
            let cy = r.center().y;
            let track = rect(x + 23., cy - 7., 27., 14.);
            gauge(&p, track, f32::from(u8::from(*on)), GOOD);
            let knob = x + if *on { 37. } else { 23. };
            tile(&p, rect(knob, cy - 8., 13., 16.), PAPER);
            label(&p, x + 57., cy, title, 13.5, if *on { PAPER } else { SOFT });
            text(
                &p,
                pos2(x + 265., cy),
                Align2::RIGHT_CENTER,
                money(cost),
                13.,
                fg,
            );
            show_focus(&p, r, &response);
            if response
                .on_hover_text(tip)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                *on = !*on;
                changed = true;
            }
        }
        if changed {
            self.district_change(|map| map.areas[id].as_mut().unwrap().rules = rules);
        }
        label(&p, x + 17., y + 385., "Monthly programs", 14., SOFT);
        text(
            &p,
            pos2(x + 272., y + 385.),
            Align2::RIGHT_CENTER,
            money(-stats.monthly(rules)),
            15.,
            PAPER,
        );
        if self.tools.planner.confirm {
            if button(ui, rect(x + 14., y + 404., 91., 30.), "Keep", false, GOLD) {
                self.tools.planner.confirm = false;
            }
            if button(
                ui,
                rect(x + 110., y + 404., 166., 30.),
                "Remove district",
                false,
                RED,
            ) {
                self.district_change(|map| map.remove(id));
                self.tell("District removed. Buildings kept.");
            }
        } else {
            if button(ui, rect(x + 14., y + 404., 127., 30.), "Focus", false, GOLD) {
                self.district_focus(id);
            }
            if button(
                ui,
                rect(x + 146., y + 404., 130., 30.),
                "Remove",
                false,
                RED,
            ) {
                self.tools.planner.confirm = true;
                self.tools.planner.rename = None;
            }
        }
    }
}
