use super::*;
fn edge(p: Vec2) -> Edge {
    let x = p.x.floor() as i16;
    let z = p.y.floor() as i16;
    if (p.x - p.x.round()).abs() < (p.y - p.y.round()).abs() {
        Edge::down(p.x.round() as i16, z)
    } else {
        Edge::across(x, p.y.round() as i16)
    }
}
fn run(a: Vec2, b: Vec2) -> (Edge, Edge) {
    let d = (a - b).abs();
    if d.max_element() < 0.45 {
        let e = edge(a);
        (e, e)
    } else if d.x > d.y {
        let z = a.y.round() as i16;
        (
            Edge::across(a.x.floor() as i16, z),
            Edge::across(b.x.floor() as i16, z),
        )
    } else {
        let x = a.x.round() as i16;
        (
            Edge::down(x, a.y.floor() as i16),
            Edge::down(x, b.y.floor() as i16),
        )
    }
}
fn pointer(g: &Game, size: [u32; 2]) -> Option<Vec2> {
    let h = g.life.plan()?;
    let at = h.frame.local(g.house_ground(size)?);
    (at.min_element() >= -0.08 && at.x <= h.width as f32 + 0.08 && at.y <= h.depth as f32 + 0.08)
        .then_some(at)
}
impl Project {
    pub(super) fn hint(&self, h: &House) -> String {
        use Tool::*;
        match self.tool {
            Select => "Click an item to pick it up or drag it to move".into(),
            Move(id) => format!(
                "{}   ·   R rotates   ·   Click to place",
                h.item(id).map_or("Move", |it| it.product.spec().name)
            ),
            Place(p) => format!("{}   ·   R rotates   ·   Click to buy", p.spec().name),
            Store => "Click to keep an item in storage".into(),
            Sell => "Click to sell   ·   Undo takes it back".into(),
            Brush => "Click an item or the base of a wall to change its finish".into(),
            Wallpaper => "Click the base of a wall on the side to paper   ·   $7 / m".into(),
            PaperRoom => "Click inside a room to paper all its walls   ·   $7 / m".into(),
            FloorRoom => "Click a room to replace its entire floor".into(),
            Room => "Drag across tiles to enclose a room".into(),
            Floor => "Drag across tiles to lay flooring".into(),
            ClearFloor => "Drag to clear an empty floor area".into(),
            Wall(f) => format!("{}   ·   Click an edge or drag along a line", f.name()),
            RemoveWall => "Click or drag across an interior wall".into(),
            Stairs => "Click the bottom step   ·   R turns the flight".into(),
            RemoveStairs => "Click the stairs on the lower floor".into(),
            Roof(_) | Exterior => "Choose a colour, then apply the finish".into(),
        }
    }
    fn placement(&self, h: &House, p: Vec2, level: u8) -> Option<Item> {
        let mut it = match self.tool {
            Tool::Place(k) => Item {
                look: self.pattern(k),
                ..Item::new(0, k, Spot::default(), self.turn, self.stock_finish(k))
            },
            Tool::Move(id) => *h.item(id)?,
            _ => return None,
        };
        it.turn = self.turn;
        let [w, d] = it.size();
        let x = (p.x * 2. - w as f32 * 0.5).round() as i16;
        let z = (p.y * 2. - d as f32 * 0.5).round() as i16;
        let mut at = Spot::new(x, z, level);
        if it.form().place() == catalogue::Place::Wall {
            let e = edge(p);
            let (x, z) = (e.x * 2, e.z * 2);
            // Snap the back to the nearest wall when placing new fittings.
            // A manual turn also works along the opposite face.
            if e.vertical {
                it.turn = if p.x < e.x as f32 { 1 } else { 3 };
                let [a, b] = it.size();
                at = Spot::new(
                    if it.turn == 1 { x - a } else { x },
                    (p.y * 2. - b as f32 * 0.5).round() as i16,
                    level,
                );
            } else {
                it.turn = if p.y < e.z as f32 { 2 } else { 0 };
                let [a, b] = it.size();
                at = Spot::new(
                    (p.x * 2. - a as f32 * 0.5).round() as i16,
                    if it.turn == 2 { z - b } else { z },
                    level,
                );
            }
        }
        it.at = Some(at);
        Some(it)
    }
    fn operation(&self, g: &Game, p: Vec2) -> Option<Change> {
        let h = g.life.plan()?;
        let l = g.life.shown();
        let start = self.drag.unwrap_or(p);
        let hit = || {
            if let Some(Target::Item(id)) = g.household_pick() {
                Some(id)
            } else {
                None
            }
        };
        let tile = |a: Vec2| [a.x.floor() as i16, a.y.floor() as i16];
        let [x, z] = tile(p);
        Some(match self.tool {
            Tool::Select | Tool::Exterior | Tool::Roof(_) => return None,
            Tool::Place(_) => Change::Buy(self.placement(h, p, l)?),
            Tool::Move(id) => {
                let it = self.placement(h, p, l)?;
                Change::Move(id, it.at?, it.turn)
            }
            Tool::Store => Change::Store(hit()?),
            Tool::Sell => Change::Sell(hit()?),
            Tool::FloorRoom => Change::FloorRoom(l, [x, z], self.flooring),
            Tool::PaperRoom => Change::PaperRoom(l, [x, z], self.finish),
            Tool::Brush | Tool::Wallpaper => {
                if self.tool == Tool::Brush
                    && let Some(id) = hit()
                {
                    Change::Refinish(id, self.finish, h.item(id)?.look.with_finish(self.finish))
                } else {
                    let e = edge(p);
                    let face = if e.vertical {
                        p.x > e.x as f32
                    } else {
                        p.y > e.z as f32
                    };
                    Change::Paint(e, l, self.finish, face)
                }
            }
            Tool::Room | Tool::Floor | Tool::ClearFloor => Change::Tiles {
                level: l,
                a: tile(start),
                b: [x, z],
                material: if self.tool == Tool::ClearFloor {
                    0
                } else {
                    self.flooring
                },
                room: self.tool == Tool::Room,
            },
            Tool::Wall(_) | Tool::RemoveWall => {
                let (start, end) = run(start, p);
                let face = if let Tool::Wall(f) = self.tool {
                    Some(f)
                } else {
                    None
                };
                Change::Wall {
                    level: l,
                    start,
                    end,
                    face,
                    color: self.finish,
                }
            }
            Tool::Stairs => Change::Stairs(
                l,
                Flight {
                    x,
                    z,
                    turn: self.turn,
                },
            ),
            Tool::RemoveStairs => Change::ClearStairs(l, [x, z]),
        })
    }
    pub(in crate::life::desk) fn pointer(
        &mut self,
        g: &mut Game,
        pressed: bool,
        size: [u32; 2],
    ) -> Why {
        if self.design.is_some() {
            return Ok(());
        }
        let pos = pointer(g, size);
        if pressed {
            self.down = true;
            self.drag = pos;
            if self.tool == Tool::Select {
                let target = g.household_pick();
                self.picked = None;
                if let Some(Target::Item(id)) = target
                    && let Some(i) = g.life.plan().and_then(|h| h.item(id))
                {
                    self.tool = Tool::Move(id);
                    self.picked = Some(id);
                    self.turn = i.turn;
                    // Starting a pick is distinct from placing it on a second click.
                    self.took = true;
                }
            }
            return Ok(());
        }
        if !self.down {
            return Ok(());
        }
        let picked = self.took;
        self.took = false;
        let commit = self.drag.is_some()
            && (!picked
                || self
                    .drag
                    .zip(pos)
                    .is_some_and(|(a, b)| a.distance(b) > 0.24));
        let operation = pos.and_then(|p| self.operation(g, p));
        self.cancel_drag();
        if commit && let Some(c) = operation {
            self.apply(g, c)?;
        }
        Ok(())
    }

    pub(super) fn preview(&mut self, g: &mut Game, ui: &Ui, dock: Rect) {
        g.life.view.hover = None;
        g.life.view.ghost = None;
        if g.life.view.roof {
            return;
        }
        let Some(h) = g.life.plan() else {
            return;
        };
        let l = g.life.shown();
        let view = g.view(g.window);
        let bounds = ui.max_rect();
        let p = ui.painter().with_clip_rect(Rect::from_min_max(
            pt(bounds.left(), controls::HEADER),
            pt(bounds.right(), dock.top()),
        ));
        let at_height = |pos: Vec2, y: f32| {
            let clip = view.vp * (h.frame.position(pos, l) + glam::Vec3::Y * y).extend(1.);
            if clip.w < 0.04 {
                return None;
            }
            Some(bounds.center() + v(clip.x, -clip.y) * bounds.size() * (0.5 / clip.w))
        };
        let project = |pos| at_height(pos, 0.);
        let draw = |a: Vec2, b: Vec2, c: Color, width: f32| {
            if let (Some(from), Some(to)) = (project(a), project(b)) {
                p.line_segment([from, to], Stroke::new(width, c));
            }
        };
        let tint = Color::from_white_alpha(45);
        let size = vec2(h.width as f32, h.depth as f32);
        for x in 0..=h.width {
            draw(vec2(x as f32, 0.), vec2(x as f32, size.y), tint, 1.);
        }
        for z in 0..=h.depth {
            draw(vec2(0., z as f32), vec2(size.x, z as f32), tint, 1.);
        }
        self.cost = None;
        if !g.world_pointer(g.window) {
            if self.tool == Tool::Stairs
                && let Some(s) = self.stairs.as_ref()
                && s.level == l
                && let Some(&f) = s.sites.get(s.index)
            {
                stair_preview(&p, f, h.frame.rise, FOAM, at_height);
            }
            return;
        }
        let highlighted = matches!(
            self.tool,
            Tool::Select | Tool::Sell | Tool::Store | Tool::Brush
        )
        .then(|| g.household_pick())
        .flatten();
        let Some(local) = pointer(g, g.window) else {
            g.life.view.hover = highlighted;
            return;
        };
        let Some(op) = self.operation(g, local) else {
            g.life.view.hover = highlighted;
            return;
        };
        let tx = g.life.build.as_ref().unwrap();
        let result = tx.quote(op, g.life.family().unwrap().cash);
        self.cost = Some(result);
        let col = if result.is_ok() { FOAM } else { BAD };
        let border = |a: Vec2, b: Vec2| {
            let c = vec2(a.x, b.y);
            let d = vec2(b.x, a.y);
            for (u, v) in [(a, c), (c, b), (b, d), (d, a)] {
                draw(u, v, col, 2.);
            }
        };
        let to = |[x, z]: [i16; 2]| vec2(x as f32, z as f32);
        let mut ghost = None;
        match op {
            Change::Buy(_) | Change::Move(..) => {
                if let Some(it) = self.placement(h, local, l) {
                    let [x, z] = it.size();
                    let a = it.center();
                    let dim = vec2(x as f32, z as f32) * 0.25;
                    border(a - dim, a + dim);
                    let [dx, dz] = house::direction(it.turn);
                    let dir = vec2(dx as f32, dz as f32);
                    let mark = |station: house::Item, shade: Color| {
                        for cell in station.work_cells() {
                            let h = cell.point();
                            let corners = [
                                vec2(-0.23, -0.23),
                                vec2(0.23, -0.23),
                                vec2(0.23, 0.23),
                                vec2(-0.23, 0.23),
                            ]
                            .map(|a| project(h + a));
                            if let [Some(a), Some(b), Some(c), Some(d)] = corners {
                                p.add(egui::Shape::convex_polygon(
                                    vec![a, b, c, d],
                                    shade.gamma_multiply(0.27),
                                    Stroke::new(1., shade),
                                ));
                            }
                        }
                    };
                    if it.work_space().is_some() {
                        mark(it, col);
                    }
                    if let Err(why) = result {
                        // Mark the station being boxed in, even when moving an
                        // unrelated piece. Draw above the ghost in screen space.
                        for &other in &h.items {
                            if other.id != it.id
                                && other.work_space() == Some(why)
                                && other.work_cells().any(|c| it.covers(c))
                            {
                                mark(other, BAD);
                                for c in other.work_cells().filter(|c| it.covers(*c)) {
                                    let xy = c.point();
                                    for dx in [-0.15, 0.15] {
                                        let diag = vec2(dx, 0.15);
                                        draw(xy - diag, xy + diag, BAD, 2.);
                                    }
                                }
                            }
                        }
                    }
                    // A front marker beyond the feet leaves the preview
                    // clear, including small objects on top of other ones.
                    let tip = a + dir * (dim + Vec2::splat(0.32));
                    let side = dir.perp() * 0.14;
                    for s in [-1., 1.] {
                        draw(tip, tip - dir * 0.23 + s * side, GOLD, 2.4);
                    }
                    ghost = Some((it, result.is_ok()));
                }
            }
            Change::Tiles { a, b, .. } => border(to(a).min(to(b)), to(a).max(to(b)) + Vec2::ONE),
            Change::Stairs(_, s) => stair_preview(&p, s, h.frame.rise, col, at_height),
            Change::Wall {
                start: a, end: b, ..
            } => {
                let dir = if a.vertical { Vec2::Y } else { Vec2::X };
                draw(
                    a.middle().min(b.middle()) - dir * 0.5,
                    a.middle().max(b.middle()) + dir * 0.5,
                    col,
                    5.,
                );
            }
            Change::PaperRoom(_, tile, _) | Change::FloorRoom(_, tile, _) => {
                if let Some(room) = h.room(l, tile) {
                    for [x, z] in room.tiles {
                        let a = vec2(x as f32, z as f32);
                        if let (Some(b), Some(c), Some(d), Some(e)) = (
                            project(a),
                            project(a + Vec2::X),
                            project(a + Vec2::ONE),
                            project(a + Vec2::Y),
                        ) {
                            p.add(egui::Shape::convex_polygon(
                                vec![b, c, d, e],
                                col.gamma_multiply(0.18),
                                Stroke::NONE,
                            ));
                        }
                    }
                    for (i, side) in room.boundary {
                        let e = h.levels[l as usize].walls[i].edge;
                        let (dir, outward) = if e.vertical {
                            (Vec2::Y, Vec2::X)
                        } else {
                            (Vec2::X, Vec2::Y)
                        };
                        let a = e.middle() + outward * if side { 0.08 } else { -0.08 };
                        draw(a - dir * 0.5, a + dir * 0.5, col, 3.);
                    }
                }
            }
            Change::Paint(e, _, _, side) => {
                let dir = if e.vertical { Vec2::Y } else { Vec2::X };
                let n = if e.vertical { Vec2::X } else { Vec2::Y };
                let a = e.middle() + n * if side { 0.09 } else { -0.09 };
                draw(a - dir * 0.5, a + dir * 0.5, col, 5.);
            }
            _ => {}
        }
        g.life.view.hover = highlighted;
        g.life.view.ghost = ghost;
        let hint = match result {
            Err(e) => e.to_string(),
            Ok(n) if n < 0 => format!("Sell for {}", money(-n)),
            Ok(n) if n > 0 => money(n),
            Ok(_) => "Click to place".to_owned(),
        };
        let text = p.layout(hint, FontId::proportional(13.5), col, 310.);
        let width = text.size().x + 21.;
        let height = text.size().y + 14.;
        let mouse = g.cursor / g.tools.pixels;
        let b = rect(
            (mouse.x + 16.).min(bounds.width() - width - 6.),
            (mouse.y + 16.).min(dock.top() - height - 4.),
            width,
            height,
        );
        float(&p, b, 9, DEEP);
        p.galley(b.min + v(10., 7.), text, col);
    }
}

// The same full-height preview for a suggested run and a free placement.
// A footprint alone is ambiguous when the stairs run towards the camera.
fn stair_preview(
    p: &Painter,
    f: Flight,
    rise: f32,
    color: Color,
    project: impl Fn(Vec2, f32) -> Option<egui::Pos2>,
) {
    let [dx, dz] = house::direction(f.turn);
    let dir = vec2(dx as f32, dz as f32);
    let side = dir.perp() * 0.485;
    let foot = vec2(f.x as f32 + 0.5, f.z as f32 + 0.5) - dir * 0.5;
    let end = foot + dir * 3.;
    let face = |corners: [(Vec2, f32); 4], fill, stroke| {
        let points: Option<Vec<_>> = corners.into_iter().map(|(q, y)| project(q, y)).collect();
        if let Some(points) = points {
            p.add(egui::Shape::convex_polygon(points, fill, stroke));
        }
    };
    face(
        [
            (foot - side, 0.),
            (foot + side, 0.),
            (end + side, 0.),
            (end - side, 0.),
        ],
        color.gamma_multiply(0.29),
        Stroke::new(1.8, color),
    );
    for offset in [-side, side] {
        face(
            [
                (foot + offset, 0.),
                (end + offset, 0.),
                (end + offset, rise),
                (foot + offset, 0.),
            ],
            color.gamma_multiply(0.143),
            Stroke::new(1., color.gamma_multiply(0.79)),
        );
        if let (Some(a), Some(b)) = (
            project(foot + offset, 0.76),
            project(end + offset, rise + 0.76),
        ) {
            p.line_segment([a, b], Stroke::new(2., color));
        }
    }
    for k in 0..house::RISERS {
        let u = k as f32 / house::RISERS as f32;
        let v = (k + 1) as f32 / house::RISERS as f32;
        let a = foot.lerp(end, u);
        let b = foot.lerp(end, v);
        face(
            [
                (a - side, u * rise),
                (a + side, u * rise),
                (a + side, v * rise),
                (a - side, v * rise),
            ],
            DEEP.gamma_multiply(0.61),
            Stroke::NONE,
        );
        face(
            [
                (a - side, v * rise),
                (a + side, v * rise),
                (b + side, v * rise),
                (b - side, v * rise),
            ],
            color.gamma_multiply(0.75),
            Stroke::new(0.68, DEEP),
        );
    }
    if let (Some(start), Some(finish)) = (
        project(foot - dir * 0.5, 0.),
        project(end + dir * 0.5, rise),
    ) {
        for (a, b) in [(start, "Start"), (finish, "Up")] {
            let r = Rect::from_center_size(a, v(if b == "Up" { 34. } else { 46. }, 21.));
            box_fill(p, r, 5, DEEP);
            mid(p, r, b, 13., color);
        }
    }
}
