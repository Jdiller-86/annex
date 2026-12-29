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
