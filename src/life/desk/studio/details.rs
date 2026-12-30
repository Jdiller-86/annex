use super::*;

const FABRIC: &[Rgb] = &[
    [230, 216, 192],
    [168, 163, 153],
    [111, 84, 71],
    [62, 76, 87],
    [72, 103, 112],
    [77, 100, 80],
    [144, 90, 61],
    [172, 124, 60],
    [153, 64, 58],
    [86, 47, 73],
    [54, 62, 91],
    [28, 32, 42],
];
fn rgb([r, g, b]: Rgb) -> Color {
    Color::from_rgb(r, g, b)
}
fn choices<T: Copy + PartialEq>(
    ui: &Ui,
    r: Rect,
    what: &mut T,
    list: &[T],
    name: fn(T) -> &'static str,
    columns: usize,
) {
    let w = (r.width() + 3.) / columns as f32;
    let h = (r.height() + 3.) / list.len().div_ceil(columns) as f32;
    for (k, &val) in list.iter().enumerate() {
        if button(
            ui,
            inset(
                r,
                (k % columns) as f32 * w,
                (k / columns) as f32 * h,
                w - 3.,
                h - 3.,
            ),
            name(val),
            *what == val,
        ) {
            *what = val;
        }
    }
}
fn setting(ui: &Ui, r: Rect, label: &str, amount: &mut u8, max: u8) {
    let p = ui.painter();
    txt(p, r.left(), r.center().y, label, 14., PAPER);
    let line = inset(r, 125., (r.height() - 7.) * 0.5, r.width() - 175., 7.);
    let res = ui
        .interact(
            line.expand2(v(5., 12.)),
            ui.scope_id().with(("studio-setting", label)),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    replay::geometry::observe(&res);
    replay::geometry::describe(&res, label);
    if (res.clicked() || res.dragged())
        && let Some(pos) = res.interact_pointer_pos()
    {
        *amount = (((pos.x - line.left()) / line.width()).clamp(0., 1.) * max as f32).round() as u8;
    }
    let part = *amount as f32 / max as f32;
    meter(p, line, part, FOAM);
    let grip = line.left_center() + v(part * line.width(), 0.);
    let active = res.hovered() || res.dragged() || res.has_focus();
    p.circle_filled(grip, 10., DEEP);
    p.circle_filled(grip, 8., if active { GOLD } else { PAPER });
    if res.has_focus() {
        let dir = ui.input(|i| {
            i.key_pressed(egui::Key::ArrowRight) as i8 - i.key_pressed(egui::Key::ArrowLeft) as i8
        });
        *amount = amount.saturating_add_signed(dir).min(max);
    }
    tail(p, r.right() - 3., r.center().y, *amount, 14., SOFT);
}
fn swatches(
    ui: &Ui,
    r: Rect,
    field: &mut Rgb,
    options: &[Rgb],
    tint: Tint,
    pick: &mut Option<Tint>,
) {
    let p = ui.painter();
    let width = ((r.width() - 147.) / options.len() as f32).min(32.);
    let y = r.center().y;
    txt(p, r.left(), y, tint.label(), 14., PAPER);
    for (i, &tone) in options.iter().enumerate() {
        let b = rect(
            r.left() + 102. + i as f32 * width,
            y - width * 0.5,
            width - 3.,
            width - 2.,
        );
        let choice = hit(ui, b);
        box_fill(p, b, 6, rgb(tone));
        if *field == tone || choice.hovered() {
            rim(p, b, 6, PAPER);
            rim(p, b.shrink(1.), 5, DEEP);
            if *field == tone {
                p.circle_filled(b.center(), 6., DEEP);
                glyph(p, Icon::Check, b.center(), 10., PAPER);
            }
        }
        if choice
            .help(format!(
                "{}   ·   #{:02X}{:02X}{:02X}",
                tint.label(),
                tone[0],
                tone[1],
                tone[2]
            ))
            .clicked()
        {
            *field = tone;
        }
    }
    let custom = rect(r.right() - 39., y - 15., 39., 30.);
    let choose = plate(ui, custom, false);
    box_fill(p, custom.shrink(4.), 0, rgb(*field));
    glyph(
        p,
        Icon::Plus,
        custom.center(),
        19.,
        if field.iter().map(|v| u16::from(*v)).sum::<u16>() > 350 {
            DEEP
        } else {
            PAPER
        },
    );
    if choose.help("Mix any colour").clicked() {
        *pick = Some(tint);
    }
}
fn label(ui: &Ui, r: Rect, y: f32, title: &str) {
    txt(ui.painter(), r.left(), r.top() + y, title, 15., GOLD);
}
fn field(ui: &mut Ui, r: Rect, name: &str, text: &mut String, id: Id) -> bool {
    txt(ui.painter(), r.left(), r.center().y, name, 14., SOFT);
    let edit = egui::TextEdit::singleline(text)
        .id(ui.scope_id().with(("resident", id, name)))
        .char_limit(24)
        .text_color(PAPER)
        .font(FontId::proportional(16.))
        .align(Align::LEFT_CENTER);
    let field = ui.put(inset(r, 103., 0., r.width() - 103., r.height()), edit);
    replay::geometry::observe(&field);
    replay::geometry::describe(&field, name);
    field.has_focus()
}
impl Studio {
    pub(super) fn mix(&mut self, ui: &Ui, r: Rect, tint: Tint) {
        let f = &mut self.roster.draft;
        let k = f.selected_index();
        let color = tint.color(&mut f.members[k].bio.look, self.outfit);
        let p = ui.painter();
        label(ui, r, 12., tint.label());
        let sample = inset(r, 0., 46., r.width(), 132.);
        box_fill(p, sample, 0, rgb(*color));
        rim(p, sample, 0, PAPER);
        for (i, channel) in ["Red", "Green", "Blue"].into_iter().enumerate() {
            setting(
                ui,
                inset(r, 0., 206. + i as f32 * 55., r.width(), 44.),
                channel,
                &mut color[i],
                255,
            );
        }
        let (a, b, c) = (color[0], color[1], color[2]);
        txt(
            p,
            r.left(),
            r.top() + 391.,
            format!("#{a:02X}{b:02X}{c:02X}"),
            16.,
            SOFT,
        );
        if action(
            ui,
            rect(r.left(), r.bottom() - 41., r.width(), 41.),
            "Use this colour",
            FOAM,
        ) {
            self.tint = None;
        }
    }
    pub(super) fn details(&mut self, ui: &mut Ui, r: Rect, images: &mut ImageStore) {
        let width = r.width();
        let p = ui.painter().clone();
        let row = |y: f32, h: f32| inset(r, 0., y, width, h);
        let f = &mut self.roster.draft;
        let index = f.selected_index();
        let m = &mut f.members[index];
        let bio = &mut m.bio;
        let look = &mut bio.look;
        match self.tab {
            0 => {
                self.focused |= field(ui, row(0., 34.), "First name", &mut bio.first, m.id);
                self.focused |= field(ui, row(41., 34.), "Last name", &mut bio.last, m.id);
                self.focused |= field(ui, row(82., 34.), "Pronouns", &mut bio.pronouns, m.id);
                label(ui, r, 149., "Age and build");
                for (k, &stage) in Stage::ALL.iter().enumerate() {
                    let dx = (width + 3.) / 5.;
                    let b = inset(r, k as f32 * dx, 170., dx - 3., 33.);
                    if button(ui, b, stage.name(), stage == Stage::at(bio.age)) {
                        bio.age = [3, 9, 15, 28, 69][k];
                    }
                }
                for (i, (name, val)) in [
                    ("Age", &mut bio.age),
                    ("Height", &mut look.height),
                    ("Frame", &mut look.breadth),
                    ("Build", &mut look.build),
                    ("Hips", &mut look.hips),
                ]
                .into_iter()
                .enumerate()
                {
                    setting(
                        ui,
                        row(214. + i as f32 * 44., 42.),
                        name,
                        val,
                        if i == 0 { 105 } else { 100 },
                    );
                }
                swatches(
                    ui,
                    row(438., 40.),
                    &mut look.skin,
                    SKIN,
                    Tint::Skin,
                    &mut self.tint,
                );
                let b = rect(r.left(), r.bottom() - 39., 211., 35.);
                if labeled(ui, b, Icon::Dice, "Suggest a name", false).clicked() {
                    bio.first = self.dice.pick(FIRST).into();
                    bio.last = self.dice.pick(SURNAMES).into();
                }
                if button(
                    ui,
                    rect(b.right() + 6., b.top(), width - b.width() - 6., b.height()),
                    "Set family ties",
                    false,
                ) {
                    self.reset_tab(5);
                }
            }
            1 => {
                label(ui, r, 10., "Features");
                for (i, (name, value)) in [
                    ("Jaw", &mut look.jaw),
                    ("Cheeks", &mut look.cheeks),
                    ("Nose", &mut look.nose),
                    ("Lips", &mut look.lips),
                    ("Eyebrows", &mut look.eyebrows),
                    ("Eye size", &mut look.eye_size),
                    ("Eye spacing", &mut look.eye_gap),
                ]
                .into_iter()
                .enumerate()
                {
                    setting(ui, row(35. + i as f32 * 45., 40.), name, value, 100);
                }
                swatches(
                    ui,
                    row(365., 38.),
                    &mut look.eye,
                    EYES,
                    Tint::Eye,
                    &mut self.tint,
                );
                swatches(
                    ui,
                    row(411., 38.),
                    &mut look.lip,
                    &[
                        [228, 145, 118],
                        [185, 116, 98],
                        [137, 62, 53],
                        [169, 81, 75],
                        [158, 75, 91],
                        [122, 49, 79],
                        [98, 49, 45],
                        [82, 40, 47],
                    ],
                    Tint::Lip,
                    &mut self.tint,
                );
                let width = (width - 6.) * 0.5;
                if button(
                    ui,
                    inset(r, 0., 469., width, 34.),
                    "Freckles",
                    look.freckles,
                ) {
                    look.freckles = !look.freckles;
                }
                if button(
                    ui,
                    inset(r, width + 6., 469., width, 34.),
                    "Blush",
                    look.blush,
                ) {
                    look.blush = !look.blush;
                }
            }
            2 => {
                label(ui, r, 10., "Hair");
                choices(ui, row(35., 166.), &mut look.hair, Hair::ALL, Hair::name, 4);
                swatches(
                    ui,
                    row(221., 38.),
                    &mut look.hair_tint,
                    HAIR,
                    Tint::Hair,
                    &mut self.tint,
                );
                label(ui, r, 284., "Glasses");
                choices(
                    ui,
                    row(306., 35.),
                    &mut look.glasses,
                    Glasses::ALL,
                    Glasses::name,
                    4,
                );
                if bio.age >= 13 {
                    label(ui, r, 377., "Facial hair");
                    choices(
                        ui,
                        row(400., 79.),
                        &mut look.beard,
                        FacialHair::ALL,
                        FacialHair::name,
                        3,
                    );
                }
                if look.closet[self.outfit as usize].hat != Hat::None {
                    txt(
                        &p,
                        r.left(),
                        r.bottom() - 19.,
                        "The current outfit includes a hat.",
                        14.,
                        GOLD,
                    );
                }
            }
            3 => {
                choices(
                    ui,
                    row(0., 32.),
                    &mut self.outfit,
                    Attire::ALL,
                    Attire::name,
                    5,
                );
                let outfit = &mut look.closet[self.outfit as usize];
                for (k, s) in ["Top", "Bottom", "Footwear", "Hat"].iter().enumerate() {
                    let b = row(47. + k as f32 * 47., 39.);
                    txt(&p, b.left(), b.center().y, s, 14., SOFT);
                    let select = inset(b, 90., 0., width - 90., b.height());
                    match k {
                        0 => cycle(ui, select, &mut outfit.top, Shirt::ALL, Shirt::name),
                        1 => cycle(ui, select, &mut outfit.bottom, Bottom::ALL, Bottom::name),
                        2 => cycle(ui, select, &mut outfit.shoes, Shoe::ALL, Shoe::name),
                        _ => cycle(ui, select, &mut outfit.hat, Hat::ALL, Hat::name),
                    }
                }
                for (k, (t, c)) in [
                    (Tint::Top, &mut outfit.main),
                    (Tint::Bottom, &mut outfit.fabric),
                    (Tint::Foot, &mut outfit.footwear),
                    (Tint::Accent, &mut outfit.accent),
                ]
                .into_iter()
                .enumerate()
                {
                    swatches(
                        ui,
                        row(247. + k as f32 * 43., 40.),
                        c,
                        FABRIC,
                        t,
                        &mut self.tint,
                    );
                }
                let dx = (width + 4.) / 3.;
                for (i, (name, value)) in [
                    ("Earrings", &mut outfit.earrings),
                    ("Watch", &mut outfit.watch),
                    ("Necklace", &mut outfit.necklace),
                ]
                .into_iter()
                .enumerate()
                {
                    if button(
                        ui,
                        inset(r, i as f32 * dx, 438., dx - 4., 32.),
                        name,
                        *value,
                    ) {
                        *value = !*value;
                    }
                }
                if button(
                    ui,
                    inset(r, 0., 486., width * 0.5 - 3., 34.),
                    "Wear now",
                    look.wearing == self.outfit,
                ) {
                    look.wearing = self.outfit;
                }
                if button(
                    ui,
                    inset(r, width * 0.5 + 3., 486., width * 0.5 - 3., 34.),
                    "Copy to all outfits",
                    false,
                ) {
                    look.closet = [*outfit; 5];
                }
            }
            4 => {
                label(ui, r, 10., "Personality   ·   Choose three to five");
                if self.trait_slot >= 3
                    && bio.trait_at(self.trait_slot).is_some()
                    && button(
                        ui,
                        inset(r, width - 110., -4., 110., 26.),
                        "Clear trait",
                        false,
                    )
                {
                    bio.extra_traits[self.trait_slot - 3] = None;
                }
                let dx = (width + 3.) / 5.;
                for i in 0..5 {
                    let b = inset(r, i as f32 * dx, 29., dx - 3., 33.);
                    let t = bio.trait_at(i);
                    let active = i == self.trait_slot;
                    let res = plate(ui, b, active);
                    mid(
                        &p,
                        b,
                        t.map_or("+ Optional", Trait::name),
                        13.,
                        if active { DEEP } else { PAPER },
                    );
                    if res.clicked() {
                        self.trait_slot = i;
                        if let Some(t) = t {
                            self.trait_page = t as usize / 16;
                        }
                        self.error = None;
                    }
                }
                let dx = (width + 3.) / 4.;
                for (i, title) in ["Basics", "Interests", "Company", "Habits"]
                    .into_iter()
                    .enumerate()
                {
                    if button(
                        ui,
                        inset(r, i as f32 * dx, 71., dx - 3., 29.),
                        title,
                        self.trait_page == i,
                    ) {
                        self.trait_page = i;
                    }
                }
                let mut sample = bio.trait_at(self.trait_slot);
                for (i, &t) in Trait::ALL
                    .chunks(16)
                    .nth(self.trait_page)
                    .unwrap()
                    .iter()
                    .enumerate()
                {
                    let b = inset(
                        r,
                        (i % 4) as f32 * dx,
                        106. + (i / 4) as f32 * 33.,
                        dx - 3.,
                        30.,
                    );
                    let slot = (0..5).find(|&k| bio.trait_at(k) == Some(t));
                    let conflict = (0..5)
                        .filter(|&j| j != self.trait_slot)
                        .filter_map(|j| bio.trait_at(j))
                        .find(|&v| t.conflicts(v));
                    let res = plate(ui, b, slot.is_some());
                    mid(
                        &p,
                        b,
                        t.name(),
                        13.5,
                        if slot.is_some() {
                            DEEP
                        } else if conflict.is_some() {
                            SOFT
                        } else {
                            PAPER
                        },
                    );
                    if res.hovered() {
                        sample = Some(t);
                        if let Some(v) = conflict {
                            res.clone()
                                .help(format!("Select {} to replace it", v.name()));
                        }
                    }
                    if res.clicked() {
                        if let Some(k) = slot {
                            self.trait_slot = k;
                            self.error = None;
                        } else {
                            self.error = bio.assign_trait(self.trait_slot, t).err();
                        }
                        sample = Some(t);
                    }
                }
                if let Some(t) = sample {
                    txt(&p, r.left(), r.top() + 248., t.name(), 14., BLUE);
                    tail(
                        &p,
                        r.right(),
                        r.top() + 248.,
                        format!("Faster learning  ·  {}", t.talent().name()),
                        13.,
                        SOFT,
                    );
                    wrap(&p, row(261., 38.), t.hint(), 13.5, PAPER);
                } else {
                    wrap(
                        &p,
                        row(248., 45.),
                        "Select a trait above or leave this space open.",
                        14.,
                        SOFT,
                    );
                }
                label(ui, r, 307., "Ambition");
                cycle(ui, row(331., 39.), &mut bio.dream, Dream::ALL, Dream::name);
                wrap(&p, row(386., 57.), bio.dream.tip(), 14.5, SOFT);
                if labeled(ui, row(465., 34.), Icon::Dice, "Surprise me", false).clicked() {
                    let fresh = Profile::new(&mut self.dice, bio.age);
                    bio.dream = fresh.dream;
                    bio.traits = fresh.traits;
                    bio.extra_traits = fresh.extra_traits;
                    self.trait_slot = 0;
                    self.trait_page = bio.traits[0] as usize / 16;
                    self.error = None;
                }
            }
            _ => {
                let observer = f.active().bio.first.clone();
                label(ui, r, 12., "Family and relationships");
                wrap(
                    &p,
                    row(32., 49.),
                    format!(
                        "How does {observer} know each person? Changing a tie resets the pair’s relationship scores."
                    ),
                    14.,
                    SOFT,
                );
                let mut change = None;
                let choices = Kin::ALL;
                for (i, q) in f.members.iter().filter(|q| q.id != f.selected).enumerate() {
                    let b = row(89. + 62. * i as f32, 57.);
                    let image = images.portrait(ui.ctx(), q.id, &q.bio, q.bio.look.wearing);
                    face(&p, inset(b, 0., 2., 51., 51.), image, false);
                    fit_text(
                        &p,
                        inset(b, 63., 2., width - 303., 26.),
                        q.bio.name(),
                        15.,
                        PAPER,
                    );
                    txt(
                        &p,
                        b.left() + 63.,
                        b.top() + 39.,
                        format!("Age {}", q.bio.age),
                        13.,
                        SOFT,
                    );
                    let mut kin = f.active().bond(q.id).map_or(Kin::Stranger, |b| b.relation);
                    let valid: Vec<_> = choices
                        .iter()
                        .copied()
                        .filter(|&k| k == kin || f.can_relate(f.selected, q.id, k).is_ok())
                        .collect();
                    let old = kin;
                    cycle(
                        ui,
                        inset(b, width - 237., 10., 237., 37.),
                        &mut kin,
                        &valid,
                        Kin::name,
                    );
                    if kin != old {
                        change = Some((q.id, kin));
                    }
                }
                if let Some((who, relation)) = change {
                    self.error = f.edit_relationship(f.selected, who, relation).err();
                }
            }
        }
    }
}
fn cycle<T: Copy + PartialEq>(
    ui: &Ui,
    r: Rect,
    current: &mut T,
    items: &[T],
    name: fn(T) -> &'static str,
) {
    let index = items.iter().position(|x| *x == *current).unwrap_or(0);
    well(ui.painter(), r);
    if icon(
        ui,
        inset(r, 0., 0., 36., r.height()),
        Icon::Left,
        false,
        "Previous",
    ) {
        *current = items[(index + items.len() - 1) % items.len()];
    }
    if icon(
        ui,
        inset(r, r.width() - 36., 0., 36., r.height()),
        Icon::Right,
        false,
        "Next",
    ) {
        *current = items[(index + 1) % items.len()];
    }
    mid(ui.painter(), r, name(*current), 14., PAPER);
}
