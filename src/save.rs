//! Save v1. Only authoritative city state and the player's view are serialized.
//! The renderer, spatial indices and simulation caches are rebuilt on restore.
use crate::{
    camera::Camera,
    city::{City, Parcel},
    game::Game,
    land::{Land, Terrain, hash, inside},
    overlay::Layer,
    play::Start,
    scene::Scene,
    simulation::STEP,
    tools::{Tool, Tools},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: u32 = 1;
const MAX_BYTES: u64 = 96 * 1024 * 1024;

#[derive(Serialize, Deserialize, Debug)]
pub struct Save {
    version: u32,
    #[serde(default, skip_serializing_if = "Terrain::original")]
    terrain: Terrain,
    city: City,
    camera: Camera,
    hour: f64,
    speed: u8,
    tick_fraction: f64,
    overlay: Layer,
    grid: bool,
}

fn parcel_ok(p: Parcel) -> bool {
    p.pos.is_finite()
        && inside(p.pos)
        && p.front.is_finite()
        && inside(p.front)
        && p.size.is_finite()
        && p.size.min_element() >= 1.
        && p.size.max_element() <= 128.
        && p.yaw.is_finite()
        && p.pos.distance_squared(p.front) < 128. * 128.
}

impl Save {
    fn validate(&self) -> Result<(), String> {
        if self.version != VERSION {
            return Err(format!("Save version {} is unsupported", self.version));
        }
        let c = &self.city;
        if !self.camera.focus.is_finite()
            || !inside(self.camera.focus)
            || !self.camera.yaw.is_finite()
            || !(3.99..=16001.).contains(&self.camera.distance)
            || !(0.074..=1.566).contains(&self.camera.pitch)
            || !(0.0..24.0).contains(&self.hour)
            || !matches!(self.speed, 0 | 1 | 3 | 8)
            || !(0.0..STEP).contains(&self.tick_fraction)
            || c.tick > 1_000_000_000_000
            || c.taxes.iter().any(|&r| r > 20)
            || c.cash.unsigned_abs() > 1_000_000_000_000_000
        {
            return Err("Invalid city clock, camera or finances".into());
        }
        let roads = &c.roads;
        if roads.nodes.len() > 500_000
            || roads.edges.len() > 131_072
            || c.lots.len() >= 131_072
            || c.sites.len() > 100_000
        {
            return Err("Save exceeds the supported region size".into());
        }
        if roads.nodes.iter().any(|&v| !v.is_finite() || !inside(v))
            || roads.edges.iter().any(|e| {
                e.a >= roads.nodes.len()
                    || e.b >= roads.nodes.len()
                    || roads.nodes[e.a].distance_squared(roads.nodes[e.b]) < 0.01
            })
        {
            return Err("Invalid road coordinates or junctions".into());
        }
        if c.sites.iter().any(|s| !parcel_ok(s.parcel))
            || c.lots.iter().any(|l| {
                !parcel_ok(l.parcel)
                    || !(1..=3).contains(&l.density)
                    || l.stage > l.density
                    || !(1..=3).contains(&l.wealth)
                    || l.occupied > l.capacity()
            })
        {
            return Err("Invalid parcel, facility or occupancy".into());
        }
        Ok(())
    }
    fn read(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                "No save in this slot".to_string()
            } else {
                e.to_string()
            }
        })?;
        let mut data = Vec::new();
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut data)
            .map_err(|e| e.to_string())?;
        if data.len() as u64 > MAX_BYTES {
            return Err("Save is too large".into());
        }
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        let header: Header =
            serde_json::from_slice(&data).map_err(|_| "Cannot read save header")?;
        if header.version != VERSION {
            return Err(format!("Unsupported save version {}", header.version));
        }
        let save: Save = serde_json::from_slice(&data)
            .map_err(|e| format!("Damaged save at line {}", e.line()))?;
        save.validate()?;
        Ok(save)
    }
    fn write(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("Save is too large".into());
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        if path.try_exists().map_err(|e| e.to_string())? {
            // Refuse to overwrite files from another version, or a damaged file
            // whose backup may be the player's only remaining good copy.
            let old = Self::read(path).map_err(|e| format!("{e}. Save in another slot"))?;
            let previous = serde_json::to_vec(&old).map_err(|e| e.to_string())?;
            write_atomic(&backup(path), &previous).map_err(|e| format!("Backup failed. {e}"))?;
        }
        write_atomic(path, &bytes).map_err(|e| e.to_string())
    }
}

fn backup(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".bak");
    p.into()
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut p = path.as_os_str().to_owned();
    p.push(format!(".{}.tmp", std::process::id()));
    let temp = PathBuf::from(p);
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let result = out.write_all(bytes).and_then(|_| out.sync_all());
    drop(out);
    let result = result.and_then(|_| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub struct Draft {
    pub start: Start,
    pub terrain: Terrain,
    pub seed: String,
}
impl Draft {
    pub fn map(&self) -> Option<(u32, Terrain)> {
        if self.start == Start::Empty {
            Some((self.seed.parse().ok()?, self.terrain))
        } else {
            Some((crate::land::DEFAULT_SEED, Terrain::Basin))
        }
    }
    pub fn randomize(&mut self, prior: u32) {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos();
        let seed = hash(self.seed.parse::<u32>().unwrap_or(prior) ^ n);
        self.seed = if seed == prior {
            seed.wrapping_add(1)
        } else {
            seed
        }
        .to_string();
    }
}
#[derive(Default, Debug, PartialEq)]
pub enum ExitState {
    #[default]
    Playing,
    Confirm(Option<String>),
    Ready,
}
pub struct Slots {
    saved_revision: Option<u64>,
    pub exit: ExitState,
    custom: Option<PathBuf>,
    pub current: u8,
    pub draft: Option<Draft>,
}
impl Slots {
    pub fn new(custom: Option<PathBuf>) -> Self {
        Self {
            custom,
            saved_revision: None,
            exit: ExitState::Playing,
            current: 1,
            draft: None,
        }
    }
    pub fn modal(&self) -> bool {
        self.draft.is_some() || self.exit != ExitState::Playing
    }
    pub fn path(&self) -> PathBuf {
        if let Some(custom) = &self.custom {
            if self.current == 1 {
                return custom.clone();
            }
            return custom.with_extension(format!("{}.annex", self.current));
        }
        let env = |name| {
            std::env::var_os(name)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
        };
        let home = env("HOME");
        let root = if cfg!(windows) {
            env("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            home.map(|p| p.join("Library/Application Support"))
        } else {
            env("XDG_DATA_HOME").or_else(|| home.map(|p| p.join(".local/share")))
        };
        root.unwrap_or_else(|| PathBuf::from("."))
            .join("Annex")
            .join(format!("city-{}.annex", self.current))
    }
}

impl Game {
    fn snapshot(&self) -> Save {
        Save {
            version: VERSION,
            terrain: self.land.terrain,
            city: self.city.clone(),
            camera: self.camera,
            hour: self.hour,
            speed: self.speed,
            tick_fraction: self.accumulator,
            overlay: self.overlay,
            grid: self.tools.grid,
        }
    }

    pub fn request_close(&mut self) {
        if self.slots.exit != ExitState::Playing {
            return;
        }
        let untouched = self.slots.saved_revision.is_none()
            && self.city.roads.edges.is_empty()
            && self.city.lots.is_empty()
            && self.city.sites.is_empty()
            && self.city.taxes == [9; 3]
            && self.tools.history.is_empty();
        if untouched || self.slots.saved_revision == Some(self.simulation.revision) {
            self.slots.exit = ExitState::Ready;
            return;
        }
        self.tools.cancel();
        self.pan = false;
        self.orbit = false;
        self.keys.clear();
        self.slots.draft = None;
        self.slots.exit = ExitState::Confirm(None);
    }

    pub fn save_and_leave(&mut self) {
        self.slots.exit = match self.write_slot() {
            Ok(()) => ExitState::Ready,
            Err(e) => ExitState::Confirm(Some(e)),
        };
    }

    fn write_slot(&mut self) -> Result<(), String> {
        let path = self.slots.path();
        self.snapshot().write(&path)?;
        self.slots.saved_revision = Some(self.simulation.revision);
        println!("Saved {}", path.display());
        Ok(())
    }

    pub fn save(&mut self) {
        self.slots.draft = None;
        match self.write_slot() {
            Ok(()) => {
                self.tell(format!("City saved in slot {}", self.slots.current));
            }
            Err(e) => self.tell(format!("Save failed   ·   {e}")),
        }
    }

    pub fn restore(&mut self, previous: bool) -> Result<(), String> {
        let mut path = self.slots.path();
        if previous {
            path = backup(&path);
        }
        let save = Save::read(&path)?;
        self.install(save);
        self.slots.saved_revision = Some(self.simulation.revision);
        println!("Loaded {}", path.display());
        self.tell(format!(
            "{} restored from slot {}",
            if previous { "Backup" } else { "City" },
            self.slots.current
        ));
        Ok(())
    }
    pub fn load(&mut self, previous: bool) {
        if let Err(e) = self.restore(previous) {
            self.tell(format!("Load failed   ·   {e}"));
        }
    }

    pub fn new_map(&mut self) {
        let Some(draft) = &self.slots.draft else {
            self.tools.cancel();
            self.pan = false;
            self.orbit = false;
            self.keys.clear();
            let mut draft = Draft {
                start: Start::Empty,
                terrain: self.land.terrain,
                seed: String::new(),
            };
            draft.randomize(self.land.seed);
            self.slots.draft = Some(draft);
            return;
        };
        let Some((seed, terrain)) = draft.map() else {
            return;
        };
        let start = draft.start;
        let replacement = (self.land.seed != seed || self.land.terrain != terrain)
            .then(|| Land::generate_as(seed, terrain));
        let city = match start.build(replacement.as_ref().unwrap_or(&self.land)) {
            Ok(city) => city,
            Err(e) => {
                self.cancel_draft();
                self.tell(format!("Could not open sample   ·   {e}"));
                return;
            }
        };
        if let Some(land) = replacement {
            self.change_land(land);
        }
        self.install(Save {
            version: VERSION,
            terrain,
            city,
            camera: start.camera(),
            hour: 14.5,
            speed: u8::from(start == Start::Empty),
            tick_fraction: 0.,
            overlay: Layer::None,
            grid: true,
        });
        if start == Start::Empty {
            self.tell(format!("New region   ·   Seed {seed}"));
        } else {
            self.tell("Sample paused   ·   Press Space to start the clock");
        }
    }

    fn change_land(&mut self, land: Land) {
        self.land = land;
        self.scene = Scene::grow(&self.land);
        self.fresh_land = true;
    }
    fn install(&mut self, s: Save) {
        if s.city.seed != self.land.seed || s.terrain != self.land.terrain {
            self.change_land(Land::generate_as(s.city.seed, s.terrain));
        }
        self.slots.draft = None;
        self.slots.saved_revision = None;
        self.slots.exit = ExitState::Playing;
        self.city = s.city;
        self.goal = s.camera;
        self.camera = s.camera;
        self.hour = s.hour;
        self.accumulator = s.tick_fraction;
        self.speed = s.speed;
        self.reset_resume_speed();
        self.overlay = s.overlay;
        self.pan = false;
        self.orbit = false;
        self.keys.clear();
        let blocks = std::mem::take(&mut self.tools.blocks);
        self.tools = Tools {
            grid: s.grid,
            blocks,
            pixels: self.tools.pixels,
            ..Default::default()
        };
        if !self.city.roads.edges.is_empty() {
            self.tools.choose(Tool::Inspect);
        }
        self.rebuild();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Options, simulation::Simulation};
    use winit::keyboard::KeyCode;

    fn sandbox(label: &str) -> Game {
        let mut options = Options::parse();
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let file = std::env::temp_dir().join(format!(
            "annex-{label}-{}-{stamp}.annex",
            std::process::id()
        ));
        options.save_path = Some(file);
        Game::new(&options)
    }
    #[test]
    fn city_load_restores_exact_play_and_continues_deterministically() {
        let mut g = sandbox("restore");
        let path = g.slots.path();
        g.city = crate::play::stress(&g.land).unwrap();
        g.camera = Camera::street();
        g.goal = g.camera;
        g.overlay = Layer::Traffic;
        g.speed = 3;
        g.city.taxes = [11, 8, 10];
        g.rebuild();
        for _ in 0..65 {
            g.tick(1. / 57.);
        }
        g.key(KeyCode::F5);
        let saved = g.snapshot();
        let bytes = serde_json::to_vec(&saved).unwrap();
        assert!(bytes.len() > 10_000 && bytes == fs::read(&path).unwrap());
        let mut expected = g.city.clone();
        let mut simulation = Simulation::new(&expected, &g.land);
        for _ in 0..200 {
            simulation.step(&mut expected);
        }
        let original = g.city.seed;
        g.new_map();
        assert_eq!(g.city.seed, original);
        g.new_map();
        assert_ne!(g.city.seed, original);
        assert!(g.city.lots.is_empty() && g.city.roads.edges.is_empty());
        g.key(KeyCode::F9);
        assert_eq!(g.land.seed, original);
        assert!(g.fresh_land);
        assert!(g.tools.history.is_empty() && g.simulation.network.components == 1);
        assert!(bytes == serde_json::to_vec(&g.snapshot()).unwrap());
        for _ in 0..200 {
            g.tick(1. / 30.);
        }
        assert!(serde_json::to_vec(&expected).unwrap() == serde_json::to_vec(&g.city).unwrap());
        assert_eq!(simulation.stats.ledger, g.simulation.stats.ledger);
        g.key(KeyCode::F5);
        assert!(fs::read(backup(&path)).unwrap() == bytes);
        g.keys.insert(KeyCode::ShiftLeft);
        g.key(KeyCode::F9);
        assert!(serde_json::to_vec(&g.snapshot()).unwrap() == bytes);
        fs::remove_file(&path).unwrap();
        fs::remove_file(backup(&path)).unwrap();
    }

    #[test]
    fn legacy_basin_is_identical_and_new_landscapes_retain_their_shape() {
        let mut g = sandbox("watershed");
        let path = g.slots.path();
        let legacy = serde_json::to_vec(&g.snapshot()).unwrap();
        assert!(
            serde_json::from_slice::<serde_json::Value>(&legacy)
                .unwrap()
                .get("terrain")
                .is_none()
        );
        let first = g.land.samples.clone();
        let mut next = g.snapshot();
        next.terrain = Terrain::Sound;
        g.install(next);
        assert_ne!(g.land.samples, first);
        let coastline = g.land.samples.clone();
        g.save();
        let sound = Save::read(&path).unwrap();
        assert_eq!(sound.terrain, Terrain::Sound);
        g.install(serde_json::from_slice(&legacy).unwrap());
        assert_eq!(g.land.samples, first);
        assert_eq!(serde_json::to_vec(&g.snapshot()).unwrap(), legacy);
        g.install(sound);
        assert_eq!(g.land.samples, coastline);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn exit_waits_for_a_successful_save_and_never_overwrites_damaged_slots() {
        let mut g = sandbox("quit");
        let first = g.slots.path();
        let original = br#"{"version":2}"#;
        fs::write(&first, original).unwrap();
        g.city = crate::play::starter(&g.land).unwrap();
        g.rebuild();
        g.key(KeyCode::F2);
        let before = g.city.clone();
        g.request_close();
        assert_eq!(g.slots.exit, ExitState::Confirm(None));
        g.tick(10.);
        g.key(KeyCode::F9);
        assert_eq!(g.city, before);
        g.save_and_leave();
        assert!(
            matches!(&g.slots.exit,ExitState::Confirm(Some(error)) if error.contains("Unsupported"))
        );
        assert_eq!(fs::read(&first).unwrap(), original);
        g.key(KeyCode::Escape);
        assert_eq!(g.slots.exit, ExitState::Playing);
        g.slots.current = 2;
        let second = g.slots.path();
        g.request_close();
        g.save_and_leave();
        assert_eq!(g.slots.exit, ExitState::Ready);
        assert_eq!(Save::read(&second).unwrap().city, before);
        g.restore(false).unwrap();
        assert_eq!(g.slots.exit, ExitState::Playing);
        g.request_close();
        assert_eq!(g.slots.exit, ExitState::Ready);
        fs::remove_file(first).unwrap();
        fs::remove_file(second).unwrap();
    }
    #[test]
    fn bad_data_or_version_does_not_change_world_or_replace_file() {
        let mut g = sandbox("bad");
        let path = g.slots.path();
        g.city = crate::play::starter(&g.land).unwrap();
        g.rebuild();
        let data = serde_json::to_vec(&g.snapshot()).unwrap();
        let mut bad = g.snapshot();
        bad.city.roads.edges[0].b = usize::MAX;
        let mut invalid_occupancy = g.snapshot();
        invalid_occupancy.city.lots[0].occupied = u32::MAX;
        for broken in [
            b"{".to_vec(),
            br#"{"version":2,"world":{}}"#.to_vec(),
            serde_json::to_vec(&bad).unwrap(),
            serde_json::to_vec(&invalid_occupancy).unwrap(),
        ] {
            fs::write(&path, &broken).unwrap();
            assert!(g.restore(false).is_err());
            assert!(data == serde_json::to_vec(&g.snapshot()).unwrap());
            g.save();
            assert!(g.tools.message.starts_with("Save failed"));
            assert!(broken == fs::read(&path).unwrap());
            assert!(!backup(&path).exists());
        }
        fs::remove_file(path).unwrap();
    }
}
