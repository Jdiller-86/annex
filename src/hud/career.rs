//! Rank, the next milestone and the notice when it is reached.
use super::*;
use crate::career::MILESTONES;

const NOTICE: f32 = 9.;

pub(super) fn padlock(p: &Painter, c: Pos2, fg: Color) {
    p.rect_filled(
        Rect::from_center_size(c + vec2(0., 2.5), vec2(9., 7.)),
        0,
        fg,
    );
    let arch: Vec<_> = (0..=8)
        .map(|i| {
            let a = std::f32::consts::PI * (1. + i as f32 / 8.);
            c + vec2(a.cos() * 3., a.sin() * 3.6 - 0.5)
        })
        .collect();
    p.add(egui::Shape::line(arch, Stroke::new(1.5, fg)));
}

impl Game {
    /// A tool button which explains itself while the tool is still locked.
    pub(super) fn tool_button(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        title: &str,
        active: bool,
        tint: Color,
        lock: Option<&'static str>,
    ) -> bool {
        let tall = r.height() > 50.;
        let Some(reason) = lock else {
            let res = button_response(ui, r, if tall { "" } else { title }, active, tint);
            if tall {
                text(
                    ui.painter(),
                    pos2(r.center().x, r.bottom() - 13.),
                    Align2::CENTER_CENTER,
                    title,
                    12.5,
                    if active { INK } else { PAPER },
                );
            }
            return res.clicked();
        };
        let res = ui.interact(r, ui.scope_id().with((title, "locked")), Sense::click());
        let p = ui.painter();
        blank(p, r);
        let dim = SOFT.gamma_multiply(0.55);
        text(
            p,
            if tall {
                pos2(r.center().x, r.bottom() - 13.)
            } else {
                r.center() + vec2(7., 0.)
            },
            Align2::CENTER_CENTER,
            title,
            13.5,
            dim,
        );
        let mark = if tall {
            r.center() - vec2(0., 11.)
        } else {
            pos2(r.left() + 11., r.center().y)
        };
        padlock(p, mark, dim);
        show_focus(p, r, &res);
        if res.on_hover_text(reason).clicked() {
            self.sound.play(crate::sound::Cue::Error);
            self.tell(reason);
        }
        false
    }

    /// The current rank in the strip, over its progress to the next one.
    pub(super) fn rank_cell(&mut self, ui: &mut Ui, r: Rect) {
        let Some((rank, next)) = self.city.rank() else {
            return;
        };
        let p = ui.painter().clone();
        well(&p, r);
        let people = self.simulation.stats.population();
        let y = r.top() + 10.;
        label(&p, r.left() + 8., y, rank.name, 13., PAPER);
        let hint = if let Some(next) = next {
            text(
                &p,
                pos2(r.right() - 8., y),
                Align2::RIGHT_CENTER,
                format!("{} / {}", number(people), number(next.residents)),
                11.5,
                SOFT,
            );
            let span = (next.residents - rank.residents) as f32;
            let done = people.saturating_sub(rank.residents) as f32 / span;
            let track = rect(r.left() + 8., r.bottom() - 8., r.width() - 16., 4.);
            gauge(&p, track, done, GOLD);
            format!(
                "Next   ·   {}\n{} grant\n{}",
                next.name,
                money(next.grant),
                next.unlocks
            )
        } else {
            text(
                &p,
                pos2(r.right() - 8., y),
                Align2::RIGHT_CENTER,
                "Top rank",
                11.5,
                GOOD,
            );
            "Open the milestones".into()
        };
        let res = ui.interact(r, ui.scope_id().with("rank"), Sense::click());
        show_focus(&p, r.shrink(1.), &res);
        if res
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(hint)
            .clicked()
        {
            self.toggle_pane(Pane::Career);
        }
    }

    pub(super) fn milestones(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter();
        let Some(progress) = self.city.progress else {
            label(p, x + 18., y + 62., "This city is a sandbox.", 14., PAPER);
            label(p, x + 18., y + 82., "Every tool is open.", 14., SOFT);
            return;
        };
        for (i, m) in MILESTONES.iter().enumerate() {
            let y = y + 60. + i as f32 * 42.;
            let reached = i <= progress.level as usize;
            let next = i == progress.level as usize + 1;
            let tint = if reached {
                GOOD
            } else if next {
                PAPER
            } else {
                SOFT
            };
            let c = pos2(x + 26., y + 8.);
            if reached {
                tile(p, Rect::from_center_size(c, vec2(17., 17.)), GOOD);
                p.add(egui::Shape::line(
                    vec![c + vec2(-3.5, 0.), c + vec2(-1., 3.), c + vec2(4., -3.)],
                    Stroke::new(1.8, INK),
                ));
            } else {
                padlock(p, c, tint);
            }
            label(p, x + 44., y, m.name, 14.5, tint);
            text(
                p,
                pos2(x + 272., y),
                Align2::RIGHT_CENTER,
                number(m.residents),
                13.,
                tint,
            );
            label(p, x + 44., y + 17., m.unlocks, 12.5, SOFT);
        }
    }

    pub(super) fn notice(&mut self, ui: &mut Ui, w: f32) {
        let Some(banner) = &self.banner else {
            return;
        };
        let age = self.seconds - banner.since;
        if !(0.0..NOTICE).contains(&age) {
            self.banner = None;
            return;
        }
        let banner = banner.clone();
        let r = rect(
            ((w - 440.) * 0.5).max(dock::ADVISOR + 2.).round(),
            0.,
            440.,
            104.,
        );
        self.card(ui, r);
        let p = ui.painter().clone();
        well(&p, r.shrink(8.));
        let glow = 1. - (age / 1.4).min(1.);
        p.rect_stroke(
            r.expand(glow * 6.),
            0,
            Stroke::new(2., GOLD.gamma_multiply(0.35 + 0.65 * glow)),
            StrokeKind::Outside,
        );
        let c = r.center().x;
        for (dy, line, size, color) in [
            (28., &banner.title, 22., GOLD),
            (56., &banner.lines[0], 15., PAPER),
            (79., &banner.lines[1], 14., SOFT),
        ] {
            text(
                &p,
                pos2(c, r.top() + dy),
                Align2::CENTER_CENTER,
                line,
                size,
                color,
            );
        }
        if button(
            ui,
            rect(r.right() - 34., r.top() + 7., 27., 25.),
            "×",
            false,
            GOLD,
        ) {
            self.banner = None;
        }
    }
}

/// Build the ceremony from the same table that guards the tools. A new
/// service or ordinance cannot be omitted by a stale list of rewards.
fn unlocks(level: u8) -> Vec<(dock::Picture, &'static str)> {
    use crate::career::level_for;
    use dock::Picture;
    let mut cards = Vec::new();
    for k in SERVICES {
        if level_for(Tool::Place(k)) == level {
            cards.push((Picture::service(k), k.name()));
        }
    }
    for (road, name) in [
        (RoadKind::Avenue, "Avenues"),
        (RoadKind::Highway, "Highways"),
    ] {
        if level_for(Tool::Road(road)) == level {
            cards.push((Picture::road(road), name));
            if road == RoadKind::Highway {
                cards.push((Picture::junction(0), "Interchanges"));
            }
        }
    }
    if level_for(Tool::Zone(Zone::Office)) == level {
        cards.push((Picture::zone(Zone::Office), "Office zoning"));
    }
    if level == 1 {
        cards.push((Picture::zone(Zone::Housing), "Medium density"));
    }
    if level == 5 {
        cards.push((Picture::zone(Zone::Commerce), "High density"));
    }
    cards
}

impl Game {
    pub(super) fn celebrate(&mut self, ui: &mut Ui, screen: Rect, level: u8) {
        let m = &MILESTONES[level as usize];
        let p = ui.painter().clone();
        let c = screen.center().round();
        let x = c.x;
        let y = c.y - 326.;
        self.tools.blocks.push(screen);
        shade(
            &p,
            screen,
            Color::from_rgba_unmultiplied(9, 16, 23, 194),
            Color::from_rgba_unmultiplied(8, 17, 25, 245),
        );
        let image = self.survey.cards(ui);
        let center = |dy, caption: &str, size, ink| {
            text(
                &p,
                pos2(x, y + dy),
                Align2::CENTER_CENTER,
                caption,
                size,
                ink,
            )
        };
        // A gold skyline and a growing line of rank markers.
        for i in 1..MILESTONES.len() {
            let dx = (i as f32 - 4.5) * 27.;
            let active = i <= level as usize;
            let tint = if active { GOLD } else { LINE };
            let h = 10. + i as f32 * 3.;
            p.rect_filled(rect(x + dx - 10., y + 43. - h, 20., h), 0, tint);
            for floor in 0..i / 2 + 1 {
                for offset in [-4., 4.] {
                    p.rect_filled(
                        rect(x + dx + offset - 2., y + 36. - floor as f32 * 5., 4., 2.),
                        0,
                        INK,
                    );
                }
            }
        }
        for s in [-1., 1.] {
            line(
                &p,
                pos2(x + s * 122., y + 43.),
                pos2(x + s * 426., y + 43.),
                GOLD,
            );
        }
        center(72., &format!("MILESTONE   {}   /   8", level), 15., GOLD);
        center(117., m.name, 50., PAPER);
        center(
            169.,
            &format!(
                "{} residents     •     {} added to your treasury",
                number(m.residents),
                money(m.grant)
            ),
            21.,
            GOOD,
        );
        center(227., "NOW AVAILABLE", 15., GOLD);
        let cards = unlocks(level);
        let w = (943. / cards.len() as f32).floor().min(244.);
        let start = x - w * cards.len() as f32 * 0.5;
        for (i, (photo, name)) in cards.into_iter().enumerate() {
            let r = rect(
                start + w * i as f32 + 5.,
                y + 249.,
                w - 10.,
                (w - 20.) * 0.625 + 46.,
            );
            panel(&p, r);
            let picture = rect(r.left() + 5., r.top() + 5., w - 20., (w - 20.) * 0.625);
            p.image(image, picture, photo.uv(), Color::WHITE);
            p.rect_filled(
                rect(picture.left(), picture.bottom(), picture.width(), 3.),
                0,
                GOLD,
            );
            text(
                &p,
                pos2(r.center().x, r.bottom() - 18.),
                Align2::CENTER_CENTER,
                name,
                15.,
                PAPER,
            );
        }
        let acts: Vec<_> = crate::council::ACTS
            .into_iter()
            .filter(|a| a.level() == level)
            .map(|a| a.name())
            .collect();
        if !acts.is_empty() {
            center(
                474.,
                &format!("New policies     •     {}", acts.join("     /     ")),
                16.,
                PAPER,
            );
        }
        if let Some(bank) = crate::council::OFFERS.iter().find(|o| o.level == level) {
            center(
                501.,
                &format!(
                    "Finance     •     {}     /     {} available to borrow",
                    bank.name,
                    money(bank.amount)
                ),
                16.,
                PAPER,
            );
        }
        if let Some(next) = MILESTONES.get(level as usize + 1) {
            center(
                540.,
                &format!(
                    "Next milestone     •     {} at {} residents",
                    next.name,
                    number(next.residents)
                ),
                16.,
                SOFT,
            );
        } else {
            center(540., "Your city has earned every milestone.", 17., GOLD);
        }
        let action = if self.city.progress.is_some_and(|v| v.level > level) {
            "See next award"
        } else {
            "Return to city"
        };
        if button(ui, rect(x - 125., y + 572., 250., 48.), action, true, GOLD) {
            self.dismiss_award();
        }
        center(
            643.,
            "City paused    •    Press Enter to continue",
            13.,
            SOFT,
        );
    }
}

#[test]
fn every_rank_has_a_visible_reward() {
    for level in 1..MILESTONES.len() as u8 {
        let rewards = unlocks(level);
        assert!((1..=5).contains(&rewards.len()));
        assert!(rewards.iter().all(|(image, _)| image.0 < 40));
    }
}
