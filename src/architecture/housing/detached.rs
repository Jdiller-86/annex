use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HouseForm {
    Cape,
    Ranch,
    FrontGable,
    CrossGable,
    Pavilion,
    Gambrel,
    Bungalow,
}

#[derive(Clone, Copy)]
struct House {
    p: Plan,
    form: HouseForm,
    wealth: u8,
    // Positive distances along 'side' run towards the drive, even when mirrored.
    side: f32,
    front: Vec3,
    drive: f32,
    lane_width: f32,
    projection: f32,
    brick: bool,
    trim: Vec3,
    wood: Vec3,
}

impl House {
    fn entry(&self, seed: f32) -> (Vec3, f32) {
        // Match world.wgsl's brick and clapboard grids. The door replaces one
        // entire bay, never two halves of the windows either side.
        let pitch = if self.brick && seed < 0.48 {
            2.59
        } else {
            2.9 + 0.78 * seed
        };
        let bays = (self.p.width / pitch).round().max(2.) as u32;
        let bay = self.p.width / bays as f32;
        let centred = self.projection == 0.
            && matches!(
                self.form,
                HouseForm::Cape | HouseForm::Gambrel | HouseForm::Ranch
            );
        let index = if bays.is_multiple_of(2) {
            0.5
        } else if centred {
            0.
        } else {
            1.
        };
        (self.front + Vec3::X * (self.side * index * bay), bay)
    }

    fn wall_top(&self) -> f32 {
        self.p.floor_height * self.p.floors as f32 + 0.40
    }
}

impl Kit<'_> {
    pub(in crate::architecture) fn house(&mut self, mut p: Plan, lot: &Lot) {
        use HouseForm::*;
        let form = [
            Cape, Ranch, FrontGable, CrossGable, Pavilion, Gambrel, Bungalow,
        ][self.street_form()];
        let edge = self.parcel.size * 0.5;
        let wealth = lot.wealth.clamp(1, 3);
        let side = if self.r(12) < 0.5 { 1. } else { -1. };
        let drive = side * (edge.x - 3.04 - 0.66 * self.r(11));
        // Clear the largest garage eave, the house soffit and the side fence.
        let offset = (0.38 + self.r(13) * 3.38)
            .max(p.width * 0.5 + 3.45 - drive.abs())
            .min(edge.x - p.width * 0.5 - 1.28);
        let projection = match form {
            Bungalow => 1.46 + self.r(94) * 0.65,
            CrossGable => 1.95 + self.r(94) * 0.72,
            _ => 0.,
        };
        let setback = (5.4 + 0.49 * wealth as f32 + self.r(14) * 4.65)
            .max(projection + 5.35)
            .min(2. * edge.y - p.depth - 3.35);

        // Mineral paint on weatherboards, iron-rich brick, weathered cedar and
        // slate. Keep the block's shared palette visible beneath each finish.
        let brick = match form {
            Cape | Gambrel => self.r(86) < 0.23,
            FrontGable | CrossGable => self.r(86) < 0.70,
            _ => self.r(86) < 0.43,
        };
        let pigment = if brick {
            [0xa0593f, 0xbc7659, 0x984d39, 0xcba780, 0x844b3b]
        } else {
            [0x60888c, 0x839871, 0xf2dfb9, 0x73869c, 0xf1eadd]
        };
        let paint = color(pigment[hash(self.seed ^ 612) as usize % pigment.len()]);
        p.wall = p.wall.lerp(paint, if brick { 0.76 } else { 0.65 });
        let wood = color(0x795036).lerp(color(0xb67d4f), self.r(614));
        let trim = if form == Pavilion || (wealth == 3 && self.r(615) > 0.54) {
            color(0x35454a)
        } else {
            WHITE.lerp(color(0xebd3a6), self.r(616) * 0.62)
        };
        p.tile = p.tile.lerp(
            if wealth == 3 {
                color(0x344955)
            } else {
                color(0x4e4946)
            },
            if wealth == 3 { 0.53 } else { 0.19 },
        );
        p.accent = p.accent.lerp(
            if brick {
                color(0x224a48)
            } else {
                color(0x693721)
            },
            0.21,
        );
        let house = House {
            p,
            form,
            wealth,
            side,
            drive,
            brick,
            wood,
            trim,
            projection,
            lane_width: 2.88 + 0.32 * wealth as f32 + self.r(619) * 0.34,
            front: vec3(-side * offset, 0., setback - edge.y),
        };
        let lawn =
            color(0x6b8245).lerp(color(0x9ba461), self.r(15) * (1.15 - 0.16 * wealth as f32));
        self.pad(lawn, LAWN);
        let base = house.front + Vec3::Z * (p.depth * 0.5);
        let h = house.wall_top();
        self.block(
            base,
            vec3(p.width + 0.26, 0.34, p.depth + 0.26),
            STONE,
            PLASTER,
            STREET,
        );
        self.block(
            base,
            vec3(p.width, h, p.depth),
            p.wall,
            if brick { BRICK } else { SIDING },
            FAR,
        );
        let eave = base + Vec3::Y * h;
        self.block(
            eave - Vec3::Y * 0.21,
            vec3(p.width + 0.82, 0.215, p.depth + 0.87),
            trim,
            PLASTER,
            BLOCK,
        );
        let (entry, bay) = house.entry(self.r(301));
        self.house_roof(house, eave, bay);
        let (steps, porch_edge) = self.porch(house, entry, bay);
        let garage_end = self.driveway(house, entry, steps);
        self.garden(house, garage_end, porch_edge, entry.x);
    }

    fn house_roof(&mut self, home: House, eave: Vec3, bay: f32) {
        use HouseForm::*;
        let House {
            p,
            side,
            form,
            trim,
            wood,
            wealth,
            ..
        } = home;
        let (w, d) = (p.width, p.depth);
        // Reserve whole bays for the return. Leave the central window clear
        // on odd grids and room for the porch verge on even grids.
        let bays = (w / bay).round() as u32;
        let covered = (bays / 2) as f32 * bay;
        if form == Pavilion {
            // A sheltered timber bay and a low photovoltaic roof distinguish
            // the pavilion without pretending a rooftop shed is a second floor.
            self.flat_roof(eave, w + 0.56, d + 0.55);
            let screen = home.front + vec3(-side * (w - covered) * 0.5, 0., -0.22);
            self.block(
                screen,
                vec3(covered - 0.29, eave.y - 0.21, 0.54),
                wood,
                TIMBER,
                BLOCK,
            );
            for i in 0..bays / 2 {
                let pane = (i as f32 + 0.5) * bay - covered * 0.5;
                self.block(
                    screen + vec3(pane, 0.81, -0.27),
                    vec3(bay * 0.76, eave.y - 1.55, 0.16),
                    DARK_GLASS,
                    GLASS,
                    BLOCK,
                );
            }
            let rail = eave + vec3(-side * w * 0.12, 0.32, d * 0.09);
            self.block(rail, vec3(w * 0.61, 0.21, d * 0.49), trim, METAL, BLOCK);
            for i in [-1., 1.] {
                self.block(
                    rail + vec3(0., 0.2, d * 0.12 * i),
                    vec3(w * 0.59, 0.105, d * 0.219),
                    DARK_GLASS,
                    SOLAR,
                    BLOCK,
                );
            }
            return;
        }
        let (roof, pitch) = match form {
            Cape => (Shape::Gable, 0.63),
            Gambrel => (Shape::Gambrel, 0.59),
            FrontGable => (Shape::Gable, 0.56),
            Ranch => (p.roof, 0.33),
            CrossGable => (Shape::Gable, 0.52),
            Bungalow => (Shape::Hip, 0.44),
            Pavilion => unreachable!(),
        };
        let span = if form == FrontGable { w + 0.98 } else { d + 1. };
        let rise = (span * 0.5 * (pitch + 0.13 * self.r(16))).clamp(1.85, 4.32);
        let size = vec3(w + 0.98, rise, d + 1.);
        let finish = if wealth == 3 && self.r(24) > 0.42 {
            SEAM
        } else {
            SHINGLE
        };
        if form == FrontGable {
            self.front_gable(eave, size, p.tile, finish, FAR);
            self.pediment(eave - Vec3::Z * (size.z * 0.5), w, rise, home);
        } else {
            self.piece(roof, eave, size, p.tile, finish, FAR);
        }
        if home.projection > 0. {
            // Extend the cross ridge until the primary slope swallows it.
            // A hip's side slopes also limit how high the return may rise.
            let reveal = if bays.is_multiple_of(2) { 0.43 } else { 0.16 };
            let span = covered - 0.08 - reveal;
            let offset = (w - span) * 0.5 - 0.08;
            let at = home.front + vec3(-side * offset, 0., -home.projection);
            let bay = at + Vec3::Z * (home.projection * 0.5 + 0.07);
            self.block(
                bay,
                vec3(span + 0.24, 0.35, home.projection + 0.38),
                STONE,
                PLASTER,
                STREET,
            );
            self.block(
                bay,
                vec3(span, eave.y - 0.05, home.projection + 0.14),
                p.wall.lerp(trim, 0.12),
                SIDING,
                DISTRICT,
            );
            let limit = if roof == Shape::Hip {
                ((0.5 - offset / size.x) / 0.31 - 0.03).min(0.78)
            } else {
                0.86
            };
            let peak = (0.34 * span).min(rise * limit);
            let run = home.projection + 0.18 + (peak / rise) * size.z * 0.5;
            let lip = at + vec3(0., eave.y - 0.05, -0.39);
            self.block(
                lip + vec3(0., -0.2, 0.5 * home.projection + 0.39),
                vec3(span + 0.53, 0.21, home.projection + 0.72),
                trim,
                PLASTER,
                BLOCK,
            );
            self.front_gable(
                lip + Vec3::Z * (0.5 * run),
                vec3(span + 0.65, peak, run),
                p.tile,
                finish,
                DISTRICT,
            );
            self.pediment(lip, span, peak, home);
        } else if matches!(form, Cape | Gambrel) {
            let shed = form == Gambrel;
            let count = if shed || w < 10.6 { 1 } else { 2 };
            let width = if shed {
                w * (0.38 + 0.17 * self.r(18))
            } else {
                2.14
            };
            let inset = if shed { 0.063 } else { 0.115 };
            // Cross-sections in mesh.rs reach 68% of the gambrel rise
            // at 16% of its run. Sink the cheeks and sill into that slope.
            let sill = rise * inset * if shed { 0.68 / 0.16 } else { 2. };
            let cap_rise = if shed { 0.22 } else { 0.58 };
            let height = (sill + 1.38).min(0.94 * rise - cap_rise);
            let depth = size.z * (0.47 - inset);
            for i in 0..count {
                let x = (i as f32 - (count - 1) as f32 * 0.5) * w * 0.47;
                let q = eave + vec3(x, 0., (inset - 0.5) * size.z);
                self.block(
                    q + Vec3::Z * (depth * 0.5),
                    vec3(width, height, depth),
                    p.wall,
                    PLASTER,
                    BLOCK,
                );
                let cap = q + vec3(0., height - 0.01, depth * 0.5 - 0.12);
                let extent = vec3(width + 0.35, cap_rise, depth + 0.24);
                if shed {
                    self.block(cap, extent, p.tile, SEAM, BLOCK);
                } else {
                    self.front_gable(cap, extent, p.tile, finish, BLOCK);
                }
                self.block(
                    q + vec3(0., sill + 0.17, -0.036),
                    vec3(width * 0.70, height - sill - 0.33, 0.11),
                    DARK_GLASS,
                    GLASS,
                    STREET,
                );
                self.block(
                    q + vec3(0., sill + 0.12, -0.076),
                    vec3(width * 0.78, 0.10, 0.24),
                    trim,
                    PLASTER,
                    CLOSE,
                );
                if shed {
                    for j in [-1., 1.] {
                        self.block(
                            q + vec3(j * width * 0.117, sill + 0.19, -0.10),
                            vec3(0.10, 1.04, 0.06),
                            trim,
                            PLASTER,
                            CLOSE,
                        );
                    }
                }
            }
        }
        if self.r(22) > 0.27 {
            let at = eave + vec3(side * w * (0.23 + 0.12 * self.r(17)), -0.04, 0.19 * d);
            let height =
                rise * match form {
                    FrontGable => 0.62,
                    Gambrel => 0.94,
                    _ => 0.80,
                } + 0.57;
            self.block(at, vec3(0.88, height, 0.76), COPPER, PLASTER, BLOCK);
            self.block(
                at + Vec3::Y * (height - 0.01),
                vec3(1.09, 0.18, 0.95),
                STONE,
                PLASTER,
                CLOSE,
            );
        }
    }

    fn pediment(&mut self, at: Vec3, width: f32, rise: f32, home: House) {
        let paint = if home.form == HouseForm::Bungalow {
            home.wood
        } else {
            home.p.wall.lerp(home.trim, 0.55)
        };
        self.front_gable(
            at - Vec3::Z * 0.025,
            vec3(width, 0.89 * rise, 0.08),
            paint,
            if home.form == HouseForm::Bungalow {
                TIMBER
            } else {
                PLASTER
            },
            STREET,
        );
        let vent = at + vec3(0., 0.145 * rise, -0.091);
        let w = (width * 0.23).min(1.59);
        let h = (rise * 0.33).min(0.78);
        self.block(vent, vec3(w, h, 0.078), CHARCOAL, PLASTER, STREET);
        for fraction in [0.27, 0.69] {
            self.block(
                vent + vec3(0., fraction * h, -0.052),
                vec3(w + 0.05, 0.055, 0.091),
                home.trim,
                METAL,
                CLOSE,
            );
        }
    }

    fn porch(&mut self, home: House, entry: Vec3, bay: f32) -> (f32, f32) {
        use HouseForm::*;
        let House {
            p,
            form,
            side,
            trim,
            wood,
            wealth,
            front,
            ..
        } = home;
        let verandah = wealth == 3 || (wealth == 2 && matches!(form, Bungalow | Ranch | Gambrel));
        let timber = matches!(form, Ranch | Bungalow | Gambrel | Pavilion);
        let post = if timber { wood } else { trim };
        let door = (entry.x - front.x) * side;
        let inner = if home.projection > 0. || form == Pavilion {
            0.12
        } else {
            -p.width * 0.5 + 0.04
        };
        let outer = p.width * 0.5 - 0.04;
        let requested = if verandah {
            p.width * (0.53 + 0.23 * self.r(57))
        } else {
            (bay + 0.61).clamp(3.1, 4.03)
        };
        let width = requested.min(outer - inner);
        let x = door.max(inner + 0.5 * width).min(outer - 0.5 * width);
        let depth = if verandah {
            2.13 + 0.42 * self.r(58)
        } else {
            1.34 + 0.48 * self.r(58)
        };
        let deck = front + vec3(side * x, 0., -depth * 0.5);
        let rail = if verandah { 0.33 } else { 0.26 };
        self.block(
            deck,
            vec3(width, rail, depth + 0.03),
            if verandah { wood } else { STONE },
            if verandah { TIMBER } else { PLASTER },
            STREET,
        );
        self.block(
            entry + vec3(0., rail - 0.02, -0.07),
            vec3((bay * 0.75).max(1.82), 3.04 - rail, 0.22),
            trim,
            PLASTER,
            STREET,
        );
        self.block(
            entry + vec3(0., rail, -0.218),
            vec3(1.14, 2.31, 0.14),
            p.accent,
            DOOR,
            STREET,
        );

        let cap = deck + Vec3::Y * 2.95;
        self.block(
            cap,
            vec3(width + 0.21, 0.23, depth + 0.31),
            post,
            PLASTER,
            STREET,
        );
        let top = cap + Vec3::Y * 0.21;
        if !matches!(form, Ranch | Pavilion) {
            let size = vec3(
                width + 0.36,
                (0.21 * width).min(if p.floors == 2 { 0.71 } else { 1.13 }),
                depth + 0.49,
            );
            if verandah && form != Bungalow {
                self.piece(Shape::Hip, top, size, p.tile, SHINGLE, STREET);
            } else {
                self.front_gable(top, size, p.tile, SHINGLE, STREET);
            }
        } else {
            self.block(
                top,
                vec3(width + 0.32, 0.14, depth + 0.46),
                p.tile,
                METAL,
                STREET,
            );
        }
        for sign in [-1., 1.] {
            let q = deck
                + vec3(
                    sign * (0.5 * width - 0.22),
                    rail - 0.01,
                    -depth * 0.5 + 0.22,
                );
            self.block(q, vec3(0.21, 2.98 - rail, 0.21), post, PLASTER, STREET);
            if verandah && form != Pavilion {
                self.block(q, vec3(0.39, 0.82, 0.39), p.wall * 0.72, PLASTER, CLOSE);
                self.block(
                    q + Vec3::Y * 0.79,
                    vec3(0.45, 0.11, 0.45),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
            if wealth > 1 {
                self.block(
                    entry + vec3(sign * 0.746, rail + 0.26, -0.19),
                    vec3(0.18, 1.95, 0.074),
                    DARK_GLASS,
                    GLASS,
                    CLOSE,
                );
            }
            // Stop both the rail and the newel short of the stair opening.
            let span = (q.x - entry.x) * sign - 1.23;
            if verandah && span > 0.47 {
                let at = q - Vec3::X * sign * (0.5 * span + 0.10);
                self.block(at, vec3(span, 0.71, 0.141), post, TIMBER, CLOSE);
                self.block(
                    at + Vec3::Y * 0.69,
                    vec3(span + 0.06, 0.10, 0.21),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
        }
        self.block(
            entry + vec3(0., 2.81, -0.82),
            vec3(0.28, 0.15, 0.28),
            color(0xffd59a),
            LIGHT,
            CLOSE,
        );
        let steps = if verandah { 2 } else { 1 };
        for j in 0..steps {
            let height = rail - (j + 1) as f32 * (rail - 0.055) / (steps + 1) as f32;
            self.block(
                entry - Vec3::Z * (depth + 0.17 + 0.32 * j as f32),
                vec3(1.87, height, 0.35),
                STONE,
                PAVEMENT,
                STREET,
            );
        }
        // Corner boards, or contrasting shutters on the opposite end bay.
        let shutter = home.projection == 0.
            && !matches!(form, Ranch | Pavilion)
            && !verandah
            && p.width - bay > width;
        if shutter {
            let center = front - Vec3::X * side * (p.width - bay) * 0.5;
            let half = if home.brick && self.r(301) < 0.48 {
                0.221
            } else {
                0.24 + 0.09 * self.r(301)
            };
            for sign in [-1., 1.] {
                self.block(
                    center + vec3(sign * (bay * half + 0.19), 0.79, -0.046),
                    vec3(0.265, 2.21, 0.11),
                    p.accent * 0.76,
                    TIMBER,
                    CLOSE,
                );
            }
        } else if home.projection == 0. && form != Pavilion {
            for sign in [-1., 1.] {
                self.block(
                    front + vec3(sign * (p.width * 0.5 - 0.06), 0.29, -0.052),
                    vec3(0.18, home.wall_top() - 0.44, 0.13),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
        }
        (depth + steps as f32 * 0.32, x - width * 0.5)
    }

    fn driveway(&mut self, home: House, entry: Vec3, steps: f32) -> f32 {
        let House {
            drive,
            lane_width,
            front,
            side,
            wealth,
            form,
            p,
            wood,
            trim,
            ..
        } = home;
        let edge = self.parcel.size * 0.5;
        let garage = self.r(23)
            > match wealth {
                1 => 0.53,
                2 => 0.16,
                _ => 0.03,
            };
        let carport = form == HouseForm::Ranch
            || (wealth == 1 && self.r(20) < 0.45)
            || (form == HouseForm::Pavilion && self.r(20) < 0.6);
        let garage_front = if garage {
            (front.z - 0.84 + self.r(37) * 8.32).clamp(-edge.y + 6.3, edge.y - 8.54)
        } else {
            -edge.y + 6.23 + self.r(37) * 1.9
        };
        let lane = garage_front + edge.y;
        self.apron(drive, lane_width, 0.055);
        self.block(
            vec3(drive, 0., garage_front - lane * 0.5),
            vec3(lane_width, 0.055, lane),
            STEEL,
            PAVEMENT,
            BLOCK,
        );

        let width = 0.95 + 0.23 * wealth as f32;
        let landing = entry.z - steps;
        let shared_walk = wealth < 3 && self.r(39) < if wealth == 1 { 0.72 } else { 0.29 };
        let kerb = if shared_walk {
            // Turn into the drive beside the stall. The two pieces meet on
            // their edges, so there is no coincident paving in the corner.
            let inside = drive - side * lane_width * 0.5;
            let to = entry.x + side * width * 0.5;
            let z = (landing - width * 0.5).min(garage_front - width * 0.5);
            self.block(
                vec3((inside + to) * 0.5, 0., z),
                vec3((inside - to).abs(), 0.055, width),
                STONE,
                PAVEMENT,
                BLOCK,
            );
            z - width * 0.5
        } else {
            self.apron(entry.x, width, 0.055);
            -edge.y
        };
        self.block(
            vec3(entry.x, 0., (kerb + landing) * 0.5 + 0.08),
            vec3(width, 0.055, landing - kerb + 0.16),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        if self.r(52) > 0.21 || wealth == 3 {
            let mailbox = if shared_walk {
                drive - side * (lane_width * 0.5 + 0.44)
            } else {
                entry.x + side * (0.5 * width + 0.46)
            };
            let q = vec3(mailbox, 0., -edge.y + 0.79);
            if wealth == 3 {
                self.block(q, vec3(0.46, 0.96, 0.46), STONE, PLASTER, CLOSE);
            } else {
                self.block(q, vec3(0.14, 0.96, 0.14), wood, TIMBER, CLOSE);
            }
            self.block(
                q + Vec3::Y * 0.94,
                vec3(0.38, 0.27, 0.57),
                p.accent,
                METAL,
                CLOSE,
            );
            if wealth < 3 {
                self.block(
                    q + vec3(0., 1.10, -0.293),
                    vec3(0.28, 0.051, 0.032),
                    CHARCOAL,
                    PLASTER,
                    CLOSE,
                );
            }
        }
        if garage {
            let base = vec3(drive, 0., garage_front + 3.28);
            let span = lane_width + 0.91;
            let height = 2.72 + 0.14 * (wealth - 1) as f32;
            let roof = base + Vec3::Y * height;
            if carport {
                self.block(base, vec3(span, 0.055, 6.56), STEEL, PAVEMENT, BLOCK);
                self.block(
                    base + Vec3::Z * 3.,
                    vec3(span, height, 0.39),
                    wood,
                    TIMBER,
                    BLOCK,
                );
                for dx in [-1., 1.] {
                    self.block(
                        base + vec3(dx * (span * 0.5 - 0.24), 0., -2.97),
                        vec3(0.21, height, 0.21),
                        trim,
                        PLASTER,
                        BLOCK,
                    );
                }
                self.block(roof, vec3(span + 0.46, 0.28, 7.), p.tile, SEAM, BLOCK);
            } else {
                self.block(
                    base,
                    vec3(span, height, 6.56),
                    p.wall * 0.91,
                    if wealth == 1 { TIMBER } else { SIDING },
                    DISTRICT,
                );
                self.block(
                    base + vec3(0., 0.052, -3.33),
                    vec3(span - 0.74, height - 0.46, 0.14),
                    trim.lerp(STONE, 0.41),
                    ROLLER,
                    STREET,
                );
                self.block(
                    base + vec3(0., height - 0.18, -3.38),
                    vec3(span + 0.22, 0.17, 0.35),
                    trim,
                    PLASTER,
                    CLOSE,
                );
                let size = vec3(span + 0.46, 1.07 + 0.27 * self.r(30), 7.);
                match form {
                    HouseForm::Pavilion => {
                        self.block(roof, vec3(size.x, 0.25, size.z), p.tile, METAL, DISTRICT)
                    }
                    HouseForm::Cape | HouseForm::Gambrel | HouseForm::Bungalow => {
                        self.piece(Shape::Hip, roof, size, p.tile, SHINGLE, DISTRICT)
                    }
                    _ => self.front_gable(roof, size, p.tile, SHINGLE, DISTRICT),
                }
            }
        }
        if self.r(28) > 0.31 {
            self.car(
                vec3(drive, 0.055, -edge.y + 3.05 + (lane - 6.1) * self.r(29)),
                163,
            );
        }
        garage_front + if garage { 6.56 } else { 0. }
    }

    fn garden(&mut self, home: House, garage_end: f32, porch_edge: f32, entry_x: f32) {
        let House {
            p,
            front,
            side,
            wealth,
            projection,
            wood,
            ..
        } = home;
        let edge = self.parcel.size * 0.5;
        let hedge = wealth == 3 || (wealth == 2 && self.r(43) > 0.32);
        let foliage = color(0x405d30).lerp(color(0x849444), self.r(47) * 0.64);
        let fence = if hedge {
            foliage
        } else {
            wood.lerp(STONE, 0.38)
        };
        let material = if hedge { HEDGE } else { TIMBER };
        let thickness = if hedge { 0.53 } else { 0.16 };
        if hedge || self.r(44) > 0.23 {
            let length = edge.y * (0.91 + 0.83 * self.r(42));
            self.block(
                vec3(-side * (edge.x - 0.41), 0., edge.y - 0.39 - 0.5 * length),
                vec3(thickness, 0.97 + self.r(41) * 0.42, length),
                fence,
                material,
                STREET,
            );
        }
        if wealth > 1 || self.r(46) > 0.35 {
            self.block(
                vec3(0., 0., edge.y - 0.4),
                vec3(edge.x * 2. - 0.8, 1.09, thickness),
                fence,
                material,
                STREET,
            );
        }
        let limit = front.z
            - if home.form == HouseForm::Pavilion {
                0.58
            } else {
                projection
            };
        let bed_depth = if wealth == 3 { 1.32 } else { 1.08 };
        let bed_z = limit - bed_depth * 0.5 - 0.19;
        let limit_x = (p.width * 0.5 + porch_edge - 0.37).max(0.);
        let span = (p.width * 0.32).min(4.7).min(limit_x);
        let bed = vec3(
            front.x - side * (p.width * 0.5 - 0.21 - span * 0.5),
            0.,
            bed_z,
        );
        let clipped = wealth == 3 || (wealth == 2 && self.r(82) > 0.58);
        if span > 1.3 && clipped {
            self.block(bed, vec3(span, 0.69, bed_depth), foliage, HEDGE, STREET);
        } else if span > 1.3 {
            self.block(
                bed,
                vec3(span, 0.09, bed_depth),
                color(0x6e513c),
                LAWN,
                STREET,
            );
            for i in 0..3 {
                let q = bed
                    + vec3(
                        (i as f32 - 1.) * span * 0.32,
                        0.08,
                        0.17 * self.r(83 + i) - 0.08,
                    );
                self.piece(
                    Shape::Scrub,
                    q,
                    vec3(span * 0.35, 0.56 + 0.39 * self.r(80 + i), bed_depth * 0.91),
                    color(0x496726).lerp(color(0x969946), self.r(55 + i)),
                    1.8,
                    CLOSE,
                );
            }
        }
        let formal = wealth == 3 && self.r(45) > 0.15;
        if formal {
            // Terminate the hedge against the pier opposite the mailbox.
            let pier = vec3(entry_x - side * 1.28, 0., -edge.y + 0.79);
            let width = edge.x + side * pier.x - 0.88;
            self.block(
                vec3(-side * (edge.x - 0.67 - width * 0.5), 0., pier.z),
                vec3(width, 0.72, 0.61),
                foliage,
                HEDGE,
                STREET,
            );
            self.block(pier, vec3(0.46, 1.08, 0.46), STONE, PLASTER, CLOSE);
        }
        let clear = bed_z - bed_depth * 0.5 + edge.y - if formal { 1.14 } else { 0. };
        let x = (edge.x - 2.36 - self.r(54) * 2.16).max(-side * front.x + 2.61);
        let radius = (clear * 0.45).min(edge.x - x - 0.52);
        let h = (5.1 + self.r(32) * 3.4).min(radius / 0.37);
        self.tree(-side * x, bed_z - 0.5 * bed_depth - 0.5 * clear, h, 33);
        let back = front.z + p.depth;
        let terrace = self.r(40) < 0.18 + 0.24 * wealth as f32;
        if terrace {
            let depth = if wealth == 3 { 2.52 } else { 1.95 };
            self.block(
                vec3(front.x, 0., back + depth * 0.5),
                vec3(p.width * 0.52, 0.16, depth),
                if wealth == 3 { wood } else { STONE },
                if wealth == 3 { TIMBER } else { PAVEMENT },
                STREET,
            );
            self.block(
                vec3(front.x, 0.14, back + 0.042),
                vec3(2.34, 2.58, 0.14),
                DARK_GLASS,
                GLASS,
                STREET,
            );
        }
        let behind = back + if terrace { 2.65 } else { 0.5 };
        self.backyard(home, behind, edge.y - 1.08);
        if self.r(31) > 0.33 {
            let (x, start) = if edge.y - behind > 4.1 {
                (front.x - side * p.width * 0.17, behind)
            } else {
                (home.drive, garage_end + 0.36)
            };
            let room = edge.y - start - 0.61;
            if room > 3.6 {
                let h = (6.5 + self.r(35) * 4.4)
                    .min(room * 1.15)
                    .min((edge.x - x.abs() - 0.52) / 0.37);
                self.tree(x, start + room * 0.5, h, 36);
            }
        }
    }

    /// Fit a small kitchen garden or tool shed opposite the shade tree.
    /// On deep villa lots the same space can take a stone-edged pool.
    fn backyard(&mut self, home: House, start: f32, end: f32) {
        let room = end - start;
        let choice = self.r(853);
        if room < 2.6 || choice > 0.61 {
            return;
        }
        let w = home.p.width;
        let at = |width: f32, depth: f32| {
            vec3(
                home.front.x + home.side * ((w - width) * 0.5 - 0.23),
                0.,
                end - depth * 0.5,
            )
        };
        if home.wealth == 3 {
            if room > 4.12 && choice < 0.30 {
                let width = (w * 0.49).min(6.73);
                let q = at(width, 3.76);
                self.block(q, vec3(width, 0.15, 3.76), WHITE, PLASTER, STREET);
                self.block(
                    q + Vec3::Y * 0.14,
                    vec3(width - 0.59, 0.027, 3.17),
                    color(0x3ca2ab),
                    GLASS,
                    STREET,
                );
            }
        } else if room > 3.58 && choice < 0.29 {
            let q = at(2.83, 2.39);
            self.block(q, vec3(2.83, 2.14, 2.39), home.wood, TIMBER, BLOCK);
            self.front_gable(
                q + Vec3::Y * 2.14,
                vec3(3.15, 0.63, 2.73),
                home.p.tile,
                SEAM,
                BLOCK,
            );
            self.block(
                q + vec3(0., 0., -1.21),
                vec3(1.37, 1.98, 0.09),
                home.p.accent,
                TIMBER,
                STREET,
            );
        } else {
            let length = room.min(3.63);
            for dx in [-0.73, 0.73] {
                let q = at(2.48, length) + Vec3::X * dx;
                self.block(q, vec3(1.02, 0.25, length), home.wood, TIMBER, STREET);
                self.block(
                    q + Vec3::Y * 0.24,
                    vec3(0.88, 0.28, length - 0.16),
                    color(0x6c8335),
                    HEDGE,
                    CLOSE,
                );
            }
        }
    }
}
