//! Check the positions emitted by the analytic traffic streams.
use super::*;
use crate::camera::Camera;
use glam::vec2;
use std::f32::consts::TAU;

const CENTER: Vec2 = vec2(-640., -288.);

fn bend(land: &Land, angles: [f32; 2], kind: RoadKind) -> Traffic {
    let [u, v] = angles.map(|angle| Vec2::from_angle(angle.to_radians()));
    let mut city = City::empty(land.seed);
    city.roads.build(
        &[[CENTER - u * 150., CENTER], [CENTER, CENTER + v * 150.]],
        kind,
    );
    let cross = (u + v).normalize().perp();
    city.roads
        .build(&[[CENTER, CENTER + cross * 100.]], RoadKind::Street);
    Traffic::new(&city, land, &Simulation::new(&city, land))
}

#[test]
fn bent_approaches_wait_behind_their_own_signal() {
    let land = Land::generate(1764);
    for angles in [[26., 63.], [63., 26.], [0., -43.], [0., 43.], [30., 60.]] {
        let traffic = bend(&land, angles, RoadKind::Avenue);
        let line = &traffic.lines[0];
        assert_eq!(line.segments.len(), 2);
        for lane in &line.lanes {
            let end = usize::from(lane.offset > 0.);
            let arm = &line.segments[1 - end];
            let next = &line.segments[end];
            // Use the physical signal orientation from construction.rs.
            // At a diagonal bend the opposite lens may have a different colour.
            let green = if arm.u.y.abs() > arm.u.x.abs() {
                10.
            } else {
                0.
            };
            let sample = |clock| arm.band.travel(lane, 0, 0, clock).unwrap();
            let (stop, key, _) = sample(green);
            assert!((sample(green - 0.1).0 - stop).abs() < 0.001);
            let (p, _) = arm.lane(stop - arm.base, lane.track(key));
            let distance = (p - CENTER).dot(-arm.u * lane.offset.signum());
            // The marking ends 4.77 m past the junction trim. Allow
            // for a 5.55 m van including its crowned front panel.
            assert!(
                distance > arm.band.gates[end].clearance + 4.77 + 2.81,
                "{angles:?} {p:?}"
            );
            let crossing = green + lane.slots[0][0];
            let (a, before, _) = sample(crossing - 0.001);
            let (b, after, _) = next.band.travel(lane, 0, 0, crossing + 0.001).unwrap();
            assert_eq!(key, before);
            assert_eq!(before, after);
            assert!((a - b).abs() < 0.04);
        }
    }
}

#[test]
fn opposing_buses_fit_around_a_tight_street_bend() {
    let land = Land::generate(1764);
    let traffic = bend(&land, [45., 0.], RoadKind::Street);
    let line = &traffic.lines[0];
    let corner = line.segments[1].base;
    // Check all relative arrival times, with both buses biased towards
    // the middle of the road. Include both mirrors and bumper overhang.
    let passes = |lane: &Lane, key| {
        (-40..=40)
            .map(|i| {
                let segment = &line.segments[usize::from(i >= 0)];
                let d = corner - segment.base + i as f32 * 0.25;
                let (p, u) = segment.lane(d, lane.track(key));
                Instance::new(
                    world(p, 0.),
                    Shape::coach_extent(line.kind) * vec3(1.132, 1., 1.012),
                    u.to_angle() + FRAC_PI_2 * lane.offset.signum(),
                    14.1,
                    glam::Vec3::ONE,
                    0.,
                )
            })
            .collect::<Vec<_>>()
    };
    let incoming = passes(&line.lanes[0], 0);
    let outgoing = passes(&line.lanes[1], u32::MAX);
    for a in &incoming {
        for b in &outgoing {
            assert!(signal_tests::disjoint(a, b), "{a:?} {b:?}");
        }
    }
}

#[test]
fn unsignalled_loop_keeps_vehicle_keys_and_spacing_across_the_join() {
    let land = Land::generate(1764);
    let view = Camera {
        focus: CENTER,
        distance: 148.,
        pitch: 1.56,
        yaw: 0.,
    }
    .view(&land, [1600, 900]);
    let mut city = City::empty(land.seed);
    // The perimeter leaves a 2.68 m remainder at the default slot pitch.
    let point = |i: usize| CENTER + Vec2::from_angle((i % 12) as f32 * TAU / 12.) * 41.;
    let spans: Vec<_> = (0..12).map(|i| [point(i), point(i + 1)]).collect();
    city.roads.build(&spans, RoadKind::Avenue);
    let mut traffic = Traffic::new(&city, &land, &Simulation::new(&city, &land));
    assert_eq!(traffic.lines.len(), 1);
    traffic.lines[0].flow = 1.32;
    let mut batch = Batches::default();
    let mut fleet = Vec::new();
    for step in 0..=100 {
        traffic.lines[0].advance = step as f32 * traffic.lines[0].length / 100.;
        batch.clear();
        traffic.draw(&view, &mut batch);
        let cars: Vec<_> = Shape::VEHICLES
            .iter()
            .flat_map(|&s| &batch.groups[s as usize])
            .collect();
        let mut sizes: Vec<_> = cars.iter().map(|car| car.scale.map(f32::to_bits)).collect();
        sizes.sort_unstable();
        if step == 0 {
            assert!(cars.len() > 50);
            fleet = sizes;
        } else {
            assert_eq!(fleet, sizes);
        }
        for (i, a) in cars.iter().enumerate() {
            for b in &cars[i + 1..] {
                assert!(signal_tests::disjoint(a, b), "step {step} {a:?} {b:?}");
            }
        }
    }
}
