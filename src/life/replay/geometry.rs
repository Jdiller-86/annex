//! Instrument the offscreen replay only. Track actual interactive rectangles
//! separately from the text drawn inside them, including clipped targets.
use egui::{Id, Rect, Response};
use serde_json::{Value, json};
use std::cell::RefCell;
#[derive(Default)]
struct Sample {
    hit: Vec<(Id, Rect)>,
    hints: std::collections::HashMap<Id, String>,
    text: Vec<(String, Rect, Rect, f32, bool)>,
}
thread_local! {
    static SAMPLE:RefCell<Option<Sample>>=const{RefCell::new(None)};
}
pub(in crate::life) fn observe(res: &Response) {
    if !res.enabled() {
        return;
    }
    SAMPLE.with_borrow_mut(|s| {
        if let Some(s) = s {
            s.hit.push((res.id, res.interact_rect));
        }
    });
}
pub(in crate::life) fn describe(res: &Response, name: &str) {
    SAMPLE.with_borrow_mut(|s| {
        if let Some(s) = s {
            s.hints.insert(res.id, name.to_owned());
        }
    });
}
pub(super) fn begin() {
    SAMPLE.with_borrow_mut(|s| *s = Some(Sample::default()));
}
pub(super) fn output(shapes: &[egui::epaint::ClippedShape]) {
    SAMPLE.with_borrow_mut(|s| {
        let Some(s) = s else { return };
        s.text.clear();
        for x in shapes {
            let egui::Shape::Text(t) = &x.shape else {
                continue;
            };
            let bounds = t.visual_bounding_rect();
            if bounds.intersects(x.clip_rect) && !t.galley.text().trim().is_empty() {
                let size = t
                    .galley
                    .job
                    .sections
                    .iter()
                    .map(|s| s.format.font_id.size)
                    .fold(1000., f32::min);
                s.text.push((
                    t.galley.text().to_owned(),
                    bounds,
                    x.clip_rect,
                    size,
                    t.galley.elided,
                ));
            }
        }
    });
}
fn xywh(r: Rect) -> [f32; 4] {
    [r.left(), r.top(), r.width(), r.height()].map(|n| (n * 10.).round() / 10.)
}
pub(super) fn end() -> Value {
    let s = SAMPLE.with_borrow_mut(|s| s.take().unwrap());
    let controls = s
        .hit
        .iter()
        .map(|(id, r)| {
            let names = s
                .text
                .iter()
                .filter_map(|(text, bounds, ..)| r.contains(bounds.center()).then_some(text))
                .collect::<Vec<_>>();
            json!({"id":id.value(),"rect":xywh(*r),"labels":names,"hint":s.hints.get(id)})
        })
        .collect::<Vec<_>>();
    let text = s
        .text
        .iter()
        .map(|(text, r, clip, font, elided)| {
            let inner = r.intersect(*clip);
            json!({"text":text,"rect":xywh(*r),"clip":xywh(inner),"size":font,"elided":elided})
        })
        .collect::<Vec<_>>();
    json!({"controls":controls,"text":text})
}

impl super::Session {
    /// Rays through the four lights of a real window must continue into
    /// the world. Rays through its timber crossbar must stop at the wall.
    pub(super) fn check_glazing(&mut self) {
        use crate::life::house::Face;
        let depth = self.gpu.depth_pixels();
        let [width, height] = self.gpu.size;
        let view = self.g.view(self.gpu.size);
        let h = self.g.life.plan().unwrap();
        let level = self.g.life.shown();
        let mut best = (0, 0);
        for wall in &h.levels[level as usize].walls {
            if wall.face != Face::Window || !h.outer(level, wall.edge) {
                continue;
            }
            let edge = wall.edge;
            let along = if edge.vertical {
                glam::Vec2::Y
            } else {
                glam::Vec2::X
            };
            let separation = |x: f32, y: f32| {
                let at = h.frame.position(edge.middle() + along * x, level) + glam::Vec3::Y * y;
                let clip = view.vp * at.extend(1.);
                let p = clip.truncate() / clip.w;
                let [i, j] = [
                    ((p.x + 1.) * 0.5 * width as f32).floor() as i32,
                    ((1. - p.y) * 0.5 * height as f32).floor() as i32,
                ];
                if clip.w <= 0. || i < 0 || j < 0 || i >= width as i32 || j >= height as i32 {
                    return f32::NAN;
                }
                let d = depth[(j as u32 * width + i as u32) as usize];
                view.near * view.far / (view.near + d * (view.far - view.near)) - clip.w
            };
            let mut through = 0;
            let mut rail = 0;
            for dir in [-1., 1.] {
                for i in 0..5 {
                    let x = dir * (0.12 + i as f32 * 0.048);
                    rail += i32::from(separation(x, 1.542).abs() < 0.16);
                    for side in [-1., 1.] {
                        for j in 0..5 {
                            through += i32::from(
                                separation(x, 1.525 + side * (0.116 + 0.066 * j as f32)) > 0.28,
                            );
                        }
                    }
                }
            }
            if rail > 0 {
                best = best.max((through, rail));
            }
        }
        let (through, rail) = best;
        println!("Glazing {through}/100 rays through the pane, {rail}/10 on the crossbar");
        assert!(
            through >= 40 && rail >= 1,
            "A window needs a view beyond the glass"
        );
        self.report.last_mut().unwrap()["window_depth"] =
            serde_json::json!({"through":through,"rail":rail});
    }
}
