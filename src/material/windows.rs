//! Fittings for spaces behind glazing. Each shop tenant
//! has two interchangeable window arrangements and two deeper backdrops.
//! Coordinates run up from the floor in a 128 by 128 bay. Leave a gutter
//! around every cell so the outermost filtered footprint stays inside.
mod halls;
mod rooms;
use super::{WIDTH, hash, random};

const BAY: usize = WIDTH / 8;
type Ink = [u8; 4];
const OAK: u32 = 0x976038;
const GOLD: u32 = 0xe9b968;
const IVORY: u32 = 0xffebc9;
const IRON: u32 = 0x342e2d;
const TRIM: u32 = 0x593729;
const JACKETS: [u32; 8] = [
    0xa44436, 0xe7bf71, 0x3b8b8a, 0x375272, 0xe0ccac, 0x725779, 0x768949, 0xbd6139,
];

struct Bay<'a> {
    sheet: &'a mut [Ink],
    offset: usize,
    seed: u32,
}

impl Bay<'_> {
    // Highlight the upper lip and darken the two returns. Ellipse strokes
    // have a curved profile. Unpainted texels are transparent black for
    // premultiplied mip filtering.
    fn shape(&mut self, rect: [i32; 4], colour: u32, curved: bool) {
        let [x, y, w, h] = rect;
        let [_, r, g, b] = colour.to_be_bytes();
        for row in y.max(5)..(y + h).min(123) {
            let v = (row - y) as f32 / h as f32;
            for col in x.max(5)..(x + w).min(123) {
                let u = (col - x) as f32 / w as f32;
                let gloss = if curved {
                    let reach = (2. * u - 1. + 1. / w as f32).powi(2)
                        + (2. * v - 1. + 1. / h as f32).powi(2);
                    if reach > 1. {
                        continue;
                    }
                    0.82 - 0.26 * reach + 0.46 * v - 0.25 * u
                } else if row == y + h - 1 {
                    1.13
                } else if (col == x + w - 1 || row == y) && w > 2 && h > 2 {
                    0.63
                } else {
                    0.81 + 0.18 * v + 0.064 * (1. - u)
                };
                let at = self.offset + row as usize * WIDTH + col as usize;
                let light = gloss + random(at as u32) * 0.075;
                self.sheet[at] = [
                    (r as f32 * light) as u8,
                    (g as f32 * light) as u8,
                    (b as f32 * light) as u8,
                    255,
                ];
            }
        }
    }
    fn board(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u32) {
        self.shape([x, y, w, h], colour, false);
    }
    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u32) {
        self.shape([x - w / 2, y - h / 2, w, h], colour, true);
    }
    fn draw(&mut self, n: i32) -> i32 {
        self.seed = hash(self.seed.wrapping_add(53));
        (self.seed % n as u32) as i32
    }
    fn pendant(&mut self, x: i32, y: i32) {
        self.board(x - 1, y, 2, 128 - y, IRON);
        self.oval(x, y - 6, 9, 9, 0xffe78a);
        self.oval(x, y, 24, 11, 0xa85a34);
        self.board(x - 13, y - 5, 26, 4, IVORY);
        self.board(x - 4, y + 4, 8, 4, GOLD);
    }
    fn leaves(&mut self, x: i32, y: i32, flowers: bool) {
        let accent = [0xed5955, 0xf3c047, 0xc58cce, 0xe4daaa][self.draw(4) as usize];
        for _ in 0..9 {
            let (dx, h) = (self.draw(31) - 15, 10 + self.draw(19));
            for j in 0..h {
                self.board(x + dx * j / h, y + j, 2, 1, 0x415326);
            }
            self.oval(x + dx, y + h, 9, 11, 0x78a946);
            if flowers {
                self.oval(x + dx, y + h + 4, 7, 6, accent);
                self.oval(x + dx, y + h + 4, 3, 3, IVORY);
            }
        }
        self.board(x - 8, y - 9, 16, 14, 0xbb6f4e);
        self.board(x - 10, y + 4, 20, 4, 0xe69d6b);
    }
    fn shelves(&mut self, label: usize, tall: bool) {
        let rows = if tall { 5 } else { 3 };
        self.board(9, 8, 110, 9 + rows * 18, TRIM);
        for row in 0..rows {
            let y = 14 + row * 18;
            self.board(8, y, 112, 3, OAK);
            let mut x = 13;
            while x < 110 {
                let mut colour = JACKETS[self.draw(8) as usize];
                let h = 8 + self.draw(7);
                let w = 5 + self.draw(4);
                if label == 8 {
                    self.board(x, y + 3, w - 1, h, colour);
                    self.board(x, y + h, w - 1, 1, GOLD);
                    self.board(x + 1, y + h - 2, w - 3, 1, IVORY);
                } else {
                    if label == 15 {
                        colour = if self.draw(2) == 0 {
                            0x62aca8
                        } else {
                            0x557ba9
                        };
                    }
                    self.board(x, y + 3, w, h - 2, colour);
                    self.board(x, y + 5, w, 4, IVORY);
                    self.board(x + 1, y + h + 1, w - 2, 2, GOLD);
                }
                x += w;
            }
        }
        self.board(6, 14 + rows * 18, 116, 3, GOLD);
    }
    fn baskets(&mut self, bakery: bool) {
        let fruit = [0xecbb32, 0xd34b30, 0x87ba43, 0xe79031, 0x815798];
        for (shelf, y) in [18, 40, 62].into_iter().enumerate() {
            self.board(10, y - 6, 108, 7, TRIM);
            for x in [12, 48, 84] {
                let fruit = fruit[self.draw(5) as usize];
                for j in 0..12 {
                    let u = x + 4 + j % 4 * 7 + self.draw(3);
                    let v = y + 11 - j / 4 * 4 + self.draw(3);
                    if bakery {
                        self.oval(u, v, 9, if shelf == 2 { 13 } else { 6 }, 0xe2963f);
                        self.board(u - 2, v + 1, 4, 1, IVORY);
                    } else {
                        self.oval(u, v, 8, 8, fruit);
                        self.oval(u - 1, v + 1, 3, 2, IVORY);
                    }
                }
                self.board(x, y - 4, 33, 8, OAK);
                self.board(x + 9, y - 2, 14, 6, IVORY);
                self.board(x + 12, y, 8, 1, IRON);
            }
        }
    }
    fn bistro(&mut self, seat: u32) {
        for x in [24, 103] {
            self.board(x - 10, 9, 3, 46, TRIM);
            self.board(x + 7, 9, 3, 46, TRIM);
            self.board(x - 10, 38, 20, 16, seat);
            self.board(x - 12, 25, 24, 5, seat);
        }
        self.board(60, 11, 8, 32, IRON);
        self.board(43, 10, 42, 4, IRON);
        self.oval(64, 42, 80, 10, OAK);
        self.board(23, 40, 82, 4, GOLD);
        for x in [44, 84] {
            self.oval(x, 46, 19, 4, IVORY);
            self.oval(x + 5, 51, 7, 7, IVORY);
            self.board(x - 5, 47, 10, 8, IVORY);
            self.oval(x, 54, 9, 3, TRIM);
        }
        self.board(52, 44, 20, 19, TRIM);
        self.board(54, 45, 16, 16, 0x253d38);
        for j in [48, 51, 54, 58] {
            self.board(56, j, 11, 1, IVORY);
        }
    }
    fn wall(&mut self, label: usize, alternate: bool) {
        let cool = matches!(label, 2 | 4 | 11 | 14 | 15);
        self.board(4, 6, 120, 111, if cool { 0xa5b9bc } else { 0xc5a07b });
        self.board(5, 6, 118, 23, TRIM);
        self.board(5, 28, 118, 4, OAK);
        self.board(5, 105, 118, 5, IRON);
        if matches!(label, 0 | 1 | 5 | 8 | 12 | 13 | 15) {
            self.shelves(label, true);
        } else {
            let (x, y) = if alternate { (19, 45) } else { (32, 33) };
            self.board(x, y, 63, 60, TRIM);
            self.board(x + 2, y + 2, 58, 56, IVORY);
            let paint = JACKETS[self.draw(8) as usize];
            self.board(x + 8, y + 8, 46, 45, paint);
            self.oval(x + 24, y + 39, 16, 16, GOLD);
            self.oval(x + 37, y + 17, 33, 21, 0x266a69);
            self.oval(x + 22, y + 14, 27, 13, 0x304c5a);
        }
        if matches!(label, 3 | 9 | 10) {
            for x in [5, 10, 15, 101, 106, 111] {
                self.board(x, 8, 7, 98, 0x893339);
            }
        }
        for x in [33, 91] {
            self.board(x - 9, 108, 18, 4, IVORY);
        }
    }
    fn front(&mut self, label: usize, alternate: bool) {
        let lamp = if alternate { 34 } else { 84 };
        match label {
            0 | 1 => self.baskets(label == 1),
            5 | 10 | 12 | 13 => {
                self.bistro([0x843c30, 0x206864, 0x8a573e, 0x4c5689][label % 4]);
                if alternate {
                    self.leaves(101, 26, false);
                }
            }
            6 => {
                for (x, paint) in [(12, 0x3295aa), (69, 0xa53c5a)] {
                    self.board(x, 9, 48, 76, IRON);
                    self.board(x + 3, 10, 42, 14, paint);
                    self.board(x + 5, 54, 38, 25, 0x154468);
                    for _ in 0..20 {
                        let (dx, dy) = (self.draw(31), self.draw(20));
                        self.board(x + 6 + dx, 55 + dy, 4, 2, GOLD);
                    }
                    self.board(x - 2, 36, 52, 6, paint);
                    self.oval(x + 15, 45, 5, 7, 0xe83831);
                    self.board(x - 2, 83, 52, 9, paint);
                }
            }
            7 => {
                for (x, y) in [(26, 50), (95, 48), (61, 32), (24, 18), (98, 18)] {
                    self.leaves(x, y, true);
                }
            }
            8 => self.shelves(label, false),
            11 => {
                for y in [24, 43, 62] {
                    self.board(15, y, 98, 3, GOLD);
                    for x in [24, 57, 90] {
                        self.board(x, y + 9, 15, 2, TRIM);
                        for dx in [0, 14] {
                            self.oval(x + dx, y + 8, 12, 10, IRON);
                            self.oval(x + dx, y + 8, 9, 7, 0x89b8c9);
                        }
                    }
                }
            }
            15 => {
                self.shelves(label, false);
                self.board(lamp - 5, 69, 10, 31, 0x32ae87);
                self.board(lamp - 16, 80, 32, 10, 0x32ae87);
            }
            _ => {
                self.leaves(128 - lamp, 18, false);
                self.board(lamp - 19, 9, 38, 25, 0x966344);
                self.board(lamp - 22, 31, 44, 5, GOLD);
                if matches!(label, 2 | 4 | 9) {
                    self.board(lamp - 14, 36, 28, 37, IVORY);
                    let art = JACKETS[self.draw(8) as usize];
                    self.board(lamp - 11, 38, 22, 32, art);
                    self.oval(lamp, 54, 15, 17, GOLD);
                    self.board(lamp - 8, 40, 16, 2, IVORY);
                } else {
                    self.board(lamp - 15, 36, 29, 16, IRON);
                    self.board(lamp - 13, 38, 25, 11, 0x4c6566);
                }
            }
        }
        if !matches!(label, 6 | 15) {
            self.pendant(lamp, if alternate { 100 } else { 91 });
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Layer {
    Displays,
    Halls,
    Rooms,
}

pub(super) const LAYERS: [Layer; 3] = [Layer::Displays, Layer::Halls, Layer::Rooms];

pub(super) fn paint(sheet: &mut [Ink], layer: Layer) {
    for label in 0..16 {
        for side in 0..4 {
            let slot = label * 4 + side;
            let mut bay = Bay {
                sheet,
                offset: ((slot / 8) * WIDTH + slot % 8) * BAY,
                seed: hash(slot as u32),
            };
            match layer {
                Layer::Displays if side < 2 => bay.front(label, side == 1),
                Layer::Displays => bay.wall(label, side == 3),
                Layer::Halls => bay.hall(label / 4, label % 4, side),
                Layer::Rooms => bay.room(slot / 8, slot % 8 / 2, slot % 2 == 1),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_cutouts_and_gutters_cover_all_sixteen_signs() {
        let mut sheet = vec![[0; 4]; WIDTH * WIDTH];
        paint(&mut sheet, Layer::Displays);
        let mut painted = [0; 64];
        for (i, p) in sheet.iter().enumerate() {
            if p[3] == 0 {
                assert_eq!(*p, [0; 4]);
                continue;
            }
            let (x, y) = (i % WIDTH, i / WIDTH);
            assert!((5..BAY - 5).contains(&(x % BAY)) && (5..BAY - 5).contains(&(y % BAY)));
            painted[x / BAY + y / BAY * 8] += 1;
        }
        for group in painted.as_chunks::<4>().0 {
            assert!(
                group[..2].iter().all(|&n| (840..10240).contains(&n)),
                "{group:?}"
            );
            assert!(group[2..].iter().all(|&n| n > 11800));
        }
    }
}
