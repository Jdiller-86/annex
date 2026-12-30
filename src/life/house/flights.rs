//! Find a small selection of usable stairs on demand. Match the player's
//! click rules and confirm the routes before drawing a suggested flight.
use super::*;

impl House {
    pub fn stair_sites(&self, level: u8) -> Vec<Flight> {
        let mut sites = Vec::new();
        let n = level as usize;
        if n + 1 >= self.levels.len() || self.levels[n].stairs.len() >= 8 {
            return sites;
        }
        let low = &self.levels[n];
        let high = &self.levels[n + 1];
        let mut clear: Vec<_> = low
            .floor
            .iter()
            .zip(&high.floor)
            .map(|(&a, &b)| a != 0 && b != 0)
            .collect();
        for cell in self
            .items
            .iter()
            .filter(|i| {
                i.at.is_some_and(|p| p.level == level || p.level == level + 1)
            })
            .flat_map(|i| i.cells())
        {
            let [x, z] = cell.tile();
            if let Some(k) = self.index(x, z) {
                clear[k] = false;
            }
        }
        let mut door = vec![false; clear.len()];
        for wall in low
            .walls
            .iter()
            .chain(&high.walls)
            .filter(|wall| wall.face.walk())
        {
            for [x, z] in wall.edge.tiles() {
                if let Some(i) = self.index(x, z) {
                    door[i] = true;
                }
            }
        }
        let mut private = vec![false; clear.len()];
        for room in self.rooms(level) {
            if room.beds > 0 || room.toilet {
                for [x, z] in room.tiles {
                    if let Some(i) = self.index(x, z) {
                        private[i] = true;
                    }
                }
            }
        }
        let below = self.levels.get(n.wrapping_sub(1));
        let mut ranked = vec![];
        for z in 0..self.depth {
            for x in 0..self.width {
                let k = self.index(x, z).unwrap();
                if !clear[k] {
                    continue;
                }
                for turn in 0..4 {
                    let f = Flight { x, z, turn };
                    let tile = |step| {
                        let [x, z] = f.tile(step);
                        self.index(x, z)
                    };
                    if !(1..=2).all(|step| tile(step).is_some_and(|i| clear[i]))
                        || self.tile(level, f.tile(-1)) == 0
                        || self.tile(level + 1, f.tile(3)) == 0
                    {
                        continue;
                    }
                    // Prefer a return right beside the previous landing.
                    // Avoid private rooms and stairs in front of a door.
                    let from = f.landing(level, false);
                    let distance = below
                        .into_iter()
                        .flat_map(|b| &b.stairs)
                        .map(|s| from.distance(s.landing(level - 1, true)))
                        .min()
                        .unwrap_or_else(|| from.distance(self.front()));
                    let [a, b] = direction(turn);
                    let open_sides = [1, -1]
                        .into_iter()
                        .filter(|s| self.tile(level, [x + s * b, z - s * a]) != 0)
                        .count() as i16;
                    let in_way = (0..3).any(|i| door[tile(i).unwrap()]);
                    let score = distance
                        + 4 * open_sides
                        + 32 * i16::from(private[k])
                        + 56 * i16::from(in_way);
                    ranked.push((score, f));
                }
            }
        }
        ranked.sort_by_key(|s| s.0);
        let mut plan = self.clone();
        for (_, f) in ranked {
            // The draft can have other unfinished changes. Only offer
            // sites that would let this household actually move back in.
            if plan.stair_ok(level, f).is_err() {
                continue;
            }
            plan.levels[n].stairs.push(f);
            let valid = plan.check().is_ok() && {
                let nav = Routes::new(&plan);
                nav.inspect(&plan).is_ok() && nav.essentials(&plan).is_ok()
            };
            plan.levels[n].stairs.pop();
            if valid {
                sites.push(f);
                if sites.len() == 6 {
                    break;
                }
            }
        }
        sites
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suggested_stairs_reach_every_landing_without_packing_furniture() {
        let g = crate::life::tests::town();
        let home = &g.life.family().unwrap().house;
        let mut tx = Transaction::start(home);
        for _ in home.levels.len()..MAX_FLOORS {
            let l = (tx.plan.levels.len() - 1) as u8;
            assert!(tx.plan.stair_sites(l).is_empty());
            tx.apply(Change::NewLevel, 50000).unwrap();
            let draft = tx.plan.clone();
            let cost = tx.cost;
            let choices = tx.plan.stair_sites(l);
            assert!(!choices.is_empty(), "no usable flight on {l}");
            for &s in &choices {
                assert_eq!(tx.apply(Change::Stairs(l, s), 50000), Ok(580));
                let route = tx.ready().unwrap();
                assert!(route.reached(s.landing(l, false)) && route.reached(s.landing(l, true)));
                assert!(tx.apply(Change::Stairs(l, s), 50000).is_err());
                tx.undo();
                assert_eq!(draft, tx.plan);
                assert_eq!(tx.cost, cost);
            }
            tx.apply(Change::Stairs(l, choices[0]), 50000).unwrap();
            assert_eq!(tx.plan.items, home.items);
        }
        let top = tx.plan.levels.len() - 2;
        let below = tx.plan.levels[top - 1].stairs[0];
        tx.plan.levels[top].stairs.clear();
        let back = below.tile(2);
        let opposed = Flight {
            x: back[0],
            z: back[1],
            turn: (below.turn + 2) % 4,
        };
        assert!(tx.apply(Change::Stairs(top as u8, opposed), 50000).is_err());
        // Same pitch a full storey above has safe headroom.
        tx.apply(Change::Stairs(top as u8, below), 50000).unwrap();
        tx.ready().unwrap();
    }
}
