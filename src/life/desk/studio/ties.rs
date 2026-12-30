//! An explicit direction for every tie. A change is one undo step for
//! either member, including the original feelings in both directions.
use super::*;

pub(super) enum Edit {
    Profile(Id, Box<Profile>),
    Tie(Bond, Bond),
}
impl Edit {
    pub(super) fn affects(&self, who: Id) -> bool {
        match self {
            Self::Profile(id, _) => *id == who,
            Self::Tie(a, b) => a.other == who || b.other == who,
        }
    }
    pub(super) fn swap(&mut self, f: &mut Household, outfit: &mut Attire) {
        match self {
            Edit::Profile(id, previous) => {
                let i = f.index(*id).unwrap();
                let current = &mut f.members[i].bio;
                if current.look.wearing != previous.look.wearing {
                    *outfit = previous.look.wearing;
                }
                std::mem::swap(current, previous);
            }
            Edit::Tie(a, b) => {
                let (i, j) = (f.index(b.other).unwrap(), f.index(a.other).unwrap());
                std::mem::swap(f.members[i].bond_mut(a.other), a);
                std::mem::swap(f.members[j].bond_mut(b.other), b);
            }
        }
    }
}

impl Studio {
    fn change_tie(&mut self, other: Id, kind: Kin) {
        let f = &mut self.roster.draft;
        let who = f.selected;
        let from = f
            .active()
            .bond(other)
            .cloned()
            .unwrap_or_else(|| Bond::new(other, Kin::Stranger));
        if from.relation != kind {
            let to = f
                .person(other)
                .and_then(|p| p.bond(who))
                .cloned()
                .unwrap_or_else(|| Bond::new(who, Kin::Stranger));
            self.error = f.edit_relationship(who, other, kind).err();
            if self.error.is_some() {
                return;
            }
            if self.undo.len() >= 96 {
                self.undo.remove(0);
            }
            self.undo.push(Edit::Tie(from, to));
            self.redo.retain(|e| !e.affects(who) && !e.affects(other));
        }
        self.relative = None;
    }
    pub(super) fn relationships(&mut self, ui: &Ui, r: Rect, images: &mut ImageStore) {
        let p = ui.painter();
        let f = &self.roster.draft;
        let x = f.active();
        let width = r.width();
        let row = |y, h| inset(r, 0., y, width, h);
        if let Some(id) = self.relative
            && let Some(y) = f.person(id)
        {
            if labeled(
                ui,
                inset(r, 0., 0., 170., 33.),
                Icon::Left,
                "All relationships",
                false,
            )
            .clicked()
            {
                self.relative = None;
            }
            for (j, m) in [y, x].into_iter().enumerate() {
                let w = width * 0.5 - 3.;
                let b = inset(r, (w + 6.) * j as f32, 50., w, 78.);
                box_fill(p, b, 8, CARD);
                face(
                    p,
                    inset(b, 9., 8., 62., 62.),
                    images.portrait(ui.ctx(), m.id, &m.bio, m.bio.look.wearing),
                    m.id == x.id,
                );
                fit_text(
                    p,
                    inset(b, 80., 13., w - 84., 25.),
                    m.bio.name(),
                    15.,
                    PAPER,
                );
                txt(
                    p,
                    b.left() + 80.,
                    b.top() + 53.,
                    format!("Age {}", m.bio.age),
                    13.5,
                    SOFT,
                );
            }
            let prompt = format!("{} is {}’s…", y.bio.first, x.bio.first);
            wrap(p, row(148., 49.), prompt, 17., GOLD);
            let old = x.bond(y.id).map_or(Kin::Stranger, |b| b.relation);
            let mut choice = None;
            let dx = (width + 5.) / 3.;
            // Keep family roles in a predictable place even if an age or a
            // current partnership rules one out.
            let roles = [
                Kin::Parent,
                Kin::Child,
                Kin::Sibling,
                Kin::Grand,
                Kin::Grandchild,
                Kin::Relative,
                Kin::Housemate,
                Kin::Friend,
                Kin::Stranger,
                Kin::Partner,
                Kin::Spouse,
            ];
            debug_assert_eq!(roles.len(), Kin::ALL.len());
            for (i, kin) in roles.into_iter().enumerate() {
                let b = inset(
                    r,
                    dx * (i % 3) as f32,
                    203. + (i / 3) as f32 * 51.,
                    dx - 5.,
                    45.,
                );
                if let Err(why) = f.can_relate(x.id, y.id, kin) {
                    disabled(ui, b, kin.name(), why);
                } else if button(ui, b, kin.name(), old == kin) {
                    choice = Some(kin);
                }
            }
            wrap(
                p,
                row(422., 58.),
                "Changing this tie resets both people’s relationship scores. Undo restores them.",
                14.,
                SOFT,
            );
            if let Some(kind) = choice {
                self.change_tie(id, kind);
            }
            return;
        }
        txt(
            p,
            r.left(),
            r.top() + 12.,
            "Family and relationships",
            16.,
            GOLD,
        );
        if f.members.len() == 1 {
            wrap(
                p,
                row(42., 75.),
                "Add a second person to set a relationship. Choose Add child to start with a parent and child.",
                15.,
                SOFT,
            );
            return;
        }
        wrap(
            p,
            row(34., 48.),
            format!(
                "Select a person below to set their relationship to {}.",
                x.bio.first
            ),
            14.,
            SOFT,
        );
        let h = ((r.height() - 85.) / (f.members.len() - 1) as f32).min(78.);
        for (i, y) in f.members.iter().filter(|y| y.id != x.id).enumerate() {
            let b = row(82. + h * i as f32, h - 5.);
            let response = hit(ui, b);
            box_fill(p, b, 8, if response.hovered() { HOVER } else { CARD });
            focus(p, b, &response);
            let side = (b.height() - 10.).min(57.);
            let tile =
                Rect::from_center_size(pt(b.left() + side * 0.5 + 8., b.center().y), v(side, side));
            face(
                p,
                tile,
                images.portrait(ui.ctx(), y.id, &y.bio, y.bio.look.wearing),
                false,
            );
            let name = &y.bio.first;
            let x0 = side + 18.;
            fit_text(
                p,
                inset(b, x0, b.height() * 0.5 - 23., width - x0 - 180., 24.),
                y.bio.name(),
                15.,
                PAPER,
            );
            txt(
                p,
                b.left() + x0,
                b.center().y + 12.,
                format!("Age {}", y.bio.age),
                13.,
                SOFT,
            );
            let kin = x.bond(y.id).map_or(Kin::Stranger, |b| b.relation);
            tail(p, b.right() - 40., b.center().y, kin.name(), 14.5, FOAM);
            glyph(p, Icon::Right, b.right_center() - v(18., 0.), 16., SOFT);
            if response
                .help(format!("Set relationship for {name}"))
                .clicked()
            {
                self.relative = Some(y.id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn studio() -> Studio {
        let g = crate::life::tests::town();
        let mut r = Roster::open(g.life.world.as_ref().unwrap()).unwrap();
        while r.draft.members.len() > 1 {
            r.draft.selected = r.draft.members[1].id;
            r.remove_draft_member().unwrap();
        }
        r.draft.members[0].bio.age = 37;
        Studio::new(r)
    }
    #[test]
    fn ties_are_reversible_from_either_side_and_preserve_both_histories() {
        let mut s = studio();
        let mut d = Dice(47);
        let x = s.roster.draft.selected;
        s.roster.add(Profile::new(&mut d, 33)).unwrap();
        let y = s.roster.draft.selected;
        s.roster.draft.members[0].bond_mut(y).adjust(-14, 8, 0, 700);
        s.roster.draft.members[1].bond_mut(x).adjust(18, -3, 0, 800);
        let snapshot = |s: &Studio| serde_json::to_value(&s.roster.draft.members).unwrap();
        let before = snapshot(&s);
        s.change_tie(x, Kin::Spouse);
        assert!(s.error.is_none());
        let after = snapshot(&s);
        assert_ne!(after, before);
        s.select(x);
        s.restore(true);
        assert!(snapshot(&s) == before);
        s.select(y);
        s.restore(false);
        assert!(snapshot(&s) == after);
        s.roster.remove_draft_member().unwrap();
        s.removed(y);
        s.restore(true);
        assert!(s.undo.is_empty() && s.redo.is_empty());
    }
    #[test]
    fn add_child_establishes_a_whole_family_and_rejects_an_invalid_guardian() {
        let mut s = studio();
        let mut d = Dice(512);
        let r = &mut s.roster;
        let grandma = r.draft.selected;
        r.draft.members[0].bio.age = 62;
        r.add(Profile::new(&mut d, 32)).unwrap();
        let parent = r.draft.selected;
        r.draft
            .edit_relationship(parent, grandma, Kin::Parent)
            .unwrap();
        r.add(Profile::new(&mut d, 36)).unwrap();
        let coparent = r.draft.selected;
        r.draft
            .edit_relationship(parent, coparent, Kin::Partner)
            .unwrap();
        r.draft.selected = parent;
        r.add_child(&mut d).unwrap();
        let first = r.draft.selected;
        let remaining = r.draft.extra;
        assert!(r.add_child(&mut d).is_err());
        assert_eq!(r.draft.extra, remaining);
        r.draft.selected = parent;
        r.add_child(&mut d).unwrap();
        let child = r.draft.active();
        for (id, relation) in [
            (parent, Kin::Parent),
            (coparent, Kin::Parent),
            (grandma, Kin::Grand),
            (first, Kin::Sibling),
        ] {
            assert_eq!(child.bond(id).unwrap().relation, relation);
            assert_eq!(
                r.draft.person(id).unwrap().bond(child.id).unwrap().relation,
                relation.opposite()
            );
        }
        assert_eq!(child.bio.last, r.draft.person(parent).unwrap().bio.last);
        assert_ne!(child.bio.first, r.draft.person(first).unwrap().bio.first);
        r.verify().unwrap();
    }
}
