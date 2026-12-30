//! Tables of every height, and desks.
use super::*;
use Cut::*;

impl Model {
    /// A table top of any material, its upper face at `h`.
    pub(super) fn top(&mut self, k: &Kit, h: f32, w: f32, d: f32, round: bool) {
        let wood = if k.classic {
            k.timber.part(0)
        } else {
            k.body.kind(1)
        };
        let shape = if round { Solid::Drum } else { Solid::Bevel };
        match k.pick(&[Glass, Stone, Planks, Parquet, Caned, Tiles, Metal], Bare) {
            Glass => {
                self.part(shape, [0., h - 0.008, 0.], [w, 0.016, d], GLASS);
                if round {
                    self.ring(
                        [0., h - 0.022, 0.],
                        [w * 0.985, 0.024, d * 0.985],
                        k.metal(),
                    );
                } else {
                    for a in [-1., 1.] {
                        self.block(
                            [0., h - 0.028, a * (d * 0.5 - 0.02)],
                            [w - 0.02, 0.024, 0.024],
                            k.metal(),
                        );
                        self.block(
                            [a * (w * 0.5 - 0.02), h - 0.028, 0.],
                            [0.024, 0.024, d - 0.02],
                            k.metal(),
                        );
                    }
                }
            }
            Stone => {
                self.part(shape, [0., h - 0.018, 0.], [w, 0.036, d], k.body.kind(19))
                    .extra = k.stone();
                self.part(
                    shape,
                    [0., h - 0.045, 0.],
                    [w - 0.05, 0.022, d - 0.05],
                    k.timber,
                );
            }
            Planks if !round => {
                let n = (d / 0.16).round().max(2.) as i32;
                let each = d / n as f32;
                for i in 0..n {
                    let z = (i as f32 + 0.5) * each - d * 0.5;
                    let c = wood.shade(0.93 + 0.13 * k.chance(i as u32 + 9));
                    self.round(
                        [0., h - 0.021, z],
                        [w - 0.012 * k.chance(i as u32), 0.042, each - 0.003],
                        c,
                    );
                }
                for a in [-1., 1.] {
                    // Boards across the ends hold the others flat.
                    self.round(
                        [a * (w * 0.5 - 0.045), h - 0.02, 0.],
                        [0.09, 0.042, d + 0.008],
                        wood.shade(0.9),
                    );
                }
            }
            Parquet if !round => {
                let n = (w / 0.2).round().max(2.);
                let m = (d / 0.2).round().max(1.);
                self.round([0., h - 0.024, 0.], [w, 0.044, d], wood.shade(0.78));
                for i in 0..n as i32 {
                    for j in 0..m as i32 {
                        let (a, b) = ((w - 0.07) / n, (d - 0.07) / m);
                        let at = [
                            (i as f32 + 0.5 - n * 0.5) * a,
                            h - 0.001,
                            (j as f32 + 0.5 - m * 0.5) * b,
                        ];
                        let c = wood.shade(if (i + j) % 2 == 0 { 1.08 } else { 0.9 });
                        if (i + j) % 2 == 0 {
                            self.block(at, [a - 0.002, 0.004, b - 0.002], c);
                        } else {
                            self.block(at, [b - 0.002, 0.004, a - 0.002], c)
                                .turn(QUARTER);
                        }
                    }
                }
            }
            Caned => {
                self.part(shape, [0., h - 0.022, 0.], [w, 0.042, d], k.timber);
                let c = Paint(0xd9b67e, 20).part(2);
                self.part(shape, [0., h - 0.0005, 0.], [w - 0.10, 0.005, d - 0.10], c)
                    .extra = 22.;
            }
            Tiles => {
                self.part(shape, [0., h - 0.024, 0.], [w, 0.042, d], k.trim);
                let (n, m) = ((w / 0.13).floor(), (d / 0.13).floor());
                for i in 0..n as i32 {
                    for j in 0..m as i32 {
                        let (x, z) = (
                            (i as f32 + 0.5 - n * 0.5) * 0.128,
                            (j as f32 + 0.5 - m * 0.5) * 0.128,
                        );
                        if round && x.hypot(z) > w * 0.5 - 0.09 {
                            continue;
                        }
                        let c = [k.body.kind(4), k.pale.kind(4), k.body.kind(4).shade(0.72)];
                        self.round(
                            [x, h - 0.004, z],
                            [0.122, 0.010, 0.122],
                            c[if k.has(Crossed) {
                                ((i + j) % 2) as usize
                            } else {
                                ((i * 2 + j * 3) % 3) as usize
                            }],
                        );
                    }
                }
            }
            Metal => {
                self.part(shape, [0., h - 0.012, 0.], [w, 0.024, d], k.body.kind(3));
                if round {
                    self.ring(
                        [0., h - 0.012, 0.],
                        [w + 0.006, 0.026, d + 0.006],
                        k.metal(),
                    );
                }
            }
            _ => {
                if round {
                    // An eased edge catches the light all the way round.
                    self.tube([0., h - 0.012, 0.], [w, 0.024, d], wood);
                    self.tube(
                        [0., h - 0.031, 0.],
                        [w - 0.035, 0.016, d - 0.035],
                        wood.shade(0.9),
                    );
                    if k.classic {
                        self.ring([0., h - 0.002, 0.], [w * 0.88, 0.006, d * 0.88], k.metal());
                    }
                } else {
                    self.round([0., h - 0.016, 0.], [w, 0.032, d], wood);
                    self.round(
                        [0., h - 0.037, 0.],
                        [w - 0.03, 0.014, d - 0.03],
                        wood.shade(0.86),
                    );
                }
            }
        }
    }
    /// One drawer front with its handle.
    pub(super) fn drawer(&mut self, k: &Kit, at: [f32; 3], w: f32, h: f32, c: Paint) {
        let [x, y, z] = at;
        self.block(
            [x, y, z - 0.004],
            [w + 0.006, h + 0.006, 0.012],
            c.shade(0.45),
        );
        self.round([x, y, z], [w, h, 0.02], c);
        if k.has(Framed) || k.classic && !k.has(Flat) {
            self.block(
                [x, y, z + 0.0095],
                [w - 0.03, h - 0.03, 0.004],
                c.shade(0.80),
            );
            self.round(
                [x, y, z + 0.010],
                [w - 0.046, h - 0.046, 0.008],
                c.shade(1.03),
            );
        } else if k.has(Reeded) {
            let n = (w / 0.03) as i32;
            for i in 0..n {
                let at = x + w * ((i as f32 + 0.5) / n as f32 - 0.5);
                self.tube([at, y, z + 0.008], [0.026, h - 0.008, 0.016], c);
            }
        } else if k.has(Caned) {
            self.cane([x, y, z + 0.009], [w - 0.05, h - 0.05, 0.006], k);
        }
        self.pull(k, [x, y, z + 0.014], w, false);
    }
    /// A handle for a drawer, or upright for a door.
    pub(super) fn pull(&mut self, k: &Kit, at: [f32; 3], w: f32, upright: bool) {
        let [x, y, z] = at;
        let c = k.metal();
        let style = k.pick(
            &[Knobs, Bars, Cups, Pulls, Rungs],
            match k.s {
                Style::Simple | Style::Oak | Style::Classic => Knobs,
                Style::Reed => Cups,
                Style::Deluxe => Pulls,
                _ => Bars,
            },
        );
        // Shell pulls belong on drawers; a door beside them has a knob.
        let style = if style == Cups && upright {
            Knobs
        } else {
            style
        };
        match style {
            Knobs => {
                let c = if k.classic || k.loft {
                    c
                } else {
                    k.timber.part(2)
                };
                let spread = if w > 0.55 && !upright { w * 0.27 } else { 0. };
                for a in [-1., 1.] {
                    if a > 0. && spread == 0. {
                        break;
                    }
                    self.tube([x + a * spread, y, z + 0.004], [0.014, 0.02, 0.014], c)
                        .pitch(QUARTER);
                    self.orb([x + a * spread, y, z + 0.018], [0.032, 0.032, 0.022], c);
                }
            }
            Cups => {
                self.part(Solid::Dome, [x, y, z + 0.008], [0.09, 0.034, 0.045], c);
                self.block(
                    [x, y - 0.018, z + 0.006],
                    [0.082, 0.006, 0.03],
                    c.shade(0.5),
                );
            }
            Pulls => {
                for a in [-1., 1.] {
                    self.tube(
                        [x + a * 0.035, y + 0.008, z + 0.002],
                        [0.022, 0.008, 0.022],
                        c,
                    )
                    .pitch(QUARTER);
                }
                self.part(
                    Solid::Bow,
                    [x, y - 0.008, z + 0.010],
                    [0.082, 0.034, 0.010],
                    c,
                )
                .tilt(PI);
            }
            Rungs => {
                self.block(
                    [x, y, z - 0.002],
                    [
                        if upright { 0.03 } else { w * 0.32 },
                        if upright { 0.16 } else { 0.026 },
                        0.006,
                    ],
                    BLACK,
                );
            }
            _ => {
                let long = if upright {
                    0.22
                } else {
                    (w * 0.42).clamp(0.08, 0.4)
                };
                let (a, b) = if upright {
                    ([0., long * 0.4], [0.013, long])
                } else {
                    ([long * 0.4, 0.], [long, 0.013])
                };
                self.round([x, y, z + 0.022], [b[0], b[1], 0.012], c);
                for s in [-1., 1.] {
                    self.block(
                        [x + s * a[0], y + s * a[1], z + 0.008],
                        [0.01, 0.01, 0.026],
                        c,
                    );
                }
            }
        }
    }

    pub(super) fn table(&mut self, k: Kit) {
        let Kit {
            w,
            d,
            f,
            timber,
            body,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        let h = f.surface().unwrap_or(0.564);
        let round = f == Form::RoundTable
            || k.has(Round)
            || k.has(Drums)
            || k.s == Style::Arc && !k.has(Rect) && f != Form::Desk && f != Form::Console;
        // What to stand it on.
        if round {
            if k.has(Drums) {
                return self.drum_table(&k, h);
            }
            if k.has(Tripod) || k.has(Stick) {
                for i in 0..3 {
                    let t = TAU * i as f32 / 3. + 0.5;
                    let (a, b) = (t.cos() * w * 0.42, t.sin() * d * 0.42);
                    self.span(
                        Solid::Peg,
                        [a, 0., b],
                        [a * 0.72, h - 0.03, b * 0.72],
                        0.05,
                        0.05,
                        timber,
                    );
                }
                self.tube([0., h * 0.42, 0.], [w * 0.56, 0.02, d * 0.56], timber);
            } else if k.has(Hairpin) || k.has(Tapered) || k.has(Block) {
                self.feet(&k, x * 0.62, z * 0.62, h - 0.03);
            } else if k.has(Ring) {
                // Hoops of thin steel, one above the other.
                for (y, s) in [(0.012, 0.72), (h - 0.035, 0.80)] {
                    self.ring([0., y, 0.], [w * s, 0.022, d * s], k.trim);
                }
                for i in 0..8 {
                    let t = TAU * i as f32 / 8.;
                    self.rod(
                        [t.cos() * w * 0.355, 0.01, t.sin() * d * 0.355],
                        [t.cos() * w * 0.395, h - 0.03, t.sin() * d * 0.395],
                        0.012,
                        k.trim,
                    );
                }
            } else {
                let c = if k.has(Stone) && !k.has(Pedestal) {
                    k.body.kind(19)
                } else if k.s == Style::Arc {
                    body.kind(4)
                } else {
                    timber
                };
                self.pedestal(&k, w.min(d) * 0.46, h - 0.035, c);
            }
            self.top(&k, h, w, d, true);
            if k.has(Drawers) {
                self.tube([0., h - 0.09, 0.], [w * 0.88, 0.10, d * 0.88], timber);
                self.pull(&k, [0., h - 0.09, z * 0.88], 0.2, false);
            }
            if k.has(Shelved) {
                self.tube([0., h * 0.36, 0.], [w * 0.7, 0.022, d * 0.7], timber);
            }
            self.dress_table(&k, h);
            return;
        }
        let style = k.pick(&[Trestle, Pedestal, Slab, Crossed, Waterfall, Cubes], Bare);
        match style {
            Trestle => {
                for a in [-1., 1.] {
                    let at = a * (x - w * 0.16);
                    if k.loft {
                        for b in [-1., 1.] {
                            self.beam(
                                [at - 0.10, 0., b * (z - 0.07)],
                                [at, h - 0.05, b * (z - 0.12)],
                                0.036,
                                k.trim,
                            );
                            self.beam(
                                [at + 0.10, 0., b * (z - 0.07)],
                                [at, h - 0.05, b * (z - 0.12)],
                                0.036,
                                k.trim,
                            );
                        }
                        self.block([at, h - 0.06, 0.], [0.05, 0.035, d - 0.14], k.trim);
                        self.rod(
                            [at, h * 0.36, -z + 0.09],
                            [at, h * 0.36, z - 0.09],
                            0.02,
                            k.trim,
                        );
                    } else {
                        self.round([at, 0.035, 0.], [0.10, 0.07, d - 0.10], timber);
                        self.part(
                            Solid::Urn,
                            [at, h * 0.5, 0.],
                            [d * 0.34, h - 0.10, 0.062],
                            timber,
                        )
                        .turn(QUARTER);
                        self.round([at, h - 0.075, 0.], [0.09, 0.06, d - 0.18], timber);
                    }
                }
                if !k.loft {
                    self.round([0., h * 0.42, 0.], [w * 0.80, 0.075, 0.034], timber);
                    for a in [-1., 1.] {
                        self.round(
                            [a * (w * 0.405), h * 0.42, 0.],
                            [0.03, 0.10, 0.05],
                            timber.shade(0.8),
                        );
                    }
                }
            }
            Pedestal => {
                for a in [-1., 1.] {
                    let from = self.parts.len();
                    self.pedestal(&k, z.min(0.5) * 0.8, h - 0.04, timber);
                    self.transform(from, Vec3::ZERO, Quat::IDENTITY, vec3(a * w * 0.27, 0., 0.));
                }
            }
            Slab | Waterfall => {
                let c = if k.has(Stone) {
                    k.body.kind(19)
                } else {
                    k.body.kind(1)
                };
                let e = k.stone();
                for a in [-1., 1.] {
                    let at = a * (x - if style == Waterfall { 0.022 } else { w * 0.14 });
                    let p = self.round(
                        [at, (h - 0.03) * 0.5, 0.],
                        [
                            0.044,
                            h - 0.03,
                            d - if style == Waterfall { 0.004 } else { 0.08 },
                        ],
                        c,
                    );
                    if c.1 == 19 {
                        p.extra = e;
                    }
                }
            }
            Cubes => {
                // A nest of open boxes.
                let n = (w / 0.5).round().max(1.) as i32;
                let each = w / n as f32;
                for i in 0..n {
                    let at = (i as f32 + 0.5) * each - x;
                    for a in [-1., 1.] {
                        self.block(
                            [at + a * (each * 0.5 - 0.012), h * 0.5 - 0.01, 0.],
                            [0.022, h - 0.03, d - 0.02],
                            timber,
                        );
                    }
                    self.block([at, 0.03, 0.], [each - 0.04, 0.022, d - 0.02], timber);
                    self.block(
                        [at, h * 0.5, -z + 0.03],
                        [each - 0.05, h - 0.08, 0.012],
                        timber.shade(0.7),
                    );
                    self.book_row(
                        at - each * 0.40,
                        0.045,
                        z - 0.16,
                        each * 0.55,
                        (h - 0.12).min(0.27),
                        i as usize * 3,
                    );
                }
            }
            _ => {
                self.feet(&k, x - 0.06, z - 0.06, h - 0.045);
                if !k.has(Hairpin) && !k.has(Sled) && !k.has(Skirted) && f != Form::CoffeeTable {
                    // Rails under the top.
                    for a in [-1., 1.] {
                        self.block(
                            [0., h - 0.075, a * (z - 0.06)],
                            [w - 0.14, 0.07, 0.022],
                            timber,
                        );
                        self.block(
                            [a * (x - 0.06), h - 0.075, 0.],
                            [0.022, 0.07, d - 0.14],
                            timber,
                        );
                    }
                }
            }
        }
        self.top(&k, h, w, d, false);
        let drawers = k.has(Drawers)
            || matches!(f, Form::SideTable | Form::Console | Form::Desk)
                && !k.has(Open)
                && !matches!(style, Slab | Waterfall | Cubes | Pedestal);
        match f {
            Form::Desk if k.has(Doors) || k.has(Wide) || (k.classic && !k.has(Open)) => {
                // Pedestals of drawers on both sides, a kneehole between.
                let each = (w * 0.27).min(0.5);
                let c = k.body.kind(1);
                for a in [-1., 1.] {
                    let at = a * (x - each * 0.5 - 0.03);
                    self.round([at, 0.38, 0.], [each, 0.66, d - 0.06], c.shade(0.94));
                    for j in 0..3 {
                        let (y, tall) = [(0.18, 0.24), (0.41, 0.17), (0.60, 0.15)][j];
                        self.drawer(&k, [at, y, z - 0.03], each - 0.035, tall, c);
                    }
                }
                self.drawer(&k, [0., h - 0.09, z - 0.05], w - 2. * each - 0.11, 0.08, c);
                self.block([0., 0.44, -z + 0.06], [w - 0.12, 0.55, 0.02], c.shade(0.8));
            }
            Form::Console if k.has(Shelved) || k.has(Open) => {
                for y in [0.16, 0.42] {
                    self.round([0., y, 0.], [w - 0.13, 0.024, d - 0.08], timber);
                }
                self.book_row(-x + 0.12, 0.172, z - 0.15, w * 0.3, 0.21, k.seed as usize);
                self.part(
                    Solid::Basin,
                    [w * 0.24, 0.275, 0.],
                    [0.36, 0.20, d - 0.14],
                    Paint(0xc99f68, 20).part(2),
                )
                .extra = 23.;
                self.part(
                    Solid::Gourd,
                    [0.02, 0.53, 0.],
                    [0.13, 0.19, 0.13],
                    k.body.kind(4),
                );
            }
            Form::Console if k.has(Doors) || k.classic || k.has(Louvre) || k.has(Reeded) => {
                let c = k.body.kind(1);
                self.round([0., 0.42, 0.], [w - 0.05, 0.58, d - 0.05], c.shade(0.93));
                let n = (w / 0.45).round().max(2.) as i32;
                let each = (w - 0.07) / n as f32;
                for i in 0..n {
                    let at = (i as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.door(&k, [at, 0.42, z - 0.02], each - 0.012, 0.54, c, i % 2 == 0);
                }
            }
            _ if drawers => {
                let n = if w > 1. { 3 } else { 1 };
                let c = k.body.kind(1);
                let each = (w - 0.15) / n as f32;
                let tall = if f == Form::CoffeeTable { 0.11 } else { 0.125 };
                self.block(
                    [0., h - 0.04 - tall * 0.5, 0.],
                    [w - 0.14, tall, d - 0.10],
                    c.shade(0.85),
                );
                for j in 0..n {
                    let at = (j as f32 + 0.5 - n as f32 * 0.5) * each;
                    self.drawer(
                        &k,
                        [at, h - 0.045 - tall * 0.5, z - 0.045],
                        each - 0.012,
                        tall - 0.012,
                        c,
                    );
                }
            }
            _ => {}
        }
        if f == Form::SideTable && !k.has(Hairpin) && style == Bare
            || k.has(Shelved) && f != Form::Console
        {
            let y = if f == Form::CoffeeTable { 0.15 } else { 0.17 };
            self.round([0., y, 0.], [w - 0.10, 0.022, d - 0.10], timber);
            if f == Form::CoffeeTable {
                self.books([-w * 0.2, y + 0.012, 0.], 3, k.seed);
            }
        }
        if f == Form::Drawing {
            self.block([0., h + 0.001, 0.09], [0.38, 0.003, 0.27], WHITE);
            self.block(
                [0.02, h + 0.003, 0.10],
                [0.2, 0.002, 0.17],
                Paint(0xffffff, 13),
            )
            .extra = 25.;
            for j in 0..4 {
                let z = -0.14 + j as f32 * 0.026;
                self.rod(
                    [-0.195, h + 0.01, z],
                    [0.033, h + 0.01, z],
                    0.016,
                    finish([20, 25, 15, 9][j]),
                );
            }
            self.part(
                Solid::Basin,
                [0.28, h + 0.05, -0.12],
                [0.09, 0.10, 0.09],
                k.body.kind(4),
            );
        }
        self.dress_table(&k, h);
    }
    /// Things left on a table, where the design is sold with them.
    /// Tables which are all body: a cable drum, a cask, a stump and a pebble.
    fn drum_table(&mut self, k: &Kit, h: f32) {
        let Kit {
            w, d, timber, body, ..
        } = *k;
        let wood = body.kind(1);
        if k.f == Form::RoundTable {
            // Two great discs on a core of staves, bolted through.
            for (y, t) in [(0.035, 0.07), (h - 0.03, 0.06)] {
                self.tube([0., y, 0.], [w, t, d], wood);
                self.ring([0., y, 0.], [w + 0.004, t * 0.5, d + 0.004], INK.kind(3));
            }
            for i in 0..14 {
                let t = TAU * i as f32 / 14.;
                let (a, b) = (t.cos() * w * 0.24, t.sin() * d * 0.24);
                let c = wood.shade(0.82 + 0.14 * k.chance(i));
                self.round([a, h * 0.5, b], [0.05, h - 0.12, w * 0.108], c)
                    .turn(t);
            }
            for i in 0..6 {
                let t = TAU * i as f32 / 6.;
                self.tube(
                    [t.cos() * w * 0.33, h + 0.002, t.sin() * d * 0.33],
                    [0.035, 0.008, 0.035],
                    INK.kind(3),
                );
            }
            self.tube([0., h + 0.001, 0.], [0.10, 0.004, 0.10], DARK);
        } else if k.has(Metal) {
            // Beaten all over with a round hammer.
            let c = body.kind(3);
            self.tube([0., h * 0.5, 0.], [w * 0.92, h - 0.03, d * 0.92], c);
            for y in [0.02, h - 0.02] {
                self.ring([0., y, 0.], [w * 0.96, 0.045, d * 0.96], c.shade(1.1));
            }
            for j in 0..5 {
                for i in 0..22 {
                    let t = TAU * (i as f32 + 0.5 * (j % 2) as f32) / 22.;
                    let y = 0.075 + j as f32 * (h - 0.15) / 4.;
                    self.orb(
                        [t.cos() * w * 0.456, y, t.sin() * d * 0.456],
                        [0.10, 0.075, 0.016],
                        c.shade(0.94),
                    )
                    .turn(t - QUARTER);
                }
            }
            self.tube(
                [0., h - 0.006, 0.],
                [w * 0.93, 0.012, d * 0.93],
                c.shade(1.05),
            );
        } else if k.has(Drawers) {
            // A cask: bellied staves inside iron hoops.
            let half = h * 0.5;
            for i in 0..18 {
                let t = TAU * i as f32 / 18.;
                let c = wood.shade(0.86 + 0.16 * k.chance(i));
                for (y, lean) in [(0.17, 0.10), (0.5, 0.), (0.83, -0.10)] {
                    let r = if lean == 0. { 0.475 } else { 0.452 };
                    let from = self.parts.len();
                    self.round([0., 0., 0.], [w * 0.170, h * 0.35, 0.024], c)
                        .pitch(lean);
                    self.transform(
                        from,
                        Vec3::ZERO,
                        yaw(t - QUARTER),
                        vec3(t.cos() * w * r, h * y, t.sin() * d * r),
                    );
                }
            }
            for (y, r) in [
                (0.05, 0.965),
                (half * 0.62, 1.045),
                (h - half * 0.62, 1.045),
                (h - 0.05, 0.965),
            ] {
                self.ring([0., y, 0.], [w * r, 0.034, d * r], INK.kind(3));
            }
            self.tube(
                [0., h - 0.014, 0.],
                [w * 0.86, 0.028, d * 0.86],
                wood.shade(1.1),
            );
            self.tube([0., h * 0.5, d * 0.495], [0.06, 0.03, 0.06], WALNUT)
                .pitch(QUARTER);
        } else if k.has(Planks) {
            // Sawn from the wood, bark and all.
            let bark = Paint(0x5d4632, 1);
            self.part(
                Solid::Shade,
                [0., h * 0.5 - 0.01, 0.],
                [w * 0.90, h - 0.02, d * 0.90],
                bark,
            );
            for i in 0..13 {
                let t = TAU * i as f32 / 13.;
                let top = 0.33 + 0.10 * k.chance(i);
                let foot = 0.44 + 0.06 * k.chance(i + 20);
                self.span(
                    Solid::Limb,
                    [t.cos() * w * foot, 0.01, t.sin() * d * foot],
                    [t.cos() * w * top, h - 0.05, t.sin() * d * top],
                    0.07,
                    0.05,
                    bark.shade(0.8 + 0.35 * k.chance(i + 40)),
                );
            }
            self.tube(
                [0., h - 0.022, 0.],
                [w * 0.93, 0.040, d * 0.90],
                bark.shade(1.1),
            );
            self.tube(
                [0., h - 0.012, 0.],
                [w * 0.885, 0.030, d * 0.855],
                timber.shade(1.14),
            );
            for i in 1..6 {
                let s = 0.86 * i as f32 / 6.;
                self.ring(
                    [0.012, h + 0.0025, 0.006],
                    [w * s, 0.004, d * s * 0.96],
                    timber.shade(0.78),
                );
            }
        } else {
            // A pebble cut in half, and set on a smaller one.
            let c = body.kind(4);
            self.orb([0., h * 0.46, 0.], [w, h * 0.92, d], c);
            self.tube([0., 0.03, 0.], [w * 0.62, 0.06, d * 0.62], c.shade(0.8));
            self.tube([0., h - 0.022, 0.], [w * 0.90, 0.044, d * 0.90], c);
            self.ring([0., h - 0.022, 0.], [w * 0.925, 0.05, d * 0.925], c);
        }
        let _ = timber;
        self.dress_table(k, h);
    }
    fn dress_table(&mut self, k: &Kit, h: f32) {
        if k.has(Throw) {
            // A cloth with its corners hanging.
            let c = k.accent(1);
            self.round([0., h + 0.004, 0.], [k.w * 0.34, 0.008, k.d + 0.01], c);
            for a in [-1., 1.] {
                self.block(
                    [0., h - 0.08, a * (k.d * 0.5 + 0.006)],
                    [k.w * 0.34, 0.17, 0.006],
                    c,
                );
            }
        }
    }
    /// A loose stack of books.
    pub(super) fn books(&mut self, at: [f32; 3], n: usize, seed: u32) {
        let mut y = at[1];
        for i in 0..n {
            let r = seed as usize + i * 5;
            let c = finish([6, 2, 15, 16, 21, 18, 3, 11, 17, 10, 4][r % 11]).shade(0.95);
            let tall = 0.024 + 0.006 * (r % 4) as f32;
            let turn = 0.24 * (r as f32 * 1.7).sin();
            let (w, d) = (0.25 - 0.02 * i as f32, 0.18 - 0.012 * i as f32);
            self.round([at[0], y + tall * 0.5, at[2]], [w, tall, d], c)
                .turn(turn);
            self.block(
                [at[0], y + tall * 0.5, at[2]],
                [w - 0.012, tall * 0.7, d + 0.002],
                WHITE.shade(0.92),
            )
            .turn(turn);
            y += tall;
        }
    }
    pub(super) fn book_row(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, seed: usize) {
        let mut at = x;
        let mut j = seed;
        while at < x + w - 0.02 {
            let r = |n: usize| ((j * 37 + n * 101) % 17) as f32 / 16.;
            let wide = (0.022 + 0.03 * r(1)).min(x + w - at);
            let tall = h * (0.66 + 0.30 * r(2));
            let c =
                finish([6, 2, 0, 15, 16, 21, 18, 3, 5, 11, 17, 10, 4][(j * 7) % 13]).shade(0.94);
            let deep = 0.15 + 0.03 * r(3);
            let lean = if r(4) > 0.92 { 0.10 } else { 0. };
            self.round(
                [at + wide * 0.5, y + tall * 0.5, z],
                [wide - 0.002, tall, deep],
                c,
            )
            .tilt(lean);
            if r(5) > 0.4 {
                let gold = if r(5) > 0.7 { BRASS } else { WHITE.shade(0.85) };
                self.block(
                    [at + wide * 0.5, y + tall * 0.78, z + deep * 0.5],
                    [wide - 0.006, 0.007, 0.003],
                    gold,
                )
                .tilt(lean);
            }
            at += wide + if lean > 0. { 0.012 } else { 0. };
            j += 1;
        }
    }
}
