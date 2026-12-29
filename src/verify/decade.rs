//! Paid, headless playthrough of the same Alder Bend as the desktop sample.
//! Player steps and a reference run are in docs/decade.md.
use super::*;
use crate::{
    city::{
        Service::{Bus, Metro, Power, Waste},
        Zone::{Commerce, Housing},
    },
    play::Start,
    region::{Agreement, FEE, Side},
    road::RoadKind::{Avenue, Street},
    simulation::STEP,
    tools::Tool::{Place, Remove, Road},
    transit::{
        Level::{self, Frequent, Limited, Paused, Regular},
        Line, Mode,
    },
};

const EAST: usize = Side::East as usize;

fn overloaded(g: &Game) -> usize {
    let load = &g.simulation.network.load;
    load.iter().filter(|&&x| x > 1.).count()
}

fn report(label: &str, g: &Game) {
    let s = &g.simulation.stats;
    let lines = &g.simulation.network.lines;
    let riders: Vec<_> = lines.runs.iter().map(|r| r.riders).collect();
    let east = g.simulation.region.borders[EAST].report;
    println!(
        "{label}   supply {:.0?} / {:.0?}   skills {:.2}%   occupancy {:?}",
        s.supply.demand,
        s.supply.capacity,
        s.skill * 100.,
        s.occupied
    );
    println!(
        "{label}  residents={} jobs={} cash={} net={} overloaded={} imports={} trade={} lines={} riders={riders:.0?}",
        s.population(),
        s.jobs(),
        g.city.cash,
        s.ledger.net(),
        overloaded(g),
        east.units,
        east.bill.net(),
        lines.cost()
    );
}

fn build(g: &mut Game, tool: Tool, a: Vec2, b: Vec2) {
    let price = match tool {
        Place(kind) => kind.price(),
        Road(kind) => g.city.road_plan(&g.land, &[[a, b]], kind).unwrap().cost,
        _ => 0,
    };
    let (revision, cash) = (g.simulation.revision, g.city.cash);
    g.tools.choose(tool);
    g.apply_tool(a, b);
    assert!(
        g.simulation.revision > revision,
        "{tool:?} at {a:?}: {}",
        g.tools.message
    );
    assert_eq!(g.city.cash, cash - price, "{tool:?}");
}

fn place(g: &mut Game, kind: Service, p: Vec2) -> usize {
    let id = g.city.sites.len();
    build(g, Place(kind), p, p);
    assert_eq!(g.city.sites[id].kind, kind);
    id
}

fn schedule(g: &mut Game, name: &str, mode: Mode, stops: &[usize], level: Level) {
    let orders = &g.city.transit_lines;
    let id = orders.iter().position(|l| l.name == name);
    let line = Line {
        name: name.into(),
        mode,
        color: id.unwrap_or(orders.len()) as u8,
        level,
        stops: stops.to_vec(),
    };
    let cash = g.city.cash;
    let cost = g.simulation.network.lines.cost();
    g.save_line(id, line).unwrap();
    let delta = g.simulation.network.lines.cost() - cost;
    assert_eq!(cash - g.city.cash, delta.max(0), "{name} launch");
}

fn connect(g: &mut Game) -> [Vec2; 2] {
    g.tools.region.side = Side::East;
    g.survey_link(Avenue);
    let plan = g.tools.region.proposal.as_ref().expect("Eston avenue");
    let ([a, b], price, cash) = (plan.lines[0], plan.cost, g.city.cash);
    g.build_link();
    g.set_agreement(Agreement::Both);
    assert_eq!(g.city.cash, cash - price);
    assert!(g.simulation.stats.ledger.trade.net() > 0);
    report("Eston", g);

    // The first stretch of avenue serves both the export route and a new bus stop.
    let dir = (b - a).normalize();
    let end = place(g, Bus, a + dir * 52. + dir.perp() * 10.);
    let sites = &g.city.sites;
    let stop = |kind, x, z| {
        sites
            .iter()
            .position(|s| s.kind == kind && s.parcel.pos.distance(vec2(x, z)) < 16.)
            .unwrap()
    };
    let mut bus = [557., 731., 1006., 1594., 2070.]
        .map(|x| stop(Bus, x, -640.))
        .to_vec();
    bus.push(end);
    let metro = [
        stop(Metro, -251., -640.),
        stop(Metro, 478., -640.),
        stop(Metro, 0., 350.),
        stop(Metro, 942., 832.),
        stop(Metro, 1862., -640.),
    ];
    let mut previous = [0.; 2];
    let mut congestion = None;
    for level in [Paused, Limited, Regular, Frequent] {
        schedule(g, "Eston Local", Mode::Bus, &bus, level);
        schedule(g, "South Loop", Mode::Metro, &metro, level);
        let runs = &g.simulation.network.lines.runs;
        assert_eq!(runs.len(), 2);
        for (last, run) in previous.iter_mut().zip(runs) {
            if level == Paused {
                assert_eq!((run.riders, run.cost), (0., 0));
            } else {
                assert!(run.riders > *last && run.cost > 0);
            }
            *last = run.riders;
        }
        let count = overloaded(g);
        assert!(
            congestion.is_none_or(|last| count < last),
            "traffic at {level:?}"
        );
        congestion = Some(count);
        report(level.label(), g);
    }
    [a, b]
}

fn programs(g: &mut Game) {
    let farms = g.city.districts.at(vec2(-512., 1456.)).unwrap();
    let center = g.city.districts.at(vec2(320., -640.)).unwrap();
    let (cash, before) = (g.city.cash, g.simulation.stats.clone());
    assert!(g.district_change(|d| d.areas[farms].as_mut().unwrap().rules.clean_air = true));
    assert!(g.district_change(|d| d.areas[center].as_mut().unwrap().rules.reuse = true));
    let after = &g.simulation.stats;
    assert_eq!(g.city.cash, cash);
    let fee = before.districts[farms].clean_cost() + before.districts[center].water_cost();
    assert_eq!(after.ledger.programs - before.ledger.programs, fee);
    let water = before.supply.demand[1] - after.supply.demand[1];
    let [old, new] = [&before, after].map(|s| s.districts[farms]);
    assert!(new.pollution < old.pollution && water > 0.);
    assert!(after.ledger.operations < before.ledger.operations);
    let percent = 100. / old.lots as f32;
    println!(
        "Pollution {:.2}% -> {:.2}%, water saved {water:.2}, programs +{fee}, net cost {}",
        old.pollution * percent,
        new.pollution * percent,
        before.ledger.net() - after.ledger.net()
    );
}

fn settle(g: &mut Game, closed: bool) -> i64 {
    let (cash, tick) = (g.city.cash, g.city.tick);
    let remaining = (MONTH - tick % MONTH) as f64 * STEP - g.accumulator;
    g.tick(remaining / f64::from(g.speed) / crate::game::CLOCK);
    let month = tick / MONTH + 1;
    assert_eq!(g.city.tick, month * MONTH);
    let s = &g.simulation.stats;
    let bill = g.simulation.settled.unwrap();
    assert_eq!(bill, s.ledger);
    assert_eq!(g.city.cash - cash, bill.net(), "month {month}");
    assert!(bill.net() > 0 && g.city.cash > 0, "month {month}: {bill:?}");
    assert_eq!(
        s.unmet, [0; 3],
        "month {month} {:?} / {:?}, occupancy {:?}",
        s.supply.demand, s.supply.capacity, s.occupied
    );
    assert_eq!(s.disconnected, 0);
    let east = &g.simulation.region.borders[EAST];
    let lines = &g.simulation.network.lines;
    let upkeep: i64 = g
        .city
        .sites
        .iter()
        .map(|s| g.city.council.upkeep(s.kind))
        .sum();
    assert_eq!(bill.facilities, upkeep + lines.cost());
    assert_eq!(bill.trade, east.report.bill);
    assert_eq!(
        lines.interrupted(&g.city.transit_lines),
        usize::from(closed)
    );
    if closed {
        assert_eq!(east.report, Default::default());
        assert_eq!((lines.runs[0].cost, lines.runs[0].riders), (0, 0.));
        assert!(lines.runs[1].riders > 0.);
    } else {
        assert_eq!(bill.trade.sales, east.market.sale(east.market.quota));
        let purchase = east.market.purchase(east.report.units);
        assert_eq!(bill.trade.costs, i64::from(FEE) + purchase);
        assert!(lines.runs.iter().all(|r| r.riders > 0. && r.cost > 0));
    }
    bill.net()
}

fn compare(live: &Game, replay: &Game) {
    let t = live.city.tick;
    assert!(live.city == replay.city, "city at {t}");
    let (a, b) = (&live.simulation, &replay.simulation);
    assert_eq!(a.stats.ledger, b.stats.ledger, "ledger at {t}");
    assert_eq!(a.stats.supply, b.stats.supply, "supply at {t}");
    assert!(a.fields.cells == b.fields.cells, "fields at {t}");
    assert!(a.network.load == b.network.load, "traffic at {t}");
    assert!(a.region.load == b.region.load, "freight at {t}");
    assert!(a.network.transit == b.network.transit, "commutes at {t}");
    assert_eq!(a.network.lines.runs.len(), b.network.lines.runs.len());
    for (x, y) in a.network.lines.runs.iter().zip(&b.network.lines.runs) {
        assert_eq!(x.loads, y.loads, "section loads at {t}");
        assert_eq!(x.riders, y.riders, "riders at {t}");
    }
}

fn utilities(g: &mut Game, x: f32) {
    for z in [824., 872.] {
        place(g, Power, vec2(x, z));
    }
    place(g, Waste, vec2(x + 32., 872.));
}

fn high(g: &mut Game, zone: Zone, [x, z, u, v]: [f32; 4]) {
    g.tools.density = 3;
    build(g, Tool::Zone(zone), vec2(x, z), vec2(u, v));
}

// Every change is made with the same player tools in the live and restored cities.
fn invest(g: &mut Game, year: u64, [a, b]: [Vec2; 2]) {
    match year {
        1 => {
            // Pair new homes with work on the other bank. Recycling
            // makes room for both before investing in a second plant.
            high(g, Commerce, [-1160., -685., -76., -595.]);
            g.city.council.toggle(crate::council::Act::Recycling);
            g.simulation.council_changed(&g.city);
            place(g, Waste, vec2(2356., 673.));
            place(g, Power, vec2(2356., 728.));
            high(g, Housing, [1460., -1132., 1696., -820.]);
        }
        2 => {
            // Leave the Eston approach cut for one settlement, including a reload.
            let units = g.simulation.region.borders[EAST].report.units;
            let power = g.simulation.stats.supply.capacity[0];
            assert!(units > 0);
            let p = a.lerp(b, 0.5);
            build(g, Remove, p, p);
            assert_eq!(g.city.trade[EAST], Agreement::Both);
            assert_eq!(g.simulation.stats.supply.capacity[0], power - units as f32);
        }
        3 => {
            for z in [472., 520.] {
                place(g, Power, vec2(2316., z));
            }
            place(g, Waste, vec2(2316., 728.));
            high(g, Commerce, [1440., -695., 2240., -582.]);
        }
        4 => {
            build(g, Road(Street), vec2(2336., 848.), vec2(2528., 848.));
            utilities(g, 2368.);
            high(g, Housing, [1720., -514., 2020., -126.]);
        }
        5 => {
            // The growing workforce needs more training. Build a campus at
            // the end of the central avenue, then zone nearby office space.
            build(g, Road(Avenue), vec2(0., -928.), vec2(0., -1440.));
            place(g, Service::HighSchool, vec2(36., -1024.));
            place(g, Service::College, vec2(-39., -1056.));
            place(g, Service::School, vec2(36., -1096.));
            g.city.council.toggle(crate::council::Act::ReadingProgramme);
            g.city.council.funding[Service::School.index()] = 125;
            g.simulation.council_changed(&g.city);
            assert!(g.simulation.stats.skill < 0.30);
            g.tools.density = 2;
            build(
                g,
                Tool::Zone(Zone::Office),
                vec2(-48., -1420.),
                vec2(48., -1176.),
            );
        }
        7 => {
            utilities(g, 2432.);
            high(g, Housing, [672., 0., 1392., 425.]);
            high(g, Commerce, [705., 427., 1144., 562.]);
        }
        8 => {
            let [quay, wharf, mill] = [vec2(515., -170.), vec2(1036., 503.), vec2(1972., 504.)]
                .map(|p| place(g, Metro, p));
            let paired = overloaded(g);
            let south = &g.city.transit_lines[1].stops;
            let stops = [south[1], quay, wharf, mill, south[4]];
            schedule(g, "Mills Link", Mode::Metro, &stops, Frequent);
            let (cash, running) = (g.city.cash, overloaded(g));
            assert!(running < paired);
            // Closing the line releases the new stops to automatic service.
            g.remove_line(2).unwrap();
            assert_eq!(overloaded(g), paired);
            g.undo();
            assert_eq!((g.city.cash, overloaded(g)), (cash, running));
        }
        10 => {
            let before = overloaded(g);
            for p in [vec2(1650., -950.), vec2(1750., -320.), vec2(821., 204.)] {
                place(g, Metro, p);
            }
            assert!(overloaded(g) < before);
        }
        _ => {}
    }
}

struct Saves(PathBuf);
impl Drop for Saves {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "twelve years of paid growth and eleven years replayed from disk"]
fn alder_bend() {
    let saves = Saves(fresh_save_dir(&std::env::temp_dir()));
    let mut options = Options {
        preset: Start::Alder,
        save_path: Some(saves.0.join("decade.annex")),
        ..Options::parse()
    };
    let mut g = Game::new(&options);
    g.set_speed(8);
    let (start, cash, opening) = (g.city.tick, g.city.cash, overloaded(&g));
    println!("Month {}", start / MONTH);
    report("Alder Bend", &g);
    let approach = connect(&mut g);
    assert!(overloaded(&g) < opening);
    programs(&mut g);

    options.preset = Start::Empty;
    let mut replay = None;
    let mut settled = 0;
    for year in 1..=12 {
        let annual = g.city.cash;
        for city in std::iter::once(&mut g).chain(&mut replay) {
            invest(city, year, approach);
        }
        if year == 8 {
            report("Mills Link", &g);
            // Save half a tick before collection, with the new service affecting growth.
            let ticks = MONTH as f64 - 0.5;
            g.tick(ticks * STEP / f64::from(g.speed) / crate::game::CLOCK);
            assert_eq!(g.city.tick % MONTH, MONTH - 1);
        }
        if year == 10 {
            report("Automatic stops", &g);
        }
        if matches!(year, 2 | 8) {
            g.save();
            let other = replay.get_or_insert_with(|| Game::new(&options));
            other.restore(false).unwrap();
            compare(&g, other);
            assert_eq!(g.accumulator, other.accumulator);
            other.set_speed(3);
        }
        for month in 1..=12 {
            let closed = year == 2 && month == 1;
            settled += settle(&mut g, closed);
            let Some(other) = &mut replay else { continue };
            settle(other, closed);
            compare(&g, other);
            if closed {
                report("Closed", &g);
                let [a, b] = approach;
                build(&mut g, Road(Avenue), a, b);
                build(other, Road(Avenue), a, b);
                compare(&g, other);
                assert_eq!(
                    g.simulation
                        .network
                        .lines
                        .interrupted(&g.city.transit_lines),
                    0
                );
                assert!(g.simulation.region.borders[EAST].report.units > 0);
                report("Repaired", &g);
                for city in [&mut g, other] {
                    place(city, Power, vec2(2356., 780.));
                    assert_eq!(city.simulation.region.borders[EAST].report.units, 0);
                }
            }
        }
        report(&format!("Year {year}"), &g);
        let (residents, jobs) = match year {
            1..=3 => (75_000, 48_000),
            4..=7 => (85_000, 50_000),
            _ => (100_000, 55_000),
        };
        if year >= 5 {
            assert!(g.simulation.stats.skill >= 0.30, "skills in year {year}");
            assert!(g.simulation.stats.occupied[Zone::Office.index()] >= 1000);
            assert!(
                g.city
                    .lots
                    .iter()
                    .any(|l| l.zone == Zone::Office && l.stage >= 2)
            );
        }
        assert!(g.city.cash > annual, "treasury in year {year}");
        assert!(
            g.simulation.stats.population() >= residents,
            "residents in year {year}"
        );
        assert!(g.simulation.stats.jobs() >= jobs, "jobs in year {year}");
    }
    println!(
        "Operating surplus {settled}, investment {}",
        cash + settled - g.city.cash
    );
    assert_eq!(g.city.tick, start + 144 * MONTH);
    assert!(overloaded(&g) < opening);
}
