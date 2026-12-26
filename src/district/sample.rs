//! Opt-in, buildable demo. Start from a normal populated map and paint
//! the same rectangles a player can drag on the Districts panel.
use super::*;
use crate::city::City;

pub fn apply(city: &mut City) {
    let plans = [
        (
            "Old Market",
            [-640, -576, 0, 0],
            Policies {
                low_rise: true,
                ..Default::default()
            },
        ),
        (
            "Foundry Hill",
            [-1280, -576, -640, 0],
            Policies {
                clean_air: true,
                reuse: true,
                ..Default::default()
            },
        ),
        (
            "Northbank",
            [-1280, -1152, 0, -576],
            Policies {
                grants: true,
                ..Default::default()
            },
        ),
        (
            "Linden Park",
            [-1280, 0, 0, 576],
            Policies {
                grants: true,
                low_rise: true,
                ..Default::default()
            },
        ),
        (
            "The Orchards",
            [-1920, -1152, -1280, 576],
            Policies {
                reuse: true,
                ..Default::default()
            },
        ),
        (
            "Canal End",
            [-1920, 576, 0, 1152],
            Policies {
                clean_air: true,
                ..Default::default()
            },
        ),
    ];
    for (name, [x0, y0, x1, y1], rules) in plans {
        let a = vec2(x0 as f32, y0 as f32);
        let b = vec2(x1 as f32, y1 as f32);
        let bounds = Bounds::drag(a, b - 1.);
        if !city
            .lots
            .iter()
            .any(|lot| lot.parcel.pos.cmpge(a).all() && lot.parcel.pos.cmplt(b).all())
        {
            continue;
        }
        let id = city.districts.create(bounds).expect("demo district budget");
        city.districts.areas[id] = Some(Area {
            name: name.into(),
            rules,
            style: match id {
                0 | 1 => Style::Heritage,
                2 | 5 => Style::Contemporary,
                _ => Style::Garden,
            },
        });
    }
    debug_assert!(city.districts.valid());
}
