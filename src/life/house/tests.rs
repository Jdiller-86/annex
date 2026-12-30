use super::*;
use crate::{
    architecture,
    city::{Parcel, Zone},
    land::{DEFAULT_SEED, Land},
    life::catalogue::{Product::*, SHOP},
};
fn sample(land: &Land, seed: u32, w: f32, d: f32, stage: u8) -> (Lot, Vec<crate::mesh::Piece>) {
    let pos = vec2(-500., -320.);
    let mut lot = Lot::new(
        Parcel {
            pos,
            front: pos - Vec2::Y * d * 0.5,
            size: vec2(w, d),
            yaw: 0.,
        },
        Zone::Housing,
        stage,
        seed,
    );
    lot.stage = stage;
    lot.wealth = 1 + (seed % 3) as u8;
    lot.age = 100;
    lot.occupied = lot.capacity();
    let mut parts = vec![];
    architecture::develop(land, &lot, &mut parts);
    (lot, parts)
}
#[test]
fn every_entry_has_a_working_plan() {
    let land = Land::generate(DEFAULT_SEED);
    let mut examples = 0;
    let mut min_items = 200;
    let mut min_area = 2000;
    let mut bad = Vec::new();
    for (w, d, k) in [
        (11.9, 19., 1),
        (14., 23., 1),
        (16., 28., 1),
        (20., 31., 1),
        (25., 32., 1),
        (22., 27., 2),
        (25., 30., 3),
    ] {
        for seed in 1..=20 {
            let (lot, parts) = sample(&land, seed, w, d, k);
            for unit in [0, Address::units(&lot) - 1]
                .into_iter()
                .take(if k == 1 { 1 } else { 2 })
            {
                let a = Address::of(&lot, unit);
                match House::generate(&lot, a, &land, &parts, a.residents(&lot)) {
                    Ok(h) => {
                        let nav = Routes::new(&h);
                        nav.inspect(&h).unwrap();
                        nav.essentials(&h).unwrap();
                        for i in &h.items {
                            if let Some(&first) = nav.near(i.id).first() {
                                assert!(nav.path(h.front(), &[first]).is_some());
                            }
                        }
                        min_items = min_items.min(h.items.len());
                        min_area = min_area.min(h.area());
                        examples += 1;
                    }
                    Err(e) => bad.push((w, d, k, seed, unit, e)),
                }
            }
        }
    }
    println!(
        "Generated {examples} residences. Smallest {min_area}m², fewest items {min_items}; {} products in store",
        SHOP.len()
    );
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn construction_is_reversible_and_storage_preserves_condition() {
    let land = Land::generate(DEFAULT_SEED);
    let (lot, parts) = sample(&land, 4, 22., 32., 1);
    let mut h = House::generate(&lot, Address::of(&lot, 0), &land, &parts, 3).unwrap();
    h.items[0].condition = 68;
    let mut tx = Transaction::start(&h);
    let id = h.items[0].id;
    tx.apply(Change::Store(id), 50).unwrap();
    assert_eq!(tx.plan.item(id).unwrap().at, None);
    assert!(tx.ready().is_err());
    tx.undo();
    assert_eq!(tx.plan, h);
    tx.redo();
    let original = h.items[0];
    tx.apply(Change::Move(id, original.at.unwrap(), original.turn), 50)
        .unwrap();
    assert_eq!(tx.plan.item(id).unwrap().condition, 68);
    tx.ready().unwrap();
    let blocked = Item::new(0, Icebox, h.front(), 0, 4);
    assert!(tx.apply(Change::Buy(blocked), 1_000_000).is_err());
    assert_eq!(tx.cost, 0);
    let n = tx.plan.levels.len();
    tx.apply(Change::NewLevel, 1_000_000).unwrap();
    assert_eq!(tx.plan.levels.len(), n + 1);
    assert!(tx.ready().is_err());
    tx.undo();
    assert_eq!(tx.plan, h);
    assert!(tx.apply(Change::Siding(10), 55).is_err());
    assert_eq!(tx.plan, h);
    tx.apply(Change::Siding(10), 2000).unwrap();
    tx.apply(Change::Roof(Roof::Hip, 3), 2000).unwrap();
    assert!(tx.plan.altered);
    assert_eq!(tx.cost, 575);
    let trial = tx.sample(Change::Roof(Roof::Gable, 9)).unwrap();
    assert_eq!(trial.roof, Roof::Gable);
    assert_eq!(tx.plan.roof, Roof::Hip);
    tx.apply(Change::Roof(Roof::Gable, 9), 575).unwrap();
    tx.apply(Change::Siding(8), 575).unwrap();
    assert_eq!(tx.cost, 575);
    tx.apply(Change::Siding(h.siding), 575).unwrap();
    assert_eq!(tx.cost, 360);
    tx.apply(Change::Roof(h.roof, h.roof_finish), 575).unwrap();
    assert_eq!(tx.cost, 0);
    assert_eq!(tx.plan, h);
    tx.undo();
    assert_eq!(tx.cost, 360);
    tx.redo();
    assert_eq!(tx.cost, 0);
    tx.ready().unwrap();
}

#[test]
fn a_door_separates_wall_finishes_and_room_flooring() {
    let land = Land::generate(DEFAULT_SEED);
    let (lot, parts) = sample(&land, 4, 22., 32., 1);
    let h = House::generate(&lot, Address::of(&lot, 0), &land, &parts, 3).unwrap();
    let rooms = h.rooms(0);
    let bath = rooms.iter().find(|r| r.name() == "Bath").unwrap();
    let tile = bath.tiles[0];
    assert!(bath.tiles.len() >= 3);
    assert!(
        bath.boundary
            .iter()
            .any(|&(i, _)| h.levels[0].walls[i].face.walk())
    );
    let &(i, side) = bath
        .boundary
        .iter()
        .find(|&&(i, _)| {
            let wall = h.levels[0].walls[i];
            !h.outer(0, wall.edge) && !wall.face.walk()
        })
        .unwrap();
    let w = h.levels[0].walls[i];
    let point = |s: bool| {
        let [x, z] = w.edge.tiles()[usize::from(s)];
        vec2(x as f32 + 0.5, z as f32 + 0.5)
    };
    let other = w.color_at(point(!side));
    let mut tx = Transaction::start(&h);
    assert!(tx.apply(Change::PaperRoom(0, tile, 27), 6).is_err());
    assert_eq!(tx.plan, h);
    let paper = tx.apply(Change::PaperRoom(0, tile, 27), 5000).unwrap();
    assert_eq!(paper, 7 * bath.boundary.len() as i64);
    assert_eq!(tx.plan.levels[0].walls[i].color_at(point(side)), 27);
    assert_eq!(tx.plan.levels[0].walls[i].color_at(point(!side)), other);
    assert_eq!(tx.apply(Change::PaperRoom(0, tile, 27), 5000), Ok(0));
    assert_eq!(
        tx.apply(Change::FloorRoom(0, tile, 9), 5000),
        Ok(15 * bath.tiles.len() as i64)
    );
    for r in &rooms {
        for &t in &r.tiles {
            assert_eq!(
                tx.plan.tile(0, t),
                if bath.tiles.contains(&t) {
                    9
                } else {
                    h.tile(0, t)
                }
            );
        }
    }
    tx.ready().unwrap();
    let updated = serde_json::from_slice::<House>(&serde_json::to_vec(&tx.plan).unwrap()).unwrap();
    assert_eq!(updated, tx.plan);
    tx.undo();
    assert_eq!(tx.cost, paper);
    tx.undo();
    assert_eq!(tx.plan, h);
    tx.redo();
    tx.redo();
    assert_eq!(tx.plan, updated);
    let before = tx.cost;
    assert!(tx.apply(Change::FloorRoom(0, [-1, -1], 2), 5000).is_err());
    assert_eq!(tx.cost, before);
}

#[test]
fn custom_finishes_survive_storage_and_bill_only_the_final_choice() {
    use crate::life::style::{Coat, Look, Stuff};
    let land = Land::generate(DEFAULT_SEED);
    let (lot, parts) = sample(&land, 4, 22., 32., 1);
    let h = House::generate(&lot, Address::of(&lot, 0), &land, &parts, 3).unwrap();
    let it = h.items[0];
    let id = it.id;
    let bytes = serde_json::to_string(&h).unwrap();
    assert!(!bytes.contains("\"look\""));
    let mut tx = Transaction::start(&serde_json::from_str(&bytes).unwrap());
    let mut look = Look::default();
    for (index, stuff) in [Stuff::Linen, Stuff::Timber, Stuff::Chrome, Stuff::Terrazzo]
        .into_iter()
        .enumerate()
    {
        look.0[index] = Some(Coat {
            rgb: [20, 53, 117],
            stuff,
        });
    }
    let change = Change::Refinish(id, 1, look);
    let fee = (it.product.spec().price / 12).clamp(4, 65);
    assert_eq!(tx.finish_price(id, 1, look), fee);
    assert!(tx.apply(change, fee - 1).is_err());
    assert_eq!(tx.plan, h);
    assert_eq!(tx.apply(change, fee), Ok(fee));
    for i in 0..64 {
        assert_eq!(tx.apply(Change::Refinish(id, i % 10, look), fee), Ok(0));
    }
    assert_eq!(tx.cost, fee);
    tx.apply(Change::Store(id), fee).unwrap();
    tx.apply(Change::Move(id, it.at.unwrap(), it.turn), fee)
        .unwrap();
    tx.ready().unwrap();
    let roundtrip: House = serde_json::from_slice(&serde_json::to_vec(&tx.plan).unwrap()).unwrap();
    assert_eq!(roundtrip.item(id).unwrap().look, look);
    assert_eq!(
        tx.apply(Change::Refinish(id, it.finish, it.look), 0),
        Ok(-fee)
    );
    assert_eq!(tx.plan, h);
    tx.undo();
    assert_eq!(tx.plan, roundtrip);
    tx.redo();
    assert_eq!(tx.cost, 0);
    tx.apply(change, fee).unwrap();
    assert_eq!(tx.apply(Change::Sell(id), 0), Ok(-fee - it.sale()));
    assert_eq!(tx.cost, -it.sale());
    let new_id = tx.plan.next;
    tx.apply(Change::Buy(it), 1000000).unwrap();
    assert_eq!(tx.apply(Change::Refinish(new_id, 0, look), 1000000), Ok(0));
}

#[test]
fn family_homes_offer_private_sleeping_space_and_a_clear_landing() {
    let land = Land::generate(DEFAULT_SEED);
    let (
        mut upper,
        mut walk_through,
        mut berths,
        mut separate,
        mut night_bath,
        mut flats,
        mut flat_beds,
    ) = (0, 0, 0, 0, 0, 0, 0);
    for (w, d, k) in [
        (14., 23., 1),
        (17., 26., 1),
        (20., 31., 1),
        (25., 32., 1),
        (22., 27., 2),
        (25., 30., 3),
    ] {
        for seed in 1..=12 {
            let (lot, parts) = sample(&land, seed, w, d, k);
            let a = Address::of(&lot, 0);
            let house = House::generate(&lot, a, &land, &parts, 4).unwrap();
            let nav = Routes::new(&house);
            nav.inspect(&house).unwrap();
            let mut rooms = 0;
            let couple = a.starting_family(&lot, 4).0;
            let mut paired = false;
            let mut beds = 0;
            for item in house.items.iter().filter(|i| i.form().bed()) {
                assert!(!nav.near(item.id).is_empty());
                beds += 1;
                if item.form() == Form::Bunk {
                    beds += 1;
                } else if !paired && couple && crate::life::action::slots(*item) > 1 {
                    beds += 1;
                    paired = true;
                }
            }
            assert!(beds >= 4, "missing a bed at {w}x{d} / {seed}");
            for n in 0..house.levels.len() {
                let spaces = house.rooms(n as u8);
                for room in &spaces {
                    if room.beds > 0 {
                        rooms += 1;
                        if n > 0 && room.tiles.contains(&house.levels[0].stairs[0].tile(3)) {
                            walk_through += 1;
                        }
                    }
                }
                if n > 0 && spaces.iter().any(|r| r.name() == "Bath") {
                    night_bath += 1;
                }
            }
            if beds >= 4 {
                berths += 1;
            }
            if house.levels.len() > 1 {
                upper += 1;
                if rooms >= 3 {
                    separate += 1;
                }
            } else {
                flats += 1;
                if rooms >= 2 {
                    flat_beds += 1;
                }
            }
        }
    }
    eprintln!(
        "Bed audit: upper={upper} separate={separate} through={walk_through} four_sleepers={berths} second_bath={night_bath} smaller={flats} split={flat_beds}"
    );
    assert_eq!(berths, 72);
    assert_eq!(walk_through, 0);
    assert_eq!(upper, separate);
    assert_eq!(upper, night_bath);
    assert!(upper >= 20 && flats >= 30);
    assert_eq!(flats, flat_beds);
}

#[test]
fn working_space_rotates_and_protects_items_on_both_sides_of_an_edit() {
    use crate::life::{replay::buy, tests::town};
    for product in [Makers, Stitch, Paint, Crayon] {
        for turn in 0..4 {
            let item = Item::new(1, product, Spot::new(11, 15, 0), turn, 0);
            let [dx, dz] = direction(turn);
            let cells = item.work_cells().collect::<Vec<_>>();
            assert!(!cells.is_empty());
            for cell in cells {
                assert!(item.covers(cell.plus(-dx, -dz)) && !item.covers(cell));
            }
        }
    }
    let mut game = town();
    let id = buy(&mut game, Stitch, 0);
    let mut h = game.life.family().unwrap().house.clone();
    let it = *h.item(id).unwrap();
    let at = it.work_cells().next().unwrap();
    let blocker = Item::new(h.next, Violin, at, 1, 0);
    let mut tx = Transaction::start(&h);
    let reason = it.work_space().unwrap();
    assert_eq!(tx.quote(Change::Buy(blocker), 5000), Err(reason));
    assert_eq!(tx.apply(Change::Buy(blocker), 5000), Err(reason));
    assert!(!tx.changed() && tx.cost == 0);
    // This exact arrangement was legal in early builds. Owners can still
    // redecorate, or repair the layout by putting the obstacle into storage.
    h.next += 1;
    h.items.push(blocker);
    h.check().unwrap();
    let mut tx = Transaction::start(&h);
    tx.apply(Change::Roof(Roof::Flat, 7), 5000).unwrap();
    tx.ready().unwrap();
    tx.apply(Change::Store(blocker.id), 5000).unwrap();
    let nav = tx.ready().unwrap();
    assert!(!nav.near(id).is_empty());
    let mut safe = Transaction::start(&tx.plan);
    assert_eq!(
        safe.apply(Change::Move(blocker.id, at, 1), 5000),
        Err(reason)
    );
    // The reverse sequence, buying the machine after the obstacle,
    // must flag exactly the same clearance.
    h.items.retain(|i| i.id != id);
    let mut reverse = Transaction::start(&h);
    assert_eq!(reverse.apply(Change::Buy(it), 5000), Err(reason));
}
