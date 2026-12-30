//! The common entry point. A first-time player can choose a city or a
//! household without navigating through either mode's tools.
use super::*;
use crate::hud::Menu;

fn start(ui: &Ui, b: Rect, symbol: Icon, title: &str, detail: &str, color: Color) -> bool {
    let p = ui.painter();
    let response = hit(ui, b);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            response.enabled(),
            format!("{title}. {detail}"),
        )
    });
    let dark = color == PLATE;
    let ink = if dark { PAPER } else { DEEP };
    let tint = if response.hovered() || response.has_focus() {
        if dark {
            HOVER
        } else {
            color.lerp_to_gamma(PAPER, 0.25)
        }
    } else {
        color
    };
    raised(p, b, tint, response.is_pointer_button_down_on());
    glyph(
        p,
        symbol,
        b.left_center() + v(30., 0.),
        31.,
        if dark { FOAM } else { ink },
    );
    txt(p, b.left() + 59., b.center().y - 11., title, 20., ink);
    fit_text(
        p,
        inset(b, 59., b.height() / 2., b.width() - 82., 24.),
        detail,
        14.,
        if dark { SOFT } else { ink },
    );
    focus(p, b, &response);
    response.clicked()
}

impl Game {
    pub(crate) fn title_screen(&mut self, ui: &Ui, screen: Rect) {
        let p = ui.painter();
        let resume = self.shell.resume.as_deref();
        // Importing a city starts a new copy, never a silent Continue.
        let load = resume.is_some() || self.shell.cities.iter().any(|s| s.source.is_some());
        let height = 383. + if resume.is_some() { 83. } else { 0. } + if load { 53. } else { 0. };
        let r = rect(
            (screen.width() * 0.055).round(),
            (screen.center().y - height / 2.).round(),
            402.,
            height,
        );
        card(p, r);
        let mark = r.min + v(29., 31.);
        for (x, y, dx, dy) in crate::brand::STROKES {
            p.line_segment(
                [mark + v(x, y) * 2., mark + v(dx, dy) * 2.],
                Stroke::new(7., FOAM),
            );
        }
        txt(p, r.left() + 91., r.top() + 43., "ANNEX", 42., PAPER);
        txt(
            p,
            r.left() + 93.,
            r.top() + 77.,
            "City & Households",
            14.,
            SOFT,
        );
        tail(
            p,
            r.right() - 21.,
            r.top() + 77.,
            env!("CARGO_PKG_VERSION"),
            13.,
            SOFT,
        );
        let mut y = 111.;
        if let Some(detail) = resume {
            if start(
                ui,
                inset(r, 18., y, 366., 73.),
                Icon::Play,
                "Continue",
                detail,
                GOLD,
            ) {
                self.resume_latest();
                return;
            }
            y += 83.;
        }
        if start(
            ui,
            inset(r, 18., y, 366., 73.),
            Icon::City,
            "New city",
            "Lay roads and grow a city from scratch",
            if resume.is_none() { GOLD } else { PLATE },
        ) {
            self.new_map();
            return;
        }
        y += 83.;
        if start(
            ui,
            inset(r, 18., y, 366., 73.),
            Icon::Family,
            "New household",
            "Pick a furnished home and play as a resident",
            if resume.is_none() { FOAM } else { PLATE },
        ) {
            self.new_map();
            if let Some(draft) = &mut self.slots.draft {
                draft.start = crate::play::Start::Town;
            }
            self.new_map();
            if !self.shell.title {
                self.switch_mode(true);
            }
            return;
        }
        y += 83.;
        if load {
            if labeled(
                ui,
                inset(r, 18., y, 366., 43.),
                Icon::Storage,
                "Load game",
                false,
            )
            .clicked()
            {
                self.slots.menu = Some(Menu::Load);
            }
            y += 53.;
        }
        if labeled(
            ui,
            inset(r, 18., y, 366., 43.),
            Icon::Floors,
            "Sample cities",
            false,
        )
        .clicked()
        {
            self.samples();
        }
        y += 53.;
        if button(ui, inset(r, 18., y, 178., 37.), "Settings", false) {
            self.slots.menu = Some(Menu::Settings);
        }
        if button(ui, inset(r, 206., y, 178., 37.), "Quit", false) {
            self.slots.exit = crate::save::ExitState::Ready;
        }
    }
}
