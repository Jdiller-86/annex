use super::*;
fn tool(ui: &Ui, r: Rect, current: &mut Tool, what: Tool, label: &str, cost: &str) {
    let active = *current == what;
    let t = plate(ui, r, active);
    mid(
        ui.painter(),
        inset(r, 0., 2., r.width(), 24.),
        label,
        13.,
        if active { DEEP } else { PAPER },
    );
    mid(
        ui.painter(),
        inset(r, 0., 25., r.width(), 21.),
        cost,
        12.,
        if active { CARD } else { GOLD },
    );
    if t.clicked() {
        *current = what;
    }
}
impl Project {
    pub(super) fn finishes(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let gap = (r.width() / 10.).min((r.height() - 24.) / 3.);
        txt(
            p,
            r.left() + 2.,
            r.top() + 11.,
            FINISHES[self.finish as usize].0,
            13.5,
            PAPER,
        );
        tail(p, r.right() - 4., r.top() + 11., "FINISH", 10.5, SOFT);
        for (i, &(name, rgb)) in FINISHES.iter().enumerate() {
            let cell = inset(
                r,
                (i % 10) as f32 * gap,
                25. + (i / 10) as f32 * gap,
                gap - 2.,
                gap - 2.,
            );
            let response = hit(ui, cell);
            box_fill(p, cell, 0, swatch(rgb));
            if self.finish == i as u8 || response.hovered() {
                rim(p, cell, 0, PAPER);
                rim(p, cell.shrink(1.), 0, DEEP);
                if self.finish == i as u8 {
                    glyph(
                        p,
                        Icon::Check,
                        cell.center() + v(1., 1.),
                        cell.width() * 0.7,
                        DEEP,
                    );
                    glyph(p, Icon::Check, cell.center(), cell.width() * 0.7, PAPER);
                }
            }
            if response.on_hover_text(name).clicked() {
                self.finish = i as u8;
            }
        }
    }
    pub(super) fn build(&mut self, ui: &Ui, r: Rect, h: &House) -> Option<Command> {
        let p = ui.painter();
        let aside = 153.;
        let mut signal = None;
        for (i, (name, ic)) in [
            ("Rooms", Icon::House),
            ("Levels", Icon::Floors),
            ("Surfaces", Icon::Paint),
            ("Exterior", Icon::Roof),
        ]
        .into_iter()
        .enumerate()
        {
            if labeled(
                ui,
                inset(r, 0., i as f32 * 37., aside, 34.),
                ic,
                name,
                i == self.section,
            )
            .clicked()
            {
                self.section = i;
                self.clear_cursor();
            }
        }
        let center = inset(r, aside + 10., 0., r.width() - aside - 309., r.height());
        let panel = inset(r, r.width() - 285., 0., 285., r.height());
        self.finishes(ui, panel);
        let cw = center.width();
        let left = center.left();
        match self.section {
            0 => {
                let tools = [
                    (Tool::Room, "Room", "$64 / m² + finish"),
                    (Tool::Wall(Face::Wall), "Wall", "$38 / m"),
                    (Tool::Wall(Face::Door), "Door", "$95"),
                    (Tool::Wall(Face::Window), "Window", "$76"),
                    (Tool::Wall(Face::GlassDoor), "French door", "$175"),
                    (Tool::Floor, "Floor", "$9–19 / m²"),
                    (Tool::Wall(Face::Low), "Half wall", "$26 / m"),
                    (Tool::Wall(Face::Arch), "Arch", "$47"),
                    (Tool::RemoveWall, "Remove wall", "Free"),
                    (Tool::ClearFloor, "Clear floor", "$8 / m²"),
                ];
                let pitch = cw / 5.;
                for (i, (item, name, cost)) in tools.into_iter().enumerate() {
                    let b = inset(
                        center,
                        (i % 5) as f32 * pitch,
                        (i / 5) as f32 * 55.,
                        pitch - 4.,
                        51.,
                    );
                    tool(ui, b, &mut self.tool, item, name, cost);
                }
                fit_text(
                    p,
                    inset(center, 2., 113., cw - 4., 30.),
                    "Exterior walls follow the floor. Drag inside to divide a room, then place a door.",
                    13.6,
                    SOFT,
                );
            }
            1 => {
                let pitch = cw / 4.;
                let cell = |i: f32| inset(center, i * pitch, 1., pitch - 5., 52.);
                if h.frame.flat {
                    wrap(
                        p,
                        center,
                        "The floor above belongs to another household. You can change the rooms inside this apartment.",
                        16.,
                        SOFT,
                    );
                    return None;
                }
                if button(ui, cell(0.), "Add floor", false) {
                    signal = Some(C::Apply(Change::NewLevel));
                }
                if button(ui, cell(1.), "Remove top", false) {
                    signal = Some(C::Apply(Change::RemoveLevel));
                }
                tool(ui, cell(2.), &mut self.tool, Tool::Stairs, "Stairs", "$580");
                tool(
                    ui,
                    cell(3.),
                    &mut self.tool,
                    Tool::RemoveStairs,
                    "Remove flight",
                    "$36",
                );
                let area = h
                    .levels
                    .last()
                    .unwrap()
                    .floor
                    .iter()
                    .filter(|&&v| v > 0)
                    .count();
                txt(
                    p,
                    left + 4.,
                    center.top() + 75.,
                    format!(
                        "{} of 4 floors   ·   Next floor {}   ·   Remove top $145",
                        h.levels.len(),
                        money(650 + 36 * area as i64)
                    ),
                    14.,
                    GOLD,
                );
                wrap(
                    p,
                    inset(center, 4., 95., cw - 12., 49.),
                    "Add an upper floor, then place stairs from below. Leave three tiles for the steps and a clear landing at each end. Press R to turn.",
                    13.5,
                    SOFT,
                );
            }
            2 => {
                let dx = cw / 5.;
                for (i, &(name, color)) in SURFACES.iter().skip(1).enumerate() {
                    let b = inset(
                        center,
                        (i % 5) as f32 * dx,
                        (i / 5) as f32 * 37.,
                        dx - 3.,
                        34.,
                    );
                    let a = self.flooring == i as u8 + 1
                        && matches!(self.tool, Tool::Floor | Tool::FloorRoom | Tool::Room);
                    let res = plate(ui, b, a);
                    box_fill(p, inset(b, 4., 5., 22., 23.), 0, swatch(color));
                    fit_text(
                        p,
                        inset(b, 31., 0., b.width() - 33., 34.),
                        name,
                        12.6,
                        if a { DEEP } else { PAPER },
                    );
                    if res
                        .on_hover_text(format!("{}   ·   ${} per m²", name, 9 + (i + 1) % 6 * 2))
                        .clicked()
                    {
                        self.flooring = i as u8 + 1;
                        if !matches!(self.tool, Tool::FloorRoom) {
                            self.tool = Tool::Floor;
                        }
                    }
                }
                let gap = cw / 4.;
                for (i, (label, next)) in [
                    ("Lay tiles", Tool::Floor),
                    ("Floor room", Tool::FloorRoom),
                    ("One wall", Tool::Wallpaper),
                    ("Paper room", Tool::PaperRoom),
                ]
                .into_iter()
                .enumerate()
                {
                    if button(
                        ui,
                        inset(center, i as f32 * gap, 112., gap - 4., 32.),
                        label,
                        self.tool == next,
                    ) {
                        self.tool = next;
                    }
                }
            }
            _ => {
                if h.frame.flat {
                    wrap(
                        p,
                        center,
                        "The building shares one roof and exterior. The apartment's interior can be remodelled.",
                        16.,
                        SOFT,
                    );
                    return None;
                }
                let pitch = cw / 6.;
                for (i, roof) in Roof::ALL.into_iter().enumerate() {
                    let b = inset(center, i as f32 * pitch, 2., pitch - 4., 48.);
                    if button(
                        ui,
                        b,
                        roof.name(),
                        self.tool == Tool::Roof(roof)
                            || !matches!(self.tool, Tool::Roof(_)) && h.roof == roof,
                    ) {
                        self.tool = Tool::Roof(roof);
                    }
                }
                let roof = if let Tool::Roof(style) = self.tool {
                    style
                } else {
                    h.roof
                };
                let width = cw / 2.;
                if labeled(
                    ui,
                    inset(center, 0., 56., width - 5., 40.),
                    Icon::Roof,
                    "Apply roof    $360",
                    false,
                )
                .clicked()
                {
                    signal = Some(C::Apply(Change::Roof(roof, self.finish)));
                }
                if labeled(
                    ui,
                    inset(center, width, 56., width - 5., 40.),
                    Icon::Paint,
                    "Apply siding    $215",
                    false,
                )
                .clicked()
                {
                    self.tool = Tool::Exterior;
                    signal = Some(C::Apply(Change::Siding(self.finish)));
                }
                fit_text(
                    p,
                    inset(center, 3., 103., cw - 8., 35.),
                    "Pick one of the finishes on the right. The city view will show your work.",
                    14.,
                    SOFT,
                );
            }
        }
        signal
    }
}
