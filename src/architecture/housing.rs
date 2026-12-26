use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HouseForm {
    Dormers,
    Carport,
    FrontGable,
    CrossGable,
    Modern,
    Gambrel,
    Bungalow,
}

const HOUSES: [HouseForm; 7] = [
    HouseForm::Dormers,
    HouseForm::Carport,
    HouseForm::FrontGable,
    HouseForm::CrossGable,
    HouseForm::Modern,
    HouseForm::Gambrel,
    HouseForm::Bungalow,
];

// Number the forms along the street. The stable lot seed varies the materials,
// roof pitch, drive side and planting independently of this sequence.
impl Kit<'_> {
    fn residential_form(&self) -> usize {
        let (number, side) = self.parcel.frontage();
        (number * 3 + side * 2) % HOUSES.len()
    }

    pub(super) fn house(&mut self, p: Plan, lot: &Lot) {
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32;
        let edge = self.parcel.size * 0.5;
        let form = HOUSES[self.residential_form()];
        let side = if self.r(12) < 0.5 { 1. } else { -1. };
        let drive = side * (edge.x - 3.21);
        // Reserve the garage roof and both soffits even on the narrowest site.
        let offset = (1.1 + self.r(13) * 1.7)
            .max(0.5 * w + 3.62 - drive.abs())
            .min(edge.x - 0.5 * w - 1.1);
        let x = -side * offset;
        let setback = (6.4 + 4.4 * self.r(14)).min(2. * edge.y - d - 3.1);
        let front = -edge.y + setback;
        let base = vec3(x, 0., front + d * 0.5);
        let lawn = color(0x728847).lerp(color(0x9aa463), self.r(15));
        let brick = self.r(86) < 0.45;
        let modern = form == HouseForm::Modern;
        let wing = matches!(form, HouseForm::CrossGable | HouseForm::Bungalow);
        self.pad(lawn, LAWN);
        // The trim fades at block range. The wall itself must still meet
        // both the foundation pad and the roof in the regional view.
        self.block(base, vec3(w + 0.32, 0.38, d + 0.32), STONE, PLASTER, BLOCK);
        self.block(
            base,
            vec3(w, h + 0.55, d),
            p.wall,
            if brick { BRICK } else { SIDING },
            FAR,
        );
        let eave = base + Vec3::Y * (h + 0.33);
        self.block(eave, vec3(w + 0.88, 0.23, d + 0.91), WHITE, PLASTER, BLOCK);
        if modern {
            self.flat_roof(eave + Vec3::Y * 0.22, w + 0.5, d + 0.4);
            let studio = eave + vec3(-side * w * 0.14, 0.5, d * 0.09);
            self.block(
                studio,
                vec3(w * 0.58, 1.58, d * 0.54),
                p.accent,
                SHED,
                DISTRICT,
            );
            self.block(
                studio + Vec3::Y * 1.56,
                vec3(w * 0.65, 0.24, d * 0.61),
                CHARCOAL,
                METAL,
                DISTRICT,
            );
            self.block(
                eave + vec3(0., 0.55, -0.47 * d),
                vec3(w * 0.93, 0.88, 0.14),
                DARK_GLASS,
                GLASS,
                STREET,
            );
        } else {
            self.house_roof(p, eave, form, side);
        }
        if wing {
            let at = vec3(x - side * w * 0.267, 0., front + 0.52);
            let span = w * 0.43;
            self.block(at, vec3(span + 0.19, 0.39, 4.32), STONE, PLASTER, BLOCK);
            self.block(
                at,
                vec3(span, h + 0.51, 4.18),
                p.wall * 0.94,
                SIDING,
                DISTRICT,
            );
            let rim = at + Vec3::Y * (h + 0.33);
            self.block(rim, vec3(span + 0.55, 0.2, 4.84), WHITE, PLASTER, BLOCK);
            let peak = 0.31 * span;
            self.front_gable(
                rim + Vec3::Y * 0.18,
                vec3(span + 0.64, peak, 4.91),
                p.tile,
                SHINGLE,
                DISTRICT,
            );
            // A light gable end under the verge and a louvred attic vent.
            self.front_gable(
                rim + vec3(0., 0.17, -2.47),
                vec3(span + 0.11, peak * 0.88, 0.09),
                p.wall,
                PLASTER,
                STREET,
            );
            self.attic_vent(rim + vec3(0., 0.36, -2.53), span * 0.21, peak * 0.30);
        }
        for sign in [-1., 1.] {
            let corner = vec3(x + sign * (w * 0.5 - 0.06), 0.25, front - 0.056);
            self.block(corner, vec3(0.17, h + 0.08, 0.14), WHITE, PLASTER, CLOSE);
            self.block(
                corner + vec3(sign * 0.13, 0., -0.075),
                vec3(0.115, h + 0.23, 0.115),
                STEEL,
                METAL,
                CLOSE,
            );
        }

        // Cover one complete ground-floor window with the entry surround.
        // Use the same bay pitch as the brick and siding facades.
        let t = self.r(301);
        let pitch = if brick && t < 0.48 {
            2.59
        } else {
            2.9 + t * 0.78
        };
        let bays = (w / pitch).round().max(2.);
        let bay = w / bays;
        let door = x + side * ((bays * 0.5).ceil() + 0.5 - bays * 0.5) * bay;
        let entry = vec3(door, 0., front);
        self.porch(entry, p, x, bay, side, form);
        self.apron(door, 1.42, 0.06);
        self.block(
            vec3(door, 0.01, (front - edge.y) * 0.5),
            vec3(1.42, 0.05, setback),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        let post = vec3(door + side * 1.35, 0., -edge.y + 0.84);
        self.block(post, vec3(0.12, 0.95, 0.12), STEEL, METAL, CLOSE);
        self.block(
            post + Vec3::Y * 0.94,
            vec3(0.38, 0.27, 0.57),
            p.accent,
            METAL,
            CLOSE,
        );
        self.block(
            post + vec3(0., 1.11, -0.3),
            vec3(0.29, 0.045, 0.036),
            CHARCOAL,
            PLASTER,
            CLOSE,
        );

        let garage = self.r(23) > 0.2 || lot.wealth >= 2;
        let garage_front = if garage {
            (front + 0.65 + self.r(37) * 5.).min(edge.y - 9.5)
        } else {
            -edge.y + 6.3 + self.r(37) * 1.4
        };
        let lane = garage_front + edge.y;
        self.apron(drive, 3.85, 0.055);
        self.block(
            vec3(drive, 0.005, -edge.y + lane * 0.5),
            vec3(3.85, 0.05, lane),
            STEEL,
            PAVEMENT,
            BLOCK,
        );
        if garage {
            let garage = vec3(drive, 0., garage_front + 3.36);
            if form == HouseForm::Carport || (modern && self.r(20) > 0.38) {
                // Open carport with a storage wall across the back.
                self.block(garage, vec3(4.62, 0.055, 6.72), STEEL, PAVEMENT, BLOCK);
                self.block(
                    garage + Vec3::Z * 3.,
                    vec3(4.63, 3., 0.37),
                    p.wall,
                    TIMBER,
                    DISTRICT,
                );
                for dx in [-2.13, 2.13] {
                    self.block(
                        garage + vec3(dx, 0., -3.),
                        vec3(0.21, 3., 0.21),
                        CHARCOAL,
                        METAL,
                        BLOCK,
                    );
                }
                self.block(
                    garage + Vec3::Y * 2.97,
                    vec3(5.11, 0.31, 7.1),
                    p.tile,
                    SEAM,
                    DISTRICT,
                );
            } else {
                self.block(garage, vec3(4.88, 3.1, 6.72), p.wall, SIDING, DISTRICT);
                self.block(
                    garage + vec3(0., 0.055, -3.40),
                    vec3(3.79, 2.58, 0.13),
                    STONE,
                    ROLLER,
                    STREET,
                );
                let eave = garage + Vec3::Y * 3.1;
                if modern {
                    self.block(eave, vec3(5.35, 0.33, 7.27), CHARCOAL, SEAM, DISTRICT);
                } else if matches!(form, HouseForm::Dormers | HouseForm::Gambrel) {
                    self.piece(
                        Shape::Hip,
                        eave,
                        vec3(5.35, 1.38, 7.27),
                        p.tile,
                        SHINGLE,
                        DISTRICT,
                    );
                } else {
                    self.front_gable(eave, vec3(5.35, 1.21, 7.27), p.tile, SHINGLE, DISTRICT);
                }
                self.block(
                    garage + vec3(0., 2.91, -3.58),
                    vec3(5.05, 0.19, 0.34),
                    WHITE,
                    PLASTER,
                    STREET,
                );
            }
        }
        if self.r(28) > 0.28 {
            self.car(
                vec3(drive, 0.055, -edge.y + 3.05 + (lane - 6.1) * self.r(29)),
                163,
            );
        }

        let hedge = lot.wealth > 1 && self.r(43) > 0.19;
        let fence = if hedge {
            color(0x536934)
        } else {
            color(0xa48c70)
        };
        let material = if hedge { HEDGE } else { TIMBER };
        let length = edge.y * (1.17 + 0.68 * self.r(42));
        self.block(
            vec3(-side * (edge.x - 0.4), 0., edge.y - 0.39 - 0.5 * length),
            vec3(if hedge { 0.53 } else { 0.15 }, 1.21, length),
            fence,
            material,
            STREET,
        );
        self.block(
            vec3(0., 0., edge.y - 0.4),
            vec3(edge.x * 2. - 0.8, 1.12, if hedge { 0.43 } else { 0.15 }),
            fence,
            material,
            STREET,
        );
        let clear = setback - if wing { 2. } else { 0.6 };
        self.tree(
            -side * (edge.x - 3.1),
            -edge.y + clear * 0.48,
            (5.4 + self.r(32) * 3.2).min(clear * 1.08),
            33,
        );
        if self.r(31) > 0.32 {
            // Use the far corner opposite the driveway when the garage is deep.
            let rear = edge.y - front - d;
            let back_x = if rear > 5.6 {
                x - side * w * 0.18
            } else {
                side * (edge.x - 2.96)
            };
            let space = if rear > 5.6 {
                rear
            } else {
                edge.y - garage_front - 6.72
            };
            if space > 4.3 {
                self.tree(
                    back_x,
                    edge.y - space * 0.5,
                    (6.4 + self.r(35) * 5.).min(space * 1.1),
                    36,
                );
            }
        }

        let bed = vec3(
            x - side * w * 0.30,
            0.,
            front - if wing { 2.30 } else { 0.91 },
        );
        self.block(
            bed,
            vec3(w * 0.35, 0.085, 1.32),
            color(0x69503b),
            LAWN,
            STREET,
        );
        for i in 0..3 {
            let q = bed
                + vec3(
                    (i as f32 - 1.) * w * 0.108,
                    0.07,
                    0.25 * self.r(83 + i) - 0.12,
                );
            self.piece(
                Shape::Scrub,
                q,
                vec3(w * 0.13, 0.59 + 0.47 * self.r(80 + i), 1.22),
                color(0x416123).lerp(color(0x8c9841), self.r(55 + i)),
                1.8,
                CLOSE,
            );
        }
        if self.r(40) < 0.62 {
            // A small paved terrace opens onto the back lawn.
            let patio = vec3(x, 0., front + d + 1.24);
            self.block(patio, vec3(0.59 * w, 0.17, 2.63), STONE, PAVEMENT, STREET);
            self.block(
                patio + vec3(0., 0.14, -1.42),
                vec3(2.34, 2.62, 0.43),
                DARK_GLASS,
                GLASS,
                STREET,
            );
        }
    }

    fn house_roof(&mut self, p: Plan, eave: Vec3, form: HouseForm, side: f32) {
        let (w, d) = (p.width, p.depth);
        let at = eave + Vec3::Y * 0.22;
        let size = vec3(w + 0.95, 2.04 + self.r(16) * 1.91, d + 1.);
        let ridge = match form {
            HouseForm::Dormers | HouseForm::FrontGable => Shape::Gable,
            HouseForm::Gambrel => Shape::Gambrel,
            HouseForm::Bungalow => Shape::Hip,
            _ => p.roof,
        };
        if form == HouseForm::FrontGable {
            self.front_gable(at, size, p.tile, SHINGLE, FAR);
            self.front_gable(
                at - Vec3::Z * (size.z * 0.5 + 0.014),
                vec3(w, size.y * 0.9, 0.08),
                p.wall,
                PLASTER,
                STREET,
            );
            self.attic_vent(at + vec3(0., 0.48, -size.z * 0.5 - 0.066), 1.36, 0.68);
        } else {
            self.piece(ridge, at, size, p.tile, SHINGLE, FAR);
            if matches!(form, HouseForm::Dormers | HouseForm::Gambrel) {
                // Seat each dormer well below the roof skin. Its face starts
                // above the roof plane at the eave end of the opening.
                let pitch = if ridge == Shape::Gambrel {
                    0.68 / 0.16
                } else {
                    2.
                };
                let height = (0.5 - 0.268 - 1.35 / size.z) * pitch * size.y + 1.46;
                for sign in [-1., 1.] {
                    let q = at + vec3(sign * w * 0.245, 0., -0.268 * size.z);
                    self.block(q, vec3(1.89, height, 2.7), p.wall, PLASTER, BLOCK);
                    self.front_gable(
                        q + Vec3::Y * (height - 0.02),
                        vec3(2.27, 0.72, 3.02),
                        p.tile,
                        SHINGLE,
                        BLOCK,
                    );
                    self.block(
                        q + vec3(0., height - 1.27, -1.35),
                        vec3(1.12, 1.06, 0.09),
                        DARK_GLASS,
                        GLASS,
                        STREET,
                    );
                    self.block(
                        q + vec3(0., height - 1.3, -1.41),
                        vec3(1.4, 0.09, 0.22),
                        WHITE,
                        PLASTER,
                        CLOSE,
                    );
                }
            }
        }
        if self.r(22) > 0.2 {
            let chimney = at + vec3(side * w * 0.28, -0.07, 0.19 * d);
            let height = size.y
                * if form == HouseForm::FrontGable {
                    0.53
                } else {
                    0.84
                }
                + 0.61;
            self.block(chimney, vec3(0.85, height, 0.82), COPPER, PLASTER, BLOCK);
            self.block(
                chimney + Vec3::Y * (height - 0.04),
                vec3(1.02, 0.22, 1.01),
                STONE,
                PLASTER,
                STREET,
            );
        }
    }

    fn attic_vent(&mut self, at: Vec3, width: f32, height: f32) {
        self.block(at, vec3(width, height, 0.08), CHARCOAL, PLASTER, STREET);
        for fraction in [0.23, 0.54, 0.85] {
            self.block(
                at + vec3(0., height * fraction, -0.05),
                vec3(width + 0.06, 0.055, 0.105),
                STONE,
                METAL,
                CLOSE,
            );
        }
    }

    fn porch(&mut self, entry: Vec3, p: Plan, x: f32, bay: f32, side: f32, form: HouseForm) {
        let timber = matches!(form, HouseForm::Gambrel | HouseForm::Bungalow);
        let wide = timber || form == HouseForm::FrontGable;
        let post = if timber { color(0x82604a) } else { WHITE };
        let width = if wide { p.width * 0.47 } else { 3.52 };
        let surround = (bay * 0.74).max(1.84);
        self.block(
            entry + vec3(0., 0.34, -0.11),
            vec3(surround, 2.58, 0.34),
            WHITE,
            PLASTER,
            STREET,
        );
        self.block(
            entry + vec3(0., 0.37, -0.30),
            vec3(1.16, 2.32, 0.15),
            p.accent,
            DOOR,
            STREET,
        );
        let center = ((entry.x - x) * side).clamp(0.5 * width, (p.width - width) * 0.5);
        let deck = vec3(x + side * center, 0., entry.z - 1.06);
        self.block(deck, vec3(width, 0.38, 2.19), STONE, PLASTER, STREET);
        let cap = deck + Vec3::Y * 2.91;
        self.block(cap, vec3(width + 0.24, 0.21, 2.4), post, PLASTER, BLOCK);
        if wide {
            self.front_gable(
                cap + Vec3::Y * 0.19,
                vec3(width + 0.48, 0.94, 2.61),
                p.tile,
                SHINGLE,
                BLOCK,
            );
        }
        for sign in [-1., 1.] {
            let q = deck + vec3(sign * (0.5 * width - 0.27), 0.36, -0.83);
            self.block(q, vec3(0.21, 2.58, 0.21), post, PLASTER, STREET);
            if wide {
                self.block(q, vec3(0.42, 0.84, 0.42), p.wall * 0.79, PLASTER, STREET);
                self.block(
                    q + Vec3::Y * 0.8,
                    vec3(0.49, 0.14, 0.49),
                    WHITE,
                    PLASTER,
                    CLOSE,
                );
            }
            self.block(
                entry + vec3(sign * 0.74, 0.68, -0.303),
                vec3(0.18, 1.95, 0.065),
                DARK_GLASS,
                GLASS,
                CLOSE,
            );
        }
        for j in 0..2 {
            self.block(
                entry + vec3(0., 0., -2.29 - 0.28 * j as f32),
                vec3(2.32, 0.27 - 0.124 * j as f32, 0.33),
                STONE,
                PAVEMENT,
                STREET,
            );
        }
        self.block(
            entry + vec3(0., 2.81, -1.29),
            vec3(0.34, 0.12, 0.34),
            color(0xe5c58a),
            LIGHT,
            CLOSE,
        );
        if wide && width > 5.1 {
            let end = if side * (deck.x - entry.x) > 0. {
                side
            } else {
                -side
            };
            let seat = deck + vec3(end * (width * 0.5 - 0.69), 0.38, 0.11);
            let pillar = deck.x + end * (width * 0.5 - 0.27);
            let opening = entry.x + end * 1.22;
            let railing = vec3((pillar + opening) * 0.5, 0.37, deck.z - 0.83);
            let span = (pillar - opening).abs();
            self.block(railing, vec3(span, 0.66, 0.14), post, TIMBER, CLOSE);
            self.block(
                railing + Vec3::Y * 0.64,
                vec3(span + 0.09, 0.094, 0.23),
                WHITE,
                PLASTER,
                CLOSE,
            );
            self.block(seat, vec3(0.53, 0.42, 1.32), p.accent, TIMBER, CLOSE);
            self.block(
                seat + vec3(end * 0.23, 0.4, 0.),
                vec3(0.1, 0.44, 1.32),
                p.accent,
                TIMBER,
                CLOSE,
            );
        }
    }

    pub(super) fn urban(&mut self, p: Plan, lot: &Lot) {
        let commerce = lot.zone == Zone::Commerce;
        let high = lot.stage == 3;
        let width = p.width;
        let depth = p.depth;
        let floors = p.floors as f32;
        let h = floors * p.floor_height;
        let edge = self.parcel.size * 0.5;
        let form = if commerce {
            lot.variant()
        } else {
            self.residential_form()
        };
        let yard = 2. * edge.y - depth;
        let setback = if commerce && floors < 4. {
            yard - 1.6
        } else if !commerce && !high {
            // On shallow plots left by an avenue upgrade, keep the canopy
            // behind the sidewalk and leave space for a rear service path.
            (yard * (0.37 + self.r(4) * 0.39)).clamp(3., yard - 1.2)
        } else {
            (yard * 0.5 + (self.r(4) - 0.5) * 2.8).max(2.5)
        };
        let front = setback - edge.y;
        let z = front + depth * 0.5;
        let podium = if high {
            2. + (self.r(5) * 3.).floor()
        } else {
            1.
        };
        let start = podium * p.floor_height;
        let mut top = vec3(0., start, z);
        let mut w = width;
        let mut d = depth;
        let curtain = commerce && (self.r(6) > 0.29 || lot.wealth == 3);
        let wall = if curtain {
            p.wall.lerp(color(0x658496), 0.42)
        } else {
            p.wall
        };
        let style = if commerce {
            if curtain { CURTAIN } else { OFFICE }
        } else if self.r(77) < 0.29 {
            BRICK
        } else {
            APARTMENT
        };
        self.pad(
            if commerce {
                color(0xa2a09b)
            } else {
                color(0xb3aea0)
            },
            PAVEMENT,
        );
        let bottom = vec3(0., 0., z);
        self.block(
            bottom,
            vec3(width, start, depth),
            if commerce {
                p.wall * 0.86
            } else {
                p.wall.lerp(COPPER, 0.35)
            },
            if commerce { SHOP } else { BRICK },
            FAR,
        );
        self.block(
            top - Vec3::Y * 0.25,
            vec3(width + 0.62, 0.38, depth + 0.62),
            if commerce { p.accent } else { STONE },
            PLASTER,
            DISTRICT,
        );
        let rounded = commerce && floors > 4. && self.r(401) < 0.21;
        let ridge = high && self.r(403) > 0.84;
        let stepped = high && !rounded && (form == 1 || form == 6);
        let split = floors > 4. && !rounded && (form == 3 || form == 5);
        let corner = !rounded && form == 4 && (!commerce || floors >= 6.);
        let paired = !commerce && !high && matches!(form, 0 | 1);
        if paired {
            self.walk_up(p, top, style, form == 0);
        } else if corner {
            self.corner_block(p, top, wall, style, commerce);
        } else if stepped {
            self.terraces(p, top, wall, style);
        } else if split {
            self.wings(p, top, wall, style);
        } else if rounded {
            self.piece(Shape::Tube, top, vec3(w, h - start, d), wall, 3.9, FAR);
            let crown = if self.r(318) < 0.5 { p.accent } else { STEEL };
            let levels = if high && self.r(319) < 0.52 { 3 } else { 1 };
            for i in 1..=levels {
                let fraction = 1. - 0.18 * i as f32;
                let base = vec3(0., h + (i - 1) as f32 * 1.82, z);
                self.piece(
                    Shape::Tube,
                    base,
                    vec3(w * fraction, 1.94, d * fraction),
                    if i == 1 { CHARCOAL } else { crown },
                    METAL,
                    FAR,
                );
                self.piece(
                    Shape::Tube,
                    base + Vec3::Y * 1.72,
                    vec3(w * fraction + 0.34, 0.31, d * fraction + 0.34),
                    STONE,
                    METAL,
                    DISTRICT,
                );
            }
            self.piece(
                Shape::Tube,
                vec3(0., h - 0.31, z),
                vec3(w + 0.32, 0.63, d + 0.32),
                STEEL,
                METAL,
                FAR,
            );
            self.block(
                vec3(w * 0.34, start, z + 0.13 * d),
                vec3(w * 0.29, h - start + 3.2, d * 0.50),
                p.wall,
                OFFICE,
                FAR,
            );
        } else if floors > podium {
            let setback = if self.r(19) > 0.38 {
                0.84 + 0.13 * self.r(22)
            } else {
                1.
            };
            w = width * setback;
            d = depth * setback;
            top.x = (width - w) * 0.38;
            top.z += (depth - d) * 0.32;
            let upper = if high && self.r(24) > 0.30 {
                ((floors - podium) * 0.26).floor() * p.floor_height
            } else if !high && !commerce && floors >= 4. && form == 6 {
                p.floor_height
            } else {
                0.
            };
            let podium_face = top + vec3(0., 0., -d * 0.5);
            self.block(top, vec3(w, h - start - upper, d), wall, style, FAR);
            if upper > 0. {
                self.block(
                    vec3(top.x, h - upper - 0.21, top.z),
                    vec3(w + 0.42, 0.38, d + 0.42),
                    STEEL,
                    METAL,
                    DISTRICT,
                );
                top.x -= w * 0.085;
                top.z += d * 0.07;
                w *= 0.78;
                d *= 0.81;
                self.block(
                    vec3(top.x, h - upper, top.z),
                    vec3(w, upper, d),
                    wall * 1.05,
                    style,
                    FAR,
                );
            }
            // Vertical risers, balcony stacks, and an offset stair core.
            let band = if commerce { STEEL } else { p.wall * 0.68 };
            let shaft_x = if self.r(27) < 0.5 { -1. } else { 1. };
            self.block(
                vec3(shaft_x * width * 0.43, 0., z + depth * 0.14),
                vec3(width * 0.18, h * 0.83, depth * 0.41),
                band,
                if commerce { CURTAIN } else { BRICK },
                DISTRICT,
            );
            for side in [-1., 1.] {
                self.block(
                    vec3(side * (w * 0.5 - 0.34) + top.x, start, top.z - d * 0.5),
                    vec3(0.42, h - start, 0.36),
                    band,
                    METAL,
                    BLOCK,
                );
            }
            if commerce && self.r(405) > 0.43 {
                let spacing = if high { 3 } else { 2 };
                for level in ((podium as usize + 1)..floors as usize).step_by(spacing) {
                    let altitude = p.floor_height * level as f32;
                    if altitude >= h - upper {
                        break;
                    }
                    self.block(
                        vec3(
                            (width - width * setback) * 0.38,
                            altitude,
                            z + (depth - depth * setback) * 0.32,
                        ),
                        vec3(width * setback + 0.65, 0.30, depth * setback + 0.65),
                        if lot.wealth > 1 { STONE } else { p.accent },
                        METAL,
                        BLOCK,
                    );
                }
            }
            if !commerce {
                for row in 1..((h - upper - start) / p.floor_height) as usize {
                    let x = if row % 2 == 0 && self.r(67) > 0.5 {
                        -1.
                    } else {
                        1.
                    };
                    // Balconies follow the actual lower facade, including its
                    // offset from the podium, even if the penthouse steps back.
                    let anchor =
                        podium_face + vec3(x * width * 0.18, row as f32 * p.floor_height, -0.46);
                    self.block(
                        anchor,
                        vec3(width * 0.43, 0.19, 1.49),
                        STONE,
                        PLASTER,
                        STREET,
                    );
                    self.block(
                        anchor + vec3(0., 0.19, -0.65),
                        vec3(width * 0.43, 0.94, 0.13),
                        DARK_GLASS,
                        GLASS,
                        STREET,
                    );
                    for edge in [-1., 1.] {
                        self.block(
                            anchor + vec3(edge * (width * 0.215 - 0.06), 0.19, -0.04),
                            vec3(0.13, 0.94, 1.23),
                            if self.r(77) < 0.35 { STONE } else { DARK_GLASS },
                            if self.r(77) < 0.35 { PLASTER } else { GLASS },
                            CLOSE,
                        );
                    }
                }
            }
        }
        let complete = rounded || split || stepped || corner || paired;
        if !complete && ((floors < 7. && self.r(91) > 0.62) || ridge) {
            self.piece(
                Shape::Hip,
                vec3(top.x, h, top.z),
                vec3(w + 0.73, if high { 10.3 } else { 3.2 }, d + 0.72),
                p.tile,
                if high { SEAM } else { SHINGLE },
                FAR,
            );
        } else if !complete && high {
            self.flat_roof(vec3(top.x, h, top.z), w, d);
            let height = 2.3 + self.r(104) * 5.;
            let mechanical = vec3(top.x, h, top.z - d * 0.15);
            self.block(
                mechanical,
                vec3(w * 0.48, height, d * 0.38),
                wall * 0.77,
                SHED,
                FAR,
            );
            self.block(
                mechanical + Vec3::Y * (height - 0.11),
                vec3(w * 0.48 + 0.46, 0.25, d * 0.38 + 0.46),
                p.tile,
                METAL,
                DISTRICT,
            );
            if self.r(109) > 0.36 {
                self.block(
                    vec3(top.x, h + height, top.z - d * 0.15),
                    vec3(0.31, 9., 0.31),
                    STEEL,
                    METAL,
                    DISTRICT,
                );
                self.tube(
                    vec3(top.x, h + height + 9., top.z - d * 0.15),
                    0.45,
                    0.35,
                    color(0xf34d32),
                    LIGHT,
                    BLOCK,
                );
            }
        } else if !complete {
            self.rooftop(top.x, h, top.z, w, d);
        }
        if floors <= 4. && commerce {
            self.storefront(p, bottom, lot.variant());
        }
        // Reserve enough room behind parked vehicles for the whole outdoor
        // seating area, including the planters on short shopfronts.
        let parking = setback > if commerce && floors <= 4. { 7.45 } else { 5.85 };
        if commerce {
            let sign = vec3(0., 3.21, front - 1.72);
            let (address, side) = self.parcel.frontage();
            let label = if high {
                [3, 14, 30, 31][side * 2 + address % 2]
            } else {
                [6, 5, 0, 1, 4, 7, 2, 3, 11, 9, 13, 8, 15, 10, 14, 12][side * 8 + address % 8]
            };
            self.sign(sign, vec3(width * 0.54, 0.85, 0.28), p.accent, label);
            if floors <= 4. && front + edge.y > 4.0 {
                self.shop_details(p, front, label);
            }
            if parking {
                for j in [-1., 1.] {
                    for offset in [-1.29, 1.29] {
                        self.block(
                            vec3(j * width * 0.29 + offset, 0.02, -edge.y + 2.8),
                            vec3(0.12, 0.015, 4.6),
                            WHITE,
                            PLASTER,
                            CLOSE,
                        );
                    }
                }
            }
        }
        self.block(
            vec3(0., 0., front - 0.18),
            vec3(3.45, 3.05, 0.48),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.block(
            vec3(0., 3., front - 0.86),
            vec3(if commerce { width * 0.87 } else { 4.8 }, 0.23, 2.05),
            p.accent,
            METAL,
            BLOCK,
        );
        for side in [-1., 1.] {
            self.block(
                vec3(side * 1.55, 0., front - 1.63),
                vec3(0.145, 3.05, 0.145),
                STEEL,
                METAL,
                CLOSE,
            );
            let salt = if side < 0. { 18 } else { 97 };
            let stall = parking && (commerce || self.r(salt + 800) > 0.46);
            if stall {
                self.car(vec3(side * width * 0.29, 0., -edge.y + 2.8), salt);
            }
            if !commerce {
                self.apartment_garden(side, width, setback, stall, salt);
            } else if self.r(salt + 122) > 0.28 {
                let x = side * (edge.x - 1.65);
                self.block(
                    vec3(x, 0., -edge.y + 1.83),
                    vec3(2.2, 0.38, 2.3),
                    STONE,
                    PLASTER,
                    STREET,
                );
                let height = (5.6 + self.r(salt + 123) * 2.3).min((setback - 1.85) * 2.5);
                self.tree(x, -edge.y + 1.83, height, salt + 155);
            }
        }
    }
}

impl Kit<'_> {
    /// Two masonry stair flats share a recessed glazed landing. The paired
    /// ridges and the stairwell survive when the balcony detail fades.
    fn walk_up(&mut self, p: Plan, top: Vec3, style: f32, gabled: bool) {
        let (w, d) = (p.width, p.depth);
        let height = p.floors as f32 * p.floor_height - top.y;
        let stair = top + vec3(0., 0., 0.035 * d);
        self.block(
            stair,
            vec3(w * 0.24, height + 0.91, d * 0.895),
            p.wall * 0.74,
            BRICK,
            FAR,
        );
        self.block(
            stair - Vec3::Z * (d * 0.45),
            vec3(w * 0.159, height + 0.83, 0.34),
            STEEL,
            CURTAIN,
            DISTRICT,
        );
        self.block(
            stair + Vec3::Y * (height + 0.89),
            vec3(w * 0.25, 0.25, d * 0.91),
            p.tile,
            METAL,
            DISTRICT,
        );
        let span = w * 0.405;
        for side in [-1., 1.] {
            let face = if side < 0. {
                p.wall
            } else {
                p.wall.lerp(p.accent, 0.23)
            };
            let wing = top + vec3(side * w * 0.293, 0., 0.);
            self.block(wing, vec3(span, height, d * 0.976), face, style, FAR);
            let eave = wing + Vec3::Y * (height - 0.37);
            self.block(
                eave,
                vec3(span + 0.55, 0.39, d + 0.23),
                STONE,
                PLASTER,
                DISTRICT,
            );
            let rise = 1.4 + span * 0.17;
            let peak = eave + Vec3::Y * 0.37;
            let size = vec3(span + 0.62, rise, d + 0.36);
            if gabled {
                self.front_gable(peak, size, p.tile, SHINGLE, FAR);
            } else {
                self.piece(Shape::Hip, peak, size, p.tile, SEAM, FAR);
            }
            let bay = wing + vec3(0., 0., -0.488 * d);
            let trim = p.wall.lerp(STONE, 0.79);
            for sign in [-1., 1.] {
                self.block(
                    bay + vec3(sign * (0.5 * span - 0.16), 0., 0.),
                    vec3(0.32, height, 0.39),
                    trim,
                    PLASTER,
                    BLOCK,
                );
            }
            for floor in (1..p.floors - 1).step_by(2) {
                let slab = bay + vec3(0., floor as f32 * p.floor_height, -0.5);
                self.block(slab, vec3(span * 0.79, 0.19, 1.44), STONE, PLASTER, STREET);
                self.block(
                    slab + vec3(0., 0.18, -0.61),
                    vec3(span * 0.79, 0.93, 0.14),
                    p.accent * 0.69,
                    METAL,
                    STREET,
                );
                for end in [-1., 1.] {
                    self.block(
                        slab + vec3(end * (span * 0.395 - 0.05), 0.18, -0.03),
                        vec3(0.1, 0.93, 1.13),
                        DARK_GLASS,
                        GLASS,
                        CLOSE,
                    );
                }
            }
        }
    }

    fn apartment_garden(&mut self, side: f32, w: f32, setback: f32, stall: bool, salt: u32) {
        let edge = self.parcel.size * 0.5;
        // One continuous clear route at the centre and a full parking bay
        // where the forecourt is deep enough. Plant only the space left over.
        let inner = if stall { 0.29 * w + 1.56 } else { 2.57 };
        let width = edge.x - inner - 0.36;
        let depth = setback - 0.85;
        let bed = vec3(
            side * (inner + 0.5 * width),
            0.,
            -edge.y + 0.35 + depth * 0.5,
        );
        self.block(bed, vec3(width, 0.11, depth), color(0x859252), LAWN, BLOCK);
        if self.r(salt + 122) > 0.22 {
            let radius = 0.47 * width.min(depth);
            let height = (5.3 + 2.7 * self.r(salt + 123)).min(radius / 0.37);
            self.tree(bed.x, bed.z, height, salt + 155);
        }
        let length = self.parcel.size.y - setback - 0.8;
        let border = vec3(side * (edge.x - 0.59), 0., edge.y - 0.41 - length * 0.5);
        self.block(
            border,
            vec3(0.76, 0.62 + 0.53 * self.r(salt + 25), length),
            color(0x536a39),
            HEDGE,
            STREET,
        );
        if width > 4. && self.r(salt + 26) > 0.35 {
            self.block(
                bed - Vec3::Z * (depth * 0.5 - 0.25),
                vec3(width - 0.29, 0.68, 0.43),
                color(0x5f7838),
                HEDGE,
                STREET,
            );
        }
    }

    /// L-shaped plan with a tall service core at one end, a shorter street
    /// wall, and a roof terrace behind a low parapet.
    fn corner_block(&mut self, p: Plan, top: Vec3, wall: Vec3, style: f32, commerce: bool) {
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32 - top.y;
        let podium = ((h / p.floor_height) * (0.41 + self.r(311) * 0.32))
            .round()
            .max(1.)
            * p.floor_height;
        let side = if self.r(312) < 0.5 { -1. } else { 1. };
        let stone = STONE.lerp(wall, 0.35);
        let head = top + vec3(side * w * 0.172, 0., d * 0.075);
        let lower = top + vec3(-side * w * 0.042, 0., -d * 0.217);
        let core = top + vec3(side * w * 0.32, 0., d * 0.214);
        let core_height = h + 2.4 + 3. * self.r(317);
        self.block(head, vec3(w * 0.636, h, d * 0.814), wall, style, FAR);
        self.block(
            lower,
            vec3(w * 0.89, podium, d * 0.542),
            if commerce {
                wall * 0.78
            } else {
                wall.lerp(p.accent, 0.38)
            },
            style,
            FAR,
        );
        self.block(
            core,
            vec3(w * 0.37, core_height, d * 0.555),
            if commerce { STEEL } else { p.tile },
            METAL,
            FAR,
        );

        // Exposed concrete strips continue up the lift tower.
        for z in [0.015, 0.153, 0.291, 0.429] {
            self.block(
                top + vec3(side * w * 0.506, 0., d * z),
                vec3(0.29, core_height + 0.32, 0.27),
                stone,
                PLASTER,
                DISTRICT,
            );
        }
        self.block(
            core + Vec3::Y * core_height,
            vec3(w * 0.38, 0.44, d * 0.56),
            stone,
            PLASTER,
            DISTRICT,
        );
        self.block(
            head + Vec3::Y * (h - 0.19),
            vec3(w * 0.633 + 0.85, 0.58, d * 0.814 + 0.85),
            stone,
            PLASTER,
            FAR,
        );
        let roof = head + Vec3::Y * (h + 0.37);
        self.block(
            roof + vec3(0., 0., -d * 0.237),
            vec3(w * 0.522, 0.16, d * 0.279),
            CHARCOAL,
            PAVEMENT,
            BLOCK,
        );
        for i in [-1., 1.] {
            let vent = roof + vec3(w * 0.148 * i, 0.15, -d * 0.235);
            self.block(vent, vec3(w * 0.19, 1.11, d * 0.17), STEEL, SHED, BLOCK);
            self.tube(vent + Vec3::Y * 1.11, 1.53, 0.14, CHARCOAL, METAL, STREET);
            self.tube(vent + Vec3::Y * 1.25, 0.48, 0.092, STEEL, METAL, CLOSE);
        }
        let deck = lower + Vec3::Y * podium;
        self.block(
            deck - Vec3::Y * 0.18,
            vec3(w * 0.899 + 0.42, 0.36, d * 0.557 + 0.26),
            stone,
            PLASTER,
            DISTRICT,
        );
        self.block(
            deck + vec3(0., 0.18, -d * 0.268),
            vec3(w * 0.888, 0.93, 0.15),
            CHARCOAL,
            METAL,
            BLOCK,
        );
        self.block(
            deck + vec3(-side * w * 0.44, 0.18, 0.),
            vec3(0.15, 0.93, d * 0.536),
            CHARCOAL,
            METAL,
            BLOCK,
        );

        for i in 0..3 {
            let planter = deck + vec3(-side * w * 0.29, 0.14, d * (i as f32 - 1.) * 0.157);
            self.block(
                planter,
                vec3(w * 0.18, 0.56, d * 0.128),
                STONE,
                PLASTER,
                STREET,
            );
            self.block(
                planter + Vec3::Y * 0.5,
                vec3(w * 0.14, 0.9, d * 0.105),
                color(0x63834c),
                HEDGE,
                STREET,
            );
        }
        let mut floor = if commerce { 2 } else { 1 };
        while (floor as f32) * p.floor_height < h - 0.5 {
            let level = floor as f32 * p.floor_height;
            if (level - podium).abs() < 0.1 {
                floor += if commerce { 3 } else { 2 };
                continue;
            }
            let above = level > podium;
            let base = if above { head } else { lower };
            let width = w * if above { 0.636 } else { 0.89 };
            let depth = d * if above { 0.814 } else { 0.542 };
            let overhang = if commerce { 0.41 } else { 1.34 };
            let slab = base + vec3(0., level, -depth * 0.5 - overhang * 0.38);
            self.block(slab, vec3(width, 0.21, overhang), stone, PLASTER, BLOCK);
            if !commerce {
                self.block(
                    slab + vec3(0., 0.21, -0.56),
                    vec3(width, 0.94, 0.12),
                    DARK_GLASS,
                    GLASS,
                    STREET,
                );
            }
            floor += if commerce { 3 } else { 2 };
        }
    }

    /// Recessed penthouses and stacked setbacks with continuous masonry piers.
    fn terraces(&mut self, p: Plan, top: Vec3, wall: Vec3, style: f32) {
        let stories = p.floors - (top.y / p.floor_height).round() as u32;
        let cap = (stories / 6).max(1);
        let mid = (stories / 4).max(2);
        let mut y = top.y;
        let trim = STONE.lerp(p.accent, 0.17);
        for (i, floors) in [stories - cap - mid, mid, cap].into_iter().enumerate() {
            let x = (i as f32) * p.width * 0.028;
            let z = top.z - p.depth * 0.02 * i as f32;
            let w = p.width * (0.98 - 0.17 * i as f32);
            let d = p.depth * (0.98 - 0.18 * i as f32);
            let height = p.floor_height * floors as f32;
            let q = vec3(x, y, z);
            self.block(q, vec3(w, height, d), wall.lerp(trim, 0.15), style, FAR);
            for side in [-1., 1.] {
                for t in [-0.436, -0.185, 0.185, 0.436] {
                    let anchor = q + vec3(t * w, 0., side * d * 0.5);
                    self.block(
                        anchor,
                        vec3(w * 0.05, height + 0.54, 0.57),
                        trim,
                        PLASTER,
                        DISTRICT,
                    );
                }
                let cap = q + vec3(side * w * 0.5, 0., 0.);
                self.block(
                    cap,
                    vec3(0.58, height + 0.81, d * 0.29),
                    trim,
                    PLASTER,
                    DISTRICT,
                );
                self.block(
                    cap + vec3(0., 0.26, 0.),
                    vec3(0.70, height + 0.21, d * 0.148),
                    p.accent,
                    GLASS,
                    BLOCK,
                );
            }
            y += height;
            self.block(
                vec3(x, y - 0.45, z),
                vec3(w + 0.72, 0.58, d + 0.72),
                trim,
                PLASTER,
                FAR,
            );
            self.block(
                vec3(x, y - 0.70, z),
                vec3(w + 0.31, 0.21, d + 0.31),
                CHARCOAL,
                METAL,
                DISTRICT,
            );
        }
        let anchor = vec3(0., y, top.z);
        self.block(
            anchor,
            vec3(0.44 * p.width, 3.45, 0.45 * p.depth),
            trim,
            OFFICE,
            FAR,
        );
        self.block(
            anchor + Vec3::Y * 3.4,
            vec3(0.38 * p.width, 1.02, 0.39 * p.depth),
            p.tile,
            METAL,
            FAR,
        );
        let spire = 2. + self.r(38) * 8.;
        self.tube(anchor + Vec3::Y * 4.2, 1.12, spire, STEEL, METAL, DISTRICT);
        self.tube(
            anchor + Vec3::Y * (4. + spire),
            0.26,
            4.52,
            STEEL,
            METAL,
            BLOCK,
        );
    }

    /// Asymmetric side-by-side volumes joined by a narrower glazed core.
    fn wings(&mut self, p: Plan, top: Vec3, wall: Vec3, style: f32) {
        let h = p.floors as f32 * p.floor_height - top.y;
        let left = self.r(198) < 0.5;
        let w = p.width * 0.475;
        let d = p.depth * 0.84;
        let core = top + vec3(0., 0., 0.04 * p.depth);
        self.block(
            core,
            vec3(p.width * 0.24, h * 0.87, p.depth * 0.69),
            STEEL,
            CURTAIN,
            FAR,
        );
        for side in [-1., 1.] {
            let tall = (side < 0.) == left;
            let height = if tall {
                h
            } else {
                (h / p.floor_height * (0.53 + 0.3 * self.r(199)))
                    .round()
                    .max(1.)
                    * p.floor_height
            };
            let base = top + vec3(side * w * 0.54, 0., side * p.depth * 0.079);
            let facade = if tall {
                wall
            } else {
                wall.lerp(p.accent, 0.37)
            };
            self.block(base, vec3(w, height, d), facade, style, FAR);
            let cap = base + Vec3::Y * height;
            self.block(
                cap - Vec3::Y * 0.06,
                vec3(w + 0.65, 0.67, d + 0.7),
                p.tile,
                METAL,
                FAR,
            );
            self.block(
                cap + Vec3::Y * 0.59,
                vec3(w * 0.74, 1.84, d * 0.62),
                STEEL,
                SHED,
                DISTRICT,
            );
            for strip in [-0.42, 0.42] {
                self.block(
                    base + vec3(w * strip, 0., -d * 0.5),
                    vec3(0.46, height + 0.93, 0.33),
                    STONE,
                    METAL,
                    BLOCK,
                );
            }
            let shaft = base + vec3(side * w * 0.487, 0., d * 0.24);
            self.block(
                shaft,
                vec3(0.43, height * 0.965, d * 0.253),
                p.accent,
                METAL,
                DISTRICT,
            );
            for level in (1..(height / p.floor_height).round() as i32).step_by(2) {
                let balcony = base + vec3(0., level as f32 * p.floor_height, -d * 0.5 - 0.445);
                self.block(balcony, vec3(w * 0.75, 0.17, 1.37), STONE, PLASTER, STREET);
                self.block(
                    balcony + vec3(0., 0.17, -0.625),
                    vec3(w * 0.75, 0.91, 0.13),
                    DARK_GLASS,
                    GLASS,
                    STREET,
                );
            }
        }
    }

    fn shop_details(&mut self, p: Plan, front: f32, label: usize) {
        let seating = matches!(label, 1 | 5 | 10 | 12 | 13);
        for side in [-1., 1.] {
            if seating || matches!(label, 0 | 7 | 8 | 15) {
                let span = p.width * 0.41 - 2.16;
                let canopy = vec3(side * (2.04 + span * 0.5), 2.65, front - 1.13);
                self.block(canopy, vec3(span, 0.074, 2.22), p.accent, CANVAS, STREET);
                self.parts.last_mut().unwrap().data.color[3] = 0.255;
                self.block(
                    canopy - vec3(0., 0.48, 1.11),
                    vec3(span, 0.29, 0.073),
                    p.accent,
                    CANVAS,
                    STREET,
                );
                self.parts.last_mut().unwrap().data.color[3] = 0.;
                self.block(
                    canopy + vec3(0., -0.32, -1.07),
                    vec3(span + 0.08, 0.085, 0.1),
                    STEEL,
                    METAL,
                    CLOSE,
                );
            }
            let post = vec3(2.01 * side, 0., front - 1.28);
            self.tube(post, 0.60, 0.66, COPPER, PLASTER, CLOSE);
            self.tube(
                post + Vec3::Y * 0.59,
                0.69,
                0.13,
                COPPER * 1.12,
                PLASTER,
                CLOSE,
            );
            self.piece(
                Shape::Crown,
                post + Vec3::Y * 0.53,
                vec3(0.93, 1.06, 0.87),
                color(0x597038),
                1.,
                CLOSE,
            );
            let table = vec3(side * p.width * 0.31, 0., front - 1.19);
            if seating {
                let wood = color(0xa06938);
                self.tube(table + Vec3::Y * 0.75, 1.02, 0.097, wood, TIMBER, CLOSE);
                self.tube(table, 0.12, 0.76, CHARCOAL, METAL, CLOSE);
                self.tube(table, 0.48, 0.048, STEEL, METAL, CLOSE);
                for j in [-1., 1.] {
                    let seat = table + vec3(j * 0.86, 0., 0.);
                    self.block(seat, vec3(0.34, 0.44, 0.32), CHARCOAL, METAL, CLOSE);
                    self.block(
                        seat + Vec3::Y * 0.43,
                        vec3(0.52, 0.08, 0.49),
                        wood,
                        PLASTER,
                        CLOSE,
                    );
                    self.block(
                        seat + vec3(j * 0.21, 0.48, 0.),
                        vec3(0.083, 0.4, 0.49),
                        wood,
                        PLASTER,
                        CLOSE,
                    );
                }
            } else if side < 0. {
                self.block(table, vec3(2.38, 0.54, 0.71), STONE, PLASTER, STREET);
                self.block(
                    table + Vec3::Y * 0.54,
                    vec3(2.27, 0.44, 0.70),
                    color(0x607244),
                    HEDGE,
                    STREET,
                );
                for j in 0..7 {
                    let flower = table
                        + vec3(
                            (j as f32 - 3.) * 0.31,
                            0.91 + self.r(1091 + j) * 0.09,
                            self.r(1100 + j) * 0.34 - 0.17,
                        );
                    self.tube(
                        flower,
                        0.19,
                        0.088,
                        if j % 2 == 0 {
                            color(0xd9a44d)
                        } else {
                            color(0xc56975)
                        },
                        PLASTER,
                        CLOSE,
                    );
                }
            } else {
                let oak = color(0xb68157);
                for dx in [-0.67, 0.67] {
                    self.block(
                        table + Vec3::X * dx,
                        vec3(0.11, 0.47, 0.53),
                        CHARCOAL,
                        METAL,
                        CLOSE,
                    );
                }
                self.block(
                    table + Vec3::Y * 0.46,
                    vec3(1.93, 0.095, 0.58),
                    oak,
                    PLASTER,
                    CLOSE,
                );
                self.block(
                    table + vec3(0., 0.54, 0.24),
                    vec3(1.93, 0.42, 0.09),
                    oak,
                    PLASTER,
                    CLOSE,
                );
                self.tube(table + Vec3::X * 1.55, 0.55, 0.94, CHARCOAL, METAL, CLOSE);
                self.tube(
                    table + vec3(1.55, 0.94, 0.),
                    0.59,
                    0.08,
                    STEEL,
                    METAL,
                    CLOSE,
                );
            }
        }
    }

    fn storefront(&mut self, p: Plan, base: Vec3, variant: usize) {
        let front = base - Vec3::Z * (p.depth * 0.5);
        let height = p.floors as f32 * p.floor_height;
        match variant {
            0 | 3 => {
                for i in 0..3 {
                    let q = front + vec3((i as f32 - 1.) * p.width * 0.31, height - 0.1, -0.27);
                    self.block(q, vec3(p.width * 0.291, 0.75, 0.6), p.wall, PLASTER, BLOCK);
                    self.front_gable(
                        q + Vec3::Y * 0.7,
                        vec3(p.width * 0.30, 1.26, 1.28),
                        p.tile,
                        SEAM,
                        DISTRICT,
                    );
                }
            }
            1 => {
                let tower = front + vec3(-0.34 * p.width, 0., 1.33);
                self.block(
                    tower,
                    vec3(0.25 * p.width, height + 3., 3.61),
                    p.wall.lerp(STONE, 0.3),
                    BRICK,
                    FAR,
                );
                self.block(
                    tower + Vec3::Y * (height + 2.94),
                    vec3(0.27 * p.width, 0.51, 3.83),
                    p.accent,
                    METAL,
                    FAR,
                );
            }
            _ => {
                self.block(
                    front + vec3(0., height - 0.46, -0.28),
                    vec3(p.width + 0.37, 1.31, 0.54),
                    p.accent,
                    SHED,
                    DISTRICT,
                );
            }
        }
        for side in [-1., 1.] {
            let post = front + vec3(side * p.width * 0.46, 0., -0.13);
            self.block(
                post,
                vec3(0.58, height + 0.58, 0.65),
                p.wall,
                PLASTER,
                BLOCK,
            );
            self.block(
                post + Vec3::Y * (height + 0.58),
                vec3(0.78, 0.22, 0.81),
                STONE,
                METAL,
                STREET,
            );
        }
    }
}
