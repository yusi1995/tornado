//! What Tornado remembers: `tornado.json` beside the program.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub language: String,
    pub game: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
    /// `1920x1080`, or `auto` for the screen's.
    pub resolution: String,
    /// Which console the game takes itself for: `series-s` or `series-x`.
    pub console: String,
    pub ram_saver: bool,
    pub resizable_bar: bool,
    pub rain_fix: bool,
    /// The mods that are on, by file name; nothing: the player has not chosen yet ([`crate::mods::usual`]).
    pub mods: Option<Vec<String>>,
    /// The camera that flies (F11). It needs a place in the game some mods want too.
    pub photo_mode: bool,
    /// A DualSense: how strong its triggers are (`strong`, `medium`, `weak`, `off`), its vibration, and what its touchpad does.
    pub pad_triggers: String,
    pub pad_haptics: bool,
    pub pad_touch: String,
    /// The player's own sets of options, by name.
    pub profiles: BTreeMap<String, BTreeMap<String, serde_json::Value>>,
    /// How large the window's text and buttons are, in hundredths.
    pub zoom: u32,
    /// Seconds played.
    pub played: u64,
}

impl Default for Config {
    fn default() -> Self {
        let home = home();
        Self {
            language: language_for(unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() }).into(),
            game: PathBuf::new(),
            data: home.join("data"),
            cache: home.join("cache"),
            resolution: "1920x1080".into(),
            console: "series-s".into(),
            ram_saver: true,
            resizable_bar: true,
            rain_fix: true,
            mods: None,
            photo_mode: true,
            pad_triggers: "strong".into(),
            pad_haptics: true,
            pad_touch: "on".into(),
            profiles: BTreeMap::new(),
            zoom: 100,
            played: 0,
        }
    }
}

/// Turkish on a Turkish Windows, English on every other. (The low ten bits are the language, the others its country.)
fn language_for(windows: u16) -> &'static str {
    if windows & 0x3ff == 0x1f { "tr" } else { "en" }
}

/// The folder Tornado lives in.
pub fn home() -> PathBuf {
    env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)).unwrap_or_default()
}

fn file() -> PathBuf {
    home().join("tornado.json")
}

/// Writes a file so that it is either the old or the new one, whatever happens meanwhile.
pub fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let beside = path.with_extension("new");
    fs::write(&beside, text).with_context(|| format!("{}", beside.display()))?;
    fs::rename(&beside, path).with_context(|| format!("{}", path.display()))
}

impl Config {
    pub fn load() -> Self {
        let kept = fs::read_to_string(file()).ok().and_then(|text| serde_json::from_str(&text).ok());
        kept.unwrap_or_else(|| {
            let mut fresh = Self::default();
            fresh.take_over(&home());
            fresh
        })
    }

    pub fn save(&self) -> Result<()> {
        write(&file(), &serde_json::to_string_pretty(self)?)
    }

    /// Folders and choices of Tornado 2 in the same place, so that nobody picks them again.
    fn take_over(&mut self, folder: &Path) {
        let text = fs::read_to_string(folder.join("launcher-config.json")).unwrap_or_default();
        let Ok(old) = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')) else { return };
        let text = |at: &str| old.pointer(at).and_then(|v| v.as_str()).filter(|v| !v.is_empty());
        for (at, to) in [("/paths/gameDir", &mut self.game), ("/paths/dataDir", &mut self.data), ("/paths/cacheDir", &mut self.cache)] {
            if let Some(path) = text(at) {
                *to = path.into();
            }
        }
        if let Some(size) = text("/launch/resolution").filter(|size| size.contains('x')) {
            self.resolution = size.into();
        }
        if let Some(console) = text("/launch/console").filter(|c| ["series-s", "series-x"].contains(c)) {
            self.console = console.into();
        }
        let played = fs::read_to_string(folder.join("playtime.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
        let seconds = played.and_then(|v| v.as_object()?.iter().find(|(k, _)| k.to_lowercase().contains("second")).and_then(|(_, v)| v.as_u64()));
        self.played = seconds.unwrap_or(0);
    }

    /// What is wrong with the game's folder, if anything.
    pub fn game_problem(&self) -> Option<&'static str> {
        if self.game.as_os_str().is_empty() {
            return Some("none");
        }
        let there = |name: &str| self.game.join(name).is_file();
        (!there("game_scarlett_master.exe") || !there("shaders.rpf")).then_some("wrong")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_of_the_version_before_are_taken_over() {
        let folder = env::temp_dir().join("tornado-takes-over");
        fs::create_dir_all(&folder).unwrap();
        let old = r#"{"paths":{"gameDir":"D:\\Game","dataDir":"D:\\T\\data","cacheDir":""},"launch":{"resolution":"2560x1440","console":"ps5-pro"}}"#;
        fs::write(folder.join("launcher-config.json"), format!("\u{feff}{old}")).unwrap();
        let mut c = Config::default();
        let cache = c.cache.clone();
        c.take_over(&folder);
        assert_eq!((c.game.to_str(), c.resolution.as_str(), c.console.as_str()), (Some("D:\\Game"), "2560x1440", "series-s"));
        assert_eq!(c.cache, cache);
        assert_eq!([0x041f, 0x0409, 0x0407].map(language_for), ["tr", "en", "en"]);
        let other: Config = serde_json::from_str(r#"{"language":"en"}"#).unwrap();
        assert_eq!((other.language.as_str(), other.ram_saver), ("en", true));
    }
}
