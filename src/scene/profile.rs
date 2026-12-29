//! CPU-only comparison for changes to visible scene assembly. Run with
//! cargo test --release --locked -j 2 profile_visible_city -- --ignored --nocapture --test-threads 2
use super::*;
use crate::{
    camera::Camera,
    city::{Brush, Zone},
    district::{Bounds, Style},
    land::{DEFAULT_SEED, HALF},
    play::Start,
};
use std::{
    hash::{DefaultHasher, Hasher},
    hint::black_box,
    time::Instant,
};

fn orbit(theta: f32) -> Camera {
    Camera {
        focus: vec2(-895. + theta.cos() * 185., -200. + theta.sin() * 184.),
        distance: 1080. + 280. * (theta * 1.8).sin(),
        yaw: theta,
        pitch: 0.65,
    }
}

#[test]
#[ignore = "release CPU timing on the two large simulation presets"]
fn profile_visible_city() {
    let land = Land::generate(DEFAULT_SEED);
    for start in [Start::City, Start::Metropolis] {
        let city = start.build(&land).unwrap();
        let mut scene = Scene::grow(&land);
        scene.rebuild(&city, &land);
        println!("{start:?}, {} lots", city.lots.len());
        let mut out = Visible::default();
        let mut measure =
            |label: &str, prepare: &mut dyn FnMut(&mut Scene, usize, f32) -> Camera| {
                const N: usize = 128;
                let mut digest = DefaultHasher::new();
                let mut times = Vec::with_capacity(2 * N);
                // Warm the output vectors and fingerprint every ordered group in a
                // separate sweep so hashing doesn't affect the timed camera path.
                for pass in 0..3 {
                    for i in 0..N {
                        let theta = TAU * i as f32 / N as f32;
                        let camera = prepare(&mut scene, i, theta);
                        let view = camera.view(&land, [2560, 1440]);
                        let now = Instant::now();
                        scene.build(&land, &view, &mut out, crate::overlay::Layer::None);
                        let elapsed = now.elapsed();
                        black_box(&out);
                        if pass == 0 {
                            digest.write_usize(out.chunks());
                            for shape in 0..crate::mesh::SHAPES {
                                let groups = out.active().iter().map(|b| &b.groups[shape]);
                                digest.write_usize(groups.clone().map(Vec::len).sum());
                                for group in groups {
                                    digest.write(bytemuck::cast_slice(group));
                                }
                            }
                        } else {
                            times.push(elapsed.as_nanos());
                        }
                    }
                }
                times.sort_unstable();
                let us = |p: usize| times[times.len() * p / 100] as f64 / 1000.;
                println!(
                    "{label}: p50={:.1} p95={:.1} us {:016x}",
                    us(50),
                    us(95),
                    digest.finish()
                );
            };
        measure("orbit", &mut |_, _, t| orbit(t));
        measure("zoom", &mut |_, _, t| {
            let zoom = 0.5 - 0.5 * t.cos();
            Camera {
                focus: vec2(-640., -288.),
                distance: 48. * (13000_f32 / 48.).powf(zoom),
                pitch: 0.79 + 0.76 * zoom,
                yaw: -1.25 + 1.7 * zoom,
            }
        });
        let mut styled = city.clone();
        let area = styled
            .districts
            .create(Bounds::drag(Vec2::splat(-HALF), Vec2::splat(HALF)))
            .unwrap();
        styled.districts.areas[area].as_mut().unwrap().style = Style::Garden;
        measure("restyle", &mut |scene, i, t| {
            if i == 0 {
                scene.rebuild(&city, &land);
                scene.plan_styles(&styled, &city.districts, orbit(t).focus);
            }
            scene.refresh_styles(&styled, &land, false);
            orbit(t)
        });
        let mut zoned = styled.clone();
        let brush = Brush {
            a: vec2(-1280., -576.),
            b: vec2(-960., -288.),
        };
        zoned.zone(&land, brush, Zone::Commerce, 3).unwrap();
        measure("zone/undo", &mut |scene, i, t| {
            scene.refresh_styles(&styled, &land, true);
            if i % 2 == 0 {
                scene.edit(&zoned, &land, &styled);
            } else {
                scene.edit(&styled, &land, &zoned);
            }
            orbit(t)
        });
    }
}
