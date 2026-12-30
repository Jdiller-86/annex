//! Site survey and the private pattern book. Coordinates always run
//! from left to right looking in from the front street.
use super::*;
use glam::vec2;

#[derive(Clone, Copy, Default)]
pub(super) struct Site {
    pub corner: f32,
    left: f32,
    right: f32,
    // Drop to the low side of each approach, including crossfall.
    drop: glam::Vec2,
}

impl Site {
    pub fn survey(land: &Land, parcel: Parcel, streets: [bool; 2]) -> Self {
        let half = parcel.size * 0.5;
        let grade = |side: f32| {
            let x = side * (half.x - 2.).max(0.);
            let back = land.height(parcel.locate(vec2(x, half.y * 0.48)));
            let front = crate::road::grade(land, parcel.front + parcel.along() * x);
            let walk = land.height(parcel.locate(vec2(x, -half.y * 0.8)));
            (back - front, vec2(walk, back))
        };
        let corner = match streets {
            [true, false] => -1.,
            [false, true] => 1.,
            _ => 0.,
        };
        let (left, a) = grade(-1.);
        let (right, b) = grade(1.);
        let crown = a.max(b).max_element().max(land.height(parcel.pos));
        Self {
            corner,
            left,
            right,
            drop: crown - a.min(b),
        }
    }

    /// Leave the downhill approach open before choosing pools and garden
    /// beds. Allow for the landing and a 32 cm run per 17 cm rise.
    pub fn back_steps(self) -> f32 {
        1.42 + self.drop.y * 1.88
    }

    pub fn front_steps(self) -> f32 {
        0.96 + self.drop.x * 1.88
    }

    /// Keep the entrance drive away from the intersection. On a hillside
    /// prefer the approach with the smaller change of grade.
    pub fn drive(self, choice: f32) -> f32 {
        if self.corner != 0. {
            return -self.corner;
        }
        let difference = self.left.abs() - self.right.abs();
        if difference.abs() > 0.61 {
            return difference.signum();
        }
        if choice < 0.5 { 1. } else { -1. }
    }
}

// Draw a floor from the front kerb to the garden. Each symbol names a
// connected use, not one scheduled household. Only exposed rooms need
// window data on the GPU. The interior still determines access and flues.
use serde::Deserialize;
use std::{collections::HashSet, sync::OnceLock};

const ROOMS: &[u8] = b" EGHSLKDBWJAROUQ";
const CAPACITY: usize = 64;
pub(crate) type Elevations = [[u32; 4]; CAPACITY * 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum HouseForm {
    Cape,
    Ranch,
    FrontGable,
    CrossGable,
    Pavilion,
    CornerBay,
    Gambrel,
    Bungalow,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Roof {
    Gable,
    Front,
    Hip,
    Gambrel,
    Saltbox,
    Dutch,
    Jerkinhead,
    Mansard,
    Flat,
    Shed,
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Attic {
    Flue,
    Lights,
    Lantern,
    Dormers,
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Canopy {
    Hip,
    Gable,
    Point,
    Flat,
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Hearth {
    Kitchen,
    Lounge,
}

// The low byte of each opening is its column. The next byte selects
// joinery in house_door. Older drafts inherit the original local mix.
#[derive(Default, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
enum FrontDoor {
    #[default]
    Local = 0,
    Panelled = 1,
    Craftsman = 2,
    Fanlight = 3,
    Plank = 4,
    Modern = 5,
}

#[derive(Default, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
enum PatioDoor {
    #[default]
    Local = 0,
    Sliding = 1,
    French = 2,
    Folding = 3,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Cottage {
    pub form: HouseForm,
    width: f32,
    pub roof: Roof,
    pub pitch: f32,
    pub eave: f32,
    pub attic: Attic,
    pub canopy: Canopy,
    pub projection: f32,
    pub porch: f32,
    pub modern: Roof,
    pub flue: Hearth,
    #[serde(default)]
    door: FrontDoor,
    #[serde(default)]
    patio: PatioDoor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Use {
    Apartments,
    Shop,
    Office,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum BlockForm {
    Court,
    Row,
    Terrace,
    Loft,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Block {
    #[serde(rename = "use")]
    program: Use,
    width: f32,
    pub form: BlockForm,
    pub step: [f32; 2],
    pub roof: Roof,
    pub pitch: f32,
    pub base: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Design<T> {
    pub name: String,
    ground: Vec<String>,
    upper: Vec<String>,
    pub build: T,
    #[serde(skip)]
    sheet: u8,
}

struct Book {
    elevations: Elevations,
    houses: Vec<Design<Cottage>>,
    blocks: Vec<Design<Block>>,
}

fn room(cell: u8) -> Option<u32> {
    ROOMS
        .iter()
        .position(|c| *c == cell && cell != b' ')
        .map(|index| index as u32)
}

impl<T> Design<T> {
    fn width(&self) -> usize {
        self.ground[0].len()
    }
    fn depth(&self) -> usize {
        self.ground.len()
    }
    fn cell(&self, mark: u8) -> Option<(usize, usize)> {
        self.ground.iter().enumerate().find_map(|(z, row)| {
            row.as_bytes()
                .iter()
                .position(|&c| c == mark)
                .map(|x| (x, z))
        })
    }

    fn check(&self) -> Result<(), String> {
        let depth = self.depth();
        if !(3..=8).contains(&depth) || self.upper.len() != depth {
            return Err("use 3 to 8 rows, with the same depth on both floors".into());
        }
        let width = self.width();
        if !(3..=8).contains(&width) {
            return Err("use 3 to 8 columns".into());
        }
        let mut stair = 0;
        for (z, (low, high)) in self.ground.iter().zip(&self.upper).enumerate() {
            if low.len() != width || high.len() != width {
                return Err(format!("ragged row {}", z + 1));
            }
            for (x, (a, b)) in low.bytes().zip(high.bytes()).enumerate() {
                if room(a).is_none() || room(b).is_none() {
                    return Err(format!("unknown room in column {}, row {}", x + 1, z + 1));
                }
                if (a == b'S') != (b == b'S') {
                    return Err(format!(
                        "stair must align in column {}, row {}",
                        x + 1,
                        z + 1
                    ));
                }
                if matches!(b, b'E' | b'G') {
                    return Err("outside doors belong at grade".into());
                }
                stair += usize::from(a == b'S');
            }
        }
        if stair == 0 {
            return Err("a stair must connect the floors".into());
        }
        for (symbol, z) in [(b'E', 0), (b'G', depth - 1)] {
            let count = self
                .ground
                .iter()
                .flat_map(|row| row.bytes())
                .filter(|&v| v == symbol)
                .count();
            if count != 1 || !self.ground[z].as_bytes().contains(&symbol) {
                return Err(format!("expected one {} in row {}", symbol as char, z + 1));
            }
        }
        // A visitor must reach both the stair and rear exit without
        // passing through a bedroom, washroom or service cupboard.
        let mut reached = [false; 64];
        let mut found = vec![self.cell(b'E').unwrap()];
        while let Some((x, y)) = found.pop() {
            let index = y * 8 + x;
            if reached[index] || matches!(self.ground[y].as_bytes()[x], b'B' | b'W' | b'U') {
                continue;
            }
            reached[index] = true;
            if x > 0 {
                found.push((x - 1, y));
            }
            if y > 0 {
                found.push((x, y - 1));
            }
            if x + 1 < width {
                found.push((x + 1, y));
            }
            if y + 1 < depth {
                found.push((x, y + 1));
            }
        }
        for (z, row) in self.ground.iter().enumerate() {
            for (x, cell) in row.bytes().enumerate() {
                if matches!(cell, b'S' | b'G') && !reached[8 * z + x] {
                    return Err(format!(
                        "no public route to {} at {},{}",
                        cell as char,
                        x + 1,
                        z + 1
                    ));
                }
            }
        }
        Ok(())
    }

    fn edges(&self, rows: &[String]) -> [u32; 4] {
        let mut wall = [0u32; 4];
        for (n, cell) in rows[0].bytes().enumerate() {
            wall[0] |= room(cell).unwrap() << (4 * n);
        }
        for (n, cell) in rows[self.depth() - 1].bytes().enumerate() {
            wall[1] |= room(cell).unwrap() << (4 * n);
        }
        for (n, row) in rows.iter().enumerate() {
            wall[2] |= room(row.as_bytes()[0]).unwrap() << (4 * n);
            wall[3] |= room(row.as_bytes()[self.width() - 1]).unwrap() << (4 * n);
        }
        wall
    }

    fn register(
        &mut self,
        slot: usize,
        table: &mut Elevations,
        names: &mut HashSet<String>,
    ) -> Result<(), String> {
        if !names.insert(self.name.clone()) || self.name.trim().is_empty() {
            return Err(format!("duplicate or empty design name {:?}", self.name));
        }
        self.check().map_err(|e| format!("{}: {e}", self.name))?;
        self.sheet = slot as u8;
        let idx = 3 * slot;
        table[idx] = [
            self.width() as u32,
            self.depth() as u32,
            self.cell(b'E').unwrap().0 as u32,
            self.cell(b'G').unwrap().0 as u32,
        ];
        table[idx + 1] = self.edges(&self.ground);
        table[idx + 2] = self.edges(&self.upper);
        Ok(())
    }

    pub fn mount(&self, mirror: bool, above: bool) -> Mount {
        Mount::Drawing(self.sheet | (u8::from(mirror) << 6) | (u8::from(above) << 7))
    }
}

impl Design<Cottage> {
    pub fn entrance(&self, bays: u32, return_bay: bool, rear: bool) -> f32 {
        // Round the drawn door to a real window centre. On a projecting
        // return the occupied half of the main wall is inaccessible.
        let x = self.cell(if rear { b'G' } else { b'E' }).unwrap().0;
        let bay = ((x * 2 + 1) as u32 * bays) / (2 * self.width() as u32);
        let clear = if return_bay && !rear {
            bays.div_ceil(2)
        } else {
            0
        };
        bay.max(clear).min(bays - 1) as f32 + 0.5 - bays as f32 * 0.5
    }

    /// Centre of the room served by the stack, relative to the plan.
    pub fn hearth(&self) -> glam::Vec2 {
        let mark = if self.build.flue == Hearth::Lounge {
            b'L'
        } else {
            b'K'
        };
        let mut sum = glam::Vec2::ZERO;
        let mut n = 0.;
        for (z, row) in self.ground.iter().enumerate() {
            for (x, c) in row.bytes().enumerate() {
                if c == mark {
                    sum += vec2(x as f32 + 0.5, z as f32 + 0.5);
                    n += 1.;
                }
            }
        }
        sum / (n * vec2(self.width() as f32, self.depth() as f32)) - 0.5
    }
}

/// Use the same clapboard and brick spacing as the opening mesh. The
/// fitted shell keeps its hand and any closed bays in its mount.
pub(super) fn house_bays(width: f32, brick: bool, variation: f32) -> u32 {
    let pitch = if brick && variation < 0.48 {
        2.59
    } else {
        2.9 + 0.78 * variation
    };
    (width / pitch).round().max(2.) as u32
}

pub(super) fn entrance_x(shell: &Piece, rear: bool) -> f32 {
    let Mount::Drawing(id) = shell.mount else {
        return 0.;
    };
    if shell.shape != Shape::Shell {
        return 0.;
    }
    let plan = &book().houses[usize::from(id & 63) - 1];
    let [width, _, _, mat] = shell.data.scale;
    let count = house_bays(width, mat == BRICK, shell.data.color[3]);
    let hand = if id & 64 == 0 { 1. } else { -1. };
    hand * plan.entrance(count, id & 128 != 0, rear) * width / count as f32
}

/// Hand the drawn rear door back to the shop fitting pass, including
/// any mirroring chosen at an intersection. Use the actual fitted plan
/// rather than choosing one a second time without the street survey.
pub(super) fn service_x(parts: &[Piece], width: f32) -> Option<f32> {
    let sheet = parts.iter().find_map(|part| match part.mount {
        Mount::Drawing(id) if id & 128 == 0 => Some(id),
        _ => None,
    })?;
    let [cols, _, _, exit] = elevations()[3 * usize::from(sheet & 63)];
    let hand = if sheet & 64 == 0 { 1. } else { -1. };
    let x = (exit as f32 + 0.5) / cols as f32 - 0.5;
    Some(x.clamp(-0.29, 0.29) * width * hand)
}

impl Design<Block> {
    /// Front balcony bays must be contiguous. Prefer the longest usable
    /// balcony when a facade has several private outdoor rooms.
    pub fn balcony(&self) -> Option<(f32, f32)> {
        let w = self.width() as f32;
        let mut start = 0;
        let mut run = None;
        for (i, c) in self.upper[0].bytes().chain([0]).enumerate() {
            if c != b'A' {
                if i > start && run.is_none_or(|(_, len)| len < i - start) {
                    run = Some((start, i - start));
                }
                start = i + 1;
            }
        }
        run.map(|(x, n)| ((x as f32 + n as f32 * 0.5) / w - 0.5, n as f32 / w))
    }

    pub fn stair(&self) -> glam::Vec2 {
        let (x, z) = self.cell(b'S').unwrap();
        let at = vec2(
            (x as f32 + 0.5) / self.width() as f32,
            (z as f32 + 0.5) / self.depth() as f32,
        );
        (at - 0.5).clamp(glam::Vec2::splat(-0.319), glam::Vec2::splat(0.319))
    }
}

impl Book {
    fn parse(houses: &str, blocks: &str) -> Result<Self, String> {
        let mut book = Self {
            elevations: [[0; 4]; CAPACITY * 3],
            houses: serde_json::from_str(houses).map_err(|e| format!("houses.json: {e}"))?,
            blocks: serde_json::from_str(blocks).map_err(|e| format!("buildings.json: {e}"))?,
        };
        if book.houses.len() + book.blocks.len() >= CAPACITY {
            return Err("at most 63 plans in this book".into());
        }
        let mut names = HashSet::new();
        for (i, p) in book.houses.iter_mut().enumerate() {
            p.register(i + 1, &mut book.elevations, &mut names)?;
            let d = &p.build;
            let openings = &mut book.elevations[3 * usize::from(p.sheet)];
            openings[2] |= (d.door as u32) << 8;
            openings[3] |= (d.patio as u32) << 8;
            let projection = match d.form {
                HouseForm::CrossGable | HouseForm::Bungalow => 1.21..=2.68,
                HouseForm::CornerBay => 1.70..=2.03,
                _ => 0.0..=0.0,
            };
            if !(5.0..=22.).contains(&d.width)
                || !(0.28..=1.12).contains(&d.pitch)
                || !(0.36..=0.75).contains(&d.eave)
                || !(0.31..=0.86).contains(&d.porch)
                || !projection.contains(&d.projection)
                || !matches!(
                    d.modern,
                    Roof::Gable | Roof::Hip | Roof::Front | Roof::Flat | Roof::Shed
                )
                || matches!(d.roof, Roof::Flat | Roof::Shed)
                || (d.attic == Attic::Dormers
                    && !matches!(d.roof, Roof::Gable | Roof::Gambrel | Roof::Dutch))
                || !p.hearth().is_finite()
            {
                return Err(format!(
                    "{}: check the eaves, projection, flue and roof dimensions",
                    p.name
                ));
            }
        }
        for (i, p) in book.blocks.iter_mut().enumerate() {
            p.register(book.houses.len() + 1 + i, &mut book.elevations, &mut names)?;
            let d = &p.build;
            if !(8.0..=38.).contains(&d.width)
                || !(0.21..=0.84).contains(&d.pitch)
                || !d.step.iter().all(|r| (0.55..=0.99).contains(r))
                || !(1..=4).contains(&d.base)
                || !matches!(d.roof, Roof::Flat | Roof::Hip | Roof::Mansard | Roof::Gable)
            {
                return Err(format!(
                    "{}: check building setbacks, roof and podium",
                    p.name
                ));
            }
        }

        use HouseForm::*;
        for form in [
            Cape, Ranch, FrontGable, CrossGable, Pavilion, Gambrel, Bungalow, CornerBay,
        ] {
            if !book.houses.iter().any(|d| d.build.form == form) {
                return Err(format!("missing house form {form:?}"));
            }
        }
        for program in [Use::Apartments, Use::Office, Use::Shop] {
            if !book.blocks.iter().any(|d| d.build.program == program) {
                return Err(format!("missing building use {program:?}"));
            }
        }
        Ok(book)
    }
}

static CATALOGUE: OnceLock<Book> = OnceLock::new();

fn book() -> &'static Book {
    CATALOGUE.get_or_init(|| {
        Book::parse(
            include_str!("plans/houses.json"),
            include_str!("plans/buildings.json"),
        )
        .unwrap_or_else(|error| panic!("invalid building design: {error}"))
    })
}

/// Number of bays on each side. The original material and variation
/// choose the spacing in the street shader as well as in a playable home.
#[cfg(feature = "households")]
pub(crate) fn dwelling_bays(piece: &Piece) -> [i16; 2] {
    let [w, _, d, mat] = piece.data.scale;
    [w, d].map(|span| house_bays(span, mat == BRICK, piece.data.color[3]) as i16)
}

/// Reuse the exact drawn door bay and room choices of an existing façade.
#[cfg(feature = "households")]
pub(crate) fn dwelling(piece: &Piece) -> Option<(&'static str, f32, bool)> {
    let Mount::Drawing(m) = piece.mount else {
        return None;
    };
    let i = usize::from(m & 63).checked_sub(1)?;
    let side = if m & 64 != 0 { -1. } else { 1. };
    if piece.shape == Shape::Shell {
        let d = book().houses.get(i)?;
        let [w, _, _, material] = piece.data.scale;
        let n = house_bays(w, material == BRICK, piece.data.color[3]);
        let bay = d.entrance(n, m & 128 != 0, false);
        let cooking = d.cell(b'K').is_some_and(|(x, _)| x * 2 < d.width());
        Some((&d.name, side * bay / n as f32 + 0.5, cooking == (side > 0.)))
    } else {
        let d = book().blocks.get(i.checked_sub(book().houses.len())?)?;
        Some((&d.name, 0.5, side > 0.))
    }
}

pub(crate) fn elevations() -> &'static Elevations {
    &book().elevations
}

impl Site {
    pub fn house(self, form: HouseForm, p: Plan, seed: u32) -> &'static Design<Cottage> {
        // The width is the preferred shell, not a fixed lot size. A
        // compact ground floor also reduces the exposed downhill cut.
        #[cfg(test)]
        if let Some(plan) = review::house(seed) {
            return plan;
        }
        let slope = self.left.abs().max(self.right.abs());
        let target = p.width + (random(seed ^ 0x6a4a) - 0.5) * 3.29 - (slope - 0.49).clamp(0., 2.1);
        book()
            .houses
            .iter()
            .filter(|x| x.build.form == form)
            .min_by(|a, b| {
                (a.build.width - target)
                    .abs()
                    .total_cmp(&(b.build.width - target).abs())
            })
            .unwrap()
    }

    pub fn block(self, lot: &Lot, p: Plan) -> &'static Design<Block> {
        #[cfg(test)]
        if let Some(plan) = review::block(lot.seed) {
            return plan;
        }
        let program = match lot.zone {
            Zone::Housing => Use::Apartments,
            Zone::Office => Use::Office,
            _ => Use::Shop,
        };
        let (address, side) = lot.parcel.frontage();
        let shift = random(lot.seed ^ (address + side) as u32 ^ 0xbf043);
        let target = p.width + 9.75 * (shift - 0.5);
        let score = |b: &Block| {
            let mut error = (target - b.width).abs();
            if self.corner != 0. && b.form == BlockForm::Loft {
                error -= 2.4;
            }
            if self.left.abs().max(self.right.abs()) > 0.85 && b.form == BlockForm::Terrace {
                error -= 1.83;
            }
            error
        };
        book()
            .blocks
            .iter()
            .filter(|p| p.build.program == program)
            .min_by(|a, b| score(&a.build).total_cmp(&score(&b.build)))
            .unwrap()
    }
}

#[cfg(test)]
pub(super) mod review;
#[cfg(test)]
mod tests;
