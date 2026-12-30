//! The dressing room has one small sheet of samples from the same art
//! as the residents. Previewing the full catalogue never queues dozens
//! of extra sculptures when the player opens a tab.
use super::*;
use crate::life::people::PORTRAITS;
use crate::life::people::{Bottom, FacialHair, Glasses, Hair, Hat, Print, Rgb, Shirt, Shoe};
use std::sync::LazyLock;

const COLS: usize = 8;
const CELL: usize = 192;
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sample {
    Contour(usize),
    Hair(Hair),
    Beard(FacialHair),
    Frames(Glasses),
    Top(Shirt),
    Legs(Bottom),
    Feet(Shoe),
    Hat(Hat),
    Earrings,
    Watch,
    Necklace,
}
static SHEET: LazyLock<Vec<Sample>> = LazyLock::new(|| {
    let mut all = Vec::new();
    all.extend(Hair::ALL.iter().copied().map(Sample::Hair));
    all.extend(FacialHair::ALL.iter().copied().map(Sample::Beard));
    all.extend(Glasses::ALL.iter().copied().map(Sample::Frames));
    all.extend(Shirt::ALL.iter().copied().map(Sample::Top));
    all.extend(Bottom::ALL.iter().copied().map(Sample::Legs));
    all.extend(Shoe::ALL.iter().copied().map(Sample::Feet));
    all.extend(Hat::ALL.iter().copied().map(Sample::Hat));
    all.extend([Sample::Earrings, Sample::Watch, Sample::Necklace]);
    all.extend((0..PORTRAITS.len()).map(Sample::Contour));
    all
});

fn gallery() -> ColorImage {
    let mut reader = png::Decoder::new(std::io::Cursor::new(include_bytes!("wardrobe.png")))
        .read_info()
        .expect("wardrobe sheet");
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut rgba).unwrap();
    let size = [frame.width as usize, frame.height as usize];
    assert_eq!(size, [COLS * CELL, SHEET.len().div_ceil(COLS) * CELL]);
    assert!(
        reader
            .info()
            .uncompressed_latin1_text
            .iter()
            .any(|c| c.keyword == "Samples" && c.text == format!("{:?}", *SHEET)),
        "Regenerate the wardrobe sheet after changing the available styles"
    );
    ColorImage::from_rgba_unmultiplied(size, &rgba)
}
/// Keep a single dye combination resident even after a long slider drag.
pub(super) struct Cuttings {
    key: (Rgb, Rgb, bool),
    texture: TextureHandle,
}
impl ImageStore {
    pub fn cloth(
        &mut self,
        ctx: &Context,
        style: Print,
        base: Rgb,
        accent: Rgb,
        top: bool,
    ) -> (TextureId, egui::Rect) {
        const W: usize = 116;
        const H: usize = 76;
        let key = (base, accent, top);
        if self.swatches.as_ref().is_none_or(|s| s.key != key) {
            let size = [4 * W, Print::ALL.len().div_ceil(4) * H];
            let mut rgb = vec![0; size[0] * size[1] * 3];
            for (k, &item) in Print::ALL.iter().enumerate() {
                if !item.fits(top) {
                    continue;
                }
                let paint = figure::cutting(base, accent, item, top);
                for j in 0..H {
                    let start = ((k / 4 * H + j) * size[0] + (k % 4) * W) * 3;
                    for i in 0..W {
                        let pixel = paint((i as f32 + 0.5) / W as f32, (j as f32 + 0.5) / H as f32);
                        rgb[start + i * 3..start + i * 3 + 3].copy_from_slice(&pixel);
                    }
                }
            }
            let texture = ctx.load_texture(
                "Fabric",
                ColorImage::from_rgb(size, &rgb),
                TextureOptions::LINEAR,
            );
            self.swatches = Some(Cuttings { key, texture });
        }
        let sheet = &self.swatches.as_ref().unwrap().texture;
        let k = style as usize;
        let p = egui::vec2((k % 4 * W) as f32, (k / 4 * H) as f32);
        let uv = |x, y| ((p + egui::vec2(x, y)) / sheet.resolution_vec2()).to_pos2();
        (
            sheet.id(),
            egui::Rect::from_min_max(uv(0.5, 0.5), uv(W as f32 - 0.5, H as f32 - 0.5)),
        )
    }

    pub fn sample(&mut self, ctx: &Context, s: Sample) -> (TextureId, egui::Rect) {
        let tex = self
            .samples
            .get_or_insert_with(|| ctx.load_texture("Wardrobe", gallery(), TextureOptions::LINEAR));
        let i = SHEET.iter().position(|k| *k == s).expect("sampled design");
        // Inset by half a source pixel to avoid bleeding from adjacent samples.
        let origin = egui::vec2((i % COLS * CELL) as f32, (i / COLS * CELL) as f32);
        let uv = |d: f32| ((origin + egui::Vec2::splat(d)) / tex.resolution_vec2()).to_pos2();
        (
            tex.id(),
            egui::Rect::from_min_max(uv(0.5), uv(CELL as f32 - 0.5)),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::people::{Dice, Features};
    use figure::{BOTTOM, LEATHER, PLAIN, TOP, TRIM};
    use std::sync::Arc;

    #[test]
    fn every_style_has_an_identifiable_picture() {
        let atlas = gallery();
        let mut seen = std::collections::HashSet::new();
        for (i, sample) in SHEET.iter().enumerate() {
            let origin = (i % COLS) * CELL + (i / COLS) * CELL * CELL * COLS;
            let mut tile = Vec::new();
            for y in 0..CELL {
                let start = origin + y * CELL * COLS;
                tile.extend_from_slice(&atlas.pixels()[start..start + CELL]);
            }
            let visible = tile.iter().filter(|p| p.a() > 100).count();
            assert!(visible > CELL * CELL / 28, "missing sample {sample:?}");
            assert!(seen.insert(tile), "duplicate sample {sample:?}");
        }
    }
    /// Garments on invisible dress forms. Only triangles from the chosen
    /// piece remain, including the buttons, seams and shoelaces.
    fn garment(m: &mut Model, select: impl Fn(u8, Vec3) -> bool) {
        let f = m.figure.as_mut().unwrap();
        let source = &f.sculpture.near;
        let mut near = figure::Mesh {
            points: source.points.clone(),
            indices: vec![],
        };
        for tri in source.indices.as_chunks::<3>().0 {
            let p = source.points[tri[0] as usize];
            if select(p.paint[3], Vec3::from(p.at)) {
                near.indices.extend(tri);
            }
        }
        f.sculpture = Arc::new(figure::Sculpture {
            id: f.sculpture.id,
            rest: f.sculpture.rest,
            near,
            far: Default::default(),
        });
    }
    fn card(sample: Sample) -> ColorImage {
        let mut profile = Profile::new(&mut Dice(31019), 30);
        let a = &mut profile.look;
        a.skin = [188, 128, 89];
        a.hair_tint = [102, 61, 41];
        a.eye = [83, 96, 68];
        a.hair = Hair::Crop;
        a.glasses = Glasses::None;
        a.beard = FacialHair::None;
        a.height = 50;
        a.breadth = 50;
        a.build = 53;
        a.hips = 50;
        a.freckles = false;
        a.face = Some(Features::default());
        let outfit = &mut a.closet[0];
        outfit.main = [61, 116, 135];
        outfit.accent = [201, 137, 78];
        outfit.fabric = [62, 87, 121];
        outfit.footwear = [117, 73, 54];
        outfit.top = Shirt::Tee;
        outfit.bottom = Bottom::Jeans;
        outfit.hat = Hat::None;
        outfit.earrings = false;
        outfit.watch = false;
        outfit.necklace = false;
        let mut tilt = 0.051;
        let mut angle = -0.43;
        let mut at = vec3(0., 1.623, 0.01);
        let mut height = 0.335;
        match sample {
            Sample::Contour(i) => {
                // One clay study, no hairstyle or makeup to obscure the contour.
                a.eye = [81, 67, 60];
                a.skin = [206, 166, 129];
                a.lip = [171, 114, 91];
                a.hair_tint = [73, 54, 46];
                a.hair = Hair::Bald;
                a.blush = false;
                let mut features = a.features();
                PORTRAITS[i].1.apply(a, &mut features);
                a.face = Some(features);
                angle = -0.24;
                tilt = 0.018;
                at.y = 1.616;
                height = 0.296;
            }
            Sample::Hair(h) => {
                a.hair = h;
                angle = match h {
                    Hair::Bun | Hair::Pony | Hair::Braid | Hair::Twin => -1.24,
                    Hair::Long | Hair::Bob | Hair::Locks | Hair::Fade => -0.83,
                    Hair::Fringe => -0.15,
                    _ => -0.41,
                };
                match h {
                    Hair::Bun | Hair::Twin => {
                        at.y += 0.025;
                        height = 0.38;
                    }
                    Hair::Long | Hair::Locks | Hair::Braid | Hair::Pony => {
                        at.y -= 0.049;
                        at.z = -0.012;
                        height = 0.442;
                    }
                    _ => {}
                }
            }
            Sample::Beard(k) => {
                a.beard = k;
                a.face.as_mut().unwrap().frame = 78;
                at.y = 1.586;
                height = 0.236;
            }
            Sample::Frames(g) => {
                a.glasses = g;
                angle = -0.235;
                at.y = 1.599;
                height = 0.236;
            }
            Sample::Hat(h) => {
                outfit.hat = h;
                at.y += 0.021;
                height = 0.430;
            }
            Sample::Top(k) => {
                outfit.top = k;
                outfit.main = [
                    [174, 80, 56],
                    [122, 151, 174],
                    [195, 142, 66],
                    [64, 105, 99],
                    [107, 146, 159],
                    [72, 80, 113],
                    [147, 96, 66],
                    [190, 163, 114],
                    [158, 73, 58],
                    [35, 96, 123],
                    [149, 86, 117],
                ][k as usize];
                if k == Shirt::Overalls {
                    outfit.bottom = Bottom::Shorts;
                }
                angle = -0.214;
                at = vec3(0., 1.147, 0.);
                height = 0.81;
                if k == Shirt::Dress {
                    at.y = 0.962;
                    height = 1.21;
                }
                if k == Shirt::Coat {
                    at.y = 1.034;
                    height = 1.072;
                }
            }
            Sample::Legs(k) => {
                outfit.bottom = k;
                outfit.fabric = [
                    [59, 89, 130],
                    [90, 78, 80],
                    [173, 132, 84],
                    [84, 127, 114],
                    [174, 81, 49],
                    [115, 69, 98],
                    [82, 101, 117],
                ][k as usize];
                angle = -0.35;
                at = vec3(0., 0.535, 0.0);
                height = 1.048;
                if matches!(k, Bottom::Shorts | Bottom::Skirt) {
                    at.y = 0.736;
                    height = 0.634;
                }
            }
            Sample::Feet(k) => {
                outfit.shoes = k;
                outfit.bottom = Bottom::Shorts;
                angle = -1.026;
                tilt = 0.344;
                at = vec3(0., 0.094, 0.038);
                height = 0.440;
                if matches!(k, Shoe::Sneaker | Shoe::Trainer) {
                    outfit.footwear = [62, 94, 143];
                } else if k == Shoe::Socks {
                    outfit.footwear = [219, 201, 172];
                    outfit.accent = [52, 83, 94];
                }
            }
            Sample::Earrings => {
                outfit.earrings = true;
                angle = -1.239;
                at = vec3(-0.077, 1.584, -0.006);
                height = 0.116;
            }
            Sample::Watch => {
                outfit.watch = true;
            }
            Sample::Necklace => {
                outfit.necklace = true;
                angle = -0.172;
                at = vec3(0., 1.40, 0.072);
                height = 0.175;
            }
        }
        let mut m = body(&profile, Attire::Casual, Pose::default());
        match sample {
            Sample::Watch => {
                let dial = m.parts[2].at;
                let normal = (dial - m.parts[1].at).normalize();
                return picture(
                    &m,
                    Quat::from_rotation_arc(normal, Vec3::Z),
                    [CELL, CELL],
                    Some((dial, 0.091)),
                );
            }
            Sample::Top(k) => garment(&mut m, |kind, q| {
                matches!(kind, TOP | TRIM)
                    || kind == PLAIN && q.y > 0.72
                    || kind == BOTTOM && k == Shirt::Overalls && q.y > 0.93
            }),
            Sample::Legs(_) => garment(&mut m, |kind, q| {
                kind == BOTTOM || kind == TRIM && q.y < 0.945
            }),
            Sample::Feet(_) => garment(&mut m, |kind, q| {
                matches!(kind, LEATHER | PLAIN | TRIM) && q.y < 0.257
            }),
            _ => {}
        }
        picture(
            &m,
            Quat::from_rotation_x(tilt) * yaw(angle),
            [CELL, CELL],
            Some((at, height)),
        )
    }

    #[test]
    #[ignore = "Regenerate the wardrobe sheet in artifacts/life for inspection"]
    fn paint_wardrobe() {
        let (w, h) = (CELL * COLS, CELL * SHEET.len().div_ceil(COLS));
        let mut rgba = vec![0; w * h * 4];
        let cards = super::super::tests::paint_all(SHEET.len(), |i| card(SHEET[i]));
        for (i, pic) in cards.iter().enumerate() {
            let origin = (i % COLS) * CELL + (i / COLS) * CELL * w;
            for (j, c) in pic.pixels().iter().enumerate() {
                let p = 4 * (origin + j % CELL + j / CELL * w);
                rgba[p..p + 4].copy_from_slice(&c.to_srgba_unmultiplied());
            }
        }
        super::super::tests::sheet("wardrobe-review", &cards, COLS);
        let out = std::fs::File::create("artifacts/life/wardrobe.png").unwrap();
        let mut encoder = png::Encoder::new(out, w as u32, h as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .add_text_chunk("Samples".to_string(), format!("{:?}", *SHEET))
            .unwrap();
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&rgba)
            .unwrap();
    }
}
