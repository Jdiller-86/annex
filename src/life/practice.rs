//! A repeatable starting point for an unaided player. No hints, timers,
//! special actions or scripted inputs appear in the live interface.
use super::*;
use crate::{game::Options, play::Start};
use action::{Act, Order};
use catalogue::Form;
use std::path::Path;

pub(super) fn town(opts: &mut Options, saves: &Path) {
    opts.house = None;
    opts.preset = Start::Town;
    opts.seed = crate::land::DEFAULT_SEED;
    opts.terrain = crate::land::Terrain::Basin;
    opts.hour = 14.5;
    opts.setup = false;
    opts.clean = false;
    opts.distance = None;
    opts.load = false;
    opts.minimap = false;
    opts.menu = None;
    opts.camera = "start".into();
    opts.tool = None;
    opts.layer = crate::overlay::Layer::None;
    opts.pane = Default::default();
    opts.lesson = None;
    opts.meeting = None;
    opts.problem = false;
    opts.district_demo = false;
    opts.save_path = Some(saves.join("life.annex"));
}

pub(crate) fn options(mut opts: Options) -> Result<Options, &'static str> {
    if opts.load || opts.save_path.is_some() || opts.benchmark || opts.framing.is_some() {
        return Err(
            "Practice uses a fresh temporary folder and a fixed town. Leave out load, save path, framing and benchmark options.",
        );
    }
    let dir = std::env::temp_dir().join("Annex Practice");
    std::fs::create_dir_all(&dir).map_err(|_| "Could not prepare a temporary practice folder.")?;
    let saves = crate::verify::fresh_save_dir(&dir);
    town(&mut opts, &saves);
    opts.career = false;
    opts.house = Some("house".into());
    opts.perspective = false;
    println!("Practice only. Saves and settings in {}", saves.display());
    Ok(opts)
}

impl Game {
    pub(crate) fn begin_practice(&mut self) {
        self.set_speed(0);
        let f = self
            .life
            .world
            .as_mut()
            .and_then(World::live_mut)
            .expect("missing practice household");
        f.selected = f.members[0].id;
        for p in &mut f.members {
            p.autonomy = people::Policy::Manual;
            p.needs = [70.; 7];
            p.task = None;
            p.queue.clear();
        }
        self.life.touch();
        self.practice = Some(Box::new(self.snapshot()));
    }

    /// F12 starts the next trial. The moderator can hold Shift to open
    /// during a real reading order for the cancellation task. Neither
    /// reset reads nor writes any slot, even after returning to City.
    pub(crate) fn reset_practice(&mut self, reading: bool) {
        let Some(first) = self.practice.as_deref() else {
            return;
        };
        self.install(first.clone());
        self.clean = false;
        self.hud = false;
        self.life.touch();
        if !reading {
            return;
        }
        let w = self.life.world.as_mut().unwrap();
        let now = w.clock.now;
        let f = w.live_mut().unwrap();
        let seat = f
            .house
            .items
            .iter()
            .find(|v| v.at.is_some() && matches!(v.form(), Form::Sofa | Form::Armchair))
            .unwrap()
            .id;
        f.queue(0, Order::item(Act::Read, seat), now).unwrap();
        for _ in 0..120 {
            if self
                .life
                .family()
                .unwrap()
                .active()
                .task
                .as_ref()
                .is_some_and(|t| t.started)
            {
                break;
            }
            self.advance_life(1.);
        }
        self.life.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::replay::buy;
    use winit::keyboard::KeyCode::*;
    #[test]
    fn practice_resets_real_orders_city_and_purchases_in_a_private_folder() {
        let mut o = Options::parse();
        o.save_path = Some("player.annex".into());
        assert!(options(o).is_err());
        let opts = options(Options::parse()).unwrap();
        let mut g = Game::new(&opts);
        g.begin_practice();
        let folder = g.slots.folder();
        assert!(folder.starts_with(std::env::temp_dir().join("Annex Practice")));
        let f = g.life.family().unwrap();
        assert!(f.members[0].bio.age >= 18 && f.members[1].bio.age >= 18);
        assert!(f.pantry.meals > 0 && f.district.power() && f.district.water());
        use house::{Change, Face, Transaction};
        assert!(
            f.house.levels[0].walls.iter().any(|wall| {
                let edge = wall.edge;
                if wall.face != Face::Wall
                    || edge.tiles().iter().any(|&cell| f.house.tile(0, cell) == 0)
                {
                    return false;
                }
                let mut tx = Transaction::start(&f.house);
                let door = Change::Wall {
                    level: 0,
                    start: edge,
                    end: edge,
                    face: Some(Face::Door),
                    color: 0,
                };
                tx.apply(door, f.cash).is_ok()
                    && tx.ready().is_ok()
                    && tx.plan.levels[0].face(edge) == Some(Face::Door)
            }),
            "Need an interior wall where a door will fit"
        );
        let trial = |o: Order| {
            let mut home = f.clone();
            home.queue(0, o, g.life.world.as_ref().unwrap().clock.now)
                .unwrap()
        };
        trial(Order::person(Act::Chat, f.members[1].id));
        let fridge = f
            .house
            .items
            .iter()
            .find(|v| v.at.is_some() && v.form() == Form::Fridge)
            .unwrap();
        trial(Order::item(Act::Snack, fridge.id));
        let (cash, items) = (f.cash, f.house.items.len());
        let city_cash = g.city.cash;
        assert!(g.slots.cities().iter().all(|c| !c.ready));
        buy(&mut g, catalogue::Product::Oxblood, 0);
        assert!(g.life.family().unwrap().cash < cash);
        g.key(F1);
        assert!(!g.life.playing());
        g.city.cash += 150;
        g.keys.insert(ShiftLeft);
        g.key(F12);
        assert!(g.life.playing());
        assert_eq!(g.city.cash, city_cash);
        let p = g.life.family().unwrap().active().task.as_ref().unwrap();
        assert!(p.started && p.order.act == Act::Read);
        g.key(F12);
        let f = g.life.family().unwrap();
        assert!(f.active().task.is_none());
        assert_eq!(f.house.items.len(), items);
        assert_eq!(f.cash, cash);
        assert_eq!(g.speed, 0);
        assert!(!g.slots.modal());
        std::fs::remove_dir(folder).expect("practice reset must not touch disk");
    }
}
