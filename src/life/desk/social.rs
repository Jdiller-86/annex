//! The contact list and the in-world menu have the same sections and order.
//! Don't reorder targets under the pointer as a listener's mood changes.
use super::*;
use Command as C;
use family::Topic;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Group {
    #[default]
    Actions,
    Together,
    Romance,
    Chat,
    Personal,
    Support,
}

fn can_date(a: &Person, b: &Person) -> bool {
    a.bio.stage().adult()
        && b.bio.stage().adult()
        && a.bond(b.id).is_some_and(|r| !r.relation.family())
        && b.bond(a.id).is_some_and(|r| !r.relation.family())
}

/// A short explanation for players choosing between two similar actions.
/// Specific conversation topics get their feedback from Topic::answer.
pub(super) fn intent(a: &Person, b: &Person, act: Act) -> Option<&'static str> {
    use Act::*;
    Some(match act {
        Chat if a.has(Trait::Listener) => "Your listening skills help build trust",
        Chat => "Spend time together and build closeness",
        Hug => "Offer comfort and strengthen your bond",
        Gift => "Give them a reason to remember you",
        Joke if a.risky_joke(b) => "They may take it badly until they know you better",
        Joke => "Have fun and get a little closer",
        Argue => "This can hurt your relationship",
        Sorry => "Rebuild trust after a disagreement",
        Teach => "Improve their logic and school performance",
        Share => "Have a meal and catch up together",
        Duet => "Work on music together",
        Care => "Help with food, hygiene and health",
        Call => "Keep in touch while apart",
        Invite => "Invite them to spend time here",
        Join => "Invite them to become part of your household",
        Goodbye => "End the visit",
        Favor => "Ask them to cover your shift today",
        Flirt => "Show romantic interest",
        Date => "Make time for romance",
        Propose => "Become partners",
        Marry => "Exchange vows and become spouses",
        Split => "End your relationship as a couple",
        _ => return None,
    })
}

impl Group {
    fn label(self) -> &'static str {
        match self {
            Self::Actions => "Actions",
            Self::Together => "Together",
            Self::Romance => "Romance",
            Self::Chat => "Chat",
            Self::Personal => "Personal",
            Self::Support => "Support",
        }
    }
    fn offers(self, f: &Household, b: &Person, now: u64) -> Vec<Order> {
        use Act::*;
        let a = f.active();
        let local = f.at_home(b.id, now);
        let resident = f.index(b.id).is_some();
        let visits = f.guests.iter().any(|v| v.person.id == b.id);
        let choices: &[Act] = match self {
            Self::Actions if !local => &[Call, Invite, Favor],
            Self::Actions => &[Chat, Joke, Hug, Gift, Sorry, Argue],
            Self::Together if local => &[Share, Duet, Care, Teach, Favor, Join, Goodbye],
            Self::Romance if local && can_date(a, b) => &[Flirt, Date, Propose, Marry, Split],
            Self::Together | Self::Romance => return vec![],
            Self::Chat | Self::Personal | Self::Support => {
                if a.bio.age < 6 || b.bio.age < 6 {
                    return vec![];
                }
                let offset = match self {
                    Self::Chat => 0,
                    Self::Personal => 6,
                    _ => 12,
                };
                return Topic::ALL[offset..offset + 6]
                    .iter()
                    .map(|&t| Order::conversation(b.id, t, !local))
                    .collect();
            }
        };
        choices
            .iter()
            .copied()
            .filter(|&v| {
                v.allowed_for(a)
                    && match v {
                        Invite | Goodbye => !resident,
                        Join => !resident && !visits && b.bio.stage().adult(),
                        Care => !b.bio.stage().adult() || b.sick || b.need(Need::Health) <= 65.,
                        Teach => b.bio.stage().student(),
                        Favor => b.bio.stage().adult(),
                        _ => true,
                    }
            })
            .map(|v| Order::person(v, b.id))
            .collect()
    }
}

impl Desk {
    pub(super) fn social_options(
        &mut self,
        ui: &Ui,
        r: Rect,
        f: &Household,
        b: &Person,
        now: u64,
    ) -> (Rect, Vec<Order>) {
        use Group::*;
        let mut sections = [Actions, Together, Romance, Chat, Personal, Support]
            .into_iter()
            .map(|k| (k, k.offers(f, b, now)))
            .filter(|(_, list)| !list.is_empty())
            .collect::<Vec<_>>();
        if sections.is_empty() {
            return (r, vec![]);
        }
        if !sections.iter().any(|s| s.0 == self.talk) {
            self.talk = sections[0].0;
            self.page = 0;
        }
        let n = sections.len();
        let columns = if n <= 4 { n } else { 3 };
        let stride = (r.width() + 4.) / columns as f32;
        for (k, (group, _)) in sections.iter().enumerate() {
            let cell = inset(
                r,
                (k % columns) as f32 * stride,
                (k / columns) as f32 * 34.,
                stride - 4.,
                30.,
            );
            if button(ui, cell, group.label(), *group == self.talk) {
                self.talk = *group;
                self.page = 0;
            }
        }
        let pos = sections.iter().position(|s| s.0 == self.talk).unwrap();
        let list = sections.swap_remove(pos).1;
        (live::below(r, 34. * n.div_ceil(columns) as f32 + 4.), list)
    }
    pub(super) fn social_menu(&mut self, g: &mut Game, ui: &Ui, at: Pos2, id: Id) {
        let w = g.life.world.as_ref().unwrap();
        let f = w.live().unwrap();
        let Some(b) = f.person(id).filter(|_| f.at_home(id, w.clock.now)) else {
            self.pop = None;
            return;
        };
        let a = f.active();
        let now = w.clock.now;
        let layout = controls::Layout::new(ui.max_rect());
        let p = ui.painter();
        // Place the menu next to the clicked person. Their face and the
        // floor controls stay accessible even at the smallest layout.
        let height = 356.;
        let free_left = at.x - controls::EDGE - 20.;
        let free_right = layout.camera.left() - at.x - 29.;
        let left = free_left >= 390. && (at.x < ui.max_rect().center().x || free_right < 390.);
        let width = if left { free_left } else { free_right }.clamp(390., 423.);
        let x = if left { at.x - width - 20. } else { at.x + 20. };
        let y = (at.y - height * 0.4).clamp(
            controls::HEADER + if g.hud { 62. } else { 2. },
            layout.daily.top() - height - 9.,
        );
        let panel = rect(
            x.clamp(controls::EDGE, layout.camera.left() - width - 9.),
            y,
            width,
            height,
        );
        g.tools.blocks.push(panel);
        card(p, panel);
        let r = panel.shrink(9.);
        let resident = f.index(id).is_some();
        let profile = inset(
            r,
            0.,
            0.,
            r.width() - if resident { 150. } else { 42. },
            54.,
        );
        let show = hit(ui, profile);
        if show.hovered() {
            well(p, profile);
        }
        focus(p, profile, &show);
        self.picture(
            ui,
            f,
            Target::Person(id),
            inset(profile, 1., 1., 52., 52.),
            None,
        );
        fit_text(
            p,
            inset(r, 61., 3., profile.width() - 65., 24.),
            b.bio.name(),
            16.,
            PAPER,
        );
        let relation = a.bond(b.id).map_or("Guest", |l| l.relation.name());
        fit_text(
            p,
            inset(r, 61., 28., profile.width() - 65., 22.),
            format!("{}   ·   {}", relation, b.feeling(now)),
            13.,
            FOAM,
        );
        if show
            .help(format!("{}\nSee relationship and memories", b.bio.name()))
            .clicked()
        {
            self.switch(Pane::Connections);
            self.target = Some(Target::Person(id));
            return;
        }
        if resident
            && button(
                ui,
                inset(r, r.width() - 146., 10., 104., 34.),
                "Take control",
                false,
            )
        {
            self.pop = None;
            self.send(C::Select(id, false));
            return;
        }
        if icon(
            ui,
            inset(r, r.width() - 34., 10., 34., 34.),
            Icon::Close,
            false,
            "Close   ·   Esc",
        ) {
            self.pop = None;
            return;
        }
        let (area, orders) = self.social_options(ui, live::below(r, 61.), f, b, now);
        let dx = (area.width() + 5.) * 0.5;
        let mut note = format!("Choose what {} does with {}.", a.bio.first, b.bio.first);
        let mut shade = SOFT;
        for (i, &o) in orders.iter().enumerate() {
            let cell = inset(
                area,
                (i % 2) as f32 * dx,
                (i / 2) as f32 * 55.,
                dx - 5.,
                51.,
            );
            let why = f.available(f.selected_index(), o, now);
            let res = hit(ui, cell);
            if why.is_ok() {
                raised(
                    p,
                    cell,
                    if res.hovered() || res.has_focus() {
                        HOVER
                    } else {
                        PLATE
                    },
                    res.is_pointer_button_down_on(),
                );
            } else {
                blank(p, cell);
                if res.hovered() {
                    rim(p, cell, 7, BAD);
                }
            }
            focus(p, cell, &res);
            let icon = pointer::symbol(o.act);
            let color = if why.is_ok() { FOAM } else { MUTE };
            glyph(p, icon, cell.left_center() + v(17., -8.), 17., color);
            fit_text(
                p,
                inset(cell, 32., 3., cell.width() - 35., 22.),
                o.name(),
                14.,
                if why.is_ok() { PAPER } else { SOFT },
            );
            if res.hovered() || res.has_focus() {
                if let Err(reason) = why {
                    note = reason.to_owned();
                    shade = BAD;
                } else if let Some(t) = o.topic {
                    note = t.answer(a, b, now).clue.to_owned();
                    shade = FOAM;
                } else if let Some(hint) = intent(a, b, o.act) {
                    note = hint.to_owned();
                    shade = if o.act == Act::Argue
                        || o.act == Act::Split
                        || o.act == Act::Joke && a.risky_joke(b)
                    {
                        GOLD
                    } else {
                        FOAM
                    };
                }
            }
            let cost = o.act.price(a);
            let detail = if let Err(why) = why {
                match why {
                    "Build a friendship first" | "Build a little more trust first" => {
                        "Build trust first"
                    }
                    "Get to know each other and flirt first" => "Try flirting first",
                    "Spend more time dating before becoming partners" => "Spend time dating",
                    "Become close partners first" => "Become close partners",
                    "You aren't a couple" => "Couples only",
                    "One of you is already in a relationship" => "Already committed",
                    "They're busy. Give them a little time" => "Busy right now",
                    "Build trust to 55 before moving in" => "Needs 55 trust",
                    "Needs a shift today and a trusted friend with no outstanding favour" => {
                        "Check shift and trust"
                    }
                    "They're away from home" => "Away from home",
                    _ => "Unavailable",
                }
                .to_owned()
            } else if cost > 0 {
                format!("{} min   ·   {}", o.duration(a), money(cost))
            } else {
                format!("{} min", o.duration(a))
            };
            txt(
                p,
                cell.left() + 32.,
                cell.top() + 36.,
                detail,
                13.,
                if why.is_ok() { SOFT } else { BAD },
            );
            res.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, why.is_ok(), o.name())
            });
            if res.clicked() && why.is_ok() {
                self.pop = None;
                self.issue(o);
                return;
            }
        }
        let info = rect(r.left(), r.bottom() - 37., r.width(), 37.);
        well(p, info);
        let galley = p.layout(note, FontId::proportional(13.), shade, info.width() - 16.);
        p.galley(
            pt(info.left() + 8., info.center().y - galley.size().y * 0.5),
            galley,
            shade,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::tests::town;

    #[test]
    fn social_choices_fit_and_respect_age_and_both_sides_of_family_ties() {
        let mut game = town();
        let world = game.life.world.as_mut().unwrap();
        let now = world.clock.now;
        let f = world.live_mut().unwrap();
        let a = f.members[0].id;
        let b = f.members[1].id;
        f.selected = a;
        for age in [3, 5, 6, 12, 15, 17, 18, 24, 65, 78] {
            f.members[0].bio.age = age;
            for other_age in [3, 5, 6, 12, 15, 17, 18, 24, 65, 78] {
                f.members[1].bio.age = other_age;
                for kin in [
                    Kin::Housemate,
                    Kin::Friend,
                    Kin::Sibling,
                    Kin::Child,
                    Kin::Parent,
                    Kin::Relative,
                    Kin::Grand,
                    Kin::Grandchild,
                    Kin::Partner,
                ] {
                    f.members[0].bond_mut(b).relation = kin;
                    f.members[1].bond_mut(a).relation = kin.opposite();
                    let other = &f.members[1];
                    let mut seen = vec![];
                    let mut topics = vec![];
                    for section in [
                        Group::Actions,
                        Group::Together,
                        Group::Chat,
                        Group::Personal,
                        Group::Support,
                        Group::Romance,
                    ] {
                        let choices = section.offers(f, other, now);
                        assert!(choices.len() <= 6);
                        for o in choices {
                            assert_eq!(o.with(), Some(b));
                            assert!(o.act.allowed_for(f.active()));
                            assert!(!seen.contains(&o));
                            if let Some(t) = o.topic {
                                topics.push(t)
                            }
                            seen.push(o);
                        }
                    }
                    assert!(seen.iter().any(|o| o.act == Act::Chat));
                    assert_eq!(
                        seen.iter().any(|o| o.act == Act::Date),
                        age >= 18 && other_age >= 18 && !kin.family()
                    );
                    if age >= 6 && other_age >= 6 {
                        assert_eq!(topics, Topic::ALL);
                    } else {
                        assert!(topics.is_empty());
                    }
                    f.members[1].bond_mut(a).relation = Kin::Relative;
                    assert!(Group::Romance.offers(f, &f.members[1], now).is_empty());
                }
            }
        }
    }
}
