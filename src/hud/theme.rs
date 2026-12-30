//! The look of every panel: square steel frames, a title bar, sunken wells for
//! information and raised plates for anything the player can press. Depth
//! always means the same thing, so a control never needs to be guessed at.
use super::*;

/// Text, from most to least prominent.
pub(crate) const PAPER: Color = Color::from_rgb(243, 245, 241);
pub(crate) const SOFT: Color = Color::from_rgb(176, 190, 202);
/// Text and symbols on a light or coloured plate.
pub(crate) const INK: Color = Color::from_rgb(15, 20, 26);

/// The selected choice, and the way forward.
pub(crate) const GOLD: Color = Color::from_rgb(243, 194, 82);
/// Healthy, connected, in profit.
pub(crate) const GOOD: Color = Color::from_rgb(146, 219, 139);
/// Worth attention, then urgent.
pub(crate) const AMBER: Color = Color::from_rgb(255, 162, 77);
pub(crate) const RED: Color = Color::from_rgb(255, 128, 110);

/// Grooves, tracks and inactive marks.
pub(crate) const LINE: Color = Color::from_rgb(76, 91, 106);
/// A raised plate, at rest and under the pointer.
pub(crate) const FACE: Color = Color::from_rgb(63, 77, 91);
pub(crate) const HOVER: Color = Color::from_rgb(92, 111, 130);
const EDGE: Color = Color::from_rgb(7, 10, 13);
pub(crate) const BODY: Color = Color::from_rgb(43, 53, 63);
pub(crate) const WELL: Color = Color::from_rgb(20, 26, 32);
const TITLE: Color = Color::from_rgb(70, 97, 124);

fn mix(a: Color, b: Color, t: f32) -> Color {
    a.lerp_to_gamma(b, t)
}

/// Vertical gradient with hard corners.
pub(crate) fn shade(p: &Painter, r: Rect, top: Color, bottom: Color) {
    let mut mesh = egui::Mesh::default();
    for (y, color) in [(r.top(), top), (r.bottom(), bottom)] {
        mesh.colored_vertex(pos2(r.left(), y), color);
        mesh.colored_vertex(pos2(r.right(), y), color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    p.add(mesh);
}

/// One pixel of light on two edges and shade on the others.
fn bevel(p: &Painter, r: Rect, light: Color, dark: Color) {
    let r = r.shrink(0.5);
    let s = |a, b, c| p.line_segment([a, b], Stroke::new(1., c));
    s(r.left_bottom(), r.right_bottom(), dark);
    s(r.right_top(), r.right_bottom(), dark);
    s(r.left_top(), r.right_top(), light);
    s(r.left_top(), r.left_bottom(), light);
}

/// Outer frame of a panel: shadow, black line, steel rim, inner lip, body.
pub(crate) fn panel(p: &Painter, r: Rect) {
    p.rect_filled(r.translate(vec2(3., 4.)), 0, Color::from_black_alpha(86));
    p.rect_filled(r, 0, EDGE);
    let rim = r.shrink(1.);
    shade(
        p,
        rim,
        Color::from_rgb(110, 129, 148),
        Color::from_rgb(58, 71, 84),
    );
    bevel(
        p,
        rim,
        Color::from_rgb(163, 180, 196),
        Color::from_rgb(34, 42, 51),
    );
    let lip = rim.shrink(2.);
    p.rect_filled(lip, 0, EDGE);
    shade(
        p,
        lip.shrink(1.),
        mix(BODY, PAPER, 0.045),
        mix(BODY, EDGE, 0.16),
    );
}

/// The bar along the foot of the screen. Only its top edge shows a rim,
/// so it reads as part of the frame of the window.
pub(crate) fn bar(p: &Painter, r: Rect) {
    let shadow = rect(r.left(), r.top() - 7., r.width(), 7.);
    shade(p, shadow, Color::TRANSPARENT, Color::from_black_alpha(105));
    shade(p, r, mix(BODY, PAPER, 0.05), mix(BODY, EDGE, 0.26));
    let edge = |y: f32, h: f32, c: Color| {
        p.rect_filled(rect(r.left(), r.top() + y, r.width(), h), 0, c);
    };
    edge(0., 1., EDGE);
    edge(1., 1., Color::from_rgb(163, 180, 196));
    edge(2., 1., Color::from_rgb(92, 109, 126));
}

/// Title strip across the top of a panel, down to `bottom`.
pub(crate) fn title_bar(p: &Painter, r: Rect, bottom: f32) {
    let bar = Rect::from_min_max(r.min + vec2(4., 4.), pos2(r.right() - 4., bottom));
    shade(p, bar, mix(TITLE, PAPER, 0.13), mix(TITLE, EDGE, 0.33));
    bevel(p, bar, mix(TITLE, PAPER, 0.42), mix(TITLE, EDGE, 0.58));
    p.rect_filled(rect(bar.left(), bottom, bar.width(), 1.), 0, EDGE);
    // A gold key at the head of the strip marks it as a title.
    let key = rect(bar.left() + 5., bar.top() + 7., 3., bar.height() - 14.);
    p.rect_filled(key, 0, GOLD);
}

/// Sunken section which groups related figures or a tray of buttons.
pub(crate) fn well(p: &Painter, r: Rect) {
    p.rect_filled(r, 0, WELL);
    bevel(p, r, EDGE, mix(BODY, PAPER, 0.20));
    let inner = r.shrink(1.);
    let shadow = Color::from_black_alpha(96);
    p.rect_filled(
        rect(inner.left(), inner.top(), inner.width(), 2.),
        0,
        shadow,
    );
}

/// Raised plate. A pressed one takes the light from below.
pub(crate) fn plate(p: &Painter, r: Rect, face: Color, pressed: bool) {
    p.rect_filled(r, 0, EDGE);
    let r = r.shrink(1.);
    let (up, down) = (mix(face, PAPER, 0.12), mix(face, EDGE, 0.20));
    let (light, dark) = (mix(face, PAPER, 0.38), mix(face, EDGE, 0.48));
    if pressed {
        shade(p, r, mix(face, EDGE, 0.10), mix(face, PAPER, 0.10));
        bevel(p, r, mix(face, EDGE, 0.42), light);
    } else {
        shade(p, r, up, down);
        bevel(p, r, light, dark);
    }
}

/// Plate which cannot be pressed at the moment.
pub(crate) fn blank(p: &Painter, r: Rect) {
    p.rect_filled(r, 0, mix(BODY, EDGE, 0.30));
    p.rect_stroke(
        r,
        0,
        Stroke::new(1., mix(BODY, EDGE, 0.62)),
        StrokeKind::Inside,
    );
}

/// Sunken track filled to a proportion.
pub(crate) fn gauge(p: &Painter, r: Rect, t: f32, tint: Color) {
    p.rect_filled(r.expand(1.), 0, EDGE);
    p.rect_filled(r, 0, mix(WELL, LINE, 0.55));
    let width = r.width() * t.clamp(0., 1.);
    if width > 0. {
        let full = Rect::from_min_size(r.min, vec2(width, r.height()));
        shade(p, full, mix(tint, PAPER, 0.30), mix(tint, EDGE, 0.22));
    }
}

/// Coloured tile with a dark border, for symbols and keys.
pub(crate) fn tile(p: &Painter, r: Rect, tint: Color) {
    p.rect_filled(r, 0, EDGE);
    let r = r.shrink(1.);
    shade(p, r, mix(tint, PAPER, 0.16), mix(tint, EDGE, 0.16));
    bevel(p, r, mix(tint, PAPER, 0.45), mix(tint, EDGE, 0.36));
}

/// Dark slip for a line of text over the city.
pub(crate) fn slip(p: &Painter, r: Rect) {
    p.rect_filled(r.translate(vec2(2., 3.)), 0, Color::from_black_alpha(80));
    p.rect_filled(r, 0, EDGE);
    p.rect_filled(r.shrink(1.), 0, Color::from_rgb(98, 116, 134));
    p.rect_filled(r.shrink(2.), 0, WELL);
}

/// Darken the city behind a dialog.
pub(crate) fn veil(p: &Painter, screen: Rect) {
    p.rect_filled(screen, 0, Color::from_black_alpha(140));
}

/// Tooltips and text fields come from egui. Give them the same edges.
pub(crate) fn install(ctx: &egui::Context) {
    let id = egui::Id::unique("annex-theme");
    if ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, true));
    let mut v = egui::Visuals::dark();
    let square = egui::CornerRadius::ZERO;
    v.window_corner_radius = square;
    v.menu_corner_radius = square;
    v.window_fill = mix(BODY, EDGE, 0.25);
    v.panel_fill = BODY;
    v.window_stroke = Stroke::new(1., Color::from_rgb(140, 158, 176));
    v.extreme_bg_color = WELL;
    v.override_text_color = Some(PAPER);
    v.selection.bg_fill = mix(TITLE, PAPER, 0.12);
    v.selection.stroke = Stroke::new(1., GOLD);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = square;
        w.expansion = 0.;
    }
    v.widgets.hovered.bg_stroke = Stroke::new(1., HOVER);
    ctx.set_visuals(v);
}
