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
    pub fn label(self, lot: &Lot) -> String {
        if lot.stage <= 1 {
            return if lot.shared() <= 1 {
                self.title()
            } else {
                format!("{} · Cottage {}", self.title(), self.unit + 1)
            };
        }
        let (x, z, _) = grid(lot);
        format!(
            "{} · Apt {}{:02}",
            self.title(),
            1 + self.unit / (x * z),
            1 + self.unit % (x * z)
        )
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

struct Site {
    name: String,
    frame: Frame,
    w: i16,
    d: i16,
    start: i16,
    end: i16,
    rear: i16,
    levels: u8,
    door: i16,
    left: bool,
    roof: Roof,
}

impl Site {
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
            base: base + if flat { 0.15 } else { 0.39 },
            rise: p.floor_height,
            flat,
            storey,
        };
        let door = start + ((entry * w as f32).floor() as i16).clamp(0, w - 1);
        let roof = parts
            .iter()
            .find_map(|p| match p.shape {
                Shape::Hip => Some(Roof::Hip),
                Shape::Gable => Some(Roof::Gable),
                Shape::Gambrel => Some(Roof::Gambrel),
                _ => None,
            })
            .unwrap_or(Roof::Flat);
        Self {
            name: name.into(),
            frame,
            w,
            d,
            start,
            end,
            rear,
            levels: floors,
            door,
            left,
            roof,
        }
    }
}

impl House {
    pub fn generate(
        lot: &Lot,
        a: Address,
        land: &Land,
        parts: &[Piece],
        members: usize,
    ) -> Result<Self, &'static str> {
        let site = Site::measure(lot, a, land, parts);
        let seed = hash(lot.seed ^ a.unit.rotate_left(16));
        let mut last = "No room";
        for attempt in 0..4 {
            let mut house = Self::draw_plan(&site, seed, attempt);
            house.furnish(&site, seed, lot.wealth, members, attempt);
            if let Err(e) = house.check() {
                last = e;
                continue;
            }
            let routes = Routes::new(&house);
            match routes
                .inspect(&house)
                .and_then(|_| routes.essentials(&house))
            {
                Ok(()) => return Ok(house),
                Err(e) => last = e,
            }
        }
        Err(last)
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
            roof_finish: [17, 18, 7, 5][seed as usize % 4],
            siding: [0, 1, 2, 3, 9, 13, 19][seed as usize % 7],
            altered: false,
            items: Vec::new(),
            next: 1,
            levels: Vec::new(),
            design: s.name.clone(),
        };
        let left = s.start;
        let right = s.start + s.w;
        let stairs_x = if s.door - left >= s.w / 2 {
            left
        } else {
            right - 1
        };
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
                if axis > 0 && axis < span - 1 && axis % 3 == 1 {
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
                    if attempt == 0 && (s.levels == 1 || divider >= 5) {
                        let mut lo = if flip { left } else { wall_x };
                        let mut hi = if flip { wall_x } else { right };
                        if s.levels > 1 {
                            if stairs_x == lo {
                                lo += 1
                            } else {
                                hi -= 1;
                            }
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
            } else if attempt == 0 && s.w >= 7 {
                let x = left + s.w / 2;
                for z in 0..back {
                    level.set(
                        Edge::down(x, z),
                        if z == divider - 1 {
                            Face::Door
                        } else {
                            Face::Wall
                        },
                        9,
                    );
                }
            }
        }
        plan
    }

    fn furnish(&mut self, s: &Site, seed: u32, wealth: u8, members: usize, attempt: u8) {
        use Product::*;
        let (l, r, d) = (s.start * 2, (s.start + s.w) * 2, s.d * 2);
        let upper = s.levels - 1;
        let stair_left = s.door - s.start >= s.w / 2;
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
        let mut place =
            |product: Product,
             zone: [i16; 4],
             corner: usize,
             turn: u8,
             level: u8,
             finish: u8|
             -> bool { self.fit_item(product, zone, corner, turn, level, finish) };
        let side = usize::from(flip);
        let bath = if attempt >= 3 { room } else { bathroom };
        place(if simple { Rinse } else { Rain }, bath, 2 + side, 2, 0, 13);
        place(if simple { WC } else { Flush }, bath, 3 - side, 2, 0, 19);
        let kitchen = if s.levels > 1 {
            usize::from(stair_left)
        } else {
            usize::from(s.left)
        };
        let (near, far) = if kitchen == 0 { (0, 1) } else { (1, 0) };
        let along = if near == 0 { 3 } else { 1 };
        let cold = if simple { Icebox } else { Cooler };
        let oven = if simple { Ring } else { Roast };
        if !place(cold, living, near, along, 0, 19) {
            place(cold, room, near, 0, 0, 1);
        }
        if !place(oven, living, near, along, 0, 17) {
            place(oven, room, far, 0, 0, 17);
        }
        let mut remaining = members.max(1);
        for k in 0..members.max(1) {
            let main = k == 0 && remaining > 1 && s.w >= 7 && attempt < 2;
            let product = if main {
                if wealth == 3 { Queen } else { Sleigh }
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
            if place(product, bedroom, corner, 2, upper, finish) {
                remaining = remaining.saturating_sub(if main { 2 } else { 1 });
            } else if place(Folding, room, corner, 2, upper, finish) {
                remaining -= 1;
            } else if k == 0 {
                place(Trundle, room, corner, 0, 0, finish);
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
        place(Wash, bath, side, 0, 0, 19);
        place(
            if simple { Basin } else { FarmSink },
            living,
            near,
            along,
            0,
            wood,
        );
        place(
            if simple { Birch } else { Block },
            living,
            near,
            along,
            0,
            wood,
        );
        let couch = if simple {
            StudioSofa
        } else if wealth == 2 {
            Porto
        } else {
            Parkside
        };
        let seat_turn = if far == 1 { 1 } else { 3 };
        if !place(couch, living, far, seat_turn, 0, textile) {
            place(BookNook, living, far, seat_turn, 0, textile);
        }
        let center = [l + 2, 2, r - 2, split];
        let table = if s.w >= 9 { FarmTable } else { Lunch };
        place(table, center, 0, 0, 0, wood);
        let dining = if near == 0 {
            [l + 2, 1, l + (r - l) / 2, split]
        } else {
            [l + (r - l) / 2, 1, r - 2, split]
        };
        place(Slat, dining, 2, 2, 0, wood);
        place(Slat, dining, 3, 2, 0, wood);
        let desk = if wealth > 1 { Terminal } else { Type };
        place(desk, room, side, 0, upper, wood);
        place(
            if simple { Library } else { Atlas },
            room,
            3 - side,
            2,
            upper,
            wood,
        );
        place(
            if simple { Drawer } else { Shaker },
            bedroom,
            side,
            0,
            upper,
            wood,
        );
        place(Step, bedroom, 3 - side, 2, upper, wood);
        place(CabinTV, living, far + 2, 2, 0, 17);
        place(if simple { Cone } else { Tripod }, living, far, 0, 0, 0);
        place(Pothos, room, side, 0, 0, 9);
        place(
            if simple { Stripe } else { Parade },
            center,
            1,
            0,
            0,
            textile,
        );
        place(GlobeLight, center, 0, 0, 0, 19);
        if upper > 0 {
            place(Rattan, center, 1, 0, upper, 0);
        }
        if s.w >= 7 && s.d >= 7 {
            place(
                [Strings, Paint, Check, Crayon, Mat, Keys][seed as usize % 6],
                room,
                3,
                2,
                upper,
                wood,
            );
            place(Palm, room, 3, 2, 0, 10);
            place(Valley, room, 3, 2, upper, textile);
            place(Towels, bath, 2, 2, 0, 0);
        }
        if s.rear >= 2 {
            let rear = [l, d, r, d + s.rear * 2];
            place(Market, rear, 2, 2, 0, wood);
            place(Picnic, rear, 3, 2, 0, wood);
        }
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
                    let dx = if corner % 2 == 0 {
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
            if self
                .items
                .iter()
                .any(|other| other.form().place() == place && i.cells().any(|p| other.covers(p)))
            {
                continue;
            }
            self.items.push(i);
            let nav = Routes::new(self);
            let ok = nav.inspect(self).is_ok()
                && self.items.iter().all(|i| {
                    !matches!(i.form().place(), Place::Floor | Place::Top)
                        || !nav.near(i.id).is_empty()
                });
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
