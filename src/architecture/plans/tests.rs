use super::*;
use serde_json::{Value, json};

#[test]
fn reject_unbuildable_layouts_before_meshing() {
    let reference = json!({
        "name":"Garden test", "ground":["LEJ","HHS","KGW"], "upper":["BBB","JHS","KBW"],
        "build":{"form":"cape","width":8.4,"roof":"gable","pitch":0.8,
                 "eave":0.46,"attic":"lights","canopy":"gable","projection":0.,
                 "porch":0.5,"modern":"shed","flue":"kitchen"}
    });
    let plan = |v| serde_json::from_value::<Design<Cottage>>(v).unwrap();
    plan(reference.clone()).check().unwrap();
    for (rows, why) in [
        (json!([]), "depth"),
        (json!(["LEJ", "HHS", "G"]), "ragged"),
        (json!(["LEJ", "HHS", "G?W"]), "unknown room"),
        (json!(["LEJ", "HSH", "KGW"]), "stair must align"),
        (json!(["LEJ", "HHS", "KHW"]), "expected one G"),
        (json!(["EEL", "HHS", "KGW"]), "expected one E"),
        (json!(["LEJ", "BWS", "UGB"]), "no public route"),
    ] {
        let mut draft = reference.clone();
        draft["ground"] = rows;
        assert!(plan(draft).check().unwrap_err().contains(why), "{why}");
    }
    let mut unknown = reference;
    unknown["build"]["pich"] = Value::from(1);
    assert!(serde_json::from_value::<Design<Cottage>>(unknown).is_err());
}

#[test]
fn every_elevation_is_a_lossless_outline_of_its_floor() {
    let library = book();
    let verify = |slot: u8, rows: &[String], floor: usize| {
        let offset = 3 * usize::from(slot);
        let [w, d, _, _] = library.elevations[offset];
        let directions = library.elevations[offset + floor];
        for (side, bits) in directions.into_iter().enumerate() {
            for i in 0..if side < 2 { w } else { d } {
                let (x, y) = match side {
                    0 => (i, 0),
                    1 => (i, d - 1),
                    2 => (0, i),
                    _ => (w - 1, i),
                };
                let symbol = ROOMS[((bits >> (i * 4)) & 15) as usize];
                assert_eq!(rows[y as usize].as_bytes()[x as usize], symbol);
            }
        }
    };
    for (slot, lo, hi) in library
        .houses
        .iter()
        .map(|d| (d.sheet, &d.ground, &d.upper))
        .chain(
            library
                .blocks
                .iter()
                .map(|d| (d.sheet, &d.ground, &d.upper)),
        )
    {
        assert_ne!(slot, 0);
        verify(slot, lo, 1);
        verify(slot, hi, 2);
    }
    assert_eq!(std::mem::size_of::<Elevations>(), 3072);
}

#[test]
fn joinery_never_moves_an_opening_and_legacy_drafts_still_fit() {
    let houses: Value = serde_json::from_str(include_str!("houses.json")).unwrap();
    let mut draft = houses[0].clone();
    let street = draft["ground"][0].as_str().unwrap().find('E').unwrap() as u32;
    let garden = draft["ground"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .as_str()
        .unwrap()
        .find('G')
        .unwrap() as u32;
    let compile = |p: &Value| {
        let mut set = houses.clone();
        set[0] = p.clone();
        Book::parse(&set.to_string(), include_str!("buildings.json"))
    };
    for (i, style) in [
        "local",
        "panelled",
        "craftsman",
        "fanlight",
        "plank",
        "modern",
    ]
    .iter()
    .enumerate()
    {
        let rear = ["local", "sliding", "french", "folding"];
        let j = i % rear.len();
        draft["build"]["door"] = json!(style);
        draft["build"]["patio"] = json!(rear[j]);
        let [_, _, face, back] = compile(&draft).unwrap().elevations[3];
        assert_eq!((face & 255, back & 255), (street, garden));
        assert_eq!((face >> 8, back >> 8), (i as u32, j as u32));
    }
    for key in ["door", "patio"] {
        draft["build"].as_object_mut().unwrap().remove(key);
    }
    let [_, _, front, back] = compile(&draft).unwrap().elevations[3];
    assert_eq!((front, back), (street, garden));
    draft["build"]["door"] = json!("window");
    assert!(compile(&draft).is_err());
}

#[test]
fn plot_id_survives_the_mirrored_upper_storey_and_corner_drive() {
    for (left, right, expected) in [(1.3, 0.2, 1.), (0.6, -1.8, -1.)] {
        let site = Site {
            left,
            right,
            ..Default::default()
        };
        assert_eq!(site.drive(0.41), expected);
        for corner in [-1., 1.] {
            assert_eq!(Site { corner, ..site }.drive(0.72), -corner);
        }
    }
    for plan in &book().houses {
        for count in 2..=10 {
            for rear in [false, true] {
                let door = plan.entrance(count, true, rear);
                assert!(door.abs() < count as f32 * 0.5);
                assert!(rear || door > 0.);
            }
        }
        for mirror in [true, false] {
            for upper in [true, false] {
                let mut piece = Piece::new(Shape::Box, Instance::patch(glam::Vec2::ZERO), FAR);
                piece.data.tag = crate::overlay::ROADS - 1;
                piece.mount = plan.mount(mirror, upper);
                let tag = piece.instance(FAR).tag;
                assert_eq!(tag >> 25, 1);
                assert_eq!(tag & 0x1ffff, piece.data.tag);
                assert_eq!((tag >> 17) & 63, u32::from(plan.sheet));
                assert_eq!(tag & (1 << 23) != 0, mirror);
                assert_eq!(tag & (1 << 24) != 0, upper);
                assert_eq!(piece.data.tag, crate::overlay::ROADS - 1);
            }
        }
    }
}

#[test]
fn every_plan_can_be_selected_for_its_intended_use() {
    let site = Site::default();
    let parcel = Parcel {
        pos: vec2(35., 57.),
        front: vec2(35., 33.),
        size: vec2(31., 27.),
        yaw: 0.,
    };
    let mut seen = [false; CAPACITY];
    for trial in 0..120 {
        let lot = Lot::new(parcel, Zone::Housing, 1, trial);
        for design in &book().houses {
            let p = Plan {
                width: design.build.width,
                ..lot.plan()
            };
            let fitted = site.house(design.build.form, p, trial);
            seen[usize::from(fitted.sheet)] = true;
        }
        for design in &book().blocks {
            let zone = match design.build.program {
                Use::Apartments => Zone::Housing,
                Use::Shop => Zone::Commerce,
                Use::Office => Zone::Office,
            };
            let mut building = Lot::new(parcel, zone, 2, trial);
            building.stage = 2;
            let p = Plan {
                width: design.build.width,
                ..building.plan()
            };
            let fitted = site.block(&building, p);
            assert_eq!(fitted.build.program, design.build.program);
            seen[usize::from(fitted.sheet)] = true;
        }
    }
    for (id, name) in book()
        .houses
        .iter()
        .map(|p| (p.sheet, &p.name))
        .chain(book().blocks.iter().map(|p| (p.sheet, &p.name)))
    {
        assert!(seen[usize::from(id)], "{name} never selected");
    }
}
