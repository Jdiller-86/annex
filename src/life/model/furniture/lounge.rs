use super::*;
impl Model {
    pub(super) fn seat(&mut self, k: Kit) {
        use Form::*;
        let Kit {
            w,
            d,
            body,
            cloth,
            trim,
            timber,
            s,
            classic,
            ..
        } = k;
        let x = w * 0.5;
        let z = d * 0.5;
        match k.f {
            Sofa | Armchair => {
                let n = if k.f == Armchair {
                    1
                } else {
                    (w / 0.67).round() as i32
                }
                .clamp(1, 4);
                let low = matches!(s, Style::Studio | Style::Arc);
                let arm = if low { 0.16 } else { 0.117 };
                let seat = w - 2. * arm;
                let bay = seat / n as f32;
                let base = if low { 0.07 } else { 0.142 };
                self.legs(x - 0.125, z - 0.11, base + 0.05, 0.065, 0.021, trim);
                self.round([0., base + 0.042, 0.], [w - 0.067, 0.105, d - 0.06], timber);
                self.pad(
                    [0., 0.254, 0.],
                    [w - 0.035, 0.178, d - 0.03],
                    cloth.shade(0.84),
                );
                self.pad([0., 0.545, -z + 0.093], [w, 0.625, 0.164], cloth);
                for edge in [-1., 1.] {
                    let at = (x - arm * 0.5) * edge;
                    if s == Style::Reed || s == Style::Loft {
                        self.round([at, 0.604, 0.01], [arm * 0.72, 0.06, d - 0.10], trim);
                        for j in 0..7 {
                            self.rod(
                                [at, 0.24, -z + 0.14 + j as f32 * (d - 0.28) / 6.],
                                [at, 0.60, -z + 0.14 + j as f32 * (d - 0.28) / 6.],
                                if k.loft { 0.022 } else { 0.032 },
                                timber,
                            );
                        }
                    } else {
                        self.pad([at, 0.436, 0.], [arm, 0.434, d], cloth);
                        if classic {
                            self.tube([at, 0.652, 0.0], [arm + 0.035, d, arm + 0.035], cloth)
                                .pitch(QUARTER);
                        }
                        if k.f == Armchair && s == Style::Classic {
                            self.pad([at, 0.827, -z + 0.158], [arm, 0.49, 0.316], cloth);
                        }
                    }
                }
                for j in 0..n {
                    let cx = -seat * 0.5 + (j as f32 + 0.5) * bay;
                    self.pad([cx, 0.393, 0.067], [bay - 0.009, 0.177, d - 0.15], cloth);
                    self.round(
                        [cx, 0.403, z - 0.009],
                        [bay - 0.043, 0.007, 0.012],
                        cloth.shade(0.73),
                    );
                    self.pad(
                        [cx, 0.678, -z + 0.22],
                        [
                            bay - 0.013,
                            if k.f == Armchair { 0.62 } else { 0.516 },
                            0.203,
                        ],
                        cloth.shade(1.054),
                    )
                    .pitch(-0.171);
                    if classic {
                        for a in [-1., 1.] {
                            self.buttons(
                                [cx, 0.677 + a * 0.091, -z + 0.341 - a * 0.016],
                                3,
                                bay * 0.78,
                                cloth.shade(0.61),
                            );
                        }
                    }
                }
                if k.f == Sofa {
                    for side in [-1., 1.] {
                        let fill = if side < 0. {
                            k.pale
                        } else {
                            if body.color().x > 0.78 {
                                Paint(0x447672, 2)
                            } else {
                                Paint(0xd5a15e, 2)
                            }
                        };
                        let cx = side * (x - arm - 0.187);
                        self.pad([cx, 0.616, -0.015], [0.34, 0.345, 0.133], fill)
                            .pitch(-0.32)
                            .tilt(side * 0.19);
                        self.pad([cx, 0.618, 0.078], [0.044, 0.045, 0.014], fill.shade(0.83));
                    }
                }
            }
            Chair | Stool => {
                let h = if k.f == Stool { 0.66 } else { 0.434 };
                self.legs(x - 0.076, z - 0.074, h, 0.038, 0.043, trim);
                for a in [-1., 1.] {
                    self.block([0., 0.173, a * (z - 0.05)], [w - 0.08, 0.029, 0.03], trim);
                    if k.f == Chair {
                        self.beam(
                            [a * (x - 0.04), 0.425, -z + 0.03],
                            [a * (x - 0.04), 0.913, -z - 0.014],
                            0.033,
                            trim,
                        );
                    }
                }
                if k.f == Stool {
                    self.tube([0., h, 0.], [w, 0.075, d], cloth);
                } else {
                    self.pad([0., h, 0.], [w, 0.081, d], cloth);
                    if matches!(s, Style::Oak | Style::Reed) {
                        for n in 0..3 {
                            self.round(
                                [0., 0.66 + 0.095 * n as f32, -z + 0.023],
                                [w, 0.066, 0.028],
                                timber,
                            );
                        }
                    } else {
                        self.pad([0., 0.775, -z + 0.013], [w, 0.32, 0.064], cloth)
                            .pitch(-0.108);
                    }
                }
            }
            Bench => {
                self.legs(x - 0.146, z - 0.065, 0.43, 0.061, 0.01, trim);
                for n in 0..4 {
                    self.round(
                        [0., 0.43, -z + 0.06 + n as f32 * (d - 0.12) / 3.],
                        [w, 0.048, d / 4. - 0.013],
                        body.kind(1),
                    );
                }
                for side in [-1., 1.] {
                    self.beam(
                        [side * (x - 0.12), 0.41, -z + 0.02],
                        [side * (x - 0.12), 0.85, -z - 0.05],
                        0.046,
                        trim,
                    );
                }
                for n in 0..3 {
                    self.round(
                        [0., 0.589 + n as f32 * 0.108, -z + 0.023 - n as f32 * 0.014],
                        [w, 0.082, 0.042],
                        body.kind(1),
                    );
                }
            }
            Deckchair => {
                self.legs(x - 0.096, z - 0.217, 0.245, 0.046, 0.077, trim);
                self.round([0., 0.265, 0.], [w, 0.078, d], timber);
                self.pad([0., 0.361, 0.316], [w - 0.07, 0.132, d - 0.65], cloth);
                self.pad([0., 0.518, -z + 0.375], [w - 0.07, 0.147, 0.76], cloth)
                    .pitch(0.484);
                self.pad([0., 0.69, -z + 0.206], [w - 0.2, 0.136, 0.275], k.pale)
                    .pitch(0.484);
            }
            _ => {
                if s == Style::Arc {
                    self.tube([0., 0.193, 0.], [w - 0.03, 0.37, d - 0.03], cloth);
                    self.tube([0., 0.38, 0.], [w, 0.07, d], cloth.shade(1.12));
                } else {
                    self.legs(x - 0.075, z - 0.07, 0.128, 0.06, 0.01, timber);
                    self.pad([0., 0.24, 0.], [w, 0.245, d], cloth);
                    self.pad([0., 0.368, 0.], [w, 0.107, d], cloth.shade(1.05));
                }
            }
        }
    }

    pub(super) fn bed(&mut self, k: Kit, product: Product) {
        let Kit {
            mut w,
            mut d,
            timber,
            cloth,
            trim,
            pale,
            classic,
            ..
        } = k;
        let old = self.parts.len();
        if k.f == Form::Daybed {
            std::mem::swap(&mut w, &mut d);
        }
        let x = w * 0.5;
        let z = d * 0.5;
        let bunk = k.f == Form::Bunk;
        let top = if bunk {
            1.88
        } else if product == Product::Canopy {
            2.23
        } else {
            0.485
        };
        self.legs(x - 0.041, z - 0.053, top, 0.075, 0., timber);
        if product == Product::Canopy {
            for side in [-1., 1.] {
                self.block([side * (x - 0.041), top, 0.], [0.071, 0.071, d], timber);
                self.block([0., top, side * (z - 0.039)], [w, 0.071, 0.071], timber);
                self.block(
                    [side * (x - 0.058), 1.255, -z + 0.29],
                    [0.08, 1.89, 0.53],
                    pale.kind(16),
                );
            }
        }
        if !bunk {
            if k.f == Form::Daybed {
                self.round([-x + 0.04, 0.61, 0.], [0.085, 0.55, d], timber);
            }
            self.round(
                [0., 0.62, -z + 0.041],
                [w, 0.88, 0.08],
                if classic { timber } else { cloth.shade(0.68) },
            );
            let sections = (w / 0.25).ceil() as usize;
            for j in 0..sections {
                let pitch = (w - 0.071) / sections as f32;
                self.pad(
                    [
                        ((j as f32 + 0.5) - sections as f32 * 0.5) * pitch,
                        0.855,
                        -z + 0.094,
                    ],
                    [pitch - 0.006, 0.425, 0.075],
                    if classic { timber.shade(1.15) } else { cloth },
                );
            }
            if product == Product::Critter {
                for side in [-1., 1.] {
                    self.orb(
                        [side * 0.175, 1.113, -z + 0.05],
                        [0.142, 0.353, 0.072],
                        pale,
                    )
                    .tilt(-side * 0.175);
                }
            }
            if classic {
                self.block([0., 0.615, z - 0.05], [w, 0.28, 0.081], timber);
                self.round([0., 1.08, -z + 0.04], [w + 0.04, 0.052, 0.127], trim);
            }
        }
        for deck in 0..=u8::from(bunk) {
            let y = deck as f32 * 1.13;
            self.round([0., y + 0.301, 0.], [w, 0.14, d], timber);
            self.round([0., y + 0.463, 0.], [w - 0.038, 0.208, d - 0.112], pale);
            // Tucked in behind the rail of a daybed.
            let tuck = if k.f == Form::Daybed { 0.09 } else { -0.005 };
            self.round(
                [tuck * 0.5, y + 0.504, 0.22],
                [w - tuck, 0.207, d - 0.59],
                cloth,
            );
            self.pad(
                [tuck * 0.5, y + 0.611, -z + 0.568],
                [w - tuck, 0.08, 0.166],
                pale,
            );
            self.round(
                [tuck * 0.5, y + 0.613, z - 0.382],
                [w + 0.015 - tuck, 0.035, 0.32],
                cloth.shade(0.65),
            );
            for a in [z - 0.49, z - 0.28] {
                self.block([0., y + 0.635, a], [w - 0.012, 0.008, 0.014], pale);
            }
            for a in if w > 1.16 { &[-0.25, 0.25][..] } else { &[0.] } {
                self.pad(
                    [w * a, y + 0.607, -z + 0.313],
                    [w * if w > 1.16 { 0.422 } else { 0.764 }, 0.162, 0.366],
                    pale,
                )
                .pitch(0.086);
            }
        }
        if bunk {
            for side in [-1., 1.] {
                self.block(
                    [side * (x - 0.04), 1.826, -0.18],
                    [0.05, 0.068, d - 0.32],
                    timber,
                );
            }
            for side in [-1., 1.] {
                self.block([side * 0.198, 0.88, z], [0.044, 1.76, 0.044], trim);
            }
            for step in 0..6 {
                self.block(
                    [0., 0.195 + step as f32 * 0.286, z],
                    [0.399, 0.038, 0.051],
                    trim,
                );
            }
        }
        if k.f == Form::Daybed {
            self.transform(old, Vec3::ZERO, yaw(-QUARTER), Vec3::ZERO);
        }
    }

    pub(super) fn table(&mut self, k: Kit) {
        let Kit {
            w,
            d,
            body,
            trim,
            timber,
            f,
            s,
            classic,
            ..
        } = k;
        let x = w * 0.5;
        let z = d * 0.5;
        let h = f.surface().unwrap_or(0.564);
        let top = if classic { timber } else { body.kind(1) };
        let pedestal = f == Form::RoundTable || s == Style::Arc;
        if pedestal {
            self.tube([0., 0.038, 0.], [w * 0.48, 0.063, d * 0.48], trim);
            self.part(
                Solid::Taper,
                [0., h * 0.5, 0.],
                [w * 0.165, h - 0.084, d * 0.165],
                trim,
            )
            .pitch(PI);
            self.tube([0., h - 0.042, 0.], [w, 0.084, d], top);
            if classic {
                self.ring([0., h + 0.001, 0.], [w * 0.91, 0.009, d * 0.91], BRASS);
            }
        } else {
            self.legs(
                x - 0.077,
                z - 0.076,
                h - 0.051,
                if k.loft { 0.041 } else { 0.065 },
                0.027,
                trim,
            );
            self.round([0., h - 0.035, 0.], [w, 0.07, d], top);
            if matches!(f, Form::SideTable | Form::Console | Form::CoffeeTable) {
                self.block([0., 0.143, 0.], [w - 0.142, 0.047, d - 0.074], timber);
            }
            if matches!(f, Form::SideTable | Form::Console | Form::Desk) {
                let n = if w > 1. { 3 } else { 1 };
                for j in 0..n {
                    let at = (w - 0.16) * ((j as f32 + 0.5) / n as f32 - 0.5);
                    self.round(
                        [at, h - 0.153, 0.],
                        [(w - 0.161) / n as f32 - 0.013, 0.158, d - 0.15],
                        body.kind(1),
                    );
                    self.buttons([at, h - 0.15, z - 0.067], 1, 0.055, BRASS);
                }
            }
        }
        if f == Form::Drawing {
            self.block([0., h + 0.003, 0.09], [0.38, 0.005, 0.27], WHITE);
            for j in 0..4 {
                self.rod(
                    [-0.195, h + 0.01, -0.14 + j as f32 * 0.026],
                    [0.033, h + 0.01, -0.14 + j as f32 * 0.026],
                    0.016,
                    finish([20, 25, 15, 9][j]),
                );
            }
        }
    }
    pub(super) fn book_row(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, seed: usize) {
        let count = (w / 0.07) as usize;
        let width = w / count.max(1) as f32;
        for j in 0..count {
            let at = x + (j as f32 + 0.5) * width;
            let k = j + seed;
            let height = h * (0.71 + 0.037 * ((k * k + 3 * k + 7) % 8) as f32);
            let c = finish([6, 2, 0, 15, 16, 21, 18, 3, 5, 11, 17, 10, 4][(k * 7) % 13]);
            self.block([at, y + height * 0.5, z], [width - 0.005, height, 0.184], c);
            self.block(
                [at, y + height * 0.75, z + 0.093],
                [width - 0.012, 0.008, 0.004],
                WHITE.shade(0.82),
            );
        }
    }
    pub(super) fn storage(&mut self, k: Kit) {
        use Form::*;
        let Kit {
            w,
            d,
            body,
            timber,
            trim,
            f,
            classic,
            ..
        } = k;
        let (x, z) = (w * 0.5, d * 0.5);
        if f == CoatStand {
            if k.loft {
                for v in [-1., 1.] {
                    self.block([v * (x - 0.043), 0.85, 0.], [0.04, 1.70, 0.04], trim);
                    self.block([v * (x - 0.043), 0.02, 0.], [0.041, 0.04, d], trim);
                }
                self.block([0., 1.69, 0.], [w, 0.041, 0.048], trim);
                for i in 0..6 {
                    self.pad(
                        [-0.28 + i as f32 * 0.11, 1.17, 0.],
                        [0.082, 0.912, 0.385],
                        finish(2 + 3 * i).kind(2),
                    );
                }
            } else {
                self.tube([0., 0.026, 0.], [w, 0.052, w], trim);
                self.tube([0., 0.861, 0.], [0.042, 1.692, 0.042], timber);
                for j in 0..6 {
                    let theta = j as f32 * TAU / 6.;
                    self.rod(
                        [0., 1.404, 0.],
                        [0.174 * theta.sin(), 1.618, 0.174 * theta.cos()],
                        0.033,
                        timber,
                    );
                }
                self.pad([0.071, 1.176, 0.02], [0.143, 0.724, 0.267], body.kind(2));
            }
            return;
        }
        if f == Basket {
            self.part(Solid::Taper, [0., 0.222, 0.], [w, 0.44, d], body.kind(16));
            self.tube([0., 0.464, 0.], [w, 0.054, d], timber);
            self.ring([0., 0.512, 0.], [0.121, 0.018, 0.101], trim)
                .pitch(QUARTER);
            return;
        }
        if f == Screen {
            for j in -1..=1 {
                let a = j as f32;
                self.block(
                    [a * w * 0.3, 0.831, a.abs() * 0.105],
                    [w * 0.32, 1.66, 0.046],
                    timber,
                )
                .turn(a * 0.45);
                self.block(
                    [a * w * 0.3, 0.831, a.abs() * 0.105 + 0.003],
                    [w * 0.29, 1.56, 0.048],
                    body.kind(16),
                )
                .turn(a * 0.45);
            }
            return;
        }
        let height = match f {
            Dresser => 0.91,
            Chest => 0.44,
            Vanity => 0.754,
            Bookshelf if k.s == Style::Studio => 1.086,
            Shelf => 1.47,
            _ => 1.978,
        };
        let paint = body.kind(1);
        self.legs(x - 0.061, z - 0.06, 0.114, 0.052, 0.015, trim);
        self.round([0., height - 0.029, 0.], [w, 0.058, d], timber);
        self.block(
            [0., height * 0.5, -z + 0.033],
            [w - 0.042, height - 0.111, 0.046],
            timber.shade(0.75),
        );
        self.block([0., 0.114, 0.], [w - 0.041, 0.083, d - 0.039], timber);
        for a in [-1., 1.] {
            self.round(
                [a * (x - 0.047), height * 0.5, 0.],
                [0.052, height - 0.095, d - 0.036],
                paint,
            );
        }
        match f {
            Bookshelf | Shelf | Cabinet => {
                let count = if height > 1.7 {
                    5
                } else if height > 1.2 {
                    4
                } else {
                    3
                };
                let pitch = (height - 0.164) / count as f32;
                for j in 0..count {
                    let y = 0.144 + j as f32 * pitch;
                    self.block([0., y, 0.], [w - 0.12, 0.032, d - 0.048], timber);
                    if f == Bookshelf {
                        self.book_row(
                            -x + 0.08,
                            y + 0.017,
                            z - 0.172,
                            (w - 0.16) * if j % 2 == 0 { 0.88 } else { 0.61 },
                            pitch - 0.035,
                            j * 5,
                        );
                    } else {
                        for a in [-1., 1.] {
                            if f == Cabinet {
                                self.tube(
                                    [a * w * 0.22, y + 0.135, 0.],
                                    [0.13, 0.24, 0.13],
                                    if j % 2 == 0 { GLASS } else { CHINA },
                                );
                                self.tube(
                                    [a * w * 0.22, y + 0.266, 0.],
                                    [0.081, 0.042, 0.081],
                                    BRASS,
                                );
                            } else {
                                self.round(
                                    [a * w * 0.21, y + 0.134, 0.],
                                    [w * 0.391, 0.23, d - 0.127],
                                    body.shade(0.95 - j as f32 * 0.08),
                                );
                                self.block(
                                    [a * w * 0.21, y + 0.158, z - 0.06],
                                    [0.116, 0.037, 0.015],
                                    DARK,
                                );
                            }
                        }
                    }
                }
            }
            Wardrobe => {
                let n = if w > 1.6 { 3 } else { 2 };
                let cw = (w - 0.14) / n as f32;
                for j in 0..n {
                    let at = (w - 0.14) * ((j as f32 + 0.5) / n as f32 - 0.5);
                    self.round([at, 1.026, z - 0.04], [cw - 0.012, 1.759, 0.051], paint);
                    self.block(
                        [at, 1.047, z - 0.011],
                        [cw - 0.085, 1.621, 0.016],
                        if k.loft && j == 0 {
                            GLASS
                        } else {
                            paint.shade(0.91)
                        },
                    );
                    let handle = at + if j == 0 { 0.36 * cw } else { -0.36 * cw };
                    self.block(
                        [handle, 1., z + 0.011],
                        [0.024, 0.185, 0.023],
                        if classic { BRASS } else { CHROME },
                    );
                }
            }
            _ => {
                let count = if f == Dresser { 3 } else { 1 };
                let span = (height - 0.21) / count as f32;
                for j in 0..count {
                    let y = 0.143 + (j as f32 + 0.5) * span;
                    self.round([0., y, 0.], [w - 0.154, span - 0.011, d - 0.038], paint);
                    for a in [-1., 1.] {
                        self.round(
                            [a * w * 0.231, y, z - 0.006],
                            [w * 0.129, 0.022, 0.03],
                            if k.loft { DARK } else { BRASS },
                        );
                    }
                }
                if f == Vanity {
                    self.tube([0., 1.177, -z + 0.04], [0.747, 0.035, 0.747], BRASS)
                        .pitch(QUARTER);
                    self.tube([0., 1.177, -z + 0.06], [0.691, 0.017, 0.691], GLASS)
                        .pitch(QUARTER);
                    self.tube([0.26, 0.846, 0.055], [0.116, 0.178, 0.116], body);
                }
            }
        }
    }
}
