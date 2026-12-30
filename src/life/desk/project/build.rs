use super::*;
fn tool(ui: &Ui, r: Rect, current: &mut Tool, what: Tool, label: &str, cost: &str, paint: Color) {
    let active = *current == what;
    let t = plate(ui, r, active);
    samples::piece(ui.painter(), r.center_top() + v(0., 22.), what, paint);
    mid(
        ui.painter(),
        inset(r, 0., 40., r.width(), 22.),
        label,
        14.5,
        if active { DEEP } else { PAPER },
    );
    mid(
        ui.painter(),
        inset(r, 0., 62., r.width(), 19.),
        cost,
        13.,
        if active { CARD } else { GOLD },
    );
    if t.clicked() {
        *current = what;
    }
}
impl Project {
    pub(super) fn finishes(ui: &Ui, r: Rect, shop: bool, current: u8) -> Option<u8> {
        let mut picked = None;
        let p = ui.painter();
        let gap = (r.width() / 10.).min((r.height() - 24.) / 3.);
        txt(
            p,
            r.left() + 2.,
            r.top() + 11.,
            FINISHES[current as usize].0,
            13.5,
            PAPER,
        );
        if !shop {
            tail(p, r.right() - 4., r.top() + 11., "Finish", 14., SOFT);
        }
        for (i, &(name, rgb)) in FINISHES.iter().enumerate() {
            let cell = inset(
                r,
                (i % 10) as f32 * gap,
                25. + (i / 10) as f32 * gap,
                gap - 2.,
                gap - 2.,
            );
            let response = hit(ui, cell);
            box_fill(p, cell, 5, swatch(rgb));
            if current == i as u8 || response.hovered() {
                rim(p, cell, 5, PAPER);
                rim(p, cell.shrink(1.), 4, DEEP);
                if current == i as u8 {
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
            if response.help(name).clicked() {
                picked = Some(i as u8);
            }
        }
        picked
    }
    pub(super) fn build(
        &mut self,
        ui: &Ui,
        r: Rect,
        tx: &Transaction,
        showing: bool,
        level: u8,
    ) -> Option<Command> {
        let h = &tx.plan;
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
                inset(r, 0., i as f32 * 55., aside, 50.),
                ic,
                name,
                i == self.section,
            )
            .clicked()
            {
                self.section = i;
                self.clear_cursor();
                if self.outside() {
                    self.finish = h.roof_finish;
                }
                if showing != (self.outside() && !h.frame.flat) {
                    signal = Some(C::Roof);
                }
            }
        }
        let center = inset(r, aside + 10., 0., r.width() - aside - 309., r.height());
        let panel = inset(r, r.width() - 285., 0., 285., r.height());
        if self.section != 1
            && !(self.outside() && h.frame.flat)
            && let Some(dye) = Self::finishes(ui, panel, false, self.finish)
        {
            self.finish = dye;
            if self.outside() {
                if !matches!(self.tool, Tool::Roof(_) | Tool::Exterior) {
                    self.tool = Tool::Roof(h.roof);
                }
                if !showing {
                    signal = Some(C::Roof);
                }
            }
        }
        let paint = swatch(FINISHES[self.finish as usize].1);
        let usage = match self.section {
            0 => "Choose the finish before placing a wall, door or window.",
            1 => "",
            2 => "Choose a floor on the left or paint walls in this finish.",
            _ if h.frame.flat => "",
            _ => "Preview finishes for free. Apply the changes you want to keep.",
        };
        wrap(
            p,
            inset(panel, 2., 137., panel.width() - 6., 70.),
            usage,
            14.,
            SOFT,
        );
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
                        (i / 5) as f32 * 92.,
                        pitch - 5.,
                        87.,
                    );
                    tool(
                        ui,
                        b,
                        &mut self.tool,
                        item,
                        name,
                        cost,
                        if matches!(item, Tool::Floor) {
                            swatch(SURFACES[self.flooring as usize].1)
                        } else {
                            paint
                        },
                    );
                }
                fit_text(
                    p,
                    inset(center, 2., 186., cw - 4., 30.),
                    "Exterior walls follow the floor. Drag inside to divide a room, then place a door.",
                    13.6,
                    SOFT,
                );
            }
            1 => {
                let pitch = cw / 4.;
                let cell = |i: f32| inset(center, i * pitch, 1., pitch - 5., 87.);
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
                tool(
                    ui,
                    cell(2.),
                    &mut self.tool,
                    Tool::Stairs,
                    "Stairs",
                    "$580",
                    paint,
                );
                tool(
                    ui,
                    cell(3.),
                    &mut self.tool,
                    Tool::RemoveStairs,
                    "Remove flight",
                    "$36",
                    paint,
                );
                if !showing && let Some(c) = self.stair_guide(ui, h, level, panel) {
                    signal = Some(c);
                }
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
                    center.top() + 119.,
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
                    inset(center, 4., 141., cw - 12., 70.),
                    "Add a floor to see suggested stairs. To place your own, choose Stairs, press R to turn and click the bottom step.",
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
                        (i / 5) as f32 * 55.,
                        dx - 5.,
                        50.,
                    );
                    let a = self.flooring == i as u8 + 1
                        && matches!(self.tool, Tool::Floor | Tool::FloorRoom | Tool::Room);
                    let res = plate(ui, b, a);
                    samples::finish(p, inset(b, 4., 4., b.width() - 8., 21.), i, swatch(color));
                    mid(
                        p,
                        inset(b, 3., 25., b.width() - 6., 24.),
                        name,
                        14.,
                        if a { DEEP } else { PAPER },
                    );
                    if res
                        .help(format!("{}   ·   ${} per m²", name, 9 + (i + 1) % 6 * 2))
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
                        inset(center, i as f32 * gap, 172., gap - 5., 42.),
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
                    return signal;
                }
                let pitch = cw / 6.;
                for (i, roof) in Roof::ALL.into_iter().enumerate() {
                    let b = inset(center, i as f32 * pitch, 2., pitch - 5., 88.);
                    let current = self.tool == Tool::Roof(roof)
                        || !matches!(self.tool, Tool::Roof(_)) && h.roof == roof;
                    let pick = plate(ui, b, current);
                    let tile = if self.tool == Tool::Exterior {
                        swatch(FINISHES[h.roof_finish as usize].1)
                    } else {
                        paint
                    };
                    samples::house(p, b.center_top() + v(0., 31.), roof, tile);
                    mid(
                        p,
                        inset(b, 0., 54., b.width(), 27.),
                        roof.name(),
                        14.,
                        if current { DEEP } else { PAPER },
                    );
                    pick.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, pick.enabled(), roof.name())
                    });
                    if pick.clicked() {
                        if self.tool == Tool::Exterior {
                            self.finish = h.roof_finish;
                        }
                        self.tool = Tool::Roof(roof);
                        if !showing {
                            signal = Some(C::Roof);
                        }
                    }
                }
                let siding = self.tool == Tool::Exterior;
                let tab = |x, w| inset(center, x, 100., w, 43.);
                if labeled(ui, tab(0., 112.), Icon::Roof, "Roof", !siding).clicked() {
                    if siding {
                        self.finish = h.roof_finish;
                    }
                    self.tool = Tool::Roof(h.roof);
                    if !showing {
                        signal = Some(C::Roof);
                    }
                }
                if labeled(ui, tab(118., 112.), Icon::Paint, "Siding", siding).clicked() {
                    if !siding {
                        self.finish = h.siding;
                    }
                    self.tool = Tool::Exterior;
                    if !showing {
                        signal = Some(C::Roof);
                    }
                }
                let changed = self
                    .finish_sample()
                    .and_then(|c| tx.outside_price(c).map(|net| (c, net)));
                let slot = tab(cw - 210., 205.);
                if let Some((c, net)) = changed {
                    let kind = if siding { "siding" } else { "roof" };
                    let caption = if net < 0 {
                        format!("Restore {kind}   +${}", -net)
                    } else if net == 0 {
                        format!("Use {kind}   ·   included")
                    } else {
                        format!("Use {kind}   ${net}")
                    };
                    if labeled(ui, slot, Icon::Check, &caption, true).clicked() {
                        signal = Some(C::Apply(c));
                    }
                    if button(ui, tab(236., cw - 452.), "Reset preview", false) {
                        self.clear_cursor();
                        self.finish = h.roof_finish;
                    }
                } else {
                    mid(
                        p,
                        slot,
                        if siding {
                            "Current siding"
                        } else {
                            "Current roof"
                        },
                        14.,
                        SOFT,
                    );
                }
                let line = match (changed.is_some(), showing) {
                    (_, false) => "Looking inside   ·   Choose View exterior to see the building.",
                    (true, true) => "Preview only   ·   The quote includes one charge per job.",
                    _ => "Choose a roof style or switch to siding, then pick a finish.",
                };
                fit_text(
                    p,
                    inset(center, 3., 159., cw - 8., 38.),
                    line,
                    14.,
                    if changed.is_some() { GOLD } else { SOFT },
                );
            }
        }
        signal
    }
}

impl Project {
    fn stair_guide(&mut self, ui: &Ui, h: &House, level: u8, r: Rect) -> Option<Command> {
        let p = ui.painter();
        let w = r.width();
        let connected = level as usize + 1 < h.levels.len();
        let guide = self.tool == Tool::Stairs && connected;
        let title = if guide {
            format!("Floor {} to {}", level + 1, level + 2)
        } else {
            "Stair placement".into()
        };
        mid(p, inset(r, 0., 0., w, 30.), title, 17., PAPER);
        if !guide {
            samples::piece(p, r.center_top() + v(0., 76.), Tool::Stairs, FOAM);
            let hint = if !connected && h.levels.len() > 1 {
                "Go down a floor to start stairs from below."
            } else {
                "Each flight needs three tiles and a clear landing at both ends."
            };
            wrap(p, inset(r, 6., 122., w - 12., 73.), hint, 14., SOFT);
            return None;
        }
        if self.stairs.as_ref().is_none_or(|s| s.level != level) {
            self.stairs = Some(StairGuide {
                level,
                sites: h.stair_sites(level),
                index: 0,
            });
        }
        let s = self.stairs.as_mut()?;
        let n = s.sites.len();
        if n == 0 {
            wrap(
                p,
                inset(r, 7., 45., w - 14., 126.),
                "No clear route found. Clear three tiles and both landings. Check the floor above for furniture or walls, then select Stairs again.",
                14.5,
                GOLD,
            );
            return None;
        }
        if n > 1 {
            for (right, name, ic) in [
                (false, "Previous stair location", Icon::Left),
                (true, "Next stair location", Icon::Right),
            ] {
                if icon(
                    ui,
                    inset(r, if right { w - 44. } else { 4. }, 36., 40., 34.),
                    ic,
                    false,
                    name,
                ) {
                    s.index = (s.index + if right { 1 } else { n - 1 }) % n;
                }
            }
        }
        let label = if n == 1 {
            "One clear route".to_owned()
        } else {
            format!("Location {} of {n}", s.index + 1)
        };
        mid(p, inset(r, 44., 35., w - 88., 36.), label, 14., FOAM);
        wrap(
            p,
            inset(r, 7., 85., w - 14., 69.),
            "This placement keeps the rooms connected and all furniture in place.",
            14.,
            SOFT,
        );
        action(
            ui,
            inset(r, 4., 157., w - 8., 42.),
            "Use stairs   $580",
            FOAM,
        )
        .then_some(Command::Apply(Change::Stairs(level, s.sites[s.index])))
    }
}
