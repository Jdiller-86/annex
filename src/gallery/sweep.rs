//! A round trip through each fade. Probe actual lot geometry, not the
//! centre of its chunk, which can be several lots away.
use super::*;
use crate::{
    city::Zone,
    mesh::{Piece, Shape},
    overlay::LOTS,
};
use glam::Vec2;
use serde::Serialize;

// Steps are small enough to exercise both reuse and refresh of the renderer's
// visibility list. Include a run-in and run-out on both sides of the fade.
const INTERVALS: i32 = 24;
const HISTORY: usize = 4;
const JITTER_PERIOD: i32 = 8; // Finish::prepare
const TRIPTYCH: &[i32] = &[0, INTERVALS / 2, INTERVALS];
const SPIKE_FACTOR: f32 = 2.5;
const MEAN_LIMIT: [f32; 2] = [6., 16.];
const CHANGED_LIMIT: [f32; 2] = [3., 12.];
// A 3x3 detail can be a whole rooftop on the smallest (8x8) tile.
const TILE_LIMIT: [f32; 2] = [10., 50.];
const RETURN_MEAN: f64 = 12.;
const RETURN_CHANGED: f64 = 8.;

pub(super) fn metrics() -> Value {
    json!({
        "moving": "Mean largest absolute RGB channel delta per pixel (0-255). Residual uses bidirectional 3x3 matching after zoom compensation.",
        "patch_width_tiles":4, "tile_stride":0.5, "jitter_period_frames":JITTER_PERIOD,
        "severity": "Largest residual statistic divided by its limit. Fail above one or on an unchanged patch.",
        "limit": "Recent median times spike_factor, clamped to [floor, cap]. Use cap during run-in.",
        "history_pairs":HISTORY, "spike_factor":SPIKE_FACTOR,
        "residual_mean":MEAN_LIMIT, "over_32_pct":CHANGED_LIMIT, "worst_tile_over_32_pct":TILE_LIMIT,
        "matched_views": "Direct RGB comparison at identical camera and jitter phase on return.",
        "return_mean_abs_error_limit":RETURN_MEAN, "return_pixels_over_32_pct_limit":RETURN_CHANGED,
    })
}

struct Target {
    scene: &'static str,
    point: Vec3,
    band: [f32; 2],
    padding: i32,
    width: f32,
    captures: &'static [i32],
}

struct Sample {
    pixels: Vec<u8>,
    center: Vec2,
    depth: f32,
    distance: f32,
    instances: usize,
}

impl Sample {
    // Retain just this neighbourhood for comparisons at identical poses on
    // the way back. The full readback can be dropped after the next frame.
    fn crop(&self, stride: u32, tile: usize) -> Vec<u8> {
        let side = 4 * tile;
        let center = (self.center + 0.5).as_uvec2();
        let left = center.x as usize - side / 2;
        let top = center.y as usize - side / 2;
        let mut pixels = Vec::with_capacity(side * side * 4);
        for y in top..top + side {
            let start = (y * stride as usize + left) * 4;
            pixels.extend_from_slice(&self.pixels[start..start + 4 * side]);
        }
        pixels
    }
}

#[derive(Clone, Copy, Default, Serialize)]
struct Change {
    raw_mean: f32,
    residual_mean: f32,
    over_32_pct: f32,
    worst_tile_over_32_pct: f32,
}

fn rgb_delta(a: [u8; 4], b: [u8; 4]) -> u8 {
    a[0].abs_diff(b[0])
        .max(a[1].abs_diff(b[1]))
        .max(a[2].abs_diff(b[2]))
}

fn closest(pixel: [u8; 4], image: &[[u8; 4]], at: usize, stride: usize) -> u8 {
    let mut best = u8::MAX;
    for row in [at - stride, at, at + stride] {
        for &q in &image[row - 1..=row + 1] {
            best = best.min(rgb_delta(pixel, q));
        }
    }
    best
}

/// Compare a local patch around the projected detail. With fixed yaw
/// and pitch, points on its camera-facing plane scale by inverse clip W.
/// Search one pixel either side for TAA jitter, rounding and small parallax.
/// Check both ways so a disappearing feature cannot match its background.
fn compare(a: &Sample, b: &Sample, size: [u32; 2], tile: usize) -> Change {
    let [w, h] = size.map(|n| n as usize);
    let side = tile * 4;
    let scale = a.depth / b.depth;
    let radius = side as f32 * 0.5;
    let margin = Vec2::splat((radius + 0.5) * scale.max(scale.recip()) + 2.);
    for frame in [a, b] {
        assert!(
            frame.center.cmpge(margin).all()
                && (frame.center + margin)
                    .cmplt(Vec2::new(w as f32, h as f32))
                    .all(),
            "gallery probe left the viewport"
        );
    }
    let index = |v: Vec2| {
        let p = v.round().as_uvec2();
        p.y as usize * w + p.x as usize
    };
    let p = a.pixels.as_chunks::<4>().0;
    let q = b.pixels.as_chunks::<4>().0;
    let origin_a = a.center.round() - radius;
    let origin_b = b.center.round() - radius;
    let mut raw = 0u32;
    let mut residual = 0u32;
    let mut changed = [[0u32; 8]; 8];
    for y in 0..side {
        for x in 0..side {
            // Start at a real pixel in each view and round only its
            // destination. Rounding two projections of a half-pixel
            // sample in opposite directions can invent a pixel of motion.
            let offset = Vec2::new(x as f32, y as f32);
            let u = origin_a + offset;
            let v = origin_b + offset;
            let i = index(u);
            let j = index(v);
            let in_b = index(b.center + (u - a.center) * scale);
            let in_a = index(a.center + (v - b.center) / scale);
            raw += u32::from(rgb_delta(p[i], q[i]));
            let error = closest(p[i], q, in_b, w).max(closest(q[j], p, in_a, w));
            residual += u32::from(error);
            changed[2 * y / tile][2 * x / tile] += u32::from(error > 32);
        }
    }
    // Half-tile strides include a window centred on the target. Otherwise
    // an abrupt change there would be divided among four separate tiles.
    let mut worst = 0;
    for rows in changed.windows(2) {
        for x in 0..7 {
            let hits = rows[0][x] + rows[0][x + 1] + rows[1][x] + rows[1][x + 1];
            worst = worst.max(hits);
        }
    }
    let count = (side * side) as f32;
    Change {
        raw_mean: raw as f32 / count,
        residual_mean: residual as f32 / count,
        over_32_pct: changed.iter().flatten().sum::<u32>() as f32 * 100. / count,
        worst_tile_over_32_pct: worst as f32 * 100. / (tile * tile) as f32,
    }
}

fn summarize(samples: &[Change], statistic: fn(&[f32]) -> f32) -> Change {
    let reduce = |field: fn(&Change) -> f32| {
        let mut values: Vec<_> = samples.iter().map(field).collect();
        values.sort_unstable_by(f32::total_cmp);
        statistic(&values)
    };
    Change {
        raw_mean: reduce(|s| s.raw_mean),
        residual_mean: reduce(|s| s.residual_mean),
        over_32_pct: reduce(|s| s.over_32_pct),
        worst_tile_over_32_pct: reduce(|s| s.worst_tile_over_32_pct),
    }
}

fn median(samples: &[Change]) -> Change {
    summarize(samples, |v| (v[(v.len() - 1) / 2] + v[v.len() / 2]) * 0.5)
}

impl Change {
    /// A jump must clear both the noise floor and 2.5x the recent median.
    /// Hard caps also catch sustained instability and apply during run-in.
    fn severity(self, prior: &[Change]) -> f32 {
        let recent = prior
            .len()
            .checked_sub(HISTORY)
            .map(|i| median(&prior[i..]));
        let limit = |field: fn(Change) -> f32, [floor, cap]: [f32; 2]| {
            recent.map_or(cap, |m| (SPIKE_FACTOR * field(m)).clamp(floor, cap))
        };
        (self.residual_mean / limit(|s| s.residual_mean, MEAN_LIMIT))
            .max(self.over_32_pct / limit(|s| s.over_32_pct, CHANGED_LIMIT))
            .max(self.worst_tile_over_32_pct / limit(|s| s.worst_tile_over_32_pct, TILE_LIMIT))
    }
}

impl Gallery {
    pub(super) fn sweeps(&mut self) -> (Vec<Value>, usize) {
        let mut reports = Vec::new();
        let mut failures = 0;
        for (z, (zone, focus)) in ZONES.into_iter().zip(GALLERY_CENTERS).enumerate() {
            let parts: Vec<_> = self
                .game
                .scene
                .chunks
                .iter()
                .flat_map(|c| &c.buildings)
                .filter_map(|p| {
                    let id = p.data.tag.checked_sub(LOTS)? as usize;
                    (self.game.city.lots.get(id)?.zone == zone).then_some(p)
                })
                .collect();
            // Prefer broad surfaces near this zone's centre. Heights and
            // offsets come from the same tagged pieces the renderer receives.
            let mut targets = Vec::new();
            let housing = (zone == Zone::Housing)
                .then_some([architecture::HOUSE_ROOF, architecture::JOINERY])
                .into_iter()
                .flatten();
            for (i, end) in DETAIL_RANGES.into_iter().chain(housing).enumerate() {
                let piece = parts
                    .iter()
                    .filter(|p| {
                        p.max_distance == end && !matches!(p.shape, Shape::Crown | Shape::Pine)
                    })
                    .max_by(|a, b| {
                        let score = |p: &Piece| {
                            let [w, h, d, _] = p.data.scale;
                            let pos = Vec3::from_slice(&p.data.origin).xz();
                            (w * d + h * w.max(d)) / (1600. + pos.distance_squared(focus))
                        };
                        score(a).total_cmp(&score(b))
                    })
                    .unwrap_or_else(|| panic!("no {} detail at {end} m", zone.name()));
                let end = end * crate::camera::Lens::detail_scale(self.gpu.size[1]);
                targets.push(Target {
                    scene: zone.name(),
                    point: Vec3::from_slice(&piece.data.origin)
                        + Vec3::Y * piece.data.scale[1] * 0.5,
                    band: [0.75 * end, end],
                    padding: 4,
                    width: 72.,
                    captures: if i != z {
                        &[]
                    } else if i == 0 {
                        TRIPTYCH
                    } else {
                        &[INTERVALS / 2]
                    },
                });
            }
            if zone == Zone::Housing {
                let tree = parts
                    .iter()
                    .filter(|p| matches!(p.shape, Shape::Crown | Shape::Pine))
                    .max_by(|a, b| a.data.scale[1].total_cmp(&b.data.scale[1]))
                    .expect("residential gallery tree")
                    .data;
                let height = tree.scale[1];
                // Complementary detail/crown transition in object_fragment.
                let limit = (height * 23.).clamp(40., 380.) * (0.91 + 0.18 * tree.color[3]);
                targets.push(Target {
                    scene: "Tree",
                    point: Vec3::from_slice(&tree.origin) + Vec3::Y * height * 0.65,
                    band: [0.79 * limit, 1.03 * limit],
                    // Extend through Batches::tree's padded CPU cutoffs too.
                    padding: 20,
                    width: height * 2.,
                    captures: TRIPTYCH,
                });
            }
            for target in targets {
                let (report, failed) = self.sweep(target);
                failures += usize::from(failed);
                reports.push(report);
            }
        }
        (reports, failures)
    }

    fn sample(&mut self, point: Vec3, distance: f32, start: bool) -> Sample {
        let cam = self.camera_at(point, distance);
        let view = cam.scene_view(&self.game, self.gpu.size);
        let clip = view.vp * point.extend(1.);
        let [w, h] = self.gpu.size.map(|n| n as f32);
        let center = (Vec2::new(clip.x, -clip.y) / clip.w + 1.) * Vec2::new(w, h) * 0.5 - 0.5;
        let pixels = if start {
            self.render(cam)
        } else {
            self.draw(cam, 1)
        };
        Sample {
            pixels,
            center,
            depth: clip.w,
            distance: view.lens.distance(point),
            instances: self.game.counts.instances,
        }
    }

    fn sweep(&mut self, target: Target) -> (Value, bool) {
        let Target {
            scene,
            point,
            band: [near, far],
            padding,
            width,
            captures,
        } = target;
        let step = (far - near) / INTERVALS as f32;
        let distance = |i: i32| near + i as f32 * step;
        let mid = self
            .camera_at(point, distance(INTERVALS / 2))
            .scene_view(&self.game, self.gpu.size);
        let focal = mid.vp.row(1).truncate().length() * self.gpu.size[1] as f32 * 0.5;
        let tile = (width * focal / (mid.vp * point.extend(1.)).w / 4.)
            .round()
            .clamp(8., 40.) as usize;
        let mut images = Vec::new();
        let mut passes = Vec::new();
        let mut outbound = Vec::new();
        let mut matched = Vec::new();
        let mut failed = false;
        // Only the initial view is reset and settled. There is no reset,
        // duplicate endpoint, or settling frame on the return journey.
        let mut index = -padding;
        let mut prev = self.sample(point, distance(index), true);
        for (direction, increment) in [("outward", 1), ("inward", -1)] {
            let mut changes = Vec::new();
            let mut peak = -1.;
            let mut worst = Value::Null;
            let mut first_failure = Value::Null;
            let mut instance_changes = 0;
            let mut bad = 0;
            for _ in 0..INTERVALS + 2 * padding {
                index += increment;
                let next = self.sample(point, distance(index), false);
                let delta = compare(&prev, &next, self.gpu.size, tile);
                let score = delta.severity(&changes);
                instance_changes += usize::from(prev.instances != next.instances);
                if captures.contains(&index)
                    && (increment == 1 || (captures == TRIPTYCH && index == INTERVALS / 2))
                {
                    let file = format!("fade-{scene}-{far:.0}-{direction}-{index:02}.png");
                    self.gpu.save_png(&self.dir.join(&file), &next.pixels);
                    images.push(json!({"file":file, "distance_m":next.distance,
                        "direction":direction, "center_px":next.center}));
                }
                // Same camera, same jitter phase, opposite visibility/TAA
                // histories. No motion compensation or pixel search here.
                let separation = 2 * (INTERVALS + padding - index);
                if (0..=INTERVALS).contains(&index) && separation % JITTER_PERIOD == 0 {
                    let patch = next.crop(self.gpu.size[0], tile);
                    if increment == 1 {
                        outbound.push((index, patch));
                    } else {
                        let (i, before) = outbound.pop().unwrap();
                        assert_eq!(i, index);
                        let (mean, changed) = measure(&before, &patch);
                        let passed = mean <= RETURN_MEAN && changed <= RETURN_CHANGED;
                        matched.push(json!({"distance_m":next.distance, "mean_abs_error":mean,
                            "pixels_over_32_pct":changed, "passed":passed}));
                        if !passed {
                            failed = true;
                            let name = format!("failure-{scene}-{far:.0}-return-{index}.png");
                            self.gpu.save_png(&self.dir.join(name), &next.pixels);
                            eprintln!(
                                "{scene} return at {:.1} m: {mean:.2}/255, {changed:.2}% over 32",
                                next.distance
                            );
                        }
                    }
                }
                if score > peak {
                    peak = score;
                    worst = json!({"from_m":prev.distance, "to_m":next.distance, "change":delta, "severity":score});
                }
                if score > 1. || delta.raw_mean == 0. {
                    if bad == 0 {
                        first_failure = json!({"from_m":prev.distance,"to_m":next.distance,
                            "change":delta,"severity":score});
                        for (suffix, frame) in [("before", &prev), ("after", &next)] {
                            let file = format!("failure-{scene}-{far:.0}-{direction}-{suffix}.png");
                            self.gpu.save_png(&self.dir.join(file), &frame.pixels);
                        }
                    }
                    bad += 1;
                }
                changes.push(delta);
                prev = next;
            }
            let typical = median(&changes);
            let maxima = summarize(&changes, |v| v[v.len() - 1]);
            failed |= bad != 0;
            println!(
                "{scene} {near:.1}-{far:.1} m {direction}: {:.2} raw / {:.2} compensated median, peak {:.3} of limit, {bad} failures",
                typical.raw_mean, typical.residual_mean, peak
            );
            passes.push(json!({"direction":direction, "pairs":changes.len(),
                "instance_count_changes":instance_changes, "median":typical, "maxima":maxima,
                "worst":worst, "failed_pairs":bad,"first_failure":first_failure}));
        }
        assert!(!matched.is_empty() && outbound.is_empty());
        (
            json!({"scene":scene, "point_m":point, "band_m":[near,far], "step_m":step,
            "sample_range_m":[distance(-padding),distance(INTERVALS+padding)], "tile_px":tile,
            "intervals_in_band":INTERVALS, "captures":images, "passes":passes,
            "matched_views":matched, "passed":!failed}),
            failed,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: [u32; 2] = [64, 64];

    fn frame(center: Vec2, depth: f32, paint: impl Fn(Vec2) -> [u8; 4]) -> Sample {
        let mut pixels = Vec::new();
        for y in 0..SIZE[1] {
            for x in 0..SIZE[0] {
                pixels.extend(paint((Vec2::new(x as f32, y as f32) - center) * depth));
            }
        }
        Sample {
            pixels,
            center,
            depth,
            distance: depth,
            instances: 1,
        }
    }

    #[test]
    fn tracks_a_zooming_edge_through_screen_motion_and_ignores_alpha() {
        let square = |p: Vec2| if p.abs().max_element() < 10. { 192 } else { 24 };
        let a = frame(Vec2::splat(31.5), 1., |p| [square(p), 0, 0, 255]);
        let b = frame(Vec2::new(36.5, 29.5), 1.25, |p| [square(p), 0, 0, 0]);
        for (from, to) in [(&a, &b), (&b, &a)] {
            let change = compare(from, to, SIZE, 8);
            assert!(change.raw_mean > 20.);
            assert_eq!(change.residual_mean, 0.);
            assert_eq!(change.severity(&[]), 0.);
        }
    }

    #[test]
    fn subpixel_zoom_preserves_jitter_tolerance_at_integer_pixel_centres() {
        // Odd viewport dimensions put the aim point on a pixel rather
        // than between two. The edge shifts one sample against the zoom.
        let center = Vec2::splat(32.);
        let a = frame(center, 1., |p| [if p.x <= 8. { 192 } else { 0 }; 4]);
        let b = frame(center, 1.01, |p| [if p.x <= 9.1 { 192 } else { 0 }; 4]);
        let change = compare(&a, &b, SIZE, 8);
        assert!(change.raw_mean > 0.);
        assert_eq!(change.residual_mean, 0.);
    }

    #[test]
    fn flags_a_local_pop_in_either_direction_even_when_the_patch_mean_is_small() {
        let center = Vec2::splat(31.5);
        let plain = frame(center, 1., |_| [0; 4]);
        let detail = frame(center, 1., |p| {
            let visible = (p - 4.).abs().max_element() < 2.;
            [0, if visible { 128 } else { 0 }, 0, 255]
        });
        for (from, to) in [(&plain, &detail), (&detail, &plain)] {
            let change = compare(from, to, SIZE, 8);
            assert_eq!(change.residual_mean, 2.);
            assert_eq!(change.over_32_pct, 1.5625);
            assert_eq!(change.worst_tile_over_32_pct, 25.);
            assert!(change.severity(&[Change::default(); HISTORY]) > 1.);
        }
    }

    #[test]
    fn a_tiny_detail_on_the_central_tile_seam_still_triggers_the_guard() {
        let center = Vec2::splat(32.);
        let plain = frame(center, 1., |_| [0; 4]);
        let small = frame(center, 1., |p| {
            [if p.abs().max_element() <= 1. { 96 } else { 0 }; 4]
        });
        let change = compare(&plain, &small, SIZE, 8);
        assert_eq!(change.over_32_pct, 9. * 100. / 1024.);
        assert_eq!(change.worst_tile_over_32_pct, 9. * 100. / 64.);
        assert!(change.severity(&[Change::default(); HISTORY]) > 1.);
    }

    #[test]
    fn detects_relative_spikes_and_sustained_large_residuals() {
        let change = |v| Change {
            residual_mean: v,
            ..Default::default()
        };
        assert!(change(8.).severity(&[change(3.); HISTORY]) > 1.);
        assert!(change(8.).severity(&[change(4.); HISTORY]) < 1.);
        assert!(change(20.).severity(&[change(20.); HISTORY]) > 1.);
    }
}
