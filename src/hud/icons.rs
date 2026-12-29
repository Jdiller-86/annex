//! Symbols for the dock. Each has one accent colour, so a category can be
//! told apart before its name is read. Everything is drawn from primitives.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Compass(f32),
    Alert,
    Inspect,
    Road,
    Zone,
    Utilities,
    Civic,
    Transit,
    Remove,
    Undo,
    Layers,
    Lines,
    Districts,
    Region,
    Climate,
    Budget,
    City,
    Guide,
}

pub(super) const TOOLS: [Icon; 8] = [
    Icon::Inspect,
    Icon::Road,
    Icon::Zone,
    Icon::Utilities,
    Icon::Civic,
    Icon::Transit,
    Icon::Remove,
    Icon::Undo,
];
pub(super) const DESKS: [Icon; 4] = [Icon::Layers, Icon::Budget, Icon::City, Icon::Guide];
/// Sections of the City panel.
pub(super) const OFFICES: [Icon; 4] = [Icon::Districts, Icon::Region, Icon::Lines, Icon::Climate];

const SKY: Color = Color::from_rgb(120, 196, 236);
const LEAF: Color = Color::from_rgb(134, 205, 122);
const SUN: Color = Color::from_rgb(250, 202, 84);
const CLAY: Color = Color::from_rgb(240, 132, 104);
const STEEL: Color = Color::from_rgb(150, 168, 186);

/// A symbol about 22 points across. On a gold plate it is a single dark ink.
pub(super) fn icon(p: &Painter, c: Pos2, kind: Icon, active: bool) {
    let main = if active { INK } else { PAPER };
    let tone = |color: Color| if active { INK } else { color };
    let soft = |color: Color| {
        if active {
            Color::from_rgb(110, 84, 26)
        } else {
            color
        }
    };
    let at = |x: f32, y: f32| c + vec2(x, y);
    let seg = |x: f32, y: f32, u: f32, v: f32, width: f32, color: Color| {
        p.line_segment([at(x, y), at(u, v)], Stroke::new(width, color));
    };
    let block = |x: f32, y: f32, w: f32, h: f32, color: Color| {
        p.rect_filled(Rect::from_min_size(at(x, y), vec2(w, h)), 0, color);
    };
    let shape = |points: &[(f32, f32)], color: Color| {
        let points = points.iter().map(|&(x, y)| at(x, y)).collect();
        p.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
    };
    match kind {
        Icon::Compass(yaw) => {
            p.circle_stroke(c, 10.5, Stroke::new(1.5, tone(STEEL)));
            let n = vec2(yaw.sin(), -yaw.cos());
            let side = vec2(n.y, -n.x) * 3.6;
            for (length, color) in [(9.5, tone(CLAY)), (-9.5, main)] {
                p.add(egui::Shape::convex_polygon(
                    vec![c + n * length, c + side, c - side],
                    color,
                    Stroke::NONE,
                ));
            }
        }
        Icon::Alert => {
            shape(&[(0., -10.5), (11., 9.), (-11., 9.)], AMBER);
            seg(0., -4., 0., 3., 2.6, INK);
            block(-1.3, 4.8, 2.6, 2.6, INK);
        }
        Icon::Inspect => {
            p.circle_filled(at(-2., -2.), 7., soft(SKY).gamma_multiply(0.45));
            p.circle_stroke(at(-2., -2.), 7., Stroke::new(2.2, main));
            seg(3.4, 3.4, 9.5, 9.5, 3.4, main);
        }
        Icon::Road => {
            shape(
                &[(-5., -10.), (5., -10.), (10.5, 10.), (-10.5, 10.)],
                soft(STEEL),
            );
            seg(-5., -10., -10.5, 10., 1.7, main);
            seg(5., -10., 10.5, 10., 1.7, main);
            for (y, h) in [(-9., 3.5), (-2.5, 4.5), (5.5, 4.5)] {
                block(-1., y, 2., h, if active { INK } else { SUN });
            }
        }
        Icon::Zone => {
            for (i, z) in ZONES.into_iter().take(4).enumerate() {
                let (x, y) = ((i % 2) as f32 * 11. - 10.5, (i / 2) as f32 * 11. - 10.5);
                block(x, y, 10., 10., tone(zone_color(z)));
            }
        }
        Icon::Utilities => {
            shape(&[(3., -11.), (-8., 2.), (0., 2.)], tone(SUN));
            shape(&[(8., -2.), (-3., 11.), (0., -2.)], tone(SUN));
        }
        Icon::Civic => {
            shape(&[(0., -11.), (11., -4.5), (-11., -4.5)], tone(SKY));
            for x in [-8.5, -1.5, 5.5] {
                block(x, -3., 3., 9., main);
            }
            block(-11., 7., 22., 3., tone(SKY));
        }
        Icon::Transit => {
            block(-8.5, -10., 17., 17., tone(LEAF));
            let window = if active { GOLD } else { INK };
            block(-6.5, -7., 13., 6., window);
            for x in [-6., 3.] {
                block(x, 2., 3., 2.5, window);
            }
            block(-7., 7., 3.5, 3.5, main);
            block(3.5, 7., 3.5, 3.5, main);
        }
        Icon::Remove => {
            // A dozer: blade, cab and tracks.
            block(-4., -9., 8., 8., tone(SUN));
            block(-2., -7., 4., 4., if active { GOLD } else { INK });
            block(-7., -1., 14., 5., tone(SUN));
            block(-8., 5., 15., 5., main);
            seg(7., 1., 10., 1., 2., main);
            seg(10.4, -4., 10.4, 10., 2.4, tone(CLAY));
        }
        Icon::Undo => {
            shape(&[(-10., -3.5), (-3., -10.), (-3., 3.)], main);
            let bend = [
                (-4., -3.5),
                (4., -3.5),
                (8., 0.),
                (8., 5.),
                (4., 8.5),
                (-5., 8.5),
            ];
            p.add(egui::Shape::line(
                bend.iter().map(|&(x, y)| at(x, y)).collect(),
                Stroke::new(2.6, main),
            ));
        }
        Icon::Layers => {
            for (y, color) in [(5., CLAY), (0., SUN), (-5., LEAF)] {
                let points = [(0., y - 5.5), (11., y), (0., y + 5.5), (-11., y)];
                shape(&points, tone(color));
                let edge: Vec<_> = points.iter().map(|&(a, b)| at(a, b)).collect();
                let rim = if active { GOLD } else { INK };
                p.add(egui::Shape::closed_line(edge, Stroke::new(1., rim)));
            }
        }
        Icon::Lines => {
            seg(-9., 8., -9., -2., 2.6, tone(CLAY));
            seg(-9., -2., 0., -2., 2.6, tone(CLAY));
            seg(0., -2., 9., -8., 2.6, tone(CLAY));
            seg(-9., 8., 9., 8., 2.6, tone(SKY));
            for (x, y) in [(-9., 8.), (0., -2.), (9., -8.), (9., 8.)] {
                p.circle(
                    at(x, y),
                    3.,
                    if active { GOLD } else { INK },
                    Stroke::new(1.7, main),
                );
            }
        }
        Icon::Districts => {
            shape(
                &[(-10.5, -9.), (-1., -10.), (1., 1.), (-9., 3.)],
                tone(LEAF),
            );
            shape(&[(1., -10.), (10.5, -8.), (10., 2.), (3., 1.)], tone(SKY));
            shape(&[(-8.5, 5.), (10., 4.), (7.5, 10.5), (-7., 10.)], tone(SUN));
        }
        Icon::Region => {
            // Goods leave by one road and arrive by the other.
            for (s, color) in [(1., LEAF), (-1., SUN)] {
                let y = -5. * s;
                seg(-9. * s, y, 5. * s, y, 3., tone(color));
                shape(
                    &[(11. * s, y), (4. * s, y - 5.), (4. * s, y + 5.)],
                    tone(color),
                );
            }
        }
        Icon::Climate => {
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                let o = at(3., -3.);
                p.line_segment([o + d * 6.5, o + d * 8.8], Stroke::new(1.7, tone(SUN)));
            }
            p.circle_filled(at(3., -3.), 4.8, tone(SUN));
            let cloud = if active { INK } else { PAPER };
            for (x, y, r) in [(-6.5, 5.5, 3.8), (-1.5, 3.5, 4.8), (4., 6., 3.6)] {
                p.circle_filled(at(x, y), r, cloud);
            }
            block(-6.5, 5.6, 10.5, 3.8, cloud);
        }
        Icon::Budget => {
            for (x, h, color) in [(-10.5, 7., CLAY), (-4., 12., SUN), (2.5, 19., LEAF)] {
                block(x, 9.5 - h, 5.4, h, tone(color));
            }
            seg(-11., 10.5, 11., 10.5, 1.8, main);
        }
        Icon::City => {
            block(-10.5, -2., 6., 12., tone(STEEL));
            block(-3.5, -11., 7., 21., main);
            block(4.5, -5., 6., 15., tone(SKY));
            let window = if active { GOLD } else { INK };
            for y in [-8., -4., 0., 4.] {
                block(-1.8, y, 1.4, 2., window);
                block(0.8, y, 1.4, 2., window);
            }
        }
        Icon::Guide => {
            shape(
                &[(-11., -8.), (0., -5.5), (0., 10.), (-11., 7.5)],
                tone(SKY),
            );
            shape(&[(11., -8.), (0., -5.5), (0., 10.), (11., 7.5)], main);
            seg(0., -5.5, 0., 10., 1.2, if active { GOLD } else { INK });
        }
    }
}

/// One tool in the dock. Neighbours share an edge like keys on a panel.
pub(super) fn tab(ui: &mut Ui, r: Rect, title: &str, img: Icon, active: bool) -> bool {
    let res = ui.interact(r, ui.scope_id().with(("tab", title)), Sense::click());
    let p = ui.painter();
    let face = match (active, res.hovered()) {
        (true, _) => GOLD,
        (_, true) => HOVER,
        _ => FACE,
    };
    plate(p, r, face, active || res.is_pointer_button_down_on());
    icon(p, pos2(r.center().x, r.top() + 18.), img, active);
    text(
        p,
        pos2(r.center().x, r.bottom() - 9.5),
        Align2::CENTER_CENTER,
        title,
        if r.width() < 62. { 11. } else { 12.5 },
        if active { INK } else { PAPER },
    );
    show_focus(p, r, &res);
    res.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
