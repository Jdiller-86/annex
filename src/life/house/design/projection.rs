//! Carry the measured return of a street-facing gable, bay or sunroom
//! into the editable plan. Never derive the shape again from the seed.
use super::*;
use crate::mesh::Mount;

#[derive(Clone, Copy)]
pub(super) struct Front {
    left: i16,
    right: i16,
    depth: i16,
}

impl Front {
    pub(super) fn measure(s: &Site, parts: &[Piece]) -> Option<Self> {
        if s.frame.flat {
            return None;
        }
        parts.iter().find_map(|piece| {
            let [w, h, d, _] = piece.data.scale;
            if piece.mount != Mount::Projection || h < 2. {
                return None;
            }
            let [x, _, z, _] = piece.data.origin;
            let q = s.frame.local(vec2(x, z));
            let lo = s.start;
            let hi = lo + s.w;
            if q.x < lo as f32 || q.x > hi as f32 || q.y > 1. || q.y < -2.5 {
                return None;
            }
            let half = w / (s.frame.scale.x * 2.);
            let reach = d / (s.frame.scale.y * 2.) - q.y;
            if reach < 0.76 {
                return None;
            }
            let mut left = ((q.x - half).round() as i16).max(lo);
            let mut right = ((q.x + half).round() as i16).min(hi);
            // Rounding a window bay to whole tiles may never cover the door.
            if q.x < (s.door as f32 + 0.5) {
                right = right.min(s.door);
            } else {
                left = left.max(s.door + 1);
            }
            (right - left >= 2).then_some(Self {
                left,
                right,
                depth: (reach.round() as i16).clamp(1, 3),
            })
        })
    }

    pub(super) fn extend(self, h: &mut House, move_furniture: bool) {
        let Self { left, right, depth } = self;
        let width = h.width as usize;
        // Extend the grid towards the street. Compensate the local
        // coordinates so the entrance, stairs and rear garden stay put.
        h.depth += depth;
        h.entry.z += depth;
        h.frame.origin = h.frame.locate(vec2(0., -f32::from(depth)));
        for i in 0..h.levels.len() {
            let l = &mut h.levels[i];
            let mut front = vec![0; width * depth as usize];
            for row in front.chunks_exact_mut(width) {
                let cols = left as usize..right as usize;
                row[cols.clone()].copy_from_slice(&l.floor[cols]);
            }
            front.append(&mut l.floor);
            l.floor = front;
            for s in &mut l.stairs {
                s.z += depth;
            }
            let mut dividers = vec![];
            for w in &mut l.walls {
                let e = &mut w.edge;
                if e.z == 0 {
                    if e.vertical && (left + 1..right).contains(&e.x) {
                        // A projection shared by two bedrooms must not
                        // create a passage around their dividing wall.
                        dividers.push((e.x, w.color));
                    }
                    if !e.vertical && (left..right).contains(&e.x) {
                        continue;
                    }
                }
                e.z += depth;
            }
            for (x, color) in dividers {
                for z in 0..depth {
                    l.set(Edge::down(x, z), Face::Wall, color);
                }
            }
            h.enclose(i as u8);
        }
        // Move wall fittings and pieces set against the front wall as
        // units, including the objects resting on those pieces.
        let at_wall = |item: &Item| {
            item.at.is_some_and(|a| {
                a.z == 0
                    && a.x >= left * 2
                    && a.x + item.size()[0] <= right * 2
                    && (item.form().place() == Place::Wall
                        || move_furniture && item.form().place() == Place::Floor)
            })
        };
        let moved: Vec<_> = h
            .items
            .iter()
            .filter(|item| at_wall(item))
            .copied()
            .collect();
        for item in &mut h.items {
            let placed = at_wall(item)
                || item.form().place() == Place::Top
                    && item
                        .at
                        .is_some_and(|a| moved.iter().any(|base| base.covers(a)));
            if !placed && let Some(at) = &mut item.at {
                at.z += depth * 2;
            }
        }
        // A wide picture can straddle the new corner. Rehang it on a
        // complete run of wall in the same room, away from windows.
        for i in 0..h.items.len() {
            let item = h.items[i];
            if item.form().place() != Place::Wall || h.can_place(item).is_ok() {
                continue;
            }
            let Some(a) = item.at else { continue };
            let Some(room) = h.room(a.level, a.tile()) else {
                continue;
            };
            let mut candidates = Vec::new();
            for (k, inside) in room.boundary {
                let wall = h.levels[a.level as usize].walls[k];
                if wall.face != Face::Wall {
                    continue;
                }
                let e = wall.edge;
                let turn = match (e.vertical, inside) {
                    (true, true) => 3,
                    (true, false) => 1,
                    (false, true) => 0,
                    (false, false) => 2,
                };
                let mut candidate = Item { turn, ..item };
                let [w, d] = candidate.size();
                let origin = Spot::new(
                    2 * e.x - if turn == 1 { w } else { 0 },
                    2 * e.z - if turn == 2 { d } else { 0 },
                    a.level,
                );
                for n in 0..2 {
                    let at = if e.vertical {
                        origin.plus(0, n)
                    } else {
                        origin.plus(n, 0)
                    };
                    candidate.at = Some(at);
                    if h.can_place(candidate).is_ok()
                        && !h.items.iter().any(|other| {
                            other.id != item.id
                                && matches!(other.form().place(), Place::Wall | Place::Floor)
                                && candidate.cells().any(|p| other.covers(p))
                        })
                    {
                        candidates.push((at.distance(a), candidate));
                    }
                }
            }
            if let Some((_, best)) = candidates.into_iter().min_by_key(|p| p.0) {
                h.items[i] = best;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn street_returns_become_walkable_without_moving_the_front_door() {
        let g = crate::life::tests::town();
        let mut total = 0;
        let mut success = 0;
        let mut levels = 0;
        for (i, lot) in g.city.lots.iter().enumerate().filter(|(_, l)| l.stage == 1) {
            for unit in 0..Address::units(lot) {
                let address = Address::of(lot, unit);
                let parts = address.pieces(&g.scene, i);
                let site = Site::measure(lot, address, &g.land, parts);
                let Some(front) = Front::measure(&site, parts) else {
                    continue;
                };
                let count = address.residents(lot);
                if count == 0 {
                    continue;
                }
                total += 1;
                let h = House::generate(lot, address, &g.land, parts, count).unwrap();
                assert_ne!(h.entry.z, 0, "lot {i} unit {unit}");
                assert_eq!(h.entry.z, front.depth);
                let original = site.frame.locate(vec2(site.door as f32 + 0.5, 0.));
                assert!(original.distance(h.frame.locate(h.entry.middle())) < 0.001);
                for l in 0..h.levels.len() as u8 {
                    levels += 1;
                    let rooms = h.rooms(l);
                    for x in front.left..front.right {
                        assert!(h.tile(l, [x, 0]) > 0);
                        let room = rooms.iter().find(|r| r.tiles.contains(&[x, 0])).unwrap();
                        assert!(room.tiles.contains(&[x, front.depth]));
                    }
                    assert!(h.tile(l, [site.door, 0]) == 0);
                }
                let nav = Routes::new(&h);
                assert!(nav.inspect(&h).is_ok());
                success += 1;
            }
        }
        println!("Fitted {success}/{total} projecting rooms, {levels} storeys");
        assert!(total >= 100);
        assert_eq!(success, total);
        assert!(levels > success);
    }
}
