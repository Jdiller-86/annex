//! Drawers, wardrobes, shelves and everything else which holds things.
use super::*;
use Cut::*;

impl Model {
    /// One door of a cupboard, its front at `z`.
    pub(super) fn door(&mut self, k: &Kit, at: [f32; 3], w: f32, h: f32, c: Paint, left: bool) {
        let [x, y, z] = at;
        self.block(
            [x, y, z - 0.004],
            [w + 0.006, h + 0.006, 0.012],
            c.shade(0.45),
        );
        let style = k.pick(
            &[
                Flat, Framed, Louvre, Reeded, Beaded, Glass, Caned, Mirrored, Arched, Tiles,
            ],
            match k.s {
                Style::Classic | Style::Oak | Style::Deluxe => Framed,
                Style::Reed => Caned,
                _ => Flat,
            },
        );
        if style == Flat {
            self.round([x, y, z], [w, h, 0.02], c);
        } else {
            let e = (w * 0.16).clamp(0.035, 0.07);
            for a in [-1., 1.] {
                self.round([x + a * (w - e) * 0.5, y, z], [e, h, 0.022], c);
                self.round([x, y + a * (h - e) * 0.5, z], [w - 2. * e, e, 0.021], c);
            }
            let (iw, ih) = (w - 2. * e, h - 2. * e);
            match style {
                Louvre => {
                    let n = (ih / 0.042) as i32;
                    for i in 0..n {
                        let at = y + ih * ((i as f32 + 0.5) / n as f32 - 0.5);
                        self.block([x, at, z - 0.002], [iw, 0.036, 0.007], c.shade(1.02))
                            .pitch(0.62);
                    }
                }
                Reeded => {
                    let n = (iw / 0.026).max(1.) as i32;
                    for i in 0..n {
                        let at = x + iw * ((i as f32 + 0.5) / n as f32 - 0.5);
                        self.tube([at, y, z], [iw / n as f32, ih, 0.018], c);
                    }
                }
                Beaded => {
                    let n = (iw / 0.07).max(1.).round() as i32;
                    for i in 0..n {
                        let at = x + iw * ((i as f32 + 0.5) / n as f32 - 0.5);
                        self.round(
                            [at, y, z - 0.002],
                            [iw / n as f32 - 0.003, ih, 0.012],
                            c.shade(0.97),
                        );
                    }
                }
                Glass => {
                    self.block([x, y, z - 0.002], [iw, ih, 0.005], GLASS);
                    let n = (ih / 0.32).round().max(1.) as i32;
                    for i in 1..n {
                        self.block(
                            [x, y + ih * (i as f32 / n as f32 - 0.5), z],
                            [iw, 0.012, 0.012],
                            c,
                        );
                    }
                    if iw > 0.24 {
                        self.block([x, y, z], [0.012, ih, 0.012], c);
                    }
                }
                Caned => self.cane([x, y, z - 0.002], [iw, ih, 0.007], k),
                Mirrored => {
                    self.round([x, y, z - 0.001], [iw, ih, 0.009], Paint(0xb9c9cc, 10));
                }
                Arched => {
                    self.block([x, y, z - 0.004], [iw, ih, 0.009], c.shade(0.84));
                    self.part(
                        Solid::Arch,
                        [x, y, z + 0.001],
                        [iw * 0.82, ih * 0.92, 0.012],
                        c.shade(1.04),
                    );
                }
                Tiles => {
                    let n = (iw / 0.09).max(1.) as i32;
                    let m = (ih / 0.09).max(1.) as i32;
                    for i in 0..n {
                        for j in 0..m {
                            let at = [
                                x + iw * ((i as f32 + 0.5) / n as f32 - 0.5),
                                y + ih * ((j as f32 + 0.5) / m as f32 - 0.5),
                                z - 0.002,
                            ];
                            let s = (iw / n as f32).min(ih / m as f32) * 0.66;
                            self.round(
                                at,
                                [s, s, 0.02],
                                if (i + j) % 2 == 0 {
                                    k.pale.kind(0)
                                } else {
                                    c.shade(0.8)
                                },
                            )
                            .tilt(PI / 4.);
                        }
                    }
                    self.block([x, y, z - 0.006], [iw, ih, 0.008], c.shade(0.7));
                }
                _ => {
                    self.block([x, y, z - 0.004], [iw, ih, 0.009], c.shade(0.86));
                    self.round(
                        [x, y, z - 0.001],
                        [iw - 0.045, ih - 0.045, 0.010],
                        c.shade(1.03),
                    );
                }
            }
        }
        let at = x + (w * 0.5 - 0.032) * if left { 1. } else { -1. };
        self.pull(k, [at, y, z + 0.010], w, true);
    }
    /// Sides, top, bottom and back of an open box standing on its feet.
    fn carcass(&mut self, k: &Kit, h: f32, foot: f32, c: Paint) -> f32 {
        let Kit { w, d, .. } = *k;
        self.feet(k, w * 0.5 - 0.055, d * 0.5 - 0.055, foot + 0.006);
        let mid = (h + foot) * 0.5;
        for a in [-1., 1.] {
            self.round(
                [a * (w * 0.5 - 0.013), mid, 0.],
                [0.026, h - foot, d - 0.02],
                c,
            );
        }
        self.block(
            [0., mid, -d * 0.5 + 0.018],
            [w - 0.04, h - foot - 0.02, 0.012],
            c.shade(0.7),
        );
        self.round([0., foot + 0.016, 0.], [w - 0.02, 0.03, d - 0.02], c);
        mid
    }
    /// Baskets, boxes, jars and small finds for a shelf.
    fn shelf_life(&mut self, k: &Kit, at: [f32; 3], w: f32, h: f32, n: u32) {
        let [x, y, z] = at;
        let r = k.chance(n * 7 + 3);
        match (r * 7.) as u32 {
            0 | 1 => self.book_row(
                x - w * 0.46,
                y,
                z,
                w * 0.9,
                h * 0.86,
                (n * 3 + k.seed) as usize,
            ),
            2 => {
                let wide = (w * 0.8).min(0.42);
                self.part(
                    Solid::Basin,
                    [x, y + h * 0.36, z],
                    [wide, h * 0.72, 0.24],
                    Paint(0xc99f68, 20),
                )
                .extra = 23.;
            }
            3 => {
                self.book_row(x - w * 0.46, y, z, w * 0.5, h * 0.8, (n * 5) as usize);
                self.part(
                    Solid::Gourd,
                    [x + w * 0.26, y + h * 0.33, z],
                    [0.12, h * 0.66, 0.12],
                    k.accent(n).kind(4),
                );
            }
            4 => {
                self.books([x - w * 0.2, y, z], 3, n + k.seed);
                self.pot([x + w * 0.24, y, z], 0.12, h * 0.8, n);
            }
            5 => {
                self.round(
                    [x - w * 0.18, y + h * 0.36, z - 0.05],
                    [w * 0.36, h * 0.7, 0.02],
                    k.accent(n + 1).kind(1),
                )
                .pitch(-0.12);
                self.block(
                    [x - w * 0.18, y + h * 0.36, z - 0.036],
                    [w * 0.29, h * 0.56, 0.006],
                    Paint(0xffffff, 13),
                )
                .pitch(-0.12)
                .extra = 18. + (n * 5 % 21) as f32;
                self.orb(
                    [x + w * 0.25, y + 0.05, z],
                    [0.10, 0.10, 0.10],
                    k.accent(n + 2).kind(4),
                );
            }
            _ => {
                for i in 0..((w / 0.13) as i32).clamp(1, 4) {
                    let at =
                        x + (i as f32 - ((w / 0.13) as i32).clamp(1, 4) as f32 * 0.5 + 0.5) * 0.115;
                    let tall = h * (0.5 + 0.2 * k.chance(n + i as u32));
                    self.tube(
                        [at, y + tall * 0.5, z],
                        [0.09, tall, 0.09],
                        k.accent(n + i as u32).kind(4),
                    );
                    self.tube([at, y + tall + 0.008, z], [0.094, 0.018, 0.094], k.timber);
                }
            }
        }
    }
    /// A small plant for a shelf or a sill.
    pub(super) fn pot(&mut self, at: [f32; 3], r: f32, h: f32, n: u32) {
        let c = finish([3, 0, 9, 19, 14][n as usize % 5]).kind(4);
        let pot = h * 0.42;
        self.part(
            Solid::Basin,
            [at[0], at[1] + pot * 0.5, at[2]],
            [r, pot, r],
            c,
        );
        let shape = [Solid::Tuft, Solid::Blades, Solid::Tuft][n as usize % 3];
        self.part(
            shape,
            [at[0], at[1] + pot + (h - pot) * 0.42, at[2]],
            [r * 1.5, h - pot, r * 1.5],
            LEAF.shade(1.05),
        );
    }

    pub(super) fn storage(&mut self, k: Kit) {
        use Form as F;
        let Kit {
            w,
            d,
            body,
            timber,
            f,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let c = body.kind(1);
        match f {
            F::CoatStand => return self.coats(k),
            F::Basket => return self.basket(k),
            F::Screen => return self.screen(k),
            F::Vanity => return self.vanity(k),
            _ => {}
        }
        let tall = k.has(Tall);
        let height = match f {
            F::Dresser if tall => 1.24,
            F::Dresser => 0.91,
            F::Chest => 0.44,
            F::Bookshelf | F::Shelf if k.has(Low) => 1.0,
            F::Bookshelf if k.s == Style::Studio && !tall => 1.10,
            F::Shelf if !tall => 1.50,
            _ => 1.98,
        };
        let height = if f == F::Dresser { 0.91 } else { height };
        let foot = if k.has(Plinth) || k.has(Skirted) {
            0.07
        } else if f == F::Chest {
            0.06
        } else {
            0.12
        };
        // Ladders and pipes have no box at all.
        if matches!(f, F::Bookshelf | F::Shelf) && (k.has(Ladder) || k.has(Metal) || k.has(Rungs)) {
            return self.rack(k, height);
        }
        if f == F::Chest {
            return self.trunk(k);
        }
        self.carcass(&k, height, foot, if k.has(Glass) { timber } else { c });
        let top = if k.has(Stone) { body.kind(19) } else { timber };
        // The crown.
        if k.has(Arched) && f != F::Dresser {
            self.part(Solid::Arch, [0., height - 0.02, 0.], [w + 0.01, 0.24, d], c);
        } else if (k.classic || k.has(Crowned)) && height > 1.2 {
            for (i, s) in [0.0, 0.03, 0.06].into_iter().enumerate() {
                self.round(
                    [0., height - 0.05 + i as f32 * 0.028, 0.],
                    [w + s - 0.01, 0.03, d + s * 0.7 - 0.02],
                    timber,
                );
            }
            if k.has(Crowned) {
                self.part(
                    Solid::Arch,
                    [0., height + 0.06, z - 0.05],
                    [w * 0.5, 0.16, 0.03],
                    timber,
                );
            }
        } else {
            let p = self.round([0., height - 0.016, 0.], [w + 0.012, 0.032, d + 0.006], top);
            if top.1 == 19 {
                p.extra = k.stone();
            }
        }
        let (low, high) = (foot + 0.035, height - 0.035);
        let span = high - low;
        match f {
            F::Dresser => {
                let rows = if k.has(Wide) { 3 } else { 4 };
                let cols = if w > 1.1 { 2 } else { 1 };
                for j in 0..rows {
                    // Deeper towards the floor.
                    let total: f32 = (0..rows).map(|i| 1.25 - 0.12 * i as f32).sum();
                    let part = |i: i32| (1.25 - 0.12 * i as f32) / total * span;
                    let y = low + (0..j).map(part).sum::<f32>() + part(j) * 0.5;
                    let n = if j == rows - 1 && cols == 1 && k.has(Knobs) {
                        2
                    } else {
                        cols
                    };
                    let each = (w - 0.06) / n as f32;
                    for i in 0..n {
                        let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                        self.drawer(&k, [at, y, z - 0.012], each - 0.010, part(j) - 0.012, c);
                    }
                }
            }
            F::Wardrobe => {
                let n = if w > 1.6 {
                    4
                } else if w > 1.2 {
                    3
                } else {
                    2
                };
                let each = (w - 0.055) / n as f32;
                let base = if k.has(Drawers) || k.classic {
                    0.30
                } else {
                    0.
                };
                for i in 0..n {
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.door(
                        &k,
                        [at, low + base + (span - base) * 0.5, z - 0.012],
                        each - 0.008,
                        span - base - 0.012,
                        c,
                        i % 2 == 0,
                    );
                    if k.has(Rungs) {
                        // Vents, as on a locker.
                        for v in 0..4 {
                            self.block(
                                [at, high - 0.12 - v as f32 * 0.03, z],
                                [each * 0.5, 0.008, 0.006],
                                BLACK,
                            );
                        }
                        self.round([at, high - 0.32, z], [0.10, 0.045, 0.006], k.pale.kind(0));
                    }
                }
                if base > 0. {
                    let n = if w > 1.2 { 2 } else { 1 };
                    let each = (w - 0.055) / n as f32;
                    for i in 0..n {
                        let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                        self.drawer(&k, [at, low + 0.14, z - 0.012], each - 0.010, 0.27, c);
                    }
                }
            }
            F::Cabinet if !k.has(Doors) => {
                // Glass above, cupboards below.
                let split = low + 0.62;
                let n = if w > 1.2 { 3 } else { 2 };
                let each = (w - 0.055) / n as f32;
                self.round([0., split + 0.01, 0.01], [w + 0.006, 0.034, d], timber);
                for i in 0..n {
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.door(
                        &k,
                        [at, (low + split) * 0.5 - 0.004, z - 0.012],
                        each - 0.008,
                        split - low - 0.02,
                        c,
                        i % 2 == 0,
                    );
                    let pane = Kit {
                        cuts: &[Glass],
                        ..k
                    };
                    self.door(
                        &pane,
                        [at, (split + high) * 0.5 + 0.012, z - 0.012],
                        each - 0.008,
                        high - split - 0.045,
                        c,
                        i % 2 == 0,
                    );
                }
                let rows = 3;
                let pitch = (high - split) / rows as f32;
                for j in 0..rows {
                    let y = split + 0.03 + j as f32 * pitch;
                    if j > 0 {
                        self.block([0., y - 0.008, 0.], [w - 0.05, 0.014, d - 0.10], timber);
                    }
                    let n = (w / 0.17) as i32;
                    for i in 0..n {
                        let at = (i as f32 + 0.5 - n as f32 * 0.5) * 0.16;
                        let c =
                            [CHINA, k.accent(1).kind(4), CHINA, GLASS][((i + j * 3) % 4) as usize];
                        if j == 1 {
                            // Plates stood on edge.
                            self.tube([at, y + 0.10, -0.06], [0.17, 0.014, 0.17], c)
                                .pitch(QUARTER - 0.16);
                        } else if (i + j) % 3 == 0 {
                            self.part(Solid::Gourd, [at, y + 0.09, 0.], [0.11, 0.18, 0.11], c);
                        } else {
                            self.part(Solid::Basin, [at, y + 0.045, 0.02], [0.10, 0.09, 0.10], c);
                        }
                    }
                }
            }
            F::Cabinet => {
                let n = if w > 1.2 { 3 } else { 2 };
                let each = (w - 0.055) / n as f32;
                for i in 0..n {
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.door(
                        &k,
                        [at, low + span * 0.5, z - 0.012],
                        each - 0.008,
                        span - 0.01,
                        c,
                        i % 2 == 0,
                    );
                }
            }
            _ => {
                // Open shelves, in cubes or right across.
                let rows = (span / 0.34).round().max(2.) as i32;
                let cols = if k.has(Cubes) {
                    (w / 0.36).round().max(2.) as i32
                } else {
                    (w / 0.95).round().max(1.) as i32
                };
                let pitch = span / rows as f32;
                let each = (w - 0.05) / cols as f32;
                let base = k.has(Doors);
                for j in 0..rows {
                    let y = low + j as f32 * pitch;
                    if j > 0 {
                        self.round([0., y - 0.01, 0.004], [w - 0.045, 0.022, d - 0.035], timber);
                    }
                    for i in 0..cols {
                        let at = (i as f32 + 0.5 - cols as f32 * 0.5) * each;
                        if i > 0 && j == 0 {
                            self.round(
                                [at - each * 0.5, low + span * 0.5, 0.],
                                [0.02, span, d - 0.035],
                                c,
                            );
                        }
                        if base && j < 2 {
                            if j == 0 {
                                self.door(
                                    &k,
                                    [at, low + pitch - 0.004, z - 0.012],
                                    each - 0.01,
                                    pitch * 2. - 0.02,
                                    c,
                                    i % 2 == 0,
                                );
                            }
                            continue;
                        }
                        let n = (j * 5 + i) as u32;
                        if f == F::Bookshelf {
                            let full = 0.60 + 0.38 * k.chance(n);
                            self.book_row(
                                at - each * 0.47,
                                y + 0.002,
                                z - 0.12,
                                (each - 0.04) * full,
                                pitch - 0.05,
                                (n * 11 + k.seed) as usize,
                            );
                            if full < 0.80 && each > 0.5 {
                                self.shelf_life(
                                    &k,
                                    [at + each * 0.36, y + 0.002, z - 0.12],
                                    each * 0.22,
                                    pitch - 0.06,
                                    n + 3,
                                );
                            }
                        } else if k.chance(n + 40) > 0.12 {
                            if each > 0.6 {
                                for a in [-1., 1.] {
                                    self.shelf_life(
                                        &k,
                                        [at + a * each * 0.25, y + 0.002, z - 0.14],
                                        each * 0.44,
                                        pitch - 0.07,
                                        n * 2 + u32::from(a > 0.),
                                    );
                                }
                            } else {
                                self.shelf_life(
                                    &k,
                                    [at, y + 0.002, z - 0.14],
                                    each * 0.9,
                                    pitch - 0.07,
                                    n,
                                );
                            }
                        }
                    }
                }
                if k.has(Rolled) {
                    // Library steps on a rail.
                    self.rod(
                        [-x, height - 0.30, z + 0.02],
                        [x, height - 0.30, z + 0.02],
                        0.02,
                        k.metal(),
                    );
                    for a in [-1., 1.] {
                        self.beam(
                            [w * 0.24 + a * 0.16, 0.02, z + 0.055],
                            [w * 0.24 + a * 0.16, height - 0.28, z + 0.03],
                            0.028,
                            timber,
                        );
                    }
                    for i in 0..6 {
                        let y = 0.22 + i as f32 * 0.25;
                        self.block([w * 0.24, y, z + 0.05], [0.32, 0.022, 0.05], timber);
                    }
                }
            }
        }
        // Something on top of a chest of drawers.
        if f == F::Dresser && k.has(Mirrored) {
            self.part(
                Solid::Arch,
                [0., height + 0.40, -z + 0.05],
                [w * 0.62, 0.78, 0.035],
                timber,
            );
            self.part(
                Solid::Arch,
                [0., height + 0.40, -z + 0.062],
                [w * 0.62 - 0.07, 0.70, 0.030],
                Paint(0xb9c9cc, 10),
            );
        }
    }
    fn rack(&mut self, k: Kit, height: f32) {
        let Kit { w, d, timber, .. } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let leaning = k.has(Ladder);
        let c = if leaning { timber } else { k.trim };
        let rows = (height / 0.38).round() as i32;
        for a in [-1., 1.] {
            if leaning {
                self.beam(
                    [a * (x - 0.02), 0., z - 0.02],
                    [a * (x - 0.02), height, -z + 0.03],
                    0.036,
                    c,
                );
            } else {
                for b in [-1., 1.] {
                    self.block(
                        [a * (x - 0.018), height * 0.5, b * (z - 0.018)],
                        [0.028, height, 0.028],
                        c,
                    );
                }
                self.beam(
                    [a * (x - 0.018), 0.15, -z + 0.018],
                    [a * (x - 0.018), 0.55, z - 0.018],
                    0.014,
                    c,
                );
            }
        }
        if !leaning {
            self.beam(
                [-x + 0.02, height - 0.42, -z + 0.018],
                [x - 0.02, 0.2, -z + 0.018],
                0.014,
                c,
            );
            self.beam(
                [x - 0.02, height - 0.42, -z + 0.016],
                [-x + 0.02, 0.2, -z + 0.016],
                0.014,
                c,
            );
        }
        for j in 0..rows {
            let t = (j as f32 + 0.35) / rows as f32;
            let y = t * height;
            let deep = if leaning {
                d * (1. - t * 0.72)
            } else {
                d - 0.01
            };
            let at = if leaning { -z + deep * 0.5 } else { 0. };
            self.round([0., y, at], [w - 0.03, 0.028, deep.max(0.13)], timber);
            let pitch = height / rows as f32 - 0.05;
            if y + pitch < height + 0.18 {
                let n = (w / 0.5).round().max(1.) as i32;
                for i in 0..n {
                    let sx = (i as f32 + 0.5 - n as f32 * 0.5) * (w - 0.08) / n as f32;
                    self.shelf_life(
                        &k,
                        [sx, y + 0.014, at],
                        (w - 0.1) / n as f32 * 0.92,
                        pitch.min(0.29),
                        (j * 7 + i) as u32,
                    );
                }
            }
        }
    }
    fn trunk(&mut self, k: Kit) {
        let Kit {
            w, d, body, timber, ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let h = 0.44;
        let c = body.kind(1);
        match k.pick(
            &[Rolled, Caned, Tufted, Slats, Leather, Doors, Stars],
            Framed,
        ) {
            Rolled | Leather => {
                // A travelling trunk with a domed lid and straps.
                self.round([0., 0.16, 0.], [w, 0.30, d], c);
                self.part(Solid::Arch, [0., 0.375, 0.], [d, 0.13, w], c.shade(1.05))
                    .turn(QUARTER);
                self.block([0., 0.315, 0.], [w + 0.006, 0.02, d + 0.006], timber);
                for a in [-0.6, 0., 0.6] {
                    self.round([a * x, 0.21, z], [0.05, 0.41, 0.010], timber.kind(6));
                    self.round([a * x, 0.30, z + 0.008], [0.036, 0.045, 0.010], BRASS);
                }
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        self.round(
                            [a * (x - 0.02), 0.03, b * (z - 0.02)],
                            [0.055, 0.055, 0.055],
                            BRASS,
                        );
                    }
                }
            }
            Caned => {
                self.round(
                    [0., 0.20, 0.],
                    [w - 0.01, 0.39, d - 0.01],
                    Paint(0xc99f68, 20).part(0),
                )
                .extra = 23.;
                self.round([0., h - 0.025, 0.], [w + 0.01, 0.05, d + 0.01], timber);
            }
            Tufted => {
                self.feet(&k, x - 0.06, z - 0.06, 0.08);
                self.round([0., 0.22, 0.], [w, 0.29, d], k.cloth);
                self.pad(
                    [0., h - 0.035, 0.],
                    [w + 0.01, 0.10, d + 0.01],
                    k.cloth.shade(1.05),
                );
                for i in 0..(w / 0.19) as i32 {
                    self.orb(
                        [-x + 0.12 + i as f32 * 0.19, h + 0.014, 0.],
                        [0.026, 0.012, 0.026],
                        k.cloth.shade(0.7),
                    );
                }
            }
            Slats => {
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        self.round(
                            [a * (x - 0.02), 0.21, b * (z - 0.02)],
                            [0.04, 0.42, 0.04],
                            timber,
                        );
                    }
                    for j in 0..4 {
                        self.round(
                            [0., 0.085 + j as f32 * 0.095, a * (z - 0.008)],
                            [w - 0.02, 0.075, 0.014],
                            c,
                        );
                        self.round(
                            [a * (x - 0.008), 0.085 + j as f32 * 0.095, 0.],
                            [0.014, 0.075, d - 0.02],
                            c,
                        );
                    }
                }
                self.round([0., h - 0.018, 0.], [w, 0.03, d], timber);
            }
            Doors | Stars => {
                // Shoes behind tilting fronts, or toys behind stars.
                self.round([0., 0.225, 0.], [w, 0.40, d - 0.03], c.shade(0.9));
                let n = (w / 0.45).round().max(1.) as i32;
                for i in 0..n {
                    let each = (w - 0.03) / n as f32;
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.drawer(&k, [at, 0.23, z - 0.014], each - 0.01, 0.36, c);
                    if k.has(Stars) {
                        for t in 0..5 {
                            let a = TAU * t as f32 / 5.;
                            self.span(
                                Solid::Cone,
                                [at, 0.24, z + 0.004],
                                [at + 0.10 * a.sin(), 0.24 + 0.10 * a.cos(), z + 0.004],
                                0.06,
                                0.012,
                                k.pale.kind(0),
                            );
                        }
                    }
                }
                self.pad([0., h - 0.012, 0.], [w + 0.004, 0.05, d], k.cloth);
            }
            _ => {
                self.feet(&k, x - 0.06, z - 0.06, 0.075);
                self.round([0., 0.235, 0.], [w - 0.02, 0.33, d - 0.02], c);
                let n = (w / 0.42).round().max(1.) as i32;
                for i in 0..n {
                    let each = (w - 0.06) / n as f32;
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.block(
                        [at, 0.225, z - 0.009],
                        [each - 0.05, 0.23, 0.006],
                        c.shade(0.75),
                    );
                    self.round(
                        [at, 0.225, z - 0.007],
                        [each - 0.075, 0.205, 0.012],
                        c.shade(1.05),
                    );
                }
                self.round([0., h - 0.02, 0.], [w + 0.01, 0.038, d + 0.01], timber);
                self.round([0., 0.36, z], [0.06, 0.05, 0.012], k.metal());
            }
        }
    }
    fn vanity(&mut self, k: Kit) {
        let Kit {
            w, d, timber, body, ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let c = body.kind(1);
        let h = 0.754;
        self.feet(&k, x - 0.06, z - 0.06, h - 0.05);
        self.round(
            [0., h - 0.09, 0.],
            [w - 0.03, 0.13, d - 0.03],
            c.shade(0.95),
        );
        self.top(&k, h, w, d, false);
        let n = if w > 1.1 { 3 } else { 2 };
        for i in 0..n {
            let each = (w - 0.06) / n as f32;
            let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
            self.drawer(&k, [at, h - 0.095, z - 0.02], each - 0.012, 0.11, c);
        }
        let back = -z + 0.05;
        let glass = Paint(0xb9c9cc, 10);
        match k.pick(
            &[Round, Arched, Bell, Wing],
            if k.s == Style::Arc { Round } else { Arched },
        ) {
            Round => {
                self.tube([0., 1.17, back], [0.72, 0.03, 0.72], k.metal())
                    .pitch(QUARTER);
                self.tube([0., 1.17, back + 0.012], [0.67, 0.02, 0.67], glass)
                    .pitch(QUARTER);
            }
            Bell => {
                // Bulbs all round, as in a dressing room.
                self.round([0., 1.17, back], [0.80, 0.72, 0.04], timber);
                self.block([0., 1.17, back + 0.022], [0.62, 0.54, 0.008], glass);
                for i in 0..5 {
                    let y = 0.87 + i as f32 * 0.15;
                    for a in [-1., 1.] {
                        self.orb([a * 0.355, y, back + 0.035], [0.055, 0.055, 0.055], BULB);
                    }
                }
            }
            Wing => {
                self.part(Solid::Arch, [0., 1.16, back], [0.46, 0.76, 0.03], timber);
                self.part(
                    Solid::Arch,
                    [0., 1.16, back + 0.01],
                    [0.40, 0.69, 0.024],
                    glass,
                );
                for a in [-1., 1.] {
                    self.round([a * 0.345, 1.10, back + 0.06], [0.24, 0.62, 0.026], timber)
                        .turn(a * 0.5);
                    self.round(
                        [a * 0.345 - a * 0.004, 1.10, back + 0.073],
                        [0.19, 0.56, 0.012],
                        glass,
                    )
                    .turn(a * 0.5);
                }
            }
            _ => {
                self.part(Solid::Arch, [0., 1.18, back], [0.62, 0.84, 0.035], timber);
                self.part(
                    Solid::Arch,
                    [0., 1.18, back + 0.012],
                    [0.54, 0.76, 0.028],
                    glass,
                );
            }
        }
        for (i, h) in [0.13, 0.09, 0.16].into_iter().enumerate() {
            let at = x - 0.13 - i as f32 * 0.075;
            self.part(
                Solid::Gourd,
                [at, 0.754 + h * 0.5, 0.02 - i as f32 * 0.03],
                [0.06, h, 0.06],
                k.accent(i as u32).kind(5),
            );
        }
        self.part(
            Solid::Dome,
            [-x + 0.16, 0.785, 0.],
            [0.12, 0.06, 0.12],
            k.accent(1).kind(4),
        );
        // Its stool tucks underneath.
        if k.has(Tufted) || k.classic {
            self.tube([0., 0.40, z - 0.18], [0.36, 0.10, 0.34], k.cloth);
            self.part(
                Solid::Fluted,
                [0., 0.18, z - 0.18],
                [0.33, 0.35, 0.31],
                k.cloth.shade(0.95),
            );
        }
    }
    fn coats(&mut self, k: Kit) {
        let Kit {
            w, d, body, timber, ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        if w > 0.7 {
            // A rail of clothes on wheels, or a bench below hooks.
            let c = if k.loft || k.has(Metal) {
                k.trim
            } else {
                timber
            };
            if k.has(Doors) {
                self.round([0., 0.98, -z + 0.02], [w, 1.94, 0.03], body.kind(1));
                for i in 0..5 {
                    self.block(
                        [(i as f32 - 2.) * w * 0.2, 1.05, -z + 0.037],
                        [0.006, 1.7, 0.006],
                        body.kind(1).shade(0.7),
                    );
                }
                self.round([0., 0.43, 0.01], [w, 0.045, d - 0.02], timber);
                self.pad([0., 0.475, 0.01], [w - 0.02, 0.06, d - 0.05], k.cloth);
                for a in [-1., 1.] {
                    self.round(
                        [a * (x - 0.02), 0.21, 0.01],
                        [0.035, 0.42, d - 0.03],
                        timber,
                    );
                }
                self.round([0., 1.86, -z + 0.11], [w, 0.028, 0.2], timber);
                for i in 0..4 {
                    let at = (i as f32 - 1.5) * w * 0.23;
                    self.rod(
                        [at, 1.62, -z + 0.03],
                        [at, 1.64, -z + 0.10],
                        0.018,
                        k.metal(),
                    );
                    if i % 2 == 0 {
                        self.garment([at, 1.60, -z + 0.12], 0.68, k.accent(i as u32), 0.26);
                    }
                }
                self.part(
                    Solid::Basin,
                    [-w * 0.2, 1.96, -z + 0.12],
                    [0.30, 0.16, 0.17],
                    Paint(0xc99f68, 20),
                )
                .extra = 23.;
                return;
            }
            for v in [-1., 1.] {
                self.rod(
                    [v * (x - 0.043), 0.09, 0.],
                    [v * (x - 0.043), 1.70, 0.],
                    0.032,
                    c,
                );
                self.rod(
                    [v * (x - 0.043), 0.09, -z + 0.03],
                    [v * (x - 0.043), 0.09, z - 0.03],
                    0.032,
                    c,
                );
                for b in [-1., 1.] {
                    self.part(
                        Solid::Donut,
                        [v * (x - 0.043), 0.035, b * (z - 0.04)],
                        [0.07, 0.03, 0.07],
                        DARK,
                    )
                    .tilt(QUARTER);
                }
            }
            self.rod([-x + 0.02, 1.69, 0.], [x - 0.02, 1.69, 0.], 0.032, c);
            self.round([0., 0.115, 0.], [w - 0.1, 0.02, d - 0.05], timber);
            for i in 0..7 {
                let at = (i as f32 - 3.) * (w - 0.24) / 7.;
                self.garment(
                    [at, 1.655, 0.],
                    0.78 + 0.16 * k.chance(i),
                    finish((2 + 3 * i as u8 + k.seed as u8) % 30).kind(2),
                    0.0,
                );
            }
            for a in [-0.22, 0.12] {
                self.round([a, 0.165, 0.02], [0.09, 0.07, 0.25], k.accent(3).kind(6));
            }
            return;
        }
        // A tree for hats and coats.
        let c = if k.loft { k.trim } else { timber };
        for i in 0..if k.classic { 4 } else { 3 } {
            let t = TAU * i as f32 / if k.classic { 4. } else { 3. } + 0.4;
            self.span(
                Solid::Limb,
                [x * 0.92 * t.cos(), 0.02, x * 0.92 * t.sin()],
                [0., 0.24, 0.],
                0.04,
                0.04,
                c,
            );
        }
        self.part(
            if k.classic {
                Solid::Bobbin
            } else {
                Solid::Drum
            },
            [0., 0.94, 0.],
            [0.045, 1.60, 0.045],
            c,
        );
        self.orb([0., 1.78, 0.], [0.07, 0.09, 0.07], c);
        for j in 0..6 {
            let t = j as f32 * TAU / 6.;
            let y = if j % 2 == 0 { 1.62 } else { 1.42 };
            let (a, b) = (0.17 * t.sin(), 0.17 * t.cos());
            self.rod([0., y - 0.09, 0.], [a, y, b], 0.022, c);
            self.orb([a, y + 0.01, b], [0.035, 0.04, 0.035], c);
        }
        self.garment([0.085, 1.58, 0.05], 0.80, body.kind(2), 0.20);
        self.garment([-0.10, 1.38, -0.03], 0.55, k.accent(1), 0.18);
        self.part(
            Solid::Dome,
            [-0.07, 1.80, 0.08],
            [0.17, 0.11, 0.19],
            k.accent(2),
        );
        self.tube([-0.07, 1.752, 0.08], [0.28, 0.012, 0.30], k.accent(2));
    }
    /// Something with sleeves on a hanger. `deep` pushes it flat to a wall.
    fn garment(&mut self, at: [f32; 3], long: f32, c: Paint, deep: f32) {
        let [x, y, z] = at;
        let flat = deep > 0.;
        self.part(Solid::Bow, [x, y + 0.025, z], [0.05, 0.05, 0.008], CHROME);
        let from = self.parts.len();
        self.part(Solid::Wedge, [0., -0.045, 0.], [0.40, 0.09, 0.05], c);
        self.pad([0., -0.08 - long * 0.5, 0.], [0.38, long, 0.075], c);
        for a in [-1., 1.] {
            self.span(
                Solid::Limb,
                [a * 0.17, -0.08, 0.],
                [a * 0.205, -0.08 - long * 0.66, 0.02],
                0.09,
                0.08,
                c.shade(0.93),
            );
        }
        self.block(
            [0., -0.09 - long * 0.42, 0.039],
            [0.006, long * 0.72, 0.004],
            c.shade(0.6),
        );
        self.transform(
            from,
            Vec3::ZERO,
            if flat { yaw(0.35) } else { yaw(QUARTER) },
            Vec3::from(at),
        );
        if flat {
            for p in &mut self.parts[from..] {
                p.size *= 0.72;
                p.at = Vec3::from(at) + (p.at - Vec3::from(at)) * vec3(0.72, 0.9, 0.72);
            }
        }
    }
    fn basket(&mut self, k: Kit) {
        let Kit {
            w, d, body, timber, ..
        } = k;
        let weave = |c: Paint| Paint(c.0, 20);
        match k.pick(
            &[Knit, Leather, Metal, Slats, Doors, Louvre, Linen],
            if k.s == Style::Reed { Caned } else { Linen },
        ) {
            Metal => {
                for i in 0..14 {
                    let t = TAU * i as f32 / 14.;
                    self.rod(
                        [t.cos() * w * 0.36, 0.02, t.sin() * d * 0.36],
                        [t.cos() * w * 0.48, 0.42, t.sin() * d * 0.48],
                        0.009,
                        k.trim,
                    );
                }
                for (y, s) in [(0.02, 0.74), (0.22, 0.87), (0.42, 0.99)] {
                    self.ring([0., y, 0.], [w * s, 0.016, d * s], k.trim);
                }
                self.orb([0., 0.30, 0.], [w * 0.78, 0.30, d * 0.78], k.accent(0));
            }
            Slats => {
                // Logs for the stove.
                for a in [-1., 1.] {
                    self.part(
                        Solid::Bow,
                        [a * (w * 0.5 - 0.03), 0.20, 0.],
                        [d - 0.03, 0.40, 0.03],
                        k.trim,
                    )
                    .turn(QUARTER);
                }
                for i in 0..9 {
                    let row = i / 3;
                    let at = [0., 0.09 + row as f32 * 0.105, ((i % 3) as f32 - 1.) * 0.105];
                    self.tube(
                        at,
                        [0.10, w - 0.05, 0.10],
                        WALNUT.shade(0.9 + 0.1 * k.chance(i as u32)),
                    )
                    .tilt(QUARTER);
                    self.tube(at, [0.082, w - 0.045, 0.082], OAK.shade(1.2))
                        .tilt(QUARTER);
                }
            }
            Louvre => {
                // Slats on four posts, with a lid.
                self.block([0., 0.29, 0.], [w - 0.06, 0.48, d - 0.06], DARK);
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        self.round(
                            [a * (w * 0.5 - 0.02), 0.28, b * (d * 0.5 - 0.02)],
                            [0.036, 0.56, 0.036],
                            timber,
                        );
                    }
                }
                for i in 0..8 {
                    let y = 0.075 + i as f32 * 0.062;
                    for a in [-1., 1.] {
                        self.round(
                            [0., y, a * (d * 0.5 - 0.018)],
                            [w - 0.07, 0.046, 0.014],
                            body.kind(1),
                        );
                        self.round(
                            [a * (w * 0.5 - 0.018), y, 0.],
                            [0.014, 0.046, d - 0.07],
                            body.kind(1),
                        );
                    }
                }
                self.round([0., 0.573, 0.], [w + 0.012, 0.03, d + 0.012], timber);
                self.tube([0., 0.596, 0.], [0.05, 0.02, 0.05], timber.shade(0.8));
            }
            Doors => {
                self.round([0., 0.28, 0.], [w, 0.55, d], body.kind(1));
                self.round([0., 0.575, 0.], [w + 0.01, 0.03, d + 0.01], timber);
                self.block([0., 0.45, d * 0.5], [w * 0.5, 0.02, 0.006], DARK);
            }
            Linen | Leather | Knit => {
                let c = if k.has(Leather) {
                    body.kind(6)
                } else {
                    k.cloth
                };
                self.part(Solid::Basin, [0., 0.24, 0.], [w, 0.48, d], c);
                self.ring([0., 0.465, 0.], [w + 0.006, 0.05, d + 0.006], c.shade(1.1));
                for a in [-1., 1.] {
                    self.part(
                        Solid::Bow,
                        [0., 0.47, a * d * 0.47],
                        [0.15, 0.10, 0.02],
                        k.timber.kind(6),
                    );
                }
                self.pad([0.02, 0.44, 0.], [w * 0.7, 0.10, d * 0.7], k.pale);
            }
            _ => {
                self.part(Solid::Basin, [0., 0.24, 0.], [w, 0.47, d], weave(body))
                    .extra = 23.;
                self.part(
                    Solid::Dome,
                    [0., 0.52, 0.],
                    [w + 0.01, 0.11, d + 0.01],
                    weave(body),
                )
                .extra = 23.;
                self.ring([0., 0.475, 0.], [w + 0.012, 0.03, d + 0.012], timber);
                self.orb([0., 0.585, 0.], [0.045, 0.045, 0.045], timber);
            }
        }
    }
    fn screen(&mut self, k: Kit) {
        let Kit {
            w, body, timber, ..
        } = k;
        let style = k.pick(
            &[Caned, Slats, Arched, Louvre, Leaves, Paper, Planks],
            if k.s == Style::Reed { Caned } else { Paper },
        );
        for j in 0..4 {
            let a = j as f32 - 1.5;
            let from = self.parts.len();
            let each = w * 0.262;
            let h = 1.72;
            if style == Arched {
                self.part(
                    Solid::Arch,
                    [0., h * 0.5 + 0.02, 0.],
                    [each, h, 0.034],
                    body.kind(1),
                );
                self.part(
                    Solid::Arch,
                    [0., h * 0.5 + 0.03, 0.006],
                    [each - 0.07, h - 0.14, 0.034],
                    body.kind(1).shade(1.12),
                );
            } else {
                for s in [-1., 1.] {
                    self.round(
                        [s * (each * 0.5 - 0.014), h * 0.5, 0.],
                        [0.028, h, 0.034],
                        timber,
                    );
                    self.round(
                        [0., if s > 0. { h - 0.02 } else { 0.12 }, 0.],
                        [each - 0.05, 0.034, 0.030],
                        timber,
                    );
                }
                let inner = [each - 0.055, h - 0.17, 0.012];
                let mid = [0., h * 0.5 + 0.05, 0.];
                match style {
                    Caned => self.cane(mid, inner, &k),
                    Slats | Louvre => {
                        for i in 0..26 {
                            let y = 0.17 + i as f32 * 0.0585;
                            self.block([0., y, 0.], [inner[0], 0.048, 0.008], body.kind(1))
                                .pitch(if style == Louvre { 0.6 } else { 0. });
                        }
                    }
                    Planks => {
                        for i in 0..4 {
                            let x = (i as f32 - 1.5) * inner[0] / 4.;
                            self.round(
                                [x, mid[1], 0.],
                                [inner[0] / 4. - 0.004, inner[1], 0.016],
                                body.kind(1),
                            );
                        }
                    }
                    Leaves => {
                        self.block(mid, inner, k.cloth);
                    }
                    _ => {
                        self.block(mid, inner, body.kind(16));
                        for i in 1..5 {
                            self.block(
                                [0., 0.13 + i as f32 * 0.32, 0.],
                                [inner[0], 0.014, 0.018],
                                timber,
                            );
                        }
                        self.block(mid, [0.014, inner[1], 0.018], timber);
                    }
                }
            }
            let turn = if j % 2 == 0 { 0.42 } else { -0.42 };
            self.transform(from, Vec3::ZERO, yaw(turn), vec3(a * each * 0.925, 0., 0.));
        }
    }
}
