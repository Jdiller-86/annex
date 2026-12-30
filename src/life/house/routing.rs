use super::*;
use std::collections::VecDeque;

impl House {
    pub fn can_place(&self, item: Item) -> Why {
        let Some(at) = item.at else {
            return Ok(());
        };
        let place = item.form().place();
        if item.cells().any(|p| !self.inside(p)) {
            return Err("Keep the whole item on this property");
        }
        let level = &self.levels[at.level as usize];
        let indoors = self.tile(at.level, at.tile()) != 0;
        if !indoors && (at.level > 0 || !item.form().garden() || self.frame.flat) {
            return Err("Place this item indoors");
        }
        if item
            .cells()
            .any(|p| (self.tile(p.level, p.tile()) != 0) != indoors)
        {
            return Err("Choose one side of the outside wall");
        }
        if item
            .cells()
            .any(|p| self.stair_at(at.level, p.tile()) || self.stairwell(at.level, p.tile()))
        {
            return Err("Keep the stairs clear");
        }
        if place == Place::Wall {
            let mut edge = item.wall();
            if !edge
                .openings(at.level)
                .iter()
                .any(|(a, b)| item.covers(*a) || item.covers(*b))
            {
                return Err("Rotate to put the back of this item against a wall");
            }
            let [w, d] = item.size();
            let last = if edge.vertical {
                (at.z + d - 1) / 2
            } else {
                (at.x + w - 1) / 2
            };
            while (if edge.vertical { edge.z } else { edge.x }) <= last {
                match level.face(edge) {
                    Some(Face::Wall) => {}
                    Some(Face::Window) if item.form() == Form::Blinds => {}
                    _ => return Err("Face into the room with a wall behind the full width"),
                }
                if edge.vertical {
                    edge.z += 1
                } else {
                    edge.x += 1
                }
            }
        }
        let [w, d] = item.size();
        for wall in &level.walls {
            if wall.edge.x * 2 < at.x - 1
                || wall.edge.z * 2 < at.z - 1
                || wall.edge.x * 2 > at.x + w
                || wall.edge.z * 2 > at.z + d
            {
                continue;
            }
            for (a, b) in wall.edge.openings(at.level) {
                let (left, right) = (item.covers(a), item.covers(b));
                if left && right {
                    return Err("A wall runs through this item");
                }
                if wall.face.walk()
                    && (left || right)
                    && matches!(place, Place::Floor | Place::Top | Place::Wall)
                {
                    return Err("Leave half a metre beside a doorway");
                }
            }
        }
        Ok(())
    }

    fn solid(&self, i: &Item) -> bool {
        match i.form().place() {
            Place::Floor => true,
            Place::Top => self.top(i).is_none(),
            _ => false,
        }
    }
}

/// Compact local navigation graph. It is derived once per accepted edit.
/// Frontages and reserved furniture are resolved against the same graph
/// in interactive play and while the player is managing the wider city.
#[derive(Clone, Debug, Default)]
pub struct Routes {
    pub spaces: Spaces,
    /// Accessible open floor with 1.5 m of clearance for stretching.
    pub exercise: Vec<Spot>,
    width: usize,
    depth: usize,
    open: Vec<bool>,
    exits: Vec<u8>,
    reachable: Vec<bool>,
    stairs: Vec<(Spot, Spot)>,
    approaches: Vec<(u32, Vec<Spot>)>,
}

const DIRS: [[i16; 2]; 4] = [[0, 1], [-1, 0], [0, -1], [1, 0]];

impl Routes {
    fn index(&self, a: Spot) -> usize {
        (a.level as usize * self.depth + a.z as usize) * self.width + a.x as usize
    }
    fn in_bounds(&self, a: Spot) -> bool {
        a.x >= 0
            && a.z >= 0
            && (a.x as usize) < self.width
            && (a.z as usize) < self.depth
            && self.index(a) < self.open.len()
    }
    fn walk(&self, a: Spot) -> bool {
        self.in_bounds(a) && self.open[self.index(a)]
    }
    pub fn reached(&self, a: Spot) -> bool {
        self.in_bounds(a) && self.reachable[self.index(a)]
    }
    pub fn near(&self, id: u32) -> &[Spot] {
        self.approaches
            .iter()
            .find(|(k, _)| *k == id)
            .map_or(&[], |(_, v)| v)
    }
    fn links(&self, a: Spot) -> impl Iterator<Item = Spot> + '_ {
        let mask = self.exits[self.index(a)];
        DIRS.into_iter()
            .enumerate()
            .filter_map(move |(i, [x, z])| {
                let b = a.plus(x, z);
                (mask & (1 << i) != 0 && self.walk(b)).then_some(b)
            })
            .chain(self.stairs.iter().filter_map(move |&(s, t)| {
                if a == s {
                    Some(t)
                } else if a == t {
                    Some(s)
                } else {
                    None
                }
            }))
    }
    fn block(&mut self, a: Spot) {
        if self.in_bounds(a) {
            let i = self.index(a);
            self.open[i] = false;
        }
    }
    fn walkable_between(&self, a: Spot, b: Spot) -> bool {
        a.level == b.level
            && DIRS
                .iter()
                .enumerate()
                .any(|(i, &[x, z])| a.plus(x, z) == b && self.exits[self.index(a)] & (1 << i) != 0)
    }
    fn approaches(&self, item: Item) -> Vec<Spot> {
        let mut options = Vec::new();
        let d = direction(item.turn);
        for a in item.cells() {
            if self.reached(a) {
                options.push(a);
                continue;
            }
            for [x, z] in DIRS {
                let b = a.plus(x, z);
                if !self.reached(b) || !self.walkable_between(a, b) || item.covers(b) {
                    continue;
                }
                // A bed can be entered from either side. A cooker, basin or
                // screen needs a free working position in front.
                if item.work_space().is_some() && [x, z] != d {
                    continue;
                }
                options.push(b);
            }
        }
        let goal = item.center() + vec2(d[0] as f32, d[1] as f32) * 0.6;
        options.sort_by_key(|p| (p.point().distance_squared(goal) * 100.) as u32);
        options.dedup();
        options
    }

    /// Furniture previews need walls and solid footprints, even in a draft
    /// room without its door yet. Defer the flood fill until Apply.
    fn layout(house: &House) -> Self {
        let width = house.width as usize * 2;
        let depth = house.depth as usize * 2;
        let count = width * depth * house.levels.len();
        let mut this = Self {
            spaces: Spaces::default(),
            width,
            depth,
            open: vec![true; count],
            exits: vec![15; count],
            reachable: vec![false; count],
            stairs: Vec::new(),
            approaches: Vec::new(),
            exercise: Vec::new(),
        };
        for (l, level) in house.levels.iter().enumerate() {
            let level_no = l as u8;
            for z in 0..depth as i16 {
                for x in 0..width as i16 {
                    if (l > 0 || house.frame.flat) && house.tile(level_no, [x / 2, z / 2]) == 0 {
                        this.block(Spot::new(x, z, level_no));
                    }
                }
            }
            for wall in &level.walls {
                if wall.face.walk() {
                    continue;
                }
                let dir = if wall.edge.vertical { 3 } else { 0 };
                for (a, b) in wall.edge.openings(level_no) {
                    for (p, m) in [(a, dir), (b, (dir + 2) % 4)] {
                        if this.in_bounds(p) {
                            let i = this.index(p);
                            this.exits[i] &= !(1 << m);
                        }
                    }
                }
            }
            for s in &level.stairs {
                this.stairs
                    .push((s.landing(level_no, false), s.landing(level_no, true)));
                for k in 0..3 {
                    let [x, z] = s.tile(k);
                    for j in [level_no, level_no + 1] {
                        for u in 0..2 {
                            for v in 0..2 {
                                this.block(Spot::new(x * 2 + u, z * 2 + v, j));
                            }
                        }
                    }
                }
            }
        }
        for item in &house.items {
            if house.solid(item) {
                for p in item.cells() {
                    this.block(p);
                }
            }
        }
        this.stairs.retain(|&(start, end)| {
            let open = |a: Spot| {
                this.open[(a.level as usize * depth + a.z as usize) * width + a.x as usize]
            };
            open(start) && open(end)
        });
        this
    }

    pub fn new(house: &House) -> Self {
        let mut this = Self::layout(house);
        this.spaces = Spaces::new(house);
        let a = house.front();
        if this.walk(a) {
            let i = this.index(a);
            this.reachable[i] = true;
            let mut queue = VecDeque::from([a]);
            let mut cells = Vec::new();
            while let Some(p) = queue.pop_front() {
                cells.clear();
                cells.extend(this.links(p));
                if cells.len() == 4
                    && cells.iter().all(|q| q.level == p.level)
                    && this.spaces.at(p).is_some()
                    && p != a
                    && [-1, 1].into_iter().all(|dx| {
                        [-1, 1].into_iter().all(|dz| {
                            let q = p.plus(dx, dz);
                            this.walk(q) && this.spaces.at(q) == this.spaces.at(p)
                        })
                    })
                {
                    this.exercise.push(p);
                }
                for &q in &cells {
                    let i = this.index(q);
                    if !this.reachable[i] {
                        this.reachable[i] = true;
                        queue.push_back(q);
                    }
                }
            }
        }
        for item in &house.items {
            if item.at.is_some() {
                let mut options = this.approaches(*item);
                // A bowl between the chairs may have no clear square on
                // its own edge. Reach it from the perimeter of its table.
                if options.is_empty()
                    && let Some(table) = house.top(item)
                {
                    options = this.approaches(*table);
                    options.retain(|p| p.point().distance_squared(item.center()) <= 1.05 * 1.05);
                    options
                        .sort_by_key(|p| (p.point().distance_squared(item.center()) * 100.) as u32);
                }
                this.approaches.push((item.id, options));
            }
        }
        this
    }

    pub fn closest(&self, from: Spot) -> Option<Spot> {
        if self.reached(from) {
            return Some(from);
        }
        self.reachable
            .iter()
            .enumerate()
            .filter_map(|(i, &ok)| {
                ok.then_some(Spot::new(
                    (i % self.width) as i16,
                    (i / self.width % self.depth) as i16,
                    (i / (self.width * self.depth)) as u8,
                ))
            })
            .min_by_key(|p| p.distance(from))
    }
    /// Shortest walk, including landings. The start is omitted so a
    /// resident already in place can begin the interaction immediately.
    pub fn path(&self, from: Spot, goals: &[Spot]) -> Option<Vec<Spot>> {
        if !self.reached(from) || goals.is_empty() {
            return None;
        }
        if goals.contains(&from) {
            return Some(Vec::new());
        }
        let none = Spot::new(-1, -1, 0);
        let mut prev = vec![none; self.open.len()];
        prev[self.index(from)] = from;
        let mut queue = VecDeque::from([from]);
        while let Some(p) = queue.pop_front() {
            for q in self.links(p) {
                let idx = self.index(q);
                if prev[idx] != none {
                    continue;
                }
                prev[idx] = p;
                if goals.contains(&q) {
                    let mut path = Vec::new();
                    let mut at = q;
                    while at != from {
                        path.push(at);
                        at = prev[self.index(at)];
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(q);
            }
        }
        None
    }
    pub fn adjacent(&self, around: Spot) -> Vec<Spot> {
        if !self.reached(around) {
            return Vec::new();
        }
        self.links(around)
            .filter(|a| a.level == around.level)
            .collect()
    }

    pub fn inspect(&self, house: &House) -> Why {
        if !self.reached(house.front()) {
            return Err("Clear the front entry");
        }
        let flight_count = house.levels.iter().map(|l| l.stairs.len()).sum::<usize>();
        if self.stairs.len() != flight_count
            || self
                .stairs
                .iter()
                .any(|&(p, q)| !self.reached(p) || !self.reached(q))
        {
            return Err("Keep both stair landings clear and connected");
        }
        for (i, &open) in self.open.iter().enumerate() {
            if open && !self.reachable[i] {
                let n = i / self.width;
                let level = (n / self.depth) as u8;
                let tile = [(i % self.width / 2) as i16, (n % self.depth / 2) as i16];
                if house.tile(level, tile) != 0 {
                    return Err("A room is cut off. Add a door, clear a path or install stairs");
                }
            }
        }
        Ok(())
    }

    pub fn essentials(&self, house: &House) -> Why {
        let usable = |test: fn(Form) -> bool| {
            house
                .items
                .iter()
                .any(|i| test(i.form()) && !self.near(i.id).is_empty())
        };
        if !usable(Form::bed) {
            return Err("Add a bed with a clear side");
        }
        if !usable(|f| f == Form::Toilet) {
            return Err("Leave a clear space in front of a toilet");
        }
        if !usable(|f| matches!(f, Form::Shower | Form::Tub)) {
            return Err("Add an accessible bath or shower");
        }
        if !usable(|f| f == Form::Fridge) {
            return Err("Add a fridge with room in front");
        }
        if !usable(|f| matches!(f, Form::Cooker | Form::Microwave | Form::Grill)) {
            return Err("Add a cooker, microwave or grill");
        }
        Ok(())
    }
}

// Walk from the threshold in breadth-first order. Prefer a full metre
// between people and allow a closer spot when the hallway is narrow.
impl Routes {
    pub fn arrival(&self, doorway: Spot, occupied: &[Spot]) -> Spot {
        let mut queue = Vec::from([doorway]);
        let mut spare = None;
        let mut i = 0;
        while i < queue.len() && i < 96 {
            let at = queue[i];
            i += 1;
            if !occupied.contains(&at) {
                if occupied.iter().all(|p| at.distance(*p) >= 2) {
                    return at;
                }
                spare.get_or_insert(at);
            }
            for spot in self.links(at) {
                if !queue.contains(&spot) {
                    queue.push(spot);
                }
            }
        }
        spare.unwrap_or(doorway)
    }
}

/// One set of facing rules for dragging, committing and walking to an item.
impl Item {
    pub fn work_space(self) -> Option<&'static str> {
        use Form::*;
        Some(match self.form() {
            Cooker => "Leave room in front of the cooker",
            Fridge => "Leave room to open the fridge",
            Counter => "Leave a free spot at the counter",
            Sink | Basin => "Leave room in front of the sink",
            Dishwasher => "Leave room to open the dishwasher",
            Toilet => "Leave room in front of the toilet",
            Washer => "Leave space for laundry at the washer",
            Desk | Computer => "Leave room to work at the desk",
            Television => "Keep the front of the television clear",
            Wardrobe | Dresser => "Leave room to open the wardrobe or dresser",
            Arcade => "Leave space to use the arcade machine",
            Piano => "Leave room in front of the piano",
            Workbench => "Keep the middle of the workbench clear",
            Machine => "Leave space for the sewing stool",
            Easel | Drawing => "Leave room in front of the canvas",
            _ => return None,
        })
    }
    fn fixed_position(self) -> bool {
        matches!(
            self.form(),
            Form::Machine | Form::Workbench | Form::Drawing | Form::Easel
        )
    }
    /// A fixed bench or needle has a single operating position. Wider
    /// appliances can be used from any clear spot across the front.
    pub fn work_cells(self) -> impl Iterator<Item = Spot> {
        let [dx, dz] = direction(self.turn);
        let middle = self.center();
        self.cells().filter_map(move |from| {
            let to = from.plus(dx, dz);
            if self.covers(to) {
                return None;
            }
            let delta = to.point() - middle;
            if self.fixed_position() && (delta.x * dz as f32 - delta.y * dx as f32).abs() > 0.26 {
                return None;
            }
            Some(to)
        })
    }
}

impl Routes {
    fn clear_front(&self, item: Item) -> bool {
        let [dx, dz] = direction(item.turn);
        let mut cells = item.work_cells();
        let open = |to: Spot| self.walk(to) && self.walkable_between(to.plus(-dx, -dz), to);
        if item.fixed_position() {
            cells.all(open)
        } else {
            cells.any(open)
        }
    }

    pub(super) fn blocked_fronts(h: &House) -> Vec<Item> {
        let map = Self::layout(h);
        h.items
            .iter()
            .copied()
            .filter(|i| i.at.is_some() && i.work_space().is_some() && !map.clear_front(*i))
            .collect()
    }
}
