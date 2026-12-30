use super::*;
impl Project {
    pub(super) fn shop(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        h: &House,
        images: &mut ImageStore,
        typing: &mut bool,
    ) -> Option<Command> {
        let p = ui.painter().clone();
        let mut command = None;
        let menu = 232.;
        let detail = 331.;
        let cell = (menu + 2.) / 3.;
        for (i, &room) in ROOMS.iter().enumerate() {
            let area = inset(
                r,
                (i % 3) as f32 * cell,
                (i / 3) as f32 * 29.6,
                cell - 2.5,
                27.,
            );
            if button(
                ui,
                area,
                room.name(),
                !self.storage && self.category == Some(room),
            ) {
                self.category = Some(room);
                self.page = 0;
                self.storage = false;
                self.search.clear();
                self.clear_cursor();
            }
        }
        let grid = inset(
            r,
            menu + 7.,
            0.,
            r.width() - menu - detail - 16.,
            r.height(),
        );
        let details = inset(r, r.width() - detail, 0., detail, r.height());
        let cols = (grid.width() / 61.).floor() as usize;
        let per = cols * 2;
        let w = grid.width();
        let all = inset(grid, 0., 0., 47., 26.);
        if button(ui, all, "All", !self.storage && self.category.is_none()) {
            self.category = None;
            self.storage = false;
            self.page = 0;
            self.search.clear();
            self.clear_cursor();
        }
        let count = h.items.iter().filter(|it| it.at.is_none()).count();
        let stored = inset(grid, 49., 0., 91., 26.);
        if button(ui, stored, format!("Stored  {count}"), self.storage) {
            self.storage = true;
            self.page = 0;
            self.search.clear();
            self.clear_cursor();
        }
        let sort = inset(grid, w - 221., 0., 86., 26.);
        if button(
            ui,
            sort,
            ["Collection", "Price ↑", "Price ↓", "Quality"][self.sort as usize],
            false,
        ) {
            self.sort = (self.sort + 1) % 4;
            self.page = 0;
        }
        let search = inset(grid, 143., 0., (w - 368.).max(42.), 26.);
        let response = ui.put(
            search,
            egui::TextEdit::singleline(&mut self.search)
                .id_salt("store-search")
                .hint_text("Search all")
                .char_limit(32)
                .desired_width(search.width()),
        );
        *typing = response.has_focus();
        if response.changed() {
            self.page = 0;
            if !self.storage {
                self.category = None;
            }
        }
        let query = self.search.trim().to_lowercase();
        let matches = |k: Product| {
            query.is_empty()
                || k.spec().name.to_lowercase().contains(&query)
                || k.spec().room.name().to_lowercase().contains(&query)
                || action::uses(k.spec().form)
                    .iter()
                    .any(|a| a.name().to_lowercase().contains(&query))
        };
        let mut list: Vec<(Product, Option<u32>, u8)> = if self.storage {
            h.items
                .iter()
                .filter(|i| i.at.is_none() && matches(i.product))
                .map(|i| (i.product, Some(i.id), i.finish))
                .collect()
        } else {
            SHOP.iter()
                .copied()
                .filter(|k| self.category.is_none_or(|c| k.spec().room == c) && matches(*k))
                .map(|k| (k, None, self.finish))
                .collect()
        };
        match self.sort {
            1 => list.sort_by_key(|e| e.0.spec().price),
            2 => list.sort_by_key(|e| -e.0.spec().price),
            3 => list.sort_by_key(|e| std::cmp::Reverse(e.0.spec().quality)),
            _ => {}
        }
        let inside = live::below(grid, 30.);
        wheel(ui, inside, &mut self.page, list.len(), per);
        pages(
            ui,
            inset(grid, w - 133., 0., 133., 26.),
            &mut self.page,
            list.len(),
            per,
        );
        if list.len() <= per {
            mid(
                &p,
                inset(grid, w - 133., 0., 133., 26.),
                format!("{} items", list.len()),
                13.,
                SOFT,
            );
        }
        if list.is_empty() {
            wrap(
                &p,
                inside.shrink(8.),
                if self.storage {
                    "Items stored here travel with you when you move."
                } else {
                    "Nothing matches. Try another name or an activity such as cooking or reading."
                },
                14.,
                SOFT,
            );
        }
        let mut display = None;
        let pitch = grid.width() / cols as f32;
        for (n, &(product, id, finish)) in list.iter().skip(self.page * per).take(per).enumerate() {
            let spec = product.spec();
            let rect = inset(
                inside,
                (n % cols) as f32 * pitch,
                (n / cols) as f32 * 59.,
                pitch - 3.,
                56.,
            );
            let res = hit(ui, rect);
            let selected = id.map_or(self.tool == Tool::Place(product), |id| {
                self.tool == Tool::Move(id)
            });
            if res.hovered() {
                display = Some((product, id, finish));
            }
            box_fill(
                &p,
                rect,
                0,
                if selected {
                    FOAM
                } else if res.hovered() {
                    PAPER
                } else {
                    SHEET
                },
            );
            let pic = images.product(ui.ctx(), product, finish);
            let area = Rect::from_center_size(rect.center() - v(0., 5.), v(48., 48.));
            p.image(pic, area, uv(), Color::WHITE);
            let foot = inset(rect, 0., 42., rect.width(), 14.);
            box_fill(&p, foot, 0, if selected { GOLD } else { PLATE });
            let price = if id.is_some() {
                "Owned".into()
            } else {
                money(spec.price)
            };
            mid(&p, foot, price, 11.8, if selected { DEEP } else { PAPER });
            if selected || res.hovered() {
                rim(&p, rect, 0, if selected { GOLD } else { PAPER });
            }
            let tip = format!(
                "{}   ·   {}\n{}\n{} × {} m    ·    Quality {} / 5\n{}",
                spec.name,
                money(spec.price),
                product.blurb(),
                spec.size[0] as f32 * 0.5,
                spec.size[1] as f32 * 0.5,
                spec.quality,
                action::uses(spec.form)
                    .iter()
                    .map(|a| a.name())
                    .collect::<Vec<_>>()
                    .join("  ·  ")
            );
            if res.on_hover_text(tip).clicked() {
                self.picked = id;
                self.tool = id.map_or(Tool::Place(product), Tool::Move);
                self.turn = id.and_then(|key| h.item(key)).map_or(0, |item| item.turn);
                self.finish = finish;
            }
        }
        let held = self.picked.and_then(|id| h.item(id));
        let selection = held.map(|it| (it.product, Some(it.id), it.finish)).or({
            if let Tool::Place(k) = self.tool {
                Some((k, None, self.finish))
            } else {
                None
            }
        });
        if let Some((k, id, finish)) = display
            .or(selection)
            .or_else(|| list.get(self.page * per).copied())
        {
            let spec = k.spec();
            let image = inset(details, 0., 0., 76., 76.);
            box_fill(&p, image, 0, SHEET);
            p.image(
                images.product(ui.ctx(), k, finish),
                image.shrink(2.),
                uv(),
                Color::WHITE,
            );
            let price = if let Some(it) = id.and_then(|key| h.item(key)) {
                money(it.sale())
            } else {
                money(spec.price)
            };
            fit_text(
                &p,
                inset(details, 85., 0., detail - 88., 21.),
                spec.name,
                15.,
                GOLD,
            );
            wrap(
                &p,
                inset(details, 85., 22., detail - 87., 38.),
                k.blurb(),
                12.9,
                PAPER,
            );
            if let Some(it) = id.and_then(|key| h.item(key)).filter(|_| id == self.picked) {
                if button(
                    ui,
                    inset(details, 85., 57., 108., 25.),
                    format!("Sell {price}"),
                    false,
                ) {
                    command = Some(C::Apply(Change::Sell(it.id)));
                    self.clear_cursor();
                }
                if it.at.is_some() {
                    if button(ui, inset(details, 197., 57., 129., 25.), "Store", false) {
                        command = Some(C::Apply(Change::Store(it.id)));
                        self.clear_cursor();
                    }
                } else {
                    txt(
                        &p,
                        details.left() + 199.,
                        details.top() + 69.,
                        "Click to unpack",
                        12.5,
                        SOFT,
                    );
                }
            } else {
                let desc = format!(
                    "{price}    ·    {} × {} m    ·    Quality {}",
                    spec.size[0] as f32 * 0.5,
                    spec.size[1] as f32 * 0.5,
                    spec.quality
                );
                fit_text(
                    &p,
                    inset(details, 85., 60., detail - 89., 19.),
                    desc,
                    12.5,
                    SOFT,
                );
            }
        }
        let prev = self.finish;
        for (i, &(name, rgb)) in FINISHES.iter().enumerate() {
            let b = inset(
                details,
                (i % 15) as f32 * 22.,
                92. + (i / 15) as f32 * 26.,
                20.,
                23.,
            );
            let res = hit(ui, b);
            box_fill(&p, b, 0, swatch(rgb));
            if res.hovered() || i == self.finish as usize {
                rim(&p, b, 0, PAPER);
                rim(&p, b.shrink(1.), 0, DEEP);
            }
            if res.on_hover_text(name).clicked() {
                self.finish = i as u8;
            }
        }
        if prev != self.finish
            && let Some(it) = held
        {
            command = Some(C::Apply(Change::Refinish(it.id, self.finish)));
        }
        command
    }
}
