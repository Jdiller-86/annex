//! A compact acoustic and lighting map. Only a change to the floor plan
//! or furniture invalidates it. Residents and switches are sampled live.
use super::*;

#[derive(Clone, Debug, Default)]
pub struct Spaces {
    width: usize,
    depth: usize,
    labels: Vec<u16>,
    pub list: Vec<Space>,
}

#[derive(Clone, Debug)]
pub struct Space {
    pub name: &'static str,
    pub area: usize,
    pub center: Spot,
    pub windows: u16,
    pub decor: u16,
    pub private: bool,
    pub lamps: Vec<usize>,
    pub furnishings: Vec<usize>,
    adjoining: Vec<(usize, f32)>,
}

impl Space {
    /// Sound travels through the most open shared boundary.
    pub fn transmission(&self, other: usize) -> f32 {
        self.adjoining
            .iter()
            .find(|(id, _)| *id == other)
            .map_or(0., |p| p.1)
    }

    fn link(&mut self, neighbor: usize, amount: f32) {
        if let Some(p) = self.adjoining.iter_mut().find(|(i, _)| *i == neighbor) {
            p.1 = p.1.max(amount);
        } else {
            self.adjoining.push((neighbor, amount));
        }
    }
}

impl Spaces {
    fn key(&self, level: u8, [x, z]: [i16; 2]) -> Option<usize> {
        if x < 0 || z < 0 || x as usize >= self.width || z as usize >= self.depth {
            return None;
        }
        let offset = (level as usize * self.depth + z as usize) * self.width + x as usize;
        let id = *self.labels.get(offset)?;
        (id != u16::MAX).then_some(id as usize)
    }
    pub fn at(&self, s: Spot) -> Option<usize> {
        self.key(s.level, s.tile())
    }

    pub fn new(h: &House) -> Self {
        let width = h.width as usize;
        let depth = h.depth as usize;
        let mut map = Self {
            width,
            depth,
            labels: vec![u16::MAX; width * depth * h.levels.len()],
            list: Vec::new(),
        };
        for (l, level) in h.levels.iter().enumerate() {
            for room in h.rooms(l as u8) {
                let n = room.tiles.len();
                let mut center = Vec2::ZERO;
                for &[x, z] in &room.tiles {
                    map.labels[(l * depth + z as usize) * width + x as usize] =
                        map.list.len() as u16;
                    center += vec2(x as f32, z as f32);
                }
                center /= n as f32;
                let [x, z] = *room
                    .tiles
                    .iter()
                    .min_by_key(|&&[x, z]| {
                        (center.distance_squared(vec2(x as f32, z as f32)) * 100.) as u32
                    })
                    .unwrap();
                let private = room
                    .boundary
                    .iter()
                    .all(|&(i, _)| !matches!(level.walls[i].face, Face::Arch | Face::Low));
                map.list.push(Space {
                    name: room.name(),
                    area: n,
                    center: Spot::new(2 * x + 1, 2 * z + 1, l as u8),
                    windows: room.windows,
                    decor: room.decor,
                    private,
                    lamps: Vec::new(),
                    furnishings: Vec::new(),
                    adjoining: Vec::new(),
                });
            }
            for wall in &level.walls {
                let [a, b] = wall.edge.tiles();
                let (Some(i), Some(j)) = (map.key(l as u8, a), map.key(l as u8, b)) else {
                    continue;
                };
                if i == j {
                    continue;
                }
                let sound = match wall.face {
                    Face::Wall => 0.12,
                    Face::Low => 0.92,
                    Face::Arch => 0.78,
                    Face::Window => 0.19,
                    Face::Door | Face::GlassDoor => 0.27,
                };
                map.list[i].link(j, sound);
                map.list[j].link(i, sound);
            }
        }
        for (l, level) in h.levels.iter().enumerate() {
            for stair in &level.stairs {
                let (Some(i), Some(j)) = (
                    map.at(stair.landing(l as u8, false)),
                    map.at(stair.landing(l as u8, true)),
                ) else {
                    continue;
                };
                map.list[i].link(j, 0.5);
                map.list[j].link(i, 0.5);
                map.list[i].private = false;
                map.list[j].private = false;
            }
        }
        for (index, item) in h.items.iter().enumerate() {
            if let Some(id) = item.at.and_then(|p| map.at(p)) {
                let r = &mut map.list[id];
                if matches!(
                    item.form(),
                    Form::Lamp | Form::FloorLamp | Form::Pendant | Form::Sconce | Form::Neon
                ) {
                    r.lamps.push(index);
                }
                r.furnishings.push(index);
            }
        }
        map
    }
}
