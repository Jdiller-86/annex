//! Small construction studies use the selected material and show which
//! sides are open before a player commits a change on their lot.
use super::*;

fn shape<const N: usize>(p: &Painter, points: [Pos2; N], c: Color) {
    p.add(egui::Shape::convex_polygon(
        points.into(),
        c,
        Stroke::new(0.73, Color::from_black_alpha(70)),
    ));
}
pub(super) fn piece(p: &Painter, origin: Pos2, tool: Tool, paint: Color) {
    let at = |x: f32, y: f32, z: f32| origin + v((x - z) * 21., (x + z - 1.) * 8. - y * 19. + 7.);
    let wood = Color::from_rgb(197, 143, 102);
    let light = paint.lerp_to_gamma(PAPER, 0.44);
    let dark = paint.lerp_to_gamma(DEEP, 0.39);
    let window = Color::from_rgb(150, 215, 233);
    let floor = if tool == Tool::Floor { paint } else { wood };
    shape(
        p,
        [
            at(0., 0., 0.),
            at(1., 0., 0.),
            at(1., 0., 1.),
            at(0., 0., 1.),
        ],
        floor,
    );
    for i in 1..4 {
        let u = i as f32 * 0.25;
        line(p, at(u, 0., 0.), at(u, 0., 1.), Color::from_black_alpha(55));
    }
    match tool {
        Tool::Room | Tool::Wall(_) | Tool::RemoveWall => {
            let h = if tool == Tool::Wall(Face::Low) {
                0.47
            } else {
                1.
            };
            let point = |x, y| at(x, y, 0.);
            if tool == Tool::Room {
                shape(
                    p,
                    [
                        at(0., 0., 1.),
                        at(0., 0., 0.),
                        at(0., 1., 0.),
                        at(0., 1., 1.),
                    ],
                    dark,
                );
                line(p, at(0., 1., 1.), at(0., 1., 0.), PAPER);
            }
            shape(
                p,
                [point(0., 0.), point(1., 0.), point(1., h), point(0., h)],
                light,
            );
            line(p, point(0., h), point(1., h), PAPER);
            if let Tool::Wall(face) = tool
                && face != Face::Wall
                && face != Face::Low
            {
                let sill = if face == Face::Window { 0.32 } else { 0. };
                let col = match face {
                    Face::Door => wood,
                    Face::Arch => DEEP,
                    _ => window,
                };
                let a = if face == Face::Door { 0.28 } else { 0.155 };
                let b = 1. - a;
                shape(
                    p,
                    [
                        point(a, sill),
                        point(b, sill),
                        point(b, 0.819),
                        point(a, 0.819),
                    ],
                    col,
                );
                if matches!(face, Face::Window | Face::GlassDoor) {
                    line(p, point(0.5, sill), point(0.5, 0.819), PAPER);
                    line(p, point(a, 0.594), point(b, 0.594), PAPER);
                } else if face == Face::Door {
                    p.circle_filled(point(0.615, 0.38), 1.4, GOLD);
                } else {
                    shape(p, [point(a, 0.78), point(0.5, 0.93), point(b, 0.78)], DEEP);
                }
            }
        }
        Tool::Stairs | Tool::RemoveStairs => {
            for i in (0..5).rev() {
                let u = i as f32 * 0.2;
                let y = (u + 0.2) * 0.92;
                shape(
                    p,
                    [
                        at(0.2, y, u),
                        at(0.8, y, u),
                        at(0.8, y, u + 0.2),
                        at(0.2, y, u + 0.2),
                    ],
                    light,
                );
                shape(
                    p,
                    [
                        at(0.2, y, u + 0.2),
                        at(0.8, y, u + 0.2),
                        at(0.8, y - 0.18, u + 0.2),
                        at(0.2, y - 0.18, u + 0.2),
                    ],
                    dark,
                );
            }
        }
        _ => {}
    }
    if matches!(
        tool,
        Tool::RemoveWall | Tool::ClearFloor | Tool::RemoveStairs
    ) {
        p.circle_filled(origin + v(13., 1.), 8., Color::from_rgb(168, 61, 51));
        glyph(p, Icon::Close, origin + v(13., 1.), 13., PAPER);
    }
}
pub(super) fn house(p: &Painter, at: Pos2, roof: Roof, finish: Color) {
    let pos = |x, y| at + v(x, y);
    let wall = Color::from_rgb(226, 207, 177);
    box_fill(
        p,
        Rect::from_two_pos(pos(-24., -1.), pos(24., 16.)),
        1,
        wall,
    );
    for x in [-15., 15.] {
        box_fill(
            p,
            Rect::from_two_pos(pos(x - 4., 3.), pos(x + 4., 11.)),
            1,
            Color::from_rgb(84, 137, 163),
        );
        line(p, pos(x, 3.), pos(x, 11.), PAPER);
    }
    box_fill(
        p,
        Rect::from_two_pos(pos(-3.5, 4.), pos(3.5, 16.)),
        0,
        Color::from_rgb(113, 85, 70),
    );
    let light = finish.lerp_to_gamma(PAPER, 0.33);
    let dark = finish.lerp_to_gamma(DEEP, 0.35);
    let a = pos(-29., 0.);
    let b = pos(29., 0.);
    match roof {
        Roof::Gable => {
            shape(p, [a, b, pos(0., -17.)], light);
            shape(p, [pos(-19., -2.), pos(19., -2.), pos(0., -14.)], wall);
        }
        Roof::Flat => shape(p, [a, b, pos(29., -6.), pos(-29., -6.)], light),
        Roof::Shed => shape(p, [a, b, pos(29., -5.), pos(-29., -17.)], light),
        Roof::Gambrel => shape(
            p,
            [a, b, pos(21., -13.), pos(0., -19.), pos(-21., -13.)],
            light,
        ),
        Roof::Front | Roof::Hip => {
            shape(p, [a, b, pos(17., -14.), pos(-17., -14.)], light);
            shape(p, [a, pos(-17., -14.), pos(-11., 0.)], dark);
            shape(p, [b, pos(17., -14.), pos(11., 0.)], dark);
            if roof == Roof::Front {
                shape(p, [pos(-13., 1.), pos(13., 1.), pos(0., -13.)], wall);
            }
        }
    }
}
pub(super) fn finish(p: &Painter, r: Rect, i: usize, base: Color) {
    box_fill(p, r, 4, base);
    let p = p.with_clip_rect(r);
    let shadow = Color::from_black_alpha(60);
    let gap = match i {
        0..=3 => 6.,
        4 => 5.,
        5..=9 => 9.,
        _ => 3.,
    };
    let count = (r.height() / gap).ceil() as usize;
    for n in 0..count {
        let y = r.top() + gap * n as f32;
        let shift = if i < 4 && n % 2 == 1 { 0.5 } else { 0. };
        if i == 4 {
            for d in 0..(r.width() / 10.).ceil() as usize {
                let x = r.left() + d as f32 * 10.;
                line(&p, pt(x, y), pt(x + 5., y + 4.), shadow);
                line(&p, pt(x + 5., y + 4.), pt(x + 10., y), shadow);
            }
        } else {
            line(
                &p,
                pt(r.left(), y),
                pt(r.right(), y),
                if i < 10 {
                    shadow
                } else {
                    Color::from_white_alpha(31)
                },
            );
            let step = if i < 4 {
                23.
            } else if i >= 10 {
                3.
            } else {
                gap
            };
            for k in 0..(r.width() / step).ceil() as usize {
                let x = r.left() + (k as f32 + shift) * step;
                if i == 9 && (n + k) % 2 == 1 {
                    box_fill(&p, rect(x, y, gap, gap), 0, Color::from_black_alpha(140));
                }
                line(
                    &p,
                    pt(x, y),
                    pt(x, y + gap),
                    if i < 10 {
                        shadow
                    } else {
                        Color::from_black_alpha(24)
                    },
                );
            }
        }
    }
}
