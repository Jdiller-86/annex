//! A choice shows its shape before a click. The larger portrait is the
//! fitting mirror for the actual resident, dye, print and accessories.
use super::*;
use model::Sample;

pub(super) struct Rack<'a> {
    ui: &'a Ui,
    images: &'a mut ImageStore,
    r: Rect,
}
impl<'a> Rack<'a> {
    pub(super) fn new(ui: &'a Ui, images: &'a mut ImageStore, r: Rect) -> Self {
        Self { ui, images, r }
    }
    fn card(&mut self, r: Rect, sample: Sample, name: &str, selected: bool) -> bool {
        let res = hit(self.ui, r);
        let p = self.ui.painter();
        let hot = res.hovered() || res.has_focus();
        let frame = if selected {
            FOAM
        } else if hot {
            HOVER
        } else {
            CARD
        };
        box_fill(p, r, 7, frame);
        let pic = inset(r, 2., 2., r.width() - 4., r.height() - 24.);
        let paper = if selected {
            Color::from_rgb(202, 239, 228)
        } else if hot {
            SHEET
        } else {
            Color::from_rgb(184, 201, 204)
        };
        box_fill(p, pic, 5, paper);
        let (id, uv) = self.images.sample(self.ui.ctx(), sample);
        let w = pic.width().min(pic.height());
        let dst = Rect::from_center_size(pt(pic.center().x, pic.bottom() - w * 0.5), v(w, w));
        p.image(id, dst, uv, Color::WHITE);
        if selected {
            let check = pic.right_top() + v(-12., 12.);
            p.circle_filled(check, 8.5, DEEP);
            glyph(p, Icon::Check, check, 13., FOAM);
        }
        let label = inset(r, 2., r.height() - 22., r.width() - 4., 21.);
        mid(p, label, name, 13.5, if selected { DEEP } else { PAPER });
        if hot && !selected {
            rim(p, r, 7, BLUE);
        }
        focus(p, r, &res);
        res.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, res.enabled(), selected, name)
        });
        res.clicked()
    }
    fn cell(&self, k: usize, cols: usize, rows: usize) -> Rect {
        let dx = (self.r.width() + 6.) / cols as f32;
        let dy = (self.r.height() + 6.) / rows as f32;
        inset(
            self.r,
            (k % cols) as f32 * dx,
            (k / cols) as f32 * dy,
            dx - 6.,
            dy - 6.,
        )
    }
    pub(super) fn choose<T: Copy + PartialEq>(
        &mut self,
        current: &mut T,
        list: &[T],
        cols: usize,
        name: fn(T) -> &'static str,
        sample: fn(T) -> Sample,
    ) {
        let rows = list.len().div_ceil(cols);
        for (i, &item) in list.iter().enumerate() {
            let cell = self.cell(i, cols, rows);
            if self.card(cell, sample(item), name(item), *current == item) {
                *current = item;
            }
        }
    }
    pub(super) fn jewelry(&mut self, outfit: &mut Outfit) {
        for (k, (s, title, toggle)) in [
            (Sample::Earrings, "Earrings", &mut outfit.earrings),
            (Sample::Watch, "Watch", &mut outfit.watch),
            (Sample::Necklace, "Necklace", &mut outfit.necklace),
        ]
        .into_iter()
        .enumerate()
        {
            let cell = self.cell(k, 3, 1);
            if self.card(cell, s, title, *toggle) {
                *toggle = !*toggle;
            }
        }
    }
}
