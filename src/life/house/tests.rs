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
    tx.ready().unwrap();
}
