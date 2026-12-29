//! Back lots, side passages and corner plots. A city address finishes the
//! ground out to its neighbours: parking courts, service alleys, workshops
//! and planted courtyards. They carry no occupants and are never simulated.
use super::*;
use crate::city::Service;
use glam::vec2;

/// Asphalt with painted bays, a jointed service slab, court pavers and a
/// marked games court. The first two weather with oil, tyres and patches.
pub(super) const PARKING: f32 = 11.2;
const SLAB: f32 = 11.3;
pub(super) const PAVERS: f32 = 11.4;
const COURT: f32 = 11.45;
/// Painted bays are 2.6 m wide and 5.2 m deep, as in the shader.
pub(super) const BAY: f32 = 2.6;
pub(super) const ROW: f32 = 5.2;

pub(super) const TARMAC: Vec3 = vec3(0.315, 0.325, 0.34);
const CONCRETE: Vec3 = vec3(0.60, 0.585, 0.55);
const FREIGHT: [u32; 5] = [0x99442e, 0x456573, 0x4b6257, 0x9c835a, 0x6f7577];

/// The strips behind a parcel and past its two sides, as parcels which share
/// its street front. `yard` holds their depths.
fn strips(p: Parcel, yard: [f32; 3]) -> impl Iterator<Item = (usize, Parcel)> {
    let e = p.size * 0.5;
    let [rear, left, right] = yard;
    [
        (vec2(0., e.y + rear * 0.5), vec2(p.size.x, rear)),
        (vec2(-e.x - left * 0.5, 0.), vec2(left, p.size.y)),
        (vec2(e.x + right * 0.5, 0.), vec2(right, p.size.y)),
    ]
    .into_iter()
    .enumerate()
    .filter(|(_, (_, size))| size.min_element() >= 0.5)
    .map(move |(i, (at, size))| {
        let parcel = Parcel {
            pos: p.locate(at),
            front: p.front,
            size,
            yaw: p.yaw,
        };
        (i, parcel)
    })
}

pub fn back_lot(land: &Land, lot: &Lot, yard: [f32; 3], parts: &mut Vec<Piece>, style: Style) {
    let house = lot.zone == Zone::Housing && lot.stage == 1;
    let style = style.infill(lot.seed);
    // Beyond a garden of ordinary depth the land stays as it was.
    let yard = if house {
        [yard[0].min(6.5), yard[1].min(11.), yard[2].min(11.)]
    } else {
        yard
    };
    for (i, parcel) in strips(lot.parcel, yard) {
        // Finishes follow the main building and levels follow the land.
        let seed = hash(lot.seed ^ (0x51f3 + i as u32));
        let mut kit = Kit::new(land, parcel, seed, parts, style);
        // One frame for the whole address. It settles onto the land later.
        let level = surface(land, lot.parcel);
        kit.elevation = level;
        if house {
            kit.lawn_edge(i, lot.wealth);
            continue;
        }
        let plan = kit.family.finish(lot.plan(), lot.seed);
        if i == 0 {
            kit.rear_yard(plan, lot);
        } else {
            kit.side_yard(plan, lot, if i == 1 { -1. } else { 1. });
        }
    }
}

/// Staff parking and equipment around public buildings and utilities.
pub fn civic_yard(land: &Land, site: &Site, yard: [f32; 3], parts: &mut Vec<Piece>) {
    let p = site.parcel;
    let seed = pair(p.pos.x as i32, p.pos.y as i32);
    let works = matches!(site.kind, Service::Power | Service::Water | Service::Waste);
    let school = matches!(
        site.kind,
        Service::School | Service::HighSchool | Service::College
    );
    let visitors = matches!(
        site.kind,
        Service::Library | Service::Museum | Service::Tower | Service::TownHall
    );
    // Keep the public entrance clear. Only build visitor parking along
    // a flank wide enough for both a row of cars and an accessible aisle.
    let parking = if yard[2] >= yard[1] { 2 } else { 1 };
    for (i, parcel) in strips(p, yard) {
        let mut kit = Kit::new(
            land,
            parcel,
            hash(seed ^ (0x51f3 + i as u32)),
            parts,
            Style::Auto,
        );
        kit.elevation = surface(land, p);
        let accent = color(if works { 0x5f7480 } else { 0x7c5a48 });
        if visitors && i == parking && parcel.size.x >= ROW + 5.6 {
            let side = if i == 1 { -1. } else { 1. };
            kit.parking_row(side, 4., true);
            // This strip reaches the same curb as the main building,
            // opposite a different point on the road.
            kit.parcel.front += parcel.pos - p.pos;
            kit.curb = crate::road::grade(land, kit.parcel.front);
            let lane = side * (parcel.size.x * 0.5 - 3.24);
            kit.slope(lane, 3.87, 0.012, TARMAC, 11.1);
        } else if site.kind.landscaped() && (i > 0 || !school) {
            kit.lawn_edge(i, 2);
        } else if parcel.size.min_element() < 3.2 {
            kit.alley();
        } else if i > 0 {
            kit.flank(if i == 1 { -1. } else { 1. }, works, accent);
        } else if school {
            // A deep classroom block has no vehicle access through it.
            // Keep the enclosed part of the campus for students on foot.
            kit.courtyard(2, true);
        } else if works && parcel.size.y < 13. {
            kit.service(accent);
        } else if parcel.size.y > 8. {
            kit.parking(2);
        } else {
            kit.courtyard(2, false);
        }
    }
}

impl Kit<'_> {
    fn ground(&mut self, tint: Vec3, material: f32, code: f32) {
        let s = self.parcel.size;
        self.block(
            vec3(0., -PAD_DEPTH, 0.),
            vec3(s.x, PAD_DEPTH, s.y),
            tint,
            material,
            DISTRICT,
        );
        let ground = self.parts.last_mut().unwrap();
        ground.data.color[3] = code;
        ground.mount = if material == LAWN {
            Mount::Plot
        } else {
            Mount::Paint
        };
    }

    /// More garden: behind a house up to its neighbour, or beside the last
    /// one of a row up to the corner, with trees along the open side.
    fn lawn_edge(&mut self, face: usize, wealth: u8) {
        let s = self.parcel.size;
        let tint = self.lawn(wealth);
        self.ground(tint, LAWN, self.r(301));
        let across = face == 0;
        let (length, breadth) = if across { (s.x, s.y) } else { (s.y, s.x) };
        if breadth < 2.2 {
            return;
        }
        let foliage = color(0x405d30).lerp(color(0x849444), self.r(47) * 0.64);
        let count = (length / 6.6).round().max(1.) as u32;
        let step = length / count as f32;
        let out = if face == 1 { -1. } else { 1. };
        for i in 0..count {
            let along = (i as f32 + 0.5) * step - length * 0.5 + (self.r(70 + i) - 0.5) * 1.8;
            let place = |out_by: f32| {
                if across {
                    vec3(along, 0., out_by)
                } else {
                    vec3(out * out_by, 0., along)
                }
            };
            // The street side of a corner stays clear for drivers to see.
            let clear = !across && along < -length * 0.5 + 4.;
            let roll = self.r(90 + i);
            if !clear && breadth > 4.4 && roll < 0.55 {
                let h = (5. + 4.2 * self.r(110 + i)).min(breadth * 1.15);
                self.tree_at(place(breadth * 0.5 - 0.37 * h - 0.2), h, 130 + i);
            } else if roll < 0.82 {
                let size = 0.9 + 0.7 * self.r(150 + i);
                self.piece(
                    Shape::Scrub,
                    place(breadth * 0.5 - 1.1),
                    vec3(size * 1.5, size, size * 1.5),
                    foliage.lerp(color(0x969946), 0.5 * self.r(170 + i)),
                    1.8,
                    STREET,
                );
            }
        }
    }

    fn rear_yard(&mut self, p: Plan, lot: &Lot) {
        let d = self.parcel.size.y;
        if d < 3.2 {
            self.alley();
            return;
        }
        let pick = self.r(1);
        match lot.zone {
            Zone::Industry => self.works_yard(p, lot),
            Zone::Housing => {
                if d > 10. && pick < 0.30 {
                    self.annex(p, lot);
                } else if d > 11. && pick < 0.52 {
                    self.parking(lot.stage);
                } else if d > 7. && pick < 0.70 {
                    self.garages(p);
                } else {
                    self.courtyard(lot.wealth, false);
                }
            }
            _ => {
                if d > 9. && pick < 0.46 {
                    self.annex(p, lot);
                } else if d > 8. {
                    self.parking(lot.stage);
                } else {
                    self.service(p.accent);
                }
            }
        }
    }

    fn alley(&mut self) {
        let s = self.parcel.size;
        self.ground(CONCRETE * 0.86, SLAB, 0.);
        let across = s.x > s.y;
        let length = s.max_element();
        let width = s.min_element();
        if width < 1.3 {
            return;
        }
        for i in 0..(length / 6.4) as u32 {
            if self.r(20 + i) < 0.34 {
                continue;
            }
            let along = (i as f32 + 0.5) * 6.4 - length * 0.5 + self.r(40 + i) * 2.;
            let at = if across {
                vec3(along, 0., 0.)
            } else {
                vec3(0., 0., along)
            };
            if self.r(60 + i) < 0.5 {
                self.bins(at, across);
            } else {
                self.block(at, vec3(0.94, 0.88, 0.94), STEEL * 1.15, SHED, STREET);
                self.tube(at + Vec3::Y * 0.88, 0.7, 0.07, CHARCOAL, METAL, CLOSE);
            }
        }
    }

    fn bins(&mut self, at: Vec3, across: bool) {
        for i in [-0.42, 0.42] {
            let q = at + if across { Vec3::X } else { Vec3::Z } * i;
            let tint = color(if i < 0. { 0x3f5d4b } else { 0x3d4d5e });
            self.block(q, vec3(0.66, 1.02, 0.70), tint, PLASTER, CLOSE);
            self.block(
                q + Vec3::Y * 1.02,
                vec3(0.72, 0.09, 0.78),
                tint * 0.7,
                PLASTER,
                CLOSE,
            );
        }
    }

    /// Steel refuse container with a split lid, against a wall.
    fn dumpster(&mut self, at: Vec3, salt: u32) {
        let tint = color([0x3e5f4c, 0x3c5a73, 0x7a4a35, 0x59605c][(self.r(salt) * 4.) as usize]);
        self.block(at, vec3(2.05, 1.18, 1.22), tint, CONTAINER, STREET);
        for side in [-0.51, 0.51] {
            self.block(
                at + vec3(side, 1.18, 0.),
                vec3(0.98, 0.10, 1.28),
                CHARCOAL * (0.86 + side * 0.4),
                PLASTER,
                CLOSE,
            );
        }
    }

    /// Boundary along the rear, with piers at regular bays.
    fn back_wall(&mut self, height: f32, tint: Vec3, material: f32) {
        let s = self.parcel.size;
        let z = s.y * 0.5 - 0.13;
        self.block(
            vec3(0., 0., z),
            vec3(s.x, height, 0.17),
            tint,
            material,
            BLOCK,
        );
        self.block(
            vec3(0., height, z),
            vec3(s.x, 0.09, 0.31),
            STONE,
            PLASTER,
            STREET,
        );
        let bays = (s.x / 5.2).round().max(1.) as i32;
        for i in 0..=bays {
            let x = (i as f32 / bays as f32 - 0.5) * (s.x - 0.36);
            self.block(
                vec3(x, 0., z),
                vec3(0.36, height + 0.17, 0.32),
                tint * 0.94,
                PLASTER,
                STREET,
            );
        }
    }

    fn boundary(&mut self) {
        let (tint, material, height) = match self.family {
            Family::Heritage => (color(0x91533f), PLASTER, 1.75),
            Family::Contemporary => (color(0xb7b5ad), PLASTER, 1.45),
            Family::Garden => (color(0x8b6a4a), TIMBER, 1.70),
        };
        self.back_wall(height, tint, material);
    }

    pub(super) fn yard_lamp(&mut self, at: Vec3) {
        self.tube(at, 0.15, 5.6, CHARCOAL, METAL, STREET);
        self.block(
            at + Vec3::Y * 5.55,
            vec3(0.95, 0.12, 0.34),
            color(0xffe4b4),
            LIGHT,
            STREET,
        );
    }

    /// A street tree in an iron-edged planter or a square pit.
    pub(super) fn boxed_tree(&mut self, at: Vec3, height: f32, salt: u32) {
        let raised = self.r(salt) > 0.45;
        if raised {
            self.block(at, vec3(1.72, 0.52, 1.72), STONE * 0.93, PLASTER, STREET);
            self.block(
                at + Vec3::Y * 0.5,
                vec3(1.46, 0.09, 1.46),
                color(0x57683a),
                HEDGE,
                STREET,
            );
        } else {
            self.block(at, vec3(1.6, 0.035, 1.6), color(0x4a3b2c), PLASTER, CLOSE);
        }
        let base = if raised { 0.45 } else { 0. };
        self.tree_at(at + Vec3::Y * base, height, salt);
    }

    pub(super) fn parked(&mut self, x: f32, z: f32, turned: bool, salt: u32) {
        self.car(vec3(x, 0., z), salt);
        if turned {
            self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::FRAC_PI_2;
        } else if self.r(salt ^ 733) > 0.6 {
            self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::PI;
        }
    }

    fn parking(&mut self, stage: u8) {
        let s = self.parcel.size;
        let double = s.y > 2. * ROW + 5.4;
        self.ground(TARMAC, PARKING, if double { 2. } else { 1. });
        self.boundary();
        let count = ((s.x - 0.8) / BAY).floor() as u32;
        let busy = 0.38 + 0.13 * stage as f32;
        for row in 0..if double { 2 } else { 1 } {
            let z = (s.y * 0.5 - ROW * 0.5 - 0.35) * if row == 0 { 1. } else { -1. };
            for i in 0..count {
                // End bays are kept for trees where the row allows it.
                let x = (i as f32 + 0.5 - count as f32 * 0.5) * BAY;
                let salt = 200 + row * 40 + i;
                if (i == 0 || i + 1 == count) && self.r(salt + 7) < 0.55 {
                    self.boxed_tree(vec3(x, 0., z), 4.6 + 2.4 * self.r(salt + 3), salt);
                } else if self.r(salt) < busy {
                    self.parked(x, z, false, salt);
                }
                if row == 0 || s.y > 14. {
                    self.block(
                        vec3(x, 0., z + 2.42 * if row == 0 { 1. } else { -1. }),
                        vec3(1.75, 0.12, 0.17),
                        STONE,
                        PLASTER,
                        CLOSE,
                    );
                }
            }
        }
        self.yard_lamp(vec3(-s.x * 0.5 + 0.55, 0., 0.));
        if s.x > 17. {
            self.yard_lamp(vec3(s.x * 0.5 - 0.55, 0., 0.));
        }
    }

    /// Low building across the back of the plot, with its own roof plant and
    /// a delivery court beside it. Fills the middle of a block at a scale
    /// between the towers and the yards.
    fn annex(&mut self, p: Plan, lot: &Lot) {
        let s = self.parcel.size;
        self.ground(CONCRETE * 0.94, SLAB, 1.);
        let w = s.x * (0.56 + 0.30 * self.r(2));
        let d = (s.y * (0.46 + 0.16 * self.r(3))).min(13.5);
        let side = if self.r(4) < 0.5 { -1. } else { 1. };
        let floors = 1 + (self.r(5) * (lot.stage as f32 + 0.6)) as u32;
        let height = floors as f32 * 3.5;
        let base = vec3(side * (s.x - w) * 0.5, 0., (s.y - d) * 0.5 - 0.25);
        let brick = lot.zone == Zone::Housing || self.r(6) < 0.5;
        let wall = p
            .wall
            .lerp(color(if brick { 0x9a6048 } else { 0xa9a598 }), 0.55);
        self.block(
            base,
            vec3(w, height, d),
            wall,
            if brick { BRICK_BAY } else { OFFICE_BAY },
            FAR,
        );
        let face = base.z - d * 0.5;
        let doors = ((w - 1.6) / 4.2).max(1.) as i32;
        let slot = |i: i32| (i as f32 + 0.5 - doors as f32 * 0.5) * 4.2;
        let staff = doors / 2;
        if doors > 1 {
            self.staff_entry(vec3(base.x, 0., face), slot(staff), p.accent);
        }
        self.block(
            base + vec3(0., -0.02, 0.2),
            vec3(w + 0.16, 0.6, d - 0.14),
            wall * 0.62,
            PLASTER,
            STREET,
        );
        self.rooftop(base.x, height, base.z, w, d);
        for i in 0..doors {
            let x = base.x + slot(i);
            if doors == 1 || i != staff {
                self.block(
                    vec3(x, 0., face - 0.07),
                    vec3(3.0, 2.95, 0.2),
                    p.accent.lerp(STEEL, 0.5),
                    ROLLER,
                    STREET,
                );
                self.block(
                    vec3(x, 3.02, face - 0.62),
                    vec3(3.5, 0.13, 1.25),
                    CHARCOAL,
                    METAL,
                    STREET,
                );
            }
        }
        let open = base.z - d * 0.5 + s.y * 0.5;
        let z = -s.y * 0.5 + open * 0.42;
        let free = -side;
        self.dumpster(vec3(free * (s.x * 0.5 - 1.5), 0., s.y * 0.5 - 1.3), 31);
        if s.x - w > 4.4 {
            self.dumpster(vec3(free * (s.x * 0.5 - 1.5), 0., s.y * 0.5 - 3.3), 32);
        }
        if open > 5.6 {
            for i in 0..3 {
                if self.r(50 + i) < 0.6 {
                    self.parked((i as f32 - 1.) * s.x * 0.29, z, true, 70 + i);
                }
            }
        }
    }

    fn garages(&mut self, p: Plan) {
        let s = self.parcel.size;
        self.ground(TARMAC * 1.12, PARKING, 0.);
        let count = ((s.x - 0.7) / 3.05).floor().max(1.);
        let width = count * 3.05;
        let depth = (s.y - 1.).min(5.7);
        let z = (s.y - depth) * 0.5 - 0.12;
        let wall = p.wall.lerp(color(0x8f7261), 0.5);
        self.block(
            vec3(0., 0., z),
            vec3(width, 2.72, depth),
            wall,
            PLASTER,
            DISTRICT,
        );
        self.block(
            vec3(0., 2.7, z - 0.12),
            vec3(width + 0.34, 0.2, depth + 0.42),
            CHARCOAL * 1.2,
            SEAM,
            DISTRICT,
        );
        for i in 0..count as i32 {
            let x = (i as f32 + 0.5 - count * 0.5) * 3.05;
            let paint = if self.r(80 + i as u32) < 0.7 {
                p.accent.lerp(STONE, 0.32)
            } else {
                STONE * 0.94
            };
            self.block(
                vec3(x, 0.02, z - depth * 0.5 - 0.02),
                vec3(2.5, 2.24, 0.13),
                paint,
                ROLLER,
                STREET,
            );
        }
        if s.y - depth > 5.4 {
            for i in 0..3 {
                if self.r(100 + i) < 0.42 {
                    self.parked((i as f32 - 1.) * s.x * 0.3, -s.y * 0.5 + 1.4, true, 110 + i);
                }
            }
        }
    }

    /// Shared residents' court: paving, raised beds, benches and one small
    /// framed lawn or a painted games court.
    fn courtyard(&mut self, wealth: u8, school: bool) {
        let s = self.parcel.size;
        let paving = color(0xb9a68c).lerp(color(0xa8a39a), self.r(3));
        self.ground(paving, PAVERS, 0.);
        if s.y > 6. {
            self.boundary();
        }
        let sport = s.y > 13. && s.x > 17. && (school || self.r(4) < 0.42);
        let inner = vec3((s.x - 7.4).max(2.), 0.12, (s.y - 6.2).max(1.4));
        if sport {
            let tint = color([0x4f7f6b, 0x9c5a41, 0x47708c][(self.r(5) * 3.) as usize]);
            self.block(
                Vec3::ZERO,
                vec3(inner.x.min(17.), 0.06, inner.z.min(10.5)),
                tint,
                COURT,
                BLOCK,
            );
            for side in [-1., 1.] {
                let x = side * (inner.x.min(17.) * 0.5 - 0.2);
                self.tube(vec3(x, 0., 0.), 0.14, 3.2, CHARCOAL, METAL, STREET);
                self.block(
                    vec3(x, 2.7, 0.),
                    vec3(0.09, 1.05, 1.7),
                    WHITE,
                    PLASTER,
                    STREET,
                );
            }
        } else if s.y > 8. {
            self.block(
                Vec3::ZERO,
                inner + vec3(0.4, 0.05, 0.4),
                STONE,
                PLASTER,
                STREET,
            );
            self.block(
                Vec3::Y * 0.02,
                inner + Vec3::Y * 0.09,
                color(0x66763f),
                LAWN,
                STREET,
            );
        }
        let count = (s.x / 5.4) as u32;
        for i in 0..count {
            let x = (i as f32 + 0.5 - count as f32 * 0.5) * (s.x / count as f32);
            for (j, side) in [-1., 1.].into_iter().enumerate() {
                let salt = 300 + i * 4 + j as u32;
                if (s.y < 5. && j == 1) || (school && j == 0 && x.abs() < 3.2) {
                    continue;
                }
                let z = if s.y < 5. {
                    0.
                } else {
                    side * (s.y * 0.5 - 1.7)
                };
                if self.r(salt) < 0.64 {
                    self.boxed_tree(vec3(x, 0., z), 4.8 + 2.7 * self.r(salt + 900), salt);
                } else {
                    self.seat(vec3(x, 0., z), 2.1);
                }
            }
        }
        if wealth > 1 {
            self.yard_lamp(vec3(-s.x * 0.5 + 1.5, 0., 0.));
        } else {
            self.dumpster(vec3(s.x * 0.5 - 1.6, 0., s.y * 0.5 - 1.25), 33);
        }
    }

    fn seat(&mut self, at: Vec3, width: f32) {
        self.block(
            at + Vec3::Y * 0.36,
            vec3(width, 0.09, 0.52),
            color(0x8d6240),
            TIMBER,
            CLOSE,
        );
        for side in [-1., 1.] {
            self.block(
                at + Vec3::X * side * (width * 0.5 - 0.2),
                vec3(0.12, 0.37, 0.48),
                CHARCOAL,
                METAL,
                CLOSE,
            );
        }
    }

    fn service(&mut self, accent: Vec3) {
        let s = self.parcel.size;
        self.ground(CONCRETE * 0.9, SLAB, 1.);
        self.boundary();
        let mut x = -s.x * 0.5 + 1.7;
        let mut i = 0;
        while x < s.x * 0.5 - 1.4 {
            let roll = self.r(400 + i);
            let back = s.y * 0.5 - 1.25;
            if roll < 0.32 {
                self.dumpster(vec3(x, 0., back), 410 + i);
            } else if roll < 0.52 {
                self.crates(vec3(x, 0., back), 420 + i);
            } else if roll < 0.68 {
                self.block(
                    vec3(x, 0., back - 0.1),
                    vec3(2.1, 1.75, 1.5),
                    STEEL.lerp(accent, 0.12),
                    SHED,
                    STREET,
                );
            }
            x += 2.9;
            i += 1;
        }
        if s.y > 5. && self.r(430) < 0.6 {
            self.parked(s.x * 0.18, -s.y * 0.5 + 1.5, true, 431);
        }
    }

    fn crates(&mut self, at: Vec3, salt: u32) {
        let levels = 1 + (self.r(salt) * 3.) as u32;
        for i in 0..levels {
            let y = i as f32 * 0.93;
            self.block(
                at + Vec3::Y * y,
                vec3(1.28, 0.13, 1.18),
                COPPER,
                TIMBER,
                CLOSE,
            );
            self.block(
                at + Vec3::Y * (y + 0.13),
                vec3(1.2, 0.78, 1.1),
                color(0xb08d5d) * (0.86 + 0.2 * self.r(salt + i)),
                TIMBER,
                STREET,
            );
        }
    }

    fn works_yard(&mut self, p: Plan, lot: &Lot) {
        let s = self.parcel.size;
        self.ground(color(0x77756d), SLAB, 2.);
        self.back_wall(2.1, color(0x8b8e8a), CONTAINER);
        let roll = self.r(1);
        if s.y > 11. && roll < 0.36 {
            // Second shed with a ridge vent, behind the main hall.
            let w = s.x * 0.72;
            let d = (s.y * 0.52).min(14.);
            let h = 4.6 + 1.1 * lot.stage as f32;
            let base = vec3(-(s.x - w) * 0.5 + 0.5, 0., (s.y - d) * 0.5 - 0.6);
            self.block(base, vec3(w, h, d), p.wall * 0.93, FACTORY, FAR);
            self.piece(
                Shape::Gable,
                base + Vec3::Y * h,
                vec3(w + 0.5, 1.9, d + 0.5),
                p.tile.lerp(STEEL, 0.5),
                SEAM,
                FAR,
            );
            self.block(
                base + Vec3::Y * (h + 1.72),
                vec3(w * 0.7, 0.62, 0.9),
                STEEL,
                METAL,
                BLOCK,
            );
            self.dumpster(vec3(s.x * 0.5 - 1.5, 0., s.y * 0.5 - 1.6), 34);
            self.crates(vec3(s.x * 0.5 - 1.5, 0., s.y * 0.5 - 4.1), 35);
        } else if s.y > 7.5 && roll < 0.75 {
            // Freight stacked in lanes, three high at most.
            let lanes = ((s.x - 2.) / 3.1) as u32;
            let rows = ((s.y - 1.) / 6.9).min(3.) as u32;
            for i in 0..lanes {
                for j in 0..rows {
                    let salt = 500 + i * 5 + j;
                    let stack = (self.r(salt) * (1.7 + lot.stage as f32 * 0.8)) as u32;
                    for k in 0..stack {
                        let tint = color(FREIGHT[(self.r(salt * 7 + k) * 5.) as usize]);
                        self.block(
                            vec3(
                                (i as f32 + 0.5 - lanes as f32 * 0.5) * 3.1,
                                k as f32 * 2.45,
                                s.y * 0.5 - 3.75 - j as f32 * 6.6,
                            ),
                            vec3(2.44, 2.44, 6.06),
                            tint,
                            CONTAINER,
                            BLOCK,
                        );
                    }
                }
            }
        } else {
            for i in 0..(s.x / 3.4) as u32 {
                let x = (i as f32 + 0.5) * 3.4 - s.x * 0.5;
                let z = s.y * 0.5 - 1.4;
                match (self.r(540 + i) * 4.) as u32 {
                    0 => self.crates(vec3(x, 0., z), 550 + i),
                    1 => self.dumpster(vec3(x, 0., z), 560 + i),
                    2 => {
                        let h = 2.4 + 1.8 * self.r(570 + i);
                        self.tube(vec3(x, 0., z - 0.2), 1.9, h, STONE, TANK, BLOCK);
                        self.tube(vec3(x, h, z - 0.2), 1.1, 0.2, CHARCOAL, METAL, STREET);
                    }
                    _ => {}
                }
            }
        }
        self.yard_lamp(vec3(-s.x * 0.5 + 0.6, 0., -s.y * 0.5 + 1.));
    }

    /// Passages, driveways and the open corner of a block.
    fn side_yard(&mut self, p: Plan, lot: &Lot, side: f32) {
        self.flank(side, lot.zone == Zone::Industry, p.accent);
    }

    fn parking_row(&mut self, side: f32, code: f32, lamps: bool) {
        let s = self.parcel.size;
        self.ground(TARMAC, PARKING, code * side);
        let count = ((s.y - 3.) / BAY).floor() as u32;
        for i in 0..count {
            let z = (i as f32 + 0.5 - count as f32 * 0.5) * BAY;
            let x = -side * (s.x * 0.5 - ROW * 0.5 - 0.35);
            if self.r(620 + i) < 0.55 {
                self.parked(x, z, true, 640 + i);
            }
        }
        for i in 0..3 {
            let z = (i as f32 - 1.) * (s.y * 0.5 - 1.6);
            if lamps {
                self.yard_lamp(vec3(side * (s.x * 0.5 - 0.6), 0., z));
            } else {
                self.boxed_tree(
                    vec3(side * (s.x * 0.5 - 1.15), 0., z),
                    5.2 + 2. * self.r(660 + i),
                    660 + i,
                );
            }
        }
    }

    fn flank(&mut self, side: f32, industry: bool, accent: Vec3) {
        let s = self.parcel.size;
        if s.x < 2.3 {
            self.alley();
            return;
        }
        let front = -s.y * 0.5;
        if s.x < 5.6 {
            self.ground(TARMAC * 1.1, SLAB, 0.);
            for i in 0..3 {
                if self.r(600 + i) < 0.48 {
                    self.parked(
                        side * (s.x * 0.5 - 1.35),
                        front + 7.5 + i as f32 * 6.6,
                        false,
                        610 + i,
                    );
                }
            }
            self.dumpster(vec3(-side * (s.x * 0.5 - 1.3), 0., s.y * 0.5 - 1.2), 36);
            return;
        }
        if industry || self.r(601) < 0.40 {
            // Bays along the flank, entered from the cross street.
            self.parking_row(side, 3., industry);
            return;
        }
        // A small public corner with trees, benches and a kiosk.
        let paving = color(0xb3a591).lerp(color(0x9f9d98), self.r(602));
        self.ground(paving, PAVERS, 0.);
        let rows = (s.y / 6.4) as u32;
        for i in 0..rows {
            let z = (i as f32 + 0.5 - rows as f32 * 0.5) * (s.y / rows as f32);
            let salt = 680 + i;
            self.boxed_tree(
                vec3(side * (s.x * 0.5 - 1.5), 0., z),
                5.6 + 2.9 * self.r(salt + 50),
                salt,
            );
            if s.x > 8. && self.r(salt + 90) < 0.7 {
                self.seat(vec3(-side * (s.x * 0.5 - 2.6), 0., z), 2.2);
            }
        }
        if s.x > 7. && self.r(603) < 0.6 {
            let at = vec3(-side * 0.7, 0., front + 5.2);
            self.block(at, vec3(2.9, 2.55, 2.3), accent, SHED, BLOCK);
            self.block(
                at + vec3(0., 1.0, -1.17),
                vec3(2.3, 1.15, 0.08),
                DARK_GLASS,
                GLASS,
                CLOSE,
            );
            self.block(
                at + vec3(0., 2.5, -0.3),
                vec3(3.5, 0.17, 3.2),
                CHARCOAL,
                METAL,
                BLOCK,
            );
        }
    }
}
