//! District plans use the same 32 m cells as the environmental maps. The
//! optional map only exists once painted. A parcel belongs to the cell at its
//! centre, even if its driveway, garden or factory yard crosses a boundary.
mod plan;
pub mod sample;
#[cfg(test)]
mod tests;
pub use crate::architecture::Style;
use crate::{
    city::{Lot, Zone},
    land::{HALF, SIZE},
    simulation::fields::{self, N},
};
use glam::{Vec2, vec2};
pub use plan::{PAGE, Planner};
use serde::{Deserialize, Serialize};

pub const LIMIT: usize = 16;
pub const STEP: f32 = SIZE / N as f32;
pub const NAME_LEN: usize = 24;
pub const COLORS: [[u8; 3]; LIMIT] = [
    [68, 222, 179],
    [255, 167, 91],
    [104, 178, 248],
    [239, 132, 189],
    [197, 218, 88],
    [183, 155, 254],
    [75, 213, 234],
    [244, 112, 93],
    [158, 216, 146],
    [239, 208, 107],
    [149, 179, 212],
    [219, 162, 125],
    [157, 229, 222],
    [222, 168, 230],
    [198, 190, 132],
    [247, 154, 160],
];
const NAMES: [&str; LIMIT] = [
    "River Park",
    "Foundry Hill",
    "Northbank",
    "Magnolia",
    "Orchard Grove",
    "Garden Heights",
    "Harbour Point",
    "Old Market",
    "The Willows",
    "West End",
    "Lakeside",
    "Junction",
    "Eastgate",
    "Arts Quarter",
    "The Commons",
    "Southport",
];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Districts {
    // A slot is stable for the lifetime of a district. Painting over the last
    // cell frees it and clears its policies. Zero means no district.
    pub areas: [Option<Area>; LIMIT],
    pub cells: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Area {
    pub name: String,
    #[serde(default, skip_serializing_if = "automatic")]
    pub style: Style,
    #[serde(default)]
    pub rules: Policies,
}

#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Policies {
    pub clean_air: bool,
    pub reuse: bool,
    pub grants: bool,
    pub low_rise: bool,
}

fn automatic(style: &Style) -> bool {
    *style == Style::Auto
}

impl Policies {
    pub fn demand(self, zone: Zone, base: f32) -> f32 {
        if self.grants && zone == Zone::Housing {
            (base + 0.24).min(1.)
        } else {
            base
        }
    }
}

/// Current monthly program costs and local information. Calculated alongside
/// the network totals so opening the panel never scans lots every frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct Census {
    pub residents: u32,
    pub jobs: u32,
    pub lots: u32,
    pub developed: u32,
    pub emitters: u32,
    pub factories: u32,
    pub farms: u32,
    pub water_saved: i64,
    pub value: f32,
    pub pollution: f32,
    pub peak: f32,
}

impl Census {
    pub fn survey(&mut self, lot: &Lot) {
        self.lots += 1;
        if lot.stage == 0 {
            return;
        }
        self.developed += 1;
        if lot.zone == Zone::Housing {
            self.residents += lot.occupied;
        } else {
            self.jobs += lot.occupied;
            self.factories += u32::from(lot.zone == Zone::Industry);
            self.farms += u32::from(lot.zone == Zone::Farm);
        }
    }

    pub fn clean_cost(self) -> i64 {
        i64::from(self.emitters) * 105 + i64::from(self.factories) * 19 + i64::from(self.farms) * 6
    }
    pub fn water_cost(self) -> i64 {
        // Charge 0.28 per unit actually saved. The smaller water volume
        // separately saves 0.16 in standard city operations.
        (self.water_saved * 28 + 5000) / 10_000
    }
    pub fn grant_cost(self) -> i64 {
        (i64::from(self.residents) * 32 + 50) / 100
    }
    pub fn monthly(self, p: Policies) -> i64 {
        self.clean_cost() * i64::from(p.clean_air)
            + self.water_cost() * i64::from(p.reuse)
            + self.grant_cost() * i64::from(p.grants)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds {
    pub left: usize,
    pub right: usize,
    pub top: usize,
    pub bottom: usize,
}
impl Bounds {
    pub fn drag(a: Vec2, b: Vec2) -> Self {
        let lo = fields::index(a.min(b));
        let hi = fields::index(a.max(b));
        Self {
            left: lo % N,
            right: hi % N,
            top: lo / N,
            bottom: hi / N,
        }
    }
    pub fn corners(self) -> [Vec2; 4] {
        let a = vec2(self.left as f32, self.top as f32) * STEP - HALF;
        let b = vec2((self.right + 1) as f32, (self.bottom + 1) as f32) * STEP - HALF;
        [a, vec2(b.x, a.y), b, vec2(a.x, b.y)]
    }
    pub fn dimensions(self) -> [usize; 2] {
        [self.right + 1 - self.left, self.bottom + 1 - self.top].map(|v| v * STEP as usize)
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Footprint {
    pub cells: usize,
    pub anchor: Vec2,
    pub bounds: Bounds,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrushMode {
    #[default]
    Pick,
    New,
    Extend,
    Erase,
}

impl Districts {
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.areas.iter().all(Option::is_none)
    }
    pub fn valid(&self) -> bool {
        if self.is_empty() {
            return true;
        }
        if self.cells.len() != N * N {
            return false;
        }
        let mut seen = [false; LIMIT + 1];
        for &owner in &self.cells {
            if owner as usize > LIMIT {
                return false;
            }
            seen[owner as usize] = true;
        }
        seen[1..].contains(&true)
            && self.areas.iter().enumerate().all(|(id, area)| {
                seen[id + 1] == area.is_some()
                    && area.as_ref().is_none_or(|a| self.valid_name(id, &a.name))
            })
    }

    pub fn at(&self, p: Vec2) -> Option<usize> {
        if self.cells.is_empty() {
            return None;
        }
        self.at_cell(fields::index(p))
    }
    pub fn at_cell(&self, index: usize) -> Option<usize> {
        self.cells.get(index)?.checked_sub(1).map(usize::from)
    }
    pub fn style_at(&self, pos: Vec2) -> Style {
        self.at(pos)
            .and_then(|i| self.areas[i].as_ref())
            .map_or(Style::Auto, |a| a.style)
    }
    pub fn style_change(&self, previous: &Self) -> bool {
        let moved = self.cells != previous.cells;
        self.areas.iter().zip(&previous.areas).any(|(a, b)| {
            let new = a.as_ref().map_or(Style::Auto, |d| d.style);
            let old = b.as_ref().map_or(Style::Auto, |d| d.style);
            new != old || (moved && new != Style::Auto)
        })
    }
    pub fn rules(&self, id: Option<usize>) -> Policies {
        id.and_then(|i| self.areas[i].as_ref())
            .map_or(Policies::default(), |a| a.rules)
    }
    pub fn next_slot(&self) -> Option<usize> {
        self.areas.iter().position(Option::is_none)
    }
    pub fn first(&self) -> Option<usize> {
        self.areas.iter().position(Option::is_some)
    }
    pub fn valid_name(&self, id: usize, name: &str) -> bool {
        !name.is_empty()
            && name == name.trim()
            && name.chars().count() <= NAME_LEN
            && !name.chars().any(char::is_control)
            && !self.areas.iter().enumerate().any(|(i, a)| {
                i != id
                    && a.as_ref()
                        .is_some_and(|other| other.name.eq_ignore_ascii_case(name))
            })
    }
    pub fn create(&mut self, bounds: Bounds) -> Result<usize, &'static str> {
        let id = self.next_slot().ok_or("All district colours are in use")?;
        let name = (0..LIMIT)
            .map(|n| NAMES[(id + n) % LIMIT])
            .find(|s| self.valid_name(id, s))
            .unwrap();
        self.areas[id] = Some(Area {
            name: name.to_owned(),
            rules: Policies::default(),
            style: Style::Auto,
        });
        self.cells.resize(N * N, 0);
        self.paint(bounds, Some(id));
        Ok(id)
    }
    pub fn paint(&mut self, b: Bounds, district: Option<usize>) -> bool {
        if self.cells.is_empty() {
            return false;
        }
        let owner = district.map_or(0, |i| i as u8 + 1);
        let mut changed = false;
        for row in b.top..=b.bottom {
            let range = &mut self.cells[row * N + b.left..=row * N + b.right];
            if range.iter().any(|&k| k != owner) {
                range.fill(owner);
                changed = true;
            }
        }
        if changed {
            self.release_empty();
        }
        changed
    }
    pub fn remove(&mut self, id: usize) {
        for v in &mut self.cells {
            if *v == id as u8 + 1 {
                *v = 0;
            }
        }
        self.release_empty();
    }
    fn release_empty(&mut self) {
        let mut any = [false; LIMIT + 1];
        for &owner in &self.cells {
            any[owner as usize] = true;
        }
        for (area, &used) in self.areas.iter_mut().zip(&any[1..]) {
            if !used {
                *area = None;
            }
        }
        if self.first().is_none() {
            self.cells = Vec::new();
        }
    }

    /// Project labels into the district, even for a ring or a pair of islands.
    /// Rebuild this small cache only on boundary changes and entering the map.
    pub fn footprints(&self) -> [Footprint; LIMIT] {
        let mut result = [Footprint::default(); LIMIT];
        let mut sums = [Vec2::ZERO; LIMIT];
        for (i, &owner) in self.cells.iter().enumerate() {
            if owner == 0 {
                continue;
            }
            let index = owner as usize - 1;
            let f = &mut result[index];
            let b = &mut f.bounds;
            let (col, row) = (i % N, i / N);
            if f.cells == 0 {
                *b = Bounds {
                    left: col,
                    right: col,
                    top: row,
                    bottom: row,
                };
            } else {
                b.left = b.left.min(col);
                b.right = b.right.max(col);
                b.top = b.top.min(row);
                b.bottom = b.bottom.max(row);
            }
            f.cells += 1;
            sums[index] += fields::center(i);
        }
        for (n, f) in result.iter().enumerate() {
            sums[n] /= f.cells.max(1) as f32;
        }
        let mut distance = [f32::MAX; LIMIT];
        for (i, &owner) in self.cells.iter().enumerate() {
            if owner == 0 {
                continue;
            }
            let id = owner as usize - 1;
            let centre = fields::center(i);
            let d = centre.distance_squared(sums[id]);
            if d < distance[id] {
                distance[id] = d;
                result[id].anchor = centre;
            }
        }
        result
    }
}
