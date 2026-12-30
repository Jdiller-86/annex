//! Preferences shared by every city. A missing or damaged file only means
//! defaults: it must never stop the game from opening.
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Percent of the automatic interface size.
    pub interface: u8,
    pub music: u8,
    pub effects: u8,
    pub ambience: u8,
    /// Minutes between automatic saves. Zero turns them off.
    pub autosave: u8,
    pub fullscreen: bool,
    /// Offer the lessons with a new city, until they are finished or left.
    pub tutorial: bool,
    /// Percent of the usual speed of the camera.
    pub move_speed: u8,
    pub turn_speed: u8,
    pub zoom_speed: u8,
    /// Scroll while the cursor touches the edge of the window.
    pub edge_scroll: bool,
    /// See homes through a natural lens instead of the drawn corner view.
    pub perspective: bool,
    pub slot: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            interface: 100,
            music: 40,
            effects: 70,
            ambience: 60,
            autosave: 5,
            // Borderless presentation avoids compositor stalls on Windows.
            fullscreen: cfg!(windows),
            tutorial: true,
            move_speed: 100,
            turn_speed: 100,
            zoom_speed: 100,
            edge_scroll: false,
            perspective: false,
            slot: 1,
        }
    }
}
impl Settings {
    fn tidy(mut self) -> Self {
        self.interface = self.interface.clamp(80, 140);
        for volume in [&mut self.music, &mut self.effects, &mut self.ambience] {
            *volume = (*volume).min(100);
        }
        for speed in [
            &mut self.move_speed,
            &mut self.turn_speed,
            &mut self.zoom_speed,
        ] {
            *speed = (*speed).clamp(40, 200);
        }
        self.autosave = self.autosave.min(60);
        self.slot = self.slot.clamp(1, 3);
        self
    }
    pub fn read(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .unwrap_or_default()
            .tidy()
    }
    pub fn write(self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, serde_json::to_vec_pretty(&self)?)?;
        fs::rename(temp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_survive_a_round_trip_and_damage_falls_back_to_defaults() {
        let dir = std::env::temp_dir().join(format!("annex-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert_eq!(Settings::read(&path), Settings::default());
        let changed = Settings {
            music: 0,
            fullscreen: !Settings::default().fullscreen,
            autosave: 10,
            ..Default::default()
        };
        changed.write(&path).unwrap();
        assert_eq!(Settings::read(&path), changed);
        fs::write(&path, br#"{"interface": 3, "slot": 9, "later": true}"#).unwrap();
        let odd = Settings::read(&path);
        assert_eq!((odd.interface, odd.slot, odd.music), (80, 3, 40));
        fs::write(&path, b"{broken").unwrap();
        assert_eq!(Settings::read(&path), Settings::default());
        fs::remove_dir_all(dir).unwrap();
    }
}
