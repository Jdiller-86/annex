use super::*;

const BED: f32 = 0.038;
const FURROWS: f32 = 9.1;
const ORCHARD: f32 = 9.2;
const VINEYARD: f32 = 9.3;

impl Kit<'_> {
    pub(super) fn plant_field(&mut self, x: Range<f32>, z: Range<f32>, kind: usize, plot: u32) {
        let (w, d) = (x.end - x.start, z.end - z.start);
        let (cx, cz) = (x.start + w * 0.5, z.start + d * 0.5);
        let shift = 3400 * plot;
        let pick =
            |colors: &[u32]| color(colors[(self.r(20 + shift) * colors.len() as f32) as usize]);
        let field = match kind {
            1 => pick(&[0x8f784c, 0x917143, 0x96a15b]),
            2 => pick(&[0xa27d53, 0xa6815c, 0x9b8349]),
            3 => pick(&[0xc8aa62, 0xb59f58, 0xceb46b, 0xb59b53]),
            4 => pick(&[0x7c9b41, 0x90ac52, 0xa4ac4e, 0x618539]),
            _ => pick(&[0xb3a645, 0xd4b454, 0xc99545, 0x849744, 0x97a552]),
        };
        // The furrows in the existing field material run along local Z.
        // Turn the soil along with the trellises or the cut hay.
        let crosswise = kind == 2 || (kind == 3 && plot == 1);
        // Crop colour is land cover. Keep the ground even after individual
        // rows are subpixel, with the same row pitches in the far material.
        self.block(
            vec3(cx, 0., cz),
            if crosswise {
                vec3(d, BED, w)
            } else {
                vec3(w, BED, d)
            },
            field,
            match kind {
                0 | 4 => FURROWS,
                1 => ORCHARD,
                2 => VINEYARD,
                _ => FIELD,
            },
            FAR,
        );
        self.parts.last_mut().unwrap().mount = Mount::Paint;
        if crosswise {
            self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::FRAC_PI_2;
        }

        match kind {
            1 => {
                // Space trees evenly between turning areas, keeping the trunks
                // on the mulched strips and their crowns clear of the lane.
                let cols = (w / 6.2).floor();
                let rows = (d / 6.05).floor();
                for i in 0..cols as u32 {
                    let px = x.start + (i as f32 + 0.5) * w / cols;
                    self.block(
                        vec3(px, BED, cz),
                        vec3(3.74, 0.048, d),
                        color(0x688443),
                        FIELD,
                        BLOCK,
                    );
                    for j in 0..rows as u32 {
                        let salt = shift + 510 + i * 41 + j;
                        let pz = z.start + (j as f32 + 0.5) * d / rows;
                        let h = 3.6 + self.r(salt) * 1.5;
                        let size = 3.87 + self.r(salt + 19) * 0.82;
                        self.piece(
                            Shape::Crown,
                            vec3(px, BED + 0.048, pz),
                            vec3(size, h, size),
                            color(0x73933e) * (0.82 + self.r(salt + 11) * 0.24),
                            1.,
                            BLOCK,
                        );
                        self.parts.last_mut().unwrap().data.origin[3] +=
                            self.r(salt + 24) * std::f32::consts::TAU;
                    }
                }
            }
            2 => {
                let rows = (d / 3.85).floor();
                let spans = ((w - 1.2) / 16.).ceil() as u32;
                for i in 0..rows as u32 {
                    let pz = z.start + (i as f32 + 0.5) * d / rows;
                    self.block(
                        vec3(cx, BED, pz),
                        vec3(w - 1.2, 1.57, 1.25),
                        color(0x527637) * (0.87 + self.r(shift + 134 + i) * 0.26),
                        VINES,
                        BLOCK,
                    );
                    for j in 0..=spans {
                        let px = x.start + 0.6 + j as f32 * (w - 1.2) / spans as f32;
                        self.block(
                            vec3(px, BED, pz),
                            vec3(0.14, 1.89, 0.15),
                            color(0x775c38),
                            PLASTER,
                            CLOSE,
                        );
                    }
                }
            }
            3 => {
                // Keep a full bale radius inside each cell, even where a
                // street upgrade has shortened the last windrow.
                let cols = (w / 13.).round().max(1.) as u32;
                let rows = (d / 14.).round().max(1.) as u32;
                let step = glam::vec2(w / cols as f32, d / rows as f32);
                for i in 0..cols * rows {
                    let salt = shift + i * 13;
                    let px = x.start
                        + (i % cols) as f32 * step.x
                        + 1.3
                        + (step.x - 2.6) * self.r(640 + salt);
                    let pz = z.start
                        + (i / cols) as f32 * step.y
                        + 1.3
                        + (step.y - 2.6) * self.r(769 + salt);
                    let bale = vec3(px, BED, pz);
                    self.tube(bale, 1.73, 1.44, color(0xe2c483), HAY, STREET);
                    self.tube(
                        bale + Vec3::Y * 0.64,
                        1.75,
                        0.087,
                        color(0x866846),
                        PLASTER,
                        CLOSE,
                    );
                }
            }
            _ => {
                let count = (w / 2.26).floor();
                let height = if kind == 4 { 0.78 } else { 1.11 } + 0.39 * self.r(95 + shift);
                for i in 0..count as u32 {
                    let px = x.start + (i as f32 + 0.5) * w / count;
                    let at = vec3(px, BED, cz);
                    let tint = field * (0.83 + 0.25 * self.r(shift + 113 + i));
                    self.piece(
                        Shape::CropRow,
                        at,
                        vec3(
                            1.54,
                            height * (0.91 + 0.17 * self.r(shift + 152 + i)),
                            d - 0.6,
                        ),
                        tint,
                        1.6,
                        119.,
                    );
                    if i % 2 == 1 {
                        self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::PI;
                    }
                }
            }
        }
    }
}
