//! The selected person's long view and the figures behind the address.
use super::*;
use Command as C;
use live::below;
fn figure(p: &Painter, r: Rect, i: usize, key: impl ToString, value: impl ToString, color: Color) {
    let y = r.top() + i as f32 * 30. + 15.;
    if i.is_multiple_of(2) {
        box_fill(p, rect(r.left(), y - 14., r.width(), 29.), 0, theme::WELL);
    }
    txt(p, r.left() + 8., y, key, 13.5, SOFT);
    tail(p, r.right() - 8., y, value, 14., color);
}

impl Desk {
    pub(super) fn diary(&mut self, g: &Game, ui: &Ui, r: Rect) {
        let w = g.life.world.as_ref().unwrap();
        let f = w.live().unwrap();
        let now = w.clock.now;
        match self.pane {
            Pane::Mood => self.feelings(ui, r, f, now),
            Pane::Goals => self.goals(ui, r, f, now),
            Pane::Work => self.career(ui, r, f, now),
            Pane::Money => self.bills(ui, r, f, now),
            Pane::Journal => self.book(ui, r, f, now),
            Pane::Home => self.home(ui, r, f, now),
            _ => {}
        }
    }
    fn goals(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let m = f.active();
        let p = ui.painter();
        let r = self.tabs(ui, r, &["Wishes", "Ambition", "Skills", "Rewards"]);
        if self.tab != 2 {
            self.chapter = None;
        }
        let dream = m.bio.dream;
        match self.tab {
            0 => self.wishes(ui, r, f, now),
            1 => {
                let panel = inset(r, 0., 0., r.width(), 133.);
                well(p, panel);
                let left = r.left() + 11.;
                fit_text(
                    p,
                    inset(r, 11., 6., r.width() - 22., 25.),
                    dream.name(),
                    18.,
                    GOLD,
                );
                wrap(
                    p,
                    inset(r, 11., 37., r.width() - 22., 51.),
                    dream.tip(),
                    14.4,
                    PAPER,
                );
                let end = dream.target(m.dreams);
                meter(
                    p,
                    inset(r, 12., 87., r.width() - 24., 9.),
                    m.aspiration as f32 / end as f32,
                    FOAM,
                );
                let y = panel.bottom() - 17.;
                txt(
                    p,
                    left,
                    y,
                    format!("{} / {} steps", m.aspiration, end),
                    13.,
                    PAPER,
                );
                tail(p, panel.right() - 10., y, "+100 reward points", 13., FOAM);
                let traits = below(r, 141.);
                let step = ((traits.height() - 34.) / 5.).min(74.);
                for (i, t) in m.bio.personality().enumerate() {
                    let b = inset(traits, 0., i as f32 * step, r.width(), step - 1.);
                    txt(p, b.left() + 3., b.top() + 10., t.name(), 15., BLUE);
                    wrap(
                        p,
                        inset(b, 3., 19., b.width() - 6., step - 20.),
                        t.hint(),
                        12.8,
                        PAPER,
                    );
                    tail(
                        p,
                        b.right() - 3.,
                        b.top() + 10.,
                        format!("+ {}", t.talent().name()),
                        13.,
                        FOAM,
                    );
                    divider(p, inset(b, 1., step - 1., r.width() - 2., 1.));
                }
                txt(
                    p,
                    r.left() + 3.,
                    r.bottom() - 18.,
                    format!("Goals reached   {}      Points   {}", m.dreams, m.points),
                    14.,
                    GOLD,
                );
            }
            2 if self.chapter.is_some() => self.chapter(ui, r, f, now, self.chapter.unwrap()),
            2 => {
                let h = ((r.height() - 34.) / 10.).min(45.);
                for (i, &skill) in Talent::ALL.iter().enumerate() {
                    let value = m.skills[i];
                    let level = m.level(skill);
                    let b = inset(r, 0., i as f32 * h, r.width(), h);
                    let response = hit(ui, b);
                    if response.hovered() {
                        box_fill(p, b, 0, HOVER);
                    }
                    if response
                        .help("View progress, challenge and ways to practise")
                        .clicked()
                    {
                        self.chapter = Some(skill);
                        self.page = 0;
                    }
                    glyph(
                        p,
                        Icon::Right,
                        b.left_top() + v(12., 12.),
                        14.,
                        if m.distinction(skill) { GOLD } else { FOAM },
                    );
                    txt(p, b.left() + 24., b.top() + 11., skill.name(), 14., PAPER);
                    tail(
                        p,
                        b.right() - 5.,
                        b.top() + 11.,
                        if level >= 10 {
                            "Mastered".into()
                        } else {
                            format!("Level {level}")
                        },
                        13.,
                        if level == 10 { GOLD } else { FOAM },
                    );
                    let col = (b.width() - 10.) / 10.;
                    for n in 0..10 {
                        let progress = (value as f32 / 100. - (n * n) as f32) / (2 * n + 1) as f32;
                        meter(
                            p,
                            inset(b, 5. + col * n as f32, h - 12., col - 3., 6.),
                            progress,
                            if level == 10 { GOLD } else { BLUE },
                        );
                    }
                }
                txt(
                    p,
                    r.left() + 4.,
                    r.bottom() - 16.,
                    "Choose a skill for its journal and challenge.",
                    13.,
                    SOFT,
                );
            }
            _ => {
                figure(p, r, 0, "Reward points", m.points, GOLD);
                let list = below(r, 40.);
                let h = (list.height() / 5.).min(83.);
                for (i, &perk) in Perk::ALL.iter().enumerate() {
                    let b = inset(list, 0., h * i as f32, list.width(), h - 4.);
                    let bought = m.perk(perk);
                    well(p, b);
                    txt(
                        p,
                        b.left() + 9.,
                        b.top() + 17.,
                        perk.name(),
                        15.,
                        if bought { GRASS } else { FOAM },
                    );
                    wrap(
                        p,
                        inset(b, 9., 30., b.width() - 103., 33.),
                        perk.effect(),
                        13.5,
                        PAPER,
                    );
                    let buy = inset(b, b.width() - 88., (b.height() - 29.) * 0.5, 81., 29.);
                    if bought {
                        mid(p, buy, "Earned", 13., GRASS);
                    } else if m.points < 100 {
                        disabled(
                            ui,
                            buy,
                            "100 pts",
                            "Earn more points by improving skills or pursuing an ambition",
                        );
                    } else if action(ui, buy, "100 pts", GOLD) {
                        self.send(C::Perk(perk));
                    }
                }
            }
        }
    }

    fn career(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let p = ui.painter();
        let m = f.active();
        let job = m.work.trade;
        let school = job == Trade::Student;
        let adult = m.bio.stage().adult();
        let tabs: &[&str] = match (adult, job.shift().is_some()) {
            (true, true) => &["Current", "Approach", "Projects", "Find work"],
            (false, true) => &["Current", "Approach", "Projects"],
            (true, false) => &["Current", "Projects", "Find work"],
            _ => &[],
        };
        if self.tab >= tabs.len() {
            self.tab = 0;
        }
        let r = if tabs.is_empty() {
            r
        } else {
            self.tabs(ui, r, tabs)
        };
        if self.tab == 1 && job.shift().is_some() {
            self.approaches(ui, r, f);
            return;
        }
        if tabs.get(self.tab) == Some(&"Projects") {
            self.projects(ui, r, f, now);
            return;
        }
        if tabs.get(self.tab) == Some(&"Find work") {
            let jobs: Vec<_> = Trade::ALL
                .iter()
                .copied()
                .filter(|&t| {
                    t != Trade::Student && t != job && (t != Trade::Retired || m.bio.age >= 60)
                })
                .collect();
            let per = ((r.height() - 34.) / 60.) as usize;
            let start = self.pagination(ui, r, jobs.len(), per);
            for (i, &j) in jobs.iter().skip(start).take(per).enumerate() {
                let b = inset(r, 0., i as f32 * 60., r.width(), 57.);
                let can = j.available(&f.district) || matches!(j, Trade::None | Trade::Retired);
                let label = if j == Trade::None {
                    "Quit job"
                } else {
                    j.name()
                };
                let res = hit(ui, b);
                if can {
                    raised(
                        p,
                        b,
                        if res.hovered() { HOVER } else { PLATE },
                        res.is_pointer_button_down_on(),
                    );
                } else {
                    blank(p, b);
                }
                txt(
                    p,
                    b.left() + 10.,
                    b.top() + 15.,
                    label,
                    15.,
                    if can { PAPER } else { SOFT },
                );
                if let Some(s) = j.shift() {
                    let pay = format!("{} / day", money(s.pay(1)));
                    tail(p, b.right() - 9., b.top() + 15., pay, 14., GRASS);
                    let at = s.place.map_or("Remote", Place::name);
                    let detail = if can {
                        format!(
                            "{}–{}   ·   {at}   ·   {}",
                            hm(s.start as u64),
                            hm((s.start + s.hours * 60) as u64),
                            s.talent.name()
                        )
                    } else {
                        format!("Connect a workplace  ·  {at}")
                    };
                    fit_text(
                        p,
                        inset(b, 10., 27., b.width() - 20., 23.),
                        detail,
                        13.,
                        if can { SOFT } else { BAD },
                    );
                } else {
                    txt(
                        p,
                        b.left() + 10.,
                        b.top() + 38.,
                        "Leave the current career",
                        13.,
                        SOFT,
                    );
                }
                if can
                    && res
                        .help("Choose this job. New roles start at grade 1.")
                        .clicked()
                {
                    self.prompt = Some(Confirm::Job(j));
                }
            }
            return;
        }
        let Some(shift) = job.shift() else {
            txt(
                p,
                r.left() + 5.,
                r.top() + 14.,
                if m.bio.stage() == Stage::Toddler {
                    "Early childhood"
                } else {
                    job.name()
                },
                17.,
                GOLD,
            );
            let words = match job {
                Trade::Retired => {
                    "Your pension arrives at 07:00 each day. You can choose a new career at any time."
                }
                _ if m.bio.stage() == Stage::Toddler => {
                    "Younger children learn at home. A student schedule will start on their sixth birthday."
                }
                _ => {
                    "Select Find work to take a job in the city. Creative work and commissions can also earn money at home."
                }
            };
            wrap(p, below(r, 42.), words, 14., SOFT);
            return;
        };
        let act = if school { Act::School } else { Act::Shift };
        let career = &m.work;
        let today = job.weekday(now / DAY);
        fit_text(
            p,
            inset(r, 4., 0., r.width() - 8., 25.),
            shift.title(career.grade),
            18.,
            GOLD,
        );
        let row = below(r, 35.);
        figure(
            p,
            row,
            0,
            job.name(),
            format!("Grade {} / 10", career.grade),
            PAPER,
        );
        let start = shift.start;
        figure(
            p,
            row,
            1,
            if job.weekday(0) {
                "Mon to Fri"
            } else {
                "Wed to Sun"
            },
            format!(
                "{} – {}",
                hm(start as u64),
                hm((start + shift.hours * 60) as u64)
            ),
            PAPER,
        );
        let trip = f.opening(m, act);
        let reaches = trip.is_ok();
        let way = match trip {
            Ok((Some(place), minutes)) => format!("{}   ·   {minutes} min", place.name()),
            Ok((None, _)) => "Work from home".into(),
            Err(_) => "Unreachable".into(),
        };
        figure(p, row, 2, "Commute", way, if reaches { FOAM } else { BAD });
        if school {
            figure(
                p,
                row,
                3,
                "Attendance",
                format!("{} days   ·   {} missed", career.days, career.missed),
                PAPER,
            );
        } else {
            figure(
                p,
                row,
                3,
                "Pay per shift",
                money(shift.pay(career.grade)),
                GRASS,
            );
        }
        figure(
            p,
            row,
            4,
            shift.talent.name(),
            format!("Level {} / 10", m.level(shift.talent)),
            PAPER,
        );
        figure(p, row, 5, "Personal days", career.leave, PAPER);
        let work = below(row, 193.);
        txt(
            p,
            work.left() + 4.,
            work.top() + 12.,
            format!("Performance   {}", career.score),
            14.,
            SOFT,
        );
        meter(
            p,
            inset(work, 5., 31., r.width() - 10., 8.),
            (career.score + 100) as f32 / 200.,
            if career.score < 0 { BAD } else { GRASS },
        );
        let status = if let Err(s) = trip {
            s.into()
        } else if !today {
            "Day off today".into()
        } else if career.last_shift == Some(now / DAY) {
            if m.task.as_ref().is_some_and(|t| t.order.act == act) {
                format!("In progress   ·   {}", career.day.choice.title(school))
            } else {
                "Today’s shift is covered".into()
            }
        } else if let Some((_, from, _)) = f.obligation(f.selected_index(), now) {
            format!("Leave by {} to arrive on time", hm(from as u64))
        } else {
            "Ready for the day".into()
        };
        wrap(
            p,
            inset(work, 4., 49., r.width() - 8., 42.),
            status,
            14.,
            if reaches { PAPER } else { BAD },
        );
        if career.grade < 10 {
            wrap(
                p,
                inset(work, 4., 91., r.width() - 8., 58.),
                format!(
                    "To advance, reach 90 performance and level {} in {}. Arrive rested and on time.",
                    career.grade.saturating_sub(2),
                    shift.talent.name()
                ),
                13.5,
                SOFT,
            );
        }
        let right = (r.width() - 4.) * 0.5;
        for (i, a) in [act, if school { Act::Homework } else { Act::Leave }]
            .into_iter()
            .enumerate()
        {
            let b = rect(
                r.left() + i as f32 * (right + 4.),
                r.bottom() - 33.,
                right,
                33.,
            );
            let o = if a == Act::Homework {
                f.preferred(f.selected_index(), a, now)
            } else {
                Some(Order::new(a))
            };
            match o.and_then(|o| f.available(f.selected_index(), o, now).ok().map(|_| o)) {
                Some(order) => {
                    if button(ui, b, a.name(), false) {
                        self.issue(order);
                    }
                }
                None => disabled(
                    ui,
                    b,
                    a.name(),
                    o.and_then(|o| f.available(f.selected_index(), o, now).err())
                        .unwrap_or("Place a desk, books or a table"),
                ),
            }
        }
    }
}

impl Desk {
    fn bills(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let p = ui.painter();
        let r = self.tabs(ui, r, &["Overview", "Transactions"]);
        if self.tab == 0 {
            let rent = f.rent();
            let consumption = f.house.consumption(f.members.len() as u32);
            let utilities =
                19 + 7 * f.members.len() as i64 + i64::from(consumption[0] + consumption[1]) / 8;
            let tax = f.district.tax(f.members.len());
            let credit = f.loan.min(200);
            let left = f.next_rent.saturating_sub(now).div_ceil(DAY);
            let total = rent + utilities + credit;
            figure(
                p,
                r,
                0,
                "Household funds",
                money(f.cash),
                if f.cash < total { GOLD } else { GRASS },
            );
            figure(p, r, 1, "Weekly housing", money(rent), PAPER);
            figure(p, r, 2, "Utilities", money(utilities), PAPER);
            figure(p, r, 3, "Loan instalment", money(credit), PAPER);
            figure(
                p,
                r,
                4,
                format!("Next bill in {left} days"),
                money(total),
                GOLD,
            );
            figure(
                p,
                r,
                5,
                format!("Tax at month end  ·  {}%", f.district.rate),
                money(tax),
                PAPER,
            );
            figure(
                p,
                r,
                6,
                "Past due",
                money(f.due),
                if f.due > 0 { BAD } else { PAPER },
            );
            figure(p, r, 7, "Loan remaining", money(f.loan), PAPER);
            let due = below(r, 252.);
            let note = if f.cash < total + tax + f.due {
                "Your next bills exceed cash on hand. Try a commission on a computer, sell furniture you no longer use or check job openings."
            } else {
                "Housing depends on local land value and floor space. The city sets residential tax. Efficient equipment reduces utility costs."
            };
            wrap(
                p,
                inset(due, 5., 0., due.width() - 10., 78.),
                note,
                14.,
                SOFT,
            );
            if let Some(x) = f.promises.first() {
                let name = f
                    .person(x.borrower)
                    .map_or("Friend", |p| p.bio.first.as_str());
                fit_text(
                    p,
                    inset(due, 5., 82., due.width() - 9., 22.),
                    format!("{name} owes $85   ·   Due {}", weekday(x.payday)),
                    14.,
                    FOAM,
                );
            }
            let half = (r.width() - 4.) * 0.5;
            let b = rect(r.left(), r.bottom() - 36., half, 36.);
            if f.due > 0 && f.cash > 0 {
                if button(ui, b, "Pay overdue bills", false) {
                    self.send(C::Repay);
                }
            } else {
                disabled(ui, b, "Pay overdue bills", "No payable arrears");
            }
            let loan = b.translate(v(half + 4., 0.));
            if f.loan > 0 {
                disabled(
                    ui,
                    loan,
                    "Community loan",
                    "Repay your balance before taking a new loan",
                );
            } else if button(ui, loan, "Borrow $1,000", false) {
                self.prompt = Some(Confirm::Loan);
            }
        } else {
            let per = ((r.height() - 34.) / 55.) as usize;
            let start = self.pagination(ui, r, f.ledger.len(), per);
            if f.ledger.is_empty() {
                wrap(
                    p,
                    r,
                    "Purchases, pay and bills will appear here.",
                    15.,
                    SOFT,
                );
            }
            for (i, e) in f.ledger.iter().skip(start).take(per).enumerate() {
                let b = inset(r, 0., i as f32 * 55., r.width(), 52.);
                well(p, b);
                txt(
                    p,
                    b.left() + 9.,
                    b.top() + 14.,
                    moment(e.time, now),
                    13.,
                    SOFT,
                );
                tail(
                    p,
                    b.right() - 9.,
                    b.top() + 14.,
                    money(e.amount),
                    14.,
                    if e.amount >= 0 { GRASS } else { BAD },
                );
                fit_text(
                    p,
                    inset(b, 9., 23., r.width() - 18., 24.),
                    &e.message,
                    13.5,
                    PAPER,
                );
            }
        }
    }

    fn book(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let r = self.tabs(ui, r, &["News", "Recent", "Life events", "Family"]);
        let p = ui.painter();
        if self.tab == 0 {
            let per = ((r.height() - 34.) / 64.) as usize;
            let start = self.pagination(ui, r, f.journal.len(), per);
            for (i, e) in f.journal.iter().skip(start).take(per).enumerate() {
                let b = inset(r, 0., 64. * i as f32, r.width(), 61.);
                well(p, b);
                txt(
                    p,
                    b.left() + 9.,
                    b.top() + 12.,
                    moment(e.time, now),
                    12.5,
                    SOFT,
                );
                if e.amount != 0 {
                    tail(
                        p,
                        b.right() - 9.,
                        b.top() + 12.,
                        money(e.amount),
                        13.,
                        if e.amount > 0 { GRASS } else { BAD },
                    );
                }
                wrap(
                    p,
                    inset(b, 9., 22., b.width() - 18., 38.),
                    &e.message,
                    13.5,
                    PAPER,
                );
            }
            return;
        }
        if self.tab == 3 {
            let per = ((r.height() - 34.) / 73.) as usize;
            let start = self.pagination(ui, r, f.remembered.len(), per);
            if f.remembered.is_empty() {
                wrap(
                    p,
                    r,
                    "Past generations and their memories will appear here. See People for living relatives.",
                    14.5,
                    SOFT,
                );
            }
            for (i, q) in f.remembered.iter().rev().skip(start).take(per).enumerate() {
                let b = inset(r, 0., i as f32 * 73., r.width(), 69.);
                well(p, b);
                let pic = self
                    .images
                    .portrait(ui.ctx(), q.id, &q.bio, q.bio.look.wearing);
                face(p, inset(b, 4., 4., 61., 61.), pic, false);
                fit_text(
                    p,
                    inset(b, 73., 1., b.width() - 78., 22.),
                    q.bio.name(),
                    14.,
                    GOLD,
                );
                txt(
                    p,
                    b.left() + 73.,
                    b.top() + 32.,
                    format!("{} years   ·   {}", q.bio.age, moment(q.day, now)),
                    13.,
                    SOFT,
                );
                if let Some(e) = q.memories.front() {
                    fit_text(
                        p,
                        inset(b, 73., 43., b.width() - 78., 22.),
                        &e.text,
                        13.,
                        PAPER,
                    );
                }
            }
            return;
        }
        let m = f.active();
        let items = if self.tab == 2 {
            &m.history
        } else {
            &m.memories
        };
        let per = ((r.height() - 34.) / 70.) as usize;
        let start = self.pagination(ui, r, items.len(), per);
        if items.is_empty() {
            wrap(
                p,
                r,
                if self.tab == 2 {
                    "Moments such as a promotion, a move or a wedding will stay here."
                } else {
                    "What happens today will shape how this person feels."
                },
                15.,
                SOFT,
            );
        }
        for (i, e) in items.iter().skip(start).take(per).enumerate() {
            let b = inset(r, 0., 70. * i as f32, r.width(), 66.);
            well(p, b);
            let color = if e.feeling >= 0 { GRASS } else { BAD };
            let who = e.who.and_then(|q| f.person(q));
            let width = if let Some(q) = who {
                self.picture(
                    ui,
                    f,
                    Target::Person(q.id),
                    inset(b, 6., 10., 46., 46.),
                    None,
                );
                60.
            } else {
                10.
            };
            fit_text(
                p,
                inset(b, width, 3., b.width() - width - 48., 21.),
                format!("{}   ·   {}", moment(e.when, now), e.place.label()),
                12.5,
                SOFT,
            );
            tail(
                p,
                b.right() - 9.,
                b.top() + 13.,
                format!("{:+}", e.feeling),
                13.,
                color,
            );
            wrap(
                p,
                inset(b, width, 26., b.width() - width - 7., 39.),
                &e.text,
                14.,
                PAPER,
            );
        }
    }
    fn home(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let p = ui.painter();
        let r = self.tabs(ui, r, &["Address", "Rooms", "Rules", "Controls"]);
        let m = f.active();
        if self.tab == 0 {
            fit_text(
                p,
                inset(r, 3., 0., r.width() - 6., 26.),
                &f.house.design,
                16.,
                GOLD,
            );
            let list = below(r, 35.);
            figure(
                p,
                list,
                0,
                "Rooms and floors",
                format!(
                    "{} m²   ·   {} floors",
                    f.house.area(),
                    f.house.levels.len()
                ),
                PAPER,
            );
            figure(
                p,
                list,
                1,
                "Household capacity",
                format!(
                    "{} / {}",
                    f.members.len(),
                    f.members.len() + f.extra as usize
                ),
                PAPER,
            );
            let d = &f.district;
            for (i, (label, ok)) in [
                ("Electricity", d.power()),
                ("Running water", d.water()),
                ("Waste collection", d.refuse()),
            ]
            .into_iter()
            .enumerate()
            {
                figure(
                    p,
                    list,
                    i + 2,
                    label,
                    format!(
                        "{}   ·   {:0.0}%",
                        if ok { "Available" } else { "Shortage" },
                        d.live.supply[i] * 100.
                    ),
                    if ok { GRASS } else { BAD },
                );
            }
            figure(
                p,
                list,
                5,
                "Pollution",
                format!("{:0.0}%", d.live.pollution * 100.),
                if d.live.pollution > 0.5 { BAD } else { SOFT },
            );
            figure(
                p,
                list,
                6,
                "Noise",
                format!("{:0.0}%", d.live.noise * 100.),
                if d.live.noise > 0.5 { BAD } else { SOFT },
            );
            figure(
                p,
                list,
                7,
                "Fresh ingredients",
                f.pantry.fresh,
                if f.pantry.fresh > 2 { PAPER } else { BAD },
            );
            figure(p, list, 8, "Prepared portions", f.pantry.meals, FOAM);
            let text = if !d.power() {
                "The fridge is warming up. Use the city power view before ingredients spoil."
            } else if !d.water() {
                "Plumbing needs a water supply. Check the water view at city hall."
            } else if !d.refuse() {
                "Waste is piling up here. Check collection and capacity in the city."
            } else {
                "Click a need for quick help. Upgrade or switch off appliances to reduce consumption."
            };
            wrap(
                p,
                inset(list, 4., 280., r.width() - 8., 73.),
                text,
                13.7,
                SOFT,
            );
            for (i, a) in [Act::Groceries, Act::Deliver].into_iter().enumerate() {
                let half = (r.width() - 4.) * 0.5;
                let b = rect(
                    r.left() + i as f32 * (half + 4.),
                    r.bottom() - 34.,
                    half,
                    34.,
                );
                let o = Order::new(a);
                if let Err(why) = f.available(f.selected_index(), o, now) {
                    disabled(ui, b, a.name(), why);
                    continue;
                }
                if button(ui, b, format!("{}  {}", a.name(), money(a.price(m))), false) {
                    self.issue(o);
                }
            }
        } else if self.tab == 1 {
            self.room_conditions(ui, r, f, now);
        } else if self.tab == 2 {
            let rules = [
                (
                    format!("{}   ·   {}", m.bio.first, m.autonomy.name()),
                    live::policy(m.autonomy),
                    C::Policy,
                ),
                (
                    format!(
                        "Ageing   ·   {}",
                        if f.lifespan == 0 {
                            "Off".into()
                        } else {
                            format!("{} days per year", f.lifespan)
                        }
                    ),
                    "Applies to everyone in this household. Birthdays can also advance a year.",
                    C::Aging,
                ),
                (
                    (if f.alert {
                        "Ask me about decisions"
                    } else {
                        "Let residents decide"
                    })
                    .to_owned(),
                    "Only the household you play can ask for decisions. Other residents choose for themselves.",
                    C::Alerts,
                ),
            ];
            for (i, (title, note, cmd)) in rules.into_iter().enumerate() {
                let b = inset(r, 0., i as f32 * 112., r.width(), 34.);
                if button(ui, b, title, false) {
                    self.send(cmd);
                }
                wrap(p, inset(b, 4., 42., r.width() - 8., 60.), note, 14., SOFT);
            }
            if labeled(
                ui,
                rect(r.left(), r.bottom() - 34., r.width(), 34.),
                Icon::Family,
                "Visit another address or move",
                false,
            )
            .clicked()
            {
                self.send(C::Directory);
            }
        } else {
            for (i, (key, value)) in [
                ("Switch to city", "F1"),
                ("Pause or resume", "Space"),
                ("Speed", "1   2   3   4"),
                ("Choose resident", "[   ]"),
                ("Follow selected", "L"),
                ("Recenter", "Home"),
                ("Change floor", "Page Up / Down"),
                ("Walls, roof, lens", "V / X / N"),
                ("Rotate furniture", "R"),
                ("Undo or redo", "Ctrl Z / Y"),
                ("Buy or build", "F / B"),
                ("Edit residents", "C"),
                (
                    "Find actions and items",
                    if cfg!(target_os = "macos") {
                        "Command F"
                    } else {
                        "Ctrl F"
                    },
                ),
                ("Back", "Esc or right-click"),
            ]
            .into_iter()
            .enumerate()
            {
                figure(p, r, i, key, value, PAPER);
            }
        }
    }
}

impl Desk {
    fn room_conditions(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let spaces = &f.nav.spaces;
        let m = f.active();
        let here = (!m.task.as_ref().is_some_and(|t| t.away()))
            .then(|| spaces.at(m.at))
            .flatten();
        let p = ui.painter();
        let rows = below(r, 43.);
        let per = (((rows.height() - 32.) / 98.).floor() as usize).max(1);
        let start = self.pagination(ui, rows, spaces.list.len(), per);
        wrap(
            p,
            inset(r, 2., 0., r.width() - 4., 40.),
            format!(
                "Room conditions for {}. Select a room to look inside or switch its lights.",
                m.bio.first
            ),
            13.5,
            SOFT,
        );
        for (k, room) in spaces.list.iter().enumerate().skip(start).take(per) {
            let b = inset(rows, 0., (k - start) as f32 * 98., rows.width(), 93.);
            well(p, b);
            let lights = inset(b, b.width() - 91., 6., 85., 31.);
            let c = f.atmosphere(k, now, Some(m.id));
            let head = rect(
                b.left() + 2.,
                b.top() + 2.,
                b.width() - 95.,
                b.height() - 4.,
            );
            let res = hit(ui, head);
            if res.hovered() || res.has_focus() {
                rim(p, head, 0, FOAM);
            }
            if res.clicked() {
                self.send(C::SeeRoom(k));
            }
            let text = format!(
                "{}   ·   {} m²   ·   L{}",
                room.name,
                room.area,
                room.center.level + 1
            );
            fit_text(
                p,
                inset(b, 9., 4., head.width() - 15., 23.),
                text,
                15.,
                if here == Some(k) { GOLD } else { PAPER },
            );
            let daylight = if c.daylit {
                "Daylight"
            } else if c.switched {
                "Lamplight"
            } else {
                "Dark"
            };
            let noise = if c.noise > 0.54 {
                "Loud"
            } else if c.noise > 0.23 {
                "Some noise"
            } else {
                "Quiet"
            };
            let decor = if c.dirty {
                "Needs cleaning"
            } else if c.decorated {
                "Furnished"
            } else {
                "Plain"
            };
            fit_text(
                p,
                inset(b, 9., 27., head.width() - 14., 20.),
                format!("{daylight}  ·  {noise}  ·  {decor}"),
                13.,
                SOFT,
            );
            let fixtures = || room.furnishings.iter().map(|&n| f.house.items[n]);
            let beds = fixtures()
                .filter(|item| item.form().bed())
                .map(|i| usize::from(action::slots(i)))
                .sum::<usize>();
            let seats = fixtures()
                .filter(|item| item.form().seat())
                .map(|i| usize::from(action::slots(i)))
                .sum::<usize>();
            let private = room.name == "Bath";
            let bath_occupied = private
                && f.members.iter().any(|p| {
                    p.task
                        .as_ref()
                        .is_some_and(|t| t.order.act.private() && f.space_of(t, p.at) == Some(k))
                });
            let broken = fixtures().find(|item| item.condition == 0);
            let concentration =
                fixtures().any(|i| action::uses(i.form()).iter().any(|a| a.concentrates()));
            let tip = if let Some(broken) = broken {
                format!("Repair the {}", broken.product.spec().name.to_lowercase())
            } else if c.dirty {
                "Clean the dirty fixtures.".into()
            } else if private && !room.private {
                "Use full walls and doors for privacy.".into()
            } else if c.noise > 0.54 && (beds > 0 || concentration) {
                "Move louder activities or close off the room.".into()
            } else if beds > 0 && c.switched {
                "Switch off the lights for better sleep.".into()
            } else if !c.light && concentration {
                if room.lamps.is_empty() {
                    "Add a light for studying."
                } else if !f.district.power() {
                    "Power is out."
                } else {
                    "Turn on a light for studying."
                }
                .into()
            } else if !c.decorated && concentration {
                "A plant, rug or artwork can help concentration.".into()
            } else if let Some(p) = f.members.iter().find(|p| {
                p.task
                    .as_ref()
                    .is_some_and(|t| !t.away() && t.started && f.space_of(t, p.at) == Some(k))
            }) {
                format!("{}  ·  {}", p.bio.first, p.task.as_ref().unwrap().name())
            } else if let Some(owner) = fixtures()
                .filter(|v| v.form().bed())
                .filter_map(|v| v.owner)
                .find_map(|id| f.person(id))
            {
                format!("{} sleeps here", owner.bio.first)
            } else if c.people > 0 {
                format!("{} here now", c.people)
            } else {
                "Empty".into()
            };
            let left = if private {
                if bath_occupied {
                    "Occupied"
                } else if room.private {
                    "Private"
                } else {
                    "Open to view"
                }
                .into()
            } else if beds > 0 {
                format!("Sleeps {beds}")
            } else if room.name.starts_with("Kitchen") {
                format!("{} portions", f.pantry.meals)
            } else if seats > 0 {
                format!("Seats {seats}")
            } else {
                format!("{} windows", room.windows)
            };
            let (effect, color) = if private {
                if f.district.water() {
                    ("Water available".into(), GRASS)
                } else {
                    ("No water".into(), BAD)
                }
            } else if beds > 0 || concentration {
                let (label, value) = if beds > 0 {
                    ("Rest", c.sleep())
                } else {
                    ("Learning", c.focus(m))
                };
                let change = ((value - 1.) * 100.).round() as i32;
                (
                    format!("{label}   {change:+}%"),
                    if change > 0 {
                        GRASS
                    } else if change < 0 {
                        GOLD
                    } else {
                        SOFT
                    },
                )
            } else if room.name.starts_with("Kitchen") {
                (
                    format!("{} ingredients", f.pantry.fresh),
                    if f.pantry.fresh == 0 { GOLD } else { GRASS },
                )
            } else {
                (
                    if c.switched {
                        "Lights on"
                    } else {
                        "Lights off"
                    }
                    .into(),
                    SOFT,
                )
            };
            txt(p, b.left() + 9., b.top() + 57., left, 14., PAPER);
            txt(p, b.center().x, b.top() + 57., effect, 14., color);
            fit_text(p, inset(b, 9., 69., b.width() - 16., 20.), tip, 13., SOFT);
            if room.lamps.is_empty() {
                disabled(ui, lights, "No lamps", "Add lights in Buy");
            } else if !f.district.power() {
                disabled(ui, lights, "No power", "Electricity service is unavailable");
            } else if room.lamps.iter().all(|&i| f.house.items[i].condition == 0) {
                disabled(ui, lights, "Broken", "Repair a light first");
            } else if button(
                ui,
                lights,
                if c.switched { "Turn off" } else { "Turn on" },
                false,
            ) {
                self.send(C::Lights(k));
            }
        }
    }
}

impl Desk {
    fn feelings(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let p = ui.painter();
        let m = f.active();
        let result = m.mood_parts(now);
        let score = result.total();
        let colour = mood(score);
        let box1 = inset(r, 0., 0., r.width(), 83.);
        well(p, box1);
        self.picture(
            ui,
            f,
            Target::Person(m.id),
            inset(box1, 5., 5., 73., 73.),
            None,
        );
        fit_text(
            p,
            inset(box1, 84., 5., box1.width() - 157., 23.),
            m.bio.name(),
            15.5,
            PAPER,
        );
        tail(
            p,
            box1.right() - 8.,
            box1.top() + 16.,
            format!("{score}/100"),
            15.,
            colour,
        );
        meter(
            p,
            inset(box1, 85., 35., box1.width() - 97., 7.),
            score as f32 / 100.,
            colour,
        );
        let face = m.emotion(now).name();
        let state = m.feeling(now);
        let label = if face == state {
            face.into()
        } else {
            format!("{state}   ·   {face}")
        };
        fit_text(
            p,
            inset(box1, 85., 48., box1.width() - 95., 27.),
            label,
            14.5,
            colour,
        );
        let bits = below(r, 89.);
        let low = Need::ALL
            .iter()
            .copied()
            .min_by_key(|&n| m.need(n) as i32)
            .unwrap();
        figure(
            p,
            bits,
            0,
            format!("Needs   ·   {} lowest", low.name()),
            result.physical,
            PAPER,
        );
        figure(
            p,
            bits,
            1,
            "Recent experiences",
            format!("{:+}", result.memories),
            if result.memories < 0 { BAD } else { GRASS },
        );
        let mut rows = 2;
        for (name, value) in [("Illness", result.unwell), ("Grief", result.grief)] {
            if value > 0 {
                figure(p, bits, rows, name, format!("−{value}"), BAD);
                rows += 1;
            }
        }
        let area = below(bits, rows as f32 * 30. + 10.);
        let mut list = m.influences(now).collect::<Vec<_>>();
        list.sort_by_key(|i| std::cmp::Reverse(i.points.abs()));
        if list.is_empty() {
            wrap(
                p,
                inset(area, 5., 5., area.width() - 10., 82.),
                "Nothing is weighing on this person right now. Hunger, sleep, company and other needs set the day's starting mood.",
                14.,
                SOFT,
            );
        } else {
            let per = (((area.height() - 32.) / 78.).floor() as usize).max(1);
            let start = self.pagination(ui, area, list.len(), per);
            for (n, i) in list.iter().skip(start).take(per).enumerate() {
                let b = inset(area, 0., 78. * n as f32, area.width(), 74.);
                well(p, b);
                let color = if i.points < 0 { BAD } else { GRASS };
                box_fill(p, inset(b, 1., 1., 3., b.height() - 2.), 0, color);
                let left = if i.remaining < 60 {
                    format!("{} min", i.remaining)
                } else {
                    format!("{}h {}m", i.remaining / 60, i.remaining % 60)
                };
                txt(
                    p,
                    b.left() + 10.,
                    b.top() + 15.,
                    format!("{}    {:+}", i.expression.name(), i.points),
                    14.,
                    color,
                );
                tail(
                    p,
                    b.right() - 8.,
                    b.top() + 15.,
                    format!("{left} left"),
                    12.5,
                    SOFT,
                );
                wrap(
                    p,
                    inset(b, 10., 29., b.width() - 18., 41.),
                    &i.memory.text,
                    13.5,
                    PAPER,
                );
                hit(ui, b).help(format!(
                    "{}\n{}   ·   {}\nRecent effects fade and combine up to +23 or −26.",
                    i.memory.text,
                    i.memory.place.label(),
                    moment(i.memory.when, now)
                ));
            }
        }
    }
}

impl Desk {
    fn wishes(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64) {
        let m = f.active();
        let p = ui.painter();
        let b = &m.wishes;
        txt(
            p,
            r.left() + 4.,
            r.top() + 14.,
            format!("{} wishes fulfilled", b.fulfilled),
            14.,
            PAPER,
        );
        tail(
            p,
            r.right() - 4.,
            r.top() + 14.,
            format!("{} points", m.points),
            14.,
            GOLD,
        );
        let step = ((r.height() - 83.) / 3.).min(147.);
        for (k, &w) in b.list.iter().enumerate() {
            let card = inset(r, 0., 33. + step * k as f32, r.width(), step - 6.);
            let wide = card.width();
            well(p, card);
            let time = w.until.saturating_sub(now);
            let time = if time >= DAY {
                format!("{}d {}h", time / DAY, time % DAY / 60)
            } else {
                format!("{}h {}m", time / 60, time % 60)
            };
            let tag = if w.kept { GOLD } else { FOAM };
            glyph(p, Icon::Star, card.left_top() + v(17., 16.), 17., tag);
            txt(
                p,
                card.left() + 32.,
                card.top() + 16.,
                w.spark.label(),
                13.5,
                tag,
            );
            tail(
                p,
                card.right() - 8.,
                card.top() + 16.,
                format!("+{} pts    ·    {} left", w.prize(), time),
                13.,
                PAPER,
            );
            fit_text(
                p,
                inset(card, 9., 29., wide - 18., 22.),
                w.title(f),
                16.,
                PAPER,
            );
            let active = m.task.as_ref().is_some_and(|t| w.matches(t.order));
            let queued = m.queue.iter().any(|&o| w.matches(o));
            let valid = f.wish_order(f.selected_index(), w, now);
            let (detail, color) = match valid {
                _ if active => ("In progress".into(), FOAM),
                _ if queued => ("In the queue".into(), BLUE),
                Err(reason) => (reason.to_string(), GOLD),
                Ok(o) => {
                    let where_ = o
                        .on()
                        .and_then(|id| f.house.item(id))
                        .map(|v| v.product.spec().name)
                        .or_else(|| o.act.place(m).map(|t| t.name()))
                        .unwrap_or("Here");
                    let mut info = format!("{where_}  ·  {} min", w.act.time(m));
                    let price = w.act.price(m);
                    if price > 0 {
                        info.push_str(&format!("  ·  ${price}"));
                    }
                    (info, SOFT)
                }
            };
            let y = card.height() - 38.;
            fit_text(p, inset(card, 9., 51., wide - 18., 20.), detail, 13., color);
            let first = inset(card, 8., y, wide - 192., 31.);
            if active || queued {
                mid(p, first, "On it", 14., FOAM);
            } else {
                match valid {
                    Ok(o) => {
                        if action(ui, first, "Add to plan", FOAM) {
                            self.send(C::Do(o));
                        }
                    }
                    Err(why) => disabled(ui, first, "Add to plan", why),
                }
            }
            let keep = inset(card, wide - 178., y, 96., 31.);
            if w.kept {
                mid(p, keep, "Pinned", 13.5, GOLD);
            } else if button(ui, keep, "Pin 3 days", false) {
                self.send(C::Wish(k, true));
            }
            if button(ui, inset(card, wide - 78., y, 70., 31.), "Pass", false) {
                self.send(C::Wish(k, false));
            }
        }
        let y = if b.list.is_empty() {
            r.top() + 51.
        } else {
            r.bottom() - 43.
        };
        wrap(
            p,
            rect(r.left() + 6., y, r.width() - 12., 43.),
            format!(
                "Complete a wish to earn points. New ideas fill empty spaces at {}.",
                hm(b.next.max(now))
            ),
            13.5,
            SOFT,
        );
    }
}

impl Desk {
    fn approaches(&mut self, ui: &Ui, r: Rect, f: &Household) {
        let p = ui.painter();
        let m = f.active();
        let day = &m.work.day;
        let on = m
            .task
            .as_ref()
            .is_some_and(|t| matches!(t.order.act, Act::School | Act::Shift) && t.started);
        let school = m.work.trade == Trade::Student;
        let side = if on { "Today" } else { "Last shift" };
        txt(
            p,
            r.left() + 4.,
            r.top() + 12.,
            if on { "Time so far" } else { "Next shift" },
            15.,
            GOLD,
        );
        tail(
            p,
            r.right() - 5.,
            r.top() + 12.,
            day.choice.title(school),
            14.,
            FOAM,
        );
        let step = ((r.height() - 128.) / 5.).min(85.);
        for (n, &a) in Approach::ALL.iter().enumerate() {
            let card = inset(r, 0., 32. + step * n as f32, r.width(), step - 4.);
            let sel = day.choice == a;
            let res = plate(ui, card, sel);
            let c = if sel { DEEP } else { PAPER };
            txt(
                p,
                card.left() + 9.,
                card.top() + 15.,
                a.title(school),
                15.,
                c,
            );
            let used = day.minutes[n];
            if used > 0 {
                tail(
                    p,
                    card.right() - 9.,
                    card.top() + 15.,
                    format!("{used} min"),
                    13.,
                    if sel { DEEP } else { GOLD },
                );
            }
            wrap(
                p,
                inset(card, 9., 28., card.width() - 17., card.height() - 28.),
                a.help(),
                13.,
                c,
            );
            if res.clicked() {
                self.send(C::Approach(a));
            }
        }
        let footer = below(r, 36. + step * 5.);
        let score = if on {
            format!("{} min", day.total())
        } else {
            format!(
                "{:+} performance    {}",
                day.delta,
                if school {
                    String::new()
                } else {
                    money(day.paid)
                }
            )
        };
        if day.total() > 0 {
            figure(p, footer, 0, side, score, FOAM);
        }
        let help = if let Some(q) = day.partner.and_then(|id| f.person(id)) {
            format!(
                "Find {} in People. Change your approach at any time.",
                q.bio.first
            )
        } else {
            "You can change plans during the day. Each choice counts only for the time spent on it."
                .into()
        };
        wrap(
            p,
            inset(footer, 6., 38., footer.width() - 12., 49.),
            help,
            13.5,
            SOFT,
        );
    }
}

impl Desk {
    fn chapter(&mut self, ui: &Ui, r: Rect, f: &Household, now: u64, skill: Talent) {
        let p = ui.painter();
        let m = f.active();
        let level = m.level(skill);
        let log = &m.practice[skill as usize];
        let badge = skill.badge();
        let earned = m.distinction(skill);
        if icon(
            ui,
            inset(r, 0., 1., 33., 31.),
            Icon::Left,
            false,
            "All skills",
        ) {
            self.chapter = None;
            self.page = 0;
        }
        txt(p, r.left() + 41., r.top() + 16., skill.name(), 17., GOLD);
        tail(
            p,
            r.right() - 4.,
            r.top() + 16.,
            format!("Level   {level} / 10"),
            14.,
            FOAM,
        );
        let next = 100 * (u32::from(level) + 1).pow(2);
        let status = if level == 10 {
            "Mastered".to_string()
        } else {
            format!(
                "{} XP until the next level",
                next - m.skills[skill as usize]
            )
        };
        txt(p, r.left() + 5., r.top() + 53., status, 13., PAPER);
        tail(
            p,
            r.right() - 4.,
            r.top() + 53.,
            format!("{}h {}m", log.minutes / 60, log.minutes % 60),
            13.,
            SOFT,
        );
        let b = inset(r, 0., 72., r.width(), 128.);
        well(p, b);
        glyph(
            p,
            Icon::Star,
            b.left_top() + v(20., 20.),
            21.,
            if earned { GOLD } else { BLUE },
        );
        txt(p, b.left() + 38., b.top() + 20., badge.title, 16., PAPER);
        tail(
            p,
            b.right() - 9.,
            b.top() + 20.,
            if earned { "Earned" } else { "+40 points" },
            13.5,
            GOLD,
        );
        wrap(
            p,
            inset(b, 9., 38., b.width() - 17., 40.),
            badge.benefit,
            13.5,
            SOFT,
        );
        let half = (b.width() - 31.) * 0.5;
        for (n, (title, current, target)) in [
            ("Sessions", log.count, badge.target),
            ("Activities", log.kinds.len() as u32, badge.variety as u32),
        ]
        .into_iter()
        .enumerate()
        {
            let x = b.left() + 9. + (half + 13.) * n as f32;
            fit_text(
                p,
                rect(x, b.top() + 79., half, 20.),
                format!("{title}   {current} / {target}"),
                13.5,
                PAPER,
            );
            meter(
                p,
                rect(x, b.top() + 107., half, 7.),
                current as f32 / target as f32,
                if current >= target { GRASS } else { BLUE },
            );
        }
        txt(
            p,
            r.left() + 4.,
            r.top() + 219.,
            "Choose an activity to practise",
            14.,
            FOAM,
        );
        let area = below(r, 240.);
        let per = (((area.height() - 34.) / 53.).floor() as usize).max(1);
        let start = self.pagination(ui, area, badge.examples.len(), per);
        for (j, &a) in badge.examples.iter().skip(start).take(per).enumerate() {
            let b = inset(area, 0., j as f32 * 53., area.width(), 50.);
            let pick = f.suggest(f.selected_index(), a, now);
            let res = hit(ui, b);
            if pick.is_ok() {
                raised(
                    p,
                    b,
                    if res.hovered() { HOVER } else { PLATE },
                    res.is_pointer_button_down_on(),
                );
            } else {
                blank(p, b);
            }
            let done = log.kinds.contains(&a);
            glyph(
                p,
                if done {
                    Icon::Check
                } else {
                    pointer::symbol(a)
                },
                b.left_center() + v(20., 0.),
                18.,
                if done { FOAM } else { SOFT },
            );
            fit_text(
                p,
                inset(b, 38., 4., b.width() - 133., 20.),
                a.name(),
                14.,
                PAPER,
            );
            if let Ok(o) = pick {
                let note = o
                    .with()
                    .and_then(|id| f.person(id))
                    .map(|p| p.bio.first.as_str())
                    .or_else(|| {
                        o.on()
                            .and_then(|id| f.house.item(id))
                            .map(|it| it.product.spec().name)
                    })
                    .or_else(|| a.place(m).map(|pl| pl.name()))
                    .unwrap_or("At home");
                let price = a.price(m);
                let extra = if price > 0 {
                    format!("   ·   {}", money(price))
                } else {
                    String::new()
                };
                fit_text(
                    p,
                    inset(b, 38., 24., b.width() - 46., 20.),
                    format!("{note}{extra}"),
                    13.,
                    SOFT,
                );
                tail(
                    p,
                    b.right() - 8.,
                    b.top() + 14.,
                    format!("{} min", a.time(m)),
                    13.,
                    FOAM,
                );
                if res.clicked() {
                    self.send(C::Do(o));
                }
            } else if let Err(s) = pick {
                fit_text(p, inset(b, 38., 24., b.width() - 46., 20.), s, 12.5, SOFT);
            }
        }
    }
}
