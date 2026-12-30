//! Save v1. Only authoritative city state and the player's view are serialized.
//! The renderer, spatial indices and simulation caches are rebuilt on restore.
use crate::{
    camera::{Camera, Contact, Level, Views},
    city::{City, Parcel},
    climate::{Climate, Settings},
    game::Game,
    land::{Land, Terrain, hash, inside},
    overlay::Layer,
    play::Start,
    scene::Scene,
    simulation::STEP,
    tools::{Tool, Tools},
    tutorial::Tutorial,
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

// Active camera, then F6 through F8. Ordinary v1 files have no level hints.
type DeckLevels = [Option<Level>; 4];

fn no_levels(levels: &DeckLevels) -> bool {
    levels.iter().all(Option::is_none)
}

#[cfg(feature = "households")]
type Register = crate::life::World;
#[cfg(not(feature = "households"))]
type Register = serde_json::Value;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Save {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    households: Option<Register>,
    version: u32,
    #[serde(default, skip_serializing_if = "Terrain::original")]
    terrain: Terrain,
    #[serde(default, skip_serializing_if = "Settings::automatic")]
    climate: Settings,
    city: City,
    camera: Camera,
    #[serde(default, skip_serializing_if = "no_views")]
    views: Views,
    #[serde(default, skip_serializing_if = "no_levels")]
    deck_levels: DeckLevels,
    hour: f64,
    speed: u8,
    tick_fraction: f64,
    overlay: Layer,
    grid: bool,
    #[serde(default, skip_serializing_if = "Tutorial::idle")]
    tutorial: Tutorial,
}

fn no_views(views: &Views) -> bool {
    views.iter().all(Option::is_none)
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
        if !self.camera.valid()
            || self.views.iter().flatten().any(|v| !v.valid())
            || !(0.0..24.0).contains(&self.hour)
            || !matches!(self.speed, 0 | 1 | 3 | 8)
            || !(0.0..STEP).contains(&self.tick_fraction)
            || !self.tutorial.valid()
            || c.tick > 1_000_000_000_000
            || !c.council.valid()
            || c.taxes.iter().any(|&r| r > 20)
            || c.cash.unsigned_abs() > 1_000_000_000_000_000
        {
            return Err("Invalid city clock, camera or finances".into());
        }
        if c.progress.is_some_and(|p| !p.valid()) {
            return Err("Invalid career progress".into());
        }
        if !c.valid_months() {
            return Err("Invalid monthly history".into());
        }
        if !c.districts.valid() {
            return Err("Invalid district names or boundaries".into());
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
        roads.validate_junctions()?;
        if c.sites.iter().any(|s| !parcel_ok(s.parcel))
            || c.lots.iter().any(|l| {
                !parcel_ok(l.parcel)
                    || !(1..=3).contains(&l.density)
                    || l.stage > l.density
                    || !(1..=3).contains(&l.wealth)
                    || l.skill > 100
                    || l.occupied > l.capacity()
            })
        {
            return Err("Invalid parcel, facility or occupancy".into());
        }
        if let Some(_register) = &self.households {
            #[cfg(not(feature = "households"))]
            return Err("This save includes households. Open it in the expanded edition.".into());
            #[cfg(feature = "households")]
            _register.validate(c, self.hour)?;
        }
        c.validate_lines()?;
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
            replace(path, &bytes, None).map_err(|e| e.to_string())?;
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
        let _writer = claim_slot(path).map_err(|e| format!("Cannot update slot. {e}"))?;
        let bak = backup(path);
        let prior = Self::read_for_replacement(&bak)
            .map_err(|e| format!("Backup failed. {e}. Save in another slot"))?
            .map(|(_, raw)| raw);
        if prior.as_ref() == Some(&old) {
            new.commit(Some(&old)).map_err(|e| e.to_string())?;
            return Ok(Written::Saved(bytes));
        }
        let next = Pending::stage(&bak, &old).map_err(|e| format!("Backup failed. {e}"))?;
        // Another session may have saved while we staged the files.
        // Check the main file before disturbing either generation.
        check_target(path, Some(&old)).map_err(|e| e.to_string())?;
        next.commit(prior.as_deref())
            .map_err(|e| format!("Backup failed. {e}"))?;
        if let Err(e) = new.commit(Some(&old)) {
            // Windows can allow reading the slot while another app denies
            // replacing it. Restore the earlier backup on a failed rename.
            if let Some(prior) = prior
                && let Err(recovery) = replace(&bak, &prior, Some(&old))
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

// Keep two Annex sessions from both approving the same generation and then
// racing their renames. The OS releases the handle even on interruption.
fn claim_slot(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Allow reads and rename (FILE_SHARE_READ | FILE_SHARE_DELETE),
        // but refuse a second writer until this one has finished.
        options.write(true).share_mode(1 | 4);
    }
    let slot = options.open(path)?;
    #[cfg(unix)]
    slot.try_lock()?;
    Ok(slot)
}

// Compare the exact generation without parsing a large city twice or keeping
// another copy in memory. Size and timestamps alone cannot identify a save.
fn same_contents(path: &Path, meta: &fs::Metadata, expected: &[u8]) -> io::Result<bool> {
    if !meta.is_file() || meta.len() != expected.len() as u64 {
        return Ok(false);
    }
    let mut file = File::open(path)?;
    let mut buffer = [0; 32 * 1024];
    for chunk in expected.chunks(buffer.len()) {
        let part = &mut buffer[..chunk.len()];
        file.read_exact(part)?;
        if part != chunk {
            return Ok(false);
        }
    }
    Ok(file.read(&mut buffer[..1])? == 0)
}

fn check_target(path: &Path, expected: Option<&[u8]>) -> io::Result<()> {
    let unchanged = match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => expected.is_none(),
        Err(e) => return Err(e),
        Ok(meta) => match expected {
            Some(bytes) if !meta.permissions().readonly() => same_contents(path, &meta, bytes)?,
            _ => false,
        },
    };
    if !unchanged {
        return Err(io::Error::other(
            "Save file changed while saving. Try again",
        ));
    }
    Ok(())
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
    fn commit(mut self, expected: Option<&[u8]>) -> io::Result<()> {
        // For a new slot, publish the synced file only if its name is free.
        // Drop removes the staging name. Filesystems without hard links use
        // the same checked rename as replacements.
        if expected.is_some() || fs::hard_link(&self.temp, self.dest).is_err() {
            check_target(self.dest, expected)?;
            fs::rename(&self.temp, self.dest)?;
            self.temp.clear();
        }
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
fn replace(path: &Path, bytes: &[u8], expected: Option<&[u8]>) -> io::Result<()> {
    Pending::stage(path, bytes)?.commit(expected)
}

pub struct Draft {
    pub career: bool,
    /// Begin with the lessons, on an empty map.
    pub tutorial: bool,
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
    #[cfg(feature = "households")]
    life: u64,
    climate: Settings,
    revision: u64,
    tick: u64,
    camera: Camera,
    views: Views,
    deck_levels: DeckLevels,
    hour: f64,
    speed: u8,
    tick_fraction: f64,
    overlay: Layer,
    grid: bool,
}

// A backup is a valid copy of the live city, but its path never grants
// permission to quicksave over the main file.
struct SavedCopy {
    at: SavedAt,
    path: PathBuf,
    bytes: Vec<u8>,
}

/// Hold the exact validated snapshot while the player decides. A second read
/// after confirmation could load a different file or discard the live city
/// on an I/O failure. This state is never part of a v1 save.
pub enum Replacement {
    Load {
        previous: bool,
        autosave: bool,
        save: Box<Save>,
        bytes: Vec<u8>,
    },
    #[cfg(feature = "households")]
    Import(Box<Save>),
    Overwrite {
        old: Occupied,
        leave: bool,
    },
    NewMap,
}

pub struct Slots {
    /// The first new rank the mayor hasn't seen yet. Presentation only.
    pub award: Option<u8>,
    pub meeting: Option<crate::hud::meeting::Meeting>,
    pub menu: Option<crate::hud::Menu>,
    pub replacement: Option<Replacement>,
    saved: Option<SavedCopy>,
    pub exit: ExitState,
    custom: Option<PathBuf>,
    pub current: u8,
    pub draft: Option<Draft>,
}
impl Slots {
    pub fn new(custom: Option<PathBuf>) -> Self {
        Self {
            menu: None,
            award: None,
            meeting: None,
            custom,
            replacement: None,
            saved: None,
            exit: ExitState::Playing,
            current: 1,
            draft: None,
        }
    }
    pub fn modal(&self) -> bool {
        self.award.is_some()
            || self.meeting.is_some()
            || self.menu.is_some()
            || self.draft.is_some()
            || self.replacement.is_some()
            || self.exit != ExitState::Playing
    }
    pub fn folder(&self) -> PathBuf {
        self.path()
            .parent()
            .map_or_else(PathBuf::new, Path::to_owned)
    }
    /// A file of its own. An automatic save never touches the player's slots.
    pub fn autosave(&self) -> PathBuf {
        match &self.custom {
            Some(custom) => custom.with_extension("auto.annex"),
            None => self.folder().join("autosave.annex"),
        }
    }
    /// Read the automatic save and all three slots for a menu.
    pub fn cities(&self) -> Vec<SavedCity> {
        let slots = [None, Some(1), Some(2), Some(3)];
        let cities = slots
            .into_iter()
            .map(|slot| SavedCity::read(slot, &self.location(slot)))
            .collect::<Vec<_>>();
        #[cfg(feature = "households")]
        if self.custom.is_none() {
            let mut cities = cities;
            if let Some(root) = self.folder().parent() {
                for slot in slots {
                    let source = match slot {
                        Some(n) => root.join(format!("city-{n}.annex")),
                        None => root.join("autosave.annex"),
                    };
                    if source.is_file() {
                        let mut item = SavedCity::read(slot, &source);
                        item.source = Some(source);
                        cities.push(item);
                    }
                }
            }
            return cities;
        }
        cities
    }
    fn location(&self, slot: Option<u8>) -> PathBuf {
        let Some(n) = slot else {
            return self.autosave();
        };
        Self {
            custom: self.custom.clone(),
            current: n,
            ..Self::new(None)
        }
        .path()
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
        let folder = root.unwrap_or_else(|| PathBuf::from(".")).join("Annex");
        // A city-only executable (including 0.7) must never accidentally
        // overwrite an expanded save or share the rolling autosave.
        #[cfg(feature = "households")]
        let folder = folder.join("Households");
        folder.join(format!("city-{}.annex", self.current))
    }
}

/// One line of the load menu.
#[derive(Clone, Debug)]
pub struct SavedCity {
    pub slot: Option<u8>,
    /// Only imports have a source. Never a write destination.
    pub source: Option<PathBuf>,
    pub ready: bool,
    pub detail: String,
    pub modified: Option<SystemTime>,
}
impl SavedCity {
    fn read(slot: Option<u8>, path: &Path) -> Self {
        let modified = fs::metadata(path).and_then(|m| m.modified()).ok();
        let (ready, detail) = match Save::read_with_bytes(path) {
            Ok((save, _)) => {
                let residents: u32 = save
                    .city
                    .lots
                    .iter()
                    .filter(|l| l.zone == crate::city::Zone::Housing)
                    .map(|l| l.occupied)
                    .sum();
                let age = modified
                    .and_then(|t| t.elapsed().ok())
                    .map_or(0, |d| d.as_secs() / 60);
                let age = match age {
                    0 => "just now".into(),
                    1..60 => format!("{age} min ago"),
                    60..1440 => format!("{} h ago", age / 60),
                    _ => format!("{} days ago", age / 1440),
                };
                let month = 1 + save.city.tick / crate::simulation::MONTH;
                #[cfg(feature = "households")]
                if let Some(home) = save.households.as_ref().and_then(|w| w.live()) {
                    let name = home.active().bio.last.chars().take(15).collect::<String>();
                    return Self {
                        slot,
                        source: None,
                        ready: true,
                        modified,
                        detail: format!("{name}   ·   Household   ·   {age}"),
                    };
                }
                (
                    true,
                    format!("{residents} residents   ·   Month {month}   ·   {age}"),
                )
            }
            Err(_) if modified.is_none() => (false, "Empty".into()),
            Err(e) => (false, e),
        };
        Self {
            slot,
            source: None,
            ready,
            detail,
            modified,
        }
    }
}

impl Game {
    /// Open a listed city without asking. Only the title screen does this.
    pub fn open_city(&mut self, slot: Option<u8>) -> Result<(), String> {
        match slot {
            Some(n) => {
                self.slots.current = n;
                self.restore(false)
            }
            None => {
                let (save, _) = Save::read_with_bytes(&self.slots.autosave())?;
                self.install_autosave(save);
                Ok(())
            }
        }
    }
    #[cfg(feature = "households")]
    pub(crate) fn import_city(&mut self, source: &Path) {
        match Save::read_with_bytes(source) {
            Ok((save, _)) if self.unsaved() => {
                self.pause_for_replacement(Replacement::Import(Box::new(save)))
            }
            Ok((save, _)) => self.install_import(save),
            Err(e) => self.file_error(format!("Cannot open copy   ·   {e}")),
        }
    }
    #[cfg(feature = "households")]
    fn install_import(&mut self, save: Save) {
        self.install(save);
        if let Some(free) = (1..=3).find(|&i| !self.slots.location(Some(i)).exists()) {
            self.slots.current = free;
        }
        self.set_speed(0);
        self.tell("Playing a copy   ·   The original save stays in the city edition");
    }
    /// Open a listed city, confirming first when the current one has changes.
    pub fn load_city(&mut self, slot: Option<u8>) {
        if let Some(n) = slot {
            self.slots.current = n;
            self.remember_slot();
            self.load(false);
            return;
        }
        match Save::read_with_bytes(&self.slots.autosave()) {
            Ok((save, bytes)) if self.unsaved() => {
                self.pause_for_replacement(Replacement::Load {
                    previous: false,
                    autosave: true,
                    save: Box::new(save),
                    bytes,
                });
            }
            Ok((save, _)) => self.install_autosave(save),
            Err(e) => self.file_error(format!("Load failed   ·   {e}")),
        }
    }
    // It has no slot yet, so leaving still offers to keep it in one.
    fn install_autosave(&mut self, save: Save) {
        self.install(save);
        self.tell("Autosave restored   ·   F5 to keep it in a slot");
    }

    /// Serialize on another thread so a large city never misses a frame.
    pub(crate) fn autosave(&mut self, dt: f32) {
        if self.shell.writer.as_ref().is_some_and(|w| w.is_finished())
            && let Some(writer) = self.shell.writer.take()
        {
            match writer.join() {
                Ok(Ok(())) => println!("Autosaved"),
                Ok(Err(e)) => self.file_error(format!("Autosave failed   ·   {e}")),
                Err(_) => self.file_error("Autosave failed".into()),
            }
        }
        #[cfg(feature = "households")]
        if self.editing_household() {
            return;
        }
        self.shell.since_save += dt;
        let wait = self.settings.autosave as f32 * 60.;
        if !self.shell.interactive || wait == 0. || self.shell.since_save < wait {
            return;
        }
        self.shell.since_save = 0.;
        if self.shell.writer.is_some() || self.city.roads.edges.is_empty() || !self.unsaved() {
            return;
        }
        let save = self.snapshot();
        let path = self.slots.autosave();
        self.shell.writer = Some(std::thread::spawn(move || {
            save.write_checked(&path, |_| true).map(drop)
        }));
    }

    fn deck_levels(&self) -> DeckLevels {
        let [a, b, c] = self.deck_pins;
        [self.deck_contact.and_then(Contact::saved), a, b, c]
    }

    fn saved_camera(&self) -> crate::camera::Camera {
        // Preserve the household's chosen lens even if the save happens
        // in the short transition from Fit home to Close-up.
        #[cfg(feature = "households")]
        if self.life.playing() && self.goal.valid() {
            return self.goal;
        }
        self.camera
    }
    fn save_state(&self) -> SavedAt {
        SavedAt {
            #[cfg(feature = "households")]
            life: self.life.revision,
            climate: self.climate.settings,
            revision: self.simulation.revision,
            tick: self.city.tick,
            camera: self.saved_camera(),
            views: self.views,
            deck_levels: self.deck_levels(),
            hour: self.hour,
            speed: self.speed,
            tick_fraction: self.accumulator,
            overlay: self.overlay,
            grid: self.tools.grid,
        }
    }

    pub(crate) fn snapshot(&self) -> Save {
        Save {
            #[cfg(feature = "households")]
            households: self.life.snapshot(),
            #[cfg(not(feature = "households"))]
            households: None,
            version: VERSION,
            climate: self.climate.settings,
            terrain: self.land.terrain,
            city: self.city.clone(),
            camera: self.saved_camera(),
            views: self.views,
            deck_levels: self.deck_levels(),
            hour: self.hour,
            speed: self.speed,
            tick_fraction: self.accumulator,
            overlay: self.overlay,
            grid: self.tools.grid,
            tutorial: self.tutorial.clone(),
        }
    }

    fn unsaved(&self) -> bool {
        if self.shell.title {
            return false;
        }
        if let Some(saved) = &self.slots.saved {
            // Only check the disk when we would otherwise discard a clean
            // city. The selected slot may have changed since the last save.
            return saved.at != self.save_state()
                || !fs::metadata(&saved.path)
                    .and_then(|meta| same_contents(&saved.path, &meta, &saved.bytes))
                    .unwrap_or(false);
        }
        let untouched = self.city.roads.edges.is_empty()
            && self.city.lots.is_empty()
            && self.city.sites.is_empty()
            && self.city.districts.is_empty()
            && no_views(&self.views)
            && self.city.taxes == [9; 3]
            && self.city.council.is_ordinary()
            && crate::region::closed(&self.city.trade)
            && self.tools.history.is_empty();
        !untouched
    }
    pub fn request_close(&mut self) {
        if self.slots.exit != ExitState::Playing {
            return;
        }
        self.slots.replacement = None;
        #[cfg(feature = "households")]
        if self.editing_household() {
            self.slots.exit = ExitState::Confirm(None);
            self.keys.clear();
            return;
        }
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
            .saved
            .as_ref()
            .filter(|saved| saved.path == path)
            .map(|saved| saved.bytes.as_slice());
        let allowed = confirmed.or(source);
        match self
            .snapshot()
            .write_checked(&path, |bytes| Some(bytes) == allowed)
        {
            Ok(Written::Saved(bytes)) => {
                println!("Saved {}", path.display());
                self.slots.saved = Some(SavedCopy {
                    at: self.save_state(),
                    path,
                    bytes,
                });
                if leave {
                    self.slots.exit = ExitState::Ready;
                } else {
                    self.tutorial.note(crate::tutorial::Act::Saved);
                    self.tell(format!("Saved in slot {target}"));
                }
            }
            Ok(Written::Occupied(old)) => {
                self.pause_for_replacement(Replacement::Overwrite { old, leave })
            }
            Err(e) if leave => self.slots.exit = ExitState::Confirm(Some(e)),
            Err(e) => self.file_error(format!("Save failed   ·   {e}")),
        }
    }

    fn slot_path(&self, previous: bool) -> PathBuf {
        let path = self.slots.path();
        if previous { backup(&path) } else { path }
    }
    fn load_snapshot(&mut self, save: Save, bytes: Vec<u8>, previous: bool) {
        self.install(save);
        self.slots.saved = Some(SavedCopy {
            at: self.save_state(),
            path: self.slot_path(previous),
            bytes,
        });
        self.tell(format!(
            "{} restored from slot {}",
            if previous { "Backup" } else { "Game" },
            self.slots.current
        ));
    }
    pub fn restore(&mut self, previous: bool) -> Result<(), String> {
        let (save, bytes) = Save::read_with_bytes(&self.slot_path(previous))?;
        self.load_snapshot(save, bytes, previous);
        Ok(())
    }
    pub fn load(&mut self, previous: bool) {
        match Save::read_with_bytes(&self.slot_path(previous)) {
            Ok((save, bytes)) if self.unsaved() => {
                self.pause_for_replacement(Replacement::Load {
                    previous,
                    autosave: false,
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
                autosave: true,
                save,
                ..
            }) => self.install_autosave(*save),
            Some(Replacement::Load {
                previous,
                save,
                bytes,
                ..
            }) => self.load_snapshot(*save, bytes, previous),
            Some(Replacement::NewMap) => self.install_draft(),
            #[cfg(feature = "households")]
            Some(Replacement::Import(save)) => self.install_import(*save),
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
                career: true,
                tutorial: self.settings.tutorial,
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

    pub(crate) fn finish_autosave(&mut self) {
        if let Some(writer) = self.shell.writer.take() {
            let _ = writer.join();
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
        let career = draft.career && start == Start::Empty;
        let tutorial = draft.tutorial && start == Start::Empty;
        let replacement = (self.land.seed != seed || self.land.terrain != terrain)
            .then(|| Land::generate_as(seed, terrain));
        let mut city = match start.build(replacement.as_ref().unwrap_or(&self.land)) {
            Ok(city) => city,
            Err(e) => {
                self.cancel_draft();
                self.tell(format!("Could not open sample   ·   {e}"));
                return;
            }
        };
        if career {
            city.progress = Some(Default::default());
            city.cash = crate::career::FUNDS;
        }
        if let Some(land) = replacement {
            self.change_land(land);
        }
        self.install(Save {
            households: None,
            version: VERSION,
            climate: Settings::default(),
            terrain,
            city,
            camera: start.camera(),
            views: [None; 3],
            deck_levels: [None; 4],
            hour: 14.5,
            speed: u8::from(start == Start::Empty),
            tick_fraction: 0.,
            overlay: Layer::None,
            grid: true,
            tutorial: Default::default(),
        });
        if tutorial {
            self.begin_tutorial();
        } else if start == Start::Empty {
            self.tell(format!("New region   ·   Seed {seed}"));
        } else {
            self.tell("Sample paused   ·   Press Space to start the clock");
        }
    }

    fn change_land(&mut self, land: Land) {
        self.land = land.into();
        self.scene = Scene::grow(&self.land);
        self.fresh_land = true;
    }
    pub(crate) fn install(&mut self, s: Save) {
        if s.city.seed != self.land.seed || s.terrain != self.land.terrain {
            self.change_land(Land::generate_as(s.city.seed, s.terrain));
        }
        self.slots.draft = None;
        self.slots.saved = None;
        self.slots.replacement = None;
        self.slots.menu = None;
        self.shell.title = false;
        self.shell.since_save = 0.;
        self.banner = None;
        self.slots.award = None;
        self.slots.meeting = None;
        self.slots.exit = ExitState::Playing;
        self.city = s.city;
        #[cfg(feature = "households")]
        self.life.install(s.households, &mut self.city, s.camera);
        self.views = s.views;
        self.jump_to_view(s.camera);
        let [current, a, b, c] = s.deck_levels;
        self.deck_contact = current.map(Contact::restore);
        self.deck_pins = [a, b, c];
        self.tutorial = s.tutorial;
        self.hour = s.hour;
        self.climate = Climate::new(s.climate);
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
        #[cfg(feature = "households")]
        self.sync_neighborhoods();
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
        "city": {"seed": 1764,
                 "roads": {"nodes": [[-640, -288], [-512, -288]],
                           "edges": [{"a": 0, "b": 1, "kind": "Street"}]},
                 "lots": [{"parcel": {"pos": [-610, -270], "front": [-610, -288],
                                      "size": [16, 22], "yaw": 0},
                           "zone": "Housing", "stage": 1, "density": 3, "wealth": 1,
                           "occupied": 2, "seed": 581, "age": 15}],
                 "sites": [{"kind": "Park", "parcel": {"pos": [-552, -270],
                            "front": [-552, -288], "size": [20, 22], "yaw": 0}}],
                 "cash": 158000, "taxes": [9, 9, 9], "tick": 17},
        "camera": {"focus": [-12.25, 0], "yaw": 0.45, "pitch": 0.9, "distance": 1000},
        "hour": 9.25, "speed": 0, "tick_fraction": 0.025, "grid": true, "overlay": "None"
    }"#;

    #[test]
    fn dividing_a_legacy_frontage_keeps_its_household() {
        let mut old: Save = serde_json::from_slice(LEGACY).unwrap();
        let plot = &mut old.city.lots[0];
        // A two-storey house from the original 25.35 m plot layout.
        // The two new cottages would each round down to two residents.
        plot.parcel.size = glam::vec2(25.35, 28.);
        plot.seed = 2716054237;
        plot.wealth = 3;
        plot.occupied = 5;
        assert!(plot.capacity() >= 5);
        old.validate().unwrap();
        let new: Save = serde_json::from_slice(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(new.city.lots[0].occupied, 5);
        assert_eq!(new.city.council, Default::default());
        assert_eq!(new.city.lots[0].skill, 0);
        old.city.lots[0].occupied = 16;
        assert!(old.validate().is_err());
    }

    #[test]
    fn older_cities_start_recording_at_the_next_month_and_preserve_it_on_undo() {
        use crate::{road::RoadKind, simulation::MONTH};
        use glam::Vec2;
        let mut game = sandbox("months");
        let path = game.slots.path();
        fs::write(&path, LEGACY).unwrap();
        game.restore(false).unwrap();
        assert!(game.city.months.is_empty());
        assert!(
            serde_json::to_value(&game.city)
                .unwrap()
                .get("months")
                .is_none()
        );
        let old = game.city.clone();
        game.city
            .road(
                &game.land,
                &[[Vec2::new(-512., -288.), Vec2::new(-384., -288.)]],
                RoadKind::Street,
            )
            .unwrap();
        game.finish_edit(old, Ok("Extend".into()));
        let start = game.city.cash;
        for _ in game.city.tick..MONTH {
            game.simulation.step(&mut game.city);
        }
        let record = game.city.months[0];
        assert_eq!(record.net(), game.city.cash - start);
        game.undo();
        assert_eq!(game.city.months, [record]);
        game.save();
        let saved = fs::read(&path).unwrap();
        game.restore(false).unwrap();
        assert_eq!(game.city.months, [record]);
        assert_eq!(game.city.tick, MONTH);
        let mut broken = game.snapshot();
        broken.city.months.push(record);
        assert!(broken.validate().is_err());
        broken.city.months.pop();
        broken.city.months[0].rates[2] = 21;
        assert!(broken.validate().is_err());
        assert_eq!(fs::read(&path).unwrap(), saved);
        assert_eq!(fs::read(backup(&path)).unwrap(), LEGACY);
        fs::remove_file(&path).unwrap();
        fs::remove_file(backup(&path)).unwrap();
    }

    #[test]
    fn climate_pins_are_optional_in_v1_and_count_as_view_changes() {
        use crate::climate::{Season, Weather};
        let mut game = sandbox("climate");
        let path = game.slots.path();
        fs::write(&path, LEGACY).unwrap();
        game.restore(false).unwrap();
        assert!(game.climate.settings.automatic());
        let legacy = serde_json::to_value(game.snapshot()).unwrap();
        assert!(legacy.get("climate").is_none());
        game.save();
        assert_eq!(fs::read(&path).unwrap(), LEGACY);
        let winter = Settings {
            season: Some(Season::Winter),
            weather: None,
        };
        game.climate.select(winter, game.land.seed, game.calendar());
        assert!(game.unsaved());
        game.save();
        let save: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(save["version"], 1);
        assert_eq!(save["climate"], serde_json::json!({"season":"winter"}));
        assert_eq!(save["city"], legacy["city"]);
        let rain = Settings {
            season: None,
            weather: Some(Weather::Rain),
        };
        game.climate.select(rain, game.land.seed, game.calendar());
        game.save();
        game.restore(true).unwrap();
        assert_eq!(game.climate.settings, winter);
        game.restore(false).unwrap();
        assert_eq!(game.climate.settings, rain);
        assert!(!game.unsaved());
        fs::remove_file(&path).unwrap();
        fs::remove_file(backup(&path)).unwrap();
    }

    #[test]
    fn interchange_round_trips_v1_and_partial_groups_cannot_replace_a_slot() {
        use crate::road::interchange::{Design, Layout};
        let path = test_path("junction");
        let mut save: Save = serde_json::from_slice(LEGACY).unwrap();
        let land = Land::generate(save.city.seed);
        let p = glam::Vec2::ZERO;
        Layout::at(&save.city.roads, Design::Diamond, p, p, true)
            .build(&mut save.city, &land)
            .unwrap();
        save.write(&path).unwrap();
        let read = Save::read(&path).unwrap();
        assert_eq!(read.version, 1);
        assert_eq!(read.city, save.city);
        save.city.roads.edges.pop();
        assert!(save.write(&path).is_err());
        assert_eq!(Save::read(&path).unwrap().city, read.city);
        assert!(!backup(&path).exists());
        fs::write(&path, serde_json::to_vec(&save).unwrap()).unwrap();
        assert!(Save::read(&path).is_err());
        fs::remove_file(path).unwrap();
    }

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
    fn staged_files_cannot_take_over_a_new_slot_or_a_changed_backup() {
        let dir = test_path("interleaved").with_extension("dir");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("city.annex");
        let bak = backup(&path);
        let save: Save = serde_json::from_slice(LEGACY).unwrap();
        let bytes = serde_json::to_vec(&save).unwrap();

        let pending = Pending::stage(&path, &bytes).unwrap();
        fs::write(&path, LEGACY).unwrap();
        assert!(pending.commit(None).is_err());
        assert_eq!(fs::read(&path).unwrap(), LEGACY);

        fs::write(&bak, &bytes).unwrap();
        let pending = Pending::stage(&bak, LEGACY).unwrap();
        let mut other = save;
        other.city.tick += 1;
        let changed = serde_json::to_vec(&other).unwrap();
        fs::write(&bak, &changed).unwrap();
        assert!(pending.commit(Some(&bytes)).is_err());
        assert_eq!(fs::read(&bak).unwrap(), changed);
        fs::remove_file(path).unwrap();
        fs::remove_file(bak).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn concurrent_writers_cannot_both_claim_the_same_slot() {
        let path = test_path("two-writers");
        let bak = backup(&path);
        let mut save: Save = serde_json::from_slice(LEGACY).unwrap();
        save.city.tick += 1;
        let other = serde_json::to_vec(&save).unwrap();
        let first = Pending::stage(&path, LEGACY).unwrap();
        let second = Pending::stage(&path, &other).unwrap();
        let ready = std::sync::Barrier::new(2);
        let publish = |file: Pending<'_>| {
            ready.wait();
            file.commit(None).is_ok()
        };
        let (a, b) = std::thread::scope(|scope| {
            let a = scope.spawn(|| publish(first));
            let b = publish(second);
            (a.join().unwrap(), b)
        });
        assert_ne!(a, b);
        let winner = if a { LEGACY } else { &other };
        assert_eq!(fs::read(&path).unwrap(), winner);

        // A second session must not rotate the backup during a replacement.
        save.city.tick += 1;
        let writer = claim_slot(&path).unwrap();
        assert!(save.write(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), winner);
        assert!(!bak.exists());
        drop(writer);
        save.write(&path).unwrap();
        assert_eq!(fs::read(&bak).unwrap(), winner);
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
    fn pins_restore_framing_without_rewinding_the_city() {
        use KeyCode::*;
        let mut g = sandbox("views");
        let path = g.slots.path();
        assert!(!g.unsaved());
        assert!(
            serde_json::to_value(g.snapshot())
                .unwrap()
                .get("views")
                .is_none()
        );
        g.jump_to_view(Camera::street());
        g.key(F6);
        assert!(g.unsaved());
        g.key(F7);
        g.jump_to_view(Camera::map());
        g.key(F8);
        g.keys.insert(ShiftLeft);
        g.key(F7);
        g.keys.clear();
        assert_eq!(
            g.views,
            [
                Some(Camera::street()),
                Some(Camera::map()),
                Some(Camera::map())
            ]
        );
        g.key(F5);
        assert!(!g.unsaved());
        g.keys.insert(ControlRight);
        g.key(F7);
        assert!(g.unsaved());
        assert!(g.views[1].is_none());
        g.keys.clear();
        g.restore(false).unwrap();
        assert_eq!(g.views[1], Some(Camera::map()));
        g.tools.drag = Some(glam::Vec2::ZERO);
        g.pan = true;
        g.orbit = true;
        g.hour = 21.;
        g.overlay = Layer::Traffic;
        g.key(F6);
        assert!(!g.pan && !g.orbit && g.tools.drag.is_none());
        assert_eq!(g.goal, Camera::street());
        assert_eq!(g.camera, g.goal);
        assert_eq!(g.overlay, Layer::Traffic);
        assert_eq!(g.hour, 21.);
        assert_eq!(Camera::framing("f8", &g.views), Ok(Camera::map()));
        let mut invalid = g.snapshot();
        invalid.views[1].as_mut().unwrap().focus.x = 6000.;
        assert!(invalid.validate().is_err());
        assert!(invalid.write(&path).is_err());
        fs::write(&path, LEGACY).unwrap();
        g.restore(false).unwrap();
        assert!(no_views(&g.views));
        assert!(Camera::framing("F7", &g.views).is_err());
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn camera_arguments_reject_partial_views_and_unsafe_projections() {
        let parse = |s| Camera::framing(s, &[None; 3]);
        let view = parse("-720,-288,24,4.3,-90").unwrap();
        assert_eq!(view.focus, Camera::street().focus);
        assert_eq!(view.yaw, Camera::street().yaw);
        for arg in [
            "",
            "f5",
            "1,2,3,4",
            "1,2,30,45,60,70",
            "0,0,800,NaN,0",
            "0,0,800,40,inf",
            "0,0,1,45,0",
            "-9999,0,10,25,0",
            "0,0,20,90,0",
        ] {
            assert!(parse(arg).is_err(), "{arg}");
        }
    }

    #[test]
    fn city_load_restores_exact_play_and_continues_deterministically() {
        let mut g = sandbox("restore");
        let path = g.slots.path();
        g.city = Start::Metropolis.build(&g.land).unwrap();
        g.camera = Camera::street();
        g.goal = g.camera;
        g.overlay = Layer::Traffic;
        g.speed = 3;
        g.city.taxes = [11, 8, 10];
        g.rebuild();
        for _ in 0..65 {
            g.tick(1. / 57. / crate::game::CLOCK);
        }
        g.key(KeyCode::F5);
        let saved = g.snapshot();
        let bytes = serde_json::to_vec(&saved).unwrap();
        assert!(bytes.len() > 1_000_000 && bytes == fs::read(&path).unwrap());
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
            g.tick(1. / 30. / crate::game::CLOCK);
        }
        assert!(serde_json::to_vec(&expected).unwrap() == serde_json::to_vec(&g.city).unwrap());
        assert_eq!(simulation.stats.ledger, g.simulation.stats.ledger);
        g.key(KeyCode::F5);
        assert!(fs::read(backup(&path)).unwrap() == bytes);
        assert!(g.simulation.settled.is_some());
        g.uploaded = Some((g.overlay, g.simulation.revision));
        g.pan = true;
        g.orbit = true;
        g.tools.drag = Some(g.camera.focus);
        g.keys.insert(KeyCode::ShiftLeft);
        g.key(KeyCode::F9);
        assert!(serde_json::to_vec(&g.snapshot()).unwrap() == bytes);
        assert!(g.uploaded.is_none() && g.simulation.settled.is_none());
        assert!(!g.pan && !g.orbit && g.keys.is_empty() && g.tools.drag.is_none());
        assert!(!g.unsaved());
        for _ in 0..200 {
            g.tick(1. / 30. / crate::game::CLOCK);
        }
        assert_eq!(g.city, expected);
        assert_eq!(g.simulation.network.load, simulation.network.load);
        assert_eq!(g.simulation.stats.ledger, simulation.stats.ledger);
        fs::remove_file(&path).unwrap();
        fs::remove_file(backup(&path)).unwrap();
    }

    #[test]
    fn district_plans_are_optional_in_v1_and_survive_real_disk_round_trips() {
        let mut game = sandbox("district");
        let file = game.slots.path();
        let legacy: Save = serde_json::from_slice(LEGACY).unwrap();
        assert!(legacy.city.districts.is_empty());
        assert!(legacy.validate().is_ok());
        assert!(
            serde_json::to_value(&legacy).unwrap()["city"]
                .get("districts")
                .is_none()
        );
        game.speed = 0;
        game.city = crate::play::starter(&game.land).unwrap();
        game.rebuild();
        game.open_districts();
        game.district_drag(glam::vec2(-660., -590.), glam::vec2(8., 6.));
        game.district_change(|map| {
            let a = map.areas[0].as_mut().unwrap();
            a.name = "Quai des Érables".into();
            a.style = crate::architecture::Style::Garden;
            a.rules.reuse = true;
            a.rules.clean_air = true;
        });
        let planned = game.city.clone();
        let ledger = game.simulation.stats.ledger;
        game.save();
        assert!(!game.unsaved());
        assert!(ledger.programs > 0);
        game.district_change(|map| map.remove(0));
        assert!(game.unsaved());
        game.restore(false).unwrap();
        assert_eq!(game.city, planned);
        assert_eq!(game.simulation.stats.ledger, ledger);
        assert!(game.tools.history.is_empty());
        assert!(game.tools.planner.selected.is_none());
        let mut bad = Save::read(&file).unwrap();
        bad.city.districts.cells[1] = 255;
        assert!(bad.validate().unwrap_err().contains("district"));
        assert!(bad.write(&file).is_err());
        assert_eq!(Save::read(&file).unwrap().city, planned);
        fs::remove_file(file).unwrap();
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
    fn changing_slots_does_not_hide_the_loss_of_a_paused_city_on_disk() {
        let dir = test_path("missing-source").with_extension("dir");
        let first = dir.join("city.annex");
        let mut options = Options::parse();
        options.save_path = Some(first.clone());
        let mut g = Game::new(&options);
        g.city = crate::play::starter(&g.land).unwrap();
        g.set_speed(0);
        g.rebuild();
        g.save();
        let saved = g.city.clone();
        g.slots.current = 2;
        let second = g.slots.path();
        fs::write(&second, LEGACY).unwrap();
        assert!(!g.unsaved());

        // A sync or another session can replace even a same-length file.
        let mut changed = g.snapshot();
        changed.city.tick += 1;
        let bytes = serde_json::to_vec(&changed).unwrap();
        assert_eq!(bytes.len() as u64, fs::metadata(&first).unwrap().len());
        fs::write(&first, &bytes).unwrap();
        g.key(KeyCode::F9);
        fs::remove_file(first).unwrap();
        fs::remove_file(second).unwrap();
        fs::remove_dir(&dir).unwrap();
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Load { .. })
        ));
        assert_eq!(g.city, saved);
        g.key(KeyCode::Escape);
        g.request_close();
        assert_eq!(g.slots.exit, ExitState::Confirm(None));
        // A blocked directory must keep the game open. Retry from the same
        // dialog once the folder can be created again.
        fs::write(&dir, b"unrelated").unwrap();
        g.save_and_leave();
        assert!(matches!(g.slots.exit, ExitState::Confirm(Some(_))));
        assert_eq!(fs::read(&dir).unwrap(), b"unrelated");
        fs::remove_file(&dir).unwrap();
        g.save_and_leave();
        assert_eq!(g.slots.exit, ExitState::Ready);
        assert_eq!(Save::read(&g.slots.path()).unwrap().city, saved);
        fs::remove_file(g.slots.path()).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn a_backup_removed_during_confirmation_is_still_recoverable() {
        let mut g = sandbox("lost-backup");
        let bak = backup(&g.slots.path());
        fs::write(&bak, LEGACY).unwrap();
        g.city.taxes[0] = 8;
        g.load(true);
        assert!(matches!(
            g.slots.replacement,
            Some(Replacement::Load { previous: true, .. })
        ));
        fs::remove_file(&bak).unwrap();
        g.confirm_replacement();
        assert_eq!(g.city.tick, 17);
        assert_eq!(g.simulation.stats.population(), 2);
        assert_eq!(g.simulation.network.components, 1);
        assert_eq!(g.simulation.network.sites.len(), 1);
        assert!(!g.slots.path().exists());
        g.new_map();
        g.new_map();
        assert!(matches!(g.slots.replacement, Some(Replacement::NewMap)));
        g.key(KeyCode::Escape);
        g.key(KeyCode::Escape);
        g.slots.current = 3;
        g.save();
        assert!(!g.unsaved());
        assert_eq!(Save::read(&g.slots.path()).unwrap().city, g.city);
        fs::remove_file(g.slots.path()).unwrap();
    }

    #[test]
    fn a_slot_changed_during_a_write_must_not_be_rotated_or_replaced() {
        let path = test_path("concurrent-save");
        let bak = backup(&path);
        fs::write(&bak, LEGACY).unwrap();
        let mut save: Save = serde_json::from_slice(LEGACY).unwrap();
        save.city.tick += 1;
        let initial = serde_json::to_vec(&save).unwrap();
        fs::write(&path, &initial).unwrap();
        save.city.tick += 1;
        let competing = serde_json::to_vec(&save).unwrap();
        save.city.tick += 1;
        let result = save.write_checked(&path, |old| {
            assert_eq!(old, initial);
            fs::write(&path, &competing).unwrap();
            true
        });
        let latest = fs::read(&path).unwrap();
        let prior = fs::read(&bak).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_file(bak).unwrap();
        assert!(result.is_err());
        assert_eq!(latest, competing);
        assert_eq!(prior, LEGACY);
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
