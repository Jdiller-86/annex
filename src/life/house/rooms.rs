//! One drawing drives finishes, room recognition and the floor plan. An
//! opening is a threshold for painting, even when people can walk through.
//! Rooms are cheap derived data. No persistent room IDs to lose on a rebuild.
use super::*;
use crate::land::hash;
use std::collections::HashMap;

impl Wall {
    pub fn color_at(&self, eye: Vec2) -> u8 {
        let side = if self.edge.vertical {
            eye.x > self.edge.x as f32
        } else {
            eye.y > self.edge.z as f32
        };
        if side {
            self.reverse.unwrap_or(self.color)
        } else {
            self.color
        }
    }
    pub(super) fn finish(&mut self, c: u8, side: bool, outer: bool) -> i64 {
        let old = *self;
        if outer {
            self.color = c;
            self.reverse = None;
        } else {
            let other = self.reverse.unwrap_or(self.color);
            let pair = if side { (self.color, c) } else { (c, other) };
            self.color = pair.0;
            self.reverse = (pair.0 != pair.1).then_some(pair.1);
        }
        if *self == old { 0 } else { 7 }
    }
}

#[derive(Default)]
pub struct Room {
    pub tiles: Vec<[i16; 2]>,
    /// Wall index, then which side faces the room.
    pub boundary: Vec<(usize, bool)>,
    pub windows: u16,
    pub beds: u8,
    pub(super) toilet: bool,
    cook: bool,
    lounge: bool,
    study: bool,
    kids: bool,
    dining: bool,
    pub decor: u16,
}
impl Room {
    pub fn name(&self) -> &'static str {
        if self.cook && self.beds > 0 {
            "Studio"
        } else if self.toilet && !self.cook && self.beds == 0 {
            "Bath"
        } else if self.cook && self.dining {
            "Kitchen / dining"
        } else if self.cook {
            "Kitchen"
        } else if self.kids && self.beds > 0 {
            "Kids’ room"
        } else if self.beds > 0 {
            "Bedroom"
        } else if self.lounge {
            "Living room"
        } else if self.dining {
            "Dining room"
        } else if self.study {
            "Study"
        } else if self.kids {
            "Playroom"
        } else if self.tiles.len() < 6 {
            "Hall"
        } else {
            "Room"
        }
    }

    fn consider(&mut self, item: &Item) {
        use Form::*;
        let kind = item.form();
        if kind.bed() {
            self.beds = self.beds.saturating_add(1);
        }
        match kind {
            Toilet | Shower | Tub => self.toilet = true,
            Cooker | Fridge => self.cook = true,
            Sofa | Television | Armchair => self.lounge = true,
            Computer | Laptop | Desk => self.study = true,
            Blocks | Teddy | Dollhouse | Playmat | Horse | Drawing | Train => self.kids = true,
            Table | RoundTable => self.dining = true,
            Art | Print | Rug | Carpet | Blinds | Flower | Pot | Vase | Fountain | Fireplace => {
                self.decor += u16::from(item.quality())
            }
            _ => {}
        }
    }
    /// Choose one palette for the home, with coordinated variations for each room.
    fn materials(&self, scheme: usize, n: usize) -> (u8, u8, u8) {
        // main paper, feature wall and floor
        if self.cook && self.beds == 0 {
            [
                (0, 9, 1),
                (1, 15, 5),
                (0, 3, 3),
                (19, 10, 2),
                (13, 1, 4),
                (8, 3, 5),
            ][scheme]
        } else if self.toilet && self.beds == 0 {
            [
                (13, 14, 7),
                (19, 15, 10),
                (0, 9, 6),
                (13, 19, 6),
                (19, 13, 7),
                (1, 10, 10),
            ][scheme]
        } else if self.beds > 0 {
            if self.kids {
                [(13, 15, 11), (22, 24, 12), (9, 13, 13)][(scheme + n) % 3]
            } else {
                [
                    (9, 12, 12),
                    (13, 16, 11),
                    (22, 21, 12),
                    (0, 10, 13),
                    (1, 15, 2),
                    (0, 5, 4),
                ][(scheme + n) % 6]
            }
        } else if self.study && !self.lounge {
            [(2, 7, 1), (9, 10, 3), (1, 12, 4)][scheme % 3]
        } else {
            [
                (0, 10, 3),
                (13, 16, 4),
                (2, 5, 5),
                (9, 10, 1),
                (1, 15, 5),
                (0, 21, 3),
            ][scheme]
        }
    }
}

impl House {
    pub fn rooms(&self, l: u8) -> Vec<Room> {
        let Some(level) = self.levels.get(l as usize) else {
            return Vec::new();
        };
        let walls: HashMap<_, _> = level
            .walls
            .iter()
            .enumerate()
            .map(|(i, w)| (w.edge, i))
            .collect();
        let mut labels = vec![usize::MAX; level.floor.len()];
        let mut result = Vec::new();
        for (n, floor) in level.floor.iter().enumerate() {
            if *floor == 0 || labels[n] != usize::MAX {
                continue;
            }
            let mut space = Room::default();
            let [x, z] = [n as i16 % self.width, n as i16 / self.width];
            labels[n] = result.len();
            space.tiles.push([x, z]);
            let mut read = 0;
            while read < space.tiles.len() {
                let [x, z] = space.tiles[read];
                read += 1;
                for (edge, side) in [
                    (Edge::across(x, z), true),
                    (Edge::down(x, z), true),
                    (Edge::across(x, z + 1), false),
                    (Edge::down(x + 1, z), false),
                ] {
                    if let Some(&i) = walls.get(&edge) {
                        space.boundary.push((i, side));
                        if matches!(level.walls[i].face, Face::Window | Face::GlassDoor)
                            && self.outer(l, edge)
                        {
                            space.windows += 1;
                        }
                    } else {
                        let [a, b] = edge.tiles()[usize::from(!side)];
                        if let Some(k) = self.index(a, b)
                            && level.floor[k] > 0
                            && labels[k] == usize::MAX
                        {
                            labels[k] = result.len();
                            space.tiles.push([a, b]);
                        }
                    }
                }
            }
            result.push(space);
        }
        for item in &self.items {
            if let Some(p) = item.at
                && p.level == l
                && let Some(k) = self.index(p.tile()[0], p.tile()[1])
                && let Some(space) = result.get_mut(labels[k])
            {
                space.consider(item);
            }
        }
        result
    }
    pub fn room(&self, l: u8, t: [i16; 2]) -> Option<Room> {
        self.rooms(l).into_iter().find(|r| r.tiles.contains(&t))
    }

    pub(super) fn room_finish(
        &mut self,
        l: u8,
        t: [i16; 2],
        c: u8,
        walls: bool,
    ) -> Result<i64, &'static str> {
        let room = self.room(l, t).ok_or("Click the floor inside a room")?;
        let mut price = 0;
        if walls {
            if c as usize >= FINISHES.len() {
                return Err("Choose a wall covering");
            }
            for (i, side) in room.boundary {
                let outer = self.outer(l, self.levels[l as usize].walls[i].edge);
                price += self.levels[l as usize].walls[i].finish(c, side, outer);
            }
        } else {
            if c == 0 || c as usize >= SURFACES.len() {
                return Err("Choose a floor finish");
            }
            for [x, z] in room.tiles {
                let i = self.index(x, z).unwrap();
                let old = &mut self.levels[l as usize].floor[i];
                if *old != c {
                    *old = c;
                    price += 9 + (c as i64 % 6) * 2;
                }
            }
        }
        Ok(price)
    }
    pub(super) fn decorate(&mut self, seed: u32) {
        let scheme = (hash(seed ^ 0x2319) as usize) % 6;
        for l in 0..self.levels.len() as u8 {
            // An upstairs window halfway through the treads of a flight
            // is a bad opening. Give the stairwell an uninterrupted wall.
            let stairs: HashSet<_> = self.levels[l as usize]
                .stairs
                .iter()
                .chain(
                    l.checked_sub(1)
                        .into_iter()
                        .flat_map(|k| self.levels[k as usize].stairs.iter()),
                )
                .flat_map(|s| (0..3).map(|j| s.tile(j)))
                .collect();
            for w in &mut self.levels[l as usize].walls {
                if w.face == Face::Window && w.edge.tiles().iter().any(|t| stairs.contains(t)) {
                    w.face = Face::Wall;
                }
            }
            for (n, room) in self.rooms(l).into_iter().enumerate() {
                let (main, accent, floor) = room.materials(scheme, n);
                for &[x, z] in &room.tiles {
                    let index = self.index(x, z).unwrap();
                    self.levels[l as usize].floor[index] = floor;
                }
                let mut runs = HashMap::<(bool, i16, bool), usize>::new();
                let key = |e: Edge, s: bool| (e.vertical, if e.vertical { e.x } else { e.z }, s);
                let mut best = 0;
                let mut feature = None;
                for &(i, side) in &room.boundary {
                    let wall = self.levels[l as usize].walls[i];
                    let k = key(wall.edge, side);
                    let span = runs.entry(k).or_default();
                    *span += usize::from(wall.face == Face::Wall);
                    if *span >= 2 && *span > best {
                        best = *span;
                        feature = Some(k);
                    }
                }
                for (i, side) in room.boundary {
                    let e = self.levels[l as usize].walls[i].edge;
                    let outer = self.outer(l, e);
                    let color = if Some(key(e, side)) == feature {
                        accent
                    } else {
                        main
                    };
                    self.levels[l as usize].walls[i].finish(color, side, outer);
                }
            }
        }
    }
}
