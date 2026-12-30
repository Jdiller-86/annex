//! Try a design without buying, moving, or charging for intermediate choices.
use super::*;
use crate::life::{
    model::Model,
    style::{Coat, Group, PARTS, Part, STUFFS, Stuff},
};

#[derive(Clone, Copy)]
pub(super) struct Draft {
    product: Product,
    item: Option<u32>,
    finish: u8,
    look: Finish,
    parts: [Part; 4],
    channel: usize,
    group: Group,
    rotation: u8,
}

impl Draft {
    fn select(&mut self, i: usize) {
        self.channel = i;
        self.group = self.look.0[i]
            .map(|c| c.stuff)
            .filter(|s| *s != Stuff::AsMade)
            .map(Stuff::group)
            .or(self.parts[i].group)
            .unwrap_or(Group::Solid);
    }
    pub(super) fn turn(&mut self) {
        self.rotation = (self.rotation + 1) % 4;
    }
    fn coat(&self) -> Coat {
        self.look.0[self.channel].unwrap_or(Coat {
            rgb: self.parts[self.channel].rgb,
            stuff: Stuff::AsMade,
        })
    }
    fn apply(&mut self, coat: Coat) {
        let original = coat.stuff == Stuff::AsMade && coat.rgb == self.parts[self.channel].rgb;
        self.look.0[self.channel] = (!original).then_some(coat);
    }
    fn materials(&mut self, ui: &Ui, images: &mut ImageStore, r: Rect) {
        let p = ui.painter();
        if !self.parts[self.channel].recoat {
            let q = r.shrink(18.);
            well(p, r);
            fit_text(
                p,
                inset(q, 0., 12., q.width(), 28.),
                "Keep the original material",
                17.,
                PAPER,
            );
            wrap(
                p,
                inset(q, 0., 52., q.width(), 86.),
                "Pick a colour to tint this detail. Its glass, artwork or light stays intact.",
                15.,
                SOFT,
            );
            return;
        }
        let tabs = [
            (Group::Cloth, "Fabrics"),
            (Group::Pattern, "Patterns"),
            (Group::Solid, "Surfaces"),
        ];
        let pitch = (r.width() + 4.) / 3.;
        for (i, (g, title)) in tabs.into_iter().enumerate() {
            if button(
                ui,
                inset(r, i as f32 * pitch, 0., pitch - 4., 32.),
                title,
                self.group == g,
            ) {
                self.group = g;
            }
        }
        let grid = live::below(r, 41.);
        let dx = (grid.width() + 6.) / 4.;
        let dy = (grid.height() + 6.) / 3.;
        let g = self.group;
        for (i, &kind) in STUFFS.iter().filter(|s| s.group() == g).enumerate() {
            let actual = self.coat().stuff == kind;
            let tile = inset(
                grid,
                (i % 4) as f32 * dx,
                (i / 4) as f32 * dy,
                dx - 6.,
                dy - 6.,
            );
            let hit = plate(ui, tile, actual);
            let art = inset(tile, 4., 4., tile.width() - 8., tile.height() - 29.);
            let c = if actual { DEEP } else { PAPER };
            if kind == Stuff::AsMade {
                glyph(p, Icon::Reset, art.center(), 22., c);
            } else {
                p.image(images.material(ui.ctx(), kind), art, uv(), Color::WHITE);
            }
            let label = inset(tile, 2., art.height() + 5., tile.width() - 4., 22.);
            mid(p, label, kind.name(), 13., c);
            if actual {
                let at = art.right_top() + v(-11., 11.);
                p.circle_filled(at, 10., DEEP);
                glyph(p, Icon::Check, at, 14., FOAM);
            }
            if hit.help(kind.name()).clicked() {
                self.apply(Coat {
                    stuff: kind,
                    ..self.coat()
                });
            }
        }
    }
    fn colors(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let coat = self.coat();
        let [red, green, blue] = coat.rgb;
        let current = Color::from_rgb(red, green, blue);
        let name = FINISHES
            .iter()
            .find(|(_, c)| swatch(*c) == current)
            .map_or("Original", |c| c.0);
        if self.parts[self.channel].seen {
            box_fill(p, inset(r, 0., 3., 26., 26.), 6, current);
            fit_text(
                p,
                inset(r, 35., 1., r.width() - 162., 30.),
                name,
                15.,
                PAPER,
            );
        }
        if button(
            ui,
            inset(r, r.width() - 112., 0., 112., 32.),
            "Reset part",
            false,
        ) {
            self.look.0[self.channel] = None;
        }
        let dx = (r.width() + 4.) / 10.;
        for (i, &(name, rgb)) in FINISHES.iter().enumerate() {
            let cell = inset(
                r,
                (i % 10) as f32 * dx,
                41. + (i / 10) as f32 * 40.,
                dx - 4.,
                36.,
            );
            let response = hit(ui, cell);
            let fill = swatch(rgb);
            box_fill(p, cell, 6, fill);
            let active = fill == current;
            if response.hovered() || response.has_focus() || active {
                rim(p, cell, 6, PAPER);
                rim(p, cell.shrink(1.), 5, DEEP);
                if active {
                    p.circle_filled(cell.center(), 10., DEEP);
                    glyph(p, Icon::Check, cell.center(), 15., PAPER);
                }
            }
            if response.help(format!("Colour   ·   {name}")).clicked() {
                self.apply(Coat {
                    rgb: [fill.r(), fill.g(), fill.b()],
                    ..self.coat()
                });
            }
        }
        let well_box = inset(r, 0., 167., r.width(), r.height() - 167.);
        well(p, well_box);
        fit_text(
            p,
            inset(well_box, 12., 4., r.width() - 24., 23.),
            format!("{}   ·   {}", PARTS[self.channel], self.coat().stuff.name()),
            14.,
            FOAM,
        );
        fit_text(
            p,
            inset(well_box, 12., 27., r.width() - 24., 25.),
            "Choose a part to change its colour and finish.",
            13.,
            SOFT,
        );
    }

    fn preview(&mut self, ui: &Ui, images: &mut ImageStore, r: Rect) {
        let p = ui.painter();
        let area = inset(r, 0., 0., r.width(), r.height() - 43.);
        box_fill(p, area, 10, SHEET);
        if let Some(pic) = images.try_design(
            ui.ctx(),
            self.product,
            self.finish,
            self.look,
            self.rotation,
        ) {
            let h = (area.height() - 6.).min((area.width() - 6.) * 246. / 372.);
            let image = Rect::from_center_size(area.center(), v(h * 372. / 246., h));
            p.image(pic, image, uv(), Color::WHITE);
        } else {
            mid(p, area, "Preparing preview…", 14., DEEP);
        }
        if labeled(
            ui,
            inset(r, 0., r.height() - 34., r.width(), 34.),
            Icon::Rotate,
            "Turn preview",
            false,
        )
        .help("Rotate the preview   ·   R")
        .clicked()
        {
            self.turn();
        }
    }

    fn choose_part(&mut self, ui: &Ui, r: Rect) {
        let mut x = 0.;
        for (i, &s) in PARTS.iter().enumerate() {
            if !self.parts[i].seen {
                continue;
            }
            let area = inset(r, x, 0., 95., 32.);
            let selected = self.channel == i;
            let hit = plate(ui, area, selected);
            let [red, green, blue] = self.look.0[i].map_or(self.parts[i].rgb, |c| c.rgb);
            let dot = area.left_center() + v(14., 0.);
            ui.painter()
                .circle_filled(dot, 8., Color::from_rgb(red, green, blue));
            ui.painter().circle_stroke(
                dot,
                8.,
                Stroke::new(1., if selected { DEEP } else { SOFT }),
            );
            fit_text(
                ui.painter(),
                inset(area, 29., 0., 65., 32.),
                s,
                14.,
                if selected { DEEP } else { PAPER },
            );
            if hit.help(format!("Customize {s}")).clicked() {
                self.select(i);
            }
            x += 99.;
        }
    }
}

impl Project {
    pub(in crate::life::desk) fn designing(&self) -> bool {
        self.design.is_some()
    }
    pub(super) fn stock_finish(&self, k: Product) -> u8 {
        if let Some((finish, _)) = self.patterns.get(&k) {
            return *finish;
        }
        use catalogue::{Form::*, Room, Style::*};
        let spec = k.spec();
        if k == Product::StudioSofa {
            return 10;
        }
        let choices: &[u8] = match spec.form {
            Toilet | Basin | Tub | Sink | Shower => &[19, 0, 19, 1],
            Laptop | Computer | Television | Phone | Treadmill | Washer | Dishwasher => {
                &[1, 18, 19, 17]
            }
            Cooker | Fridge => &[19, 0, 13, 18, 1, 11],
            Pot | Flower | Tree | Planter => &[3, 0, 1, 10, 5],
            _ if matches!(spec.room, Room::Kids) => &[24, 4, 14, 20, 22, 13],
            _ => match spec.style {
                Classic => &[21, 12, 5, 6, 3, 16],
                Studio => &[19, 1, 3, 11, 15, 27],
                Reed => &[2, 8, 9, 20, 0, 5],
                Oak => &[8, 5, 4, 3, 10, 6],
                Simple => &[0, 20, 10, 2, 13, 15],
                Loft => &[6, 18, 11, 15, 1, 5],
                Arc => &[14, 23, 19, 20, 4, 11],
                Deluxe => &[17, 6, 12, 21, 29, 16],
            },
        };
        choices[crate::land::hash(k as u32 + 973) as usize % choices.len()]
    }
    pub(super) fn pattern(&self, k: Product) -> Finish {
        self.patterns
            .get(&k)
            .map_or_else(Finish::default, |(_, look)| *look)
    }
    pub(super) fn appearance(&self, h: &House, k: Product, id: Option<u32>) -> Finish {
        id.and_then(|i| h.item(i))
            .map_or_else(|| self.pattern(k), |i| i.look)
    }
    pub(super) fn open_design(&mut self, h: &House, k: Product, id: Option<u32>, finish: u8) {
        let parts = Model::finishes(k, finish);
        let Some(first) = parts.iter().position(|p| p.seen) else {
            return;
        };
        let mut draft = Draft {
            product: k,
            item: id,
            parts,
            finish,
            look: self.appearance(h, k, id),
            channel: 0,
            group: Group::Cloth,
            rotation: 0,
        };
        draft.select(first);
        self.cancel_drag();
        self.design = Some(draft);
    }
    pub(in crate::life::desk) fn use_design(&mut self, g: &mut Game) -> Why {
        let Some(draft) = self.design else {
            return Ok(());
        };
        if let Some(id) = draft.item {
            self.apply(g, Change::Refinish(id, draft.finish, draft.look))?;
            self.tool = if g
                .life
                .plan()
                .and_then(|h| h.item(id))
                .is_some_and(|i| i.at.is_none())
            {
                Tool::Move(id)
            } else {
                Tool::Select
            };
            self.picked = Some(id);
        } else {
            self.patterns
                .insert(draft.product, (draft.finish, draft.look));
            self.picked = None;
            self.tool = Tool::Place(draft.product);
        }
        self.design = None;
        g.life.view.ghost = None;
        Ok(())
    }
    pub(super) fn design_tray(
        &mut self,
        ui: &Ui,
        g: &mut Game,
        images: &mut ImageStore,
        bar: Rect,
        dock: Rect,
    ) -> Option<Command> {
        let draft = self.design.as_mut()?;
        let top = bar.shrink(7.);
        let w = top.width();
        g.life.view.hover = None;
        g.life.view.ghost = None;
        let p = ui.painter();
        if labeled(
            ui,
            inset(top, 0., 0., 143., 32.),
            Icon::Left,
            "Back to shop",
            false,
        )
        .help("Back without changes   ·   Esc")
        .clicked()
        {
            self.design = None;
            return None;
        }
        draft.choose_part(ui, inset(top, 162., 0., 396., 32.));
        if button(ui, inset(top, w - 423., 0., 108., 32.), "Reset all", false) {
            draft.look = Finish::default();
        }
        let tx = g.life.build.as_ref()?;
        let cost = draft.item.map_or(draft.product.spec().price, |id| {
            tx.finish_price(id, draft.finish, draft.look)
        });
        let afford = cost <= 0 || cost <= g.life.family()?.cash - tx.cost;
        let value = if draft.item.is_some() {
            if cost < 0 {
                format!("Refund {}", money(-cost))
            } else if cost == 0 {
                "No extra cost".to_owned()
            } else {
                format!("Refinish {}", money(cost))
            }
        } else {
            format!("Price {}", money(cost))
        };
        mid(
            p,
            inset(top, w - 310., 0., 157., 32.),
            value,
            15.,
            if afford { PAPER } else { BAD },
        );
        let apply = action(
            ui,
            inset(top, w - 150., 0., 150., 32.),
            "Use design",
            if afford { GOLD } else { FOAM },
        );
        let inner = dock.shrink(13.);
        let side = (inner.width() * 0.23).clamp(216., 304.);
        let palette = (inner.width() * 0.31).clamp(319., 389.);
        let y = inner.height();
        let x = inner.width();
        fit_text(
            p,
            inset(inner, 0., 0., side, 26.),
            draft.product.spec().name,
            16.,
            PAPER,
        );
        draft.materials(
            ui,
            images,
            inset(inner, side + 16., 0., x - side - palette - 32., y),
        );
        draft.colors(ui, inset(inner, x - palette, 0., palette, y));
        draft.preview(ui, images, inset(inner, 0., 32., side, y - 32.));
        // Existing pieces show changes in situ without modifying the plan.
        if let Some(item) = draft
            .item
            .and_then(|id| tx.plan.item(id))
            .filter(|i| i.at.is_some())
        {
            g.life.view.ghost = Some((
                Item {
                    look: draft.look,
                    ..*item
                },
                true,
            ));
        }
        apply.then_some(C::UseDesign)
    }
}
