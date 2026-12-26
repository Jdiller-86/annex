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
    fs::{self, File},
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
            return Err(format!("Unsupported save version {}", self.version));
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
        if !c.within_region_limits() {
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
    fn read_file(path: &Path, meta: &fs::Metadata) -> Result<(Self, Vec<u8>), String> {
        if !meta.is_file() {
            return Err("Expected a regular save file".into());
        }
        if meta.len() > MAX_BYTES {
            return Err("Save is too large".into());
        }
        let mut data = Vec::with_capacity(meta.len() as usize);
        File::open(path)
            .map_err(|e| e.to_string())?
            .take(MAX_BYTES + 1)
            .read_to_end(&mut data)
            .map_err(|e| e.to_string())?;
        if data.len() as u64 > MAX_BYTES {
            return Err("Save is too large".into());
        }
        // Require a JSON object as before. Serde also accepts positional
        // arrays for structs, which omit the field names that identify v1.
        if data.iter().copied().find(|b| !b.is_ascii_whitespace()) != Some(b'{') {
            return Err("Cannot read save header".into());
        }
        let save: Save = serde_json::from_slice(&data).map_err(|e| {
            // Only parse a second time when a different format might explain
            // the failure. Normal saves and their backups take a single pass.
            #[derive(Deserialize)]
            struct Header {
                version: u32,
            }
            match serde_json::from_slice::<Header>(&data) {
                Ok(h) if h.version != VERSION => format!("Unsupported save version {}", h.version),
                Ok(_) => format!("Damaged save at line {}", e.line()),
                Err(_) => "Cannot read save header".into(),
            }
        })?;
        save.validate()?;
        Ok((save, data))
    }
    #[cfg(test)]
    fn read(path: &Path) -> Result<Self, String> {
        Self::read_with_bytes(path).map(|(save, _)| save)
    }
    fn read_with_bytes(path: &Path) -> Result<(Self, Vec<u8>), String> {
        let meta = fs::metadata(path).map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                "No save file found".to_string()
            } else {
                e.to_string()
            }
        })?;
        Self::read_file(path, &meta)
    }

    // A rename replaces a link itself, even if its target is missing. Only
    // replace writable, regular v1 saves. Keep their original bytes for recovery.
    fn read_for_replacement(path: &Path) -> Result<Option<(Self, Vec<u8>)>, String> {
        match fs::symlink_metadata(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
            Ok(meta) if meta.permissions().readonly() => Err("Save is read-only".into()),
            Ok(meta) => Self::read_file(path, &meta).map(Some),
        }
    }

    #[cfg(test)]
    fn write(&self, path: &Path) -> Result<(), String> {
        self.write_checked(path, |_| true).map(drop)
    }
    fn write_checked(
        &self,
        path: &Path,
        authorized: impl FnOnce(&[u8]) -> bool,
    ) -> Result<Written, String> {
        self.validate()?;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("Save is too large".into());
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let Some((previous, old)) =
            Self::read_for_replacement(path).map_err(|e| format!("{e}. Save in another slot"))?
        else {
            replace(path, &bytes).map_err(|e| e.to_string())?;
            return Ok(Written::Saved(bytes));
        };
        // Repeated saves also preserve compatible files using different JSON
        // formatting or additional fields that this version doesn't emit.
        if old == bytes
            || (previous.city.tick == self.city.tick
                && previous.city == self.city
                && serde_json::to_vec(&previous).map_err(|e| e.to_string())? == bytes)
        {
            return Ok(Written::Saved(old));
        }
        if !authorized(&old) {
            let residents = previous
                .city
                .lots
                .iter()
                .filter(|l| l.zone == crate::city::Zone::Housing)
                .map(|l| l.occupied)
                .sum();
            return Ok(Written::Occupied(Occupied {
                residents,
                seed: previous.city.seed,
                tick: previous.city.tick,
                bytes: old,
            }));
        }
        drop(previous);
        // Finish the new file before rotating either generation. A short write
        // or full disk must not consume the player's previous backup.
        let new = Pending::stage(path, &bytes).map_err(|e| e.to_string())?;
        let bak = backup(path);
        let prior = Self::read_for_replacement(&bak)
            .map_err(|e| format!("Backup failed. {e}. Save in another slot"))?
            .map(|(_, raw)| raw);
        if prior.as_ref() == Some(&old) {
            new.commit().map_err(|e| e.to_string())?;
            return Ok(Written::Saved(bytes));
        }
        replace(&bak, &old).map_err(|e| format!("Backup failed. {e}"))?;
        if let Err(e) = new.commit() {
            // Windows can allow reading the slot while another app denies
            // replacing it. Restore the earlier backup on a failed rename.
            if let Some(prior) = prior
                && let Err(recovery) = replace(&bak, &prior)
            {
                return Err(format!(
                    "{e}. Could not restore previous backup. {recovery}"
                ));
            }
            return Err(e.to_string());
        }
        Ok(Written::Saved(bytes))
    }
}

pub struct Occupied {
    pub residents: u32,
    pub seed: u32,
    pub tick: u64,
    bytes: Vec<u8>,
}
enum Written {
    Saved(Vec<u8>),
    Occupied(Occupied),
}

fn backup(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".bak");
    p.into()
}

struct Pending<'a> {
    dest: &'a Path,
    temp: PathBuf,
}
impl<'a> Pending<'a> {
    fn stage(dest: &'a Path, bytes: &[u8]) -> io::Result<Self> {
        for attempt in 0..64 {
            let mut name = dest.as_os_str().to_owned();
            name.push(format!(".{}.{attempt}.tmp", std::process::id()));
            let temp = PathBuf::from(name);
            let mut out = match File::create_new(&temp) {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                result => result?,
            };
            let pending = Self { dest, temp };
            let result = out.write_all(bytes).and_then(|_| out.sync_all());
            drop(out);
            result?;
            return Ok(pending);
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Cannot reserve a temporary save file",
        ))
    }
    fn commit(mut self) -> io::Result<()> {
        fs::rename(&self.temp, self.dest)?;
        self.temp.clear();
        // Persist the directory entry where the filesystem supports doing so.
        #[cfg(unix)]
        if let Some(dir) = self.dest.parent() {
            let dir = if dir.as_os_str().is_empty() {
                Path::new(".")
            } else {
                dir
            };
            let _ = File::open(dir).and_then(|d| d.sync_all());
        }
        Ok(())
    }
}
impl Drop for Pending<'_> {
    fn drop(&mut self) {
        if !self.temp.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.temp);
        }
    }
}
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    Pending::stage(path, bytes)?.commit()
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

// Simulation revision covers city edits and growth, but the clock advances
// between growth updates and the player can change the view while paused.
#[derive(PartialEq)]
struct SavedAt {
    revision: u64,
    tick: u64,
    camera: [f32; 5],
    hour: f64,
    speed: u8,
    tick_fraction: f64,
    overlay: Layer,
    grid: bool,
}

/// Hold the exact validated snapshot while the player decides. A second read
/// after confirmation could load a different file or discard the live city
/// on an I/O failure. This state is never part of a v1 save.
pub enum Replacement {
    Load {
        previous: bool,
        save: Box<Save>,
        bytes: Vec<u8>,
    },
    Overwrite {
        old: Occupied,
        leave: bool,
    },
    NewMap,
}

pub struct Slots {
    pub replacement: Option<Replacement>,
    saved_at: Option<SavedAt>,
    // F5 can safely advance only the exact generation last loaded or
    // written by this game. The selected slot is merely a destination.
    source: Option<(u8, Vec<u8>)>,
    pub exit: ExitState,
    custom: Option<PathBuf>,
    pub current: u8,
    pub draft: Option<Draft>,
}
impl Slots {
    pub fn new(custom: Option<PathBuf>) -> Self {
        Self {
            custom,
            replacement: None,
            saved_at: None,
            source: None,
            exit: ExitState::Playing,
            current: 1,
            draft: None,
        }
    }
    pub fn modal(&self) -> bool {
        self.draft.is_some() || self.replacement.is_some() || self.exit != ExitState::Playing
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
    fn save_state(&self) -> SavedAt {
        let c = self.camera;
        SavedAt {
            revision: self.simulation.revision,
            tick: self.city.tick,
            camera: [c.focus.x, c.focus.y, c.yaw, c.pitch, c.distance],
            hour: self.hour,
            speed: self.speed,
            tick_fraction: self.accumulator,
            overlay: self.overlay,
            grid: self.tools.grid,
        }
    }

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

    fn unsaved(&self) -> bool {
        let untouched = self.slots.saved_at.is_none()
            && self.city.roads.edges.is_empty()
            && self.city.lots.is_empty()
            && self.city.sites.is_empty()
            && self.city.taxes == [9; 3]
            && self.tools.history.is_empty();
        !untouched && self.slots.saved_at != Some(self.save_state())
    }
    pub fn request_close(&mut self) {
        if self.slots.exit != ExitState::Playing {
            return;
        }
        self.slots.replacement = None;
        if !self.unsaved() {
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
        self.save_to_slot(true, None);
    }

    pub fn save(&mut self) {
        self.slots.draft = None;
        self.save_to_slot(false, None);
    }

    fn pause_for_replacement(&mut self, decision: Replacement) {
        self.tools.cancel();
        self.pan = false;
        self.orbit = false;
        self.keys.clear();
        self.slots.exit = ExitState::Playing;
        self.slots.replacement = Some(decision);
    }

    fn save_to_slot(&mut self, leave: bool, confirmed: Option<&[u8]>) {
        let path = self.slots.path();
        let target = self.slots.current;
        let source = self
            .slots
            .source
            .as_ref()
            .filter(|(slot, _)| *slot == target)
            .map(|(_, bytes)| bytes.as_slice());
        let allowed = confirmed.or(source);
        match self
            .snapshot()
            .write_checked(&path, |bytes| Some(bytes) == allowed)
        {
            Ok(Written::Saved(bytes)) => {
                self.slots.source = Some((target, bytes));
                self.slots.saved_at = Some(self.save_state());
                println!("Saved {}", path.display());
                if leave {
                    self.slots.exit = ExitState::Ready;
                } else {
                    self.tell(format!("City saved in slot {target}"));
                }
            }
            Ok(Written::Occupied(old)) => {
                self.pause_for_replacement(Replacement::Overwrite { old, leave })
            }
            Err(e) if leave => self.slots.exit = ExitState::Confirm(Some(e)),
            Err(e) => self.file_error(format!("Save failed   ·   {e}")),
        }
    }

    fn read_slot(&self, previous: bool) -> Result<(Save, Vec<u8>), String> {
        let mut path = self.slots.path();
        if previous {
            path = backup(&path);
        }
        Save::read_with_bytes(&path)
    }
    fn load_snapshot(&mut self, save: Save, bytes: Vec<u8>, previous: bool) {
        self.install(save);
        self.slots.source = (!previous).then_some((self.slots.current, bytes));
        self.slots.saved_at = Some(self.save_state());
        self.tell(format!(
            "{} restored from slot {}",
            if previous { "Backup" } else { "City" },
            self.slots.current
        ));
    }
    pub fn restore(&mut self, previous: bool) -> Result<(), String> {
        let (save, bytes) = self.read_slot(previous)?;
        self.load_snapshot(save, bytes, previous);
        Ok(())
    }
    pub fn load(&mut self, previous: bool) {
        match self.read_slot(previous) {
            Ok((save, bytes)) if self.unsaved() => {
                self.pause_for_replacement(Replacement::Load {
                    previous,
                    save: Box::new(save),
                    bytes,
                });
            }
            Ok((save, bytes)) => self.load_snapshot(save, bytes, previous),
            Err(e) => {
                if previous {
                    self.file_error(format!("Backup load failed   ·   {e}"));
                } else if backup(&self.slots.path()).is_file() {
                    self.file_error(format!(
                        "Load failed   ·   {e}. Try Shift+F9 for the backup"
                    ));
                } else {
                    self.file_error(format!("Load failed   ·   {e}"));
                }
            }
        }
    }

    pub fn cancel_replacement(&mut self) {
        if matches!(
            self.slots.replacement.take(),
            Some(Replacement::Overwrite { leave: true, .. })
        ) {
            self.slots.exit = ExitState::Confirm(None);
        }
    }

    pub fn confirm_replacement(&mut self) {
        match self.slots.replacement.take() {
            Some(Replacement::Load {
                previous,
                save,
                bytes,
            }) => self.load_snapshot(*save, bytes, previous),
            Some(Replacement::NewMap) => self.install_draft(),
            Some(Replacement::Overwrite { old, leave }) => {
                self.save_to_slot(leave, Some(&old.bytes))
            }
            None => {}
        }
    }

    pub fn new_map(&mut self) {
        if self.slots.draft.is_none() {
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
        } else if self.unsaved() {
            self.slots.replacement = Some(Replacement::NewMap);
        } else {
            self.install_draft();
        }
    }

    fn install_draft(&mut self) {
        let Some(draft) = &self.slots.draft else {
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
        self.slots.saved_at = None;
        self.slots.source = None;
        self.slots.replacement = None;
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

    fn test_path(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "annex-{label}-{}-{stamp}.annex",
            std::process::id()
        ))
    }

    fn sandbox(label: &str) -> Game {
        let mut options = Options::parse();
        options.save_path = Some(test_path(label));
        Game::new(&options)
    }

    // A compatible v1 file written independently of the current serializer.
    const LEGACY: &[u8] = br#"{
        "version": 1, "note": "keep this copy intact",
        "city": {"seed": 1764, "roads": {"nodes": [], "edges": []}, "lots": [],
                 "sites": [], "cash": 180000, "taxes": [9, 9, 9], "tick": 17},
        "camera": {"focus": [-12.25, 0], "yaw": 0.45, "pitch": 0.9, "distance": 1000},
        "hour": 9.25, "speed": 0, "tick_fraction": 0.025, "grid": true, "overlay": "None"
    }"#;

    #[test]
    fn backups_keep_exact_bytes_and_rotate_only_for_a_changed_save() {
        let path = test_path("legacy");
        let bak = backup(&path);
        fs::write(&path, LEGACY).unwrap();
        let mut save = Save::read(&path).unwrap();
        assert_eq!(save.terrain, Terrain::Basin);
        save.write(&path).unwrap();
        assert_eq!(fs::read(&path).unwrap(), LEGACY);
        assert!(!bak.exists());
        save.city.tick += 1;
        save.write(&path).unwrap();
        let second = fs::read(&path).unwrap();
        assert_eq!(second, serde_json::to_vec(&save).unwrap());
        assert_eq!(fs::read(&bak).unwrap(), LEGACY);
        save.write(&path).unwrap();
        assert_eq!(fs::read(&bak).unwrap(), LEGACY);
        save.city.tick += 1;
        save.write(&path).unwrap();
        assert_eq!(fs::read(&bak).unwrap(), second);
        assert_eq!(Save::read(&path).unwrap().city.tick, 19);
        fs::remove_file(path).unwrap();
        fs::remove_file(bak).unwrap();
    }

    #[test]
    fn custom_slots_create_their_folder_and_round_trip_every_landform() {
        let dir = test_path("Régions enregistrées").with_extension("dir");
        let first = dir.join("Rivière du Nord.annex");
        let mut slots = Slots::new(Some(first.clone()));
        let mut save: Save = serde_json::from_slice(LEGACY).unwrap();
        save.city.seed = u32::MAX;
        save.tick_fraction = STEP.next_down();
        for (i, terrain) in Terrain::ALL.into_iter().enumerate() {
            slots.current = 1 + (i % 3) as u8;
            save.terrain = terrain;
            save.write(&slots.path()).unwrap();
            let restored = Save::read(&slots.path()).unwrap();
            assert_eq!(
                serde_json::to_vec(&restored).unwrap(),
                serde_json::to_vec(&save).unwrap()
            );
        }
        for (path, terrain) in [
            (backup(&first), Terrain::Basin),
            (first, Terrain::Delta),
            (dir.join("Rivière du Nord.2.annex"), Terrain::Sound),
            (dir.join("Rivière du Nord.3.annex"), Terrain::Highlands),
        ] {
            assert_eq!(Save::read(&path).unwrap().terrain, terrain);
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn stale_temp_is_skipped_and_protected_files_are_preserved() {
        let path = test_path("interrupted");
        let bak = backup(&path);
        let temp = path.with_extension(format!("annex.{}.0.tmp", std::process::id()));
        fs::write(&temp, b"interrupted").unwrap();
        let mut save: Save = serde_json::from_slice(LEGACY).unwrap();
        save.write(&path).unwrap();
        let first = fs::read(&path).unwrap();
        save.city.tick += 1;
        let permissions = fs::metadata(&path).unwrap().permissions();
        let mut protected = permissions.clone();
        protected.set_readonly(true);
        fs::set_permissions(&path, protected).unwrap();
        let result = save.write(&path);
        fs::set_permissions(&path, permissions).unwrap();
        assert!(result.is_err());
        assert!(!bak.exists());
        for protected in [b"{".as_slice(), br#"{"version":2}"#] {
            fs::write(&bak, protected).unwrap();
            assert!(save.write(&path).is_err());
            assert_eq!(fs::read(&bak).unwrap(), protected);
            assert_eq!(fs::read(&path).unwrap(), first);
        }
        assert_eq!(fs::read(&temp).unwrap(), b"interrupted");
        assert!(
            !path
                .with_extension(format!("annex.{}.1.tmp", std::process::id()))
                .exists()
        );
        fs::remove_file(temp).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_file(bak).unwrap();
    }

    #[test]
    fn invalid_current_state_and_oversized_files_cannot_replace_a_good_save() {
        let path = test_path("size");
        let bak = backup(&path);
        fs::write(&path, LEGACY).unwrap();
        let mut save = Save::read(&path).unwrap();
        save.tick_fraction = STEP;
        assert!(save.write(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), LEGACY);
        assert!(!bak.exists());
        save.tick_fraction = 0.;
        File::create_new(&bak)
            .unwrap()
            .set_len(MAX_BYTES + 1)
            .unwrap();
        assert_eq!(Save::read(&bak).unwrap_err(), "Save is too large");
        assert!(save.write(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), LEGACY);
        assert_eq!(fs::metadata(&bak).unwrap().len(), MAX_BYTES + 1);
        fs::remove_file(path).unwrap();
        fs::remove_file(bak).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_link_is_not_an_empty_slot() {
        let path = test_path("link");
        let missing = test_path("missing");
        std::os::unix::fs::symlink(&missing, &path).unwrap();
        let save: Save = serde_json::from_slice(LEGACY).unwrap();
        assert!(save.write(&path).is_err());
        assert_eq!(fs::read_link(&path).unwrap(), missing);
        assert!(!missing.exists());
        fs::remove_file(path).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn sharing_violations_keep_both_generations() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = test_path("locked").with_extension("dir");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("city.annex");
        let bak = backup(&path);
        let mut save: Save = serde_json::from_slice(LEGACY).unwrap();
        fs::write(&bak, LEGACY).unwrap();
        save.city.tick += 1;
        save.write(&path).unwrap();
        let first = fs::read(&path).unwrap();
        save.city.tick += 1;
        for locked in [&bak, &path] {
            // Permit reads and writes but deny deletion, including rename over the file.
            let _held = File::options()
                .read(true)
                .share_mode(3)
                .open(locked)
                .unwrap();
            assert!(save.write(&path).is_err());
            assert_eq!(fs::read(&path).unwrap(), first);
            assert_eq!(fs::read(&bak).unwrap(), LEGACY);
        }
        save.write(&path).unwrap();
        assert_eq!(fs::read(&bak).unwrap(), first);
        fs::remove_file(path).unwrap();
        fs::remove_file(bak).unwrap();
        // A failed backup or final rename must not strand a staged file.
        fs::remove_dir(dir).unwrap();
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
        g.key(KeyCode::KeyG);
        g.request_close();
        assert_eq!(g.slots.exit, ExitState::Confirm(None));
        g.key(KeyCode::Escape);
        g.key(KeyCode::KeyG);
        let revision = g.simulation.revision;
        g.tick(0.025);
        assert_eq!(g.simulation.revision, revision);
        g.request_close();
        assert_eq!(g.slots.exit, ExitState::Confirm(None));
        g.key(KeyCode::Escape);
        g.restore(false).unwrap();
        g.request_close();
        assert_eq!(g.slots.exit, ExitState::Ready);
        fs::remove_file(first).unwrap();
        fs::remove_file(second).unwrap();
    }
    #[test]
    fn canceling_a_load_cannot_assign_quicksave_to_another_city() {
        let mut g = sandbox("different-city");
        g.city = crate::play::starter(&g.land).unwrap();
        g.rebuild();
        let here = g.slots.path();
        g.save();
        let first = fs::read(&here).unwrap();
        g.tick(0.2);
        g.slots.current = 2;
        let there = g.slots.path();
        fs::write(&there, LEGACY).unwrap();
        g.key(KeyCode::F9);
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Load { .. })
        ));
        g.key(KeyCode::Escape);
        g.key(KeyCode::F5);
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Overwrite { leave: false, .. })
        ));
        g.key(KeyCode::Escape);
        assert!(!g.slots.modal());
        assert_eq!(fs::read(&there).unwrap(), LEGACY);
        assert_eq!(fs::read(&here).unwrap(), first);
        assert!(!backup(&there).exists());
        // The exit flow observes the same guard. A changed on-disk city
        // needs a new confirmation even while the question is on screen.
        g.request_close();
        g.save_and_leave();
        g.key(KeyCode::Escape);
        assert_eq!(g.slots.exit, ExitState::Confirm(None));
        g.save_and_leave();
        let mut other = Save::read(&there).unwrap();
        other.city.tick += 100;
        let replacement = serde_json::to_vec(&other).unwrap();
        fs::write(&there, &replacement).unwrap();
        g.confirm_replacement();
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Overwrite { leave: true, .. })
        ));
        assert_eq!(fs::read(&there).unwrap(), replacement);
        assert!(!backup(&there).exists());
        g.confirm_replacement();
        assert_eq!(g.slots.exit, ExitState::Ready);
        assert_eq!(Save::read(&there).unwrap().city, g.city);
        assert_eq!(fs::read(backup(&there)).unwrap(), replacement);
        assert_eq!(fs::read(&here).unwrap(), first);
        fs::remove_file(here).unwrap();
        fs::remove_file(backup(&there)).unwrap();
        fs::remove_file(there).unwrap();
    }

    #[test]
    fn a_fresh_session_or_backup_does_not_own_an_occupied_slot() {
        let mut g = sandbox("owned");
        let path = g.slots.path();
        fs::write(&path, LEGACY).unwrap();
        g.key(KeyCode::F5);
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Overwrite { .. })
        ));
        g.cancel_replacement();
        g.restore(false).unwrap();
        g.city.tick += 12;
        g.key(KeyCode::F5);
        assert!(!g.slots.modal());
        assert_eq!(fs::read(backup(&path)).unwrap(), LEGACY);
        let latest = fs::read(&path).unwrap();
        g.restore(true).unwrap();
        g.key(KeyCode::F5);
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Overwrite { .. })
        ));
        assert_eq!(fs::read(&path).unwrap(), latest);
        fs::remove_file(backup(&path)).unwrap();
        fs::remove_file(path).unwrap();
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
        fs::write(backup(&path), &data).unwrap();
        g.city.tick += 1;
        g.save();
        assert!(fs::read(backup(&path)).unwrap() == data);
        g.key(KeyCode::F9);
        assert!(g.tools.message.contains("Shift+F9"));
        g.keys.insert(KeyCode::ShiftRight);
        g.key(KeyCode::F9);
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Load { previous: true, .. })
        ));
        g.confirm_replacement();
        assert!(serde_json::to_vec(&g.snapshot()).unwrap() == data);
        g.slots.current = 3;
        g.save();
        assert!(fs::read(g.slots.path()).unwrap() == data);
        assert!(Save::read(&path).is_err());
        fs::remove_file(g.slots.path()).unwrap();
        fs::remove_file(backup(&path)).unwrap();
        fs::remove_file(path).unwrap();
    }
}
