//! One entrance hall per ground-floor use and finish. The entrance shader
//! projects the rear wall, two returns and freestanding furniture at their
//! own depths. Leave a clear path through the middle of the furniture.
use super::*;

const PAPER: u32 = 0xf6f1da;
const SILVER: u32 = 0xccd5d5;
const SKY: u32 = 0x87adb9;
const GLASS: u32 = 0x38505c;
const TRAVERTINE: u32 = 0xd5c5af;

impl Bay<'_> {
    pub(super) fn hall(&mut self, kind: usize, variant: usize, plane: usize) {
        let wood = [0x674432, 0x89603c, 0x614635, 0x704442][variant];
        let accent = match kind {
            0 => [0x763d31, 0x406861, 0x6f5948, 0x3d596d],
            1 => [0xaa6543, 0xc59f31, 0x3c7372, 0x84704d],
            2 => [0x4f6278, 0x436d66, 0x6e6164, 0x4f5e5c],
            _ => [0x4676aa, 0x399390, 0x467658, 0xb35845],
        }[variant];

        if plane == 3 {
            let flower = variant < 2;
            match kind {
                0 => {
                    self.leaves(17, 14, flower);
                    self.table(99, 27, wood);
                    self.oval(105, 45, 6, 19, GOLD);
                    self.oval(105, 39, 13, 3, IRON);
                    self.board(97, 51, 16, 13, IVORY);
                }
                1 | 2 => {
                    // The worktop stops short of the street door. A terminal
                    // and the edge of the monitor stand proud of the counter.
                    self.board(6, 5, 36, 40, wood);
                    for x in (9..42).step_by(4) {
                        self.board(x, 7, 2, 36, accent);
                    }
                    self.board(5, 43, 40, 4, PAPER);
                    self.board(17, 47, 5, 9, IRON);
                    self.board(9, 53, 22, 15, IRON);
                    self.board(11, 55, 18, 11, GLASS);
                    self.board(34, 47, 6, 7, SILVER);
                    self.leaves(109, 14, kind == 1 && flower);
                }
                _ => {
                    self.leaves(18, 14, flower);
                    self.board(94, 13, 29, 14, accent);
                    self.board(100, 29, 23, 11, accent);
                    self.board(95, 12, 28, 3, SILVER);
                    for x in [97, 115] {
                        self.board(x, 5, 3, 7, IRON);
                        self.board(x, 26, 4, 4, IRON);
                    }
                }
            }
            return;
        }

        let plaster = [0xe5d7b8, 0xece8db, 0xd3d6cf, 0xded3c8][variant];
        self.board(5, 5, 118, 118, plaster);
        let low = if kind == 0 { wood } else { accent };
        self.board(5, 5, 118, 37, low);
        self.board(5, 41, 118, 2, SILVER);
        self.board(5, 5, 118, 4, IRON);
        self.board(5, 118, 118, 5, PAPER);

        if plane == 0 {
            if kind == 2 {
                // A pair of brushed lift doors, call panel and indicator.
                self.board(25, 5, 78, 93, IRON);
                for x in [28, 65] {
                    self.board(x, 5, 35, 90, SILVER);
                    self.board(x, 6, 4, 88, 0x858889);
                    self.board(x + 19, 6, 2, 88, 0xdddfe2);
                }
                self.board(52, 100, 24, 8, IRON);
                self.board(62, 102, 4, 4, 0xfe9532);
                self.board(106, 44, 6, 16, IRON);
                self.oval(109, 55, 3, 3, IVORY);
            } else {
                let jamb = if kind == 0 { wood } else { accent };
                self.board(26, 5, 76, 92, IRON);
                for x in [28, 65] {
                    self.board(x, 5, 35, 90, jamb);
                    self.board(x + 4, 13, 27, 22, low);
                    self.board(x + 4, 40, 27, 50, GLASS);
                    self.board(x + 6, 60, 23, 28, SKY);
                    self.board(x + 6, 42, 23, 16, 0x67888d);
                    self.board(x + 3, 46, 29, 4, GOLD);
                }
                self.board(54, 100, 20, 8, 0x528152);
                self.board(58, 103, 11, 2, PAPER);
                if kind == 0 {
                    self.pendant(66, 115);
                }
            }
            return;
        }

        match (kind, plane) {
            (0, 1) => {
                self.board(9, 28, 110, 64, IRON);
                for x in (11..116).step_by(15) {
                    for y in (30..90).step_by(12) {
                        self.board(x, y, 14, 11, if variant < 2 { GOLD } else { SILVER });
                        self.board(x + 2, y + 6, 10, 2, IRON);
                        self.board(x + 2, y + 2, 5, 2, PAPER);
                        self.oval(x + 11, y + 3, 2, 2, IRON);
                    }
                }
            }
            (1, _) => {
                // A bright fitting behind the individual tenant's stock.
                for x in (6..119).step_by(23) {
                    self.board(x, 11, 22, 95, TRAVERTINE);
                }
                self.board(8, 108, 112, 4, IVORY);
            }
            (2, 2) => {
                for x in (7..119).step_by(29) {
                    self.board(x, 9, 27, 106, GLASS);
                    self.board(x + 2, 10, 22, 103, SKY);
                    self.board(x, 42, 27, 16, SILVER);
                }
            }
            (3, _) => {
                self.board(16, 47, 96, 49, wood);
                self.board(18, 49, 92, 45, 0xae8255);
                for a in 0..5 {
                    let x = 20 + 18 * a;
                    let y = 51 + self.draw(14);
                    let art = JACKETS[self.draw(8) as usize];
                    self.board(x, y, 15, 24, PAPER);
                    self.board(x + 2, y + 12, 11, 10, art);
                    self.board(x + 2, y + 8, 11, 2, IRON);
                    self.board(x + 2, y + 5, 8, 1, IRON);
                }
                self.board(25, 19, 78, 5, wood);
                for x in [28, 96] {
                    self.board(x, 5, 4, 14, IRON);
                }
            }
            _ if variant == 0 => {
                // An inlaid wall, a clock, and an occasional display shelf.
                for x in (8..120).step_by(12) {
                    self.board(x, 6, 10, 35, wood);
                }
                self.oval(83, 82, 34, 36, IRON);
                self.oval(83, 82, 31, 33, PAPER);
                self.board(82, 79, 2, 16, GLASS);
                self.board(74, 81, 10, 2, GLASS);
                self.board(16, 51, 43, 4, wood);
                self.leaves(36, 64, kind == 0);
            }
            _ if variant == 1 => {
                // A single large, two-tone abstract canvas.
                self.board(28, 45, 75, 59, IRON);
                self.board(30, 47, 71, 55, PAPER);
                self.board(33, 50, 65, 49, accent);
                self.oval(49, 81, 29, 29, GOLD);
                self.board(54, 57, 33, 16, TRAVERTINE);
                self.oval(82, 65, 19, 23, GLASS);
            }
            _ if variant == 2 => {
                // Tall fluted panels interrupt a quiet wall.
                for x in [12, 92] {
                    self.board(x, 5, 24, 114, GLASS);
                    for j in 0..5 {
                        self.board(x + j * 5, 6, 3, 112, wood);
                    }
                }
                for y in [41, 98] {
                    self.board(38, y, 52, 3, PAPER);
                }
            }
            _ => {
                for x in [16, 52, 88] {
                    let mount = if kind == 2 { IRON } else { wood };
                    self.board(x, 47, 26, 40, mount);
                    self.board(x + 2, 49, 22, 36, PAPER);
                    self.board(x + 4, 53, 18, 30, accent);
                    self.oval(x + 10, 70, 10, 13, GOLD);
                    self.board(x + 4, 53, 18, 9, SKY);
                }
                self.board(13, 103, 102, 4, IVORY);
            }
        }
    }

    fn table(&mut self, x: i32, w: i32, wood: u32) {
        for leg in [x - w / 2 + 2, x + w / 2 - 4] {
            self.board(leg, 5, 3, 30, wood);
        }
        self.board(x - w / 2, 30, w, 9, wood);
        self.board(x - w / 2 - 1, 37, w + 2, 2, TRAVERTINE);
        self.oval(x, 33, 3, 2, GOLD);
    }
}

#[test]
fn every_lobby_has_three_filled_walls_and_a_walk_through_the_furniture() {
    let mut layer = vec![[0; 4]; WIDTH * WIDTH];
    super::paint(&mut layer, Layer::Halls);
    for cell in 0..64 {
        let offset = (cell / 8 * WIDTH + cell % 8) * BAY;
        let mut ink = 0;
        for y in 0..BAY {
            for x in 0..BAY {
                let rgba = layer[offset + y * WIDTH + x];
                if !(5..BAY - 5).contains(&x)
                    || !(5..BAY - 5).contains(&y)
                    || (cell % 4 == 3 && (46..82).contains(&x))
                {
                    assert_eq!(rgba, [0; 4], "cell {cell} at {x},{y}");
                } else if cell % 4 != 3 {
                    assert_eq!(rgba[3], 255);
                }
                ink += usize::from(rgba[3] != 0);
            }
        }
        assert!(ink > 450, "unused lobby panel {cell}");
    }
}
