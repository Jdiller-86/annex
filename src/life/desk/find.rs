//! Search from live play. Results use the same orders, affordability,
//! destinations and confirmations as clicking the object or opening a tab.
use super::*;

#[derive(Default)]
pub(super) struct Search {
    input: String,
    cursor: usize,
    opened: bool,
    editing: bool,
    products: Option<(String, usize)>,
}

impl Search {
    pub(super) fn food() -> Self {
        Self {
            input: "food".to_owned(),
            ..Self::default()
        }
    }
}

#[derive(PartialEq, Debug)]
enum Pick {
    Order(Order),
    Page(Pane, usize),
    Person(Id),
    Contact(Id, social::Group),
    Buy(String),
    Studio,
    Homes,
}

struct Row {
    label: String,
    detail: String,
    symbol: Icon,
    pick: Pick,
    rank: u8,
    blocked: Option<&'static str>,
}

fn words(query: &str) -> String {
    let lower = query.trim().to_lowercase();
    let text = ["i am ", "i'm ", "i’m ", "im "]
        .into_iter()
        .find_map(|s| lower.strip_prefix(s))
        .unwrap_or(&lower);
    text.strip_prefix("feeling ")
        .unwrap_or(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|term| {
            !matches!(
                *term,
                "" | "and"
                    | "can"
                    | "i"
                    | "a"
                    | "an"
                    | "my"
                    | "to"
                    | "the"
                    | "do"
                    | "how"
                    | "where"
                    | "need"
                    | "please"
                    | "want"
                    | "for"
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn rank(query: &str, title: &str, hints: &str) -> Option<u8> {
    let label = title.to_lowercase();
    if query == label {
        return Some(0);
    }
    let mut value = 1;
    for word in query.split_whitespace() {
        if label.split_whitespace().any(|s| s.starts_with(word)) {
            continue;
        }
        if hints.split_whitespace().any(|s| s.starts_with(word))
            || (word.len() >= 3 && label.contains(word))
        {
            value = 2;
        } else {
            return None;
        }
    }
    Some(value)
}

fn alias(act: Act) -> &'static str {
    use Act::*;
    match act {
        Eat => "food hungry meal hunger lunch breakfast dinner",
        Snack => "food eat hungry hunger quick",
        Meal => "food eat hungry hunger breakfast lunch dinner cooking",
        Serve => "food supper dinner family meal cooking",
        Drink => "thirst thirsty water",
        Takeaway => "takeout food delivery pizza",
        Sleep => "go bed energy tired rest sleepy",
        Nap => "energy rest tired sleepy",
        Toilet => "use restroom bladder pee bathroom",
        Shower | Bath => "get clean hygiene bathe",
        Learn => "study skills",
        Homework => "school study",
        Fix => "fix broken maintenance",
        Upgrade => "upgrade power water appliance",
        Watch => "tv television movie fun",
        Workout => "gym fitness workout health",
        Game => "fun games",
        Plant | Tend | Harvest => "garden gardening",
        Practice => "practice practise play instrument music",
        Paint => "picture easel artist art painting drawing draw",
        Craft => "craft create handiness build",
        Hospital => "sick ill health doctor hospital",
        WalkPark => "walk outside",
        Class => "classes training school college learn",
        Deliver => "food delivery ingredients",
        _ => "",
    }
}

fn order_row(f: &Household, now: u64, o: Order, rank: u8) -> Row {
    let m = f.active();
    let blocked = f.available(f.selected_index(), o, now).err().or_else(|| {
        (m.queue.len() >= 8).then_some("Your queue is full. Cancel a later action first.")
    });
    let target = if let Some(item) = o.on().and_then(|id| f.house.item(id)) {
        item.product.spec().name
    } else if let Some(person) = o.with().and_then(|id| f.person(id)) {
        &person.bio.first
    } else if let Some(place) = o.act.place(m) {
        place.name()
    } else {
        "At home"
    };
    let cost = o.act.price(m);
    let price = if cost > 0 {
        format!("   ·   {}", money(cost))
    } else {
        String::new()
    };
    let detail = format!("{target}   ·   {} min{price}", o.duration(m));
    Row {
        pick: Pick::Order(o),
        label: o.label(&f.house).to_owned(),
        detail,
        symbol: pointer::symbol(o.act),
        rank,
        blocked,
    }
}

impl Desk {
    fn results(&mut self, f: &Household, now: u64, query: &str) -> Vec<Row> {
        let mut rows = Vec::new();
        let m = f.active();
        let empty = query.is_empty();
        if empty {
            for (order, _) in live::suggestions(f, now).into_iter().take(3) {
                rows.push(order_row(f, now, order, 0));
            }
        } else {
            for person in f
                .members
                .iter()
                .chain(f.guests.iter().chain(&f.contacts).map(|g| &g.person))
            {
                let name = person.bio.name();
                let here = f.index(person.id).is_some();
                if person.id != m.id {
                    // Never choose a partner or commit a conversation silently.
                    // Show the same relationship panel as a click on the person.
                    let actions = "talk phone call contact friend chat hug gift joke apologize apologise invite";
                    let together = "together meal share teach care";
                    let conversation = query.split_whitespace().any(|q| {
                        actions
                            .split_whitespace()
                            .chain(together.split_whitespace())
                            .any(|a| a == q)
                    });
                    if conversation
                        && let Some(score) = rank(query, &name, &format!("{actions} {together}"))
                    {
                        let group = if query
                            .split_whitespace()
                            .any(|q| together.split_whitespace().any(|term| term == q))
                        {
                            social::Group::Together
                        } else {
                            social::Group::Actions
                        };
                        rows.push(Row {
                            pick: Pick::Contact(person.id, group),
                            label: name,
                            detail: if f.at_home(person.id, now) {
                                "Choose an interaction"
                            } else {
                                "Calls and invitations"
                            }
                            .into(),
                            symbol: Icon::Chat,
                            rank: score,
                            blocked: None,
                        });
                        continue;
                    }
                }
                if let Some(score) = rank(
                    query,
                    &name,
                    if here {
                        "select switch resident play as"
                    } else {
                        "phone call contact friend"
                    },
                ) {
                    rows.push(Row {
                        pick: Pick::Person(person.id),
                        label: name,
                        detail: if here {
                            "Select resident"
                        } else {
                            "Open relationship"
                        }
                        .into(),
                        symbol: Icon::Person,
                        rank: score,
                        blocked: None,
                    });
                }
            }
            for &a in Act::ALL {
                if !a.allowed_for(m) {
                    continue;
                }
                if matches!(a, Act::Craft | Act::Practice | Act::Paint) {
                    for order in live::creative(f, now, a) {
                        let label = order.label(&f.house);
                        let station = match order.project(&f.house) {
                            Some(catalogue::Product::Market) => {
                                "garden herb box wood woodworking bench carpentry"
                            }
                            Some(catalogue::Product::Stripe) => {
                                "sewing machine fabric carpet stitch"
                            }
                            _ => "",
                        };
                        let outcome = if order.keep { "home keep" } else { "" };
                        if let Some(score) =
                            rank(query, label, &format!("{} {station} {outcome}", alias(a)))
                        {
                            rows.push(order_row(f, now, order, score));
                        }
                    }
                    continue;
                }
                let Some(score) = rank(query, a.name(), alias(a)) else {
                    continue;
                };
                let order = if action::OUTINGS.contains(&a)
                    || matches!(
                        a,
                        Act::Think
                            | Act::Deliver
                            | Act::Takeaway
                            | Act::Adopt
                            | Act::Birthday
                            | Act::Party
                            | Act::Shift
                            | Act::School
                            | Act::Leave
                    ) {
                    Some(Order::new(a))
                } else if action::SOCIAL.contains(&a)
                    || matches!(a, Act::Call | Act::Invite | Act::Walk)
                {
                    // Conversations need an explicit partner. Walking needs a point.
                    None
                } else {
                    f.preferred(f.selected_index(), a, now).or_else(|| {
                        f.house
                            .items
                            .iter()
                            .filter(|it| it.at.is_some())
                            .filter_map(|it| {
                                self.pop_orders(f, now, Target::Item(it.id))
                                    .into_iter()
                                    .find(|o| o.act == a)
                            })
                            .min_by_key(|o| f.available(f.selected_index(), *o, now).is_err())
                    })
                };
                if let Some(order) = order {
                    rows.push(order_row(f, now, order, score));
                }
            }
            let buy = query
                .strip_prefix("buy ")
                .or_else(|| query.strip_prefix("shop "));
            let term = buy.unwrap_or_else(|| query.strip_prefix("take ").unwrap_or(query));
            if self
                .find
                .products
                .as_ref()
                .is_none_or(|(prev, _)| prev != term)
            {
                self.find.products = Some((
                    term.into(),
                    if term.chars().count() >= 2 {
                        Project::result_count(term)
                    } else {
                        0
                    },
                ));
            }
            let count = self.find.products.as_ref().unwrap().1;
            if count > 0 {
                rows.push(Row {
                    label: "Browse in Buy".into(),
                    detail: format!(
                        "{count} {}   ·   {term}",
                        if count == 1 { "match" } else { "matches" }
                    ),
                    rank: if buy.is_some() { 0 } else { 3 },
                    symbol: Icon::Shop,
                    pick: Pick::Buy(term.into()),
                    blocked: None,
                });
            }
        }
        let mut add = |label: &str, hints: &str, detail: &str, symbol: Icon, pick: Pick| {
            if let Some(score) = rank(query, label, hints) {
                rows.push(Row {
                    label: label.into(),
                    detail: detail.into(),
                    symbol,
                    pick,
                    rank: score,
                    blocked: None,
                });
            }
        };
        use Pane::{Actions, Build, Connections, Goals, Home, Journal, Money, Mood, Outings, Work};
        use Pick::Page;
        add(
            "Change clothes",
            "outfit wardrobe wear pajamas get dressed",
            "Activities   ›   Wardrobe",
            Icon::Person,
            Page(Actions, 2),
        );
        if m.bio.stage().adult() {
            let tab = 2 + usize::from(m.work.trade.shift().is_some());
            add(
                "Find a job",
                "get new jobs career hire change work employment",
                "Work   ›   Find work",
                Icon::Work,
                Page(Work, tab),
            );
        }
        add(
            "Edit household",
            "create person edit people looks face hair age family makeup body traits outfit appearance name change",
            "Edit people",
            Icon::Family,
            Pick::Studio,
        );
        add(
            "Choose a home",
            "relocate move house moving switch households family",
            "Homes   ›   Play or move",
            Icon::House,
            Pick::Homes,
        );
        add(
            "Furnish a room",
            "buy furniture shopping decorate place",
            "Buy   ›   Browse by room or use",
            Icon::Shop,
            Pick::Buy(String::new()),
        );
        add(
            "Change the house",
            "build home expand rooms walls floor stairs door windows roof paint renovate",
            "Build   ›   Structure and finishes",
            Icon::Build,
            Page(Build, 0),
        );
        add(
            "Keyboard shortcuts",
            "help controls view move camera keys guide",
            "Home   ›   Controls",
            Icon::Book,
            Page(Home, 3),
        );
        add(
            "Activity queue",
            "order cancel change remove stop plans reorder day activities",
            "Activities   ›   My day",
            Icon::Spark,
            Page(Actions, 0),
        );
        add(
            "Friends and family",
            "contact people call phone message chat invite social talk hug date love relationships neighbours neighbors",
            "People   ›   Choose someone",
            Icon::Heart,
            Page(Connections, 0),
        );
        add(
            "Bills and money",
            "budget debt loan balance pay finances cash household rent",
            "Budget   ›   Overview",
            Icon::Wallet,
            Page(Money, 0),
        );
        add(
            "Work and school",
            "shift career schedule hours commute promotion",
            "Work   ›   Schedule and career",
            Icon::Work,
            Page(Work, 0),
        );
        add(
            "Skills",
            "goals talent practice level training progress",
            "Goals   ›   Skills",
            Icon::Star,
            Page(Goals, 2),
        );
        add(
            "Wishes",
            "goals hopes promise points wants",
            "Goals   ›   Wishes",
            Icon::Star,
            Page(Goals, 0),
        );
        add(
            "Ambition",
            "goals purpose lifetime aspiration",
            "Goals   ›   Ambition",
            Icon::Star,
            Page(Goals, 1),
        );
        add(
            "Rewards",
            "goals perks points redeem upgrade",
            "Goals   ›   Rewards",
            Icon::Star,
            Page(Goals, 3),
        );
        add(
            "Household rules",
            "age ageing aging lifespan alerts autonomy independent manual",
            "Home   ›   Rules",
            Icon::House,
            Page(Home, 2),
        );
        add(
            "Room comfort",
            "noise lights lighting heat bedroom quality",
            "Home   ›   Rooms",
            Icon::House,
            Page(Home, 1),
        );
        add(
            "Food and utilities",
            "food pantry ingredients water energy electricity power waste garbage supply",
            "Home   ›   Address",
            Icon::House,
            Page(Home, 0),
        );
        add(
            "Mood",
            "unhappy feeling angry sad happy stressed emotion",
            "See what affects this resident",
            Icon::Heart,
            Page(Mood, 0),
        );
        add(
            "Outings",
            "go out trip town places activities",
            "Outings   ›   Places",
            Icon::Journey,
            Page(Outings, 0),
        );
        add(
            "Journal",
            "memories story history events family news",
            "Journal   ›   News",
            Icon::Book,
            Page(Journal, 0),
        );
        if !empty {
            // A need should offer the same viable next step as its bar.
            // Do not let "Food and utilities" lead a search for dinner.
            let need = match query {
                "hungry" | "food" | "hunger" | "dinner" | "breakfast" | "lunch" => Some(Need::Food),
                "tired" | "sleepy" | "exhausted" | "energy" => Some(Need::Rest),
                "hygiene" | "dirty" | "wash up" => Some(Need::Clean),
                "bathroom" | "bladder" | "restroom" => Some(Need::Bladder),
                "sick" | "health" | "ill" => Some(Need::Health),
                "fun" | "bored" => Some(Need::Fun),
                _ => None,
            };
            if let Some(order) = need.and_then(|n| live::care(f, n, now)) {
                rows.retain(|r| r.pick != Pick::Order(order));
                rows.insert(0, order_row(f, now, order, 0));
            }
            rows.sort_by_key(|row| (row.rank >= 3, row.blocked.is_some(), row.rank));
        }
        rows
    }

    fn choose_result(&mut self, f: &Household, pick: Pick) {
        self.typing = false;
        match pick {
            Pick::Order(o) => self.issue(o),
            Pick::Page(Pane::Build, _) => {
                self.project.structure();
                self.send(Command::Switch(Pane::Build));
            }
            Pick::Page(pane, tab) => {
                self.switch(pane);
                self.tab = tab;
            }
            Pick::Person(id) if f.index(id).is_some() => {
                self.switch(Pane::None);
                self.send(Command::Select(id, false))
            }
            Pick::Contact(id, group) => {
                self.switch(Pane::Connections);
                self.target = Some(Target::Person(id));
                self.talk = group;
            }
            Pick::Person(id) => {
                self.switch(Pane::Connections);
                self.target = Some(Target::Person(id));
            }
            Pick::Studio => self.send(Command::People),
            Pick::Homes => self.send(Command::Directory),
            Pick::Buy(query) => {
                self.project.find_products(query);
                self.send(Command::Switch(Pane::Shop));
            }
        }
    }

    pub(super) fn find_action(&mut self, f: &Household, now: u64, ui: &mut Ui, area: Rect) {
        use egui::{Key, Modifiers};
        let here = &mut self.find;
        let press = |key| {
            ui.is_enabled() && here.editing && ui.input_mut(|i| i.consume_key(Modifiers::NONE, key))
        };
        if press(Key::Escape) {
            self.switch(Pane::None);
            return;
        }
        let enter = press(Key::Enter);
        let up = press(Key::ArrowUp);
        let down = press(Key::ArrowDown);
        let field = inset(area, 0., 0., area.width(), 39.);
        if search_field(
            ui,
            field,
            "action-search",
            "Try shower, get a job or buy a bed",
            &mut here.input,
            &mut self.typing,
            !here.opened,
        ) {
            self.page = 0;
            here.cursor = 0;
        }
        here.opened = true;
        here.editing = self.typing;
        let query = words(&here.input);
        let rows = self.results(f, now, &query);
        let p = ui.painter();
        fit_text(
            p,
            inset(area, 3., 44., area.width() - 6., 26.),
            format!(
                "{}   ·   {}",
                f.active().bio.first,
                if query.is_empty() {
                    "Suggested actions and shortcuts"
                } else {
                    "Choose a result"
                }
            ),
            14.,
            SOFT,
        );
        let list = live::below(area, 75.);
        if rows.is_empty() {
            wrap(
                p,
                list,
                "No match. Try a shorter phrase or a resident’s name.",
                15.,
                SOFT,
            );
            return;
        }
        let per = ((list.height() - 35.) / 56.).floor().max(1.) as usize;
        let last = rows.len() - 1;
        let k = &mut self.find.cursor;
        *k = (*k).min(last);
        if up || down {
            *k = if up {
                k.checked_sub(1).unwrap_or(last)
            } else {
                (*k + 1) % rows.len()
            };
            self.page = *k / per;
        }
        let start = self.pagination(ui, list, rows.len(), per);
        if self.find.cursor / per != self.page {
            self.find.cursor = start;
        }
        let mut choose = None;
        for (i, row) in rows.iter().enumerate().skip(start).take(per) {
            let bounds = inset(list, 0., 56. * (i - start) as f32, list.width(), 52.);
            let response = hit(ui, bounds);
            let active = i == self.find.cursor;
            let ok = row.blocked.is_none();
            let color = if ok { FOAM } else { BAD };
            if ok {
                raised(
                    p,
                    bounds,
                    if response.hovered() { HOVER } else { PLATE },
                    response.is_pointer_button_down_on(),
                );
            } else {
                blank(p, bounds);
            }
            if (active && self.typing) || response.has_focus() {
                rim(p, bounds, 8, color);
            }
            glyph(p, row.symbol, bounds.left_center() + v(23., 0.), 22., color);
            fit_text(
                p,
                inset(bounds, 44., 3., bounds.width() - 81., 23.),
                &row.label,
                15.,
                PAPER,
            );
            fit_text(
                p,
                inset(bounds, 44., 26., bounds.width() - 56., 22.),
                row.blocked.unwrap_or(&row.detail),
                13.5,
                if ok { SOFT } else { BAD },
            );
            glyph(
                p,
                if !ok {
                    Icon::Warning
                } else if matches!(row.pick, Pick::Order(_)) {
                    Icon::Plus
                } else {
                    Icon::Right
                },
                pt(bounds.right() - 19., bounds.top() + 15.),
                16.,
                color,
            );
            let why = match (row.blocked, &row.pick) {
                (Some(reason), _) => reason.to_string(),
                (_, Pick::Order(o)) => pointer::explain(f, *o),
                _ => format!("{}\n{}", row.label, row.detail),
            };
            if (response.help(why).clicked() || (enter && active)) && ok {
                choose = Some(i);
            }
        }
        if let Some(i) = choose {
            let row = rows.into_iter().nth(i).unwrap();
            self.choose_result(f, row.pick);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn player_goals_route_to_available_actions_without_buying_or_choosing_a_partner() {
        let mut g = crate::life::tests::town();
        let w = g.life.world.as_mut().unwrap();
        let now = w.clock.now;
        let f = w.live_mut().unwrap();
        let mut desk = Desk::default();
        let result = |d: &mut Desk, f: &Household, text: &str| {
            d.results(f, now, &words(text)).into_iter().next().unwrap()
        };
        let before = f.cash;
        for (words, need) in [
            ("I'm hungry!", Need::Food),
            ("food", Need::Food),
            ("I am tired", Need::Rest),
            ("I’m feeling bored", Need::Fun),
            ("bathroom", Need::Bladder),
            ("hygiene", Need::Clean),
        ] {
            let action = result(&mut desk, f, words);
            assert_eq!(action.pick, Pick::Order(live::care(f, need, now).unwrap()));
            assert!(action.blocked.is_none());
        }
        assert_eq!(
            result(&mut desk, f, "I want to buy a couch!").pick,
            Pick::Buy("couch".into())
        );
        let job = result(&mut desk, f, "How do I get a job?");
        assert_eq!(
            job.pick,
            Pick::Page(
                Pane::Work,
                2 + usize::from(f.active().work.trade.shift().is_some())
            )
        );
        let name = f.members[1].bio.name();
        let target = f.members[1].id;
        assert_eq!(result(&mut desk, f, &name).pick, Pick::Person(target));
        let hit = result(&mut desk, f, &format!("Talk to {name}"));
        assert_eq!(hit.pick, Pick::Contact(target, social::Group::Actions));
        desk.choose_result(f, hit.pick);
        assert!(desk.command.is_none() && desk.pane == Pane::Connections);
        assert_eq!(desk.target, Some(Target::Person(target)));
        assert_eq!(before, f.cash);
        f.pantry.fresh = 0;
        let unavailable = result(&mut desk, f, "Cook a meal");
        assert!(matches!(unavailable.pick,Pick::Order(o) if o.act==Act::Meal && o.on().is_some()));
        assert_eq!(
            unavailable.blocked,
            Some("Buy groceries, order delivery or use leftovers")
        );
        assert!(f.active().task.is_none());
    }
}

#[cfg(test)]
mod projects {
    use super::*;
    use crate::life::{
        catalogue::Product,
        house::{Change, Spot, Transaction},
        replay::buy,
        tests::town,
    };

    #[test]
    fn making_for_home_stores_the_result_and_pays_only_once_after_a_move() {
        let mut g = town();
        let table = buy(&mut g, Product::Stitch, 3);
        let bench = buy(&mut g, Product::Makers, 0);
        let strings = buy(&mut g, Product::Strings, 4);
        let violin = buy(&mut g, Product::Violin, 1);
        let f = g.life.world.as_mut().unwrap().live_mut().unwrap();
        f.selected = f.members[0].id;
        f.alert = false;
        for member in &mut f.members {
            member.needs = [92.; 7];
            member.autonomy = Policy::Manual;
        }
        let maker = f.active().id;
        let mut d = Desk::default();
        let find = |d: &mut Desk, g: &Game, input: &str| {
            let w = g.life.world.as_ref().unwrap();
            let row = d
                .results(w.live().unwrap(), w.clock.now, &words(input))
                .into_iter()
                .next()
                .unwrap();
            assert_eq!(row.blocked, None, "{input}");
            row.pick
        };
        for (word, id) in [("Play violin", violin), ("Practise guitar", strings)] {
            assert_eq!(
                find(&mut d, &g, word),
                Pick::Order(Order::item(Act::Practice, id))
            );
        }
        let mut made = vec![];
        for (goal, sell, id, product) in [
            (
                "Sew and keep a rug",
                "Sew a rug to sell",
                table,
                Product::Stripe,
            ),
            (
                "Make a planter for home",
                "Sell a planter",
                bench,
                Product::Market,
            ),
        ] {
            let sale = Order::item(Act::Craft, id);
            let keep = sale.for_home();
            assert_eq!(find(&mut d, &g, sell), Pick::Order(sale));
            assert_eq!(find(&mut d, &g, goal), Pick::Order(keep));
            let initial = g.life.family().unwrap().cash;
            d.run(&mut g, Command::Do(keep)).unwrap();
            for _ in 0..80 {
                g.advance_life(1.);
                if g.life
                    .family()
                    .unwrap()
                    .active()
                    .task
                    .as_ref()
                    .is_some_and(|t| t.started && t.elapsed == 9)
                {
                    break;
                }
            }
            let t = g.life.family().unwrap().active().task.as_ref().unwrap();
            assert_eq!(t.order, keep);
            assert_eq!(t.elapsed, 9);
            let remaining = t.remaining();
            g.save();
            g.restore(false).unwrap();
            g.advance_life(f64::from(remaining));
            let f = g.life.family().unwrap();
            let piece = *f.house.items.last().unwrap();
            assert_eq!(piece.product, product);
            assert!(
                piece.at.is_none() && piece.sale() > 0 && piece.original.unwrap().maker == maker
            );
            assert_eq!(f.cash, initial - sale.act.price(f.active()));
            let mut placed = false;
            'place: for z in 0..2 * f.house.depth {
                for x in 0..2 * f.house.width {
                    let mut tx = Transaction::start(&f.house);
                    if tx
                        .apply(Change::Move(piece.id, Spot::new(x, z, 0), 0), f.cash)
                        .is_ok()
                        && tx.ready().is_ok()
                    {
                        assert_eq!(tx.cost, 0);
                        g.renovate(&tx).unwrap();
                        placed = true;
                        break 'place;
                    }
                }
            }
            assert!(placed, "No room for the handmade {product:?}");
            made.push(piece);
        }
        let f = g.life.family().unwrap();
        let dest = g
            .city
            .lots
            .iter()
            .find(|l| {
                !f.address.matches(l)
                    && Address::units(l) > 0
                    && l.capacity() >= f.members.len() as u32
            })
            .unwrap();
        g.move_family(Address::of(dest, 0)).unwrap();
        g.save();
        g.restore(false).unwrap();
        for piece in made {
            let f = g.life.family().unwrap();
            assert_eq!(f.house.item(piece.id), Some(&piece));
            let cash = f.cash;
            let mut tx = Transaction::start(&f.house);
            tx.apply(Change::Sell(piece.id), cash).unwrap();
            assert!(tx.apply(Change::Sell(piece.id), cash).is_err());
            g.renovate(&tx).unwrap();
            assert_eq!(g.life.family().unwrap().cash, cash + piece.sale());
        }
        std::fs::remove_file(g.slots.path()).unwrap();
    }
}
