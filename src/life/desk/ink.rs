//! Household screens share a high-contrast night blue surface, sea glass
//! selections and warm highlights. Keep the city controls independent.
use super::DAY;
pub(super) use egui::{
    Align2 as Align, Color32 as Color, FontId, Painter, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, TextureId, Ui, pos2 as pt, vec2 as v,
};
pub(super) const CARD: Color = Color::from_rgb(26, 44, 65);
pub(super) const DEEP: Color = Color::from_rgb(13, 29, 47);
pub(super) const PLATE: Color = Color::from_rgb(45, 70, 96);
pub(super) const HOVER: Color = Color::from_rgb(52, 79, 109);
pub(super) const LINE: Color = Color::from_rgb(66, 90, 111);
pub(super) const PAPER: Color = Color::from_rgb(250, 251, 251);
pub(super) const SOFT: Color = Color::from_rgb(192, 215, 233);
pub(super) const MUTE: Color = Color::from_rgb(172, 196, 213);
pub(super) const GOLD: Color = Color::from_rgb(255, 204, 123);
pub(super) const FOAM: Color = Color::from_rgb(120, 232, 209);
pub(super) const BLUE: Color = Color::from_rgb(149, 207, 255);
pub(super) const GRASS: Color = Color::from_rgb(168, 228, 133);
pub(super) const BAD: Color = Color::from_rgb(255, 169, 153);
pub(super) const SHEET: Color = Color::from_rgb(231, 237, 233);

pub(super) fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pt(x, y), v(w, h))
}
pub(super) fn inset(parent: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
    rect(parent.min.x + x, parent.min.y + y, w, h)
}
pub(super) fn uv() -> Rect {
    rect(0., 0., 1., 1.)
}
pub(super) fn box_fill(p: &Painter, r: Rect, k: u8, fill: Color) {
    p.rect_filled(r, k, fill);
}
pub(super) fn rim(p: &Painter, r: Rect, k: u8, color: Color) {
    p.rect_stroke(r, k, Stroke::new(1., color), StrokeKind::Inside);
}
pub(super) fn line(p: &Painter, a: Pos2, b: Pos2, c: Color) {
    p.line_segment([a, b], Stroke::new(1., c));
}
pub(super) fn divider(p: &Painter, r: Rect) {
    line(p, r.left_center(), r.right_center(), LINE);
}
pub(super) fn float(p: &Painter, r: Rect, radius: u8, tint: Color) {
    let shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 13,
        spread: 1,
        color: Color::from_black_alpha(110),
    };
    p.add(shadow.as_shape(r, radius));
    box_fill(p, r, radius, tint);
}
pub(super) fn card(p: &Painter, r: Rect) {
    float(p, r, 14, CARD);
}
pub(super) fn well(p: &Painter, r: Rect) {
    box_fill(p, r, 8, DEEP);
}
pub(super) fn raised(p: &Painter, r: Rect, c: Color, down: bool) {
    let face = if down { c.lerp_to_gamma(DEEP, 0.15) } else { c };
    box_fill(p, r, 7, face);
}
pub(super) fn blank(p: &Painter, r: Rect) {
    box_fill(p, r, 7, Color::from_rgb(27, 45, 63));
}
pub(super) fn focus(p: &Painter, r: Rect, response: &Response) {
    if response.has_focus() {
        p.rect_stroke(r.expand(1.), 8, Stroke::new(2., GOLD), StrokeKind::Outside);
    }
}
pub(super) fn txt(p: &Painter, x: f32, y: f32, text: impl ToString, size: f32, c: Color) {
    p.text(
        pt(x, y),
        Align::LEFT_CENTER,
        text.to_string(),
        FontId::proportional(size),
        c,
    );
}
pub(super) fn tail(p: &Painter, x: f32, y: f32, text: impl ToString, size: f32, c: Color) {
    p.text(
        pt(x, y),
        Align::RIGHT_CENTER,
        text.to_string(),
        FontId::proportional(size),
        c,
    );
}
pub(super) fn mid(p: &Painter, r: Rect, text: impl ToString, size: f32, c: Color) {
    p.text(
        r.center(),
        Align::CENTER_CENTER,
        text.to_string(),
        FontId::proportional(size),
        c,
    );
}
pub(super) fn fit_text(p: &Painter, r: Rect, s: impl AsRef<str>, size: f32, c: Color) {
    let s = s.as_ref();
    let font = FontId::proportional(size);
    let mut job = egui::text::LayoutJob::simple_singleline(s.to_string(), font, c);
    job.wrap.max_width = r.width().max(5.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g = p.layout_job(job);
    p.galley(pt(r.left(), r.center().y - g.size().y * 0.5), g, c);
}
pub(super) fn wrap(p: &Painter, r: Rect, text: impl ToString, size: f32, c: Color) -> f32 {
    let g = p.layout(text.to_string(), FontId::proportional(size), c, r.width());
    let h = g.size().y;
    p.with_clip_rect(r).galley(r.min, g, c);
    h
}
/// Use the visible tooltip as the control name for custom-painted icons.
pub(super) trait Help {
    fn help(self, label: impl AsRef<str>) -> Self;
}
impl Help for Response {
    fn help(self, label: impl AsRef<str>) -> Self {
        let label = label.as_ref();
        crate::life::replay::geometry::describe(&self, label);
        self.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, self.enabled(), label));
        self.on_hover_text(label)
    }
}
pub(super) fn hit(ui: &Ui, r: Rect) -> Response {
    let id = ui.scope_id().with((
        "home-control",
        r.left().to_bits(),
        r.top().to_bits(),
        r.width().to_bits(),
        r.height().to_bits(),
    ));
    let res = ui
        .interact(r, id, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    crate::life::replay::geometry::observe(&res);
    res
}
pub(super) fn plate(ui: &Ui, r: Rect, active: bool) -> Response {
    let res = hit(ui, r);
    let fill = if active {
        FOAM
    } else if res.hovered() || res.has_focus() {
        HOVER
    } else {
        PLATE
    };
    raised(ui.painter(), r, fill, res.is_pointer_button_down_on());
    focus(ui.painter(), r, &res);
    res
}
pub(super) fn button(ui: &Ui, r: Rect, s: impl ToString, active: bool) -> bool {
    let res = plate(ui, r, active);
    let text = s.to_string();
    res.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, res.enabled(), &text));
    let c = if active { DEEP } else { PAPER };
    let g = ui
        .painter()
        .layout_no_wrap(text.clone(), FontId::proportional(14.), c);
    let clicked = res.clicked();
    if g.size().x <= r.width() - 5. {
        ui.painter().galley(r.center() - g.size() * 0.5, g, c);
    } else {
        fit_text(ui.painter(), r.shrink2(v(5., 0.)), &text, 13.5, c);
        res.help(text);
    }
    clicked
}
pub(super) fn action(ui: &Ui, r: Rect, s: &str, c: Color) -> bool {
    let res = hit(ui, r);
    res.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, res.enabled(), s));
    raised(
        ui.painter(),
        r,
        if res.hovered() || res.has_focus() {
            c.lerp_to_gamma(PAPER, 0.29)
        } else {
            c
        },
        res.is_pointer_button_down_on(),
    );
    focus(ui.painter(), r, &res);
    mid(ui.painter(), r, s, 15., DEEP);
    res.clicked()
}
pub(super) fn meter(p: &Painter, r: Rect, v: f32, color: Color) {
    let k = (r.height() * 0.5).ceil() as u8;
    box_fill(p, r, k, Color::from_rgb(60, 81, 100));
    if v > 0. {
        box_fill(
            p,
            rect(
                r.left(),
                r.top(),
                (r.width() * v.min(1.)).max(2.).min(r.width()),
                r.height(),
            ),
            k,
            color,
        );
    }
}
pub(super) fn mood(v: i32) -> Color {
    match v {
        0..=24 => BAD,
        25..=46 => GOLD,
        47..=73 => FOAM,
        _ => GRASS,
    }
}
pub(super) fn money(x: i64) -> String {
    let mut s = String::from(if x < 0 { "−$" } else { "$" });
    let digits = x.unsigned_abs().to_string();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            s.push(',');
        }
        s.push(d);
    }
    s
}
pub(super) fn face(p: &Painter, r: Rect, portrait: TextureId, active: bool) {
    super::controls::coin(
        p,
        r,
        portrait,
        if active {
            Color::from_rgb(204, 232, 227)
        } else {
            Color::from_rgb(184, 206, 213)
        },
        if active { DEEP } else { LINE },
    );
}

#[derive(Clone, Copy)]
pub enum Icon {
    City,
    Family,
    House,
    Shop,
    Build,
    Person,
    Pin,
    Wallet,
    Bag,
    Heart,
    Book,
    Pause,
    Play,
    Double,
    Triple,
    Skip,
    Close,
    Plus,
    Minus,
    Left,
    Right,
    Up,
    Down,
    Reset,
    Rotate,
    Undo,
    Redo,
    Check,
    Roof,
    Lens,
    Move,
    Floors,
    Storage,
    Dice,
    Zoom,
    Search,
    Trash,
    Paint,
    People,
    Spark,
    Journey,
    Work,
    Meal,
    Drink,
    Toilet,
    Shower,
    Gamepad,
    Television,
    Phone,
    Music,
    Chat,
    Bed,
    Water,
    Tree,
    Art,
    Fitness,
    Power,
    Warning,
    Star,
}
pub(super) fn glyph(p: &Painter, icon: Icon, c: Pos2, sz: f32, color: Color) {
    use Icon::*;
    let size = sz / 24.;
    let at = |x: f32, y: f32| c + v(x - 12., y - 12.) * size;
    let stroke = Stroke::new((1.84 * size).max(1.34), color);
    let path = |a: &[[f32; 2]]| {
        p.add(egui::Shape::line(
            a.iter().map(|u| at(u[0], u[1])).collect(),
            stroke,
        ));
    };
    let seg = |x1, y1, x2, y2| {
        p.line_segment([at(x1, y1), at(x2, y2)], stroke);
    };
    let dot = |x, y, r| {
        p.circle_filled(at(x, y), r * size, color);
    };
    let ring = |x, y, r| {
        p.circle_stroke(at(x, y), r * size, stroke);
    };
    let tile = |x, y, w: f32, h: f32| {
        p.rect_stroke(
            Rect::from_min_size(at(x, y), v(w, h) * size),
            1,
            stroke,
            StrokeKind::Middle,
        );
    };
    let tri = |x: f32, y: f32, r: f32| {
        p.add(egui::Shape::convex_polygon(
            vec![
                at(x - r * 0.66, y - r),
                at(x + r * 0.875, y),
                at(x - r * 0.66, y + r),
            ],
            color,
            Stroke::NONE,
        ));
    };
    match icon {
        City => {
            path(&[[1., 21.], [23., 21.]]);
            tile(3., 9., 6., 12.);
            tile(9., 3., 7., 18.);
            tile(16., 12., 5., 9.);
            for i in [6., 10., 14.] {
                seg(11.5, i, 13.5, i);
            }
            seg(6., 12., 6., 16.);
        }
        Family | People => {
            ring(9., 7., 3.6);
            path(&[
                [1., 20.],
                [2., 16.],
                [5., 13.],
                [12., 13.],
                [15., 16.],
                [16., 20.],
            ]);
            path(&[[15., 5.], [18., 5.], [20., 7.], [20., 10.], [17., 12.]]);
            path(&[[17., 14.], [21., 16.], [22., 20.]]);
        }
        Person => {
            ring(12., 7., 4.);
            path(&[
                [3., 21.],
                [4., 17.],
                [8., 14.],
                [16., 14.],
                [20., 17.],
                [21., 21.],
            ]);
        }
        Lens => {
            path(&[[9., 8.], [15., 8.], [15., 14.], [9., 14.], [9., 8.]]);
            path(&[[2., 3.], [22., 3.], [22., 21.], [2., 21.], [2., 3.]]);
            seg(2., 3., 9., 8.);
            seg(22., 3., 15., 8.);
            seg(22., 21., 15., 14.);
            seg(2., 21., 9., 14.);
        }
        House | Roof => {
            path(&[[1., 12.], [12., 3.], [23., 12.]]);
            path(&[[5., 10.], [5., 21.], [19., 21.], [19., 10.]]);
            tile(10., 13., 4., 8.);
        }
        Shop => {
            path(&[
                [3., 17.],
                [2., 11.],
                [6., 11.],
                [6., 14.],
                [18., 14.],
                [18., 11.],
                [22., 11.],
                [21., 18.],
                [3., 18.],
                [3., 17.],
            ]);
            path(&[
                [5., 10.],
                [5., 6.],
                [7., 5.],
                [17., 5.],
                [19., 6.],
                [19., 10.],
            ]);
            seg(5., 18., 5., 21.);
            seg(19., 18., 19., 21.);
        }
        Build => {
            path(&[
                [4., 19.],
                [13., 10.],
                [10., 7.],
                [6., 7.],
                [9., 4.],
                [13., 3.],
                [21., 11.],
                [17., 15.],
                [15., 13.],
                [6., 22.],
                [4., 19.],
            ]);
        }
        Pin => {
            ring(12., 12., 7.);
            ring(12., 12., 2.);
            for d in [-1., 1.] {
                seg(12., 12. + d * 8., 12., 12. + d * 11.);
                seg(12. + d * 8., 12., 12. + d * 11., 12.);
            }
        }
        Wallet | Bag | Work => {
            tile(2., 7., 20., 13.);
            tile(8., 4., 8., 3.);
            seg(2., 12., 22., 12.);
            seg(12., 11., 12., 15.);
        }
        Heart => path(&[
            [12., 21.],
            [3., 12.],
            [2., 8.],
            [4., 5.],
            [7., 4.],
            [12., 7.],
            [17., 4.],
            [20., 5.],
            [22., 8.],
            [21., 12.],
            [12., 21.],
        ]),
        Book => {
            path(&[
                [12., 7.],
                [8., 5.],
                [2., 5.],
                [2., 18.],
                [8., 18.],
                [12., 20.],
                [16., 18.],
                [22., 18.],
                [22., 5.],
                [16., 5.],
                [12., 7.],
                [12., 20.],
            ]);
        }
        Pause => {
            for x in [6., 14.] {
                box_fill(
                    p,
                    Rect::from_min_size(at(x, 4.), v(4., 16.) * size),
                    1,
                    color,
                );
            }
        }
        Play => tri(12., 12., 8.),
        Double => {
            tri(7., 12., 6.);
            tri(16., 12., 6.);
        }
        Triple => {
            tri(5., 12., 4.81);
            tri(12., 12., 4.81);
            tri(19., 12., 4.81);
        }
        Skip => {
            tri(6., 12., 6.);
            tri(14., 12., 6.);
            seg(21., 5., 21., 19.);
        }
        Close => {
            seg(5., 5., 19., 19.);
            seg(5., 19., 19., 5.);
        }
        Plus | Minus => {
            seg(4., 12., 20., 12.);
            if matches!(icon, Plus) {
                seg(12., 4., 12., 20.);
            }
        }
        Left => path(&[[15.5, 4.], [7.5, 12.], [15.5, 20.]]),
        Right => path(&[[8., 4.], [16., 12.], [8., 20.]]),
        Up => path(&[[4., 16.], [12., 8.], [20., 16.]]),
        Down => path(&[[4., 8.], [12., 16.], [20., 8.]]),
        Reset | Rotate | Undo | Redo => {
            let dir = if matches!(icon, Redo | Rotate) {
                -1.
            } else {
                1.
            };
            let to = |x: f32| 12. + dir * (x - 12.);
            path(&[
                [to(4.), 11.],
                [to(6.), 7.],
                [to(11.), 4.],
                [to(17.), 5.],
                [to(21.), 10.],
                [to(20.), 16.],
                [to(16.), 20.],
                [to(9.), 20.],
            ]);
            path(&[[to(3.), 5.], [to(3.), 12.], [to(10.), 12.]]);
        }
        Check => path(&[[3., 12.], [9., 18.], [21., 5.]]),
        Move => {
            seg(2., 12., 22., 12.);
            seg(12., 2., 12., 22.);
            for s in [-1., 1.] {
                let (a, b) = (12. + 10. * s, 12. + 6. * s);
                path(&[[b, 8.], [a, 12.], [b, 16.]]);
                path(&[[8., b], [12., a], [16., b]]);
            }
        }
        Floors => {
            path(&[[2., 8.], [12., 3.], [22., 8.], [12., 13.], [2., 8.]]);
            for i in [12., 16.] {
                path(&[[2., i], [12., i + 5.], [22., i]]);
            }
        }
        Storage => {
            tile(3., 8., 18., 13.);
            tile(2., 4., 20., 4.);
            seg(9., 12., 15., 12.);
        }
        Dice => {
            tile(3., 3., 18., 18.);
            for (x, y) in [(7., 7.), (17., 7.), (7., 17.), (17., 17.), (12., 12.)] {
                dot(x, y, 1.6);
            }
        }
        Zoom | Search => {
            ring(10., 10., 6.71);
            seg(15., 15., 21., 21.);
            if matches!(icon, Zoom) {
                seg(6., 10., 14., 10.);
                seg(10., 6., 10., 14.);
            }
        }
        Trash => {
            seg(3., 6., 21., 6.);
            tile(6., 6., 12., 15.);
            seg(9., 3., 15., 3.);
            seg(10., 10., 10., 17.);
            seg(14., 10., 14., 17.);
        }
        Paint => {
            tile(3., 4., 15., 7.);
            path(&[[18., 7.], [21., 7.], [21., 14.], [12., 14.], [12., 22.]]);
        }
        Spark | Star => {
            path(&[
                [12., 2.],
                [15., 9.],
                [22., 12.],
                [15., 15.],
                [12., 22.],
                [9., 15.],
                [2., 12.],
                [9., 9.],
                [12., 2.],
            ]);
        }
        Journey => {
            path(&[
                [2., 5.],
                [9., 3.],
                [15., 6.],
                [22., 4.],
                [22., 19.],
                [15., 21.],
                [9., 18.],
                [2., 20.],
                [2., 5.],
            ]);
            seg(9., 3., 9., 18.);
            seg(15., 6., 15., 21.);
        }
        Meal => {
            seg(6., 3., 6., 22.);
            path(&[[3., 3.], [3., 11.], [9., 11.], [9., 3.]]);
            path(&[[19., 22.], [19., 3.], [16., 6.], [15., 14.], [19., 14.]]);
        }
        Drink => {
            tile(3., 7., 14., 13.);
            path(&[[17., 9.], [21., 9.], [21., 14.], [17., 16.]]);
            seg(7., 4., 7., 1.5);
            seg(12., 4., 12., 1.5);
        }
        Toilet => {
            tile(3., 3., 6., 10.);
            seg(4., 13., 21., 13.);
            path(&[
                [5., 13.],
                [6., 17.],
                [6., 21.],
                [15., 21.],
                [15., 18.],
                [19., 16.],
                [21., 13.],
            ]);
            seg(13., 10., 21., 10.);
        }
        Shower => {
            path(&[[3., 21.], [3., 6.], [5., 3.], [9., 3.], [13., 6.]]);
            path(&[[9., 11.], [9., 8.], [14., 5.], [17., 5.], [9., 13.]]);
            for j in 0..3 {
                let d = j as f32 * 3.;
                seg(12. + d, 15. - d, 13. + d, 16. - d);
                seg(15. + d, 18. - d, 16. + d, 19. - d);
            }
        }
        Gamepad => {
            path(&[
                [2., 17.],
                [4., 7.],
                [7., 5.],
                [17., 5.],
                [20., 7.],
                [22., 17.],
                [20., 19.],
                [15., 15.],
                [9., 15.],
                [4., 19.],
                [2., 17.],
            ]);
            seg(6., 10., 10., 10.);
            seg(8., 8., 8., 12.);
            dot(15., 11., 1.14);
            dot(17.5, 8.5, 1.14);
        }
        Television => {
            tile(2., 5., 20., 13.);
            seg(7., 21., 17., 21.);
            tri(12., 11.5, 3.6);
        }
        Phone => {
            tile(6., 2., 12., 20.);
            seg(10., 18.5, 14., 18.5);
        }
        Music => {
            path(&[[8., 18.], [8., 6.], [20., 3.], [20., 15.]]);
            seg(8., 10., 20., 7.);
            ring(5., 18., 3.);
            ring(17., 15., 3.);
        }
        Chat => {
            path(&[
                [3., 4.],
                [21., 4.],
                [21., 17.],
                [13., 17.],
                [7., 21.],
                [7., 17.],
                [3., 17.],
                [3., 4.],
            ]);
            for x in [8., 12., 16.] {
                dot(x, 10.5, 1.09);
            }
        }
        Bed => {
            tile(2., 11., 20., 7.);
            seg(2., 5., 2., 21.);
            seg(22., 16., 22., 21.);
            tile(4., 7., 6., 4.);
        }
        Water => {
            path(&[
                [12., 2.],
                [19., 12.],
                [19., 17.],
                [16., 20.],
                [12., 21.],
                [8., 20.],
                [5., 17.],
                [5., 12.],
                [12., 2.],
            ]);
        }
        Tree => {
            path(&[[12., 2.], [21., 17.], [3., 17.], [12., 2.]]);
            seg(12., 17., 12., 22.);
        }
        Art => {
            tile(2., 4., 20., 16.);
            path(&[[4., 18.], [10., 11.], [13., 15.], [16., 12.], [20., 18.]]);
            dot(16., 8., 1.8);
        }
        Fitness => {
            seg(3., 12., 21., 12.);
            tile(4., 6., 3., 12.);
            tile(17., 6., 3., 12.);
        }
        Power => path(&[
            [14., 2.],
            [5., 14.],
            [11., 14.],
            [10., 22.],
            [19., 10.],
            [13., 10.],
            [14., 2.],
        ]),
        Warning => {
            path(&[[12., 2.], [22., 20.], [2., 20.], [12., 2.]]);
            seg(12., 8., 12., 14.);
            dot(12., 17., 1.2);
        }
    }
}

pub(super) fn icon(ui: &Ui, r: Rect, what: Icon, active: bool, tip: &str) -> bool {
    let res = plate(ui, r, active);
    glyph(
        ui.painter(),
        what,
        r.center(),
        (r.height() * 0.636).min(24.),
        if active { DEEP } else { PAPER },
    );
    res.help(tip).clicked()
}
pub(super) fn labeled(ui: &Ui, r: Rect, what: Icon, title: &str, active: bool) -> Response {
    let res = plate(ui, r, active);
    res.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, res.enabled(), title));
    let c = if active { DEEP } else { PAPER };
    glyph(ui.painter(), what, pt(r.left() + 18., r.center().y), 19., c);
    fit_text(
        ui.painter(),
        inset(r, 34., 0., r.width() - 37., r.height()),
        title,
        14.,
        c,
    );
    res
}

pub(super) fn heading(p: &Painter, r: Rect, title: impl ToString) {
    txt(p, r.left() + 16., r.top() + 20., title, 19., PAPER);
}
pub(super) fn disabled(ui: &Ui, r: Rect, title: impl AsRef<str>, reason: &str) {
    let p = ui.painter();
    blank(p, r);
    fit_text(p, r.shrink2(v(8., 0.)), title, 13., MUTE);
    ui.interact(
        r,
        ui.scope_id()
            .with(("why-disabled", r.left().to_bits(), r.top().to_bits())),
        Sense::hover(),
    )
    .help(reason);
}
pub(super) fn swatch(rgb: u32) -> Color {
    Color::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}
pub(super) fn pages(ui: &Ui, r: Rect, page: &mut usize, n: usize, per: usize) {
    let max = n.div_ceil(per).max(1);
    *page = (*page).min(max - 1);
    if max <= 1 {
        return;
    }
    let prev = Rect::from_min_size(r.min, v(32., r.height()));
    let next = prev.translate(v(r.width() - 32., 0.));
    if icon(ui, prev, Icon::Left, false, "Previous page") {
        *page = (*page + max - 1) % max;
    }
    if icon(ui, next, Icon::Right, false, "Next page") {
        *page = (*page + 1) % max;
    }
    mid(
        ui.painter(),
        r,
        format!("{} / {}", *page + 1, max),
        13.,
        SOFT,
    );
}
pub(super) fn wheel(ui: &Ui, r: Rect, page: &mut usize, n: usize, per: usize) {
    let over = ui.ctx().pointer_hover_pos().is_some_and(|p| r.contains(p));
    if over {
        let y = ui.input(|i| {
            i.events
                .iter()
                .find_map(|e| {
                    if let egui::Event::MouseWheel { delta, .. } = e {
                        Some(delta.y)
                    } else {
                        None
                    }
                })
                .unwrap_or(0.)
        });
        if y < 0. {
            *page = (*page + 1).min(n.div_ceil(per).saturating_sub(1));
        }
        if y > 0. {
            *page = page.saturating_sub(1);
        }
    }
}
pub(super) fn moment(time: u64, now: u64) -> String {
    let days = (now / DAY).saturating_sub(time / DAY);
    if days == 0 {
        hm_short(time)
    } else if days < 7 {
        format!("{} {}", &super::weekday(time)[..3], hm_short(time))
    } else {
        format!("{days}d ago")
    }
}
fn hm_short(t: u64) -> String {
    super::hm(t)
}

#[test]
fn household_text_keeps_its_contrast_even_on_hover_and_focus() {
    let light = |c: Color| {
        let [r, g, b, _] = c.to_array().map(|u| {
            let x = f32::from(u) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    for front in [PAPER, SOFT, MUTE, FOAM, BLUE, GRASS, GOLD, BAD, SHEET] {
        for back in [CARD, DEEP, PLATE, HOVER] {
            let ratio = light(front) / light(back);
            assert!(ratio >= 4.5, "{front:?} on {back:?} is {ratio:0.2} to 1");
        }
    }
    for fill in [GOLD, FOAM, BAD] {
        assert!(light(fill.lerp_to_gamma(DEEP, 0.15)) / light(DEEP) >= 4.5);
    }
}

/// Shared keyboard and clear controls for all search boxes.
pub(super) fn search_field(
    ui: &mut Ui,
    area: Rect,
    id: &str,
    label: &str,
    query: &mut String,
    typing: &mut bool,
    focus_on_open: bool,
) -> bool {
    let p = ui.painter().clone();
    box_fill(&p, area, 9, DEEP);
    glyph(&p, Icon::Search, area.left_center() + v(16., 0.), 17., SOFT);
    let clear = !query.is_empty();
    let field = inset(
        area,
        31.,
        1.,
        area.width() - if clear { 85. } else { 37. },
        area.height() - 2.,
    );
    let response = ui.put(
        field,
        egui::TextEdit::singleline(query)
            .id_salt(id)
            .hint_text(egui::RichText::new(label).color(SOFT))
            .char_limit(48)
            .text_color(PAPER)
            .font(FontId::proportional(15.))
            .frame(egui::Frame::NONE)
            .align(Align::LEFT_CENTER)
            .desired_width(field.width()),
    );
    super::replay::geometry::observe(&response);
    super::replay::geometry::describe(&response, label);
    if ui.is_enabled()
        && (ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F))
            || focus_on_open)
    {
        response.request_focus();
    }
    *typing = response.has_focus();
    if *typing {
        rim(&p, area, 9, FOAM);
    }
    if clear {
        let b = rect(area.right() - 50., area.top() + 2., 48., area.height() - 4.);
        let reset = plate(ui, b, false);
        mid(&p, b, "Clear", 13., PAPER);
        if reset.help("Clear search").clicked() {
            response.request_focus();
            *typing = true;
            query.clear();
            return true;
        }
    }
    response.changed()
}
