use super::*;
use crate::play::Start;

#[test]
fn drives_steps_and_public_walks_meet_both_edges_of_the_actual_road() {
    let land = Land::generate(1764);
    let mut scene = Scene::grow(&land);
    let mut cross = 0;
    let mut angled = 0;
    let mut total = 0;
    let mut steps = 0;
    let mut cars = 0;
    let mut joins = 0;
    let mut worst = 0f32;
    let mut absent = 0;
    let mut shortest = f32::MAX;
    let mut steepest = 0f32;
    for start in [Start::Town, Start::Alder, Start::Valley, Start::Metropolis] {
        let city = start.build(&land).unwrap();
        scene.rebuild(&city, &land);
        for (id, chunk) in scene.chunks.iter().enumerate() {
            for piece in &chunk.buildings {
                let d = piece.data;
                if piece.mount == Mount::Plot {
                    continue;
                }
                let [width, height, depth, k] = d.scale;
                if k == 14.005 {
                    assert!(!piece.draped() && (0.0..16777216.).contains(&d.color[3]));
                    cars += 1;
                }
                if k == 11.1 {
                    absent += 1;
                    continue;
                }
                if !matches!(k, JOIN | DRIVE | TREAD) {
                    continue;
                }
                let [x, y, z, yaw] = d.origin;
                let u = Vec2::from_angle(yaw);
                let face = vec2(x, z) - u.perp() * (depth * 0.5);
                assert!(width > 0. && depth > 0.);
                assert!(d.color.iter().all(|&h| h > 0. && h <= height + 0.001));
                assert!(!piece.draped() && piece.shape == Shape::Box);
                if k == TREAD {
                    shortest = shortest.min(depth);
                    steps += 1;
                }
                let intersects = |point| {
                    chunk
                        .kerbs
                        .iter()
                        .filter_map(|s| s.height(point, u))
                        .reduce(f32::max)
                };
                let street = intersects(face);
                if street.is_none() && width > 0.55 {
                    assert_eq!(k, TREAD, "missing pavement at {face}");
                    // Inner tread. There is no street under this step.
                    continue;
                }
                let mut gap = 0f32;
                for step in 0..=8 {
                    let t = step as f32 / 8.;
                    let at = face + u * ((t - 0.5) * width);
                    let Some(deck) = intersects(at) else {
                        // A narrow triangular return on the outside of a
                        // curve joins two separate edges. Check both ends.
                        assert!(width < 0.55 && step != 0 && step != 8 && street.is_none());
                        continue;
                    };
                    let measured = y + d.color[0] + (d.color[1] - d.color[0]) * t;
                    gap = gap.max((measured - deck).abs());
                }
                worst = worst.max(gap);
                if k == DRIVE {
                    let rise = (d.color[0] + d.color[1] - d.color[2] - d.color[3]) * 0.5;
                    steepest = steepest.max(rise.abs() / depth);
                }
                joins += i32::from(width < 0.9);
                cross += i32::from(chunk_index(face) != id);
                angled += i32::from((yaw * 2.).sin().abs() > 0.15);
                total += 1;
            }
        }
    }
    eprintln!(
        "{total} panels, {absent} unfitted, {cross} across chunks, {angled} angled, {joins} breaks, {steps} treads, {cars} cars, peak gap {worst:.5}m, shortest tread {shortest:.3}m, steepest drive {steepest}"
    );
    assert_eq!(absent, 0);
    assert!(
        total > 18000 && cross > 1200 && angled > 3700 && joins > 20 && steps > 1000 && cars > 50
    );
    assert!(worst < 0.01, "{worst} m");
    assert!(shortest > 0.294 && steepest.is_finite());
}
