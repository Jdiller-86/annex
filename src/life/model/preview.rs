//! Render directly from the shared solids into small, cached, transparent
//! egui textures. No GPU readbacks, asset files or second scene to keep in
//! sync with a recoloured chair or a character getting a haircut.
use super::*;
use crate::life::{
    catalogue::Place,
    people::{Attire, Profile},
};
use egui::{Color32, ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use glam::{Mat3, Vec2, Vec2Swizzles, Vec3Swizzles, vec2};
use std::{
    collections::HashMap,
    sync::mpsc::{Receiver, channel},
};

mod mirror;
pub use mirror::Feature;
mod products;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StudioView {
    pub angle: f32,
    pub close: bool,
}
impl Default for StudioView {
    fn default() -> Self {
        Self {
            angle: 0.,
            close: false,
        }
    }
}
#[derive(Default)]
pub struct ImageStore {
    products: products::Rack,
    portraits: HashMap<u64, Sitting>,
    last_portrait: u64,
    placeholder: Option<TextureHandle>,
    mirror: Option<Box<mirror::Mirror>>,
    samples: Option<TextureHandle>,
    contours: Option<TextureHandle>,
    swatches: Option<wardrobe::Cuttings>,
    blank: Option<TextureHandle>,
}
/// A picture of somebody, painted away from the frame. The last one stays
/// up until the next is dry.
#[derive(Default)]
struct Sitting {
    last_used: u64,
    subject: Option<(Profile, Attire, StudioView)>,
    easel: Option<Receiver<ColorImage>>,
    picture: Option<TextureHandle>,
}
impl Sitting {
    fn depicts(&self, bio: &Profile, dress: Attire) -> bool {
        self.subject.as_ref().is_some_and(|(who, wear, _)| {
            who.age == bio.age && who.look == bio.look && *wear == dress
        })
    }
    fn update(
        &mut self,
        ctx: &Context,
        subject: (&Profile, Attire, StudioView),
        size: [usize; 2],
        zoom: f32,
    ) {
        let (bio, dress, view) = subject;
        let same = |s: &(Profile, Attire, StudioView)| {
            s.0.age == bio.age && s.0.look == bio.look && s.1 == dress && s.2 == view
        };
        if self.easel.is_none() && !self.subject.as_ref().is_some_and(same) {
            // The sculpture first, so that the painter never models one.
            let look = &bio.look.closet[dress as usize];
            if figure::ready(bio, look).is_none() {
                ctx.request_repaint();
                return;
            }
            let (send, receive) = channel();
            let bio = bio.clone();
            self.subject = Some((bio.clone(), dress, view));
            self.easel = Some(receive);
            figure::later(move || {
                let _ = send.send(framed(&bio, dress, view, size, zoom));
            });
        }
        let Some(easel) = &self.easel else {
            return;
        };
        let pic = if figure::waits() {
            easel.recv().ok()
        } else {
            use std::sync::mpsc::TryRecvError;
            match easel.try_recv() {
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint();
                    return;
                }
                other => other.ok(),
            }
        };
        self.easel = None;
        if let Some(pic) = pic
            && self.subject.as_ref().is_some_and(same)
        {
            match &mut self.picture {
                Some(t) => t.set(pic, TextureOptions::LINEAR),
                None => {
                    self.picture = Some(ctx.load_texture("Portrait", pic, TextureOptions::LINEAR))
                }
            }
        } else {
            // A different edit won the race. Never replace a current face
            // with an out-of-date result, or wait forever on a closed channel.
            self.subject = None;
            ctx.request_repaint();
        }
    }
}
const PREVIEW: u64 = 1 << 62;
const PORTRAITS: usize = 84;
impl ImageStore {
    /// The register deliberately reuses the same future IDs while browsing
    /// other addresses. Never flash a previous household's faces on a new
    /// floor plan, or evict the portraits of the last family played.
    pub fn prospect(
        &mut self,
        ctx: &Context,
        row: usize,
        bio: &Profile,
        dress: Attire,
    ) -> TextureId {
        let key = PREVIEW + row as u64;
        if self
            .portraits
            .get(&key)
            .is_some_and(|s| !s.depicts(bio, dress))
        {
            self.portraits.remove(&key);
        }
        self.portrait(ctx, key, bio, dress)
    }
    /// The person in this row of the register just became a resident.
    /// A still-running job belongs to the same person as well.
    pub fn move_portrait(&mut self, row: usize, key: u64, bio: &Profile, dress: Attire) {
        let from = PREVIEW + row as u64;
        // An abandoned draft may have used this same future ID. Its
        // portrait must never be revealed on the first live frame.
        if self
            .portraits
            .get(&key)
            .is_some_and(|s| s.depicts(bio, dress))
        {
            return;
        }
        self.portraits.remove(&key);
        if self
            .portraits
            .get(&from)
            .is_some_and(|s| s.depicts(bio, dress))
            && let Some(picture) = self.portraits.remove(&from)
        {
            self.portraits.insert(key, picture);
        }
    }
    pub fn portrait_ready(&self, key: u64) -> bool {
        self.portraits
            .get(&key)
            .is_some_and(|p| p.picture.is_some() && p.easel.is_none() && p.subject.is_some())
    }
    fn sitting(&mut self, key: u64) -> &mut Sitting {
        if self.portraits.len() >= PORTRAITS
            && !self.portraits.contains_key(&key)
            && let Some((&old, _)) = self.portraits.iter().min_by_key(|(_, p)| p.last_used)
        {
            self.portraits.remove(&old);
        }
        self.last_portrait += 1;
        let s = self.portraits.entry(key).or_default();
        s.last_used = self.last_portrait;
        s
    }
    /// The small picture on buttons and cards, where the face has to be read.
    pub fn portrait(&mut self, ctx: &Context, key: u64, bio: &Profile, dress: Attire) -> TextureId {
        let view = StudioView {
            angle: -0.165,
            close: true,
        };
        let s = self.sitting(key);
        s.update(ctx, (bio, dress, view), [156, 156], 0.74);
        let id = s.picture.as_ref().map(TextureHandle::id);
        id.unwrap_or_else(|| self.portrait_placeholder(ctx))
    }
    /// A neutral profile for other addresses while their portraits develop.
    /// This texture is never considered a finished portrait.
    fn portrait_placeholder(&mut self, ctx: &Context) -> TextureId {
        self.placeholder
            .get_or_insert_with(|| {
                let mut pixels = vec![Color32::TRANSPARENT; 96 * 96];
                for (i, c) in pixels.iter_mut().enumerate() {
                    let p = vec2((i % 96) as f32 - 47.5, (i / 96) as f32 - 47.5);
                    let crown = (p + vec2(0., 11.)).length() - 15.;
                    let shoulders = ((p - vec2(0., 36.)) * vec2(0.78, 1.)).length() - 24.;
                    let a = (0.5 - crown.min(shoulders)).clamp(0., 1.);
                    *c = Color32::from_rgba_unmultiplied(69, 97, 119, (255. * a) as u8);
                }
                ctx.load_texture(
                    "Resident",
                    ColorImage::new([96, 96], pixels),
                    TextureOptions::LINEAR,
                )
            })
            .id()
    }
    fn blank(&mut self, ctx: &Context) -> TextureId {
        self.blank
            .get_or_insert_with(|| {
                let clear = ColorImage::filled([1, 1], Color32::TRANSPARENT);
                ctx.load_texture("Blank", clear, TextureOptions::LINEAR)
            })
            .id()
    }
}
#[cfg(test)]
fn portrait_pic(bio: &Profile, dress: Attire, view: StudioView, size: [usize; 2]) -> ColorImage {
    framed(bio, dress, view, size, 1.)
}
fn framed(
    bio: &Profile,
    dress: Attire,
    view: StudioView,
    size: [usize; 2],
    zoom: f32,
) -> ColorImage {
    let m = body(bio, dress, Pose::fitting());
    let angle = if view.close { 0.026 } else { 0.078 };
    let rot = Quat::from_rotation_x(angle) * yaw(view.angle);
    let k = stature(bio);
    let extra = match bio.stage() {
        crate::life::people::Stage::Toddler => 1.43,
        crate::life::people::Stage::Child => 1.18,
        _ => 1.,
    };
    let crop = if view.close {
        let y = 1.59 - 0.027 * extra + 0.18 * (1. - zoom);
        Some((vec3(0., y * k, 0.), 0.588 * k * extra * zoom))
    } else {
        None
    };
    picture(&m, rot, size, crop)
}
#[cfg(test)]
fn product_pic(id: Product, swatch: u8, size: [usize; 2]) -> ColorImage {
    product_view(id, swatch, Look::default(), 0, size)
}
fn product_view(id: Product, swatch: u8, look: Look, turn: u8, size: [usize; 2]) -> ColorImage {
    let item = Model::styled(id, swatch, &look, true, 100);
    let angles = match id.spec().form.place() {
        Place::Wall => (0.126, -0.19),
        Place::Flat => (0.827, -0.31),
        _ => (0.371, -0.546),
    };
    picture(
        &item,
        Quat::from_rotation_x(angles.0) * yaw(angles.1 + turn as f32 * QUARTER),
        size,
        None,
    )
}

/// A small software painter with a depth buffer.
struct Easel {
    width: usize,
    size: Vec2,
    depth: Vec<f32>,
    color: Vec<Vec3>,
}
impl Easel {
    /// Fill a triangle, asking `shade` for a colour from the weights of the
    /// second and third corners.
    /// Glass, with `cover` below one, tints what is behind it and leaves the
    /// depth alone.
    fn fill(&mut self, [a, b, c]: [Vec3; 3], cover: f32, shade: impl Fn(f32, f32) -> Vec3) {
        let edge_a = (b - a).truncate();
        let edge_b = (c - a).truncate();
        let area = edge_a.perp_dot(edge_b);
        if area >= -1e-6 {
            return;
        }
        let min = a.min(b).min(c).truncate().max(Vec2::ZERO).as_uvec2();
        let max = a.max(b).max(c).truncate().ceil();
        let max = max.min(self.size).max(Vec2::ZERO).as_uvec2();
        if max.x <= min.x || max.y <= min.y {
            return;
        }
        let slope = vec2(edge_b.y, -edge_a.y) / area;
        for y in min.y..max.y {
            let e = vec2(min.x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
            let mut bary = vec2(e.perp_dot(edge_b), edge_a.perp_dot(e)) / area;
            for x in min.x..max.x {
                let (u, v) = (bary.x, bary.y);
                bary += slope;
                if u < 0. || v < 0. || u + v > 1. {
                    continue;
                }
                let i = y as usize * self.width + x as usize;
                let z = a.z + (b.z - a.z) * u + (c.z - a.z) * v;
                if z > self.depth[i] {
                    if cover < 1. && self.depth[i].is_finite() {
                        self.color[i] = self.color[i].lerp(shade(u, v), cover);
                    } else {
                        self.depth[i] = z;
                        self.color[i] = shade(u, v);
                    }
                }
            }
        }
    }
}
const WARM: Vec3 = vec3(1., 0.962, 0.905);
struct Studio {
    key: Vec3,
    soft: Vec3,
    back: Vec3,
    gloss: Vec3,
}
impl Studio {
    fn new() -> Self {
        let key = vec3(-0.49, 0.727, 0.481);
        Self {
            key,
            soft: vec3(0.81, -0.109, 0.574),
            back: vec3(0.724, 0.511, -0.475),
            gloss: (key + Vec3::Z).normalize(),
        }
    }
    fn part(&self, p: &Part, local: Vec3, face: Vec3, n: Vec3) -> Vec3 {
        let k = p.paint.1;
        let cell = local / p.size + 0.5;
        let face = face.abs();
        let (uv, up) = if face.y > 0.66 {
            (local.xz(), p.size.z > p.size.x)
        } else if face.x > face.z {
            (local.zy(), p.size.y > p.size.z)
        } else {
            (local.xy(), p.size.y > p.size.x)
        };
        let glossiness = match k {
            3 | 4 | 5 | 10 => 0.36,
            19 => 0.2,
            8 => 0.042,
            9 => 0.147,
            6 => 0.182,
            _ => 0.023,
        };
        let mut albedo = p.paint.color();
        if k == 1 {
            let seed = p.size.dot(vec3(3.7, 7.9, 5.3)).fract();
            // Paint hides the grain. Only the browns of bare timber show it.
            let bare =
                0.2 + 0.8 * smooth(0.03, 0.085, (albedo.x - albedo.y).min(albedo.y - albedo.z));
            albedo *= 1. + (wood(if up { uv.yx() } else { uv }, seed) - 1.) * bare;
        } else if k == 2 {
            albedo = prints::fabric(albedo, p.extra.max(0.) as u8, uv);
        } else if k == 19 || k == 20 {
            let first = if k == 19 { prints::STONES as u8 } else { 0 };
            albedo = prints::fabric(albedo, first + p.extra.max(0.) as u8, uv);
        } else if k == 11 {
            albedo = prints::art(albedo, p.extra.max(0.) as usize, vec2(cell.x, 1. - cell.z));
        } else if k == 13 {
            let layer = p.extra.max(0.) as usize;
            let mut paper = cell.truncate();
            if layer < prints::ARTS - 2 {
                let shape = p.size.truncate() / p.size.x.max(p.size.y);
                paper = (paper - 0.5) * shape.max(glam::Vec2::splat(0.74)) + 0.5;
            }
            albedo = prints::art(albedo, layer % 100, paper);
            if layer >= 100 {
                return albedo;
            }
        }
        if matches!(k, 2 | 6) && p.kind == Solid::Pad {
            let half = p.size * 0.5;
            let inset = (0.92 * half.min_element()).min(0.08) * 0.82;
            let gap = half - local.abs();
            let gap = Vec3::select(face.cmpgt(Vec3::splat(0.6)), Vec3::splat(9.), gap);
            albedo *= 1. - 0.34 * (1. - smooth(0.0012, 0.006, (gap.min_element() - inset).abs()));
        }
        let diffuse = 0.533 + 0.66 * (n.dot(self.key) * 0.5 + 0.5);
        let fill = n.dot(self.soft).max(0.);
        let rim = n.dot(self.back).max(0.);
        let spec = n.dot(self.gloss).max(0.).powi(16) * glossiness;
        let hue = albedo * (diffuse * WARM + vec3(0.058, 0.096, 0.151) * fill);
        let lit = hue + WARM * (spec + rim * rim * 0.273);
        match k {
            7 => albedo.lerp(Vec3::ONE, 0.24),
            5 => lit.lerp(vec3(0.86, 0.94, 0.96), 0.45),
            _ => lit,
        }
    }
    /// Skin lets a little light through, hair shines in a band and cloth
    /// catches light at its edges.
    fn person(&self, kind: u8, albedo: Vec3, n: Vec3, open: f32) -> Vec3 {
        let facing = n.dot(self.key);
        let shine = n.dot(self.gloss).max(0.);
        let rim = (1. - n.z.clamp(0., 1.)).powi(3);
        let (wrap, tint, spec) = match kind {
            figure::SKIN => {
                // Deep skin shows light more by its shine.
                let deep = 1. - smooth(0.1, 0.55, albedo.dot(vec3(0.3, 0.6, 0.1)));
                let gleam = 0.05 * shine.powi(8) + 0.09 * shine.powi(26);
                (0.6, vec3(1., 0.8, 0.72), gleam * (0.7 + 1.3 * deep))
            }
            figure::MOUTH => (0.6, vec3(1., 0.85, 0.8), 0.18 * shine.powi(30) * open),
            figure::EYES => (0.7, Vec3::ONE, 0.5 * shine.powi(60)),
            figure::HAIR | figure::BEARD | figure::CROP => (
                0.3,
                Vec3::ONE,
                0.2 * (-((n.y - 0.52) / 0.17).powi(2)).exp() * n.z.max(0.),
            ),
            figure::LEATHER => (0.3, Vec3::ONE, 0.28 * shine.powi(24)),
            _ => (0.32, Vec3::ONE, 0.),
        };
        let direct = ((facing + wrap) / (1. + wrap)).max(0.);
        let bleed = tint.lerp(Vec3::ONE, smooth(0., 0.6, direct));
        let sky = vec3(0.50, 0.50, 0.53).lerp(vec3(0.36, 0.33, 0.31), 0.5 - 0.5 * n.y);
        let light = WARM * bleed * direct * 0.76 * (0.45 + 0.55 * open)
            + sky * open
            + vec3(0.05, 0.075, 0.11) * n.dot(self.soft).max(0.);
        let edge = n.dot(self.back).max(0.) * 0.16 + rim * 0.10 * open;
        let lit = albedo * light + albedo.lerp(Vec3::ONE, 0.3) * edge + WARM * spec * open;
        if kind == figure::HAIR {
            (albedo * (0.5 * open.sqrt())).lerp(lit, smooth(-0.38, 0.14, n.z))
        } else {
            lit
        }
    }
}
/// Growth rings, as `wood` in room.wgsl draws them.
fn wood(at: Vec2, seed: f32) -> f32 {
    let q = at + vec2(seed * 7.31, seed * 3.17);
    let slow = vec2(
        (q.x * 3.1 + (q.y * 9.).sin()).sin() * 0.25,
        (q.x * 1.7 + 2.).sin() * (q.y * 14.).cos() * 0.25,
    );
    let quick = (q.y * 190. + 3. * (q.x * 6.).sin()).sin() * 0.16;
    let across = at.y - ((seed * 5.7).fract() - 0.5) * 0.09 + slow.x * 0.05;
    let ring = across * across * 95. + 16.5 * across.abs() + slow.y * 2.6 + at.x * 0.55;
    let line = smooth(0.55, 0.98, ((ring * 1.6).rem_euclid(1.) - 0.5).abs() * 2.);
    1. + 0.3 * slow.x + 0.3 * quick - 0.17 * line
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn picture(m: &Model, view: Quat, [w, h]: [usize; 2], crop: Option<(Vec3, f32)>) -> ColorImage {
    let (width, height) = (w * 2, h * 2);
    let size = vec2(width as f32, height as f32);
    let person = m.figure.as_ref().map(|f| {
        let mesh = &f.sculpture.near;
        let posed: Vec<(Vec3, Vec3)> = mesh.points.iter().map(|p| f.at(p)).collect();
        (f, mesh, posed)
    });
    let (origin, scale) = if let Some((target, extent)) = crop {
        ((view * target).truncate(), size.y / extent)
    } else {
        let mut min = Vec2::splat(f32::MAX);
        let mut max = Vec2::splat(f32::MIN);
        for part in &m.parts {
            let half = (Mat3::from_quat(view * part.rot).abs() * part.size).truncate() * 0.5;
            let center = (view * part.at).truncate();
            min = min.min(center - half);
            max = max.max(center + half);
        }
        for (p, _) in person.iter().flat_map(|p| &p.2) {
            let p = (view * *p).truncate();
            min = min.min(p);
            max = max.max(p);
        }
        (
            (max + min) * 0.5,
            (size / (max - min).max(Vec2::splat(0.014))).min_element() * 0.937,
        )
    };
    let look = Vec3::new(1., -1., 1.);
    let translation = (size * 0.5 - origin * vec2(1., -1.) * scale).extend(0.);
    let mut easel = Easel {
        width,
        size,
        depth: vec![f32::NEG_INFINITY; width * height],
        color: vec![Vec3::ZERO; width * height],
    };
    let studio = Studio::new();
    if let Some((f, mesh, posed)) = &person {
        let placed: Vec<(Vec3, Vec3)> = posed
            .iter()
            .map(|&(p, n)| (view * p * look * scale + translation, view * n))
            .collect();
        for t in mesh.indices.as_chunks::<3>().0 {
            let corners = [0, 1, 2].map(|i| &mesh.points[t[i] as usize]);
            let [a, b, c] = [0, 1, 2].map(|i| placed[t[i] as usize]);
            let at = corners.map(|p| Vec3::from(p.at));
            let ink = corners
                .map(|p| vec3(p.paint[0] as f32, p.paint[1] as f32, p.paint[2] as f32) / 255.);
            let open = corners.map(|p| p.normal[3] as f32 / 32767.);
            let cloth = corners.map(|p| vec2(p.uv[0] as f32, p.uv[1] as f32) / 16000.);
            let kind = corners[0].paint[3];
            easel.fill([a.0, b.0, c.0], 1., |u, v| {
                let r = 1. - u - v;
                let n = (a.1 * r + b.1 * u + c.1 * v).normalize_or(Vec3::Z);
                let spot = at[0] * r + at[1] * u + at[2] * v;
                let base = ink[0] * r + ink[1] * u + ink[2] * v;
                let uv = cloth[0] * r + cloth[1] * u + cloth[2] * v;
                let albedo = figure::paint(kind, base, spot, uv, &f.tone);
                studio.person(kind, albedo, n, open[0] * r + open[1] * u + open[2] * v)
            });
        }
    }
    // Glass last, over what stands behind it.
    let (glass, solid): (Vec<&Part>, Vec<&Part>) =
        m.parts.iter().partition(|p| p.paint.1 == GLASS.1);
    for part in solid.into_iter().chain(glass) {
        let rotate: Quat = view * part.rot;
        let center = view * part.at * look * scale + translation;
        let extents = Mat3::from_quat(rotate).abs() * part.size * (scale * 0.5);
        if center.x + extents.x < 0.
            || center.y + extents.y < 0.
            || center.x - extents.x > size.x
            || center.y - extents.y > size.y
        {
            continue;
        }
        let project = Mat3::from_diagonal(look * scale) * Mat3::from_quat(rotate);
        for t in part.kind.sized(part.size, part.extra < 0.) {
            let [n0, n1, n2] = t.normals.map(|n| rotate * n);
            let cover = if part.paint.1 == GLASS.1 { 0.36 } else { 1. };
            easel.fill(t.points.map(|v| center + project * v), cover, |u, v| {
                let r = 1. - u - v;
                let n = (n0 * r + n1 * u + n2 * v).normalize_or(Vec3::Z);
                let local = t.points[0] * r + t.points[1] * u + t.points[2] * v;
                let face = t.normals[0] * r + t.normals[1] * u + t.normals[2] * v;
                studio.part(part, local, face, n)
            });
        }
    }
    let Easel { depth, color, .. } = easel;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let base = 2 * (x + width * y);
            let mut sum = Vec3::ZERO;
            let mut n = 0;
            for i in [base, base + 1, base + width, base + width + 1] {
                let z = depth[i];
                if z.is_finite() {
                    let mut shade = 1.;
                    // People carry their own shade.
                    if person.is_none()
                        && i >= width * 4 + 4
                        && i + width * 4 + 4 < width * height
                        && x > 1
                        && x + 2 < w
                    {
                        // Creases are where both sides rise above a point.
                        // A plain slope must not count as one.
                        for step in [3, width * 3, width * 4 + 4] {
                            let rise = |j: usize| (depth[j] - z).max(-scale * 0.1);
                            let bend = 0.5 * (rise(i + step) + rise(i - step));
                            if bend > 0.6 && bend < scale * 0.17 {
                                shade -= 0.075 * (bend / 2.).min(1.);
                            }
                        }
                    }
                    sum += color[i] * shade;
                    n += 1;
                }
            }
            if n == 0 {
                pixels.push(Color32::TRANSPARENT);
            } else {
                let [r, g, b] = (sum * (255. / n as f32))
                    .to_array()
                    .map(|v| v.round() as u8);
                pixels.push(Color32::from_rgba_unmultiplied(
                    r,
                    g,
                    b,
                    (255 * n / 4) as u8,
                ));
            }
        }
    }
    ColorImage::new([w, h], pixels)
}

mod wardrobe;
pub use wardrobe::Sample;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{
        catalogue::SHOP,
        people::{Dice, Hair, Hat},
    };
    pub(super) fn sheet(name: &str, pics: &[ColorImage], cols: usize) {
        let [w, h] = pics[0].resolution();
        let width = cols * w;
        let height = h * pics.len().div_ceil(cols);
        let mut out = vec![0; 3 * width * height];
        for (j, pic) in pics.iter().enumerate() {
            let origin = j / cols * h * width + j % cols * w;
            for (i, color) in pic.pixels().iter().enumerate() {
                let p = origin + i / w * width + i % w;
                let bg = if (j + j / cols).is_multiple_of(2) {
                    [201, 217, 209]
                } else {
                    [219, 225, 214]
                };
                for k in 0..3 {
                    out[p * 3 + k] =
                        (color[k] as i32 + bg[k] * (255 - color.a() as i32) / 255).min(255) as u8;
                }
            }
        }
        std::fs::create_dir_all("artifacts/life").unwrap();
        let file = std::fs::File::create(format!("artifacts/life/{name}.png")).unwrap();
        let mut encoder = png::Encoder::new(file, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&out)
            .unwrap();
    }
    #[test]
    fn portrait_and_object_previews_are_visible() {
        let people = Profile::new(&mut Dice(43), 39);
        let image = portrait_pic(&people, Attire::Casual, StudioView::default(), [144, 198]);
        let count = image.pixels().iter().filter(|c| c.a() > 80).count();
        assert!(count > 1300);
        for &p in SHOP {
            let image = product_pic(p, 12, [64, 52]);
            let count = image.pixels().iter().filter(|c| c.a() > 80).count();
            assert!(count > 83, "{} has {count} pixels", p.spec().name);
        }
    }

    #[test]
    #[ignore = "profile the software portrait reference for a continuous turn"]
    fn time_fitting_room() {
        let bio = resident(1);
        let time = std::time::Instant::now();
        let o = body(&bio, Attire::Casual, Pose::default());
        eprintln!("Cold model {:.2} ms", time.elapsed().as_secs_f64() * 1000.);
        std::hint::black_box(o);
        for (close, size) in [(true, [640, 640]), (false, [480, 912])] {
            let mut times = [0f64; 18];
            for (i, ms) in times.iter_mut().enumerate() {
                let time = std::time::Instant::now();
                std::hint::black_box(framed(
                    &bio,
                    Attire::Casual,
                    StudioView {
                        angle: i as f32 * 0.34,
                        close,
                    },
                    size,
                    1.,
                ));
                *ms = time.elapsed().as_secs_f64() * 1000.;
            }
            times.sort_by(f64::total_cmp);
            eprintln!(
                "Software mirror {size:?} median {:.2} / slowest {:.2} ms",
                times[9], times[17]
            );
        }
    }
    #[test]
    fn roster_eviction_keeps_the_active_household_and_pending_pictures() {
        let mut store = ImageStore::default();
        for key in 1..=PORTRAITS as u64 {
            store.sitting(key);
        }
        store.sitting(1);
        let p = resident(1);
        let dress = p.look.wearing;
        store.sitting(PREVIEW).subject = Some((p.clone(), dress, StudioView::default()));
        assert!(store.portraits.contains_key(&1));
        assert!(!store.portraits.contains_key(&2));
        assert_eq!(store.portraits.len(), PORTRAITS);
        let mut other = p.clone();
        other.age += 1;
        store.move_portrait(0, 200, &other, dress);
        assert!(!store.portraits.contains_key(&200));
        // A discarded family in the studio reserved 200 but never moved in.
        store.sitting(200).subject = Some((other.clone(), dress, StudioView::default()));
        store.move_portrait(0, 200, &p, dress);
        assert!(store.portraits[&200].depicts(&p, dress));
        assert!(!store.portraits.contains_key(&PREVIEW));
        assert!(store.portraits[&200].subject.is_some());
        assert!(!store.portrait_ready(200));
    }
    fn resident(i: usize) -> Profile {
        let mut bio = Profile::new(
            &mut Dice(135490 + i as u32 * 77),
            [24, 33, 8, 45, 28, 15, 3, 71][i % 8],
        );
        bio.look.closet[0].hat = if i % 16 >= 12 {
            Hat::ALL[i % 16 - 11]
        } else {
            Hat::None
        };
        bio
    }
    /// One picture for each number, painted side by side.
    pub(super) fn paint_all(
        count: usize,
        f: impl Fn(usize) -> ColorImage + Sync + Send,
    ) -> Vec<ColorImage> {
        use rayon::prelude::*;
        (0..count).into_par_iter().map(f).collect()
    }
    fn face_pic(
        bio: &Profile,
        pose: Pose,
        view: StudioView,
        size: [usize; 2],
        zoom: f32,
    ) -> ColorImage {
        let m = body(bio, Attire::Casual, pose);
        let rot = Quat::from_rotation_x(0.02) * yaw(view.angle);
        let f = m.figure.as_ref().unwrap();
        let j = f.joints[figure::rig::HEAD];
        let at = j.at(Vec3::from_slice(&f.tone.head)) * f.scale;
        picture(
            &m,
            rot,
            size,
            Some((at + Vec3::Y * 0.002, 0.34 * zoom * f.scale.y)),
        )
    }
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn people_faces() {
        let faces = paint_all(24, |i| {
            let view = StudioView {
                angle: [0., 0.421, -0.301, -0.074][i % 4],
                close: true,
            };
            face_pic(&resident(i), Pose::default(), view, [360, 360], 1.)
        });
        sheet("faces", &faces, 6);
    }
    /// The same few people large enough to judge skin, lids and lips.
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn people_portraits() {
        let cast = [(27, 15), (34, 85), (8, 40), (70, 60), (22, 30), (45, 70)];
        let faces = paint_all(6, |i| {
            let (age, frame) = cast[i];
            let mut bio = Profile::new(&mut Dice(4100 + i as u32), age);
            let mut f = bio.look.features();
            f.frame = frame;
            bio.look.face = Some(f);
            bio.look.skin = crate::life::people::SKIN[[2, 5, 4, 1, 7, 3][i]];
            bio.look.glasses = crate::life::people::Glasses::None;
            let view = StudioView {
                angle: [0.12, -0.5, 0.35, -0.2, 0.55, 0.][i],
                close: true,
            };
            face_pic(&bio, Pose::default(), view, [720, 720], 0.86)
        });
        sheet("portraits", &faces, 3);
    }
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn people_outfits() {
        let bodies = paint_all(24, |i| {
            let view = StudioView {
                angle: [0., 0.421, -0.301, -0.074][i % 4],
                close: false,
            };
            portrait_pic(&resident(i), Attire::Casual, view, [230, 460])
        });
        sheet("outfits", &bodies, 8);
    }
    /// The same two heads from several sides, without hair.
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn people_heads() {
        use crate::life::people::Emotion::*;
        let heads = paint_all(12, |i| {
            let who = i / 3;
            let mut bio = Profile::new(&mut Dice(900 + who as u32), [30, 32, 8, 71][who]);
            let mut f = bio.look.features();
            f.frame = [22, 78, 40, 60][who];
            bio.look.face = Some(f);
            bio.look.hair = Hair::Bald;
            bio.look.skin = crate::life::people::SKIN[[2, 4, 3, 1][who]];
            bio.look.beard = crate::life::people::FacialHair::None;
            bio.look.glasses = crate::life::people::Glasses::None;
            let view = StudioView {
                angle: [0., 0.7, QUARTER][i % 3],
                close: true,
            };
            face_pic(&bio, Pose::default(), view, [420, 420], 0.9)
        });
        sheet("heads", &heads, 6);
        let mouths = paint_all(4, |i| {
            let mut bio = Profile::new(&mut Dice(900), 30);
            bio.look.skin = crate::life::people::SKIN[2];
            let m = body(
                &bio,
                Attire::Casual,
                Pose {
                    emotion: [Neutral, Happy, Surprised, Embarrassed][i],
                    ..Default::default()
                },
            );
            let f = m.figure.as_ref().unwrap();
            let at = f.joints[figure::rig::HEAD]
                .at(Vec3::from_slice(&f.tone.head) + vec3(0., -0.055, 0.07));
            let rot = yaw([0.5, -0.4, 0.3, 0.5][i]);
            picture(&m, rot, [480, 480], Some((at * f.scale, 0.1)))
        });
        sheet("mouths", &mouths, 4);
    }
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn people_moods() {
        use crate::life::people::Emotion::*;
        let all = [
            Neutral,
            Happy,
            Sad,
            Angry,
            Afraid,
            Embarrassed,
            Flirty,
            Focused,
            Bored,
            Tired,
            Disgusted,
            Surprised,
        ];
        let pics = paint_all(24, |i| {
            let mut bio = Profile::new(&mut Dice([4417, 4431][i / 12]), 29);
            bio.look.glasses = crate::life::people::Glasses::None;
            let view = StudioView {
                angle: if i % 2 == 0 { 0.16 } else { -0.22 },
                close: true,
            };
            let pose = Pose {
                emotion: all[i % 12],
                ..Default::default()
            };
            face_pic(&bio, pose, view, [360, 360], 0.86)
        });
        sheet("moods", &pics, 6);
    }
    /// The same few people going about their day.
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn people_poses() {
        use crate::life::action::Act;
        let mut dice = Dice(88);
        let acts = [
            (None, Support::Feet),
            (None, Support::Feet),
            (None, Support::Feet),
            (None, Support::Feet),
            (Some(Act::Chat), Support::Feet),
            (Some(Act::Joke), Support::Feet),
            (Some(Act::Argue), Support::Feet),
            (Some(Act::Flirt), Support::Feet),
            (Some(Act::Read), Support::Chair),
            (Some(Act::Rest), Support::Chair),
            (Some(Act::Eat), Support::Feet),
            (Some(Act::Dance), Support::Feet),
            (Some(Act::Clean), Support::Feet),
            (Some(Act::Propose), Support::Feet),
            (Some(Act::Sorry), Support::Feet),
            (Some(Act::Hug), Support::Feet),
            (Some(Act::Workout), Support::Feet),
            (Some(Act::Call), Support::Feet),
            (Some(Act::Birthday), Support::Feet),
            (Some(Act::Sleep), Support::Bed),
            (None, Support::Feet),
        ];
        let jobs: Vec<_> = acts
            .into_iter()
            .enumerate()
            .flat_map(|(i, (act, support))| {
                let bio = Profile::new(&mut dice, [31, 26, 44, 67, 9, 38][i % 6]);
                (0..if i + 1 == acts.len() { 4 } else { 1 })
                    .map(move |walk| (i, act, support, bio.clone(), walk))
            })
            .collect();
        let draw = |k: usize, near: bool| {
            let (i, act, support, bio, walk) = &jobs[k];
            let (i, act, support, walk) = (*i, *act, *support, *walk);
            {
                let m = body(
                    bio,
                    Attire::Casual,
                    Pose {
                        act,
                        support,
                        beat: 7.3 + i as f32 * 3.1 + walk as f32 * 1.6,
                        walk: f32::from(i + 1 == acts.len()),
                        manner: i as u32,
                        ..Default::default()
                    },
                );
                let rot = Quat::from_rotation_x(0.2) * yaw([-0.5, 0.45, -0.2][i % 3]);
                let crop = Some((
                    vec3(
                        0.,
                        if matches!(support, Support::Feet) {
                            0.87
                        } else {
                            0.3
                        },
                        0.,
                    ),
                    2.1,
                ));
                if near {
                    let f = m.figure.as_ref().unwrap();
                    let at = f.joints[figure::rig::CHEST].at(vec3(0., 1.45, 0.)) * f.scale;
                    return picture(&m, rot, [480, 560], Some((at, 0.75)));
                }
                picture(&m, rot, [270, 440], crop)
            }
        };
        sheet("acting", &paint_all(jobs.len(), |k| draw(k, false)), 8);
        let near = [2, 5, 7, 12, 16, 17, 10, 15];
        sheet("busts", &paint_all(near.len(), |k| draw(near[k], true)), 4);
    }
    /// As close as the wardrobe gets.
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn people_close() {
        let close = paint_all(6, |i| {
            let bio = Profile::new(&mut Dice(501 + i as u32 * 7), [27, 35, 52, 6, 16, 73][i]);
            let view = StudioView {
                angle: if i % 2 == 0 { -0.3 } else { 0.25 },
                close: true,
            };
            portrait_pic(&bio, Attire::Casual, view, [600, 600])
        });
        sheet("close", &close, 3);
    }
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn furniture_prints() {
        let to =
            |c: Vec3| Color32::from_rgb((c.x * 255.) as u8, (c.y * 255.) as u8, (c.z * 255.) as u8);
        let base = |i: usize| finish([9, 21, 15, 3, 11, 24, 19, 5, 12, 20][i % 10]).color();
        let cloth: Vec<_> = (0..prints::CLOTHS)
            .map(|n| {
                let at = |i: usize| vec2((i % 220) as f32, (i / 220) as f32) / 220. * 0.4;
                let pixels = (0..220 * 220).map(|i| to(prints::fabric(base(n), n as u8, at(i))));
                ColorImage::new([220, 220], pixels.collect())
            })
            .collect();
        sheet("cloth", &cloth, 8);
        let art: Vec<_> = (0..prints::ARTS)
            .map(|n| {
                let at = |i: usize| vec2((i % 220) as f32 + 0.5, 219.5 - (i / 220) as f32) / 220.;
                let pixels = (0..220 * 220).map(|i| to(prints::art(base(n), n, at(i))));
                ColorImage::new([220, 220], pixels.collect())
            })
            .collect();
        sheet("art", &art, 8);
    }
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn furniture_shapes() {
        let pics: Vec<_> = Solid::ALL
            .into_iter()
            .map(|s| {
                let mut m = Model::default();
                m.part(s, [0., 0.5, 0.], [1., 1., 1.], finish(9).kind(4));
                picture(
                    &m,
                    Quat::from_rotation_x(0.371) * yaw(-0.546),
                    [220, 220],
                    None,
                )
            })
            .collect();
        sheet("shapes", &pics, 8);
    }
    #[test]
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn furniture_lineup() {
        let finishes = [9, 3, 0, 13, 24, 20, 27, 11, 8];
        // `ONLY=Keg,Bust` paints just those, larger.
        if let Ok(only) = std::env::var("ONLY") {
            let few: Vec<usize> = (0..SHOP.len())
                .filter(|&i| only.split(',').any(|n| n == format!("{:?}", SHOP[i])))
                .collect();
            let pics = paint_all(few.len(), |i| {
                product_pic(SHOP[few[i]], finishes[few[i] % 9], [350, 280])
            });
            return sheet("only", &pics, 5);
        }
        let pics = paint_all(SHOP.len(), |i| {
            product_pic(SHOP[i], finishes[i % 9], [230, 184])
        });
        for (j, chunk) in pics.chunks(48).enumerate() {
            sheet(&format!("stock{j}"), chunk, 8);
        }
    }
}
