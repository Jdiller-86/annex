//! The portrait, dressing view and room model all consume Profile. The
//! editor holds a draft roster until the entire household can be committed.
mod details;
use super::*;
use crate::land::hash;
use model::StudioView;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tint {
    Skin,
    Hair,
    Eye,
    Lip,
    Top,
    Bottom,
    Foot,
    Accent,
}
impl Tint {
    fn label(self) -> &'static str {
        match self {
            Self::Skin => "Skin tone",
            Self::Hair => "Hair colour",
            Self::Eye => "Eyes",
            Self::Lip => "Lip tone",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Foot => "Shoes",
            Self::Accent => "Trim",
        }
    }
    fn color(self, l: &mut Look, outfit: Attire) -> &mut Rgb {
        let c = &mut l.closet[outfit as usize];
        match self {
            Self::Skin => &mut l.skin,
            Self::Hair => &mut l.hair_tint,
            Self::Eye => &mut l.eye,
            Self::Lip => &mut l.lip,
            Self::Top => &mut c.main,
            Self::Bottom => &mut c.fabric,
            Self::Foot => &mut c.footwear,
            Self::Accent => &mut c.accent,
        }
    }
}
pub(super) struct Studio {
    pub(super) roster: Roster,
    tab: usize,
    style: StudioView,
    outfit: Attire,
    tint: Option<Tint>,
    dice: Dice,
    error: Option<&'static str>,
    separating: bool,
    trait_slot: usize,
    trait_page: usize,
    original: Vec<(Id, Profile)>,
    focused: bool,
}
impl Studio {
    pub(super) fn new(roster: Roster) -> Self {
        let original = roster
            .draft
            .members
            .iter()
            .map(|p| (p.id, p.bio.clone()))
            .collect();
        let seed = hash((roster.now ^ roster.next) as u32);
        let outfit = roster.draft.active().bio.look.wearing;
        Self {
            roster,
            original,
            tab: 0,
            style: StudioView::default(),
            outfit,
            tint: None,
            dice: Dice(seed),
            error: None,
            separating: false,
            trait_slot: 0,
            trait_page: 0,
            focused: false,
        }
    }
    fn reset_tab(&mut self, n: usize) {
        self.tab = n;
        self.tint = None;
        self.style.close = matches!(n, 1 | 2);
        self.separating = false;
        self.error = None;
    }
    fn select(&mut self, id: Id) {
        self.roster.draft.selected = id;
        self.outfit = self.roster.draft.active().bio.look.wearing;
        self.trait_slot = 0;
        self.trait_page = 0;
        self.error = None;
        self.separating = false;
    }
    pub(super) fn show(&mut self, ui: &mut Ui, images: &mut ImageStore) -> (Option<bool>, bool) {
        let p = ui.painter().clone();
        let bounds = ui.max_rect();
        theme::veil(&p, bounds);
        let size = v(
            (bounds.width() - 38.).min(1220.),
            (bounds.height() - 28.).min(825.),
        );
        let r = Rect::from_center_size(bounds.center(), size);
        card(&p, r);
        heading(&p, r, "Edit household");
        tail(
            &p,
            r.right() - 15.,
            r.top() + 19.,
            self.roster.draft.address.title(),
            14.,
            PAPER,
        );
        let height = r.height() - 105.;
        let people = inset(r, 11., 44., 174., height);
        let width = (r.width() * 0.32).clamp(315., 401.);
        let portrait = inset(r, 194., 44., width, height);
        let details = inset(r, 203. + width, 44., r.width() - 215. - width, height);
        for b in [people, portrait, details] {
            well(&p, b);
        }
        self.focused = false;
        self.people(ui, people, images);
        let tabs = ["Identity", "Face", "Hair", "Clothes", "Traits", "Family"];
        let dx = (details.width() - 11.) / tabs.len() as f32;
        for (j, title) in tabs.iter().enumerate() {
            if button(
                ui,
                inset(details, 7. + j as f32 * dx, 7., dx - 3., 33.),
                title,
                self.tab == j,
            ) {
                self.reset_tab(j);
            }
        }
        let controls = inset(
            details,
            16.,
            57.,
            details.width() - 32.,
            details.height() - 72.,
        );
        if let Some(tint) = self.tint {
            self.mix(ui, controls, tint);
        } else {
            self.details(ui, controls, images);
        }
        self.portrait(ui, portrait, images);
        let bottom = rect(r.left() + 12., r.bottom() - 50., r.width() - 24., 38.);
        let mut answer = None;
        if button(ui, inset(bottom, 0., 0., 131., 38.), "Cancel", false) {
            answer = Some(false);
        }
        let valid = self.roster.verify();
        let right = inset(bottom, bottom.width() - 209., 0., 209., 38.);
        let center = inset(bottom, 144., 0., bottom.width() - 366., 38.);
        if let Some(e) = self.error.or_else(|| valid.err()) {
            fit_text(&p, center, e, 14., BAD);
        } else {
            fit_text(
                &p,
                center,
                "Your city is paused. Applying changes updates everyone together.",
                14.,
                SOFT,
            );
        }
        if let Err(msg) = valid {
            disabled(ui, right, "Check household", msg);
        } else if action(ui, right, "Apply household", GOLD) {
            answer = Some(true);
        }
        (answer, self.focused)
    }
    fn people(&mut self, ui: &Ui, r: Rect, images: &mut ImageStore) {
        let p = ui.painter();
        let f = &self.roster.draft;
        let people = f.members.len();
        let max = people + f.extra as usize;
        let mini = format!("PEOPLE     {people} / {max}");
        txt(p, r.left() + 10., r.top() + 15., mini, 11.5, SOFT);
        let pitch = ((r.height() - 129.) / LIMIT as f32).min(73.);
        let mut selected = None;
        for (i, m) in f.members.iter().enumerate() {
            let b = inset(r, 6., 29. + i as f32 * pitch, r.width() - 12., pitch - 4.);
            let active = m.id == f.selected;
            let choose = plate(ui, b, active);
            let image = images.portrait(ui.ctx(), m.id, &m.bio, m.bio.look.wearing);
            let size = b.height() - 6.;
            face(p, inset(b, 3., 3., size, size), image, active);
            fit_text(
                p,
                inset(
                    b,
                    size + 11.,
                    b.height() * 0.5 - 22.,
                    b.width() - size - 14.,
                    23.,
                ),
                &m.bio.first,
                14.5,
                if active { DEEP } else { PAPER },
            );
            fit_text(
                p,
                inset(b, size + 11., b.height() * 0.5, b.width() - size - 14., 21.),
                m.bio.stage().name(),
                13.,
                if active { CARD } else { SOFT },
            );
            if choose.clicked() {
                selected = Some(m.id);
            }
        }
        if let Some(id) = selected {
            self.select(id);
        }
        let add = rect(r.left() + 7., r.bottom() - 86., r.width() - 14., 35.);
        let sep = add.translate(v(0., 41.));
        if people < max {
            if labeled(ui, add, Icon::Plus, "Add person", false).clicked() {
                let mut profile = Profile::new(&mut self.dice, 24);
                profile.last = self.roster.draft.active().bio.last.clone();
                match self.roster.add(profile) {
                    Ok(()) => {
                        let id = self.roster.draft.members.last().unwrap().id;
                        self.original
                            .push((id, self.roster.draft.members.last().unwrap().bio.clone()));
                        self.select(id);
                        self.reset_tab(0);
                    }
                    Err(e) => self.error = Some(e),
                }
            }
        } else {
            disabled(
                ui,
                add,
                "Household full",
                "Choose a home with more room before adding people",
            );
        }
        if people > 1 {
            if self.separating {
                if action(ui, sep, "Confirm move out", BAD) {
                    self.error = self.roster.separate().err();
                    self.separating = false;
                    if self.error.is_none() {
                        self.select(self.roster.draft.selected);
                    }
                }
                self.error.get_or_insert(
                    "This person will become a neighbour. Select them again to cancel.",
                );
            } else if labeled(ui, sep, Icon::Move, "Move out", false).clicked() {
                self.separating = true;
            }
        } else {
            disabled(
                ui,
                sep,
                "Move out",
                "There must be an adult at this address",
            );
        }
    }
    fn portrait(&mut self, ui: &Ui, r: Rect, images: &mut ImageStore) {
        let p = ui.painter();
        let m = self.roster.draft.active();
        let photo = inset(r, 6., 6., r.width() - 12., r.height() - 105.);
        theme::shade(
            p,
            photo,
            Color::from_rgb(88, 117, 135),
            Color::from_rgb(191, 200, 191),
        );
        let spin = ui
            .interact(photo, ui.scope_id().with("turn-character"), Sense::drag())
            .on_hover_cursor(egui::CursorIcon::Grab);
        if spin.dragged() {
            self.style.angle += ui.input(|i| i.pointer.delta().x) * 0.014;
        }
        let image = images.dress(ui.ctx(), &m.bio, self.outfit, self.style);
        let aspect = if self.style.close { 1. } else { 480. / 912. };
        let w = (photo.height() * aspect).min(photo.width());
        let dst = Rect::from_center_size(photo.center(), v(w, w / aspect));
        if !self.style.close {
            p.add(egui::epaint::EllipseShape::filled(
                pt(dst.center().x, dst.bottom() - dst.height() * 0.074),
                v(dst.width() * 0.34, dst.height() * 0.025),
                Color::from_black_alpha(47),
            ));
        }
        p.image(image, dst, uv(), Color::WHITE);
        let width = photo.width();
        let x = photo.left();
        let y = photo.bottom() + 7.;
        let cmd = |x0, w| rect(x + x0, y, w, 33.);
        if icon(ui, cmd(0., 37.), Icon::Left, false, "Turn left") {
            self.style.angle -= std::f32::consts::FRAC_PI_4;
        }
        if icon(ui, cmd(40., 37.), Icon::Right, false, "Turn right") {
            self.style.angle += std::f32::consts::FRAC_PI_4;
        }
        if icon(
            ui,
            cmd(80., 37.),
            Icon::Zoom,
            self.style.close,
            "Face or full body",
        ) {
            self.style.close = !self.style.close;
        }
        if icon(ui, cmd(120., 37.), Icon::Reset, false, "Face forward") {
            self.style.angle = StudioView::default().angle;
        }
        if labeled(ui, cmd(160., width - 160.), Icon::Dice, "New look", false).clicked() {
            let i = self.roster.draft.selected_index();
            let m = &mut self.roster.draft.members[i];
            m.bio.look = Look::new(&mut self.dice, m.bio.age);
        }
        let m = self.roster.draft.active();
        fit_text(
            p,
            rect(x + 4., y + 38., width - 115., 38.),
            m.bio.name(),
            16.,
            GOLD,
        );
        if button(
            ui,
            rect(photo.right() - 103., y + 42., 103., 30.),
            "Reset edits",
            false,
        ) && let Some((_, original)) = self.original.iter().find(|p| p.0 == m.id)
        {
            let i = self.roster.draft.selected_index();
            self.roster.draft.members[i].bio = original.clone();
            self.outfit = original.look.wearing;
            self.error = None;
        }
    }
}
