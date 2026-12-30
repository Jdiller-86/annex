//! Remove exactly one existing envelope on entry. Keep lot records, roads,
//! porches, terrain fit and the other cottages on a shared parcel intact.
//! Store ranges into the unmodified city mesh so leaving restores it even
//! if the chunk is rebuilt while the family is being played.
use super::*;
use crate::{
    city::{City, Parcel},
    construction::FAR,
    land::chunk_index,
    mesh::{Clearing, Instance, Mount, Piece, Shape},
    scene::Scene,
};
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
};

#[derive(PartialEq)]
struct Stamp {
    revision: u64,
    envelope: u64,
    active: Option<Id>,
    level: u8,
    roof: bool,
    walls: Walls,
    building: bool,
    sample: Option<crate::life::house::Change>,
}

#[derive(Default)]
pub(crate) struct Alterations {
    stamp: Option<Stamp>,
    pub by_chunk: HashMap<usize, Vec<Replacement>>,
    /// Points on the open floor of the home being played.
    open: Option<std::sync::Arc<[Vec3]>>,
    /// Tile centres at the outline, including the sides of any courtyard.
    rim: Vec<Vec3>,
}
impl Alterations {
    /// Keep all the neighbours in the city. While playing inside a home,
    /// cut away only an intervening shell, together with the pieces attached
    /// to it. A camera rotation or a change of floor brings it back.
    pub fn buildings(
        &self,
        k: usize,
        chunk: &crate::scene::Chunk,
        view: &View,
        mut add: impl FnMut(&[Piece]),
    ) {
        let parts = &chunk.buildings;
        let changes = self.by_chunk.get(&k).map_or(&[][..], Vec::as_slice);
        let mut start = 0;
        let mut next = changes.iter().peekable();
        if !self.rim.is_empty()
            && view.range() < 38.
            && crate::land::chunk_center(k).distance_squared(view.target.xz()) < 360. * 360.
        {
            let mut offset = 0;
            for run in &chunk.lot_runs {
                let range = offset..offset + run.length;
                offset = range.end;
                if range.is_empty() || range.end > parts.len() {
                    continue;
                }
                let replace = next.next_if(|r| r.skip == range);
                let lot = replace.map_or(&parts[range.clone()], |r| &r.parts[..]);
                // Most lots do not intercept the camera. Keep those in the
                // original contiguous batch without creating any copies.
                let cut = |p: &Piece| -> Option<f32> {
                    if !shell(p) {
                        return None;
                    }
                    let center = Vec3::from_slice(&p.data.origin);
                    if center.xz().distance_squared(view.target.xz()) > 90. * 90. {
                        return None;
                    }
                    self.rim
                        .iter()
                        .copied()
                        .filter(|p| view.visible(*p, 0.7))
                        .chain([view.target])
                        .filter_map(|q| clearance(p, view.eye, q))
                        .reduce(f32::min)
                };
                let hides = lot.iter().any(|p| cut(p).is_some());
                if replace.is_some() || hides {
                    add(&parts[start..range.start]);
                    if hides {
                        add(&cutaway(lot, cut));
                    } else {
                        add(lot);
                    }
                    start = range.end;
                }
            }
        }
        for r in next {
            if r.skip.start < start || r.skip.end > parts.len() {
                continue;
            }
            add(&parts[start..r.skip.start]);
            add(&r.parts);
            start = r.skip.end;
        }
        add(&parts[start..]);
    }

    pub fn clearing(&self, eye: Vec3) -> Option<Clearing> {
        let floor = self.open.clone()?;
        Some(Clearing { eye, floor })
    }
}
fn shell(p: &Piece) -> bool {
    p.shape == Shape::Shell || matches!(p.mount, Mount::Drawing(_))
}

/// Height above the sill at which a line from the played floor first
/// meets another building. Keep everything below that line.
fn clearance(p: &Piece, eye: Vec3, target: Vec3) -> Option<f32> {
    let [w, h, d, _] = p.data.scale;
    let [x, y, z, angle] = p.data.origin;
    let at = vec3(x, y, z);
    let ray = eye - target;
    if (at - target).xz().dot(ray.xz()) <= 0. {
        return None;
    }
    let roof = if p.shape == Shape::Shell {
        (w.min(d) * 0.39).min(4.4)
    } else {
        0.85
    };
    let half = vec3(w * 0.5 + 0.62, (h + roof) * 0.5, d * 0.5 + 0.62);
    let local = yaw(angle).conjugate();
    let t = through_box(
        local * (target - at - Vec3::Y * half.y),
        local * ray,
        half + Vec3::Y * 0.28,
    )?;
    (t < 1.).then_some(target.y + t * ray.y - y - 0.83)
}

// On a street with several homes per lot keep whole neighbouring
// frontages. Shorten an intervening house by complete floors and cap
// the cut with a cornice instead of leaving a vacant lawn.
fn cutaway(lot: &[Piece], cut: impl Fn(&Piece) -> Option<f32>) -> Vec<Piece> {
    let mut out = Vec::with_capacity(lot.len());
    let homes: Vec<_> = lot
        .iter()
        .filter(|p| shell(p))
        .map(|p| {
            let [x, y, z, a] = p.data.origin;
            let [w, h, d, _] = p.data.scale;
            let limit = cut(p).map(|reach| {
                let count = (h / 3.).round().max(1.);
                let rise = h / count;
                let height = ((reach / rise).floor().min(count) * rise).max(0.17);
                let mut wall = *p;
                wall.data.scale[1] = height;
                if height < 1. {
                    wall.shape = Shape::Box;
                    wall.mount = Mount::Auto;
                    wall.data.scale[3] = 0.;
                }
                out.push(wall);
                out.push(Piece::new(
                    Shape::Box,
                    Instance::new(
                        vec3(x, y + height - 0.024, z),
                        vec3(w + 0.14, 0.085, d + 0.14),
                        a,
                        0.,
                        vec3(0.252, 0.261, 0.286),
                        0.07,
                    ),
                    FAR,
                ));
                // Keep the real shingles and gable direction where possible.
                // Reduce just the pitch as it crosses the sightline.
                if height > 1.
                    && reach - height > 0.42
                    && let Some(original) = House::roof_at(lot, vec2(x, z))
                {
                    let mut roof = *original;
                    roof.data.origin[1] = y + height + 0.054;
                    roof.data.scale[1] = roof.data.scale[1].min(reach - height - 0.06);
                    out.push(roof);
                }
                y + height
            });
            (vec2(x, z), Vec2::from_angle(a), limit)
        })
        .collect();
    for p in lot {
        let [x, y, z, _] = p.data.origin;
        let q = vec2(x, z);
        let home = homes.iter().min_by(|(a, u, _), (b, v, _)| {
            (q - *a).dot(*u).abs().total_cmp(&(q - *b).dot(*v).abs())
        });
        if let Some((_, _, Some(limit))) = home {
            if shell(p) {
                continue;
            }
            let at_grade = matches!(
                p.mount,
                Mount::Plot
                    | Mount::Paint
                    | Mount::Drive
                    | Mount::Walk
                    | Mount::Landing
                    | Mount::Tread
                    | Mount::Porch
            );
            let garden = matches!(
                p.shape,
                Shape::Pine | Shape::Crown | Shape::Scrub | Shape::Hedge
            ) && p.mount != Mount::Wall;
            if !garden && !at_grade && y + p.data.scale[1] > *limit + 0.03 {
                continue;
            }
        }
        out.push(*p);
    }
    out
}

pub(crate) struct Replacement {
    pub skip: Range<usize>,
    pub parts: Vec<Piece>,
}

impl Life {
    /// True when the room or facade under the camera was replaced.
    pub(crate) fn fit_street(&self, scene: &mut Scene, city: &City, land: &Land) -> bool {
        if self.world.is_none() && scene.homes.by_chunk.is_empty() && scene.homes.open.is_none() {
            return false;
        }
        let active = self
            .world
            .as_ref()
            .and_then(|w| w.active.as_ref())
            .map(|s| s.family);
        let roof = self.view.roof && active.is_some();
        let sample = if roof { self.finish_sample() } else { None };
        let stamp = |revision| {
            Some(Stamp {
                revision,
                envelope: self.envelope,
                active,
                level: self.shown(),
                roof,
                walls: self.view.walls,
                building: self.build.is_some(),
                sample,
            })
        };
        if scene.homes.stamp == stamp(scene.revision) {
            return false;
        }
        // Background city growth and moving the camera can reuse temporal
        // samples. Switching storeys or trying a finish cannot.
        let changed = scene
            .homes
            .stamp
            .as_ref()
            .is_none_or(|old| stamp(old.revision).as_ref() != Some(old));
        let preview = sample.and_then(|c| self.build.as_ref()?.sample(c));
        let mut replacements = HashMap::<usize, Vec<Replacement>>::new();
        let mut addresses = BTreeMap::<(usize, usize), Vec<_>>::new();
        if let Some(w) = &self.world {
            let live = w.families.iter().map(|f| {
                (
                    f.address,
                    &f.house,
                    w.active.as_ref().is_some_and(|s| s.family == f.id),
                )
            });
            let former = w.properties.iter().map(|s| (s.address, &s.house, false));
            for (address, home, playing) in live.chain(former) {
                let h = if playing {
                    preview.as_ref().or_else(|| self.plan()).unwrap_or(home)
                } else {
                    home
                };
                let open = playing && !roof;
                if !open && (!h.altered || h.frame.flat) {
                    continue;
                }
                if let Some(index) = address.find(city) {
                    let cottage = city.lots[index]
                        .homes()
                        .nth(address.unit as usize)
                        .map(|l| l.parcel);
                    let parcel = cottage.unwrap_or(city.lots[index].parcel);
                    addresses
                        .entry((chunk_index(address.at), index))
                        .or_default()
                        .push((parcel, h, open, address.unit as usize));
                }
            }
        }
        for ((k, id), homes) in addresses {
            let chunk = &scene.chunks[k];
            let mut offset = 0;
            for run in &chunk.lot_runs {
                if run.id != id {
                    offset += run.length;
                    continue;
                }
                let skip = offset..offset + run.length;
                let refit = city.lots[id].stage == 1
                    && homes
                        .iter()
                        .any(|(_, h, open, _)| !open && h.finishes.is_some());
                let mut parts = if refit {
                    crate::construction::refinish(city, land, scene, id, |unit| {
                        homes
                            .iter()
                            .find(|(_, _, open, u)| *u == unit && !*open)
                            .map_or_else(Default::default, |(_, h, _, _)| street_finishes(h))
                    })
                } else {
                    chunk.buildings[skip.clone()].to_vec()
                };
                for (parcel, h, open, _) in homes {
                    if refit && !open && h.finishes.is_some() {
                        continue;
                    }
                    parts.retain_mut(|part| retain(part, parcel, h));
                    if !open {
                        exterior(h, &mut parts);
                    }
                }
                replacements
                    .entry(k)
                    .or_default()
                    .push(Replacement { skip, parts });
                break;
            }
        }
        for v in replacements.values_mut() {
            v.sort_by_key(|s| s.skip.start);
        }
        if changed || !replacements.is_empty() || !scene.homes.by_chunk.is_empty() {
            scene.revision += 1;
        }
        let mut rim = vec![];
        scene.homes = Alterations {
            stamp: stamp(scene.revision),
            by_chunk: replacements,
            open: self
                .family()
                .filter(|_| !roof || self.build.is_some())
                .map(|f| {
                    let h = self.build.as_ref().map_or(&f.house, |t| &t.plan);
                    let l = if roof { 0 } else { self.shown() };
                    let mut floor = Vec::new();
                    for z in 0..h.depth {
                        for x in 0..h.width {
                            if h.tile(l, [x, z]) != 0 {
                                let at = vec2(x as f32 + 0.5, z as f32 + 0.5);
                                let point = h.frame.position(at, l) + Vec3::Y * 0.9;
                                floor.push(point);
                                if !roof
                                    && [[x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]]
                                        .into_iter()
                                        .any(|t| h.tile(l, t) == 0)
                                {
                                    rim.push(point);
                                }
                            }
                        }
                    }
                    floor.into()
                }),
            rim,
        };
        changed
    }
}

fn street_finishes(h: &House) -> crate::architecture::Cladding {
    use crate::architecture::StreetRoof as R;
    let f = h.finishes.unwrap_or_default();
    crate::architecture::Cladding {
        walls: f.walls.then(|| finish(h.siding).color()),
        tiles: f.tiles.then(|| finish(h.roof_finish).color()),
        roof: f.roof.then_some(match h.roof {
            Roof::Gable => R::Gable,
            Roof::Hip => R::Hip,
            Roof::Gambrel => R::Gambrel,
            Roof::Flat => R::Flat,
            Roof::Front => R::Front,
            Roof::Shed => R::Shed,
        }),
    }
}

fn retain(piece: &mut Piece, parcel: Parcel, house: &House) -> bool {
    let p = &mut piece.data;
    let at = vec2(p.origin[0], p.origin[2]);
    let bottom = p.origin[1];
    let h = p.scale[1];
    let frame = house.frame;
    let surface = frame.base;
    // A driveway can cross the *buildable* side yard, and an uphill
    // walk can crest above the sill. Neither is part of a wall or roof.
    if matches!(
        piece.mount,
        Mount::Plot
            | Mount::Paint
            | Mount::Drive
            | Mount::Walk
            | Mount::Landing
            | Mount::Porch
            | Mount::Tread
    ) {
        return true;
    }
    if frame.flat {
        let cut = surface - 0.129;
        if bottom + h <= cut {
            return true;
        }
        if bottom >= cut {
            return false;
        }
        p.scale[1] = (cut - bottom).max(0.001);
        return true;
    }
    if !parcel.contains(at, 0.004) {
        return true;
    }
    let q = frame.local(at);
    let inner = q.x >= -0.26
        && q.x <= house.width as f32 + 0.26
        && q.y >= -0.25
        && q.y <= house.depth as f32 + 0.25;
    let top = bottom + h;
    if piece.shape == Shape::Shell || matches!(piece.mount, Mount::Drawing(_) | Mount::Projection) {
        return false;
    }
    // The planter over a porch is mounted to the original awning.
    if piece.mount == Mount::Wall && bottom > surface + 0.55 {
        return false;
    }
    if matches!(
        piece.shape,
        Shape::Crown | Shape::Pine | Shape::Scrub | Shape::Hedge | Shape::Vine
    ) {
        return !(inner && house.tile(0, [q.x.floor() as i16, q.y.floor() as i16]) > 0);
    }
    if matches!(piece.mount, Mount::Wall | Mount::Support(_)) {
        return !inner && q.y < -1.81 && top < surface + 1.;
    }
    if inner && top > surface - 0.57 {
        return false;
    }
    // Any secondary bay and its roof may project beyond the front wall.
    if top > surface + 0.814 && q.y > -2.78 && q.x > -1.315 && q.x < house.width as f32 + 1.315 {
        return false;
    }
    true
}

/// Partition only exposed roof tiles into maximal rectangles. A new wing
/// gets its own ridge, and no plate spans a missing corner or courtyard.
pub(super) fn roofs(h: &House, l: u8, parts: &mut Vec<Piece>) {
    let frame = h.frame;
    let mut mask = vec![false; h.levels[l as usize].floor.len()];
    for z in 0..h.depth {
        for x in 0..h.width {
            let t = [x, z];
            let i = h.index(x, z).unwrap();
            mask[i] = h.tile(l, t) != 0 && h.tile(l + 1, t) == 0;
        }
    }
    for z in 0..h.depth {
        for x in 0..h.width {
            if !mask[h.index(x, z).unwrap()] {
                continue;
            }
            let mut w = 1;
            let mut d = 1;
            while x + w < h.width && mask[h.index(x + w, z).unwrap()] {
                w += 1;
            }
            while z + d < h.depth && (x..x + w).all(|u| mask[h.index(u, z + d).unwrap()]) {
                d += 1;
            }
            for j in z..z + d {
                for i in x..x + w {
                    mask[h.index(i, j).unwrap()] = false;
                }
            }
            let center = vec2(x as f32 + w as f32 * 0.5, z as f32 + d as f32 * 0.5);
            let at = frame.position(center, l + 1);
            let span = vec2(w as f32, d as f32) * frame.scale;
            let tint = finish(h.roof_finish).color();
            let trim = WHITE.color();
            parts.push(Piece::new(
                Shape::Box,
                Instance::new(
                    at - Vec3::Y * 0.113,
                    vec3(span.x + 0.288, 0.174, span.y + 0.288),
                    frame.yaw,
                    0.,
                    trim,
                    0.21,
                ),
                FAR,
            ));
            let (shape, profile) = match h.roof {
                Roof::Gable | Roof::Front => (Shape::Gable, 2.),
                Roof::Hip => (Shape::Hip, 1.),
                Roof::Flat => (Shape::Box, 0.),
                Roof::Gambrel => (Shape::Gambrel, 3.),
                Roof::Shed => (Shape::ShedRoof, 4.),
            };
            let high = match h.roof {
                Roof::Flat => 0.155,
                Roof::Shed => (span.y * 0.25).clamp(0.45, 2.96),
                _ => (span.min_element() * 0.348).clamp(0.441, 3.92),
            };
            let cross = h.roof == Roof::Front;
            let (s, angle) = if cross {
                (vec2(span.y, span.x), frame.yaw + QUARTER)
            } else {
                (span, frame.yaw)
            };
            let kind = if shape == Shape::Box { 4.6 } else { 6. };
            parts.push(Piece::new(
                shape,
                Instance::new(
                    at + Vec3::Y * 0.055,
                    vec3(s.x + 0.455, high, s.y + 0.455),
                    angle,
                    kind,
                    tint,
                    profile + 0.621,
                ),
                FAR,
            ));
            if span.min_element() > 4.2 && l as usize + 1 == h.levels.len() {
                let chimney =
                    frame.position(center + vec2(w as f32 * 0.24, d as f32 * 0.09), l + 1);
                parts.push(Piece::new(
                    Shape::Box,
                    Instance::new(
                        chimney,
                        vec3(0.558, high + 0.433, 0.638),
                        frame.yaw,
                        6.2,
                        vec3(0.528, 0.309, 0.224),
                        0.17,
                    ),
                    1720.,
                ));
                parts.push(Piece::new(
                    Shape::ChimneyCap,
                    Instance::new(
                        chimney + Vec3::Y * (high + 0.433),
                        vec3(0.688, 0.315, 0.768),
                        frame.yaw,
                        6.3,
                        vec3(0.328, 0.309, 0.291),
                        0.27,
                    ),
                    962.,
                ));
            }
        }
    }
}
pub(super) fn exterior(h: &House, parts: &mut Vec<Piece>) {
    let frame = h.frame;
    for (level, floor) in h.levels.iter().enumerate() {
        let l = level as u8;
        for wall in &floor.walls {
            let e = wall.edge;
            if !h.outer(l, e) {
                continue;
            }
            let pos = frame.position(e.middle(), l);
            let s = if e.vertical {
                frame.scale.y
            } else {
                frame.scale.x
            };
            let yaw = frame.yaw + if e.vertical { QUARTER } else { 0. };
            let mut block = |dx: f32,
                             y: f32,
                             w: f32,
                             height: f32,
                             depth: f32,
                             color: Paint,
                             kind: f32,
                             range: f32| {
                let at = pos + vec3(yaw.cos() * dx, y, yaw.sin() * dx);
                parts.push(Piece::new(
                    Shape::Box,
                    Instance::new(at, vec3(w, height, depth), yaw, kind, color.color(), 0.472),
                    range,
                ));
            };
            let base = if level == 0 { -0.862 } else { 0. };
            let siding = finish(h.siding);
            block(
                0.,
                base,
                s + 0.004,
                frame.rise - base,
                0.159,
                siding,
                0.,
                FAR,
            );
            block(0., -0.022, s, 0.139, 0.181, WHITE, 0., 883.);
            if level == 0 {
                block(0., base, s, -base, 0.206, Paint(0x90877b, 0), 0., 1859.);
            }
            if matches!(
                wall.face,
                Face::Window | Face::Door | Face::GlassDoor | Face::Arch
            ) {
                let door = wall.face.walk();
                let y = if door { 0.008 } else { 0.878 };
                let top = 2.269;
                let width = s * 0.862;
                block(0., y, width, top - y, 0.196, WHITE, 0., 2539.);
                let glass = wall.face != Face::Door;
                block(
                    0.,
                    y + 0.065,
                    width - 0.095,
                    top - y - 0.13,
                    0.201,
                    if glass { GLASS } else { WALNUT },
                    if glass { 5. } else { 10.3 },
                    2539.,
                );
                if glass {
                    block(0., y, 0.043, top - y, 0.235, WHITE, 0., 721.);
                    block(0., (y + top) * 0.5, width, 0.048, 0.239, WHITE, 0., 721.);
                } else {
                    block(width * 0.329, 1.036, 0.046, 0.138, 0.283, BRASS, 4., 316.);
                }
                block(0., y - 0.047, width + 0.047, 0.066, 0.272, WHITE, 0., 1178.);
                block(0., top, width + 0.084, 0.079, 0.292, WHITE, 0., 1178.);
            }
            for j in 1..=8 {
                block(
                    0.,
                    j as f32 * frame.rise / 9.,
                    s,
                    0.017,
                    0.164,
                    siding.shade(0.77),
                    0.,
                    389.,
                );
            }
        }
        roofs(h, l, parts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roof_swaps_retain_the_original_doors_and_other_cottages() {
        use crate::life::{
            house::{Change, Transaction},
            tests::town,
        };
        let g = town();
        let mut streets = 0;
        for (id, lot) in g
            .city
            .lots
            .iter()
            .enumerate()
            .filter(|(_, l)| l.stage == 1 && l.shared() > 1 && Address::units(l) > 1)
            .take(6)
        {
            let owner = Address::of(lot, 0);
            let before = owner.pieces(&g.scene, id);
            let h = House::generate(lot, owner, &g.land, before, owner.residents(lot)).unwrap();
            let shells = |parts: &[Piece]| {
                parts
                    .iter()
                    .filter(|p| p.shape == Shape::Shell)
                    .map(|p| bytemuck::bytes_of(&p.data).to_vec())
                    .collect::<Vec<_>>()
            };
            let originals = shells(before);
            assert!(originals.len() >= 2);
            for roof in Roof::ALL {
                let mut tx = Transaction::start(&h);
                let tile = (h.roof_finish + 2) % 30;
                tx.apply(Change::Roof(roof, tile), 1000).unwrap();
                let saved = serde_json::to_vec(&tx.plan).unwrap();
                let restored: House = serde_json::from_slice(&saved).unwrap();
                assert_eq!(restored, tx.plan);
                assert!(
                    restored
                        .finishes
                        .is_some_and(|p| p.tiles && p.roof == (h.roof != roof) && !p.walls)
                );
                let now = crate::construction::refinish(&g.city, &g.land, &g.scene, id, |i| {
                    if i == 0 {
                        street_finishes(&restored)
                    } else {
                        Default::default()
                    }
                });
                assert_eq!(originals, shells(&now));
                let parcel = lot.homes().nth(1).unwrap().parcel;
                let neighbour = |parts: &[Piece]| {
                    parts
                        .iter()
                        .filter(|p| {
                            parcel.contains(Vec3::from_slice(&p.data.origin).xz(), 0.)
                                && matches!(
                                    p.shape,
                                    Shape::RoofBay
                                        | Shape::Gable
                                        | Shape::Hip
                                        | Shape::ShedRoof
                                        | Shape::Gambrel
                                        | Shape::Dutch
                                        | Shape::ChimneyCap
                                )
                        })
                        .map(|p| bytemuck::bytes_of(&p.data).to_vec())
                        .collect::<Vec<_>>()
                };
                assert_eq!(
                    neighbour(&now),
                    neighbour(before),
                    "next door on lot {id}, {roof:?}"
                );
                assert!(
                    now.iter()
                        .all(|p| p.data.scale[0..3].iter().all(|a| a.is_finite() && *a > 0.))
                );
            }
            streets += 1;
        }
        assert!(streets >= 3);
    }

    #[test]
    fn walks_drives_and_steps_survive_cutaways_across_real_parcels() {
        use crate::life::{Address, tests::town};
        let g = town();
        let mut homes = 0;
        let mut shared = 0;
        let mut sloped = 0;
        let mut drive_in_yard = 0;
        for (i, lot) in g
            .city
            .lots
            .iter()
            .enumerate()
            .filter(|(_, l)| l.stage == 1 && Address::units(l) > 0)
        {
            let address = Address::of(lot, 0);
            let before = address.pieces(&g.scene, i);
            let drives = before
                .iter()
                .filter(|p| {
                    p.mount == Mount::Drive
                        && p.drape
                        && p.data.scale[3] == crate::architecture::PAVEMENT
                })
                .count();
            let turns = before
                .iter()
                .filter(|p| {
                    p.mount == Mount::Walk
                        && p.drape
                        && p.data.scale[3] == crate::architecture::PAVEMENT
                })
                .count();
            assert_eq!(drives, lot.shared(), "driveway missing on lot {i}");
            assert!(turns >= drives, "path missing on lot {i}");
            shared += turns - drives;
            if i != 83 && homes >= 18 {
                continue;
            }
            let h = g.residence(i, address, address.residents(lot)).unwrap();
            let parcel = lot.homes().next().unwrap().parcel;
            for part in before.iter().filter(|p| {
                matches!(
                    p.mount,
                    Mount::Walk | Mount::Drive | Mount::Porch | Mount::Tread | Mount::Landing
                )
            }) {
                let mut p = *part;
                assert!(retain(&mut p, parcel, &h));
                assert_eq!(p.data.origin, part.data.origin);
                assert_eq!(p.data.scale, part.data.scale);
                let [x, y, z, _] = p.data.origin;
                let q = h.frame.local(vec2(x, z));
                if !parcel.contains(vec2(x, z), 0.004) {
                    continue;
                }
                drive_in_yard += usize::from(p.mount == Mount::Drive && q.y > 0.);
                sloped += usize::from(p.mount == Mount::Tread && (y - h.frame.base).abs() > 0.22);
                // Even with an uphill entrance, a handrail is still a handrail.
                p.data.origin[1] += 1.35;
                assert!(retain(&mut p, parcel, &h));
            }
            homes += 1;
        }
        println!(
            "{homes} homes  {shared} turns into drives  {sloped} steps  {drive_in_yard} drives in side yards"
        );
        assert!(homes >= 15 && shared >= 5 && sloped > 0 && drive_in_yard > 0);
    }

    #[test]
    fn an_intervening_floor_leaves_its_ground_storey_and_neighbour_intact() {
        let house = |x, h| {
            Piece::new(
                Shape::Shell,
                Instance::new(vec3(x, 0., 9.), vec3(8., h, 7.), 0., 3.2, Vec3::ONE, 0.),
                FAR,
            )
        };
        let original = [house(0., 6.), house(11., 6.)];
        let eye = vec3(0., 16., 21.);
        let sliced = cutaway(&original, |p| clearance(p, eye, Vec3::Y));
        let walls: Vec<_> = sliced.iter().filter(|p| p.shape == Shape::Shell).collect();
        assert_eq!(walls.len(), 2);
        assert_eq!(walls[0].data.scale[1], 3.);
        assert_eq!(walls[1].data.scale[1], 6.);
        assert_eq!(original[0].data.scale[1], 6.);
        assert_eq!(sliced.iter().filter(|p| p.shape == Shape::Box).count(), 1);
        let side = vec3(0., 0.9, 0.);
        let offset = vec3(9., 0., 0.);
        assert!(clearance(&original[0], eye + offset, side + offset).is_none());
        assert!(clearance(&original[0], eye + offset, side).is_some());
    }
    #[test]
    fn an_intervening_house_is_only_cut_from_the_obstructed_angle() {
        let p = Piece::new(
            Shape::Shell,
            Instance::new(vec3(8., 0., 0.), vec3(6., 5., 9.), 0.4, 3.2, Vec3::ONE, 0.),
            100.,
        );
        let at = Vec3::Y;
        let obstruction = |p: &Piece, eye, at| clearance(p, eye, at).is_some();
        assert!(obstruction(&p, vec3(16., 3., 0.), at));
        assert!(obstruction(&p, vec3(7., 3., 0.), at));
        for eye in [
            vec3(-16., 3., 0.),
            vec3(3., 3., 0.),
            vec3(14., 70., 0.),
            vec3(0., 5., 20.),
        ] {
            assert!(!obstruction(&p, eye, at), "wrong cutaway at {eye:?}");
        }
    }
}
