use super::rack::Rack;
use super::*;
use model::Sample;

const LIPS: &[Rgb] = &[
    [228, 145, 118],
    [185, 116, 98],
    [137, 62, 53],
    [169, 81, 75],
    [158, 75, 91],
    [122, 49, 79],
    [98, 49, 45],
    [82, 40, 47],
];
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
fn pages(ui: &Ui, row: Rect, labels: &[&str], page: &mut usize) -> bool {
    let dx = (row.width() + 4.) / labels.len() as f32;
    *page = (*page).min(labels.len() - 1);
    for (i, &label) in labels.iter().enumerate() {
        let b = inset(row, i as f32 * dx, 0., dx - 4., row.height());
        if button(ui, b, label, i == *page) {
            *page = i;
            return true;
        }
    }
    false
}
fn setting(ui: &Ui, r: Rect, label: &str, amount: &mut u8, max: u8) {
    let p = ui.painter();
    txt(p, r.left(), r.center().y, label, 14., PAPER);
    let (x, vw) = if r.width() > 400. {
        (125., 50.)
    } else {
        (92., 36.)
    };
    let line = inset(r, x, (r.height() - 7.) * 0.5, r.width() - x - vw, 7.);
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
        let mut features = look.features();
        let initial = features;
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
                let side = (width - 24.) * 0.5;
                let adult = Stage::at(bio.age).adult();
                for (i, (name, val)) in [
                    ("Age", &mut bio.age),
                    ("Height", &mut look.height),
                    ("Frame", &mut features.frame),
                    ("Build", &mut look.build),
                    ("Shoulders", &mut look.breadth),
                    ("Hips", &mut look.hips),
                    ("Muscle tone", &mut features.tone),
                    ("Chest", &mut features.chest),
                ]
                .into_iter()
                .enumerate()
                {
                    if !adult && i >= 6 {
                        continue;
                    }
                    let slot = inset(
                        r,
                        (i % 2) as f32 * (side + 24.),
                        214. + (i / 2) as f32 * 50.,
                        side,
                        43.,
                    );
                    setting(ui, slot, name, val, if i == 0 { 105 } else { 100 });
                }
                if !adult {
                    txt(
                        &p,
                        r.left(),
                        r.top() + 385.,
                        "Body proportions change as they grow.",
                        14.,
                        SOFT,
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
                let mut left = 0.;
                for (i, (name, share)) in [
                    ("Faces", 0.16),
                    ("Shape", 0.17),
                    ("Eyes & brows", 0.25),
                    ("Nose & lips", 0.23),
                    ("Makeup", 0.19),
                ]
                .iter()
                .enumerate()
                {
                    let dx = (width + 4.) * share;
                    if button(
                        ui,
                        inset(r, left, 0., dx - 4., 35.),
                        name,
                        self.face_page == i,
                    ) {
                        self.face_page = i;
                    }
                    left += dx;
                }
                match self.face_page {
                    0 => {
                        let current = FaceStyle::read(look, &features);
                        if let Some(style) = Rack::new(ui, images, row(49., r.height() - 95.))
                            .faces(current, look.skin)
                        {
                            style.apply(look, &mut features);
                        }
                        mid(
                            &p,
                            row(r.height() - 39., 36.),
                            "Change the features and keep your colours, hair and outfit.",
                            14.,
                            SOFT,
                        );
                    }
                    1 => {
                        label(ui, r, 64., "Features");
                        for (i, (name, val)) in [
                            ("Face length", &mut features.length),
                            ("Face width", &mut features.width),
                            ("Jaw", &mut look.jaw),
                            ("Chin", &mut features.chin),
                            ("Cheeks", &mut look.cheeks),
                            ("Ears", &mut features.ears),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            setting(ui, row(87. + i as f32 * 46., 42.), name, val, 100);
                        }
                        if button(ui, row(375., 36.), "Freckles", look.freckles) {
                            look.freckles = !look.freckles;
                        }
                        label(ui, r, 447., "Complexion");
                        swatches(
                            ui,
                            row(469., 40.),
                            &mut look.skin,
                            SKIN,
                            Tint::Skin,
                            &mut self.tint,
                        );
                    }
                    2 => {
                        swatches(
                            ui,
                            row(54., 40.),
                            &mut look.eye,
                            EYES,
                            Tint::Eye,
                            &mut self.tint,
                        );
                        for (i, (name, val)) in [
                            ("Eye size", &mut look.eye_size),
                            ("Eye spacing", &mut look.eye_gap),
                            ("Eye tilt", &mut features.tilt),
                            ("Lid opening", &mut features.opening),
                            ("Depth", &mut features.depth),
                            ("Brow ridge", &mut features.brow),
                            ("Thickness", &mut look.eyebrows),
                            ("Brow arch", &mut features.arch),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            setting(ui, row(106. + i as f32 * 49., 44.), name, val, 100);
                        }
                    }
                    3 => {
                        label(ui, r, 64., "Nose");
                        for (i, (name, val)) in [
                            ("Size", &mut look.nose),
                            ("Bridge", &mut features.bridge),
                            ("Width", &mut features.wings),
                            ("Tip", &mut features.tip),
                            ("Fullness", &mut look.lips),
                            ("Mouth width", &mut features.mouth),
                            ("Lower lip share", &mut features.lip_balance),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            setting(
                                ui,
                                row(87. + i as f32 * 48. + if i >= 4 { 43. } else { 0. }, 42.),
                                name,
                                val,
                                100,
                            );
                        }
                        label(ui, r, 298., "Lips");
                        swatches(
                            ui,
                            row(479., 39.),
                            &mut look.lip,
                            LIPS,
                            Tint::Lip,
                            &mut self.tint,
                        );
                    }
                    _ => {
                        label(ui, r, 65., "Eyes");
                        setting(ui, row(83., 43.), "Eyeliner", &mut features.liner, 100);
                        setting(ui, row(131., 43.), "Intensity", &mut features.shadow, 100);
                        swatches(
                            ui,
                            row(186., 38.),
                            &mut features.shadow_tint,
                            FABRIC,
                            Tint::Shadow,
                            &mut self.tint,
                        );
                        label(ui, r, 263., "Lips");
                        setting(ui, row(285., 43.), "Gloss", &mut features.gloss, 100);
                        swatches(
                            ui,
                            row(341., 38.),
                            &mut look.lip,
                            LIPS,
                            Tint::Lip,
                            &mut self.tint,
                        );
                        if button(ui, row(416., 38.), "Blush", look.blush) {
                            look.blush = !look.blush;
                        }
                    }
                }
            }
            2 => {
                let pages_count = if bio.age < 13 { 2 } else { 3 };
                pages(
                    ui,
                    row(0., 33.),
                    &["Hairstyles", "Glasses", "Facial hair"][..pages_count],
                    &mut self.style_page,
                );
                let base = r.height() - 116.;
                match self.style_page {
                    0 => {
                        let hat = &mut look.closet[self.outfit as usize].hat;
                        let offset = if *hat == Hat::None {
                            42.
                        } else {
                            if button(
                                ui,
                                row(40., 30.),
                                format!(
                                    "Remove {} from this outfit to see hair",
                                    hat.name().to_lowercase()
                                ),
                                false,
                            ) {
                                *hat = Hat::None;
                            }
                            76.
                        };
                        Rack::new(ui, images, row(offset, base - offset - 5.)).choose(
                            &mut look.hair,
                            Hair::ALL,
                            4,
                            Hair::name,
                            Sample::Hair,
                        );
                        swatches(
                            ui,
                            row(base, 36.),
                            &mut look.hair_tint,
                            HAIR,
                            Tint::Hair,
                            &mut self.tint,
                        );
                        swatches(
                            ui,
                            row(base + 40., 36.),
                            &mut features.streak,
                            HAIR,
                            Tint::Streak,
                            &mut self.tint,
                        );
                        setting(
                            ui,
                            row(base + 80., 36.),
                            "Intensity",
                            &mut features.streaks,
                            100,
                        );
                    }
                    1 => {
                        Rack::new(ui, images, row(44., (r.height() - 52.).min(width + 42.)))
                            .choose(
                                &mut look.glasses,
                                Glasses::ALL,
                                2,
                                Glasses::name,
                                Sample::Frames,
                            );
                    }
                    _ => {
                        Rack::new(ui, images, row(44., width * 0.64 + 40.)).choose(
                            &mut look.beard,
                            FacialHair::ALL,
                            3,
                            FacialHair::name,
                            Sample::Beard,
                        );
                        label(ui, r, width * 0.64 + 115., "Shared with your hairstyle");
                        swatches(
                            ui,
                            row(width * 0.64 + 132., 38.),
                            &mut look.hair_tint,
                            HAIR,
                            Tint::Hair,
                            &mut self.tint,
                        );
                    }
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
                if pages(
                    ui,
                    row(41., 33.),
                    &["Tops", "Bottoms", "Shoes", "Hats", "Jewelry"],
                    &mut self.style_page,
                ) {
                    self.style.close = self.style_page == 3;
                    self.patterns = false;
                }
                let at = r.height() - 130.;
                let mut rack = Rack::new(ui, images, row(84., at - 91.));
                let mut tip = None;
                match self.style_page {
                    0 => {
                        rack.clothing(outfit, true, &mut self.patterns);
                        swatches(
                            ui,
                            row(at, 37.),
                            &mut outfit.main,
                            FABRIC,
                            Tint::Top,
                            &mut self.tint,
                        );
                        swatches(
                            ui,
                            row(at + 41., 37.),
                            &mut outfit.accent,
                            FABRIC,
                            Tint::Accent,
                            &mut self.tint,
                        );
                    }
                    1 => {
                        rack.clothing(outfit, false, &mut self.patterns);
                        swatches(
                            ui,
                            row(at, 37.),
                            &mut outfit.fabric,
                            FABRIC,
                            Tint::Bottom,
                            &mut self.tint,
                        );
                        if matches!(outfit.top, Shirt::Dress | Shirt::Coat) {
                            if button(
                                ui,
                                row(at + 43., 32.),
                                "Switch to a T-shirt to show bottoms",
                                false,
                            ) {
                                outfit.top = Shirt::Tee;
                            }
                        } else {
                            swatches(
                                ui,
                                row(at + 41., 37.),
                                &mut outfit.accent,
                                FABRIC,
                                Tint::Accent,
                                &mut self.tint,
                            );
                        }
                    }
                    2 => {
                        rack.choose(&mut outfit.shoes, Shoe::ALL, 3, Shoe::name, Sample::Feet);
                        swatches(
                            ui,
                            row(at, 37.),
                            &mut outfit.footwear,
                            FABRIC,
                            Tint::Foot,
                            &mut self.tint,
                        );
                        tip = Some("Long trousers cover the tops of boots.");
                    }
                    3 => {
                        rack.choose(&mut outfit.hat, Hat::ALL, 3, Hat::name, Sample::Hat);
                        swatches(
                            ui,
                            row(at, 37.),
                            &mut outfit.accent,
                            FABRIC,
                            Tint::Accent,
                            &mut self.tint,
                        );
                        tip = Some("Hat and clothing trim share the same colour.");
                    }
                    _ => {
                        let high = width / 3. + 14.;
                        Rack::new(ui, images, row(84., high)).jewelry(outfit);
                        label(ui, r, high + 110., "Select any combination");
                        if outfit.necklace
                            && !matches!(outfit.top, Shirt::Tee | Shirt::Stripe | Shirt::Dress)
                            && button(
                                ui,
                                row(high + 137., 35.),
                                "Switch to a T-shirt to show necklace",
                                false,
                            )
                        {
                            outfit.top = Shirt::Tee;
                        }
                    }
                }
                if let Some(msg) = tip {
                    txt(&p, r.left(), r.top() + at + 59., msg, 13.5, SOFT);
                }
                if button(
                    ui,
                    inset(r, 0., r.height() - 36., width * 0.5 - 3., 36.),
                    "Wear now",
                    look.wearing == self.outfit,
                ) {
                    look.wearing = self.outfit;
                }
                if button(
                    ui,
                    inset(r, width * 0.5 + 3., r.height() - 36., width * 0.5 - 3., 36.),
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
            _ => self.relationships(ui, r, images),
        }
        // Merely opening a legacy portrait must not modify the person.
        if features.shadow_tint != initial.shadow_tint && features.shadow == 0 {
            features.shadow = 46;
        }
        if features.streak != initial.streak && features.streaks == 0 {
            features.streaks = 50;
        }
        let f = &mut self.roster.draft;
        let i = f.selected_index();
        let look = &mut f.members[i].bio.look;
        if features != initial || look.face.is_none() && look.features() != initial {
            look.face = Some(features);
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
