//! The portrait, dressing view and room model all consume Profile. The
//! editor holds a draft roster until the entire household can be committed.
mod details;
mod rack;
mod ties;
use super::*;
use crate::land::hash;
use model::StudioView;
use ties::Edit;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tint {
    Skin,
    Hair,
    Eye,
    Lip,
    Shadow,
    Streak,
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
            Self::Shadow => "Eye shadow",
            Self::Streak => "Highlights",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Foot => "Shoes",
            Self::Accent => "Trim",
        }
    }
    fn color(self, l: &mut Look, outfit: Attire) -> &mut Rgb {
        if matches!(self, Self::Shadow | Self::Streak) && l.face.is_none() {
            l.face = Some(l.features());
        }
        let c = &mut l.closet[outfit as usize];
        match self {
            Self::Skin => &mut l.skin,
            Self::Hair => &mut l.hair_tint,
            Self::Eye => &mut l.eye,
            Self::Lip => &mut l.lip,
            Self::Shadow => &mut l.face.as_mut().unwrap().shadow_tint,
            Self::Streak => &mut l.face.as_mut().unwrap().streak,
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
    face_page: usize,
    style_page: usize,
    patterns: bool,
    style: StudioView,
    outfit: Attire,
    tint: Option<Tint>,
    dice: Dice,
    error: Option<&'static str>,
    separating: bool,
    relative: Option<Id>,
    trait_slot: usize,
    trait_page: usize,
    original: Vec<(Id, Profile)>,
    focused: bool,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    grouped: bool,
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
            face_page: 0,
            style_page: 0,
            patterns: false,
            style: StudioView::default(),
            outfit,
            tint: None,
            dice: Dice(seed),
            error: None,
            separating: false,
            relative: None,
            trait_slot: 0,
            trait_page: 0,
            focused: false,
            undo: vec![],
            redo: vec![],
            grouped: false,
        }
    }
    pub(super) fn orbit(&mut self, angle: f32, close: bool) {
        let tab = if close { 1 } else { 3 };
        if self.tab != tab {
            self.reset_tab(tab);
        }
        self.style = StudioView { angle, close };
    }
    fn reset_tab(&mut self, n: usize) {
        self.patterns = false;
        if n != self.tab {
            self.face_page = 0;
            self.style_page = 0;
        }
        self.tab = n;
        self.relative = None;
        self.tint = None;
        self.style.close = matches!(n, 1 | 2) || n == 3 && self.style_page == 3;
        self.separating = false;
        self.error = None;
    }
    fn select(&mut self, id: Id) {
        self.grouped = false;
        self.roster.draft.selected = id;
        self.patterns = false;
        self.relative = None;
        self.tint = None;
        self.outfit = self.roster.draft.active().bio.look.wearing;
        self.trait_slot = 0;
        self.trait_page = 0;
        self.error = None;
        self.separating = false;
    }
    pub(super) fn back(&mut self) -> bool {
        if self.tint.take().is_some() || self.relative.take().is_some() {
            return true;
        }
        if std::mem::take(&mut self.patterns) {
            return true;
        }
        if self.separating {
            self.separating = false;
            self.error = None;
            return true;
        }
        false
    }
    fn restore(&mut self, back: bool) {
        let f = &mut self.roster.draft;
        let (past, future) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        if let Some(k) = past.iter().rposition(|entry| entry.affects(f.selected)) {
            let mut step = past.remove(k);
            step.swap(f, &mut self.outfit);
            future.push(step);
            self.error = None;
            self.grouped = false;
        }
    }
    fn remember(&mut self, ui: &Ui, old: Profile) {
        let m = self.roster.draft.active();
        if m.bio != old {
            if !self.grouped {
                if self.undo.len() >= 96 {
                    self.undo.remove(0);
                }
                self.undo.push(Edit::Profile(m.id, Box::new(old)));
            }
            self.redo.retain(|entry| !entry.affects(m.id));
            self.grouped = true;
        }
        // Treat one drag or one name edit as a single change.
        if !ui.input(|i| i.pointer.primary_down()) && !self.focused {
            self.grouped = false;
        }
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
        heading(
            &p,
            r,
            if self.roster.creating {
                "Create a household"
            } else {
                "Edit household"
            },
        );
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
        let editing_text = self.focused;
        self.focused = false;
        self.people(ui, people, images);
        let id = self.roster.draft.active().id;
        for (x, symbol, text, back) in [
            (0., Icon::Undo, "Undo", true),
            (92., Icon::Redo, "Redo", false),
        ] {
            let cell = inset(r, 194. + x, 6., 88., 32.);
            let keys = if back { "Ctrl Z" } else { "Ctrl Y" };
            let can = if back { &self.undo } else { &self.redo }
                .iter()
                .any(|e| e.affects(id));
            if can {
                let cmd = labeled(ui, cell, symbol, text, false).help(format!(
                    "{text} last change to {}   ·   {keys}",
                    self.roster.draft.active().bio.first
                ));
                if cmd.clicked()
                    || (!editing_text
                        && ui.input(|i| {
                            i.modifiers.command
                                && i.key_pressed(if back { egui::Key::Z } else { egui::Key::Y })
                        }))
                {
                    self.restore(back);
                }
            } else {
                disabled(
                    ui,
                    cell,
                    text,
                    if back {
                        "No changes for this person"
                    } else {
                        "No changes to redo"
                    },
                );
            }
        }
        let old = self.roster.draft.active().bio.clone();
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
        if self.tab == 3 {
            let i = self.outfit as usize;
            let f = &mut self.roster.draft;
            let k = f.selected_index();
            f.members[k].bio.look.closet[i].recolored(old.look.closet[i]);
        }
        self.portrait(ui, portrait, images);
        self.remember(ui, old);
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
                if self.style.close {
                    "Select the eyes, lips, jaw or hair to edit. Drag to turn."
                } else {
                    "Select hair, face or clothes on the portrait to edit. Drag to turn."
                },
                14.,
                SOFT,
            );
        }
        if let Err(msg) = valid {
            disabled(ui, right, "Check household", msg);
        } else if action(
            ui,
            right,
            if self.roster.creating {
                "Move in"
            } else {
                "Apply household"
            },
            GOLD,
        ) {
            answer = Some(true);
        }
        (answer, self.focused)
    }
    fn people(&mut self, ui: &Ui, r: Rect, images: &mut ImageStore) {
        let p = ui.painter();
        let f = &self.roster.draft;
        let people = f.members.len();
        let max = people + f.extra as usize;
        let mini = format!("Household     {people} / {max}");
        txt(p, r.left() + 10., r.top() + 15., mini, 14., SOFT);
        let can_add = people < max;
        let room = if can_add { 170. } else { 129. };
        let pitch = ((r.height() - room) / LIMIT as f32).min(73.);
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
        if can_add {
            let child = add;
            let add = add.translate(v(0., -41.));
            let adult = self.roster.draft.active();
            let choose_child = if adult.bio.stage().adult() {
                labeled(ui, child, Icon::Family, "Add child", false)
                    .help(format!("Add a child of {}", adult.bio.first))
                    .clicked()
            } else {
                disabled(ui, child, "Add child", "Select an adult to add their child");
                false
            };
            let choose_other = labeled(ui, add, Icon::Plus, "Add person", false).clicked();
            if choose_other || choose_child {
                let result = if choose_child {
                    self.roster.add_child(&mut self.dice)
                } else {
                    let mut profile = Profile::new(&mut self.dice, 24);
                    profile.last = self.roster.draft.active().bio.last.clone();
                    self.roster.add(profile)
                };
                match result {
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
        if self.roster.creating {
            if people == 1 {
                disabled(ui, sep, "Remove person", "Keep at least one person");
            } else if self.separating {
                if action(ui, sep, "Confirm removal", BAD) {
                    let removed = self.roster.draft.selected;
                    if let Err(reason) = self.roster.remove_draft_member() {
                        self.error = Some(reason);
                    } else {
                        self.removed(removed);
                    }
                }
            } else if labeled(ui, sep, Icon::Close, "Remove person", false).clicked() {
                self.separating = true;
            }
        } else if people > 1 {
            if self.separating {
                if action(ui, sep, "Confirm move out", BAD) {
                    let removed = self.roster.draft.selected;
                    self.error = self.roster.separate().err();
                    self.separating = false;
                    if self.error.is_none() {
                        self.removed(removed);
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
    fn removed(&mut self, who: Id) {
        self.undo.retain(|e| !e.affects(who));
        self.redo.retain(|e| !e.affects(who));
        self.original.retain(|p| p.0 != who);
        self.select(self.roster.draft.selected);
    }
    fn portrait(&mut self, ui: &Ui, r: Rect, images: &mut ImageStore) {
        let p = ui.painter();
        let m = self.roster.draft.active();
        let photo = inset(r, 6., 6., r.width() - 12., r.height() - 105.);
        // The face view fills the frame. Crop at the sides of the studio
        // instead of suspending the bust halfway up the backdrop.
        theme::shade(
            p,
            photo,
            Color::from_rgb(147, 184, 191),
            Color::from_rgb(222, 227, 205),
        );
        let spin = ui
            .interact(
                photo,
                ui.scope_id().with("turn-character"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab);
        replay::geometry::observe(&spin);
        replay::geometry::describe(&spin, "Drag to turn, click to edit");
        if spin.dragged() {
            self.style.angle += ui.input(|i| i.pointer.delta().x) * 0.014;
        }
        let (image, pending) = images.dress(ui.ctx(), m.id, &m.bio, self.outfit, self.style);
        let aspect = if self.style.close { 1. } else { 480. / 912. };
        let w = if self.style.close {
            photo.height().max(photo.width())
        } else {
            (photo.height() * aspect).min(photo.width())
        };
        let dst = Rect::from_center_size(
            pt(photo.center().x, photo.bottom() - w / aspect * 0.5),
            v(w, w / aspect),
        );
        let studio = p.with_clip_rect(photo);
        if !self.style.close {
            for k in 0..12 {
                let t = k as f32 / 12.;
                studio.add(egui::epaint::EllipseShape::filled(
                    pt(dst.center().x, dst.bottom() - dst.height() * 0.039),
                    v(
                        dst.width() * (0.165 + t * 0.21),
                        dst.height() * (0.003 + t * 0.029),
                    ),
                    Color::from_black_alpha(7),
                ));
            }
        }
        if let Some(image) = image {
            studio.image(image, dst, uv(), Color::WHITE);
        }
        if pending {
            let spot = if image.is_some() {
                photo.left_top() + v(58., 21.)
            } else {
                photo.center()
            };
            let status = Rect::from_center_size(spot, v(102., 28.));
            box_fill(&studio, status, 7, DEEP);
            mid(&studio, status, "Updating…", 14., PAPER);
        }
        // The same model is the way into face, hair and wardrobe editing.
        // A drag always orbits, even if it starts on a feature.
        if !spin.dragged()
            && let Some(pos) = spin.hover_pos().or_else(|| spin.interact_pointer_pos())
        {
            let u = (pos.x - dst.center().x).abs() / dst.width();
            let t = (pos.y - dst.top()) / dst.height();
            let (hair, chin, half) = if self.style.close {
                (0.30, 0.66, 0.25)
            } else {
                (0.106, 0.209, 0.15)
            };
            use model::Feature;
            let feature = if self.style.close && image.is_some() {
                let at = (pos - dst.min) / dst.size();
                images.facial_feature(glam::vec2(at.x, at.y))
            } else {
                None
            };
            let over = if let Some(hit) = feature {
                Some(match hit {
                    Feature::Eyes => (1, 2, "Eyes & brows"),
                    Feature::Mouth => (1, 3, "Nose & lips"),
                    Feature::Shape => (1, 1, "Face shape"),
                })
            } else if t < 0.02 || t > 0.99 || u > if t < chin { half } else { 0.33 } {
                None
            } else if t < hair || self.style.close && t < chin && self.style.angle.cos() < 0. {
                Some((2, 0, "Hair"))
            } else if t < chin {
                Some((1, 0, "Face"))
            } else if !self.style.close && t > 0.874 {
                Some((3, 2, "Shoes"))
            } else if !self.style.close && t > 0.51 {
                Some((3, 1, "Bottoms"))
            } else {
                Some((3, 0, "Tops"))
            };
            if let Some((tab, page, title)) = over {
                let guide = rect(photo.left() + 10., photo.top() + 10., 145., 30.);
                box_fill(p, guide, 9, DEEP);
                mid(
                    p,
                    guide,
                    format!("Edit {}", title.to_lowercase()),
                    14.,
                    FOAM,
                );
                if spin.clicked() {
                    self.reset_tab(tab);
                    match tab {
                        1 => self.face_page = page,
                        3 => {
                            self.style_page = page;
                            self.style.close = false;
                        }
                        _ => self.style_page = 0,
                    }
                }
            }
        }
        let width = photo.width();
        let x = photo.left();
        let y = photo.bottom() + 7.;
        let cmd = |x0, w| rect(x + x0, y, w, 36.);
        if icon(ui, cmd(0., 36.), Icon::Left, false, "Turn left") {
            self.style.angle -= std::f32::consts::FRAC_PI_4;
        }
        if icon(ui, cmd(40., 36.), Icon::Right, false, "Turn right") {
            self.style.angle += std::f32::consts::FRAC_PI_4;
        }
        if icon(ui, cmd(80., 36.), Icon::Reset, false, "Face forward") {
            self.style.angle = StudioView::default().angle;
        }
        let full = self.style.close;
        let w = (width - 124.) * 0.5;
        if button(
            ui,
            cmd(120., w),
            if full { "Full body" } else { "Zoom in" },
            false,
        ) {
            self.style.close = !full;
        }
        if labeled(ui, cmd(124. + w, w), Icon::Dice, "New look", false)
            .help("Randomize appearance and clothes")
            .clicked()
        {
            let i = self.roster.draft.selected_index();
            let m = &mut self.roster.draft.members[i];
            m.bio.look = Look::new(&mut self.dice, m.bio.age);
            self.outfit = m.bio.look.wearing;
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

#[test]
fn inspecting_an_earlier_save_preserves_its_face_until_the_player_edits_it() {
    let g = crate::life::tests::town();
    let mut r = Roster::open(g.life.world.as_ref().unwrap()).unwrap();
    r.draft.members[0].bio.look.face = None;
    let old = r.draft.active().bio.clone();
    let mut studio = Studio::new(r);
    let mut images = ImageStore::default();
    let ctx = egui::Context::default();
    for page in 0..5 {
        studio.tab = 1;
        studio.face_page = page;
        let _ = ctx.run_ui(Default::default(), |ui| {
            studio.details(ui, rect(0., 0., 505., 553.), &mut images);
        });
    }
    assert!(studio.roster.draft.active().bio == old);
    let mut edited = old.look.clone();
    *Tint::Streak.color(&mut edited, studio.outfit) = [9, 17, 81];
    let mut expected = old.look.features();
    expected.streak = [9, 17, 81];
    assert!(edited.face == Some(expected));
}
