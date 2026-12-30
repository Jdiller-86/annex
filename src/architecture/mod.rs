//! A parcel's occupancy and visible footprint share the same deterministic plan.
//! Dimensions are metres. Modules use local coordinates relative to the site's centre.
mod civic;
mod farm;
mod housing;
mod plans;
pub(crate) use plans::elevations;
#[cfg(feature = "households")]
pub(crate) use plans::{dwelling, dwelling_bays};
mod production;
mod redevelopment;
mod rooftops;
mod settle;
#[cfg(test)]
mod showcase;
mod streetscape;
mod style;
#[cfg(test)]
mod tests;
mod yard;

pub use rooftops::dress;
pub(crate) use settle::{KERB, MAP_LIFT, settle};
pub use streetscape::plant;
pub(crate) use streetscape::verge::{Clearance, plant_verge};
use style::Family;
pub use style::Style;
pub use yard::{back_lot, civic_yard};

use crate::{
    city::{Lot, Parcel, Site, Zone, plots::GAP},
    construction::{FAR, surface},
    foliage::Species,
    land::{Land, hash, pair, random, world},
    mesh::{Instance, Mount, Piece, Shape},
};
use glam::{Vec3, Vec3Swizzles, vec3};

pub const DETAIL_RANGES: [f32; 4] = [CLOSE, STREET, BLOCK, DISTRICT];
#[cfg(test)]
const STYLES: [Style; 4] = [
    Style::Auto,
    Style::Heritage,
    Style::Contemporary,
    Style::Garden,
];
/// By this range a five centimetre spindle covers a third of a pixel
/// at 1080p. The porch frame remains visible through CLOSE.
pub(crate) const JOINERY: f32 = 186.;
const CLOSE: f32 = 410.;
const STREET: f32 = 850.;
pub(crate) const BLOCK: f32 = 1850.;
/// A house's dormers, fascia and chimneys read as one skyline long after
/// windows, cars and garden furniture have disappeared.
pub(crate) const HOUSE_ROOF: f32 = 2780.;
const DISTRICT: f32 = 3600.;
const PAD_DEPTH: f32 = 4.6;
/// Houses on narrower plots keep their garage behind them.
const SLIM: f32 = 19.4;
const PLASTER: f32 = 0.;
const BRICK: f32 = 3.;
const SIDING: f32 = 3.1;
const APARTMENT: f32 = 3.2;
const OFFICE: f32 = 3.3;
const CURTAIN: f32 = 3.4;
const SHOP: f32 = 3.5;
// The facade material family rounds to the nearest tenth. Fit the
// 16 retail subtypes on exact binary steps below the next family.
// Offices, tower lobbies and unlet row units keep plain plate glass.
fn window_display(label: usize) -> f32 {
    debug_assert!(label < 16);
    SHOP + (label + 1) as f32 / 512.
}
const FACTORY: f32 = 3.6;
// The street bays of a loading hall take doors instead of a window band.
// Side and rear elevations, clerestories and upper floors keep their finish.
const LOADING: f32 = 3.61;
const BRICK_BAY: f32 = 3.02;
const OFFICE_BAY: f32 = 3.31;
const BARN: f32 = 3.7;
const APPARATUS: f32 = 3.82;
const PUBLIC: f32 = 3.8;
// One accessible, recessed entrance on the street-facing side. These
// subtypes retain the window family of the brick or public wall.
pub(crate) const SCHOOL_EXIT: f32 = 3.01;
pub(crate) const LOBBY: f32 = 3.81;
pub(crate) const GLAZED_LOBBY: f32 = 3.41;
const METAL: f32 = 4.;
// Each roof module gets its own surface treatment on an instanced solid.
const CHILLER: f32 = 4.3;
const ROOF_LIGHT: f32 = 4.4;
const DRUM: f32 = 4.5;
const MEMBRANE: f32 = 4.6;
const TERRACE: f32 = 4.7;
const LANTERN: f32 = 4.8;
const HANDRAIL: f32 = 4.9;
const GLASS: f32 = 5.;
const SWIMMING_POOL: f32 = 5.2;
const PARASOL: f32 = 5.3;
const PLANTER: f32 = 5.4;
const VEGETABLES: f32 = 5.5;
const FLAGSTONES: f32 = 5.6;
const CLOCK: f32 = 5.7;
const GARDEN_SEAT: f32 = 5.9;
const DECK_HEIGHT: f32 = 0.16;
const SHINGLE: f32 = 6.;
const SEAM: f32 = 6.1;
const CHIMNEY: f32 = 6.2;
const POTS: f32 = 6.3;
const ORIEL: f32 = 6.4;
const STEEPLE: f32 = 6.5;
const DORMER: f32 = 6.6;
const BELFRY: f32 = 6.7;
const ATRIUM: f32 = 6.8;
const FIELD: f32 = 9.;
const LAWN: f32 = 10.;
const SOD: f32 = 10.1;
const HEDGE: f32 = 10.2;
const TIMBER: f32 = 10.3;
const CANVAS: f32 = 10.4;
pub(crate) const PAVEMENT: f32 = 11.;
pub(crate) const PORCH_LIGHT: f32 = 12.1;
const LIGHT: f32 = 12.;
const CONTAINER: f32 = 15.;
const ROLLER: f32 = 15.1;
const TANK: f32 = 15.2;
const SOLAR: f32 = 15.3;
const DOOR: f32 = 15.4;
const SHED: f32 = 15.5;
const DRIVE_THROUGH: f32 = 15.51;
const VINES: f32 = 15.6;
const HAY: f32 = 15.7;

const STONE: Vec3 = vec3(0.72, 0.695, 0.66);
const WHITE: Vec3 = vec3(0.92, 0.91, 0.88);
const CHARCOAL: Vec3 = vec3(0.23, 0.25, 0.265);
const STEEL: Vec3 = vec3(0.53, 0.565, 0.57);
const COPPER: Vec3 = vec3(0.47, 0.255, 0.17);
const DARK_GLASS: Vec3 = vec3(0.19, 0.28, 0.335);

fn color(hex: u32) -> Vec3 {
    vec3(
        (hex >> 16 & 255) as f32,
        (hex >> 8 & 255) as f32,
        (hex & 255) as f32,
    ) / 255.
}

#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub width: f32,
    pub depth: f32,
    pub floors: u32,
    pub floor_height: f32,
    pub capacity: u32,
    pub wall: Vec3,
    pub tile: Vec3,
    pub accent: Vec3,
}

impl Parcel {
    /// Bucket along the street, with independent choices across its centre line.
    /// The choice is stable when a neighbour upgrades or the street is split.
    fn frontage(self) -> (usize, usize) {
        let u = self.along();
        let flip = if u.x.abs() > u.y.abs() {
            u.x < 0.
        } else {
            u.y < 0.
        };
        let axis = if flip { -u } else { u };
        // Shorter than the narrowest plot, so that no two neighbours agree.
        let along = (self.front.dot(axis) / 12.6).round() as i32;
        let street = (self.front.dot(axis.perp()) / 9.).round() as i32;
        let shift = hash(pair(street, (axis.y * 9.).round() as i32)) % 337;
        ((along + 1024 + shift as i32) as usize, usize::from(flip))
    }
    /// One number for both sides of a stretch of street. Neighbours use it
    /// to agree on a building line, their lawns and a few colours.
    fn street(self) -> u32 {
        let u = self.along();
        let axis = if u.x.abs() > u.y.abs() {
            u * u.x.signum()
        } else {
            u * u.y.signum()
        };
        let line = (self.front.dot(axis.perp()) / 9.).round() as i32;
        let stretch = (self.front.dot(axis) / 230.).floor() as i32;
        hash(pair(line, stretch) ^ (axis.y * 9.).round() as u32)
    }
}

impl Lot {
    pub fn variant(&self) -> usize {
        if self.zone == Zone::Industry {
            let (number, side) = self.parcel.frontage();
            return (number * 3 + side * 2) % 5;
        }
        (hash(self.seed ^ 0xad702421) % 5) as usize
    }
    pub fn plan(&self) -> Plan {
        let seed = self.seed;
        let r = |i| random(seed ^ i);
        let i = (self.stage.clamp(1, 3) - 1) as usize;
        let wealth = self.wealth.clamp(1, 3);
        let s = self.parcel.size;
        let (width, depth, floors, floor_height) = match self.zone {
            // A small house leaves room for a drive along one side. A villa
            // spreads out, but keeps to its share of a wide plot.
            Zone::Housing if i == 0 => (
                if s.x < SLIM {
                    (s.x - 4.05) * (0.93 + 0.07 * r(1))
                } else {
                    s.x * (0.43 + 0.15 * r(1))
                },
                s.y * (0.32 + 0.15 * r(2)),
                1 + (r(3) > if s.x < SLIM { 0.36 } else { 0.51 }) as u32,
                3.16,
            ),
            Zone::Housing => (
                s.x * (0.63 + 0.21 * r(1)),
                s.y * (0.55 + 0.22 * r(2)),
                if i == 1 {
                    3 + (r(3) * 6.) as u32
                } else {
                    12 + (r(3) * 24.) as u32
                },
                3.12,
            ),
            Zone::Office => (
                s.x * (0.63 + 0.19 * r(1)),
                s.y * (0.52 + 0.21 * r(2)),
                [2, 6, 16][i] + (r(3) * [3., 6., 23.][i]) as u32,
                3.82,
            ),
            Zone::Commerce => (
                s.x * (0.65 + 0.21 * r(1)),
                s.y * (0.49 + 0.27 * r(2)),
                [1, 4, 13][i] + (r(3) * [2., 6., 22.][i]) as u32,
                3.72,
            ),
            Zone::Industry => (
                s.x * (0.54 + 0.21 * r(1)),
                s.y * (0.48 + 0.24 * r(2)),
                i as u32 + 1,
                5.3,
            ),
            Zone::Farm => (
                s.x * (0.23 + 0.10 * r(1)),
                s.y * (0.18 + 0.12 * r(2)),
                1 + (i == 2) as u32,
                4.25,
            ),
        };
        let area = width * depth * floors as f32;
        let capacity = match self.zone {
            Zone::Housing => {
                let per_resident = [30., 38., 51.][wealth as usize - 1];
                if i == 0 {
                    (area / per_resident).round().clamp(2., 7.)
                } else {
                    (area * 0.88 / per_resident).round().max(10.)
                }
            }
            Zone::Commerce => (area * 0.82 / [34., 31., 27.][wealth as usize - 1]).max(4.),
            Zone::Office => (area * 0.77 / [26., 23., 21.][wealth as usize - 1]).max(5.),
            Zone::Industry => {
                (area / [34., 39., 48.][wealth as usize - 1] + 4.0 * (i + 1) as f32).max(6.)
            }
            Zone::Farm => (s.x * s.y / 920. + (i * 4) as f32).max(3.),
        } as u32;
        let block = (self.parcel.pos / 175.).floor().as_ivec2();
        let local = hash(pair(block.x, block.y) ^ 0xabe12);
        let street = self.parcel.street();
        let choice = |values: &[u32], salt| {
            let n = if self.zone == Zone::Housing && i == 0 {
                // Three finishes to a street, repeated in no special order.
                hash(street ^ salt ^ (r(salt ^ 71) * 3.) as u32)
            } else if r(salt ^ 59) < 0.35 {
                hash(local ^ salt)
            } else {
                hash(seed ^ salt)
            };
            color(values[n as usize % values.len()])
        };
        let mut wall = match self.zone {
            Zone::Housing => choice(
                &[
                    0xebddc5, 0xc8c9bb, 0xa95f44, 0xb0bfc4, 0xd5b389, 0xe7e2d9, 0xb4826f, 0x9caaa3,
                    0xb8a28d,
                ],
                101,
            ),
            Zone::Office => choice(
                &[
                    0x819eac, 0x46716d, 0x8b949a, 0xc7d7d9, 0x425366, 0xa79076, 0x5f7676,
                ],
                110,
            ),
            Zone::Commerce => choice(
                &[
                    0x829baa, 0x55717c, 0xcbbca7, 0xd5d9d9, 0x727779, 0x806555, 0x8c9f9e,
                ],
                102,
            ),
            Zone::Industry => choice(
                &[0xb1b4ae, 0xc3b69c, 0x8e9a9c, 0x8c5d4c, 0x667c84, 0xe1d7c1],
                103,
            ),
            Zone::Farm => choice(
                &[0x9f4532, 0x8b483b, 0xcdc29d, 0xb96739, 0xe1dfd2, 0x657654],
                104,
            ),
        };
        wall *= 0.79 + wealth as f32 * 0.05 + 0.1 * r(105);
        let tile = choice(
            &[
                0x41464d, 0xa05535, 0x777575, 0x7e4331, 0x504843, 0x64605e, 0x404c51, 0x6a6454,
            ],
            108,
        );
        let accent = choice(
            &[
                0xa75432, 0x436d7c, 0x376559, 0xe5ad54, 0xa35f55, 0x2a465a, 0xd9d0c4,
            ],
            117,
        );
        Plan {
            width,
            depth,
            floors,
            floor_height,
            capacity,
            wall,
            tile,
            accent,
        }
    }

    pub fn capacity(&self) -> u32 {
        match self.stage {
            0 => 0,
            // An apartment frontage may start as two or three cottages.
            // Independent rounding of their floor areas must never evict a
            // family that fit when the frontage was one house in a v1 city.
            1 if self.shared() > 1 => self
                .homes()
                .map(|h| h.plan().capacity)
                .sum::<u32>()
                .max(self.plan().capacity),
            _ => self.plan().capacity,
        }
    }

    /// Small houses standing side by side on a plot zoned for apartments.
    pub(crate) fn shared(&self) -> usize {
        if self.zone == Zone::Housing && self.stage == 1 && self.density > 1 {
            ((self.parcel.size.x + GAP) / 11.9).max(1.) as usize
        } else {
            1
        }
    }

    /// One address for each house on the plot, from left to right.
    pub(crate) fn homes(&self) -> impl Iterator<Item = Lot> + '_ {
        let count = self.shared();
        let pitch = (self.parcel.size.x + GAP) / count as f32;
        (0..count).map(move |i| {
            if count == 1 {
                return self.clone();
            }
            let shift = self.parcel.along() * ((i as f32 + 0.5 - count as f32 * 0.5) * pitch);
            let mut home = self.clone();
            home.parcel.pos += shift;
            home.parcel.front += shift;
            home.parcel.size.x = pitch - GAP;
            home.seed = hash(self.seed ^ (0x7d31 + i as u32));
            home
        })
    }
}

struct Kit<'a> {
    parcel: Parcel,
    elevation: f32,
    curb: f32,
    seed: u32,
    family: Family,
    parts: &'a mut Vec<Piece>,
}

impl<'a> Kit<'a> {
    fn new(
        land: &Land,
        parcel: Parcel,
        seed: u32,
        parts: &'a mut Vec<Piece>,
        style: Style,
    ) -> Self {
        Self {
            parcel,
            elevation: surface(land, parcel),
            curb: crate::road::grade(land, parcel.front),
            seed,
            family: style.family(land.seed, parcel.front),
            parts,
        }
    }

    fn r(&self, salt: u32) -> f32 {
        random(self.seed ^ salt)
    }
    fn piece(&mut self, shape: Shape, at: Vec3, size: Vec3, tint: Vec3, material: f32, lod: f32) {
        debug_assert!(
            size.min_element() > 0. && size.is_finite() && at.is_finite(),
            "{shape:?} {size:?} {at:?}"
        );
        let pos = self.parcel.locate(at.xz());
        let primary = world(pos, self.elevation + at.y);
        // Folded flashing follows the actual roof profile. Its fractional
        // finish value remains the same across wings of one building.
        let finish = if matches!(material, SHINGLE | SEAM) {
            let profile = match shape {
                Shape::Hip => 1.,
                Shape::Gable => 2.,
                Shape::Gambrel => 3.,
                Shape::ShedRoof => 4.,
                Shape::Mansard => 5.,
                Shape::Spire => 6.,
                Shape::Dutch => 7.,
                Shape::Jerkinhead => 8.,
                Shape::Saltbox => 9.,
                _ => 0.,
            };
            profile + self.r(301).clamp(0.00001, 0.99999)
        } else {
            self.r(301)
        };
        let data = Instance::new(primary, size, self.parcel.yaw, material, tint, finish);
        self.parts.push(Piece::new(shape, data, lod));
    }

    fn block(&mut self, at: Vec3, size: Vec3, tint: Vec3, material: f32, lod: f32) {
        self.piece(Shape::Box, at, size, tint, material, lod)
    }

    /// The post immediately emitted carries this beam, even where its
    /// footing lies several metres from the enclosing wall.
    fn carries(&mut self, beam: usize) {
        let offset = self.parts.len() - 1 - beam;
        self.parts.last_mut().unwrap().mount =
            Mount::Support(offset.try_into().expect("post must follow its beam"));
    }

    // The stock gable has its ridge along X. Keep callers in lot coordinates
    // when placing a wing, dormer or shed with its gable facing the street.
    fn front_gable(&mut self, at: Vec3, size: Vec3, tint: Vec3, material: f32, lod: f32) {
        self.piece(
            Shape::Gable,
            at,
            vec3(size.z, size.y, size.x),
            tint,
            material,
            lod,
        );
        self.parts.last_mut().unwrap().data.origin[3] += std::f32::consts::FRAC_PI_2;
    }

    // Service roofs on the mill and its suppliers share one local profile.
    fn shed_roof(&mut self, at: Vec3, size: Vec3, roof: Vec3, range: f32) {
        match self.family {
            Family::Heritage => self.front_gable(at, size, roof, SEAM, range),
            Family::Contemporary => self.block(at, vec3(size.x, 0.33, size.z), roof, METAL, range),
            Family::Garden => {
                self.piece(Shape::Hip, at, size * vec3(1., 0.79, 1.), roof, SEAM, range)
            }
        }
    }

    fn sign(&mut self, at: Vec3, size: Vec3, c: Vec3, index: usize) {
        self.block(at, size, c, 17., STREET);
        let sign = self.parts.last_mut().unwrap();
        sign.data.color[3] = index as f32;
        sign.mount = Mount::Wall;
    }

    fn tube(&mut self, at: Vec3, d: f32, h: f32, c: Vec3, m: f32, lod: f32) {
        self.piece(Shape::Tube, at, vec3(d, h, d), c, m, lod)
    }

    fn pad(&mut self, c: Vec3, m: f32) {
        let start = self.parts.len();
        let s = self.parcel.size;
        self.block(
            vec3(0., -PAD_DEPTH, 0.),
            vec3(s.x, PAD_DEPTH, s.y),
            c,
            m,
            FAR,
        );
        if m == PAVEMENT {
            self.apron(0., s.x + 0.36, 0.01);
        } else if m == LAWN {
            self.slope(0., s.x, 0., c, SOD);
        }
        // Never draw a parcel-wide skin or a separate strip of turf
        // at the kerb. Drives and footpaths add their own narrow aprons.
        for part in &mut self.parts[start..] {
            part.mount = Mount::Plot;
        }
    }

    // Join a level parcel to the graded sidewalk without a floating step.
    fn apron(&mut self, x: f32, width: f32, top: f32) {
        self.slope(x, width, top, STONE, 11.1);
    }
    fn slope(&mut self, x: f32, width: f32, top: f32, tint: Vec3, material: f32) {
        let half = self.parcel.size.y * 0.5;
        let gap = self.parcel.pos.distance(self.parcel.front) - half;
        let edge = if gap > 9.5 { 9. } else { 5. };
        // Overlap the deck by 7.5 cm, including the extra 1.5 cm at each end.
        // The outer lane is 32 cm in, and shoes reach 18 cm to either side.
        let extent = (gap - edge + 0.06).max(0.3);
        let h = self.curb - self.elevation + if material == SOD { -0.024 } else { 0.012 };
        // A wide parcel can stand well above the downhill end of its curb.
        // Continue the pad's foundation under the slope to close that edge.
        let center = vec3(x, 0.5 * (h + top) - PAD_DEPTH, -half - extent * 0.5);
        self.block(
            center,
            vec3(width, PAD_DEPTH, extent + 0.03),
            tint,
            material,
            BLOCK,
        );
        self.parts.last_mut().unwrap().data.color[3] = (top - h) / (extent + 0.03);
    }

    fn tree(&mut self, x: f32, z: f32, h: f32, n: u32) {
        self.tree_at(vec3(x, 0., z), h, n);
    }

    fn tree_at(&mut self, at: Vec3, h: f32, n: u32) {
        let species = match self.r(n) {
            v if v > 0.88 => Species::Fir,
            v if v > 0.81 => Species::Pine,
            v if v > 0.56 => Species::Birch,
            _ => Species::Oak,
        };
        let pine = species.conifer();
        let w = h * match species {
            Species::Fir => 0.46,
            Species::Pine | Species::Birch => 0.56,
            Species::Oak => 0.73,
        };
        let foliage = match species {
            Species::Oak if self.r(n.wrapping_add(164)) < 0.072 => {
                color(0x573037).lerp(color(0x98432c), self.r(n.wrapping_add(181)))
            }
            Species::Birch => color(0x48672f).lerp(color(0x809334), self.r(n.wrapping_add(142))),
            Species::Oak => color(0x224529).lerp(color(0x59782d), self.r(n.wrapping_add(142))),
            _ => color(0x183b2d).lerp(color(0x3d5c4a), self.r(n.wrapping_add(142))),
        };
        self.piece(
            if pine { Shape::Pine } else { Shape::Crown },
            at,
            vec3(w, h, w),
            foliage,
            species.material(),
            BLOCK,
        );
        let turn = self.r(n.wrapping_add(150)) * std::f32::consts::TAU;
        self.parts.last_mut().unwrap().data.origin[3] += turn;
    }

    fn car(&mut self, at: Vec3, n: u32) {
        let colors = [
            0xc8d0d5, 0x8d3431, 0x537281, 0x2e3437, 0xa7aaac, 0xf2f0eb, 0x424952, 0x455568,
            0xe2e0d2,
        ];
        let c = color(colors[(self.r(n) * colors.len() as f32) as usize]);
        let (shape, mut extent) = Shape::car(self.r(n + 79), self.r(n + 13));
        extent.z = extent.z.min(4.93);
        self.piece(shape, at, extent, c, 14., STREET);
    }

    fn flat_roof(&mut self, roof: Vec3, w: f32, d: f32) {
        let membrane = if self.r(230) < 0.19 {
            color(0x6d7058)
        } else {
            STEEL * (0.61 + 0.66 * self.r(224))
        };
        self.block(
            roof,
            vec3(w + 0.25, 0.34, d + 0.25),
            membrane,
            MEMBRANE,
            DISTRICT,
        );
        for side in [-1., 1.] {
            self.block(
                roof + vec3(0., 0.26, side * d * 0.49),
                vec3(w + 0.18, 0.32, 0.22),
                STONE,
                PLASTER,
                STREET,
            );
            self.block(
                roof + vec3(side * w * 0.49, 0.26, 0.),
                vec3(0.22, 0.32, d + 0.18),
                STONE,
                PLASTER,
                STREET,
            );
        }
    }

    fn rooftop(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32) {
        let roof = vec3(x, y, z);
        self.flat_roof(roof, w, d);
        if self.r(251) > 0.61 {
            for j in 0..3 {
                let q = roof + vec3(w * 0.23, 0.34, d * (-0.31 + j as f32 * 0.14));
                self.block(q, vec3(w * 0.34, 0.24, d * 0.115), DARK_GLASS, SOLAR, BLOCK);
                self.block(
                    q + Vec3::Y * 0.23,
                    vec3(0.12, 0.055, d * 0.115),
                    STONE,
                    METAL,
                    STREET,
                );
            }
        }
        // Leave space for the parapet and avoid merging condensers on narrow
        // elevator towers. Keep the front half clear for photovoltaic panels.
        let count = (1 + (self.r(241) * 4.) as u32).min(((w - 0.8) / 2.) as u32);
        let spacing = (w * 0.18).clamp(2., 3.45);
        let run = (count as f32 - 1.) * spacing;
        let first = -0.5 * run + (self.r(242) - 0.5) * (w - run - 3.).max(0.);
        for j in 0..count {
            let pos = roof + vec3(first + j as f32 * spacing, 0.34, d * 0.21);
            self.block(pos, vec3(1.55, 0.85, 2.12), STONE, CHILLER, BLOCK);
        }
    }
}

pub fn develop(land: &Land, lot: &Lot, parts: &mut Vec<Piece>) {
    styled(land, lot, parts, Style::Auto);
}

/// Mesh an occupied lot. A district can override its visual family without
/// changing the plan used for simulation, placement or construction timing.
pub fn styled(land: &Land, lot: &Lot, parts: &mut Vec<Piece>, style: Style) {
    fit(land, lot, parts, style, [false; 2]);
}

#[cfg(feature = "households")]
pub(crate) use plans::Roof as StreetRoof;

/// Adjust the finishes of one cottage without changing its plan, porch,
/// street survey or the other homes on the same parcel.
#[derive(Clone, Copy, Default)]
pub(crate) struct Cladding {
    pub walls: Option<Vec3>,
    pub roof: Option<plans::Roof>,
    pub tiles: Option<Vec3>,
}

pub(crate) fn cottages(
    land: &Land,
    lot: &Lot,
    parts: &mut Vec<Piece>,
    style: Style,
    side_streets: [bool; 2],
    cladding: impl Fn(usize) -> Cladding,
) {
    // The simulation colours one plot, even with several street
    // addresses. A map footprint per house leaves a neutral stripe
    // through the centre of the plot, most visible from straight up.
    let mut plot = Kit::new(land, lot.parcel, lot.seed, parts, style.infill(lot.seed));
    plot.pad(plot.lawn(lot.wealth), LAWN);
    let level = plot.elevation;
    for (i, home) in lot.homes().enumerate() {
        let mut kit = Kit::new(land, home.parcel, home.seed, parts, style.infill(home.seed));
        // Houses which share a plot share its level.
        kit.elevation = level;
        let plan = kit.family.finish(home.plan(), home.seed);
        let street = [
            i == 0 && side_streets[0],
            i + 1 == lot.shared() && side_streets[1],
        ];
        kit.house(
            plan,
            &home,
            plans::Site::survey(land, home.parcel, street),
            cladding(i),
        );
    }
}

pub(crate) fn fit(
    land: &Land,
    lot: &Lot,
    parts: &mut Vec<Piece>,
    style: Style,
    side_streets: [bool; 2],
) {
    if lot.zone == Zone::Housing && lot.stage == 1 {
        cottages(land, lot, parts, style, side_streets, |_| {
            Cladding::default()
        });
        return;
    }
    let mut kit = Kit::new(land, lot.parcel, lot.seed, parts, style.infill(lot.seed));
    let plan = kit.family.finish(lot.plan(), lot.seed);
    match lot.zone {
        Zone::Housing | Zone::Commerce | Zone::Office => {
            let first = kit.parts.len();
            kit.urban(
                plan,
                lot,
                plans::Site::survey(land, lot.parcel, side_streets),
            );
            kit.rising(lot, plan, first);
        }
        Zone::Industry => kit.factory(plan, lot),
        Zone::Farm => kit.farm(plan, lot),
    }
}

pub fn facility(land: &Land, site: &Site, parts: &mut Vec<Piece>) {
    let pos = site.parcel.pos;
    let seed = pair(pos.x as i32, pos.y as i32);
    Kit::new(land, site.parcel, seed, parts, Style::Auto).civic(site.kind);
}
