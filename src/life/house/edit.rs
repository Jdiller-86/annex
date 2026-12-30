use super::*;
use crate::life::style::Look;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Select,
    Place(Product),
    Move(u32),
    Store,
    Sell,
    Brush,
    Wallpaper,
    PaperRoom,
    FloorRoom,
    Room,
    Floor,
    ClearFloor,
    Wall(Face),
    RemoveWall,
    Stairs,
    RemoveStairs,
    Roof(Roof),
    Exterior,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Buy(Item),
    Move(u32, Spot, u8),
    Store(u32),
    Sell(u32),
    Refinish(u32, u8, Look),
    Paint(Edge, u8, u8, bool),
    PaperRoom(u8, [i16; 2], u8),
    FloorRoom(u8, [i16; 2], u8),
    Wall {
        level: u8,
        start: Edge,
        end: Edge,
        face: Option<Face>,
        color: u8,
    },
    Tiles {
        level: u8,
        a: [i16; 2],
        b: [i16; 2],
        material: u8,
        room: bool,
    },
    Stairs(u8, Flight),
    ClearStairs(u8, [i16; 2]),
    NewLevel,
    RemoveLevel,
    Roof(Roof, u8),
    Siding(u8),
}

#[derive(Clone, Debug)]
pub struct Transaction {
    pub plan: House,
    pub cost: i64,
    // Independent of the bounded undo log, so trying a hundred different
    // fabrics in one renovation never pays for more than one re-cover.
    original: House,
    // Older homes can contain an unreachable station. Leave those alone
    // until the player actually moves one, while protecting usable items.
    blocked: Vec<Item>,
    before: Vec<(House, i64)>,
    after: Vec<(House, i64)>,
}
impl Transaction {
    pub fn start(plan: &House) -> Self {
        Self {
            plan: plan.clone(),
            cost: 0,
            original: plan.clone(),
            blocked: Routes::blocked_fronts(plan),
            before: vec![],
            after: vec![],
        }
    }
    pub fn changed(&self) -> bool {
        !self.before.is_empty()
    }
    pub fn undo(&mut self) {
        if let Some((plan, cost)) = self.before.pop() {
            self.after
                .push((std::mem::replace(&mut self.plan, plan), self.cost));
            self.cost = cost;
        }
    }
    pub fn redo(&mut self) {
        if let Some((plan, cost)) = self.after.pop() {
            self.before
                .push((std::mem::replace(&mut self.plan, plan), self.cost));
            self.cost = cost;
        }
    }
    /// Only an existing item with a different final look incurs a fee.
    /// A new purchase includes finishes. Selling cancels the fee too.
    fn finish_balance(&self, plan: &House, id: u32) -> i64 {
        let Some(then) = self.original.item(id) else {
            return 0;
        };
        if plan
            .item(id)
            .is_some_and(|i| (i.finish, i.look) != (then.finish, then.look))
        {
            (then.product.spec().price / 12).clamp(4, 65)
        } else {
            0
        }
    }
    pub fn finish_price(&self, id: u32, color: u8, look: Look) -> i64 {
        let Some(i) = self.original.item(id) else {
            return 0;
        };
        let total = if (color, look) == (i.finish, i.look) {
            0
        } else {
            (i.product.spec().price / 12).clamp(4, 65)
        };
        total - self.finish_balance(&self.plan, id)
    }
    /// Swapping roof styles or trying three colours in one project is
    /// still only one job. Reverting to the original credits the quote.
    pub fn outside_price(&self, change: Change) -> Option<i64> {
        let base = &self.original;
        let now = &self.plan;
        let delta = |same: bool, old: bool, new: bool, fee: i64| {
            (!same).then_some((i64::from(old) - i64::from(new)) * fee)
        };
        match change {
            Change::Roof(r, c) => {
                let a = (base.roof, base.roof_finish);
                let b = (now.roof, now.roof_finish);
                let next = (r, c);
                delta(b == next, b == a, next == a, 360)
            }
            Change::Siding(c) => delta(
                now.siding == c,
                now.siding == base.siding,
                c == base.siding,
                215,
            ),
            _ => None,
        }
    }
    pub fn sample(&self, change: Change) -> Option<House> {
        self.outside_price(change)?;
        self.prepare(change, i64::MAX).ok().map(|(h, _)| h)
    }
    /// Work on a draft. Disconnected rooms are legal during construction.
    /// Geometry, collisions and budget always hold, even in a draft.
    fn prepare(&self, change: Change, cash: i64) -> Result<(House, i64), &'static str> {
        let mut next = self.plan.clone();
        let mut price = next.edit(change)?;
        if matches!(change, Change::Roof(..) | Change::Siding(_)) {
            let Some(net) = self.outside_price(change) else {
                return Ok((self.plan.clone(), 0));
            };
            price = net;
        }
        // Only physical changes to the floor outline or outer openings
        // require the custom street builder. Reverting a plan can recover
        // the original cottage, even after a number of draft revisions.
        let base = &self.original;
        if next.altered
            && matches!(
                change,
                Change::Roof(..)
                    | Change::Siding(_)
                    | Change::Wall { .. }
                    | Change::Tiles { .. }
                    | Change::NewLevel
                    | Change::RemoveLevel
            )
        {
            next.finishes = None;
            if (!base.altered || base.finishes.is_some()) && next.same_outline(base) {
                let mut changes = base.finishes.unwrap_or_default();
                changes.roof |= base.roof != next.roof;
                changes.tiles |= base.roof_finish != next.roof_finish;
                changes.walls |= next.siding != base.siding;
                next.altered = changes.roof || changes.walls || changes.tiles;
                next.finishes = next.altered.then_some(changes);
            }
        }
        if let Change::Refinish(id, ..) | Change::Sell(id) = change {
            price += self.finish_balance(&next, id) - self.finish_balance(&self.plan, id);
        }
        if price > 0 && self.cost + price > cash.max(0) {
            return Err("Household funds are too low. Sell something or choose a cheaper option");
        }
        next.check()?;
        if matches!(change, Change::Buy(_) | Change::Move(..)) {
            self.protect_work_space(&next)?;
        }
        Ok((next, price))
    }
    pub fn quote(&self, change: Change, cash: i64) -> Result<i64, &'static str> {
        self.prepare(change, cash).map(|(_, cost)| cost)
    }
    pub fn apply(&mut self, change: Change, cash: i64) -> Result<i64, &'static str> {
        let (next, price) = self.prepare(change, cash)?;
        if self.plan != next {
            if self.before.len() >= 60 {
                self.before.remove(0);
            }
            self.before
                .push((std::mem::replace(&mut self.plan, next), self.cost));
            self.after.clear();
            self.cost += price;
        }
        Ok(price)
    }
    fn protect_work_space(&self, plan: &House) -> Why {
        for it in Routes::blocked_fronts(plan) {
            if !self
                .blocked
                .iter()
                .any(|old| old.id == it.id && old.at == it.at && old.turn == it.turn)
            {
                return Err(it.work_space().unwrap());
            }
        }
        Ok(())
    }
    pub fn ready(&self) -> Result<Routes, &'static str> {
        self.plan.check()?;
        let routes = Routes::new(&self.plan);
        routes.inspect(&self.plan)?;
        routes.essentials(&self.plan)?;
        self.protect_work_space(&self.plan)?;
        Ok(routes)
    }
}

impl House {
    pub fn find_mut(&mut self, id: u32) -> Result<&mut Item, &'static str> {
        self.items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or("Select an existing item")
    }
    /// Reconcile the boundary after outlining or extending a room. At the
    /// seam the former exterior becomes a partition the player can remove.
    pub(super) fn enclose(&mut self, l: u8) {
        let n = l as usize;
        let mut kept = Vec::new();
        let mut edges = HashSet::new();
        for mut w in std::mem::take(&mut self.levels[n].walls) {
            if w.edge.tiles().iter().any(|&t| self.tile(l, t) != 0) {
                if self.outer(l, w.edge) {
                    if self.tile(l, w.edge.tiles()[1]) != 0 {
                        w.color = w.reverse.unwrap_or(w.color);
                    }
                    w.reverse = None;
                    if w.face.walk() && l != 0 {
                        w.face = Face::Window;
                    }
                }
                edges.insert(w.edge);
                kept.push(w);
            }
        }
        for edge in self.bounds_edges() {
            if self.outer(l, edge) && !edges.contains(&edge) {
                kept.push(Wall {
                    edge,
                    face: Face::Wall,
                    color: 0,
                    reverse: None,
                });
            }
        }
        self.levels[n].walls = kept;
    }
    fn same_outline(&self, other: &House) -> bool {
        self.levels.len() == other.levels.len()
            && self
                .levels
                .iter()
                .zip(&other.levels)
                .enumerate()
                .all(|(l, (a, b))| {
                    a.floor
                        .iter()
                        .zip(&b.floor)
                        .all(|(&a, &b)| (a == 0) == (b == 0))
                        && b.walls
                            .iter()
                            .all(|w| !self.outer(l as u8, w.edge) || a.face(w.edge) == Some(w.face))
                })
    }

    fn edit(&mut self, change: Change) -> Result<i64, &'static str> {
        use Change::*;
        match change {
            Buy(i) => {
                if self.items.len() >= MAX_ITEMS {
                    return Err("There is no more storage space at this address");
                }
                self.items.push(Item { id: self.next, ..i });
                self.next += 1;
                Ok(i.product.spec().price)
            }
            Move(id, p, turn) => {
                let i = self.find_mut(id)?;
                i.at = Some(p);
                i.turn = turn;
                Ok(0)
            }
            Store(id) => {
                self.find_mut(id)?.at = None;
                Ok(0)
            }
            Sell(id) => {
                let price = self.find_mut(id)?.sale();
                self.items.retain(|i| i.id != id);
                Ok(-price)
            }
            Refinish(id, c, look) => {
                let i = self.find_mut(id)?;
                i.finish = c;
                i.look = look;
                Ok(0)
            }
            PaperRoom(l, t, c) => self.room_finish(l, t, c, true),
            FloorRoom(l, t, c) => self.room_finish(l, t, c, false),
            Paint(e, l, c, side) => {
                let outer = self.outer(l, e);
                let w = self
                    .levels
                    .get_mut(l as usize)
                    .and_then(|level| level.walls.iter_mut().find(|w| w.edge == e))
                    .ok_or("Select a wall")?;
                Ok(w.finish(c, side, outer))
            }
            Wall {
                level: l,
                start,
                end,
                face,
                color,
            } => {
                if l as usize >= self.levels.len() {
                    return Err("Select a floor");
                }
                let horizontal = !start.vertical;
                let key = |e: Edge| if horizontal { e.x } else { e.z };
                let (a, b) = (key(start), key(end));
                if a.abs_diff(b) > 48 {
                    return Err("Stay within this property");
                }
                let mut cost = 0;
                for k in a.min(b)..=a.max(b) {
                    let e = if horizontal {
                        Edge::across(k, start.z)
                    } else {
                        Edge::down(start.x, k)
                    };
                    if !e.tiles().iter().any(|&t| self.tile(l, t) > 0) {
                        return Err("Start on a floor tile");
                    }
                    let outer = self.outer(l, e);
                    if outer && self.frame.flat {
                        return Err("An apartment can only change internal walls");
                    }
                    if (outer && face.is_none())
                        || (l == 0 && e == self.entry && !face.is_some_and(Face::walk))
                    {
                        return Err("Keep the exterior and the main door intact");
                    }
                    let floor = &mut self.levels[l as usize];
                    if let Some(face) = face {
                        if outer && (matches!(face, Face::Arch | Face::Low) || l > 0 && face.walk())
                        {
                            return Err(
                                "Choose a door on the ground floor or a full exterior wall",
                            );
                        }
                        let previous = floor.face(e);
                        if previous != Some(face) {
                            cost += match face {
                                Face::Door => 95,
                                Face::GlassDoor => 175,
                                Face::Window => 76,
                                Face::Arch => 47,
                                Face::Wall => 38,
                                Face::Low => 26,
                            };
                            floor.set(e, face, color);
                            self.altered |= outer;
                        }
                    } else {
                        floor.walls.retain(|w| w.edge != e);
                    }
                }
                Ok(cost)
            }
            Tiles {
                level: l,
                a,
                b,
                material,
                room,
            } => {
                if l as usize >= self.levels.len() || material as usize >= SURFACES.len() {
                    return Err("Choose a valid floor finish");
                }
                if self.index(a[0], a[1]).is_none() || self.index(b[0], b[1]).is_none() {
                    return Err("Build inside the property");
                }
                let [left, front] = [a[0].min(b[0]), a[1].min(b[1])];
                let [right, back] = [a[0].max(b[0]) + 1, a[1].max(b[1]) + 1];
                let mut price = 0;
                for z in front..back {
                    for x in left..right {
                        let tile = self.index(x, z).unwrap();
                        let old = self.levels[l as usize].floor[tile];
                        if old == material {
                            continue;
                        }
                        if old == 0 || material == 0 {
                            if self.frame.flat {
                                return Err("Keep the apartment inside its exterior walls");
                            }
                            if l == 0 && material != 0 && z < self.entry.z {
                                return Err("Leave the porch and front walk open");
                            }
                            price += if old == 0 { 64 } else { 8 };
                            self.altered = true;
                        }
                        self.levels[l as usize].floor[tile] = material;
                        if material > 0 {
                            price += 9 + (material as i64 % 6) * 2;
                        }
                    }
                }
                self.enclose(l);
                if room && material > 0 {
                    let outline = (left..right)
                        .flat_map(|x| [Edge::across(x, front), Edge::across(x, back)])
                        .chain(
                            (front..back).flat_map(|z| [Edge::down(left, z), Edge::down(right, z)]),
                        );
                    let level = &mut self.levels[l as usize];
                    for edge in outline {
                        if level.face(edge).is_none() {
                            level.set(edge, Face::Wall, 0);
                            price += 38;
                        }
                    }
                }
                Ok(price)
            }
            Stairs(l, flight) => {
                self.stair_ok(l, flight)?;
                self.levels[l as usize].stairs.push(flight);
                Ok(580)
            }
            ClearStairs(l, tile) => {
                let layer = self.levels.get_mut(l as usize).ok_or("Choose a floor")?;
                let before = layer.stairs.len();
                layer.stairs.retain(|s| !(0..3).any(|k| s.tile(k) == tile));
                if before == layer.stairs.len() {
                    return Err("Select the foot of a staircase");
                }
                Ok(36)
            }
            NewLevel => {
                if self.frame.flat {
                    return Err("Only detached homes can add storeys");
                }
                if self.levels.len() >= MAX_FLOORS {
                    return Err("Four floors is the height limit");
                }
                let mut next = self.levels.last().unwrap().clone();
                next.stairs.clear();
                // One unfinished space. The rooms below determine the
                // load-bearing outline, not this floor's decorating scheme.
                for tile in &mut next.floor {
                    if *tile != 0 {
                        *tile = 2;
                    }
                }
                let l = (self.levels.len() - 1) as u8;
                next.walls.retain(|w| self.outer(l, w.edge));
                for w in &mut next.walls {
                    w.color = 0;
                    w.reverse = None;
                    if w.face.walk() {
                        w.face = Face::Window;
                    }
                }
                let cost = 650 + next.floor.iter().filter(|&&v| v > 0).count() as i64 * 36;
                self.levels.push(next);
                self.altered = true;
                Ok(cost)
            }
            RemoveLevel => {
                if self.levels.len() <= 1 {
                    return Err("Keep the ground floor");
                }
                let top = (self.levels.len() - 1) as u8;
                if self
                    .items
                    .iter()
                    .any(|i| i.at.is_some_and(|p| p.level == top))
                {
                    return Err("Move or store everything on the top floor first");
                }
                self.levels.pop();
                self.levels.last_mut().unwrap().stairs.clear();
                self.altered = true;
                Ok(145)
            }
            Roof(roof, c) => {
                if self.frame.flat {
                    return Err("The roof belongs to the whole building");
                }
                self.roof = roof;
                self.roof_finish = c;
                self.altered = true;
                Ok(360)
            }
            Siding(c) => {
                if self.frame.flat {
                    return Err("The façade belongs to the whole building");
                }
                self.siding = c;
                self.altered = true;
                Ok(215)
            }
        }
    }
}
