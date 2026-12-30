//! Keep art off the UI thread. A request owns a single texture for the
//! exact design, and rapidly flipping pages retires work nobody sees.
use super::*;
use crate::life::style::Stuff;
use std::sync::{Arc, Weak};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct View {
    id: Product,
    finish: u8,
    look: Look,
    turn: Option<u8>,
}
struct Print {
    image: Option<TextureHandle>,
    job: Option<(Arc<()>, Receiver<ColorImage>)>,
    used: u64,
}
#[derive(Default)]
pub(super) struct Rack {
    items: HashMap<View, Print>,
    cuts: HashMap<Stuff, TextureHandle>,
    epoch: u64,
    requests: usize,
    missing: usize,
}
impl Rack {
    fn fetch(&mut self, ctx: &Context, key: View) -> Option<TextureId> {
        self.epoch += 1;
        if self.items.len() >= 238 && !self.items.contains_key(&key) {
            let mut dates: Vec<_> = self.items.values().map(|p| p.used).collect();
            dates.sort_unstable();
            self.items.retain(|_, p| p.used > dates[63]);
        }
        let entry = self.items.entry(key).or_insert(Print {
            used: 0,
            image: None,
            job: None,
        });
        entry.used = self.epoch;
        if let Some(t) = &entry.image {
            return Some(t.id());
        }
        if entry.job.is_none() {
            let (tx, rx) = channel();
            let ticket = Arc::new(());
            let weak: Weak<()> = Arc::downgrade(&ticket);
            entry.job = Some((ticket, rx));
            let ctx = ctx.clone();
            figure::later(move || {
                if weak.upgrade().is_none() {
                    return;
                }
                let size = if key.turn.is_some() {
                    [372, 246]
                } else {
                    [168, 124]
                };
                let picture = product_view(
                    key.id,
                    key.finish,
                    key.look,
                    key.turn.unwrap_or_default(),
                    size,
                );
                if tx.send(picture).is_ok() {
                    ctx.request_repaint();
                }
            });
        }
        let (_, rx) = entry.job.as_ref()?;
        let picture = if figure::waits() {
            rx.recv().ok()
        } else {
            match rx.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint();
                    return None;
                }
                other => other.ok(),
            }
        };
        entry.job = None;
        let image = ctx.load_texture(key.id.spec().name, picture?, TextureOptions::LINEAR);
        let id = image.id();
        entry.image = Some(image);
        Some(id)
    }
}
impl ImageStore {
    pub fn reset_page_counts(&mut self) {
        self.products.requests = 0;
        self.products.missing = 0;
    }
    pub fn page_counts(&self) -> (usize, usize) {
        (self.products.requests, self.products.missing)
    }
    pub fn product(&mut self, ctx: &Context, id: Product, finish: u8, look: Look) -> TextureId {
        self.products.requests = self.products.requests.saturating_add(1);
        self.products
            .fetch(
                ctx,
                View {
                    id,
                    finish,
                    look,
                    turn: None,
                },
            )
            .unwrap_or_else(|| {
                self.products.missing = self.products.missing.saturating_add(1);
                self.blank(ctx)
            })
    }
    pub fn try_design(
        &mut self,
        ctx: &Context,
        id: Product,
        finish: u8,
        look: Look,
        turn: u8,
    ) -> Option<TextureId> {
        self.products.fetch(
            ctx,
            View {
                id,
                finish,
                look,
                turn: Some(turn % 4),
            },
        )
    }
    /// Small cuttings from the same dye maps as the full-size preview.
    /// Neutral example colours keep dark dyes from hiding the weave.
    pub fn material(&mut self, ctx: &Context, stuff: Stuff) -> TextureId {
        self.products
            .cuts
            .entry(stuff)
            .or_insert_with(|| {
                let (kind, print) = stuff.paint();
                let color = match kind {
                    1 | 6 | 20 => 0xb37949,
                    3 | 10 => 0x7c8689,
                    19 => 0xb9b4ac,
                    _ => 0x488085,
                };
                let studio = Studio::new();
                let span = if kind == 19 { 0.73 } else { 0.272 };
                let sample = Part {
                    kind: Solid::Box,
                    at: Vec3::ZERO,
                    size: vec3(span, span * 0.33, 0.005),
                    rot: Quat::IDENTITY,
                    paint: Paint(color, kind),
                    extra: print as f32,
                };
                let mut pixels = Vec::with_capacity(128 * 48);
                for i in 0..128 * 48 {
                    let x = (i % 128) as f32 / 128.;
                    let y = (i / 128) as f32 / 48.;
                    let at = vec3(x - 0.5, (0.5 - y) * 0.375, 0.) * span;
                    let n = vec3((x - 0.68) * 1.24, (0.82 - y) * 0.91, 1.).normalize();
                    let rgb = studio.part(&sample, at, Vec3::Z, n);
                    let [r, g, b] = (rgb * 255.).to_array().map(|v| v as u8);
                    pixels.push(Color32::from_rgb(r, g, b));
                }
                ctx.load_texture(
                    stuff.name(),
                    ColorImage::new([128, 48], pixels),
                    TextureOptions::LINEAR,
                )
            })
            .id()
    }
}
