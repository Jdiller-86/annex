//! Private rooms in the actual street footprint. The landing, doors, windows,
//! sleeping positions and accessory groups use the same sketch. A plan is
//! discarded after construction, leaving ordinary editable walls and objects.
use super::*;
use Product::*;

#[derive(Clone, Copy)]
struct Chamber {
    bounds: [i16; 4],
    door: Edge,
}
impl Chamber {
    fn zone(self) -> [i16; 4] {
        self.bounds.map(|v| v * 2)
    }
    fn area(self) -> i16 {
        let [l, t, r, b] = self.bounds;
        (r - l) * (b - t)
    }
    fn rear(self) -> bool {
        self.door.z == self.bounds[1]
    }
    // Run a wall only along internal edges. A few room edges coincide
    // with the city facade, which already carries the window pattern.
    fn enclose(self, level: &mut Level, s: &Site) {
        let [l, t, r, b] = self.bounds;
        for x in [l, r] {
            if x == s.start || x == s.start + s.w {
                continue;
            }
            for z in t..b {
                // Borrow the square above the stair foot for a window niche.
                if z == 0 && s.levels > 1 && (x == s.start + 1 || x == s.start + s.w - 1) {
                    continue;
                }
                level.set(Edge::down(x, z), Face::Wall, 0);
            }
        }
        for z in [t, b] {
            if z == 0 || z == s.d {
                continue;
            }
            for x in l..r {
                level.set(Edge::across(x, z), Face::Wall, 0);
            }
        }
    }
    fn window(self, level: &mut Level, s: &Site) {
        let [l, t, r, b] = self.bounds;
        let mut exterior = Vec::new();
        if t == 0 || b == s.d {
            let z = if t == 0 { 0 } else { b };
            exterior.extend((l..r).map(|x| Edge::across(x, z)));
        }
        if l == s.start || r == s.start + s.w {
            let x = if l == s.start { l } else { r };
            exterior.extend((t..b).map(|z| Edge::down(x, z)));
        }
        if !exterior.is_empty()
            && exterior
                .iter()
                .all(|&e| level.face(e) != Some(Face::Window))
        {
            let edge = exterior[exterior.len() / 2];
            level.set(edge, Face::Window, 0);
        }
    }
}

pub(super) struct Suites {
    level: u8,
    family: bool,
    members: usize,
    rooms: Vec<Chamber>,
    landing: Option<[i16; 4]>,
    returning: Option<i16>,
    bathroom: Option<Chamber>,
}

impl Suites {
    pub(super) fn plan(s: &Site, members: usize, family: bool) -> Self {
        let members = members.max(1);
        let private = members - usize::from(family && members >= 2);
        let mut plan = Self {
            level: s.levels - 1,
            family,
            members,
            rooms: vec![],
            landing: None,
            returning: None,
            bathroom: None,
        };
        let (l, r, d) = (s.start, s.start + s.w, s.d);
        // Bounds, followed by the part of the hall the doors can open onto.
        let row = |rooms: &mut Vec<Chamber>,
                   [left, front, right, back]: [i16; 4],
                   [lo, hi]: [i16; 2],
                   n: i16| {
            for k in 0..n {
                let x = left + (right - left) * k / n;
                let end = left + (right - left) * (k + 1) / n;
                let z = if front == 0 { back } else { front };
                let preferred = if k * 2 < n { end - 2 } else { x + 1 };
                let door = preferred.clamp(x.max(lo), (end - 1).min(hi - 1));
                rooms.push(Chamber {
                    bounds: [x, front, end, back],
                    door: Edge::across(door, z),
                });
            }
        };
        if plan.level == 0 {
            // Keep the bathroom on its plumbing wall. A bedroom in a flat
            // opens onto the day room, never through somebody else's bed.
            let split = (d * 3 / 5).clamp(3, d - 3);
            let bath = if s.w >= 9 && s.d >= 8 { 3 } else { 2 };
            let (x, end) = if s.left { (l, r - bath) } else { (l + bath, r) };
            let count = (private as i16).min(((end - x + 1) / 3).clamp(1, 4));
            row(&mut plan.rooms, [x, split, end, d], [x, end], count);
        } else {
            let stair_left = s.door - l >= s.w / 2;
            let (mut a, mut b) = if stair_left { (l + 1, r) } else { (l, r - 1) };
            let (mut lo, mut hi) = (l, r);
            let mut line = if d < 8 { d } else { 5 };
            if !(8..10).contains(&d) && s.w >= 7 {
                line = if d < 8 { d } else { 6 };
                let w = if s.w >= 17 { 3 } else { 2 };
                let (x, end, door) = if stair_left {
                    hi -= w;
                    (hi, r, hi)
                } else {
                    lo += w;
                    (l, lo, lo)
                };
                plan.bathroom = Some(Chamber {
                    bounds: [x, 4, end, line],
                    door: Edge::down(door, 4),
                });
            } else if s.w >= 9 {
                let (x, end) = if stair_left {
                    b -= 2;
                    (b, r)
                } else {
                    a += 2;
                    (l, a)
                };
                plan.bathroom = Some(Chamber {
                    bounds: [x, 0, end, 4],
                    door: Edge::across(x, 4),
                });
            }
            plan.landing = Some([lo, 4, hi, line]);
            let rear = if d == line {
                0
            } else {
                (s.w / 4)
                    .clamp(2, 4)
                    .max((private as i16 - (b - a) / 3).clamp(1, s.w / 3))
            };
            let front = ((b - a) / 4)
                .max(1)
                .max((private as i16 - rear).clamp(1, (b - a) / 3))
                .min(4);
            // Leave a one metre return beside the original stairs, usable
            // from the landing. Keep the bedroom count and a door from
            // each room onto the shared hall, even beside a bathroom.
            let left = a + i16::from(stair_left);
            let right = b - i16::from(!stair_left);
            if right - left >= front * 3
                && (0..front).all(|k| {
                    let x = left + (right - left) * k / front;
                    let y = left + (right - left) * (k + 1) / front;
                    x < hi && y > lo
                })
            {
                plan.returning = Some(if stair_left { a } else { b - 1 });
                a = left;
                b = right;
            }
            row(&mut plan.rooms, [l, line, r, d], [lo, hi], rear);
            row(&mut plan.rooms, [a, 0, b, 4], [lo, hi], front);
        }
        // Give the largest room to the first adult(s). Tie breaks preserve
        // the bay order along the garden, then along the street.
        plan.rooms.sort_by_key(|room| -room.area());
        plan
    }

    pub(super) fn draw(&self, house: &mut House, s: &Site) {
        let level = &mut house.levels[self.level as usize];
        if self.level == 1 {
            let x = s.stairs_x();
            level.set(Edge::across(x, 1), Face::Wall, 0);
        } else if s.rear > 0 {
            // A garden entrance through a bedroom or shower isn't a back hall.
            level.set(Edge::across(s.start + s.w / 2, s.d), Face::Window, 0);
        }
        for &room in self.rooms.iter().chain(self.bathroom.iter()) {
            room.enclose(level, s);
            room.window(level, s);
        }
        if let Some(side) = self.returning {
            // The front window niche at the head of the run belongs
            // to the bedroom, so the new stair can't seal it off.
            let edge = Edge::down(if side > s.stairs_x() { side + 1 } else { side }, 0);
            level.walls.retain(|w| w.edge != edge);
            level.set(Edge::across(side, 1), Face::Wall, 0);
        }
        for room in self.rooms.iter().chain(self.bathroom.iter()) {
            level.set(room.door, Face::Door, 0);
        }
    }
}

impl Suites {
    fn count(&self) -> usize {
        self.members - usize::from(self.family && self.members >= 2)
    }
    /// Fill real beds before placing anything a household could live without.
    /// A double is for partners. Roommates get separate mattresses or bunks.
    pub(super) fn beds(&self, h: &mut House, scheme: Palette) -> usize {
        let mut left = self.members;
        let n = self.rooms.len();
        for (k, room) in self.rooms.iter().enumerate() {
            if left == 0 {
                break;
            }
            let style = scheme.next(k);
            let main = k == 0;
            let couple = main && self.family && self.members > 1;
            let young = self.child(k);
            let bunk = !couple && left > n - k;
            let product = if couple || main && (left == 1 || n >= left) {
                match (style.wealth, room.area()) {
                    (_, 0..=10) | (1, _) => style.pick(&[Cottage, Sleigh, Monk, Quilted], 1),
                    (2, _) => style.pick(&[Sleigh, Queen, GardenBed, Archway], 1),
                    _ => style.pick(&[Queen, Canopy, Latticebed, Conch, Plume], 1),
                }
            } else if bunk {
                style.pick(&[Captain, Tower, Dockyard, Fortbunk], 1)
            } else if young {
                style.pick(&[Little, Critter, Shipbed, Tiara, Cloudbed], 1)
            } else {
                style.pick(&[Attic, Single, Single, Folding], 1)
            };
            let zone = room.zone();
            let rear = room.rear();
            let turn = if rear { 2 } else { 0 };
            let center = [
                if main {
                    0.5
                } else {
                    style.pick(&[0., 1., 0.5], 6)
                },
                if rear { 1. } else { 0. },
            ];
            let table = style.pick(&[Step, Spindle, Tray, Slatside], 2);
            let light = style.pick(&[Pear, ShadeLamp, Columnlamp, Paperlantern, Goose], 3);
            let w = product.spec().size[0];
            let mut suite = vec![
                (product, 1, 0, 0, style.textile),
                (table, 0, 0, 0, style.wood),
                (light, 0, 0, 0, 0),
            ];
            if couple || (main && room.area() >= 12) {
                suite.extend([(table, w + 1, 0, 0, style.wood), (light, w + 1, 0, 0, 0)]);
            }
            let corner = if rear { 2 } else { 1 };
            if h.vignette(zone, center, self.level, turn, &suite)
                || h.fit_item(product, zone, corner, turn, self.level, style.textile)
                || h.fit_item(
                    if couple || bunk { Tower } else { Single },
                    zone,
                    corner,
                    turn,
                    self.level,
                    style.textile,
                )
            {
                left = left.saturating_sub(if couple || bunk { 2 } else { 1 });
            }
        }
        for room in self.rooms.iter().rev().cycle().take(n * 2) {
            if left == 0 {
                break;
            }
            let product = if left > 1 { Tower } else { Single };
            if h.fit_item(product, room.zone(), 3, 1, self.level, scheme.textile) {
                left = left.saturating_sub(if left > 1 { 2 } else { 1 });
            }
        }
        left
    }
    fn child(&self, k: usize) -> bool {
        self.family && self.members >= 3 && k == 1
    }
    pub(super) fn finish(&self, h: &mut House, p: Palette) {
        let l = self.level;
        if let Some(room) = self.bathroom {
            let z = room.zone();
            let end = usize::from(room.door.vertical && room.door.x == room.bounds[0]);
            let turn = if end == 1 { 1 } else { 3 };
            h.fit_item(
                if p.wealth == 3 { Porcelain } else { Flush },
                z,
                end,
                turn,
                l,
                19,
            );
            h.fit_item(
                if room.area() >= 6 { Soak } else { Metro },
                z,
                end + 2,
                turn,
                l,
                13,
            );
            h.fit_item(Wash, z, 3 - end, 2, l, 19);
            h.fit_item(Mirror, z, 3 - end, 2, l, p.wood);
            h.fit_item(Heatrail, z, end + 2, turn, l, 17);
            h.vignette(z, [0.5, 0.5], l, 0, &[(Domepend, 0, 0, 0, 19)]);
        }
        if let Some(z) = self.landing {
            let zone = z.map(|v| v * 2);
            h.vignette(zone, [0.5, 0.5], l, 0, &[(Domepend, 0, 0, 0, 19)]);
            h.vignette(zone, [0.5, 0.5], l, 0, &[(Hallrunner, 0, 0, 0, p.textile)]);
            h.fit_item(Gallerywall, zone, 0, 0, l, p.wood);
        }
        let study = self.count().min(self.rooms.len() - 1);
        for (k, room) in self.rooms.iter().enumerate() {
            let style = p.next(k);
            let zone = room.zone();
            let area = room.area();
            let child = self.child(k);
            let free = k >= self.count();
            let rear = room.rear();
            let corner = if rear { 0 } else { 3 };
            let toward = if rear { 0 } else { 2 };
            let (wood, accent) = (style.wood, style.textile);
            // One working study, and a place to practise an interest in
            // spare rooms. Small homes can fold the study into a bedroom.
            if k == study || (area >= 17 && k > 0 && !free) {
                let desk = if style.wealth == 1 { Type } else { Terminal };
                let chair = style.pick(&[StudySeat, Exec, Meshchair], 4);
                let turn = if rear { 3 } else { 1 };
                if !h.vignette(
                    zone,
                    [if rear { 0. } else { 1. }, 0.46],
                    l,
                    turn,
                    &[
                        (desk, 0, 0, 0, wood),
                        (chair, desk.spec().size[0] / 2, desk.spec().size[1], 2, 17),
                    ],
                ) {
                    h.fit_item(Type, zone, corner, toward, l, wood);
                }
                h.fit_item(
                    if area >= 15 { Atlas } else { Library },
                    zone,
                    3 - corner,
                    turn,
                    l,
                    wood,
                );
            }
            if !free {
                let dresser = style.pick(&[Shaker, Lingerie, Voyager], 5);
                h.fit_item(dresser, zone, corner, toward, l, wood);
                if area >= 12 {
                    let closet = if area >= 18 && !child {
                        style.pick(&[Alder, Boothill, Archrobe], 7)
                    } else {
                        if child { Student } else { Woven }
                    };
                    h.fit_item(closet, zone, corner ^ 1, toward, l, wood);
                }
            }
            if child {
                let mat = style.pick(&[Meadows, Roadmap], 8);
                let toy = style.pick(&[Bear, Elephant, Rabbit], 9);
                let boxset = [(mat, 0, 0, 0, 14), (Play, 0, 0, 0, 2)];
                if !h.vignette(zone, [0.47, 0.51], l, 0, &boxset) {
                    h.fit_item(toy, zone, corner, toward, l, 5);
                    h.fit_item(mat, zone, corner ^ 1, toward, l, accent);
                } else if !h.vignette(
                    zone,
                    [0.12, 0.4],
                    l,
                    3,
                    &[(Stow, 0, 0, 0, wood), (toy, 0, 0, 0, accent)],
                ) {
                    h.fit_item(toy, zone, corner, toward, l, 5);
                }
                h.fit_item(
                    if area > 14 { Crafts } else { Storytime },
                    zone,
                    3 - corner,
                    1,
                    l,
                    wood,
                );
            } else {
                let rug = if area > 18 {
                    style.pick(&[Persian, Salon, Gallerycarpet, Tribal], 8)
                } else {
                    style.pick(
                        &[Ombre, Kilim, Trellisrug, Floralrug, Chevronrug, Archrug],
                        8,
                    )
                };
                h.vignette(
                    zone,
                    [0.5, if rear { 0.44 } else { 0.56 }],
                    l,
                    0,
                    &[(rug, 0, 0, 0, accent)],
                );
            }
            if free || (k == study && area > 13) {
                let instrument = style.pick(
                    &[Paint, Canvas, Strings, Keys, Stitch, Brassscope, Violin],
                    10,
                );
                h.fit_item(instrument, zone, corner ^ 1, toward, l, wood);
            }
            if free || area >= 18 {
                let chair = style.pick(&[BookNook, Sable], 11);
                h.vignette(
                    zone,
                    [0.89, if rear { 0.37 } else { 0.63 }],
                    l,
                    1,
                    &[(chair, 0, 0, 0, accent), (Tripod, 2, 0, 0, 0)],
                );
                h.fit_item(
                    style.pick(&[Fiddle, Snakeplant, Rubberpot], 12),
                    zone,
                    2,
                    2,
                    l,
                    wood,
                );
                if free {
                    h.fit_item(Atlas, zone, 0, 3, l, wood);
                }
            }
            let art = if child {
                style.pick(&[Rainbowart, Catprint, Moonart], 13)
            } else {
                style.pick(
                    &[
                        Wavesart,
                        Portraitart,
                        Fernprint,
                        Landscape,
                        Trioprint,
                        Fieldart,
                        Gallerywall,
                        Sunriseart,
                    ],
                    13,
                )
            };
            h.fit_item(art, zone, 3 - corner, (toward + 2) % 4, l, accent);
            let pendant = if area >= 16 {
                style.pick(&[Paperball, Sputnik, Rattan], 14)
            } else {
                Domepend
            };
            h.vignette(zone, [0.5, 0.43], l, 0, &[(pendant, 0, 0, 0, 19)]);
        }
    }
}

#[cfg(test)]
#[test]
fn every_frontage_has_private_rooms_with_a_real_door_onto_common_space() {
    for levels in 1..=2 {
        for w in 6..=28 {
            for d in 6..=28 {
                for left in [false, true] {
                    let s = Site {
                        bays: None,
                        levels,
                        w,
                        d,
                        left,
                        door: if left { 1 } else { w },
                        start: 1,
                        end: 1,
                        rear: 0,
                        roof: Roof::Hip,
                        roof_finish: 17,
                        siding: 0,
                        name: String::new(),
                        frame: Frame {
                            origin: Vec2::ZERO,
                            yaw: 0.,
                            scale: Vec2::ONE,
                            base: 0.,
                            rise: 3.,
                            flat: false,
                            storey: 0,
                        },
                    };
                    for members in 1..=8 {
                        let suites = Suites::plan(&s, members, false);
                        let line = (s.d * 3 / 5).clamp(3, s.d - 3);
                        let [x, y, u, v] =
                            suites.landing.unwrap_or([s.start, 0, s.start + w, line]);
                        assert!(!suites.rooms.is_empty());
                        for room in suites.rooms.iter().chain(suites.bathroom.iter()) {
                            let [l, t, r, b] = room.bounds;
                            let doors = room.door.tiles();
                            assert!(
                                doors
                                    .iter()
                                    .any(|&[a, b]| (x..u).contains(&a) && (y..v).contains(&b))
                            );
                            assert!(
                                doors
                                    .iter()
                                    .any(|&[a, z]| (l..r).contains(&a) && (t..b).contains(&z))
                            );
                            assert!(r - l >= 2 && b - t >= 2);
                        }
                    }
                }
            }
        }
    }
}
