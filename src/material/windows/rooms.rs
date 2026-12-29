//! Glimpses through the windows. A room has one painted wall which also
//! wraps onto the reveals, and freestanding fittings nearer the observer.
//! Eight uses, four palettes, two planes. See room_suite in the shader.
use super::*;

const GLASS: u32 = 0x334958;
const STEEL: u32 = 0xaaa9a0;

impl Bay<'_> {
    pub(super) fn room(&mut self, kind: usize, variant: usize, front: bool) {
        let wood = [0x79563d, 0xa5744a, 0x654537, 0xc69864][variant];
        let cloth = [0x385868, 0xac543d, 0x467367, 0x786372][variant];
        let accent = [0xe2b465, 0xd0c2a9, 0xd6804e, 0x78a5a7][variant];
        if front {
            self.fittings(kind, variant, wood, cloth, accent);
            return;
        }
        let paper = [0xd4cab0, 0xd3e1df, 0xe6d9bd, 0xd3d5cb][variant];
        self.board(5, 5, 118, 118, paper);
        self.board(5, 5, 118, 6, wood);
        self.board(5, 118, 118, 5, IVORY);
        match kind {
            0 if variant == 1 => {
                // Stove, stone surround and a tall plant.
                self.board(36, 6, 58, 117, 0xbb9579);
                self.board(31, 5, 68, 46, TRIM);
                self.board(38, 7, 54, 37, 0x86786b);
                self.board(44, 7, 42, 32, IRON);
                self.board(29, 50, 72, 6, wood);
                self.board(42, 65, 45, 32, GLASS);
                self.board(45, 68, 39, 26, 0x334053);
                self.board(40, 57, 5, 12, IVORY);
                self.board(89, 57, 4, 18, IVORY);
                self.leaves(109, 14, false);
            }
            0 if variant == 3 => {
                // Media room with speaker towers and an open record rack.
                self.board(18, 40, 92, 50, IRON);
                self.board(20, 42, 88, 46, GLASS);
                self.board(22, 45, 84, 39, 0x233341);
                self.board(6, 6, 116, 24, wood);
                for j in 0..4 {
                    self.board(11 + 27 * j, 9, 24, 18, TRIM);
                    for k in 0..5 {
                        let spine = JACKETS[self.draw(8) as usize];
                        self.board(14 + 27 * j + k * 4, 10, 3, 14, spine);
                    }
                }
                for x in [14, 114] {
                    self.board(x - 6, 30, 12, 24, IRON);
                    self.oval(x, 36, 9, 9, GLASS);
                    self.oval(x, 49, 5, 5, STEEL);
                }
                self.board(54, 41, 20, 2, STEEL);
            }
            0 | 2 => {
                // Books, landscape, low cabinet and speaker.
                let left = if variant < 2 { 9 } else { 79 };
                self.bookcase(left, 42, wood, 6);
                let x = if left < 50 { 56 } else { 11 };
                self.landscape(x + 3, 54, 56, 39, cloth);
                self.board(x, 6, 61, 28, wood);
                for j in 0..3 {
                    self.board(x + 2 + 19 * j, 10, 18, 20, TRIM);
                    self.board(x + 9 + 19 * j, 24, 5, 2, GOLD);
                }
                if kind == 0 {
                    self.board(x + 3, 34, 11, 16, IRON);
                    self.oval(x + 8, 40, 7, 7, GLASS);
                    self.oval(x + 8, 46, 3, 3, STEEL);
                } else {
                    self.oval(x + 47, 42, 12, 17, accent);
                    self.board(x + 44, 47, 6, 6, cloth);
                }
            }
            1 => {
                // Counter, drawers, extractor hood and tiled splashback.
                for j in 0..5 {
                    for k in 0..15 {
                        self.board(
                            5 + k * 8,
                            42 + j * 6,
                            7,
                            5,
                            if j == 3 { accent } else { 0x81a7a2 },
                        );
                    }
                }
                let hood = 1 + variant as i32 % 3;
                for j in 0..5 {
                    let x = 6 + 23 * j;
                    if j == hood {
                        self.board(x, 9, 23, 30, IRON);
                        self.board(x + 3, 13, 17, 17, GLASS);
                        self.board(x + 2, 32, 19, 3, STEEL);
                        self.board(x + 5, 81, 13, 42, STEEL);
                        self.board(x - 1, 76, 25, 8, GLASS);
                        self.board(x + 2, 75, 19, 2, IVORY);
                    } else {
                        for y in [9, 72] {
                            let h = if y == 9 { 31 } else { 38 };
                            self.board(x, y, 22, h, if variant < 2 { wood } else { IVORY });
                            self.board(
                                x + 2,
                                y + 2,
                                18,
                                h - 5,
                                if variant < 2 { OAK } else { paper },
                            );
                            self.board(x + 17, y + 9, 2, 9, TRIM);
                        }
                    }
                }
                self.board(5, 39, 118, 4, GLASS);
                self.leaves(106, 52, false);
            }
            3 => {
                self.landscape(34, 65, 60, 36, cloth);
                self.board(26, 6, 76, 43, wood);
                self.board(30, 18, 68, 28, cloth);
                for x in [16, 111] {
                    self.board(x - 10, 5, 20, 22, wood);
                    self.shade(x, 27, IVORY);
                }
            }
            4 => {
                self.bookcase(6, 54, wood, 6);
                self.bookcase(68, 51, wood, 6);
            }
            5 | 6 => {
                // An office file wall or the board in a meeting room.
                if kind == 5 {
                    self.bookcase(8, 42, wood, 5);
                    self.board(56, 6, 63, 40, STEEL);
                    for n in 0..3 {
                        for j in 0..3 {
                            self.board(57 + n * 21, 7 + j * 13, 19, 12, 0x617076);
                            self.board(62 + n * 21, 12 + j * 13, 9, 3, IVORY);
                        }
                    }
                    self.landscape(60, 60, 52, 38, cloth);
                } else {
                    self.board(15, 44, 98, 56, GLASS);
                    self.board(18, 47, 92, 50, 0xdee5e3);
                    for j in 0..9 {
                        let h = 5 + self.draw(23);
                        self.board(25 + j * 6, 52, 5, h, cloth);
                    }
                    self.board(25, 86, 73, 3, TRIM);
                    for j in 0..5 {
                        let line = 10 + self.draw(8);
                        self.board(84, 56 + j * 5, line, 2, accent);
                    }
                }
                self.board(5, 111, 118, 4, STEEL);
            }
            _ => {
                self.board(17, 6, 42, 85, TRIM);
                self.board(20, 6, 36, 82, wood);
                for y in [16, 55] {
                    self.board(25, y, 26, 27, TRIM);
                    self.board(27, y + 2, 22, 23, wood);
                }
                self.oval(50, 49, 4, 4, GOLD);
                self.landscape(74, 57, 33, 46, cloth);
                self.board(67, 6, 51, 26, wood);
                self.leaves(92, 41, false);
            }
        }
    }

    fn fittings(&mut self, kind: usize, variant: usize, wood: u32, cloth: u32, accent: u32) {
        let x = if variant.is_multiple_of(2) { 21 } else { 107 };
        match kind {
            0 if variant == 1 || variant == 2 => {
                // Pair of armchairs and a low side table between them.
                for x in [10, 81] {
                    self.board(x + 5, 6, 28, 28, wood);
                    self.board(x + 1, 18, 36, 25, cloth);
                    self.oval(x + 19, 42, 36, 13, cloth);
                    for y in [14, 21] {
                        self.board(x, y, 38, 6, cloth);
                    }
                    self.board(x + 8, 26, 21, 16, accent);
                }
                self.board(61, 6, 5, 20, wood);
                self.board(49, 23, 30, 5, wood);
                self.leaves(64, 37, true);
                if variant == 1 {
                    self.pendant(63, 91);
                }
            }
            0 => {
                // Floor lamp and an upholstered settee.
                let seat = if x < 64 { 36 } else { 9 };
                self.board(x - 9, 5, 18, 3, IRON);
                self.board(x - 1, 8, 3, 48, TRIM);
                self.shade(x, 50, IVORY);
                self.board(seat + 4, 6, 72, 8, TRIM);
                self.board(seat + 1, 12, 78, 27, cloth);
                for j in 0..3 {
                    self.oval(seat + 16 + 24 * j, 34, 27, 17, cloth);
                    self.board(seat + 6 + 23 * j, 19, 22, 6, cloth);
                }
                for j in [0, 70] {
                    self.board(seat + j, 12, 10, 17, cloth);
                    self.oval(seat + j + 5, 28, 11, 10, cloth);
                }
                self.oval(seat + 19, 30, 14, 16, accent);
                self.oval(seat + 61, 30, 15, 14, IVORY);
            }
            1 => {
                self.pendant(46, 87);
                self.pendant(85, 87);
                self.board(14, 5, 99, 33, wood);
                for x in (16..110).step_by(6) {
                    self.board(x, 7, 5, 27, cloth);
                }
                self.board(10, 36, 107, 5, IVORY);
                self.oval(49, 43, 26, 6, GLASS);
                for j in 0..4 {
                    self.oval(
                        40 + j * 6,
                        46,
                        7,
                        7,
                        if j % 2 == 0 { 0xba482f } else { GOLD },
                    );
                }
                self.oval(84, 49, 14, 16, accent);
                self.board(81, 54, 6, 5, STEEL);
            }
            2 | 6 => {
                if kind == 2 {
                    self.pendant(64, 85);
                }
                for j in [16, 89] {
                    self.board(j, 6, 3, 35, TRIM);
                    self.board(j + 19, 6, 3, 35, TRIM);
                    self.board(j, 19, 22, 5, wood);
                    self.board(j, 30, 22, 13, cloth);
                }
                self.worktop(wood);
                if kind == 2 {
                    self.leaves(64, 45, true);
                } else {
                    self.monitor(66, 36);
                }
            }
            3 => {
                self.board(19, 5, 90, 16, wood);
                self.oval(64, 26, 89, 18, IVORY);
                for j in [44, 83] {
                    self.oval(j, 36, 34, 13, IVORY);
                    self.oval(j, 31, 26, 13, accent);
                }
                self.board(17, 12, 94, 16, cloth);
                self.board(19, 22, 90, 4, accent);
                self.board(19, 15, 90, 2, accent);
            }
            4 | 5 => {
                self.worktop(wood);
                self.monitor(if x < 64 { 76 } else { 52 }, 36);
                let chair = if x < 64 { 49 } else { 79 };
                self.board(chair - 2, 5, 5, 24, IRON);
                self.board(chair - 13, 6, 27, 3, IRON);
                self.oval(chair, 23, 28, 8, cloth);
                self.board(chair - 12, 25, 24, 21, cloth);
                self.oval(chair, 44, 24, 9, cloth);
                if kind == 4 {
                    self.shade(x, 36, accent);
                } else {
                    for j in 0..4 {
                        self.board(x - 6 + 3 * j, 36, 3, 14 + 3 * (j % 2), JACKETS[j as usize]);
                    }
                }
            }
            _ => {
                self.leaves(x, 14, variant != 1);
                self.pendant(64, 90);
            }
        }
    }

    fn shade(&mut self, x: i32, y: i32, cloth: u32) {
        self.oval(x, y + 2, 14, 4, TRIM);
        self.board(x - 1, y + 2, 3, 19, GOLD);
        self.oval(x, y + 15, 10, 8, IVORY);
        self.board(x - 11, y + 15, 22, 8, cloth);
        self.board(x - 9, y + 23, 18, 6, cloth);
    }
    fn bookcase(&mut self, x: i32, w: i32, wood: u32, n: i32) {
        self.board(x, 5, w, n * 16 + 4, TRIM);
        for j in 0..n {
            let y = 8 + j * 16;
            self.board(x, y - 2, w, 3, wood);
            let mut u = x + 3;
            while u < x + w - 5 {
                let h = 8 + self.draw(6);
                let width = 2 + self.draw(4);
                let spine = JACKETS[self.draw(8) as usize];
                self.board(u, y, width, h, spine);
                self.board(u, y + 3, width, 1, IVORY);
                u += width;
            }
        }
    }
    fn landscape(&mut self, x: i32, y: i32, w: i32, h: i32, tint: u32) {
        self.board(x, y, w, h, TRIM);
        self.board(x + 2, y + 2, w - 4, h - 4, IVORY);
        self.board(x + 4, y + 4, w - 8, h - 8, 0x84acb5);
        self.oval(x + w / 3, y + h * 2 / 3, 7, 7, GOLD);
        for j in 4..w - 4 {
            let dy = j * 11 / w;
            self.board(x + j, y + 4, 1, h / 4 + dy, 0x4f725d);
            self.board(x + j, y + 4, 1, h / 4 - dy / 2, tint);
        }
    }
    fn worktop(&mut self, wood: u32) {
        for x in [26, 99] {
            self.board(x, 5, 4, 28, IRON);
        }
        self.board(17, 31, 94, 5, wood);
    }
    fn monitor(&mut self, x: i32, y: i32) {
        self.board(x - 8, y, 16, 2, STEEL);
        self.board(x - 2, y, 4, 8, GLASS);
        self.board(x - 16, y + 6, 32, 19, IRON);
        self.board(x - 14, y + 8, 28, 15, 0x74a2bd);
        self.board(x - 12, y + 11, 10, 9, IVORY);
        self.board(x, y + 15, 11, 4, 0xb7dbe2);
    }
}

#[test]
fn every_room_has_a_solid_wall_and_isolated_furniture_for_the_projected_view() {
    let mut layer = vec![[0; 4]; WIDTH * WIDTH];
    super::paint(&mut layer, Layer::Rooms);
    let mut choices = std::collections::HashSet::new();
    for cell in 0..64 {
        let offset = (cell / 8 * WIDTH + cell % 8) * BAY;
        let mut ink = 0;
        let mut sample = Vec::new();
        for y in 0..BAY {
            for x in 0..BAY {
                let p = layer[offset + y * WIDTH + x];
                if !(5..BAY - 5).contains(&x) || !(5..BAY - 5).contains(&y) || p[3] == 0 {
                    assert_eq!(p, [0; 4], "masked pixel {cell} {x} {y}");
                }
                ink += usize::from(p[3] != 0);
                sample.push(p);
            }
        }
        if cell % 2 == 0 {
            assert_eq!(ink, 118 * 118, "wall {cell}");
            assert!(choices.insert(sample), "identical wall {cell}");
        } else {
            assert!((460..6500).contains(&ink), "fittings {cell} cover {ink}");
        }
    }
}
