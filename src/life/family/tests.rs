use super::decisions::Story;
use super::*;
use crate::life::{neighborhood::Destination, tests::town};
use std::collections::{HashMap, HashSet};

fn example() -> Household {
    let g = town();
    let mut f = g.life.family().unwrap().clone();
    for kind in Place::ALL {
        f.district.places[*kind as usize] = Some(Destination {
            kind: *kind,
            at: f.address.at,
            travel: 12,
            by_bus: false,
            funded: 100,
        });
    }
    for (i, p) in f.members.iter_mut().enumerate() {
        let kid = i == 2;
        p.bio.age = if kid { 9 } else { 34 };
        p.work = Career::new(if kid { Trade::Student } else { Trade::Office });
    }
    f
}

#[test]
fn a_term_of_evening_decisions_includes_every_story_and_different_hosts() {
    let mut f = example();
    f.alert = true;
    f.last_story = 0;
    f.lifespan = 0;
    let mut leads = HashSet::new();
    let mut friends = HashSet::new();
    let mut counts = HashMap::new();
    for d in 1..=90 {
        let now = d * DAY + 16 * 60;
        f.members[0].sick = true;
        f.hourly(now);
        let Some(c) = f.decision.take() else {
            continue;
        };
        *counts.entry(c.story).or_insert(0) += 1;
        leads.insert(c.lead);
        friends.insert(c.other);
        if c.story == Story::Recital {
            assert!(d % 7 < 5);
            assert!(f.person(c.other).unwrap().bio.stage().student());
            assert!(!c.prompt(&f).contains("working late"));
            assert_eq!(c.options(&f)[0], "Attend the concert");
        }
    }
    println!("Events {counts:?}");
    assert_eq!(counts.len(), Story::ALL.len());
    assert!(leads.len() >= 3 && friends.len() >= 3);
    assert!(counts[&Story::Fair] < 10);
}

#[test]
fn a_month_of_chores_cannot_erase_a_wedding() {
    let mut f = example();
    let partner = f.members[1].id;
    let p = &mut f.members[0];
    let place = Venue::Address(f.address);
    p.record(
        15,
        "Our wedding",
        21,
        Cause::Moment(Act::Marry),
        Some(partner),
        place,
    );
    for day in 1..=50 {
        for time in [59, 424, 838, 1252] {
            p.remember(day * DAY + time, "Needs cleaning", -3);
        }
        p.record(
            day * DAY,
            "Fresh start",
            5,
            Cause::Mended,
            Some(partner),
            place,
        );
    }
    assert_eq!(p.memories.len(), 28);
    assert!(!p.memories.iter().any(|m| m.text == "Our wedding"));
    assert!(
        p.history
            .iter()
            .any(|m| m.text == "Our wedding" && m.place == place && m.who == Some(partner))
    );
}

#[test]
fn a_week_at_home_has_company_frictions_and_different_ambitions() {
    use Act::*;
    use Trait::*;
    let example = example();
    let mut acts = HashMap::<Act, usize>::new();
    let mut leaders = Vec::new();
    for (traits, dream) in [
        ([Social, Playful, Caring], Dream::Community),
        ([Shy, Bookish, Tidy], Dream::Scholar),
        ([Creative, Outdoors, Maker], Dream::Artist),
    ] {
        let mut f = example.clone();
        f.alert = false;
        f.lifespan = 0;
        let mut next = 1000;
        let first = &mut f.members[0];
        first.bio.traits = traits;
        first.bio.dream = dream;
        f.members[1].bio.traits = [Night, Playful, Trait::Music];
        f.members[2].bio.traits = [Shy, Calm, Creative];
        let mut mine = HashMap::<Act, usize>::new();
        let mut goal = 0;
        let start = f.created;
        for now in start..(start + 7 * DAY) {
            f.minute(now, &mut next);
            for (k, p) in f.members.iter().enumerate() {
                if let Some(r) = p.recent.front().filter(|r| r.when == now) {
                    *acts.entry(r.act).or_default() += 1;
                    if k == 0 {
                        *mine.entry(r.act).or_default() += 1;
                        if dream.counts(r.act) {
                            goal += 1;
                        }
                    }
                }
            }
        }
        println!("{dream:?} · {goal} steps · {mine:?}");
        assert!(goal > 0);
        leaders.push(mine);
    }
    println!("Activities {acts:?}");
    for a in [Hug, Joke, Chat, Invite, Duet, Share, Teach] {
        assert!(acts.contains_key(&a), "{a:?}");
    }
    let count = |i: usize, actions: &[Act]| {
        actions
            .iter()
            .map(|a| leaders[i].get(a).copied().unwrap_or(0))
            .sum::<usize>()
    };
    assert!(
        count(0, &[Joke, Invite, Chat, Teach, Hug]) > count(1, &[Joke, Invite, Chat, Teach, Hug])
    );
    assert!(count(1, &[Read, Learn, Class, Research]) > count(0, &[Read, Learn, Class, Research]));
    assert!(count(2, &[Paint, Write, Show, Photo]) > count(0, &[Paint, Write, Show, Photo]));
}

fn offer(f: &mut Household, story: Story, other: Id, now: u64) -> Choice {
    let c = Choice {
        story,
        lead: f.members[0].id,
        other,
        due: now + 180,
    };
    f.decision = Some(c);
    c
}

#[test]
fn a_walk_takes_both_people_out_and_survives_save_and_reload() {
    let mut game = town();
    let w = game.life.world.as_mut().unwrap();
    let now = w.clock.now;
    let f = w.live_mut().unwrap();
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
    }
    assert!(f.district.travel(Place::Park).is_some());
    let id = f.members[1].id;
    offer(f, Story::Fair, id, now);
    f.decide(1, now).unwrap();
    assert!(f.members[0].task.is_none());
    game.advance_life(16.);
    let current = game.life.family().unwrap();
    assert!(current.members[..2].iter().all(|p| {
        p.task
            .as_ref()
            .is_some_and(|t| t.away() && t.place == Some(Place::Park))
    }));
    let end = current.plans[0].finish.unwrap();
    let rest = (end - now - 16 + 2) as f64;
    game.save();
    game.advance_life(rest);
    let final_state = serde_json::to_value(game.life.family().unwrap()).unwrap();
    game.restore(false).unwrap();
    game.advance_life(rest);
    let f = game.life.family().unwrap();
    assert_eq!(serde_json::to_value(f).unwrap(), final_state);
    assert!(f.plans.is_empty());
    assert!(
        f.members[0]
            .memories
            .iter()
            .any(|m| m.who == Some(id) && m.place == Venue::Town(Place::Park))
    );
    std::fs::remove_file(game.slots.path()).unwrap();
}

#[test]
fn closing_the_clinic_refunds_the_reservation_without_healing() {
    let mut f = example();
    let now = f.created;
    let balance = f.cash;
    let id = f.contacts[0].person.id;
    f.members[0].sick = true;
    offer(&mut f, Story::Care, id, now);
    f.decide(0, now).unwrap();
    assert_eq!(balance - 35, f.cash);
    f.agenda(now + 1);
    f.district.places[Place::Clinic as usize] = None;
    f.agenda(now + 2);
    assert!(f.plans.is_empty() && f.members[0].task.is_none());
    assert!(f.members[0].sick);
    assert_eq!(f.cash, balance);
}
#[test]
fn neighbours_repay_a_loan_once_and_remember_who_came_through() {
    let mut f = example();
    let now = f.created;
    let balance = f.cash;
    let id = f.contacts[0].person.id;
    let c = offer(&mut f, Story::Loan, id, now);
    f.members[0].bio.traits = [Trait::Caring, Trait::Social, Trait::Creative];
    assert_eq!(c.suggested(&f), 0);
    f.members[0].bio.traits = [Trait::Thrifty, Trait::Shy, Trait::Bookish];
    assert_eq!(c.suggested(&f), 1);
    f.decide(0, now).unwrap();
    assert_eq!(balance - 85, f.cash);
    let day = f.promises[0].payday;
    assert_eq!(day / DAY % 7, 4);
    f.repay_friends(day - 1);
    assert_eq!(balance - 85, f.cash);
    f.repay_friends(day);
    f.repay_friends(day + DAY);
    assert_eq!(balance, f.cash);
    assert!(c.prompt(&f).contains("repaid"));
}
#[test]
fn an_argument_can_lead_to_an_unscripted_apology() {
    let mut f = example();
    let start = f.created;
    f.members[0].bio.traits = [Trait::Caring, Trait::Social, Trait::Calm];
    let q = f.members[1].id;
    f.queue(0, Order::person(Act::Argue, q), start).unwrap();
    let mut next = 900;
    for now in start + 1..=start + DAY * 3 {
        f.minute(now, &mut next);
        if f.members[0]
            .shared(q)
            .is_some_and(|m| m.cause == Cause::Mended)
        {
            return;
        }
    }
    panic!("Unresolved argument");
}

#[test]
#[ignore = "Simulates eight weeks across forty-one occupied addresses"]
fn neighbourhood_season() {
    let mut g = town();
    let mut events = HashMap::new();
    let mut actions = HashMap::new();
    let mut count = 0;
    for lot in 0..g.city.lots.len() {
        if g.enter_home(lot, 0).is_err() {
            continue;
        }
        let w = g.life.world.as_mut().unwrap();
        let mut f = w.live().unwrap().clone();
        let start = w.clock.now;
        let mut next = w.next;
        f.alert = true;
        f.lifespan = 0;
        for now in start + 1..=start + 56 * DAY {
            f.minute(now, &mut next);
            if let Some(c) = f.decision {
                *events.entry(c.story).or_insert(0) += 1;
                let choice = c.suggested(&f);
                f.decide(choice, now).unwrap();
            }
            for p in &f.members {
                if let Some(r) = p.recent.front().filter(|r| r.when == now) {
                    *actions.entry(r.act).or_insert(0) += 1;
                }
            }
            if now.is_multiple_of(5 * DAY) {
                f.validate(now, next, &mut HashSet::new()).unwrap();
            }
        }
        count += 1;
        if count == 41 {
            break;
        }
    }
    println!("{count} homes over 56 days. Events {events:?}. Activities {actions:?}");
    assert_eq!(count, 41);
    assert!(events[&Story::Recital] > 0);
    for act in [
        Act::Invite,
        Act::Sorry,
        Act::Argue,
        Act::Share,
        Act::Joke,
        Act::Hug,
        Act::Duet,
    ] {
        assert!(actions.contains_key(&act), "Missing {act:?}");
    }
}

#[test]
fn a_door_changes_the_sound_of_the_next_room_and_lights_change_learning() {
    let mut f = example();
    f.district.live.supply[0] = 1.;
    f.district.live.noise = 0.;
    let night = DAY * 32 + 22 * 60;
    let k = f
        .nav
        .spaces
        .list
        .iter()
        .position(|r| !r.lamps.is_empty())
        .unwrap();
    let before = f.atmosphere(k, night, None);
    f.light_room(k).unwrap();
    let after = f.atmosphere(k, night, None);
    let (light, dark) = if before.light {
        (before, after)
    } else {
        (after, before)
    };
    assert!(light.focus(f.active()) > dark.focus(f.active()));
    assert!(dark.sleep() > light.sleep());
    f.district.live.supply[0] = 0.;
    assert!(!f.atmosphere(k, night, None).light);
    assert!(f.light_room(k).is_err());

    let i = f.house.levels[0]
        .walls
        .iter()
        .position(|w| {
            let [a, b] = w.edge.tiles();
            let room = |[x, z]: [i16; 2]| f.nav.spaces.at(Spot::new(2 * x, 2 * z, 0));
            w.face.walk() && room(a).is_some() && room(b).is_some() && room(a) != room(b)
        })
        .unwrap();
    let [a, b] = f.house.levels[0].walls[i]
        .edge
        .tiles()
        .map(|[x, z]| Spot::new(x * 2, z * 2, 0));
    f.members[0].at = a;
    f.begin(0, Order::new(Act::Dance), night, "Dance").unwrap();
    f.members[0].task.as_mut().unwrap().started = true;
    let hear = |f: &Household, pos: Spot| {
        f.atmosphere(f.nav.spaces.at(pos).unwrap(), night, None)
            .noise
    };
    let same = hear(&f, a);
    f.house.levels[0].walls[i].face = crate::life::house::Face::Door;
    f.nav = Routes::new(&f.house);
    let door = hear(&f, b);
    f.house.levels[0].walls[i].face = crate::life::house::Face::Arch;
    f.nav = Routes::new(&f.house);
    let arch = hear(&f, b);
    assert!(
        same > arch && arch > door && door > 0.,
        "{same} > {arch} > {door}"
    );
}

#[test]
fn a_bathroom_is_reserved_before_the_first_person_reaches_it() {
    let mut f = example();
    let now = 32 * DAY + 7 * 60;
    f.district.live.supply = [1.; 3];
    let first = f.preferred(0, Act::Toilet, now).unwrap();
    let second = f.preferred(1, Act::Shower, now).unwrap();
    f.begin(0, first, now, "In a hurry").unwrap();
    assert!(f.available(1, second, now).is_err());
    f.cancel(0, now);
    f.begin(1, second, now, "Morning shower").unwrap();
    assert!(f.available(0, first, now).is_err());
}

#[test]
fn feelings_explain_the_score_and_expire_on_the_minute_shown() {
    let mut f = example();
    let m = &mut f.members[0];
    m.needs.fill(65.);
    m.bio.traits = [Trait::Calm, Trait::Athletic, Trait::Maker];
    let now = DAY * 32;
    m.memories.clear();
    m.record(
        now,
        "After an argument",
        -12,
        Cause::Dispute,
        None,
        Venue::Home,
    );
    assert_eq!(m.emotion(now), Emotion::Angry);
    let parts = m.mood_parts(now);
    assert_eq!(parts.memories, -12);
    assert_eq!(parts.physical - 12, m.mood(now));
    let remaining = m.influences(now).next().unwrap().remaining;
    assert!(remaining <= 240);
    assert_eq!(m.influences(now + remaining - 1).count(), 1);
    assert_eq!(m.influences(now + remaining).count(), 0);
    m.needs[Need::Rest as usize] = 8.;
    assert_eq!(m.emotion(now + remaining), Emotion::Tired);
    assert!(m.mood(now + remaining) < parts.physical);
}

#[test]
fn interests_change_skill_growth_mood_and_choices() {
    use Trait::*;
    let mut f = example();
    let mut set = HashSet::new();
    let mut dice = Dice(44513);
    for _ in 0..4096 {
        let profile = Profile::new(&mut dice, 23);
        profile.valid().unwrap();
        set.extend(profile.personality());
    }
    assert_eq!(set.len(), 64);
    for &t in Trait::ALL {
        assert!(!t.hint().is_empty() && !t.interests().is_empty());
        for &s in Trait::ALL {
            assert_eq!(t.conflicts(s), s.conflicts(t));
        }
    }
    let now = f.created;
    let m = &mut f.members[0];
    m.bio.traits = [Social, Caring, Night];
    assert!(m.bio.assign_trait(3, Morning).is_err());
    assert!(m.bio.assign_trait(3, Social).is_err());
    let mut before = m.clone();
    m.bio.assign_trait(3, Author).unwrap();
    m.bio.assign_trait(4, Optimist).unwrap();
    m.bio.valid().unwrap();
    assert_eq!(m.bio.personality().count(), 5);
    assert!(!before.bio.enjoys(Act::Write) && m.bio.enjoys(Act::Write));
    for p in [&mut *m, &mut before] {
        p.learn(Talent::Art, 60, now);
        p.remember(now, "Time with friends", 8);
    }
    assert!(m.skills[Talent::Art as usize] > before.skills[Talent::Art as usize]);
    assert!(m.mood_parts(now + 760).memories > before.mood_parts(now + 760).memories);
    m.bio.extra_traits[0] = Some(Shy);
    assert!(m.bio.valid().is_err());
}

#[test]
fn wishes_follow_real_resources_cannot_be_farmed_and_can_be_kept() {
    let mut f = example();
    let now = f.created;
    for p in &mut f.members {
        p.wishes = Wishes::default();
    }
    f.refresh_wishes(now);
    for (k, p) in f.members.iter().enumerate() {
        assert!(p.wishes.valid(now));
        assert!(!p.wishes.list.is_empty());
        for &w in &p.wishes.list {
            let o = f.wish_order(k, w, now).unwrap();
            assert!(w.matches(o));
        }
    }
    let b = &mut f.members[0].wishes;
    b.keep(0, now).unwrap();
    let wish = b.list[0];
    assert_eq!(wish.until, now + DAY * 3);
    let original = serde_json::to_string(&b).unwrap();
    *b = serde_json::from_str(&original).unwrap();
    while b.list.len() > 1 {
        b.pass(1);
    }
    f.refresh_wishes(now);
    assert_eq!(f.members[0].wishes.list.len(), 1);
    let o = f.wish_order(0, wish, now).unwrap();
    let before = f.members[0].points;
    f.grant_wish(0, o, now + 10);
    f.grant_wish(0, o, now + 20);
    assert_eq!(f.members[0].points, before + wish.prize());
    assert_eq!(f.members[0].wishes.fulfilled, 1);
    let expiry = f.members[0].wishes.next;
    f.refresh_wishes(expiry);
    assert!(!f.members[0].wishes.list.is_empty());
    assert!(f.members[0].wishes.valid(expiry));
}

#[test]
fn a_reading_wish_survives_renovation_and_cancel_becomes_a_reward_once() {
    let mut f = example();
    let mut now = f.created;
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
        p.queue.clear();
        p.task = None;
    }
    f.alert = false;
    let w = wishes::Wish {
        act: Act::Read,
        who: None,
        spark: wishes::Spark::Treat,
        until: now + DAY,
        kept: true,
    };
    f.members[0].wishes.list = vec![w];
    let first = f.wish_order(0, w, now).unwrap();
    f.queue(0, first, now).unwrap();
    f.cancel(0, now);
    assert_eq!(f.members[0].wishes.fulfilled, 0);
    f.house.find_mut(first.on().unwrap()).unwrap().at = None;
    f.nav = Routes::new(&f.house);
    let other = f.wish_order(0, w, now).unwrap();
    assert_ne!(first, other);
    f.queue(0, other, now).unwrap();
    let mut next = 15000;
    while f.members[0].task.is_some() && now < f.created + 240 {
        now += 1;
        f.minute(now, &mut next);
    }
    assert_eq!(f.members[0].wishes.fulfilled, 1);
    for it in &mut f.house.items {
        it.at = None;
    }
    f.nav = Routes::new(&f.house);
    assert!(f.wish_order(0, w, now).is_err());
}

#[test]
fn only_minutes_in_class_count_and_a_new_friend_can_call_back() {
    let mut f = example();
    let day = (f.created / DAY / 7 + 1) * 7;
    let start = day * DAY + 7 * 60;
    let mut next = 10000;
    let i = 2;
    f.alert = false;
    f.lifespan = 0;
    for p in &mut f.members {
        p.autonomy = Policy::Manual;
        p.task = None;
        p.queue.clear();
        p.needs = [94.; 7];
    }
    let id = f.members[i].id;
    f.members[i].at = f.house.front();
    f.members[i].work.day.choice = Approach::Meet;
    let old = f.contacts.len();
    f.queue(i, Order::new(Act::School), start).unwrap();
    for now in (start + 1)..(day * DAY + 16 * 60) {
        if now == day * DAY + 10 * 60 {
            f.members[i].work.day.choice = Approach::Study;
            let before = serde_json::to_string(&f.members[i]).unwrap();
            f.members[i] = serde_json::from_str(&before).unwrap();
        }
        f.minute(now, &mut next);
    }
    let work = &f.members[i].work;
    let record = &work.day;
    assert_eq!(work.days, 1);
    assert!((418..=420).contains(&record.total()), "{record:?}");
    assert_eq!(record.minutes[Approach::Meet as usize], 120);
    assert_eq!(record.paid, 0);
    let friend = record.partner.unwrap();
    assert_eq!(f.contacts.len(), old + 1);
    assert!(f.person(friend).unwrap().bio.stage().student());
    assert!(f.person(friend).unwrap().bond(id).unwrap().warmth > 14);
    assert!(f.members[i].bond(friend).is_some());
    f.queue(i, Order::person(Act::Call, friend), day * DAY + 16 * 60)
        .unwrap();
}

#[test]
fn work_rewards_reflect_the_entire_shift() {
    let mut f = example();
    let i = 0;
    let p = &mut f.members[i];
    p.needs = [60.; 7];
    let normal = p.clone();
    let run = |mode| {
        let mut p = normal.clone();
        p.work.day.choice = mode;
        for _ in 0..360 {
            p.attend();
        }
        p
    };
    let push = run(Approach::Push);
    let steady = run(Approach::Steady);
    let rest = run(Approach::Recover);
    let learn = run(Approach::Study);
    assert!(push.work.day.score() > steady.work.day.score());
    assert!(push.need(Need::Rest) < steady.need(Need::Rest));
    assert!(rest.need(Need::Rest) > steady.need(Need::Rest));
    assert_eq!(learn.work.day.xp(), 2 * steady.work.day.xp());
    assert!(rest.work.day.xp() < steady.work.day.xp());
    let mut mixed = normal;
    for _ in 0..60 {
        mixed.attend();
    }
    mixed.work.day.choice = Approach::Push;
    for _ in 0..60 {
        mixed.attend();
    }
    assert_eq!(mixed.work.day.score(), push.work.day.score() / 2);
}

#[test]
fn every_practical_challenge_has_a_path_and_a_one_time_reward() {
    let mut f = example();
    let m = &mut f.members[0];
    let now = f.created;
    for &skill in Talent::ALL {
        let badge = skill.badge();
        assert!(badge.variety <= badge.examples.len());
        let mut seen = std::collections::HashSet::new();
        for &a in badge.examples {
            assert!(seen.insert(a));
            assert_eq!(a.talent(m), Some(skill));
        }
        let start = m.points;
        for _ in 0..badge.target {
            m.practise(badge.examples[0], 40, now);
        }
        assert!(!m.distinction(skill));
        for &a in &badge.examples[1..] {
            m.practise(a, 40, now);
        }
        assert!(m.distinction(skill));
        assert_eq!(m.points, start + 40);
        assert!(m.valid(now));
    }
    let old: Person = serde_json::from_str(&serde_json::to_string(m).unwrap()).unwrap();
    assert!(old.distinction(Talent::Cooking));
    assert!(Act::Upgrade.price(&old) <= 30);
    assert!(Act::Class.price(&old) <= 22);
}

#[test]
fn a_walking_club_improves_actual_neighbours_and_expires_even_after_a_move() {
    let mut f = example();
    f.alert = false;
    f.lifespan = 0;
    let i = 0;
    for m in &mut f.members {
        m.autonomy = Policy::Manual;
        m.needs = [87.; 7];
        m.queue.clear();
        m.task = None;
    }
    f.members[i].bio.traits = [Trait::Outdoors, Trait::Adventurous, Trait::Athletic];
    // Outdoor warm-ups also work without buying a yoga mat.
    for it in &mut f.house.items {
        if it.form() == Form::Yoga {
            it.at = None;
        }
    }
    f.nav = Routes::new(&f.house);
    assert!(matches!(
        f.suggest(i, Act::Stretch, f.created).unwrap().target,
        Target::Spot(_)
    ));
    f.members[i].bio.dream = Dream::Athlete;
    let mut now = (1..50)
        .map(|day| f.created + day * DAY)
        .find(|&t| f.offers(i, t).contains(&Project::Outdoors))
        .unwrap();
    let first = f.cash;
    f.project(i, Some(Project::Outdoors), now).unwrap();
    assert!(f.project(i, Some(Project::Outdoors), now).is_err());
    let mut next = 15000;
    for (n, a) in [Act::Stretch, Act::WalkPark, Act::Stretch, Act::WalkPark]
        .into_iter()
        .enumerate()
    {
        let o = f.suggest(i, a, now).unwrap();
        f.queue(i, o, now).unwrap();
        for _ in 0..220 {
            now += 1;
            f.minute(now, &mut next);
            if f.members[i].task.is_none() {
                break;
            }
        }
        if n < 3 {
            let project = f.members[i].projects.current.unwrap();
            assert_eq!(project.completed, n as u8, "{a:?}");
            assert_eq!(f.cash, first);
            let save = serde_json::to_string(&f.members[i]).unwrap();
            f.members[i] = serde_json::from_str(&save).unwrap();
        }
    }
    assert!(f.members[i].projects.current.is_none());
    assert_eq!(f.members[i].projects.finished, 1);
    assert_eq!(f.projects.len(), 1);
    assert_eq!(f.cash, first + Project::Outdoors.grant());
    let mut g = town();
    let k = g.life.family().unwrap().address.find(&g.city).unwrap();
    let base = g.simulation.conditions[k].health;
    let mut event = f.projects[0];
    event.centre = g.city.lots[k].parcel.pos;
    let mut far = 0;
    for (i, lot) in g.city.lots.iter().enumerate() {
        if lot.zone == crate::city::Zone::Housing && lot.parcel.pos.distance(event.centre) > 300. {
            far = i;
            break;
        }
    }
    event.affect(&mut g.city);
    event.affect(&mut g.city);
    g.simulation.refresh(&g.city);
    assert_eq!(g.city.lots[k].projects, [6, 0, 0]);
    assert_eq!(g.city.lots[far].projects, [0; 3]);
    assert!((g.simulation.conditions[k].health - (base + 0.06).min(1.)).abs() < 0.0001);
    f.address.at += glam::vec2(920., 60.);
    assert_ne!(f.projects[0].centre, f.address.at);
    f.deadlines(event.end);
    assert!(f.projects.is_empty());
    g.life.world.as_ref().unwrap().reserve(&mut g.city);
    assert_eq!(g.city.lots[k].projects, [0; 3]);
}

#[test]
fn project_deadlines_and_withdrawal_do_not_pay_out() {
    let mut f = example();
    let start = f.cash;
    let now = f.created;
    let kind = f.offers(0, now)[0];
    f.project(0, Some(kind), now).unwrap();
    f.project(0, None, now).unwrap();
    assert!(f.offers(0, now).is_empty());
    f.project(0, Some(f.offers(0, now + DAY)[0]), now + DAY)
        .unwrap();
    f.deadlines(now + 6 * DAY);
    assert!(f.members[0].projects.current.is_none());
    assert!(f.projects.is_empty());
    assert_eq!(f.cash, start);
}

#[test]
fn conversations_use_relationships_and_remember_the_subject_on_both_sides() {
    use super::talk::Response;
    let mut f = example();
    let now = f.created;
    let a = f.members[0].id;
    let b = f.members[1].id;
    f.members[1].bio.traits = [Trait::Private, Trait::Creative, Trait::Athletic];
    f.members[0].bio.traits = [Trait::Author, Trait::Maker, Trait::Mentor];
    f.members[1].bond_mut(a).trust = 14;
    f.members[0].bond_mut(b).trust = 14;
    assert_eq!(
        Topic::Secret
            .answer(&f.members[0], &f.members[1], now)
            .result,
        Response::Awkward
    );
    assert!(!f.talk(0, b, Topic::Secret, now));
    assert!(f.members[1].bond(a).unwrap().trust < 14);
    assert_eq!(
        f.members[1].memories[0].reaction,
        Some(Emotion::Embarrassed)
    );
    assert_eq!(
        Topic::Hobbies
            .answer(&f.members[0], &f.members[1], now)
            .result,
        Response::Close
    );
    let old = f.members[1].skills[Talent::Art as usize];
    assert!(f.talk(0, b, Topic::Hobbies, now + 22));
    assert!(f.members[1].skills[Talent::Art as usize] > old);
    assert_eq!(
        Topic::Hobbies
            .answer(&f.members[0], &f.members[1], now + 23)
            .result,
        Response::Repeat
    );
    let trust = f.members[1].bond(a).unwrap().trust;
    assert!(!f.talk(0, b, Topic::Hobbies, now + 62));
    assert_eq!(f.members[1].bond(a).unwrap().trust, trust);
    assert_eq!(f.members[1].memories[0].reaction, Some(Emotion::Bored));
    assert!(f.talk(0, b, Topic::Hobbies, now + 306));
    f.members[0].skills[Talent::Craft as usize] = 3300;
    let was = f.members[1].skills[Talent::Craft as usize];
    assert!(f.talk(0, b, Topic::Tip, now + 308));
    assert!(f.members[1].skills[Talent::Craft as usize] >= was + 72);
    f.members[1].sick = true;
    assert_eq!(f.conversation(0, b, now + 309), Some(Topic::Listen));
    for &t in Topic::ALL {
        let o = Order::conversation(a, t, false);
        assert!(!o.name().is_empty());
        assert!(o.coherent());
        assert_eq!(
            serde_json::from_str::<Order>(&serde_json::to_string(&o).unwrap()).unwrap(),
            o
        );
    }
}

#[test]
fn sleep_reserves_distinct_places_on_the_way_to_bed() {
    let mut f = example();
    let now = 22 * 60;
    let a = f.members[0].id;
    let b = f.members[1].id;
    f.members[0].bond_mut(b).relation = Kin::Spouse;
    f.members[1].bond_mut(a).relation = Kin::Spouse;
    f.choose_beds();
    let item = *f
        .house
        .items
        .iter()
        .find(|i| i.form() == Form::Bed && action::slots(**i) == 2)
        .expect("primary bedroom");
    let sleep = Order::item(Act::Sleep, item.id);
    assert_eq!(f.preferred(0, Act::Sleep, now).unwrap().on(), Some(item.id));
    f.begin(0, sleep, now, "Bedtime").unwrap();
    assert_eq!(f.preferred(1, Act::Sleep, now).unwrap().on(), Some(item.id));
    assert!(f.available(2, sleep, now).is_err());
    f.begin(1, sleep, now, "Bedtime").unwrap();
    let tasks: Vec<_> = f
        .members
        .iter()
        .take(2)
        .map(|p| p.task.as_ref().unwrap())
        .collect();
    assert_eq!((tasks[0].slot, tasks[1].slot), (0, 1));
    let end = |i: usize| tasks[i].path.back().copied().unwrap_or(f.members[i].at);
    assert_ne!(end(0), end(1));
}

#[test]
fn every_housemate_can_start_sleeping_on_the_same_tick() {
    let mut f = example();
    let now = 22 * 60;
    let mut claimed = HashSet::new();
    for i in 0..f.members.len() {
        let job = f
            .preferred(i, Act::Sleep, now)
            .expect("bed for every housemate");
        f.begin(i, job, now, "Bedtime").unwrap();
        let t = f.members[i].task.as_ref().unwrap();
        assert!(claimed.insert((job.on().unwrap(), t.slot)));
    }
}
