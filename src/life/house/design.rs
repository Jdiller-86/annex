//! Fit the plan to the occupied shell, then furnish by access and room.
//! The site, setback, elevation, pattern book, mirror and door bay are read
//! from the constructed street. They are never rolled again on entry.
use super::*;
use crate::{
    city::Zone,
    land::{Land, chunk_index, hash},
    mesh::{Piece, Shape},
    scene::Scene,
};
use glam::Vec3Swizzles;
mod bedrooms;
mod projection;
use bedrooms::Suites;

fn grid(lot: &Lot) -> (u32, u32, u32) {
    if lot.stage <= 1 {
        return (lot.shared() as u32, 1, 1);
    }
    let p = lot.plan();
    let floors = p.floors;
    let columns = (p.width / 8.6).round().clamp(1., 12.) as u32;
    let rows = (p.depth / 9.4).round().clamp(1., 12.) as u32;
    (columns, rows, floors)
}

impl Address {
    pub fn units(lot: &Lot) -> u32 {
        if lot.zone != Zone::Housing
            || lot.stage == 0
            || lot.occupied == 0
            || lot.age < lot.build_steps()
        {
            return 0;
        }
        let (x, z, f) = grid(lot);
        (x * z * f).min(lot.occupied)
    }
    pub fn residents(self, lot: &Lot) -> usize {
        let n = Self::units(lot).max(1);
        let available = lot.occupied.saturating_sub(lot.tenants());
        if lot.stage <= 1 {
            let rooms = lot
                .homes()
                .nth(self.unit as usize)
                .map_or(1, |h| h.plan().capacity);
            return (lot.occupied.div_ceil(n).min(rooms).min(available).min(6)) as usize;
        }
        (lot.occupied / n + u32::from(self.unit < lot.occupied % n))
            .min(available)
            .min(6) as usize
    }
    pub fn door(self, lot: &Lot) -> String {
        if lot.stage <= 1 {
            return format!("Cottage {}", self.unit + 1);
        }
        let (x, z, _) = grid(lot);
        let (floor, n) = (1 + self.unit / (x * z), 1 + self.unit % (x * z));
        if x * z >= 100 {
            format!("Apt {floor}-{n:03}")
        } else {
            format!("Apt {floor}{n:02}")
        }
    }
    pub fn label(self, lot: &Lot) -> String {
        if lot.stage <= 1 && lot.shared() <= 1 {
            self.title()
        } else {
            format!("{} · {}", self.title(), self.door(lot))
        }
    }
    pub fn pieces<'a>(&self, scene: &'a Scene, id: usize) -> &'a [Piece] {
        let c = &scene.chunks[chunk_index(self.at)];
        let mut n = 0;
        for run in &c.lot_runs {
            if run.id == id {
                return &c.buildings[n..n + run.length];
            }
            n += run.length;
        }
        &[]
    }
}

#[derive(Clone, Copy)]
struct Palette {
    seed: u32,
    wealth: u8,
    wood: u8,
    textile: u8,
}
impl Palette {
    fn pick<T: Copy>(self, array: &[T], n: u32) -> T {
        array[hash(self.seed ^ n.wrapping_mul(7297)) as usize % array.len()]
    }
    fn next(self, n: usize) -> Self {
        if n == 0 {
            return self;
        }
        let seed = hash(self.seed ^ n as u32);
        Self {
            seed,
            textile: self.pick(&[9, 10, 11, 13, 14, 15, 16, 20, 21, 23, 24], seed),
            ..self
        }
    }
}

struct Site {
    name: String,
    frame: Frame,
    w: i16,
    d: i16,
    start: i16,
    end: i16,
    rear: i16,
    bays: Option<[i16; 2]>,
    levels: u8,
    door: i16,
    left: bool,
    roof: Roof,
    roof_finish: u8,
    siding: u8,
}

impl Site {
    fn stairs_x(&self) -> i16 {
        if self.door - self.start >= self.w / 2 {
            self.start
        } else {
            self.start + self.w - 1
        }
    }

    fn measure(lot: &Lot, a: Address, land: &Land, parts: &[Piece]) -> Self {
        let flat = lot.stage > 1;
        let cottage = (!flat).then(|| lot.homes().nth(a.unit as usize)).flatten();
        let unit = cottage.as_ref().unwrap_or(lot);
        let p = unit.plan();
        let (columns, rows, _) = grid(lot);
        let storey = if flat { a.unit / (columns * rows) } else { 0 };
        let parcel = unit.parcel;
        let level = crate::construction::surface(land, lot.parcel);
        let base = level + p.floor_height * storey as f32;
        let floor_mark = base + 1.05;
        let shell = parts
            .iter()
            .filter(|part| {
                if flat {
                    matches!(part.mount, crate::mesh::Mount::Drawing(_))
                        && part.data.origin[1] <= floor_mark
                        && part.data.origin[1] + part.data.scale[1] > floor_mark
                } else {
                    part.shape == Shape::Shell
                        && parcel.contains(Vec3::from_slice(&part.data.origin).xz(), 0.01)
                }
            })
            .max_by_key(|part| (part.data.scale[0] * part.data.scale[2] * 100.) as u32);
        let (name, entry, left) = shell.and_then(crate::architecture::dwelling).unwrap_or((
            if flat {
                "Courtyard flat"
            } else {
                "Garden house"
            },
            0.5,
            unit.seed % 2 == 0,
        ));
        let mut center = parcel.pos;
        let mut span = vec2(p.width, p.depth);
        let mut floors = if flat { 1 } else { p.floors.min(2) as u8 };
        if let Some(piece) = shell {
            center = Vec3::from_slice(&piece.data.origin).xz();
            span = vec2(piece.data.scale[0], piece.data.scale[2]);
            if !flat {
                floors = if piece.data.scale[1] > 5. { 2 } else { 1 };
            }
        }
        let u = Vec2::from_angle(parcel.yaw);
        if flat {
            let col = a.unit % columns;
            let row = (a.unit / columns) % rows;
            let cell = span / vec2(columns as f32, rows as f32);
            let offset = cell * vec2(col as f32 + 0.5, row as f32 + 0.5) - span * 0.5;
            span = cell.max(Vec2::splat(6.)).min(Vec2::splat(14.));
            center += u.rotate(offset);
        }
        let w = (span.x.round() as i16).clamp(6, 28);
        let d = (span.y.round() as i16).clamp(6, 28);
        let scale = (span / vec2(w as f32, d as f32)).clamp(Vec2::splat(0.79), Vec2::splat(1.22));
        let span = vec2(w as f32, d as f32) * scale;
        let gap = (parcel.size - span) * 0.5;
        let middle = parcel.local(center);
        let margin = |gap: f32, s: f32, cap: i16| {
            if flat {
                0
            } else {
                (((gap - 1.) / s).floor() as i16).clamp(0, cap)
            }
        };
        let start = margin(gap.x + middle.x, scale.x, 5);
        let end = margin(gap.x - middle.x, scale.x, 5);
        let rear = margin(gap.y - middle.y, scale.y, 9);
        let at = center - u.rotate(span * 0.5 + vec2(start as f32 * scale.x, 0.));
        let frame = Frame {
            origin: at,
            yaw: parcel.yaw,
            scale,
            // Use the fitted sill, which can be metres below the high corner
            // of a split lot. The same landing then meets either envelope.
            base: if flat {
                base + 0.15
            } else {
                shell.map_or(base + 0.14, |p| p.data.origin[1] + 0.143)
            },
            rise: p.floor_height,
            flat,
            storey,
        };
        let door = start + ((entry * w as f32).floor() as i16).clamp(0, w - 1);
        // Start the palette at the closest swatch on this building.
        // A random colour here made switching tabs appear to repaint it.
        let swatch = |part: &Piece| {
            let color = Vec3::from_slice(&part.data.color);
            (0..FINISHES.len() as u8)
                .min_by_key(|&i| {
                    (crate::life::model::finish(i)
                        .color()
                        .distance_squared(color)
                        * 100000.) as u32
                })
                .unwrap()
        };
        let primary = House::roof_at(parts, center);
        let roof = match primary {
            Some(p) => match p.shape {
                Shape::Hip | Shape::Mansard => Roof::Hip,
                Shape::Gambrel => Roof::Gambrel,
                Shape::ShedRoof => Roof::Shed,
                _ if (p.data.origin[3] - parcel.yaw).sin().abs() > 0.7 => Roof::Front,
                _ => Roof::Gable,
            },
            None => Roof::Flat,
        };
        Self {
            name: name.into(),
            frame,
            w,
            d,
            start,
            end,
            rear,
            bays: shell
                .filter(|_| !flat)
                .map(crate::architecture::dwelling_bays),
            levels: floors,
            door,
            left,
            roof,
            roof_finish: primary.map_or(18, swatch),
            siding: shell.map_or(1, swatch),
        }
    }
}

impl House {
    // Several cottages, outbuildings and cross gables share a lot run.
    // Find the main ridge of this home, not the first roof in the batch.
    pub(in crate::life) fn roof_at(parts: &[Piece], center: Vec2) -> Option<&Piece> {
        parts
            .iter()
            .filter(|p| {
                matches!(
                    p.shape,
                    Shape::Hip
                        | Shape::Gable
                        | Shape::Gambrel
                        | Shape::Dutch
                        | Shape::Jerkinhead
                        | Shape::Mansard
                        | Shape::Saltbox
                        | Shape::ShedRoof
                ) && Vec3::from_slice(&p.data.origin)
                    .xz()
                    .distance_squared(center)
                    < 1.0
            })
            .max_by_key(|p| (p.data.scale[0] * p.data.scale[2] * 100.) as u32)
    }
    pub fn generate(
        lot: &Lot,
        a: Address,
        land: &Land,
        parts: &[Piece],
        members: usize,
    ) -> Result<Self, &'static str> {
        let site = Site::measure(lot, a, land, parts);
        let projection = projection::Front::measure(&site, parts);
        let seed = hash(lot.seed ^ a.unit.rotate_left(16));
        let mut last = "No room";
        let mut fallback = None;
        for attempt in 0..4 {
            let mut house = Self::draw_plan(&site, seed, attempt);
            let suites = (attempt == 0)
                .then(|| Suites::plan(&site, members, a.starting_family(lot, members).0));
            if let Some(plan) = &suites {
                plan.draw(&mut house, &site);
            }
            house.furnish(&site, seed, lot.wealth, members, attempt, suites.as_ref());
            if let Some(front) = projection {
                for move_furniture in [true, false] {
                    let mut expanded = house.clone();
                    front.extend(&mut expanded, move_furniture);
                    expanded.decorate(seed);
                    if expanded.validate_layout().is_ok() {
                        return Ok(expanded);
                    }
                }
            }
            if fallback.is_some() {
                continue;
            }
            house.decorate(seed);
            if let Err(e) = house.validate_layout() {
                last = e;
                continue;
            }
            if projection.is_none() {
                return Ok(house);
            }
            // Keep the best complete plan in reserve, then try the other
            // room layouts before giving up on an irregular return.
            fallback = Some(house);
        }
        fallback.ok_or(last)
    }

    fn validate_layout(&self) -> Why {
        self.check()?;
        let routes = Routes::new(self);
        routes.inspect(self)?;
        if self.items.iter().any(|i| {
            matches!(i.form().place(), Place::Floor | Place::Top) && routes.near(i.id).is_empty()
        }) {
            return Err("Leave space to use the furniture");
        }
        routes.essentials(self)
    }
    fn draw_plan(s: &Site, seed: u32, attempt: u8) -> Self {
        let width = s.start + s.w + s.end;
        let depth = s.d + s.rear;
        let entry = Edge::across(s.door, 0);
        let mut plan = Self {
            frame: s.frame,
            width,
            depth,
            entry,
            roof: s.roof,
            roof_finish: s.roof_finish,
            siding: s.siding,
            altered: false,
            finishes: None,
            items: Vec::new(),
            next: 1,
            levels: Vec::new(),
            design: s.name.clone(),
        };
        let left = s.start;
        let right = s.start + s.w;
        let stairs_x = s.stairs_x();
        let flip = if s.levels > 1 {
            stairs_x == left
        } else {
            s.left ^ (attempt % 2 == 1)
        };
        let back = s.d;
        let divider = (back * 3 / 5).clamp(3, back - 3);
        for n in 0..s.levels {
            let mut l = Level::empty((width * depth) as usize);
            for z in 0..back {
                for x in left..right {
                    let id = plan.index(x, z).unwrap();
                    l.floor[id] = if n == 0 {
                        1 + (seed % 5) as u8
                    } else {
                        [2, 11, 12][seed as usize % 3]
                    };
                }
            }
            plan.levels.push(l);
            plan.enclose(n);
            let level = &mut plan.levels[n as usize];
            let color = [0, 1, 2, 9, 13, 19][seed as usize % 6];
            for w in &mut level.walls {
                let axis = if w.edge.vertical {
                    w.edge.z
                } else {
                    w.edge.x - left
                };
                let span = if w.edge.vertical { back } else { s.w };
                // Place the real bays on the nearest metre mark. This keeps
                // a whole end window from going missing when work begins.
                let pane = if let Some(bays) = s.bays {
                    let count = bays[w.edge.vertical as usize];
                    (0..count).any(|b| (2 * b + 1) * span / (2 * count) == axis)
                } else {
                    axis > 0 && axis < span - 1 && axis % 3 == 1
                };
                if pane {
                    w.face = Face::Window;
                }
                w.color = color;
            }
            if n == 0 {
                level.set(entry, Face::Door, color);
                if s.rear > 0 {
                    level.set(Edge::across(left + s.w / 2, back), Face::GlassDoor, color);
                }
                if s.levels > 1 {
                    level.stairs.push(Flight {
                        x: stairs_x,
                        z: 1,
                        turn: 0,
                    });
                }
                if attempt < 3 {
                    let b = if s.w >= 9 && back >= 8 { 3 } else { 2 };
                    let bx = if flip { right - b } else { left };
                    let wall_x = if flip { bx } else { bx + b };
                    for x in bx..bx + b {
                        for z in divider..back {
                            level.floor[(z * width + x) as usize] = [6, 7, 10][seed as usize % 3];
                        }
                        let door = if flip { bx } else { bx + b - 1 };
                        level.set(
                            Edge::across(x, divider),
                            if x == door { Face::Door } else { Face::Wall },
                            13,
                        );
                    }
                    for z in divider..back {
                        level.set(Edge::down(wall_x, z), Face::Wall, 13);
                    }
                    if attempt == 0 && s.levels > 1 && divider >= 5 {
                        let mut lo = if flip { left } else { wall_x };
                        let mut hi = if flip { wall_x } else { right };
                        if stairs_x == lo {
                            lo += 1
                        } else {
                            hi -= 1;
                        }
                        let passage = if flip { hi - 1 } else { lo };
                        for x in lo..hi {
                            level.set(
                                Edge::across(x, divider),
                                if x == passage { Face::Door } else { Face::Wall },
                                0,
                            );
                        }
                    }
                }
            }
        }
        plan
    }

    fn furnish(
        &mut self,
        s: &Site,
        seed: u32,
        wealth: u8,
        members: usize,
        attempt: u8,
        suites: Option<&Suites>,
    ) {
        use Product::*;
        let (l, r, d) = (s.start * 2, (s.start + s.w) * 2, s.d * 2);
        let upper = s.levels - 1;
        let stair_left = s.stairs_x() == s.start;
        let flip = if s.levels > 1 {
            stair_left
        } else {
            s.left ^ (attempt % 2 == 1)
        };
        let split = (s.d * 3 / 5).clamp(3, s.d - 3) * 2;
        let bath_w = if s.w >= 9 && s.d >= 8 { 6 } else { 4 };
        let (b0, b1) = if flip {
            (r - bath_w, r)
        } else {
            (l, l + bath_w)
        };
        let bathroom = [b0, split, b1, d];
        let room = [l, 0, r, d];
        let living = [l, 0, r, split];
        let bedroom = if upper == 0 && attempt < 3 {
            if flip {
                [l, split, b0, d]
            } else {
                [b1, split, r, d]
            }
        } else {
            room
        };
        let simple = wealth == 1 || attempt >= 2;
        let wood = [2, 5, 6, 8, 1, 17][seed as usize % 6];
        let textile = [9, 10, 11, 13, 15, 16, 20, 21, 23, 24][(seed >> 4) as usize % 10];
        let palette = Palette {
            seed,
            wealth,
            wood,
            textile,
        };
        let side = usize::from(flip);
        let bath = if attempt >= 3 { room } else { bathroom };
        self.fit_item(if simple { Rinse } else { Rain }, bath, 2 + side, 2, 0, 13);
        self.fit_item(if simple { WC } else { Flush }, bath, 3 - side, 2, 0, 19);
        let kitchen = if s.levels > 1 {
            usize::from(stair_left)
        } else {
            usize::from(s.left)
        };
        let (near, far) = if kitchen == 0 { (0, 1) } else { (1, 0) };
        let along = if near == 0 { 3 } else { 1 };
        let cold = if simple && s.w * s.d < 72 {
            Icebox
        } else if wealth > 1 && seed.is_multiple_of(3) {
            Retro
        } else {
            Cooler
        };
        let oven = if simple {
            Ring
        } else {
            palette.pick(&[Roast, Induct, Enamel], 29)
        };
        if !self.fit_item(cold, living, near, along, 0, 19) {
            self.fit_item(cold, room, near, 0, 0, 1);
        }
        if !self.fit_item(oven, living, near, along, 0, 17) {
            self.fit_item(oven, room, far, 0, 0, 17);
        }
        let mut remaining = suites.map_or_else(|| members.max(1), |s| s.beds(self, palette));
        let overflow = remaining;
        for k in 0..overflow {
            let paired = remaining > 1;
            let product = if paired {
                Tower
            } else if simple {
                Folding
            } else if k == 0 {
                Single
            } else {
                Little
            };
            let corner = 2 + if k % 2 == 0 { 1 - side } else { side };
            let finish = if k == 0 {
                textile
            } else {
                [3, 9, 13, 24][(k + seed as usize) % 4]
            };
            if self.fit_item(product, bedroom, corner, 2, upper, finish) {
                remaining = remaining.saturating_sub(if paired { 2 } else { 1 });
            } else if self.fit_item(Folding, room, corner, 2, upper, finish) {
                remaining -= 1;
            } else if k == 0 {
                self.fit_item(Trundle, room, corner, 0, 0, finish);
                break;
            } else {
                break;
            }
            if remaining == 0 {
                break;
            }
        }
        if attempt == 3 {
            return;
        }
        self.fit_item(Wash, bath, side, 0, 0, 19);
        self.fit_item(
            if simple {
                Basin
            } else {
                palette.pick(&[FarmSink, Belfast, Prepsink], 30)
            },
            living,
            near,
            along,
            0,
            wood,
        );
        self.fit_item(
            if simple {
                palette.pick(&[Birch, Tenement, Scullery], 31)
            } else {
                palette.pick(&[Block, Marbled, Nordic], 31)
            },
            living,
            near,
            along,
            0,
            wood,
        );
        let rear_room = if flip {
            [l, split, b0, d]
        } else {
            [b1, split, r, d]
        };
        let lounge = if upper > 0 { rear_room } else { living };
        let lounge_bias = if upper > 0 {
            [0.55, 0.6]
        } else {
            [far as f32, 0.52]
        };
        let dining_bias = if upper > 0 {
            [0.5, 0.63]
        } else if near == 0 {
            [0.32, 0.69]
        } else {
            [0.68, 0.69]
        };
        let bench = match wealth {
            1 => palette.pick(&[StudioSofa, Loam, Penny, Tartan, Settle], 32),
            2 => palette.pick(&[Porto, Dune, Oxblood, Chintz, Futon], 32),
            _ => palette.pick(&[Parkside, Crescent, Foundry, Harbour, Halfmoon], 32),
        };
        let chair = if simple {
            palette.pick(&[Slat, SideChair, Crossback, Reed], 33)
        } else {
            palette.pick(&[Upholstered, Camelchair, Bouclechair, Windsor], 33)
        };
        let rug = if upper > 0 {
            palette.pick(&[Parade, Tribal, Persian, Floralrug, Gallerycarpet], 34)
        } else {
            palette.pick(&[Trellisrug, Checker, Ombre, Braidround], 34)
        };
        let screen = if simple { CabinTV } else { Vision };
        // Aim a settee at a television across a real circulation space.
        // The low table shares the rug. Keep the set together on rotation.
        let corner_turn = if near == 0 { 1 } else { 3 };
        let group = [
            (bench, 0, 0, 0, textile),
            (screen, 1, 6, 2, 17),
            (rug, 0, 2, 0, palette.pick(&[0, 9, 13, 19, 22], 35)),
            (
                palette.pick(&[Cabin, Hairpin, Raft, Bendtable], 36),
                1,
                3,
                0,
                wood,
            ),
            (Volumes, 1, 3, 0, 15),
        ];
        if !self.vignette(lounge, lounge_bias, 0, corner_turn, &group) {
            let compact = [
                (StudioSofa, 0, 0, 0, textile),
                (CabinTV, 0, 4, 2, 17),
                (Stripe, 0, 2, 0, wood),
            ];
            if !self.vignette(lounge, lounge_bias, 0, 0, &compact) {
                self.fit_item(BookNook, lounge, far, corner_turn, 0, textile);
                self.fit_item(CabinTV, lounge, near + 2, 2, 0, 17);
            }
        }
        let table = if wealth == 3 {
            palette.pick(&[Sol, Slate, Floating], 37)
        } else {
            palette.pick(&[FarmTable, Sawhorse, Gather], 37)
        };
        let dinner = [
            (table, 0, 1, 0, wood),
            (chair, 0, 0, 0, textile),
            (chair, 3, 0, 0, textile),
            (chair, 0, 3, 2, textile),
            (chair, 3, 3, 2, textile),
            (Fruits, 1, 1, 0, wood),
            (Rattan, 1, 1, 0, 2),
        ];
        let large = members >= 5
            && self.vignette(
                living,
                dining_bias,
                0,
                0,
                &[
                    (Banquet, 0, 1, 0, wood),
                    (chair, 0, 0, 0, textile),
                    (chair, 2, 0, 0, textile),
                    (chair, 5, 0, 0, textile),
                    (chair, 0, 3, 2, textile),
                    (chair, 3, 3, 2, textile),
                    (chair, 5, 3, 2, textile),
                    (Tulips, 2, 1, 0, 13),
                    (Linear, 1, 1, 0, 17),
                ],
            );
        if !large && !self.vignette(living, dining_bias, 0, 0, &dinner) {
            let pair = [
                (Lunch, 0, 1, 0, wood),
                (chair, 0, 0, 0, textile),
                (chair, 1, 3, 2, textile),
                (Wax, 0, 1, 0, 9),
            ];
            self.vignette(living, dining_bias, 0, 0, &pair);
        }
        if upper > 0 && s.w >= 7 && s.d >= 8 {
            let stool = palette.pick(&[Stool, Velvet, Bucketstool, Canestool], 38);
            self.vignette(
                living,
                [if near == 0 { 0.3 } else { 0.7 }, 0.32],
                0,
                along,
                &[
                    (palette.pick(&[Prep, Taverna, Trolley], 39), 0, 0, 0, wood),
                    (Kettle, 0, 0, 0, 3),
                    (stool, 0, 2, 2, textile),
                    (stool, 2, 2, 2, textile),
                ],
            );
            self.fit_item(Larder, living, 2 + near, 2, 0, wood);
        }
        if let Some(s) = suites {
            s.finish(self, palette);
        } else {
            self.fit_item(Type, bedroom, side, 0, upper, wood);
            self.fit_item(Library, bedroom, 3 - side, 2, upper, wood);
            self.fit_item(Shaker, bedroom, side, 0, upper, wood);
            self.vignette(bedroom, [0.48, 0.306], upper, 0, &[(Stripe, 0, 0, 0, wood)]);
            self.vignette(bedroom, [0.5, 0.7], upper, 0, &[(GlobeLight, 0, 0, 0, 19)]);
        }
        if s.w >= 7 && s.d >= 7 {
            self.fit_item(
                palette.pick(&[Palm, Monstera, Bamboopot], 40),
                lounge,
                3,
                2,
                0,
                10,
            );

            self.fit_item(Towels, bath, 2, 2, 0, 0);
            self.fit_item(Mirror, bath, side, 0, 0, wood);
            self.fit_item(Hamper, bath, 1 - side, 0, 0, 9);
            if upper > 0 {
                self.fit_item(Atlas, lounge, 2 + side, 2, 0, wood);
                self.fit_item(
                    if simple { BookNook } else { Sable },
                    lounge,
                    near,
                    0,
                    0,
                    textile,
                );
                self.fit_item(
                    palette.pick(&[Landscape, Wavesart, Nightcity, Fieldart], 41),
                    lounge,
                    2 + side,
                    2,
                    0,
                    13,
                );
                // Provide a place to put down post and keys by the entrance
                // without placing the console on the front door's swing.
                self.vignette(
                    living,
                    [0.5, 0.],
                    0,
                    0,
                    &[
                        (palette.pick(&[Rope, Fluted, Demilune], 42), 0, 0, 0, wood),
                        (palette.pick(&[Celadon, Daffodils, Tulips], 43), 0, 0, 0, 13),
                        (Stackbowls, 2, 0, 0, wood),
                    ],
                );
                if s.w * s.d >= 84 {
                    self.fit_item(
                        palette.pick(&[Steam, Laundry], 44),
                        bath,
                        1 - side,
                        0,
                        0,
                        19,
                    );
                    self.fit_item(
                        palette.pick(&[Clock, Cuckoo, Starclock], 45),
                        living,
                        far,
                        0,
                        0,
                        wood,
                    );
                    self.fit_item(
                        palette.pick(&[Jelly, Curio, Hutch], 46),
                        living,
                        near + 2,
                        2,
                        0,
                        wood,
                    );
                    self.fit_item(
                        palette.pick(&[Rubberpot, Fiddle, Snakeplant], 47),
                        living,
                        3 - near,
                        2,
                        0,
                        wood,
                    );
                    self.vignette(bath, [0.5, 0.48], 0, 1, &[(Archrug, 0, 0, 0, 0)]);
                    self.vignette(
                        lounge,
                        [0.88, 0.24],
                        0,
                        1,
                        &[
                            (Ledge, 0, 0, 0, wood),
                            (Transistor, 0, 0, 0, 17),
                            (Leaningbooks, 2, 0, 0, textile),
                        ],
                    );
                }
            }
        }
        self.fit_item(if simple { Cone } else { Tripod }, lounge, far, 0, 0, 0);
        self.fit_item(Pothos, living, side, 0, 0, 9);
        self.fit_item([Hooks, Hall][seed as usize % 2], living, far, 0, 0, wood);
        self.fit_item(Memo, living, far + 2, 2, 0, 2);
        self.vignette(lounge, [0.5, 0.66], 0, 0, &[(GlobeLight, 0, 0, 0, 19)]);
        self.vignette(bath, [0.5, 0.55], 0, 0, &[(GlobeLight, 0, 0, 0, 19)]);

        self.vignette(
            living,
            [if near == 0 { 0.2 } else { 0.8 }, 0.21],
            0,
            0,
            &[(GlobeLight, 0, 0, 0, 19)],
        );
        let door = Spot::new(self.entry.x * 2, 0, 0);
        let mat = Item::new(
            self.next,
            palette.pick(&[Welcome, Starmat, Checkmat], 48),
            door,
            0,
            wood,
        );
        if self.can_place(mat).is_ok()
            && !self
                .items
                .iter()
                .any(|i| i.form().place() == Place::Flat && mat.cells().any(|a| i.covers(a)))
        {
            self.items.push(mat);
            self.next += 1;
        }
        self.top_up(palette);
        self.dress_windows(seed);
        if s.rear >= 2 {
            let rear = [l, d, r, d + s.rear * 2];
            self.fit_item(Market, rear, 2, 2, 0, wood);
            self.fit_item(Picnic, rear, 3, 2, 0, wood);
            self.fit_item(Wildflower, rear, 0, 0, 0, 9);
            if s.rear >= 4 {
                self.fit_item(
                    if seed.is_multiple_of(2) { Sunday } else { Coal },
                    rear,
                    1,
                    0,
                    0,
                    17,
                );
            }
        }
    }
    /// A group and an individual placement must agree on reachability.
    /// Otherwise a single accepted setting can prevent every later addition.
    fn usable(&self) -> bool {
        let nav = Routes::new(self);
        nav.inspect(self).is_ok()
            && self.items.iter().all(|i| {
                !matches!(i.form().place(), Place::Floor | Place::Top) || !nav.near(i.id).is_empty()
            })
    }

    fn fit_item(
        &mut self,
        product: Product,
        zone: [i16; 4],
        corner: usize,
        turn: u8,
        level: u8,
        finish: u8,
    ) -> bool {
        let [left, front, right, back] = zone;
        let mut options = Vec::new();
        for k in [0, 1, 3, 2] {
            let side = (turn + k) % 4;
            let item = Item::new(self.next, product, Spot::default(), side, finish);
            let [w, d] = item.size();
            let [u, v] = direction(side);
            for z in front..=back - d {
                for x in left..=right - w {
                    let a = Spot::new(x, z, level);
                    let candidate = Item {
                        at: Some(a),
                        ..item
                    };
                    let dx = if corner.is_multiple_of(2) {
                        x - left
                    } else {
                        right - x - w
                    };
                    let dz = if corner < 2 { z - front } else { back - z - d };
                    let wall = match side {
                        0 => z == front,
                        1 => x + w == right,
                        2 => z + d == back,
                        _ => x == left,
                    };
                    let towards_center =
                        u * (left + right - 2 * x - w) + v * (front + back - 2 * z - d);
                    let score = dx
                        + dz
                        + i16::from(k != 0) * 5
                        + i16::from(!wall) * 4
                        + i16::from(towards_center < 0) * 4;
                    options.push((score, candidate));
                }
            }
        }
        options.sort_unstable_by_key(|(v, _)| *v);
        let mut tries = 0;
        for (_, i) in options {
            if self.can_place(i).is_err() {
                continue;
            }
            let place = i.form().place();
            // During generation small objects belong on a supporting surface.
            // An unsupported one would share the floor layer with solid items.
            if place == Place::Top && self.top(&i).is_none() {
                continue;
            }
            if self
                .items
                .iter()
                .any(|other| other.form().place() == place && i.cells().any(|p| other.covers(p)))
            {
                continue;
            }
            self.items.push(i);
            if matches!(place, Place::Ceiling | Place::Wall | Place::Flat) {
                self.next += 1;
                return true;
            }
            let ok = self.usable();
            if ok {
                self.next += 1;
                return true;
            }
            self.items.pop();
            tries += 1;
            if tries >= 36 {
                break;
            }
        }
        false
    }
}

// The catalogue uses half-metre cells. A composition is a set of products
// with a shared origin, allowed to turn as a unit without breaking the
// relationship between a chair and its table, or a screen and the settee.
type Component = (Product, i16, i16, u8, u8);
impl House {
    fn vignette(
        &mut self,
        zone: [i16; 4],
        at: [f32; 2],
        level: u8,
        twist: u8,
        items: &[Component],
    ) -> bool {
        let [left, front, right, back] = zone;
        let (mut w, mut d) = (0, 0);
        for &(p, x, z, t, c) in items {
            let [a, b] = Item::new(1, p, Spot::default(), t, c).size();
            w = w.max(x + a);
            d = d.max(z + b);
        }
        let mut candidates = Vec::new();
        for extra in 0..4 {
            let turn = (twist + extra) % 4;
            let (span, rows) = if turn % 2 == 1 { (d, w) } else { (w, d) };
            let dx = right - left - span;
            let dz = back - front - rows;
            let x0 = (at[0] * dx as f32).round() as i16;
            let z0 = (at[1] * dz as f32).round() as i16;
            for j in 0..=dz {
                for i in 0..=dx {
                    let score = (i - x0).abs() + (j - z0).abs() + if extra == 0 { 0 } else { 3 };
                    candidates.push((score, turn, left + i, front + j));
                }
            }
            if items.len() == 1 {
                break;
            }
        }
        candidates.sort_unstable();
        let base = self.items.len();
        let mut tries = 0;
        'next: for (_, turn, x, z) in candidates {
            self.items.truncate(base);
            for &(p, dx, dz, t, c) in items {
                let [a, b] = Item::new(1, p, Spot::default(), t, c).size();
                let (u, v) = match turn {
                    1 => (d - dz - b, dx),
                    2 => (w - dx - a, d - dz - b),
                    3 => (dz, w - dx - a),
                    _ => (dx, dz),
                };
                let at = Spot::new(x + u, z + v, level);
                let id = self.next + (self.items.len() - base) as u32;
                let item = Item::new(id, p, at, (turn + t) % 4, c);
                if self.can_place(item).is_err()
                    || self.items.iter().any(|i| {
                        i.form().place() == item.form().place() && item.cells().any(|p| i.covers(p))
                    })
                {
                    continue 'next;
                }
                if item.form().place() == Place::Top && self.top(&item).is_none() {
                    continue 'next;
                }
                self.items.push(item);
            }
            if self.items[base..]
                .iter()
                .all(|i| matches!(i.form().place(), Place::Ceiling | Place::Wall | Place::Flat))
            {
                self.next += items.len() as u32;
                return true;
            }
            let ok = self.usable();
            if ok {
                self.next += items.len() as u32;
                return true;
            }
            tries += 1;
            if tries >= 36 {
                break;
            }
        }
        self.items.truncate(base);
        false
    }
    fn top_up(&mut self, palette: Palette) {
        use Product::*;
        for i in 0..self.items.len() {
            let table = self.items[i];
            let (obj, swatch) = match table.form() {
                Form::Counter => (
                    if table.id.is_multiple_of(2) {
                        Kettle
                    } else {
                        Drip
                    },
                    17,
                ),
                Form::Dresser => (
                    palette.pick(
                        &[Tulips, Daffodils, Cotton, Bookends, Budvase, Volumes],
                        table.id,
                    ),
                    13,
                ),
                Form::Chest => (Volumes, 6),
                _ => continue,
            };
            for p in table.cells() {
                let q = Item::new(self.next, obj, p, table.turn, swatch);
                if self.can_place(q).is_ok()
                    && !self
                        .items
                        .iter()
                        .any(|i| i.form().place() == Place::Top && i.covers(p))
                {
                    self.items.push(q);
                    self.next += 1;
                    break;
                }
            }
        }
    }
    fn dress_windows(&mut self, seed: u32) {
        use Product::*;
        for (i, floor) in self.levels.iter().enumerate() {
            let l = i as u8;
            for wall in &floor.walls {
                if wall.face != Face::Window || !self.outer(l, wall.edge) {
                    continue;
                }
                let e = wall.edge;
                let [first, second] = e.tiles();
                let before = self.tile(l, first) > 0;
                let [x, z] = if before { first } else { second };
                let (dx, dz, turn) = match (e.vertical, before) {
                    (true, true) => (1, 0, 1),
                    (true, false) => (0, 0, 3),
                    (false, true) => (0, 1, 2),
                    (false, false) => (0, 0, 0),
                };
                let at = Spot::new(x * 2 + dx, z * 2 + dz, l);
                let shade = if seed.is_multiple_of(3) { 13 } else { 0 };
                let item = Item::new(
                    self.next,
                    if self.tile(l, [x, z]) == 7 {
                        Shutters
                    } else {
                        [Drapes, Voile, Romanblind, Floraldrapes][(seed as usize + i) % 4]
                    },
                    at,
                    turn,
                    shade,
                );
                if self.can_place(item).is_ok()
                    && !self.items.iter().any(|other| {
                        matches!(other.form().place(), Place::Wall | Place::Floor)
                            && item.cells().any(|p| other.covers(p))
                    })
                {
                    self.items.push(item);
                    self.next += 1;
                }
            }
        }
    }
}
