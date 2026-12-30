//! Render directly from the shared solids into small, cached, transparent
//! egui textures. No GPU readbacks, asset files or second scene to keep in
//! sync with a recoloured chair or a character getting a haircut.
use super::*;
use crate::life::{
    catalogue::Place,
    people::{Attire, Profile},
};
use egui::{Color32, ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use glam::{Mat3, Vec2, vec2};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StudioView {
    pub angle: f32,
    pub close: bool,
}
impl Default for StudioView {
    fn default() -> Self {
        Self {
            angle: -0.153,
            close: false,
        }
    }
}
#[derive(Default)]
pub struct ImageStore {
    products: HashMap<(Product, u8), TextureHandle>,
    portraits: HashMap<u64, (Profile, Attire, TextureHandle)>,
    dressing: Option<(Profile, Attire, StudioView, TextureHandle)>,
}
impl ImageStore {
    pub fn product(&mut self, ctx: &Context, id: Product, swatch: u8) -> TextureId {
        if self.products.len() > 448 {
            self.products.clear();
        }
        self.products
            .entry((id, swatch))
            .or_insert_with(|| {
                let pic = product_pic(id, swatch, [168, 124]);
                ctx.load_texture(id.spec().name, pic, TextureOptions::LINEAR)
            })
            .id()
    }
    pub fn portrait(&mut self, ctx: &Context, key: u64, bio: &Profile, dress: Attire) -> TextureId {
        if self.portraits.len() > 84 {
            self.portraits.clear();
        }
        let img = self.portraits.entry(key).or_insert_with(|| {
            let v = StudioView {
                angle: -0.165,
                close: true,
            };
            let pic = portrait_pic(bio, dress, v, [156, 156]);
            (
                bio.clone(),
                dress,
                ctx.load_texture("Portrait", pic, TextureOptions::LINEAR),
            )
        });
        if img.0 != *bio || img.1 != dress {
            img.0 = bio.clone();
            img.1 = dress;
            img.2.set(
                portrait_pic(
                    bio,
                    dress,
                    StudioView {
                        angle: -0.165,
                        close: true,
                    },
                    [156, 156],
                ),
                TextureOptions::LINEAR,
            );
        }
        img.2.id()
    }
    pub fn dress(
        &mut self,
        ctx: &Context,
        bio: &Profile,
        dress: Attire,
        view: StudioView,
    ) -> TextureId {
        let size = if view.close { [640, 640] } else { [480, 912] };
        let img = self.dressing.get_or_insert_with(|| {
            let pic = portrait_pic(bio, dress, view, size);
            (
                bio.clone(),
                dress,
                view,
                ctx.load_texture("Wardrobe", pic, TextureOptions::LINEAR),
            )
        });
        if img.0 != *bio || img.1 != dress || img.2 != view {
            img.0 = bio.clone();
            img.1 = dress;
            img.2 = view;
            img.3
                .set(portrait_pic(bio, dress, view, size), TextureOptions::LINEAR);
        }
        img.3.id()
    }
}
fn portrait_pic(bio: &Profile, dress: Attire, view: StudioView, size: [usize; 2]) -> ColorImage {
    let m = body(bio, dress, Pose::default());
    let angle = if view.close { 0.026 } else { 0.078 };
    let rot = Quat::from_rotation_x(angle) * yaw(view.angle);
    let k = stature(bio);
    let extra = match bio.stage() {
        crate::life::people::Stage::Toddler => 1.43,
        crate::life::people::Stage::Child => 1.18,
        _ => 1.,
    };
    let crop = if view.close {
        Some((vec3(0., (1.59 - 0.027 * extra) * k, 0.), 0.588 * k * extra))
    } else {
        None
    };
    picture(&m, rot, size, crop)
}
fn product_pic(id: Product, swatch: u8, size: [usize; 2]) -> ColorImage {
    let item = Model::furniture(id, swatch, true, 100);
    let angles = match id.spec().form.place() {
        Place::Wall => (0.126, -0.19),
        Place::Flat => (0.827, -0.31),
        _ => (0.371, -0.546),
    };
    picture(
        &item,
        Quat::from_rotation_x(angles.0) * yaw(angles.1),
        size,
        None,
    )
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// The same painted cloth as `garment` in room.wgsl.
fn garment(base: Vec3, at: Vec3, cell: Vec3, facing: f32, trouser: bool) -> Vec3 {
    let turn = at.x.atan2(at.z);
    let ends = ((cell.y - 0.5).abs() * 2.).powf(2.2);
    let gather = (at.y * 92. + 2.3 * (turn * 2. + at.y * 13.).sin() + at.x * 31.).sin();
    let hang = (turn * 5. + at.y * 7. + 1.6 * (at.y * 11.).sin()).sin();
    let mut c = base * (1. + 0.13 * gather * ends + 0.055 * hang * (1. - ends));
    if trouser {
        let front = (-(turn * 1.7).powi(2)).exp();
        c = c.lerp(c * 1.17 + 0.012, front * 0.5);
        c *= 1. - 0.24 * (1. - smooth(0., 0.09, (turn.abs() - QUARTER).abs()));
    }
    c *= vec3(0.66, 0.64, 0.69).lerp(Vec3::splat(1.05), smooth(0.03, 0.76, facing));
    c * (0.89 + 0.13 * smooth(0., 0.7, cell.y))
}
fn skin_falloff(facing: f32) -> Vec3 {
    vec3(0.75, 0.66, 0.66).lerp(Vec3::splat(1.03), smooth(0.04, 0.7, facing))
}
/// The same painted face as `complexion` in room.wgsl.
fn complexion(base: Vec3, l: Vec3, facing: f32) -> Vec3 {
    let spot = |x: f32, y: f32| (-(x * x + y * y)).exp();
    let front = smooth(0.01, 0.07, l.z);
    let x = l.x.abs();
    let socket = spot((x - 0.047) / 0.031, (l.y - 0.004) / 0.021);
    let cheek = spot((x - 0.064) / 0.03, (l.y + 0.047) / 0.026);
    let side = spot((x - 0.02) / 0.009, (l.y + 0.024) / 0.034);
    let chin = spot(l.x / 0.026, (l.y + 0.097) / 0.008);
    let mut c = base * Vec3::ONE.lerp(vec3(0.76, 0.67, 0.65), socket * 0.72 * front);
    c *= Vec3::ONE.lerp(vec3(1.05, 0.84, 0.80), cheek * 0.45 * front);
    c *= 1. - 0.17 * side * front - 0.16 * chin * front;
    c * skin_falloff(facing)
}

fn picture(m: &Model, view: Quat, [w, h]: [usize; 2], crop: Option<(Vec3, f32)>) -> ColorImage {
    let (width, height) = (w * 2, h * 2);
    let size = vec2(width as f32, height as f32);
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
        (
            (max + min) * 0.5,
            (size / (max - min).max(Vec2::splat(0.014))).min_element() * 0.937,
        )
    };
    let look = Vec3::new(1., -1., 1.);
    let translation = (size * 0.5 - origin * vec2(1., -1.) * scale).extend(0.);
    let mut depth = vec![f32::NEG_INFINITY; width * height];
    let mut color = vec![Vec3::ZERO; width * height];
    let key = vec3(-0.49, 0.727, 0.481);
    let soft = vec3(0.81, -0.109, 0.574);
    let back = vec3(0.724, 0.511, -0.475);
    let gloss = (key + Vec3::Z).normalize();
    for part in &m.parts {
        let rotate = view * part.rot;
        let center = view * part.at * look * scale + translation;
        let extents = Mat3::from_quat(rotate).abs() * part.size * (scale * 0.5);
        if center.x + extents.x < 0.
            || center.y + extents.y < 0.
            || center.x - extents.x > size.x
            || center.y - extents.y > size.y
        {
            continue;
        }
        let k = part.paint.1;
        let glossiness = match k {
            3 | 4 | 5 | 10 => 0.36,
            8 | PORTRAIT => 0.042,
            9 => 0.147,
            6 => 0.182,
            _ => 0.023,
        };
        let albedo = part.paint.color();
        let project = Mat3::from_diagonal(look * scale)
            * Mat3::from_quat(rotate)
            * Mat3::from_diagonal(part.size);
        let normals = Mat3::from_quat(rotate) * Mat3::from_diagonal(part.size.recip());
        for t in part.kind.triangles() {
            let [a, b, c] = t.points.map(|v| center + project * v);
            let edge_a = (b - a).truncate();
            let edge_b = (c - a).truncate();
            let area = edge_a.perp_dot(edge_b);
            if area >= -1e-6 {
                continue;
            }
            let min = a.min(b).min(c).truncate().max(Vec2::ZERO).as_uvec2();
            let max = a
                .max(b)
                .max(c)
                .truncate()
                .ceil()
                .min(size)
                .max(Vec2::ZERO)
                .as_uvec2();
            if max.x <= min.x || max.y <= min.y {
                continue;
            }
            let [n0, n1, n2] = t.normals.map(|n| (normals * n).normalize_or(Vec3::Z));
            let slope = vec2(edge_b.y, -edge_a.y) / area;
            for y in min.y..max.y {
                let e = vec2(min.x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                let mut bary = vec2(e.perp_dot(edge_b), edge_a.perp_dot(e)) / area;
                for x in min.x..max.x {
                    let u = bary.x;
                    let v = bary.y;
                    let r = 1. - u - v;
                    bary += slope;
                    if u < 0. || v < 0. || r < 0. {
                        continue;
                    }
                    let i = y as usize * width + x as usize;
                    let z = a.z * r + b.z * u + c.z * v;
                    if z <= depth[i] {
                        continue;
                    }
                    depth[i] = z;
                    let n = (n0 * r + n1 * u + n2 * v).normalize_or(Vec3::Z);
                    let skin = k == 8 || k == PORTRAIT;
                    let lambert = n.dot(key) * 0.5 + 0.5;
                    let fill = n.dot(soft).max(0.);
                    let rim = n.dot(back).max(0.);
                    let diffuse = if skin {
                        0.62 + 0.535 * lambert
                    } else {
                        0.533 + 0.66 * lambert
                    };
                    let shine = n.dot(gloss).max(0.);
                    let shine = shine * shine;
                    let shine = shine * shine;
                    let shine = shine * shine;
                    let spec = shine * shine * glossiness;
                    let warm = vec3(1., 0.962, 0.905);
                    let cell =
                        t.points[0] * r + t.points[1] * u + t.points[2] * v + Vec3::splat(0.5);
                    let albedo = match k {
                        SHIRT | TROUSER => {
                            garment(albedo, (cell - 0.5) * part.size, cell, n.z, k == TROUSER)
                        }
                        PORTRAIT => complexion(albedo, (cell - 0.5) * part.size, n.z),
                        8 => albedo * skin_falloff(n.z),
                        _ => albedo,
                    };
                    let hue = albedo * (diffuse * warm + vec3(0.058, 0.096, 0.151) * fill);
                    let edge = if matches!(k, SHIRT | TROUSER | PORTRAIT) {
                        0.06
                    } else {
                        0.273
                    };
                    let lit = hue + warm * (spec + rim * rim * edge);
                    color[i] = match k {
                        1 => lit * (1. + 0.046 * ((cell.y + cell.z) * 87. + cell.x * 5.).sin()),
                        7 => albedo.lerp(Vec3::ONE, 0.24),
                        11 | 12 if (cell.z * 19.).sin() + (cell.x * 11.).cos() > 0.325 => {
                            lit.lerp(vec3(0.922, 0.815, 0.676), 0.407)
                        }
                        13 if cell.y < 0.25 + 0.08 * (cell.x * 8.).sin() => {
                            vec3(0.181, 0.351, 0.297)
                        }
                        13 => vec3(0.999, 0.669, 0.48).lerp(albedo, cell.y),
                        14 if cell.y < cell.x * 0.742 => vec3(0.121, 0.382, 0.358),
                        14 if cell.truncate().distance(Vec2::splat(0.5)) < 0.396 => {
                            vec3(0.899, 0.434, 0.267)
                        }
                        _ => lit,
                    };
                }
            }
        }
    }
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
                    if i >= width * 4 + 4
                        && i + width * 4 + 4 < width * height
                        && x > 1
                        && x + 2 < w
                    {
                        for j in [
                            i + 3,
                            i - 3,
                            i + width * 3,
                            i - width * 3,
                            i + width * 4 + 4,
                            i - width * 4 - 4,
                        ] {
                            let diff = depth[j] - z;
                            if diff > 2.1 && diff < scale * 0.17 {
                                shade -= 0.041;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{
        catalogue::SHOP,
        people::{Dice, Hair, Hat, Shirt},
    };
    fn sheet(name: &str, pics: &[ColorImage], cols: usize) {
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
    #[ignore = "Writes an art review sheet under artifacts/life"]
    fn wardrobe_and_furniture_lineup() {
        let mut dice = Dice(135490);
        let mut faces = vec![];
        let mut bodies = vec![];
        for i in 0..16 {
            let mut bio = Profile::new(&mut dice, [2, 10, 13, 19, 24, 50, 61, 71][i % 8]);
            bio.look.hair = Hair::ALL[i];
            bio.look.closet[0].top = Shirt::ALL[i % 11];
            bio.look.closet[0].hat = if i >= 12 { Hat::ALL[i - 11] } else { Hat::None };
            let view = StudioView {
                angle: [0., 0.421, -0.301, -0.074][i % 4],
                close: true,
            };
            faces.push(portrait_pic(&bio, Attire::Casual, view, [294, 294]));
            bodies.push(portrait_pic(
                &bio,
                Attire::Casual,
                StudioView {
                    close: false,
                    ..view
                },
                [198, 383],
            ));
        }
        sheet("faces", &faces, 4);
        sheet("outfits", &bodies, 8);
        for (j, chunk) in SHOP.chunks(80).enumerate() {
            let products = chunk
                .iter()
                .enumerate()
                .map(|(i, &p)| product_pic(p, [9, 3, 0, 13, 24, 20, 27, 11, 8][i % 9], [167, 123]))
                .collect::<Vec<_>>();
            sheet(&format!("stock{j}"), &products, 8);
        }
    }
}
