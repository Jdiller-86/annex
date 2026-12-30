//! Pause and save controls for household play. Shared settings and save
//! actions live in the shell. The choice of tools stays with the mode.
use super::*;
use crate::hud::Menu;

impl Game {
    pub(crate) fn household_menu(&mut self, ui: &Ui, screen: Rect, menu: Menu) {
        match menu {
            Menu::Pause if self.life.desk.guide.is_some() => self.home_guide(ui, screen),
            Menu::Pause => self.pause_home(ui, screen),
            Menu::Load | Menu::Save => self.slot_choices(ui, screen, menu == Menu::Save),
            Menu::Settings => self.home_settings(ui, screen),
            Menu::Title => unreachable!(),
        }
    }
    fn pause_home(&mut self, ui: &Ui, screen: Rect) {
        let p = ui.painter();
        let r = Rect::from_center_size(screen.center(), v(380., 485.));
        card(p, r);
        let f = self.life.world.as_ref().unwrap().live().unwrap();
        heading(p, r, "Paused");
        tail(p, r.right() - 18., r.top() + 21., "Household", 14., FOAM);
        let here = inset(r, 15., 46., 350., 55.);
        well(p, here);
        let a = f.active();
        let pic = self
            .life
            .desk
            .images
            .portrait(ui.ctx(), a.id, &a.bio, a.outfit());
        face(p, inset(here, 7., 6., 43., 43.), pic, false);
        fit_text(p, inset(here, 58., 3., 277., 25.), a.bio.name(), 16., PAPER);
        fit_text(
            p,
            inset(here, 58., 27., 277., 23.),
            f.address.title(),
            14.,
            SOFT,
        );
        let row = |i: f32| inset(r, 15., 114. + i * 50., 350., 43.);
        if action(ui, row(0.), "Resume", FOAM) {
            self.menu_back();
        }
        if labeled(ui, row(1.), Icon::City, "Manage city", false).clicked() {
            self.switch_mode(false);
            return;
        }
        tail(
            p,
            row(1.).right() - 12.,
            row(1.).center().y,
            "F1",
            14.,
            SOFT,
        );
        if labeled(ui, row(2.), Icon::Book, "How to play", false).clicked() {
            self.life.desk.guide = Some(guide::Guide::new(true));
        }
        tail(p, row(2.).right() - 12., row(2.).center().y, "?", 14., SOFT);
        for (i, title, which) in [
            (3., "Save game", Menu::Save),
            (4., "Load game", Menu::Load),
            (5., "Settings", Menu::Settings),
        ] {
            if button(ui, row(i), title, false) {
                self.show_menu(which);
            }
        }
        divider(p, inset(r, 15., 413., 350., 1.));
        if button(ui, inset(r, 15., 424., 350., 44.), "Quit", false) {
            self.request_close();
        }
    }

    fn slot_choices(&mut self, ui: &Ui, screen: Rect, saving: bool) {
        let p = ui.painter();
        let shown = |c: &&crate::save::SavedCity| !saving || c.slot.is_some() && c.source.is_none();
        let rows = self.shell.cities.iter().filter(shown).count();
        let r = Rect::from_center_size(screen.center(), v(558., 110. + 66. * rows as f32));
        card(p, r);
        heading(p, r, if saving { "Save game" } else { "Load game" });
        if !self.shell.title {
            tail(p, r.right() - 17., r.top() + 20., "Households", 14., FOAM);
        }
        for (i, c) in self.shell.cities.iter().filter(shown).enumerate() {
            let b = inset(r, 14., 48. + i as f32 * 66., 530., 59.);
            let name = c
                .slot
                .map_or_else(|| "Autosave".to_string(), |n| format!("Slot {n}"));
            let current = c.source.is_none() && c.slot == Some(self.slots.current);
            let mut load = false;
            if c.ready || saving {
                let row = plate(ui, b, false);
                load = row.help(format!("{name}   ·   {}", c.detail)).clicked();
            } else {
                well(p, b);
            }
            let tone = if c.ready || saving { PAPER } else { MUTE };
            txt(p, b.left() + 13., b.top() + 16., name, 16., tone);
            let note = if c.source.is_some() {
                "Open a copy from the city edition"
            } else if current {
                "Current slot"
            } else {
                ""
            };
            if !note.is_empty() {
                tail(p, b.right() - 14., b.top() + 16., note, 14., FOAM);
            }
            fit_text(p, inset(b, 13., 29., 506., 24.), &c.detail, 14., SOFT);
            if load {
                self.choose_slot(&c.clone(), saving);
                return;
            }
        }
        if labeled(
            ui,
            rect(r.left() + 14., r.bottom() - 53., 124., 39.),
            Icon::Left,
            "Back",
            false,
        )
        .clicked()
        {
            self.menu_back();
        }
    }

    fn home_settings(&mut self, ui: &Ui, screen: Rect) {
        let p = ui.painter();
        let r = Rect::from_center_size(
            screen.center(),
            v(506., if self.shell.title { 680. } else { 590. }),
        );
        card(p, r);
        heading(p, r, "Settings");
        let mut y = 44.;
        self.settings_rows(!self.shell.title, |name, value| {
            if matches!(name, "Music" | "Autosave") {
                divider(p, inset(r, 16., y + 5., 474., 1.));
                y += 12.;
            }
            let b = inset(r, 16., y, 474., 39.);
            y += 45.;
            txt(p, b.left() + 2., b.center().y, name, 15., PAPER);
            let marked = |x| inset(b, x, 0., 42., 39.);
            let center = inset(b, 286., 0., 140., 39.);
            well(p, center);
            mid(p, center, &value, 15., FOAM);
            let less = icon(
                ui,
                marked(238.),
                Icon::Left,
                false,
                &format!("Previous setting for {name}"),
            );
            let more = icon(
                ui,
                marked(432.),
                Icon::Right,
                false,
                &format!("Next setting for {name}"),
            );
            i32::from(more) - i32::from(less)
        });
        if labeled(
            ui,
            rect(r.left() + 16., r.bottom() - 55., 126., 39.),
            Icon::Left,
            "Back",
            false,
        )
        .clicked()
        {
            self.menu_back();
        }
    }
}

impl Game {
    fn current_home(&self) -> String {
        let f = self.life.family().unwrap();
        format!(
            "{}   ·   {}   ·   {}   ·   {:02}:{:02}",
            f.active().bio.name(),
            f.address.title(),
            self.date(),
            self.hour as u32,
            (self.hour * 60.) as u32 % 60
        )
    }
    pub(crate) fn home_replace(
        &mut self,
        ui: &Ui,
        screen: Rect,
        title: &str,
        warning: &str,
        note: &str,
        confirm: &str,
    ) {
        let p = ui.painter();
        let r = Rect::from_center_size(screen.center(), v(545., 226.));
        card(p, r);
        heading(p, r, title);
        well(p, inset(r, 16., 42., 513., 66.));
        fit_text(
            p,
            inset(r, 28., 47., 489., 24.),
            self.current_home(),
            14.,
            SOFT,
        );
        fit_text(p, inset(r, 28., 73., 489., 27.), warning, 15., GOLD);
        wrap(p, inset(r, 18., 119., 508., 43.), note, 15., PAPER);
        if action(ui, inset(r, 16., 168., 189., 42.), "Cancel", FOAM) {
            self.cancel_replacement();
        } else if button(ui, inset(r, 313., 168., 216., 42.), confirm, false) {
            self.confirm_replacement();
        }
    }

    pub(crate) fn home_close(&mut self, ui: &Ui, screen: Rect) {
        use crate::save::ExitState;
        let p = ui.painter();
        let r = Rect::from_center_size(screen.center(), v(550., 216.));
        card(p, r);
        heading(p, r, "Save changes before leaving?");
        fit_text(
            p,
            inset(r, 17., 43., 515., 26.),
            self.current_home(),
            15.,
            SOFT,
        );
        let choice = format!("Slot {}    ›", self.slots.current);
        if button(ui, inset(r, 16., 88., 105., 42.), choice, false) {
            self.slots.current = self.slots.current % 3 + 1;
            self.slots.exit = ExitState::Confirm(None);
        }
        if let ExitState::Confirm(Some(err)) = &self.slots.exit {
            wrap(
                p,
                inset(r, 135., 78., 397., 67.),
                format!("Save failed. {err}"),
                14.,
                BAD,
            );
        } else {
            txt(
                p,
                r.left() + 137.,
                r.top() + 109.,
                "Your previous save will become the backup.",
                14.,
                SOFT,
            );
        }
        if button(ui, inset(r, 16., 158., 145., 42.), "Keep playing", false) {
            self.slots.exit = ExitState::Playing;
            self.slots.menu = None;
            self.keys.clear();
        } else if button(
            ui,
            inset(r, 170., 158., 188., 42.),
            "Quit without saving",
            false,
        ) {
            self.slots.exit = ExitState::Ready;
        } else if action(ui, inset(r, 367., 158., 167., 42.), "Save and quit", FOAM) {
            self.save_and_leave();
        }
    }
}
