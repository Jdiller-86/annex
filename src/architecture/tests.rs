use super::*;
use crate::city::ZONES;
use glam::{Vec2, vec2};

#[test]
fn occupied_floor_area_drives_capacity_and_level_of_detail() {
    for zone in ZONES {
        let mut avg = [[0.; 3]; 3];
        for stage in 1..=3 {
            for wealth in 1..=3 {
                for seed in 1..=80 {
                    let size = if zone == Zone::Farm {
                        vec2(70., 67.)
                    } else {
                        vec2(25., 28.)
                    };
                    let mut lot = Lot::new(
                        Parcel {
                            pos: Vec2::ZERO,
                            front: vec2(0., -21.),
                            size,
                            yaw: 0.,
                        },
                        zone,
                        stage,
                        seed,
                    );
                    assert_eq!(lot.capacity(), 0);
                    lot.stage = stage;
                    lot.wealth = wealth;
                    assert!(lot.capacity() > 0);
                    let plan = lot.plan();
                    assert!(
                        plan.width > 5.
                            && plan.depth > 5.
                            && plan.width < size.x
                            && plan.depth < size.y
                    );
                    avg[stage as usize - 1][wealth as usize - 1] += lot.capacity() as f32 / 80.;
                }
            }
        }
        for w in 0..3 {
            assert!(
                avg[0][w] < avg[1][w] && avg[1][w] < avg[2][w],
                "{zone:?} {avg:?}"
            );
        }
        if zone == Zone::Housing {
            assert!(
                avg[0][1] < 7. && (27.0..73.).contains(&avg[1][1]) && avg[2][1] > 130.,
                "{avg:?}"
            );
            assert!(
                avg.iter()
                    .all(|tier| tier[0] > tier[1] && tier[1] > tier[2])
            );
        }
    }
}

#[test]
fn silhouettes_persist_after_removing_small_details() {
    let mut city = crate::city::City::empty(1764);
    crate::scenarios::gallery(&mut city);
    let land = Land::generate(city.seed);
    for lot in &city.lots {
        let mut modules = Vec::new();
        develop(&land, lot, &mut modules);
        let counts = [10., 1200., 2600., 14000.]
            .map(|d| modules.iter().filter(|v| v.max_distance > d).count());
        assert!(counts.windows(2).all(|a| a[0] >= a[1]) && counts[0] > counts[3] && counts[3] >= 2);
        assert!(
            modules
                .iter()
                .any(|p| p.max_distance > 15000. && p.data.scale[1] >= lot.plan().floor_height)
        );
    }
}
