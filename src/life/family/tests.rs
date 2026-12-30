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
