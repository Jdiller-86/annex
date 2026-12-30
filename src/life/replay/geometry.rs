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
